-- Re-save and print job (ADR 0067; print_batch.sh with CWK_EMU_JOB and CWK_EMU_KEEP_SAVED=1):
-- like print-documents.applescript, but every document is first saved as an AppleWorks 6
-- document into Work:out: (a ClarisWorks file is converted on opening; the host accepts the
-- "previous version" alert), closed, opened again from there and printed. So the print shows
-- how AppleWorks 6 lays out the document it saved itself, next to the original's print.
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
				save front document in file ("Work:out:" & docName)
				close every document saving no
				open file ("Work:out:" & docName)
				set windowName to name of front document
			end tell
		end timeout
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
