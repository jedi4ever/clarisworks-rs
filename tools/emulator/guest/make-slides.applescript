-- Synthetic AppleWorks 6 presentations (make_docs.sh with the host driver make_slides.py and
-- CWK_EMU_INPUT holding picture.pict). AppleScript can make a presentation but not add
-- slides, text, notes or shapes, so for every spec below the job makes a new presentation,
-- signals "slides/<name>/<steps>" and waits while the host performs the steps with keys and
-- mouse gestures (make_slides.py), then saves Work:out:<name>.cwk. One thing varies per
-- document, so each stored field can be told apart. ASCII only.
property specs : {{"pres-empty", "-", 20}, {"pres-title", "text:150:140:650:220:Alpha_title", 110}, {"pres-two-slides", "text:150:140:650:220:Alpha_title,add,text:150:300:650:380:Beta_body", 240}, {"pres-notes", "text:150:140:650:220:Alpha_title,notes:Speaker_notes_one", 200}, {"pres-shape", "rect:450:420:600:520", 130}, {"pres-picture", "paste", 30}, {"pres-transition", "transition:1", 70}, {"pres-master-copy", "masters,text:150:140:650:220:Layout_words,slides,add", 220}, {"pres-background", "background,paste,background", 90}}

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
	on error errorText number errorNumber
		logLine("signal " & eventPath & " failed " & errorNumber & " " & errorText)
	end try
end signal

repeat with spec in specs
	set {docName, steps, waitTime} to spec
	try
		set pictureData to (read file "Work:in:picture.pict" from 513 as picture)
		tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
			make new document with properties {document kind:presentation document}
			activate
			-- the clipboard can only be set by the frontmost application (-619 otherwise)
			set the clipboard to pictureData
		end tell
		delay 5
		signal("slides/" & docName & "/" & steps)
		delay waitTime -- (not `seconds`: that is an AppleScript constant, 1)
		tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
			save front document in file ("Work:out:" & docName & ".cwk")
			close front document saving no
		end tell
		logLine("saved " & docName)
	on error errorText number errorNumber
		logLine("error " & docName & " " & errorNumber & " " & errorText)
		try
			tell application "Macintosh HD:AppleWorks 6:AppleWorks 6" to close every document saving no
		end try
	end try
end repeat
signal("done/all")
logLine("done")
tell application "Finder" to shut down
