# 0031. AppleWorks itself as the page oracle: Mac OS 9 in QEMU, printing to PostScript

Status: accepted (2026-12-29)

## Context

Our renderers were checked against text oracles (libmwaw) and against the 128 px preview
thumbnails AppleWorks 6 saves in its files (`docs/learnings/visual-checks.md`). The thumbnails
are window snapshots at the window's zoom, often cropped, and only exist for page 1 of
AppleWorks 6 files: they cannot settle line breaks, fonts, pagination or anything after page 1.
The only real ground truth is what AppleWorks itself prints.

## Decision

1. **Run the real application.** AppleWorks 6.0.4 (original Apple CD) on Mac OS 9.2.2 (the
   prebuilt Infinite Mac disk) in QEMU 8.2 `qemu-system-ppc -M mac99,via=pmu`, from Ubuntu
   packages, in a Docker image (`tools/emulator/`). Mac OS 9 over Mac OS X 10.4: it boots in
   about 75 s under TCG, needs no install from a DVD, and AppleWorks 6 is native there.
2. **Print, do not screenshot.** LaserWriter 8 (Generic PPD) with Destination "File",
   PostScript level 2, all fonts included; ghostscript turns each page into a 150 dpi PNG and
   a list of words with positions. The `.ps` file is written inside the guest and copied out
   of the run's disk overlay with hfsutils. (An LPR desktop printer captured by the host
   delivered one job but looped on the next: dead end, `spikes/003-automated-print`.)
3. **Repeatable, unattended.** `setup.sh` builds the ready image from an empty cache: pinned
   downloads (SHA-256 in `tools/emulator/SOURCES.md`), disk edits with hfsutils, GUI steps
   replayed from text files with colour checkpoints (numbers only, no screenshots stored),
   then a snapshot. Each print run boots a throw-away qcow2 overlay; the guest's logic is
   plain AppleScript text run by one compiled runner applet; guest and host synchronise
   through HTTP GETs inside QEMU's user network.
4. **Sandbox.** Containers run with `--network none` (QEMU's user network only reaches
   processes inside the container), as the calling user, with only the run folder mounted.
   Downloaded Mac software is never executed on Linux; disk and CD images are read as data.
5. **Licensing.** Mac OS 9 and AppleWorks 6 are Apple's copyrighted software, no longer sold
   or supported. We use them privately, to read the maintainer's own documents and public
   sample files, and never redistribute them: no Apple binaries, ROMs, disk images or
   AppleWorks output in this repository (`.gitignore`); scripts fetch them on demand into a
   cache outside it. Accepting the AppleWorks licence dialog is part of the recorded
   install. This is a grey area (abandonware); anyone running the tools must decide for
   themselves.
6. **Private documents** are printed only on the machine that holds them; their PostScript,
   page images and text stay there; reports carry counts and ids only.

## Consequences

- Full-page, every-page ground truth: page counts, line breaks, fonts and picture placement
  can be compared (`compare.sh`); the first runs found differences the thumbnails could not
  show (`docs/learnings/emulator.md`).
- About 30 to 50 s per document per emulator; several emulators run side by side.
- AppleWorks 6.0.4 is not 6.2.9: files saved by later versions may lay out slightly
  differently; the Generic PPD clips at its imageable area (30 to 33 pt margins).
- The GUI steps depend on fixed dialog positions at 1024x768; a changed disk image or
  driver version needs the checkpoints re-measured (`replay.py ... measure`).

## Addendum (2026-12-29): one demo recording in the repository

At the maintainer's request the repository carries one short demo of the pipeline:
`docs/media/emulator-demo.gif` (800 px, 10 fps, 1.5 MB, plays inline on GitHub) and the
source `docs/media/emulator-demo.mp4` (1024x768, 0.7 MB), made by `record.sh` from the public
"Annual Report" stationery. They show the Mac OS 9 and AppleWorks interface, as any screen
recording of the software does; no Apple software, disk image or ROM is included. Other
recordings, frames and print output stay on the emulator host, and no recording may show a
private document. Revisit if the repository goes public.
