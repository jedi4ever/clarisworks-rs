-- Probe for GUI-made presentations (make_docs.sh, no driver): make a new presentation,
-- (Work:in:picture.pict, if given, goes on the clipboard first) signal "probe/ready", then wait while the host drives the interface by hand over QMP,
-- save it as Work:out:probe.cwk and shut down. ASCII only.

on logLine(lineText)
	set logFile to open for access file "Work:out:make-log.txt" with write permission
	write (lineText & return) to logFile starting at eof
	close access logFile
end logLine

on signal(eventPath)
	try
		tell application "Macintosh HD:System Folder:Scripting Additions:URL Access Scripting"
			download ("http://10.0.2.101/" & eventPath) to file "Work:out:signal" replacing yes
		end tell
	end try
end signal

try
	try
		set the clipboard to (read file "Work:in:picture.pict" from 513 as picture)
	on error errorText number errorNumber
		logLine("no picture " & errorNumber & " " & errorText)
	end try
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
		make new document with properties {document kind:presentation document}
		activate
	end tell
	signal("probe/ready")
	delay 1500
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
		save front document in file "Work:out:probe.cwk"
		close front document saving no
	end tell
	logLine("saved probe")
on error errorText number errorNumber
	logLine("error " & errorNumber & " " & errorText)
end try
signal("done/all")
tell application "Finder" to shut down
