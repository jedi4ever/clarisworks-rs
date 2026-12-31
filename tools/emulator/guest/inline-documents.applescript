-- Inline-graphics job (run by cwk-runner at startup, CWK_EMU_JOB; print_docs.sh prints the
-- result): for every spec file in Work:in: (made by inline_specs.py; ASCII, LF line ends) it
-- makes an AppleWorks word-processing document of short paragraphs, sets their line spacing
-- (raw code pSpa, as spacing-documents.applescript) and pastes graphics into them: each
-- object is made in a new drawing (bounds, pen width), copied, the drawing closed, and pasted
-- at an insertion point of the text, which makes it an inline graphic. Spec lines: "H<TAB>font
-- <TAB>size", "P<TAB>spacing in lines<TAB>text", "O<TAB>paragraph<TAB>word<TAB>kind<TAB>width
-- <TAB>height<TAB>pen" (kind rectangle or oval; pasted after that word), "S<TAB>paragraph<TAB>word
-- <TAB>style" (superscript or subscript; word 0 for the whole paragraph). Saves
-- Work:out:<spec name>, signals "ready", waits for the .ps, closes it.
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

on raw(code)
	return (ASCII character 199) & code & (ASCII character 200)
end raw

on setSpacing(paraIndex, spacingLines)
	if spacingLines is "1" then return
	set m to "{class:" & raw("class cMes") & ", " & raw("class vlue") & ":" & spacingLines & ", " & raw("class pMUn") & ":" & raw("constant ****Line") & "}"
	run script ("tell application \"Macintosh HD:AppleWorks 6:AppleWorks 6\" to set " & raw("class pSpa") & " of paragraph " & paraIndex & " of text body of front document to " & m)
end setSpacing

on setScript(f)
	set target to "paragraph " & item 2 of f & " of text body of front document"
	if item 3 of f is not "0" then set target to "word " & item 3 of f & " of " & target
	run script ("tell application \"Macintosh HD:AppleWorks 6:AppleWorks 6\" to set style of " & target & " to {on styles:{" & item 4 of f & "}}")
end setScript

on pasteObject(f)
	set paraIndex to (item 2 of f) as integer
	set wordIndex to (item 3 of f) as integer
	set objWidth to (item 5 of f) as number
	set objHeight to (item 6 of f) as number
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
		make new document with properties {document kind:drawing document}
		if item 4 of f is "oval" then
			set obj to make new oval at front document
		else
			set obj to make new rectangle at front document
		end if
		set bounds of obj to {100, 100, 100 + objWidth, 100 + objHeight}
	end tell
	run script ("tell application \"Macintosh HD:AppleWorks 6:AppleWorks 6\" to set " & raw("class ppwd") & " of graphic object 1 of front document to " & item 7 of f)
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
		select graphic object 1 of front document
		select menu item "Copy" of menu "Edit"
		close front document saving no
		select insertion point after word wordIndex of paragraph paraIndex of text body of front document
		select menu item "Paste" of menu "Edit"
	end tell
end pasteObject

on makeDocument(docName, specText)
	set lfChar to ASCII character 10
	set tabChar to ASCII character 9
	set headFields to {}
	set spacings to {}
	set objectSpecs to {}
	set scriptSpecs to {}
	set bodyText to ""
	repeat with specLine in splitText(specText, lfChar)
		set f to splitText(specLine as string, tabChar)
		if (count f) > 1 then
			if item 1 of f is "H" then set headFields to f
			if item 1 of f is "O" then set end of objectSpecs to f
			if item 1 of f is "S" then set end of scriptSpecs to f
			if item 1 of f is "P" then
				set end of spacings to item 2 of f
				if bodyText is not "" then set bodyText to bodyText & return
				set bodyText to bodyText & item 3 of f
			end if
		end if
	end repeat
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
		activate
		make new document with properties {document kind:text document}
		set text body of front document to bodyText
		set font of text body of front document to item 2 of headFields
		set size of text body of front document to (item 3 of headFields as integer)
	end tell
	repeat with n from 1 to count spacings
		setSpacing(n, item n of spacings)
	end repeat
	repeat with f in objectSpecs
		pasteObject(f)
	end repeat
	repeat with f in scriptSpecs
		try
			setScript(f)
		on error errorText number errorNumber
			logLine("style " & (item 2 of f) & " " & (item 3 of f) & " failed " & errorNumber)
		end try
	end repeat
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
		save front document in file ("Work:out:" & docName)
		return {name of front document, (count characters of text body of front document) as string}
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
		logLine("made " & docName & " as " & windowName & ": " & (item 2 of made) & " characters")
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
