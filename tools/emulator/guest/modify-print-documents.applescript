-- Modify-and-print probe (ADR 0067; print_batch.sh with CWK_EMU_JOB): like
-- print-documents.applescript, but after opening, a document named in `newRects` (dNNN, in
-- the batch's sorted order) first has Options > Frame Links chosen when its third item is
-- "links", then gets a new rectangle with regular wrap, made through AppleScript in front of
-- everything at the bounds given (left, top, right, bottom). So a drawing shows whether its
-- text frames wrap round a wrap object in front, and whether Frame Links decides it.
-- Runs (public ClarisWorks 5 drawings): `Holiday Letter` (no linked frames), rectangles over
-- its title frames (record byte 3 0x03 and 0x13) and its body frame: no wrap; with Frame
-- Links chosen first: no wrap; `Newsletter 3` (linked frames), over a linked column: wrap,
-- with Frame Links chosen first too; `Annual Report` (linked frames), over the left of its
-- lone page-1 frame and of its linked column: both wrap. This run: drawings of several pages
-- without linked frames, `Business Plan` (d001, 6 pages) and `Direct Mail` (d002, 4 pages), a
-- rectangle over the left of each one's largest text frame.
property newRects : {{"d001", "110, 1600, 220, 1680", ""}, {"d002", "60, 1650, 160, 1720", ""}}
-- Print job (run by cwk-runner at startup). For every file in Work:in: it opens the document
-- in AppleWorks 6 and tells the host "ready"; the host (print_loop.py) then drives the print
-- dialog to Destination "File" (AppleScript `print` fails with -10000 in AppleWorks 6.0.4).
-- LaserWriter 8 saves "<window name>.ps" into Macintosh HD:AppleWorks 6:, and once that
-- file has stopped growing (or after 5 minutes) the document is closed unsaved and the next
-- one is opened. A document that fails is logged and skipped.
-- Signals: HTTP GETs to 10.0.2.101 (signal_receive.py), sent with URL Access Scripting.
-- Applications are addressed by path: this text is compiled at run time (`run script`).
-- Progress also goes to Work:out:print-log.txt.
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

on raw(code)
	return (ASCII character 199) & code & (ASCII character 200)
end raw

on aw(stepText)
	return run script ("tell application \"Macintosh HD:AppleWorks 6:AppleWorks 6\"" & return & stepText & return & "end tell")
end aw

on probeStep(docName)
	set notes to docName
	repeat with entry in newRects
		if item 1 of entry is docName then
			if item 3 of entry is "links" then
				try
					tell application "Macintosh HD:AppleWorks 6:AppleWorks 6" to select menu item "Frame Links" of menu "Options"
					set notes to notes & " frame links chosen"
				on error errorText number errorNumber
					set notes to notes & " frame links error " & errorNumber
				end try
			end if
			try
				aw("make new rectangle at beginning of front document")
				aw("set bounds of graphic object 1 of front document to {" & item 2 of entry & "}")
				aw("set " & raw("class pWrp") & " of graphic object 1 of front document to " & raw("constant ****RgWr"))
				set notes to notes & " new rectangle [" & aw("return (class of graphic object 1 of front document as string) & \" \" & (text wrap of graphic object 1 of front document as string)") & "]"
			on error errorText number errorNumber
				set notes to notes & " error " & errorNumber & " " & errorText
			end try
		end if
	end repeat
	return notes
end probeStep

tell application "Finder" to set docNames to (name of every file of folder "Work:in:") as list
logLine("start " & (count docNames))
repeat with docName in docNames
	set docName to docName as string
	signal("opening/" & docName)
	try
		with timeout of 150 seconds
			tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
				open file ("Work:in:" & docName)
				activate
				set windowName to name of front document
			end tell
		end timeout
		logLine(probeStep(docName))
		signal("ready/" & docName)
		set psSize to waitForOutput(psFolder & windowName & ".ps")
		logLine("printed " & docName & " as " & windowName & ".ps " & psSize)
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
-- Shut down cleanly: Mac OS keeps recent catalog changes in memory, so the host only sees
-- the .ps files on the disk image after a proper shutdown (QEMU then exits).
tell application "Finder" to shut down
