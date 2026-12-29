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

(probe: `probe-print.applescript`, run by the runner, results in its log). Not retested with a
File-destination default printer: attempt C made it unnecessary.

## Attempt C: drive the print dialog, Destination "File" (kept)

The guest script opens each document and signals "ready" over HTTP; the host
(`tools/emulator/print_loop.py`) presses Cmd-P, sets the Destination popup to "File", checks
the popup by its colour, clicks Save and accepts the proposed name. The guest waits until
`<window>.ps` stops growing, closes the document and goes on; at the end it shuts the Mac down
so the disk is consistent, and the host copies the `.ps` files out.

- One job of 386,638 bytes did arrive once through the LPR route of attempt A (after a
  receiver change), but the next one looped again: the File destination is the route kept,
  because the guest itself can see when the file is complete and nothing depends on a network
  dialogue.
- Robustness: alerts are recognised by their OK button and accepted; anything else that stalls
  gets a screenshot and Escape; a document that hangs AppleWorks ends its batch at the
  timeout, and a second pass reprints every unprinted file alone.
- `probe-syntax.applescript`: AppleScript 1.8 compiled `≥` (Mac Roman) as an error; job
  scripts are ASCII.

Result over the public corpus (349 files, 8 emulators): 341 printed (1,973 pages), 8 failed
(no PostScript came out: one dexvert file, five stationery memo/checklist/index files, two
teacurran style-sheet test files; not yet diagnosed); median 42 s per document.

## Verdict: VALIDATED

AppleWorks 6 prints every page of a batch to PostScript unattended. Recommendation: keep the
File destination; never rely on AppleScript `print` or LPR in AppleWorks 6.0.4.
