-- Print job (run by cwk-runner at startup): open every file in Work:in: with AppleWorks 6,
-- (addressed by path: the runner compiles this text at run time, when the Finder may not
-- know the application by name yet), print it to the default desktop printer (the LPR printer the host captures) without the
-- print dialog, close it unsaved. Progress goes to Work:out:print-log.txt.
-- At the end a one-line document "CWK-DONE" is printed: when the host receives that job
-- it knows every document before it has been spooled.
on logLine(lineText)
	set logFile to open for access file "Work:out:print-log.txt" with write permission
	write (lineText & return) to logFile starting at eof
	close access logFile
end logLine

set inFolder to "Work:in:"
tell application "Finder" to set docNames to (name of every file of folder inFolder) as list
logLine("start " & (count docNames))
repeat with docName in docNames
	set docPath to inFolder & docName
	try
		tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
			open file docPath
			print front document
			close front document saving no
		end tell
		logLine("printed " & docName)
	on error errorText number errorNumber
		logLine("error " & docName & " " & errorNumber & " " & errorText)
	end try
end repeat
try
	tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
		make new document with properties {document kind:text document}
		set text body of front document to "CWK-DONE"
		print front document
		close front document saving no
	end tell
on error errorText number errorNumber
	logLine("error done-marker " & errorNumber & " " & errorText)
end try
logLine("done")
