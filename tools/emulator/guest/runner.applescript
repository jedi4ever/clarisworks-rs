-- cwk-runner: compiled once as an applet into the Startup Items folder (setup.sh does it).
-- At every boot it runs the text script Work:job.applescript, if the host put one there,
-- and writes any error to Work:out:runner-error.txt. The job decides what to do next
-- (print documents, shut down, ...), so all automation stays plain text in the repo.
on run
	try
		set jobSource to read file "Work:job.applescript"
	on error
		return
	end try
	try
		run script jobSource
	on error errorText number errorNumber
		set logFile to open for access file "Work:out:runner-error.txt" with write permission
		write ("runner: " & errorNumber & " " & errorText & return) to logFile starting at eof
		close access logFile
	end try
end run
