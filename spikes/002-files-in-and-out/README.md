# Spike 002: files in and out

Question: can the host put documents (with Mac type/creator codes) and scripts into the guest,
and get results back, without network shares and without running Mac code on Linux?

## Approach

- A second disk `data.img` ("Work"): the same partition map + driver header as the system
  disk (`apm.py blank`), formatted with `hformat`, filled with `hcopy -r` (raw data fork) and
  `hattrib -t CWWP -c BOBO`, read back with `hcopy` after the emulator stops.
- The system disk is edited the same way before the first boot (`prepare_system.sh`): enable
  LaserWriter 8 and the desktop printing extensions, remove Stickies and the web/mail apps.
- Automation in the guest: one AppleScript applet, `cwk-runner`, in the Startup Items folder.
  At every boot it reads `Work:job.applescript` (plain text from the repo) and runs it with
  `run script`, so all guest logic stays text in `tools/emulator/guest/`.

## Results

- Documents copied with hfsutils open in AppleWorks 6 (type CWWP/BOBO set by `hattrib`;
  AppleWorks opens drawings and spreadsheets typed CWWP just as well).
- `hcopy -t` turns LF into CR but does not convert UTF-8: a `¬` in a script became two bytes;
  scripts are now encoded to Mac Roman before copying (`print_docs.sh`).
- A script compiled at run time (`run script`) addressed `application "AppleWorks 6"` and got
  the "Where is AppleWorks 6?" dialog; addressing it by path
  (`application "Macintosh HD:AppleWorks 6:AppleWorks 6"`) works.
- The log the job writes (`Work:out:print-log.txt`) is read back with `hcopy -t` after the run.
- Creating the applet needs the GUI once (Script Editor > Save As > Application); the text is
  `guest/runner.applescript`, the clicks are recorded in `tools/emulator/steps/`.

## Verdict: VALIDATED

### What worked

- HFS data disks built and read with hfsutils; the runner applet; plain-text jobs.

### What didn't

- Nothing blocking; see the encoding and by-path pitfalls above.

### Surprises

- The QEMU overlay (qcow2 on the ready image) keeps every run disposable: a killed emulator
  never damages the ready image.

### Recommendation

Keep all guest logic in text jobs started by the runner; never edit the ready image.
