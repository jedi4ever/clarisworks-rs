-- Spike 003 probe: which AppleScript print form does AppleWorks 6.0.4 accept without a dialog?
-- Needs five copies of one document as Work:in:d001..d005; each variant uses its own copy so
-- the captured LPR job titles show which variant printed. Results: Work:out:print-log.txt.
on logLine(lineText)
	set logFile to open for access file "Work:out:print-log.txt" with write permission
	write (lineText & return) to logFile starting at eof
	close access logFile
end logLine

set aw to "tell application \"Macintosh HD:AppleWorks 6:AppleWorks 6\" to "
set variants to {aw & "print alias \"Work:in:d001\"", aw & "open alias \"Work:in:d002\"" & return & aw & "print document 1", aw & "open alias \"Work:in:d003\"" & return & aw & "print window 1", aw & "print alias \"Work:in:d004\" without print dialog", "tell application \"Finder\" to print file \"Work:in:d005\""}
set variantIndex to 0
repeat with variant in variants
	set variantIndex to variantIndex + 1
	try
		run script (variant as string)
		logLine("variant " & variantIndex & " ok")
	on error errorText number errorNumber
		logLine("variant " & variantIndex & " error " & errorNumber & " " & errorText)
	end try
	try
		delay 15
	end try
end repeat
logLine("done")
