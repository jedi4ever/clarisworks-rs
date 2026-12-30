-- Metrics job (run by cwk-runner at startup, CWK_EMU_JOB): for every spec file in Work:in:
-- (one line "font<TAB>size<TAB>style<TAB>count", ASCII; made by metrics_specs.py) it makes
-- a new AppleWorks word-processing document holding only synthetic text: "I" count+2 times,
-- "I" + count spaces + "I", then for each Mac Roman code 0x21-0xFF "I" + that character
-- count times + "I", and the "I" line again, one paragraph each, in the given font, size and
-- style. It saves the document as Work:out:<spec name> (so the window, and LaserWriter's
-- file, are named after it), tells the host "ready" (print_loop.py prints it to a file),
-- waits for the .ps and closes the document. glyph_advances.py reads the advances and line
-- heights off the printed pages. Signals and log as print-documents.applescript; "making"
-- comes before the slow part (print_loop.py has no time limit for it).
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

on repeated(itemText, n)
	set out to ""
	repeat n times
		set out to out & itemText
	end repeat
	return out
end repeated

on bodyChunks(n)
	-- AppleWorks keeps only the first 255 characters of a string it is sent, so the text goes
	-- in as chunks of whole paragraphs under that.
	set paragraphList to {repeated("I", n + 2) & return, "I" & repeated(" ", n) & "I" & return}
	repeat with code from 33 to 255
		set end of paragraphList to "I" & repeated(ASCII character code, n) & "I" & return
	end repeat
	set end of paragraphList to repeated("I", n + 2)
	set chunks to {}
	set chunk to ""
	repeat with paragraphText in paragraphList
		if (length of chunk) + (length of paragraphText) > 250 then
			set end of chunks to chunk
			set chunk to ""
		end if
		set chunk to chunk & paragraphText
	end repeat
	set end of chunks to chunk
	return chunks
end bodyChunks

on makeDocument(docName, fontName, fontSize, styleName, n)
	-- "set after text body" puts the text in front of the document's text (measured), so the
	-- last chunk goes in first and every earlier one in front of it.
	set chunks to reverse of bodyChunks(n)
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
		activate
		make new document with properties {document kind:text document}
		set text body of front document to item 1 of chunks
		repeat with chunk in rest of chunks
			set after text body of front document to (chunk as string)
		end repeat
		set font of text body of front document to fontName
		set size of text body of front document to fontSize
		if styleName is "bold" then set style of text body of front document to {on styles:{bold}}
		if styleName is "italic" then set style of text body of front document to {on styles:{italic}}
		if styleName is "bolditalic" then set style of text body of front document to {on styles:{bold, italic}}
		save front document in file ("Work:out:" & docName)
		set check to (count characters of text body of front document) as string
		set check to check & " characters, " & (font of character 1 of text body of front document)
		return {name of front document, check}
	end tell
end makeDocument

tell application "Finder" to set docNames to (name of every file of folder "Work:in:") as list
logLine("start " & (count docNames))
set tabChar to ASCII character 9
repeat with docName in docNames
	set docName to docName as string
	signal("making/" & docName)
	try
		set spec to read file ("Work:in:" & docName)
		set AppleScript's text item delimiters to tabChar
		set fields to text items of spec
		set AppleScript's text item delimiters to ""
		with timeout of 300 seconds
			set made to makeDocument(docName, item 1 of fields, (item 2 of fields) as integer, item 3 of fields, (item 4 of fields) as integer)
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
