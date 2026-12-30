-- Synthetic AppleWorks 6 tables (run by cwk-runner at startup; make_docs.sh with the host
-- driver make_tables.py). For every spec below: a new word-processing document, the signal
-- "table/<name>/<rows>/<columns>/<cells>", then Table > Insert Table... The dialog blocks this
-- script; the host types the row and column counts, presses Return and types the cell texts
-- (comma-separated, Tab between cells). After a pause the document is saved as
-- Work:out:<name>.cwk. One thing varies per document, so the stored fields can be told apart.
-- ASCII only; applications by path (compiled at run time with `run script`).
property specs : {{"table-2x3-empty", 2, 3, "-"}, {"table-2x3-text", 2, 3, "a1,b1,c1,a2,b2,c2"}, {"table-3x2-text", 3, 2, "a1,b1,a2,b2,a3,b3"}, {"table-1x1-long", 1, 1, "alpha_beta_gamma_delta_epsilon_zeta_eta_theta_iota_kappa_lambda_mu"}}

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

set insertTable to "Insert Table" & (ASCII character 201)
repeat with spec in specs
	set {docName, rowCount, columnCount, cellText} to spec
	try
		tell application "Macintosh HD:AppleWorks 6:AppleWorks 6"
			make new document with properties {document kind:text document}
			activate
		end tell
		signal("table/" & docName & "/" & rowCount & "/" & columnCount & "/" & cellText)
		with timeout of 300 seconds
			tell application "Macintosh HD:AppleWorks 6:AppleWorks 6" to select menu item insertTable of menu "Table"
		end timeout
		delay 40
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
