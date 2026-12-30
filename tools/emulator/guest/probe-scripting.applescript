-- Scripting probe (run by cwk-runner at startup): which AppleWorks 6 commands can make the
-- synthetic documents the format work needs (styles, tables, database pictures, slides)?
-- Every step is tried on its own and its result or error goes to Work:out:probe-log.txt; the
-- documents that could be made are saved into Work:out: (make_docs.sh copies them out).
-- ASCII only, applications by path (compiled at run time with `run script`).
property aw : "Macintosh HD:AppleWorks 6:AppleWorks 6"

on logLine(lineText)
	set logFile to open for access file "Work:out:probe-log.txt" with write permission
	write (lineText & return) to logFile starting at eof
	close access logFile
end logLine

on try_step(label, scriptText)
	try
		set answer to run script scriptText
		try
			logLine("ok " & label & ": " & (answer as string))
		on error
			logLine("ok " & label)
		end try
	on error errorText number errorNumber
		logLine("error " & label & ": " & errorNumber & " " & errorText)
	end try
end try_step

on tellAw(body)
	return "tell application \"" & aw & "\"" & return & body & return & "end tell"
end tellAw

logLine("probe start")
try_step("kinds", tellAw("return document kind of every document"))
try_step("new text", tellAw("make new document with properties {document kind:text document}" & return & "return name of front document"))
try_step("new wp", tellAw("make new document with properties {document kind:word processing document}" & return & "return name of front document"))
try_step("doc props", tellAw("return properties of front document"))
try_step("text body", tellAw("set text body of front document to \"Alpha beta gamma\" & return & \"Second line\"" & return & "return count of paragraphs of text body of front document"))
try_step("font", tellAw("set font of word 1 of text body of front document to \"Helvetica\"" & return & "return font of word 1 of text body of front document"))
try_step("size", tellAw("set size of word 2 of text body of front document to 18"))
try_step("style bold", tellAw("set style of word 3 of text body of front document to bold"))
try_step("text style", tellAw("set text style of word 3 of text body of front document to {on styles:{italic}}"))
try_step("paragraph props", tellAw("return properties of paragraph 1 of text body of front document"))
try_step("char props", tellAw("return properties of character 1 of text body of front document"))
try_step("named style count", tellAw("return count of styles of front document"))
try_step("named styles", tellAw("return name of every style of front document"))
try_step("apply style", tellAw("set style name of paragraph 2 of text body of front document to \"Body\""))
try_step("table count", tellAw("return count of tables of front document"))
try_step("make table", tellAw("make new table at end of text body of front document with properties {row count:2, column count:2}"))
try_step("do menu", tellAw("do menu menu item \"Insert Table...\" of menu \"Table\""))
try_step("select menu", tellAw("select menu item \"Insert Table...\" of menu \"Table\""))
try_step("save text", tellAw("save front document in file \"Work:out:probe-text.cwk\""))
try_step("close", tellAw("close front document saving no"))
try_step("new db", tellAw("make new document with properties {document kind:database document}" & return & "return name of front document"))
try_step("db field", tellAw("make new field at end of front document with properties {name:\"Photo\", field type:multimedia field}"))
try_step("db fields", tellAw("return name of every field of front document"))
try_step("save db", tellAw("save front document in file \"Work:out:probe-db.cwk\""))
try_step("close db", tellAw("close front document saving no"))
try_step("new slides", tellAw("make new document with properties {document kind:presentation document}" & return & "return name of front document"))
try_step("save slides", tellAw("save front document in file \"Work:out:probe-slides.cwk\""))
try_step("close slides", tellAw("close front document saving no"))
logLine("probe done")
tell application "Finder" to shut down
