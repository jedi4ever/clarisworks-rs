# Spike 003: automated print

Question: can AppleWorks 6 print every page of a document to a file (PostScript or PDF) in
the emulator, for a batch of documents, without a human?

## Setup so far

- AppleWorks 6.0.4 installed from the original Apple CD (archive.org item Z691-2722-A) with
  its Installer VISE installer (GUI, recorded in `tools/emulator/steps/install-appleworks.txt`).
  The CD holds only the compressed installer archive, so copying the application with
  hfsutils instead of running the installer is not possible.
- First launch asks for a name/organisation (typed once, then the image is snapshotted).

## Attempt A: LPR desktop printer captured by the host (dead end)

Desktop Printer Utility > LaserWriter 8 > "Printer (LPR)" at 10.0.2.100, queue `cwk`;
QEMU `guestfwd=tcp:10.0.2.100:515-cmd:python3 lpd_receive.py` hands each connection to a
small RFC 1179 receiver in the container.

Evidence (packet capture with QEMU `filter-dump`, `CWK_EMU_PCAP=1`):

```text
guest -> lpd  \x02cwk\n            (receive job)     lpd -> guest \x00
guest -> lpd  \x0240 cfA308\n      (control file)    lpd -> guest \x00
guest -> lpd  \x0240 cfA308\n      (same line again) lpd -> guest \x00
guest -> lpd  \x0240 cfA308\n      ... then nothing; the queue shows "377.6 KB left to send"
```

Every acknowledgement makes the Mac resend the control-file subcommand line; it never sends
the 40 bytes of the control file. Not acknowledging the repeat leaves it waiting too. The
desktop printer verifies the address ("The printer is located at 10.0.2.100"), so the
network path works; the LPR dialogue does not. Spent about 40 minutes; stopped (time-box).

## Attempt B: AppleScript `print` without a dialog

| Form (AppleWorks 6.0.4) | Result |
|---|---|
| `open file …` then `print front document` | error -10000 "Can't continue" |
| `print alias "Work:in:d001"` | error -10000 |
| `print document 1` / `print window 1` | error -10000 |
| `print alias … without print dialog` | error -10000 |
| Finder `print file …` | no error, but nothing printed |

(probe: `probe-print.applescript`, run by the runner, results in its log). Untested whether
the errors come from the LPR printer state; retried below with a File destination.

## Verdict: pending (see the sections that follow)
