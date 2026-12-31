-- Wrap job (run by cwk-runner at startup, CWK_EMU_JOB; print_docs.sh prints the result): for
-- every spec file in Work:in: (made by wrap_specs.py; ASCII, LF line ends) it makes an
-- AppleWorks drawing: the paragraphs are pasted (a pasted string makes a text frame), the frame
-- gets its bounds, then each object is made, sized, given its text wrap, gutter and pen width
-- and moved in front of the frame (or left behind it). Spec lines: "F<TAB>left<TAB>top<TAB>
-- right<TAB>bottom" (the frame), "O<TAB>kind<TAB>left<TAB>top<TAB>right<TAB>bottom<TAB>wrap
-- <TAB>gutter<TAB>pen<TAB>front" (kind rectangle or oval; wrap none, regular or irregular;
-- front 1 or 0), "P<TAB>text" (one paragraph each). Terms from AppleWorks 6's dictionary
-- (`text wrap` pWrp: no wrap, regular wrap, irregular wrap; `wrap gutter` pGtr; pen width
-- ppwd). Saves Work:out:<spec name>, signals "ready", waits for the .ps, closes it. Signals
-- and log as spacing-documents.applescript.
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

on frontMenu()
	-- Arrange > Move to Front (the name differs between versions: try both spellings)
	repeat with itemName in {"Move to Front", "Move To Front"}
		try
			tell application "Macintosh HD:AppleWorks 6:AppleWorks 6" to select menu item (itemName as string) of menu "Arrange"
			return itemName as string
		end try
	end repeat
	return "none"
end frontMenu

on addObject(f)
	set {l, t, r, b} to {(item 3 of f) as number, (item 4 of f) as number, (item 5 of f) as number, (item 6 of f) as number}
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
		if item 2 of f is "oval" then
			set obj to make new oval at front document
		else
			set obj to make new rectangle at front document
		end if
		set bounds of obj to {l, t, r, b}
		if item 7 of f is "regular" then set text wrap of obj to regular wrap
		if item 7 of f is "irregular" then set text wrap of obj to irregular wrap
		set wrap gutter of obj to ((item 8 of f) as integer)
		set check to (text wrap of obj as string) & " gutter " & (wrap gutter of obj as string)
	end tell
	run script ("tell application \"Macintosh HD:AppleWorks 6:AppleWorks 6\" to set " & (ASCII character 199) & "class ppwd" & (ASCII character 200) & " of " & (class of obj as string) & " 1 of front document to " & item 9 of f)
	set moved to "behind"
	if item 10 of f is "1" then
		tell application "Macintosh HD:AppleWorks 6:AppleWorks 6" to select obj
		set moved to frontMenu()
	end if
	return check & " " & moved
end addObject

on makeDocument(docName, specText)
	set lfChar to ASCII character 10
	set tabChar to ASCII character 9
	set frameSpec to {}
	set objectSpecs to {}
	set bodyText to ""
	repeat with specLine in splitText(specText, lfChar)
		set f to splitText(specLine as string, tabChar)
		if (count f) > 1 then
			if item 1 of f is "F" then set frameSpec to f
			if item 1 of f is "O" then set end of objectSpecs to f
			if item 1 of f is "P" then set bodyText to bodyText & item 2 of f & return
		end if
	end repeat
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
		activate
		make new document with properties {document kind:drawing document}
		set the clipboard to bodyText
		select menu item "Paste" of menu "Edit"
		set bounds of graphic object 1 of front document to {(item 2 of frameSpec) as number, (item 3 of frameSpec) as number, (item 4 of frameSpec) as number, (item 5 of frameSpec) as number}
	end tell
	set checks to ""
	repeat with f in objectSpecs
		set checks to checks & "; " & addObject(f)
	end repeat
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
		save front document in file ("Work:out:" & docName)
		return {name of front document, checks}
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
