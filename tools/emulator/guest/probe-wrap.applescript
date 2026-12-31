-- Text-wrap probe (make_docs.sh): in a drawing, paste text (a pasted string makes a text frame),
-- size the frame, put a rectangle in front of it with text wrap set (terms from AppleWorks 6's
-- dictionary: `text wrap` pWrp, enum eWrp: no wrap NoWr, regular wrap RgWr, irregular wrap
-- IrWr; `wrap gutter` pGtr), log read-backs, save Work:out:probe-wrap-5.cwk.
-- ASCII only: raw codes are built at run time (ASCII 199/200).
property aw : "Macintosh HD:AppleWorks 6:AppleWorks 6"

on logLine(lineText)
	set logFile to open for access file "Work:out:probe-log.txt" with write permission
	write (lineText & return) to logFile starting at eof
	close access logFile
end logLine

on try_step(label, stepText)
	set scriptText to "tell application \"" & aw & "\"" & return & "with timeout of 20 seconds" & return & "set answer to (" & stepText & ")" & return & "end timeout" & return & "end tell" & return & "try" & return & "return answer as string" & return & "on error m" & return & "try" & return & "return answer as number" & return & "on error m2" & return & "return m2" & return & "end try" & return & "end try"
	try
		set answer to run script scriptText
		logLine("ok " & label & ": " & answer)
	on error errorText number errorNumber
		logLine("error " & label & ": " & errorNumber & " " & errorText)
	end try
end try_step

on do_step(label, stepText)
	try
		run script ("tell application \"" & aw & "\"" & return & "with timeout of 20 seconds" & return & stepText & return & "end timeout" & return & "end tell")
		logLine("ok " & label)
	on error errorText number errorNumber
		logLine("error " & label & ": " & errorNumber & " " & errorText)
	end try
end do_step

on raw(code)
	return (ASCII character 199) & code & (ASCII character 200)
end raw

set g1 to "graphic object 1 of front document"
set g2 to "graphic object 2 of front document"
set paraText to "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu nu xi omicron pi rho sigma tau upsilon phi chi psi omega"
set bodyText to ""
repeat with i from 1 to 6
	set bodyText to bodyText & "q" & i & " " & paraText & return
end repeat
logLine("probe-wrap-5 start")
do_step("new drawing", "make new document with properties {document kind:drawing document}" & return & "activate")
do_step("clipboard", "set the clipboard to \"" & bodyText & "\"")
do_step("paste", "select menu item \"Paste\" of menu \"Edit\"")
try_step("count 1", "count graphic objects of front document")
try_step("class 1", "class of " & g1)
try_step("props 1", "properties of " & g1)
do_step("frame bounds", "set bounds of " & g1 & " to {72, 72, 400, 400}")
try_step("frame bounds read", "bounds of " & g1)
do_step("make rect", "make new rectangle at front document")
try_step("count 2", "count graphic objects of front document")
try_step("class g1", "class of " & g1)
try_step("class g2", "class of " & g2)
do_step("rect bounds", "set bounds of " & g1 & " to {150, 100, 250, 200}")
try_step("rect bounds read", "bounds of " & g1)
do_step("wrap term", "set text wrap of " & g1 & " to regular wrap")
try_step("wrap read 1", "text wrap of " & g1)
do_step("wrap raw", "set " & raw("class pWrp") & " of " & g1 & " to " & raw("constant ****RgWr"))
try_step("wrap read 2", "text wrap of " & g1)
do_step("gutter term", "set wrap gutter of " & g1 & " to 12")
try_step("gutter read", "wrap gutter of " & g1)
try_step("props g1", "properties of " & g1)
try_step("props g2", "properties of " & g2)
do_step("save", "save front document in file \"Work:out:probe-wrap-5.cwk\"")
do_step("close all", "close every document saving no")
logLine("probe-wrap-5 done")
tell application "Finder" to shut down
