-- Spacing job (run by cwk-runner at startup, CWK_EMU_JOB; print_docs.sh prints the result):
-- for every spec file in Work:in: (made by spacing_specs.py; ASCII, LF line ends) it makes an
-- AppleWorks word-processing document of synthetic text, one paragraph per spec line after the
-- first, and sets each paragraph's line spacing, space before and space after through
-- AppleWorks's measurement records (class cMes: value and unit, probe-spacing-2.applescript),
-- and optionally one word's size. Spec: line 1 "font<TAB>size<TAB>style"; then per paragraph
-- "spacing<TAB>unit<TAB>before<TAB>unit<TAB>after<TAB>unit<TAB>font<TAB>size<TAB>word<TAB>
-- wordsize<TAB>text" (units Line, Pt, Inch or Pica; font "-" and size 0 keep the document's; word 0 for
-- none). Saves Work:out:<spec name>, signals "ready", waits for the .ps, closes it. Signals and
-- log as metrics-documents.applescript.
property psFolder : "Macintosh HD:AppleWorks 6:"

on logLine(lineText)
	set logFile to open for access file "Work:out:print-log.txt" with write permission
	write (lineText & return) to logFile starting at eof
	close access logFile
end logLine

on signal(eventPath)
	try
		tell application "Macintosh HD:System Folder:Scripting Additions:URL Access Scripting"
			download ("http://10.0.2.101/" & eventPath) to file "Work:out:signal" replacing yes
		end tell
	on error errorText number errorNumber
		logLine("signal " & eventPath & " failed " & errorNumber & " " & errorText)
	end try
end signal

on fileSize(filePath)
	try
		return size of (info for file filePath)
	on error
		return -1
	end try
end fileSize

on waitForOutput(psPath)
	set lastSize to -1
	set stableCount to 0
	repeat 300 times
		set currentSize to fileSize(psPath)
		if currentSize > 0 and currentSize = lastSize then
			set stableCount to stableCount + 1
			if stableCount > 2 then return currentSize
		else
			set stableCount to 0
		end if
		set lastSize to currentSize
		delay 1
	end repeat
	return -1
end waitForOutput

on splitText(theText, delimiter)
	set AppleScript's text item delimiters to delimiter
	set parts to text items of theText
	set AppleScript's text item delimiters to ""
	return parts
end splitText

on textChunks(paragraphTexts)
	-- AppleWorks keeps only the first 255 characters of a string it is sent: pieces under 240.
	set allText to ""
	repeat with i from 1 to count paragraphTexts
		set allText to allText & item i of paragraphTexts
		if i < (count paragraphTexts) then set allText to allText & return
	end repeat
	set chunks to {}
	repeat while (length of allText) > 240
		set end of chunks to text 1 thru 240 of allText
		set allText to text 241 thru -1 of allText
	end repeat
	set end of chunks to allText
	return chunks
end textChunks

on raw(code)
	-- a raw event code, built at run time so this file stays ASCII (199/200: the chevrons)
	return (ASCII character 199) & code & (ASCII character 200)
end raw

on measured(v, unitName)
	if unitName is "Pt" then
		set unitCode to raw("constant **** Pt ")
	else
		set unitCode to raw("constant ****" & unitName)
	end if
	return "{class:" & raw("class cMes") & ", " & raw("class vlue") & ":" & v & ", " & raw("class pMUn") & ":" & unitCode & "}"
end measured

on styleParagraph(n, paraSpec)
	-- one compiled script per paragraph (raw codes compile only from text here)
	set p to "paragraph " & n & " of text body of front document"
	set cmds to ""
	if item 7 of paraSpec is not "-" then set cmds to cmds & "set font of " & p & " to \"" & item 7 of paraSpec & "\"" & return
	if item 8 of paraSpec is not "0" then set cmds to cmds & "set size of " & p & " to " & item 8 of paraSpec & return
	if item 9 of paraSpec is not "0" then set cmds to cmds & "set size of word " & item 9 of paraSpec & " of " & p & " to " & item 10 of paraSpec & return
	if item 1 of paraSpec is not "1" or item 2 of paraSpec is not "Line" then set cmds to cmds & "set " & raw("class pSpa") & " of " & p & " to " & measured(item 1 of paraSpec, item 2 of paraSpec) & return
	if item 3 of paraSpec is not "0" then set cmds to cmds & "set " & raw("class pSpB") & " of " & p & " to " & measured(item 3 of paraSpec, item 4 of paraSpec) & return
	if item 5 of paraSpec is not "0" then set cmds to cmds & "set " & raw("class pSpA") & " of " & p & " to " & measured(item 5 of paraSpec, item 6 of paraSpec) & return
	if cmds is not "" then run script ("tell application \"Macintosh HD:AppleWorks 6:AppleWorks 6\"" & return & cmds & "end tell")
end styleParagraph

on makeDocument(docName, specText)
	set lfChar to ASCII character 10
	set tabChar to ASCII character 9
	set specLines to splitText(specText, lfChar)
	set headFields to splitText(item 1 of specLines, tabChar)
	set paragraphFields to {}
	set paragraphTexts to {}
	repeat with i from 2 to count specLines
		if (length of item i of specLines) > 0 then
			set paraSpec to splitText(item i of specLines, tabChar)
			set end of paragraphFields to paraSpec
			set end of paragraphTexts to item 11 of paraSpec
		end if
	end repeat
	set chunks to reverse of textChunks(paragraphTexts)
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
		activate
		make new document with properties {document kind:text document}
		set text body of front document to item 1 of chunks
		repeat with chunk in rest of chunks
			set after text body of front document to (chunk as string)
		end repeat
		set font of text body of front document to item 1 of headFields
		set size of text body of front document to (item 2 of headFields as integer)
		if item 3 of headFields is "bold" then set style of text body of front document to {on styles:{bold}}
	end tell
	repeat with n from 1 to count paragraphFields
		styleParagraph(n, item n of paragraphFields)
	end repeat
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
		save front document in file ("Work:out:" & docName)
		set check to ((count paragraphs of text body of front document) as string) & " paragraphs"
		return {name of front document, check}
	end tell
end makeDocument

tell application "Finder" to set docNames to (name of every file of folder "Work:in:") as list
logLine("start " & (count docNames))
repeat with docName in docNames
	set docName to docName as string
	signal("making/" & docName)
	try
		set spec to read file ("Work:in:" & docName)
		with timeout of 600 seconds
			set made to makeDocument(docName, spec)
		end timeout
		set windowName to item 1 of made
		signal("opening/" & docName)
		logLine("made " & docName & " as " & windowName & ": " & (item 2 of made))
		signal("ready/" & docName)
		set psSize to waitForOutput(psFolder & windowName & ".ps")
		if psSize > 0 and windowName is not docName then
			tell application "Finder" to set name of file (psFolder & windowName & ".ps") to (docName & ".ps")
		end if
		logLine("printed " & docName & " " & psSize)
		if psSize > 0 then
			signal("printed/" & docName)
		else
			signal("failed/" & docName)
		end if
	on error errorText number errorNumber
		logLine("error " & docName & " " & errorNumber & " " & errorText)
		signal("failed/" & docName)
	end try
	try
		with timeout of 60 seconds
			tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
				close every document saving no
			end tell
		end timeout
	end try
end repeat
logLine("done")
signal("done/all")
tell application "Finder" to shut down
