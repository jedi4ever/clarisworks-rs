-- Probe for ClarisWorks 5 clip-art libraries (make_docs.sh, no driver; CWK_EMU_INPUT holding
-- ClarisWorks.bin from fetch_clarisworks5.py): start ClarisWorks 5 from Work:in:, signal
-- "probe/ready", wait while the host drives the interface by hand over QMP (File > Library >
-- New, draw, Add, name, save into Work:out:), then copy any library saved next to the
-- application into Work:out: and shut down. ASCII only.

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
	tell application "Finder" to open file "Work:in:ClarisWorks"
	delay 20
	signal("probe/ready")
	delay 1500
on error errorText number errorNumber
	logLine("error " & errorNumber & " " & errorText)
end try
try
	tell application "Finder"
		duplicate (every file of folder "Work:in:" whose file type is "CWLi") to folder "Work:out:"
	end tell
on error errorText number errorNumber
	logLine("copy " & errorNumber & " " & errorText)
end try
signal("done/all")
tell application "Finder" to shut down
