-- Spike 003 probe: which commands compile and run in the runner's `run script` on
-- Mac OS 9.2.2 (AppleScript 1.8)? Each snippet is compiled separately; results go to
-- Work:out:print-log.txt.
on logLine(lineText)
	set logFile to open for access file "Work:out:print-log.txt" with write permission
	write (lineText & return) to logFile starting at eof
	close access logFile
end logLine

set snippets to {"delay 1", "size of (info for file \"Work:job.applescript\")", "tell application \"Macintosh HD:System Folder:Scripting Additions:URL Access Scripting\" to download \"http://10.0.2.101/probe/x\" to file \"Work:out:signal\" replacing yes", "tell application \"Macintosh HD:AppleWorks 6:AppleWorks 6\" to close every document saving no", "3 ≥ 2", "with timeout of 20 seconds" & return & "1" & return & "end timeout"}
set snippetIndex to 0
repeat with snippet in snippets
	set snippetIndex to snippetIndex + 1
	try
		set answer to run script (snippet as string)
		try
			logLine("snippet " & snippetIndex & " ok " & (answer as string))
		on error
			logLine("snippet " & snippetIndex & " ok")
		end try
	on error errorText number errorNumber
		logLine("snippet " & snippetIndex & " error " & errorNumber & " " & errorText)
	end try
end repeat
logLine("done")
