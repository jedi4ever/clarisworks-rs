-- Synthetic ClarisWorks 5 libraries holding a painting and a picture (make_docs.sh with the
-- host driver make_library_art.py; CWK_EMU_INPUT holding ClarisWorks.bin from
-- fetch_clarisworks5.py and pict, our PICT from make_pict.py). The job starts ClarisWorks,
-- puts the picture on the clipboard from inside ClarisWorks (a background job cannot set
-- it), signals "libraries/ready", waits until the host has quit ClarisWorks, copies every
-- library saved next to the application into Work:out: and shuts down. ASCII only.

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
	set pictFile to open for access file "Work:in:pict"
	set pictData to read pictFile as picture
	close access pictFile
	tell application "Work:in:ClarisWorks" to set the clipboard to pictData
	logLine("clipboard set")
on error errorText number errorNumber
	logLine("clipboard " & errorNumber & " " & errorText)
end try
try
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
