# Emulator: AppleWorks 6 prints the ground truth

What we learned running the real AppleWorks 6 in an emulator to get its own printed pages
(ADR 0031, `tools/emulator/README.md`, spikes 001 to 004). Machine: x86-64 Linux, 24 cores,
Docker, no root, no KVM for PowerPC.

## What boots, and how fast

| Item | Fact | Source |
|---|---|---|
| Emulator | QEMU 8.2.2 `qemu-system-ppc -M mac99,via=pmu -m 512` from Ubuntu 24.04 packages (needs the `seabios` package for `vgabios-stdvga.bin`) | spike 001 |
| System | Infinite Mac's prebuilt "Mac OS 9.2.2 HD": a bare HFS volume, 300 MB, 55 MB free | `fetch_infinite_mac_disk.py` |
| Boot fix 1 | OpenBIOS only finds `tbxi` in a partitioned disk (`No valid state has been set by load or init-program` otherwise) | spike 001 |
| Boot fix 2 | the Mac OS ROM then needs Apple's ATA driver partition (flashing `?` disk otherwise); Infinite Mac's `Device Image Header (All Drivers).hda` provides it (`apm.py`) | spike 001 |
| Boot time | about 75 s to the Finder; shut down via Special > Shut Down exits QEMU with 0 | timings |
| Mouse | `usb-tablet` is ignored by Mac OS 9; `usb-mouse` moves are accelerated (0.2x to 0.6x), so `pointer.py` finds the arrow in a screendump and corrects (1 px, about 2 s per click) | spike 001 |
| Menus and popups | open-and-choose must happen in one QMP session (a sticky popup chosen from a later `docker exec` is ignored) | setup |
| Debug | QMP allows one client; `boot.sh` opens a second socket (`qmp-debug.sock`) for screenshots while a script drives the first | print runs |

## Files in and out

- A second HFS disk built with hfsutils carries documents (`hcopy -r`, `hattrib -t CWWP -c
  BOBO`) and the job script; results come back with `hcopy` after the guest shut down. Mac
  OS keeps catalog changes in memory: a disk read while the guest still runs (or after a
  kill) misses new files, so every run ends with the Finder's `shut down`.
- `hcopy -t` converts LF to CR but not UTF-8: scripts are encoded to Mac Roman first;
  AppleScript 1.8 still rejected `≥` (compiled as a script error -1753), so job scripts stay
  ASCII.
- Code compiled at run time (`run script`) must address applications by path
  (`application "Macintosh HD:AppleWorks 6:AppleWorks 6"`); by name it asked "Where is
  AppleWorks 6?".
- Guest to host signals: URL Access Scripting `download "http://10.0.2.101/..."`, which
  QEMU's user network hands to `signal_receive.py` (`guestfwd ... cmd:`), all inside the
  container started with `--network none`.

## Installing AppleWorks, repeatably

- The original Apple CD (archive.org Z691-2722-A, AppleWorks 6.0.4) is a MODE1/2352 BIN/CUE;
  `bchunk` gives an HFS ISO that QEMU mounts as a CD. The CD holds an Installer VISE archive,
  so the application cannot be copied off with hfsutils: the installer must run (Easy
  Install, about 50 MB; the web and mail apps are deleted from the system disk first to make
  room).
- `setup.sh` replays four recorded GUI sessions (`steps/*.txt`, colour checkpoints) and
  snapshots `ready.img`. Timings (seconds, cumulative, `setup/timings.txt`): with a full
  cache 496 (install 145, runner applet 89, printer 106, print options 153); from an empty
  cache the downloads took 479 more. Two clean runs from a fresh `CWK_EMU_HOME` reached the
  ready image unattended; one run on a host busy with other emulators (load about 12) failed at a pointer
  move (the guest lagged behind the moves), fixed by retrying `goto` after a pause, and the
  rerun under the same load took 573 s. The snapshots are not byte-identical (dates, caches).

## Printing

| Route | Result |
|---|---|
| AppleScript `print` (any form) in AppleWorks 6.0.4 | error -10000 "Can't continue"; Finder `print` does nothing |
| LPR desktop printer, host receiver via `guestfwd` | the client resends the control-file line and stalls; one job came through once; dropped (DEAD-ENDS) |
| LaserWriter 8 "Destination: File" | **kept**: PostScript level 2, all fonts included (TrueType as Type 42), `<window>.ps` in the AppleWorks folder; the guest sees when the file stops growing; the host copies it out of the overlay |

