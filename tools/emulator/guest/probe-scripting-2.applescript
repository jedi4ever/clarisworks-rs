-- Scripting probe 2: dictionary terms for tables, menus, styles, fields and slides.
-- Records are shown through the coercion error ("Can't make {...} into type string"), since
-- AppleScript 1.8 cannot turn a record into text. Log: Work:out:probe-log.txt.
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

set ell to ASCII character 201
logLine("probe2 start")
do_step("new text", "make new document with properties {document kind:text document}" & return & "activate")
do_step("text", "set text body of front document to \"Alpha beta gamma\" & return & \"Second\"")
try_step("doc props", "properties of front document")
try_step("par props", "properties of paragraph 1 of text body of front document")
try_step("char props", "properties of character 1 of text body of front document")
try_step("text body props", "properties of text body of front document")
try_step("menus", "name of every menu")
try_step("table items", "name of every menu item of menu \"Table\"")
try_step("format items", "name of every menu item of menu \"Format\"")
try_step("insert items", "name of every menu item of menu \"Insert\"")
do_step("select insert table", "select menu item (\"Insert Table\" & (ASCII character 201)) of menu \"Table\"")
do_step("select insert table 2", "select menu item \"Insert Table" & ell & "\" of menu \"Format\"")
do_step("make table 1", "make new table at end of text body of front document")
do_step("make table 2", "make new table at front document")
do_step("make table 3", "make new table at insertion point 1 of text body of front document")
try_step("table count", "count of tables of front document")
try_step("table props", "properties of table 1 of front document")
try_step("cell props", "properties of cell 1 of table 1 of front document")
try_step("styles", "every style of front document")
try_step("style sheet", "every text style of front document")
do_step("save text", "save front document in file \"Work:out:probe2-text.cwk\"")
do_step("close", "close front document saving no")
do_step("new db", "make new document with properties {document kind:database document}")
do_step("make field", "make new field at front document")
try_step("field props", "properties of field 1 of front document")
try_step("record count", "count of records of front document")
do_step("close db", "close front document saving no")
do_step("new slides", "make new document with properties {document kind:presentation document}")
try_step("slides props", "properties of front document")
try_step("slide count", "count of slides of front document")
do_step("close slides", "close front document saving no")
logLine("probe2 done")
tell application "Finder" to shut down
