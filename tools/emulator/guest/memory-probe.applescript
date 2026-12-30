-- Memory probe (run by cwk-runner at startup, like the print job): logs the machine's
-- free memory and every process's partition (AppleWorks's included) to Work:out:print-log.txt, then shuts down.
-- Run it with print_batch.sh: CWK_EMU_JOB=guest/memory-probe.applescript print_batch.sh OUT FILE
-- (FILE is any document; it is opened once so the partition is in use).
-- Finder: largest free block, and per process the partition it was given (Gestalt via
-- `computer`/`system attribute` is not available to scripts compiled with `run script`).
on logLine(lineText)
	set logFile to open for access file "Work:out:print-log.txt" with write permission
	write ((lineText as string) & return) to logFile starting at eof
	close access logFile
end logLine

on signal(eventPath)
	try
		tell application "Macintosh HD:System Folder:Scripting Additions:URL Access Scripting"
			download ("http://10.0.2.101/" & eventPath) to file "Work:out:signal" replacing yes
		end tell
	end try
end signal

on megabytes(byteCount)
	return ((byteCount div 1024) div 1024) as string
end megabytes

on logMemory(label)
	tell application "Finder"
		set freeBlock to largest free block
		set msg to (label as string) & ": largest free block " & my megabytes(freeBlock) & " MB"
		repeat with proc in (every process)
			try
				set msg to msg & "; " & ((name of proc) as string) & " " & my megabytes(total partition size of proc) & " MB"
			end try
		end repeat
	end tell
	logLine(msg)
end logMemory

try
	logMemory("before")
on error errorText number errorNumber
	logLine("error " & errorNumber & " " & errorText)
end try
tell application "Finder" to set docNames to (name of every file of folder "Work:in:") as list
try
	with timeout of 150 seconds
		tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
			open file ("Work:in:" & (item 1 of docNames))
		end tell
	end timeout
	logMemory("AppleWorks open")
on error errorText number errorNumber
	logLine("error " & errorNumber & " " & errorText)
end try
try
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6" to quit saving no
end try
logLine("done")
signal("done/all")
tell application "Finder" to shut down
