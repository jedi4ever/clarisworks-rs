-- Synthetic ClarisWorks 5 clip-art libraries (make_docs.sh with the host driver
-- make_libraries.py; CWK_EMU_INPUT holding ClarisWorks.bin from fetch_clarisworks5.py).
-- ClarisWorks 5 cannot script libraries, so the job starts it from Work:in:, signals
-- "libraries/ready" and waits until the host has built the libraries and quit ClarisWorks;
-- then it copies every library (file type CWLi) saved next to the application into
-- Work:out: and shuts down. ASCII only.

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
	signal("libraries/ready")
	delay 60
	repeat 150 times
		tell application "Finder" to set stillRunning to exists process "ClarisWorks"
		if not stillRunning then exit repeat
		delay 10
	end repeat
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
