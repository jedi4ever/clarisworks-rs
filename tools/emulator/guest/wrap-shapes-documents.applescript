-- Irregular-wrap job (ADR 0064; run by cwk-runner at startup, CWK_EMU_JOB; print_docs.sh prints the
-- result): for every spec file in Work:in: (made by wrap_shapes_specs.py; ASCII, LF line ends)
-- it makes a document of the spec's K line: wp-area (a word-processing body, the objects made at
-- its drawing area, each made, sized, given its text wrap, gutter, pen width and extras, then
-- the paragraphs pasted into the body), or drawing / drawing-late (a drawing whose pasted text
-- frame is sent to the back: a drawing without linked frames does not wrap it, ADR 0067).
-- Spec lines: "F<TAB>left<TAB>top<TAB>right<TAB>bottom" (the frame), "O<TAB>kind<TAB>left<TAB>
-- top<TAB>right<TAB>bottom<TAB>wrap<TAB>gutter<TAB>pen<TAB>front[<TAB>key=value...]" (kind
-- rectangle, oval, rounded, arc, line, polygon, picture or text; wrap none, regular or
-- irregular; extras rot=degrees, radius=points, start=degrees, angle=degrees, fill=pattern,
-- pict=HEX (picture: the PICT data pasted), text=words (text frame)), "P<TAB>text" (one
-- paragraph each), "L<TAB>links" (Options > Frame Links chosen right after the document is made,
-- before any frame: the frames made then are linkable, ADR 0069). Terms from AppleWorks 6's dictionary (aete): graphic object `text wrap` pWrp,
-- `wrap gutter` pGtr, `pen width` ppwd, `rotation` prot, `fill pattern` flpt; rounded rectangle
-- `corner radius` pchd; arc `start angle` pang, `arc angle` parc; line `start point` pstp, `end
-- point` pend. Logs read-backs (class, bounds, properties) to Work:out:print-log.txt.
-- Extra prop=TERM:VALUE (draw_style_specs.py, ADR 0077) sets any other property by its
-- dictionary term or raw code, e.g. prop1=fill color:{65535, 0, 0}; each logs ok or its error.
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

on arrange(itemNames)
	set failures to ""
	repeat with itemName in itemNames
		try
			tell application "Macintosh HD:AppleWorks 6:AppleWorks 6" to select menu item (itemName as string) of menu "Arrange"
			return itemName as string
		on error errorText number errorNumber
			set failures to failures & " " & errorNumber
		end try
	end repeat
	return "none" & failures
end arrange

on aw(stepText)
	-- run one AppleWorks statement (object references as text: what make returns cannot be kept)
	return run script ("tell application \"Macintosh HD:AppleWorks 6:AppleWorks 6\"" & return & stepText & return & "end tell")
end aw

on setRaw(objRef, code, value)
	try
		aw("set " & raw(code) & " of " & objRef & " to " & value)
		return code & " ok"
	on error errorText number errorNumber
		return code & " error " & errorNumber
	end try
end setRaw

on extra(f, key)
	repeat with i from 11 to count f
		set kv to item i of f as string
		if kv starts with (key & "=") then return text ((length of key) + 2) thru -1 of kv
	end repeat
	return ""
end extra

on hexByte(h)
	set digits to "0123456789ABCDEF"
	return ((offset of (character 1 of h) in digits) - 1) * 16 + (offset of (character 2 of h) in digits) - 1
end hexByte

on pictToClipboard(hex)
	-- the PICT data as a file (a long data literal does not compile), read back as a picture
	set pictBytes to ""
	repeat with i from 1 to (length of hex) - 1 by 2
		set pictBytes to pictBytes & (ASCII character hexByte(text i thru (i + 1) of hex))
	end repeat
	set pictFile to open for access file "Work:out:pict.tmp" with write permission
	set eof of pictFile to 0
	write pictBytes to pictFile
	close access pictFile
	set pictData to read file "Work:out:pict.tmp" as picture
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6" to set the clipboard to pictData
end pictToClipboard

