-- Spacing probe (make_docs.sh): can AppleScript set a paragraph's line spacing, space before
-- and after, and a paragraph's font and size in AppleWorks 6.0.4? Every step is tried on its
-- own; its result or error goes to Work:out:probe-log.txt. Records are shown through the
-- coercion error (AppleScript 1.8 cannot turn a record into text). Synthetic text only; the
-- document is saved as Work:out:probe-spacing.cwk.
property aw : "Macintosh HD:AppleWorks 6:AppleWorks 6"

on logLine(lineText)
	set logFile to open for access file "Work:out:probe-log.txt" with write permission
	write (lineText & return) to logFile starting at eof
	close access logFile
end logLine

on try_step(label, body)
	set scriptText to "tell application \"" & aw & "\"" & return & "set answer to (" & body & ")" & return & "end tell" & return & "try" & return & "return answer as string" & return & "on error m" & return & "return m" & return & "end try"
	try
		set answer to run script scriptText
		logLine("ok " & label & ": " & answer)
	on error errorText number errorNumber
		logLine("error " & label & ": " & errorNumber & " " & errorText)
	end try
end try_step

on do_step(label, body)
	try
		run script ("tell application \"" & aw & "\"" & return & body & return & "end tell")
		logLine("ok " & label)
	on error errorText number errorNumber
		logLine("error " & label & ": " & errorNumber & " " & errorText)
	end try
end do_step

set p to "paragraph 1 of text body of front document"
logLine("probe-spacing start")
do_step("new text", "make new document with properties {document kind:text document}" & return & "activate")
do_step("text", "set text body of front document to \"Alpha beta gamma delta\" & return & \"Second one\" & return & \"Third one\"")
try_step("par props", "properties of " & p)
try_step("text body props", "properties of text body of front document")
try_step("line spacing get", "line spacing of " & p)
do_step("line spacing set", "set line spacing of " & p & " to 1.5")
try_step("line spacing after", "line spacing of " & p)
do_step("spacing set", "set spacing of " & p & " to 2")
do_step("leading set", "set leading of " & p & " to 3")
try_step("space before get", "space before of " & p)
do_step("space before set", "set space before of " & p & " to 6")
do_step("space after set", "set space after of " & p & " to 4")
do_step("before spacing set", "set before spacing of " & p & " to 6")
do_step("after spacing set", "set after spacing of " & p & " to 4")
try_step("alignment get", "alignment of " & p)
do_step("alignment set", "set alignment of " & p & " to center")
try_step("left indent get", "left indent of " & p)
do_step("left indent set", "set left indent of " & p & " to 36")
try_step("first indent get", "first indent of " & p)
do_step("par font set", "set font of paragraph 2 of text body of front document to \"Arial\"")
do_step("par size set", "set size of paragraph 2 of text body of front document to 18")
try_step("par font get", "font of paragraph 2 of text body of front document")
try_step("par props after", "properties of " & p)
try_step("par 2 props", "properties of paragraph 2 of text body of front document")
do_step("save", "save front document in file \"Work:out:probe-spacing.cwk\"")
do_step("close", "close front document saving no")
logLine("probe-spacing done")
tell application "Finder" to shut down