- The Destination popup is not part of "Save Settings": `print_loop.py` sets it for every
  document and checks the popup's colour before clicking Save.
- Alerts seen while printing the public corpus: "This document was created by a previous
  version of AppleWorks" (opening ClarisWorks 4/5 files; the window name gets ` [v6.0]`) and
  "Some margins are smaller than the minimum allowed by the printer" (the Generic PPD's
  imageable area is 30 to 33 pt from the edges). Both are accepted with Return, only when the
  alert's OK button is on screen: an earlier blind Return typed new lines into a document.
- LaserWriter writes a landscape page as portrait media with the drawing turned 90 degrees;
  `compare_pages.py` turns it back.
- About 30 to 50 s per document (open, print dialog, spooling to the file), plus 90 s per
  boot; 8 emulators side by side load the 24-core machine to about 9.

## Comparison with `cwk pdf` (first results, public corpus)

349 public files (`corpus/files`, copied to the emulator host): AppleWorks printed 341 (1,973
pages), 8 gave no PostScript (not yet diagnosed). `compare.sh` with `cwk` built from this branch after merging main 572d5b3:

| Kind (`cwk info`) | Docs | Same page count | AppleWorks more | Ours more | Mean layout diff | Words found |
|---|---|---|---|---|---|---|
| Word processing | 151 | 148 | 1 | 2 | 0.151 | 0.973 |
| Drawing | 95 | 68 | 24 | 3 | 0.158 | 0.645 |
| Spreadsheet | 50 | 35 | 13 | 2 | 0.604 | 0.217 |
| Database | 44 | 8 | 7 | 29 | 0.690 | 0.232 |
| Painting | 1 | 1 | 0 | 0 | 0.000 | 1.000 |

(layout: tools/visual darkness-map difference of the full pages, 0 = same; words: share of
AppleWorks's words found in the same order on our page; 1,535 page pairs scored.)

What it shows, which the thumbnails could not:

- Word processing is close: page counts agree for 148 of 151 and 97 % of the words land on
  the same page in the same order.
- Presentation-style drawings (the "Slide" and style stationery) print 4 pages in AppleWorks,
  matching the page grid stored in the file, where we write 1 (to check: probably only the
  first page of the drawing grid is laid out).
- Spreadsheets: AppleWorks prints more pages for 13 of 50 (up to 20 where we write 1 to 16);
  few words are found in order (0.22), likely because AppleWorks paginates the cell range
  differently (to investigate page by page).
- Databases: our page counts are higher for 29 of 44 and AppleWorks's often 1 (it prints its
  current layout and view; to investigate which).
- 301 of 341 documents print exactly the page grid stored in the file (`cwk info`
  "pages: N across x M down"): it is a good predictor except for spreadsheets and databases.

`compare_report.py OUT_DIR` prints these lists (`--ids-only` for private sets).

## Demo video

`record.sh CWK DOCUMENT [OUT_DIR]` prints one document while `capture.py` takes a QMP
`screendump` (PNG) of the guest every 0.2 s through the second QMP socket; `video.py` turns the
frames into an ffmpeg concat list (boot and unchanged frames 10 times faster, from the
"opening" signal to 3 s after "printed" at real speed) and adds a 4 s closing frame with
AppleWorks's printed page 1 next to our `cwk pdf` page 1; ffmpeg (in the `cwk-emu` image)
encodes H.264 yuv420p at 1024x768 and a poster JPEG (the print dialog). With the public
"Annual Report" stationery: 44 s, 0.7 MB, about 4 min to make. Raw videos and frames stay on
the emulator host; the one committed demo is `docs/media/emulator-demo.gif` (and `.mp4`), made
from that public stationery (ADR 0031 addendum). Rebuild the GIF from the MP4 with:

```sh
ffmpeg -i demo.mp4 -vf "fps=10,scale=800:-1:flags=lanczos,split[a][b];\
[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle" \
  docs/media/emulator-demo.gif
```
