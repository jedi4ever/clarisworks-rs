-- Spacing probe 2 (make_docs.sh): set line spacing (pSpa), space before (pSpB) and after (pSpA)
-- as AppleWorks's measurement records {cMes, vlue, pMUn} (probe-spacing.applescript showed
-- them), one variant per paragraph, read each back, save Work:out:probe-spacing-2.cwk.
-- ASCII only: raw event codes are built at run time (ASCII 199/200 are the chevrons).
property aw : "Macintosh HD:AppleWorks 6:AppleWorks 6"

on logLine(lineText)
	set logFile to open for access file "Work:out:probe-log.txt" with write permission
	write (lineText & return) to logFile starting at eof
	close access logFile
end logLine

on try_step(label, stepText)
	set scriptText to "tell application \"" & aw & "\"" & return & "set answer to (" & stepText & ")" & return & "end tell" & return & "try" & return & "return answer as string" & return & "on error m" & return & "return m" & return & "end try"
	try
		set answer to run script scriptText
		logLine("ok " & label & ": " & answer)
	on error errorText number errorNumber
		logLine("error " & label & ": " & errorNumber & " " & errorText)
	end try
end try_step

on do_step(label, stepText)
	try
		run script ("tell application \"" & aw & "\"" & return & stepText & return & "end tell")
		logLine("ok " & label)
	on error errorText number errorNumber
		logLine("error " & label & ": " & errorNumber & " " & errorText)
	end try
end do_step

on raw(code)
	return (ASCII character 199) & code & (ASCII character 200)
end raw

on parRef(n)
	return "paragraph " & n & " of text body of front document"
end parRef

on measureRecord(v, unitCode)
	return "{class:" & raw("class cMes") & ", " & raw("class vlue") & ":" & v & ", " & raw("class pMUn") & ":" & raw("constant ****" & unitCode) & "}"
end measureRecord

on setAndRead(n, propCode, v, unitCode)
	do_step("p" & n & " set " & propCode & " " & v & " " & unitCode, "set " & raw("class " & propCode) & " of " & parRef(n) & " to " & measureRecord(v, unitCode))
	try_step("p" & n & " read " & propCode, raw("class " & propCode) & " of " & parRef(n))
end setAndRead

logLine("probe-spacing-2 start")
do_step("new text", "make new document with properties {document kind:text document}" & return & "activate")
set bodyText to ""
repeat with i from 1 to 16
	set bodyText to bodyText & "Para " & i & " text" & return
end repeat
do_step("text", "set text body of front document to \"" & bodyText & "end\"")
setAndRead(1, "pSpa", "1.5", "Line")
setAndRead(2, "pSpa", "2", "Line")
setAndRead(3, "pSpa", "1.25", "Line")
setAndRead(4, "pSpa", "20", " Pt ")
setAndRead(5, "pSpa", "8", " Pt ")
setAndRead(6, "pSpB", "6", " Pt ")
setAndRead(6, "pSpA", "1", "Line")
setAndRead(7, "pSpa", "0.5", "Inch")
setAndRead(8, "pSpa", "0.5", " In ")
setAndRead(9, "pSpa", "10", " mm ")
setAndRead(10, "pSpa", "1", " cm ")
setAndRead(11, "pSpa", "2", "Pica")
setAndRead(12, "pSpa", "2", " Pi ")
setAndRead(13, "pSpa", "3", "Line")
setAndRead(14, "pSpa", "2.5", "Line")
do_step("p15 set vlue only", "set " & raw("class vlue") & " of " & raw("class pSpa") & " of " & parRef(15) & " to 2")
try_step("p15 read", raw("class pSpa") & " of " & parRef(15))
setAndRead(16, "pSpa", "13.5", " Pt ")
do_step("save", "save front document in file \"Work:out:probe-spacing-2.cwk\"")
do_step("close", "close front document saving no")
logLine("probe-spacing-2 done")
tell application "Finder" to shut down