on paste()
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6" to select menu item "Paste" of menu "Edit"
end paste

on addObject(f, target)
	set {l, t, r, b} to {item 3 of f, item 4 of f, item 5 of f, item 6 of f}
	set objKind to item 2 of f as string
	set notes to objKind
	set classNames to {{"oval", "oval"}, {"rounded", "rounded rectangle"}, {"arc", "arc"}, {"line", "line"}, {"polygon", "polygon"}, {"rectangle", "rectangle"}}
	-- the newest object is graphic object 1 (checked by its bounds in the log)
	set objRef to "graphic object 1 of " & target
	try
		if objKind is "picture" or objKind is "text" then
			if objKind is "picture" then
				pictToClipboard(extra(f, "pict"))
			else
				tell application "Macintosh HD:AppleWorks 6:AppleWorks 6" to set the clipboard to my extra(f, "text")
			end if
			-- in a body, paste at its drawing area (a floating object), not into the text
			try
				aw("select " & target)
				set notes to notes & " selected"
			end try
			paste()
		else
			repeat with c in classNames
				-- graphic object 1 is the frontmost; a plain `make ... at` puts the new object at
				-- the back (a drawing's text frame sent back first then covered it, ADR 0067)
				if item 1 of c is objKind then
					try
						aw("make new " & item 2 of c & " at beginning of " & target)
						set notes to notes & " at beginning"
					on error
						aw("make new " & item 2 of c & " at " & target)
					end try
				end if
			end repeat
		end if
		if objKind is "line" then
			aw("set start point of " & objRef & " to {" & l & ", " & t & "}")
			aw("set end point of " & objRef & " to {" & r & ", " & b & "}")
		else
			aw("set bounds of " & objRef & " to {" & l & ", " & t & ", " & r & ", " & b & "}")
		end if
	on error errorText number errorNumber
		return notes & " make error " & errorNumber & " " & errorText
	end try
	if extra(f, "radius") is not "" then set notes to notes & "; " & setRaw(objRef, "class pchd", extra(f, "radius"))
	if extra(f, "start") is not "" then set notes to notes & "; " & setRaw(objRef, "class pang", extra(f, "start"))
	if extra(f, "angle") is not "" then set notes to notes & "; " & setRaw(objRef, "class parc", extra(f, "angle"))
	if extra(f, "fill") is not "" then set notes to notes & "; " & setRaw(objRef, "class flpt", extra(f, "fill"))
	set notes to notes & "; " & setRaw(objRef, "class ppwd", item 9 of f)
	if item 7 of f is "regular" then set notes to notes & "; " & setRaw(objRef, "class pWrp", raw("constant ****RgWr"))
	if item 7 of f is "irregular" then set notes to notes & "; " & setRaw(objRef, "class pWrp", raw("constant ****IrWr"))
	set notes to notes & "; " & setRaw(objRef, "class pGtr", item 8 of f)
	if extra(f, "rot") is not "" then set notes to notes & "; " & setRaw(objRef, "class prot", extra(f, "rot"))
	-- any further property: prop=TERM:VALUE (several prop extras each set one; errors logged)
	repeat with i from 11 to count f
		set kv to item i of f as string
		if kv starts with "prop" and kv contains "=" and kv contains ":" then
			set assignment to text ((offset of "=" in kv) + 1) thru -1 of kv
			set propTerm to text 1 thru ((offset of ":" in assignment) - 1) of assignment
			set propValue to text ((offset of ":" in assignment) + 1) thru -1 of assignment
			try
				aw("set " & propTerm & " of " & objRef & " to " & propValue)
				set notes to notes & "; " & propTerm & " ok"
			on error errorText number errorNumber
				set notes to notes & "; " & propTerm & " error " & errorNumber
			end try
		end if
	end repeat
	try
		set notes to notes & " bounds " & aw("set b to bounds of " & objRef & return & "return (item 1 of b as string) & \",\" & (item 2 of b as string) & \",\" & (item 3 of b as string) & \",\" & (item 4 of b as string)")
	end try
	try
		set notes to notes & " [" & aw("return (class of " & objRef & " as string) & \" \" & (text wrap of " & objRef & " as string) & \" \" & (count graphic objects of " & target & ")") & "]"
	end try
	return notes
end addObject

on quoted(theText)
	-- theText as an AppleScript string literal (the synthetic words have no quotes)
	return "\"" & theText & "\""
end quoted

on body(theText, frameSpec)
	-- paste theText (a new text frame), give the frame its bounds and send it to the back
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6" to set the clipboard to theText
	paste()
	try
		aw("set bounds of graphic object 1 of front document to {" & item 2 of frameSpec & ", " & item 3 of frameSpec & ", " & item 4 of frameSpec & ", " & item 5 of frameSpec & "}")
		aw("select graphic object 1 of front document")
	on error errorText number errorNumber
		return "body error " & errorNumber
	end try
	return "body " & arrange({"Move to Back", "Move To Back"})
end body

on makeDocument(docName, specText)
	-- K line: drawing (a frame of one placeholder word, the objects, then the frame's text),
	-- drawing-late (the frame's text first), wp (word-processing body; objects made at the
	-- document, the body set again after them) or wp-area (objects at its drawing area)
	set docKind to "drawing"
	set frameSpec to {}
	set objectSpecs to {}
	set bodyText to ""
	set frameLinks to false
	repeat with specLine in splitText(specText, ASCII character 10)
		set f to splitText(specLine as string, ASCII character 9)
		if (count f) > 1 then
			if item 1 of f is "K" then set docKind to item 2 of f
			if item 1 of f is "F" then set frameSpec to f
			if item 1 of f is "O" then set end of objectSpecs to f
			if item 1 of f is "P" then set bodyText to bodyText & item 2 of f & return
			if item 1 of f is "L" then set frameLinks to true
		end if
	end repeat
	set target to "front document"
	if docKind is "wp-area" then set target to "drawing area of front document"
	set checks to docKind
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
		activate
		if docKind starts with "wp" then
			make new document with properties {document kind:text document}
		else
			make new document with properties {document kind:drawing document}
		end if
	end tell
	if frameLinks then
		try
			tell application "Macintosh HD:AppleWorks 6:AppleWorks 6" to select menu item "Frame Links" of menu "Options"
			set checks to checks & "; frame links chosen"
		on error errorText number errorNumber
			set checks to checks & "; frame links error " & errorNumber
		end try
	end if
	if docKind is "drawing-late" then set checks to checks & "; " & body(bodyText, frameSpec)
	repeat with f in objectSpecs
		set checks to checks & "; " & addObject(f, target)
	end repeat
	-- the frame pasted with its text after the objects (text frame 1 is the frontmost frame, so
	-- a text object made first would take the text if it were pasted into "text frame 1")
	if docKind is "drawing" then set checks to checks & "; " & body(bodyText, frameSpec)
	-- the text pasted now, with the objects in place, is laid out around them (a string set
	-- through AppleScript stops at 255 characters; a paste does not)
	set textRef to "text body of front document"
	if docKind starts with "wp" then
		try
			tell application "Macintosh HD:AppleWorks 6:AppleWorks 6" to set the clipboard to bodyText
			aw("select " & textRef)
			paste()
			if docKind starts with "wp" then
				aw("set font of " & textRef & " to \"Helvetica\"")
				aw("set size of " & textRef & " to 12")
			end if
			set checks to checks & "; text " & aw("count characters of " & textRef)
		on error errorText number errorNumber
			set checks to checks & "; text error " & errorNumber & " " & errorText
		end try
	end if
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
