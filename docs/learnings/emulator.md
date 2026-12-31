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
pages), 8 gave no PostScript (see "Memory, landscape pages and paper"). `compare.sh` with `cwk` built from this branch after merging main 572d5b3:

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

## Synthetic metrics documents (ADR 0046)

To measure the Mac's own glyph advances and line heights, AppleWorks makes the documents
itself, from AppleScript, and prints them with the normal print loop:

- `metrics_specs.py SPECS FONTS SIZES STYLES` writes one spec file per font, size and style
  (`font<TAB>size<TAB>style<TAB>count`, ASCII); `print_docs.sh SPECS OUT` with
  `CWK_EMU_JOB=tools/emulator/guest/metrics-documents.applescript` copies them onto the Work
  disk as the "documents". The job reads each spec, `make new document with properties
  {document kind:text document}`, puts the text in, sets `font`, `size` and `style` (`{on
  styles:{bold, italic}}`) of the `text body`, saves it as `Work:out:dNNN` (so the window
  and the `.ps` are named after it) and signals "ready"; `print_loop.py` prints as usual.
  Only synthetic text is in these documents; their prints stay on the emulator host, the
  numbers go into the repository (`glyph_advances.py`, `metrics_table.py`).
- AppleWorks 6.0.4 keeps only the first 255 characters of a string sent by AppleScript
  (`set text body … to` a 5,000-character string gave 255), so the text goes in as chunks of
  whole paragraphs under 250 characters.
- `set after text body of front document to x` inserts at the start of the text, not after
  it (measured: the chunks came out in reverse order); the job puts the last chunk in first.
- Terms first probed through `run script` strings (a phrasing that does not compile is then a
  caught error, not a dead job); once known, they are compiled in the job directly (60 s →
  10 s to make a document). The job signals "making" before the slow part: `print_loop.py`
  presses Escape 30 s after "opening".
- 544 documents (256 and 288 per run, 1,574 and 1,832 pages) took 43 and 54 minutes with 4 emulators
  in batches of 16; 1 of 544 needed the second pass.
- Bold that QuickDraw synthesises for a substituted glyph (Times's ≠, ∞, … come from
  Symbol in LaserWriter's PostScript) is printed as a second copy one point higher:
  `glyph_advances.py` merges baselines within 1.5 pt into one line.

## Synthetic line-spacing documents (ADR 0057)

- AppleWorks 6's dictionary has no terms for paragraph spacing, but `properties of paragraph`
  shows them as raw codes: `«class pSpa»` (line spacing), `pSpB`, `pSpA` (space before,
  after), each a measurement record `{class:«class cMes», «class vlue»:v, «class
  pMUn»:«constant ****Line»}` (units `Line`, ` Pt `, `Inch`, `Pica`; ` In `, ` mm `, ` cm `
  and ` Pi ` are refused with -1700). Setting the whole record works; setting `vlue` alone
  does not (-1731). Read back: 1.5 lines → 1, 2 → 2, 2.5 → 3, 3 → 4 (half lines above
  single, 1.25 → 0); 13.5 pt → 14; 0.5 in → 36 (unit Inch); space after 1 line → 16 pt.
- `spacing_specs.py` + `guest/spacing-documents.applescript` (as the metrics job: one spec per
  document, print loop): each paragraph's font, size, one word's size and the three spacing
  records are set by a `run script` text per paragraph, the raw codes built from ASCII 199/200
  at run time so the job file stays ASCII. `spacing_lines.py` → `spacing_fit.py` check every
  step. 69 documents (243 pages) took 21 minutes with 3 emulators.
- AppleScript pitfalls that cost a boot each (the runner only logs `-1753 Script error.` for a
  job that does not compile): `prop` is short for `property`, so it cannot name a variable;
  inside a `tell` AppleWorks block a variable may not share a name with a dictionary class
  (`fields`).
- `CWK_EMU_KEEP_SAVED=1` makes `print_batch.sh` also copy what the job saved into `Work:out:`
  (the AppleWorks documents themselves) to `OUT/saved/`: our render of them against the
  print is the end-to-end check, and four of them are test fixtures
  (`crates/clarisworks-render/tests/fixtures/line-spacing/`).

## Synthetic underline documents (ADR 0070)

- No new job: `underline_specs.py OUT [FONTS [SIZES]] [--combos]` writes specs for the
  inline-graphics job (`guest/inline-documents.applescript`), whose `S paragraph word style`
  lines take any `on styles` list (`underline`, `outline`, `shadow`, `bold, underline`). The
  whole body goes in as one AppleScript string, so it stays under 250 characters (fourteen
  one-line paragraphs). `print_docs.sh` with `CWK_EMU_JOB` and `CWK_EMU_KEEP_SAVED=1`, 2
  emulators, batches of 16: 63 documents in 24 minutes, the 24 combinations in 12.
- `underline_lines.py` reads each paragraph's baseline straight from the PostScript (the
  `x y :M` before its marker word), no rasterising needed. The saved documents map to the
  specs by batch order: `batches/bNNN.list` line `k` is `batches/bNNN/saved/d00k`.
- LaserWriter 8 draws an underlined run as `f sf size uNNN :p` before the text and the rule
  as `width F :m` after it (`/uNNN fXX :v fD`).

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
"Annual Report" stationery: 44 s, 0.7 MB, about 4 min to make. Videos and frames show Apple's
interface: they stay on the emulator host, never in git.

## Memory, landscape pages and paper

**Memory.** Classic Mac OS gives each application a fixed partition from its `SIZE`
resource (Finder's Get Info > Memory). AppleWorks 6.0.4 asks for 5,000 K (minimum 3,500 K);
with virtual memory off the PEF code is added, so it ran in 10 MB. In the first private run
322 of 1,122 documents failed: one document hit "There is not enough memory to complete this
operation" and every later document of its batch failed with it (AppleEvent timeouts).

- Fix, offline and repeatable: `set_memory.sh` (last step of `setup.sh`) copies the
  application out of the image as MacBinary (`hcopy -m`), `size_resource.py` rewrites the
  10-byte `SIZE` resource in place (only ID -1 exists; the MacBinary II CRC is recomputed)
  and copies it back. Default 320 MB preferred, 64 MB minimum (`CWK_EMU_AW_MEMORY`). It also
  deletes "AppleWorks 6 copy", a duplicate the print-options step made (its Cmd-D "Don't
  Save" reached the Finder): 7 MB back on the system disk.
- Measured with `guest/memory-probe.applescript` (Finder's `largest free block` and each
  process's partition): 512 MB guest, 450 MB free before AppleWorks; with 320 MB it gets
  325 MB and 135 MB stay free. `-m 1024` boots (646 MB free with AppleWorks at 325 MB),
  `-m 2047` hangs in OpenBIOS at "Trying hd:,\\:tbxi". `boot.sh` takes `CWK_EMU_RAM`
  (default 512); not needed so far.
- Gestalt (`system attribute`, `computer`) fails with -1708 in scripts compiled by
  `run script`; the Finder's memory properties work.
- Rebuilding the image from an empty cache with these steps took 514 s; twice the first
  AppleWorks launch in `configure-print-to-file.txt` was lost (the double-click came right
  after boot). The step now waits 20 s, selects the icon and opens it with Cmd-O.
- Result: 40 randomly chosen private documents that had failed or never run (seed
  20261229, ids only on the emulator host) all printed, one per boot, with the memory-only
  image and again with the rebuilt ready image (267 pages both times, same page counts).
- The 8 public files that never printed are not memory failures, and still fail: 2 are
  password protected (the open asks for a password), 1 is not opened (error -208), 1
  stationery fails at `name of front document` (-1700), 3 "Index" stationery files never write
  their `.ps` within 5 minutes, 1 hangs after the print dialog.

**Landscape.** LaserWriter 8 writes an A4 landscape page as `PageSize [595 842]` with the
drawing turned. `compare_pages.py` only turned a page when the pixel sizes were exactly
swapped, and ghostscript and pdftoppm round 842 pt differently, so no page was turned and
all of them counted as "page size differs". It now turns when the orientations differ and
compares sizes within 2 % (`orientation`, unit test). Private run (800 documents): pages
with a different size 369 to 204 (172 pages of 153 documents turned), mean layout
difference 0.145 to 0.111, words found 0.775 (unchanged).

**Paper.** The desktop printer now uses our own PPD (`guest/cwk.ppd`, "cwk PostScript",
picked in `steps/create-lpr-printer.txt`) whose default paper is A4 (`CWK_EMU_PAPER=Letter`
for US Letter); Generic's default was Letter. It changes nothing for the documents seen so
far: AppleWorks prints with the print record saved in the document. 64 private documents
whose page we read as A4 printed on Letter; 10 of them reprinted with the A4 image still
printed Letter (`%%BeginFeature: *PageSize Letter`, one with a foreign imageable area), and
the 40-document sample printed the same paper (34 A4, 6 Letter) with both defaults. So
their stored print record says Letter while the page size we read says A4: a parser
question (which of the two the file's page size comes from), not a printer setting.

Answer (ADR 0039): AppleWorks prints on the print record's paper (`rPaper`) and lays the
`DocHeader` page (margins, text area) out from that sheet's top-left corner. Of 64 private
documents whose `DocHeader` and record disagree, 63 printed the record's paper; the one
exception carries another driver's record, which LaserWriter replaced by its defaults.
Public: three teacurran files with a portrait `DocHeader` and a landscape record print
landscape. The saved 128 px thumbnails cannot confirm it: none of 800 private (53 public)
shows a page edge (the light page area touches all four sides). Re-scored numbers:
`print-comparison.md`.

## Synthetic irregular-wrap documents (ADR 0064)

- `wrap_shapes_specs.py OUT` writes 30 specs; `print_docs.sh OUT PRINTS` with
  `CWK_EMU_JOB=tools/emulator/guest/wrap-shapes-documents.applescript CWK_EMU_KEEP_SAVED=1`
  makes and prints them (about 17 minutes for 30 with 2 emulators in batches of 10).
- A drawing's text frame does not wrap round objects with wrap set, even when they are in
  front of it and print over it (a first run of 28 drawings and two checks printed every
  line full width).
  Objects made `at drawing area of front document` of a word-processing document (`wp-area`)
  do wrap the body. A plain `make new oval at front document` there fails (-1703).
- Object references from `make` cannot be kept between `run script` steps; the newest object
  is `graphic object 1` of its container. Raw property codes go through `«class pWrp»` with
  `«constant ****IrWr»`, `«class pGtr»`, `«class ppwd»`, `«class prot»`, `«class pchd»`,
  `«class pang»`, `«class parc»`.
- A picture is the PICT data written to a file, read back `as picture`, put on the clipboard
  and pasted. In a word-processing document the pasted picture becomes a floating object of
  the drawing area, with wrap settable (the job tries `select drawing area` first; that select
  fails harmlessly).
- AppleWorks prints QuickDraw ovals as `@j` (fill) / `@f` (frame) with width, height and
  centre; the drawing area's origin is the body's top-left. A line with pen 8 prints as the
  hexagon its centred square pen sweeps (`@a`).

## Drawing text wrap and thick lines (ADR 0067)

- `drawing_wrap_specs.py OUT [drawings|lines]` writes the specs (`dw_*` drawings, `ln_*` lines
  at pens 1-12, gutters 0/5); same job and `print_docs.sh` call as above (42 documents in
  about 20 minutes with 3 emulators). Stretches per line come from the prints' `words.tsv`;
  a vertical line gives the keep-out's right edge exactly (the right stretch's first word),
  the left edge only as a bound (the left stretch's last word end).
- `make new X at front document` puts the new object at the BACK of a drawing (graphic object
  1 is the frontmost): `make new X at beginning of front document` puts it in front. A text
  frame made by pasting text is graphic object 1 (front) until moved; "text frame 1" is the
  frontmost text frame, so paste the body text right after pasting the frame.
- `guest/resave-print-documents.applescript` (print job, `CWK_EMU_KEEP_SAVED=1`) opens, saves as
  an AppleWorks 6 file, reopens and prints: a ClarisWorks 5 drawing keeps wrapping after it.
  `make_docs.sh` cannot open older files: the "previous version" alert blocks the AppleEvent
  (-1712); the print loop answers it.
- `guest/modify-print-documents.applescript` adds a rectangle with regular wrap through
  AppleScript to a public drawing before printing (bounds per batch document in its
  `newRects`): the cheapest way to ask "does this document's frame wrap" without the GUI.
- Flipping a bit of an object record's byte 3 (0x10 of a frame, 0x40 of a shape) makes
  AppleWorks 6 fail to open the file (-1700 at `name of front document`): the byte tells the
  reader what follows, it is no plain option bit.
- No group from AppleScript: `select every graphic object of ...` succeeds, `select menu item
  "Group" of menu "Arrange"` then fails with -10000. AppleWorks 6's dictionary gives polygons
  no points, so freehand shapes cannot be made either without driving the mouse.
- Options > Frame Links chosen through `select menu item` works (no error) but changes no
  wrap, in a drawing with or without linked frames.
- What wraps is the frame's text zone: bit 0x04 of its text-type byte (linkable, ADR 0069).
  Find candidate frames with `cwk json` plus that byte, then add a rectangle over one through
  `modify-print-documents.applescript` (several `newRects` entries may name one document) and
  compare the print's `words.tsv` with the plain golden print (words moved or not).
- A string pasted into a drawing makes a plain frame (0x82) even after Options > Frame Links
  was chosen (`L` spec line, `drawing_wrap_specs.py links`); a linkable frame needs the text
  tool, which AppleScript cannot drive. In a word-processing document `select menu item
  "Frame Links"` fails (-1700).
- `wrap-shapes-documents.applescript` makes a word-processing text box by pasting a string
  with the drawing area selected (`O text ...` in a `wp-area` spec); objects made after it go
  in front of it.

## Making synthetic documents

`make_docs.sh JOB OUT_DIR [DRIVER]` boots once, lets a guest job make and save documents into
`Work:out:` and copies them out (data forks), so unknown fields can be decoded from documents
that differ in one thing (ADR 0052). Learned on the way:

- Applications inside a `run script` job must be named by a literal path in every `tell`:
  a variable holding the path compiles nothing of the application's dictionary (the whole job
  fails with -1753 "Script error" before its first line).
- AppleWorks 6.0.4 scripts documents (make, set text, font, size, save) but not tables,
  styles, database fields or slides (DEAD-ENDS); `select menu item` reaches the menus and
  blocks while a dialog is open, so the host answers it from the signal channel
  (`make_tables.py`).
- A new table leaves the insertion point in cell A1, and Tab types a tab character there.
- Four table documents (2 × 3, 3 × 2, 1 × 1 with text, 2 × 3 empty) took one boot of about
  5 minutes; the documents are 8–9 KB.

## Synthetic presentations (ADR 0059)

AppleScript makes an empty presentation but cannot add slides, text, notes or shapes, so
`guest/make-slides.applescript` signals the steps for each document and `make_slides.py`
performs them with keys and mouse gestures (`make_docs.sh JOB OUT make_slides.py`, with
`CWK_EMU_INPUT` holding `picture.pict` for the clipboard). Learned on the way:

- The pointer is found only while it is an arrow; over a document with a drawing tool chosen
  it is a cross-hair. `slide_gui.py` steers to where a gesture starts with the pointer tool,
  steers to the tool while recording the relative moves, clicks it and replays the moves
  backwards: the pointer comes back within about 100 pixels (good enough for a frame), then
  drags. A drag moves about half the asked distance.
- Steering onto a highlighted (dark) palette cell can hang `goto`: aim elsewhere, and time
  out every QMP helper (`timeout 140`).
- `set the clipboard to` from the job fails with -619 ("does not work in the background")
  once AppleWorks is in front: read the file in the job, set the clipboard inside `tell
  application "…AppleWorks 6"`. ⌘V then pastes a picture in the middle of the slide.
- `delay seconds` waits one second: `seconds` is an AppleScript constant (60 is `minutes`).
  Name the variable something else.
- Positions (1024 × 768, palettes as they open on the ready image): text tool 37,203; second
  tool tab 52,432 (rectangle 52,126; back 18,432); Controls "+" 891,182; transition pop-up
  930,324 (items 16 pixels apart: None, Box, Circle, …); Masters / Slides tabs 905,414 /
  935,414; Notes View ⇧⌘P (notes box 330,450); Options 262,9 > Edit Background 300,59.
- A master slide is a template: its objects are copied into slides made from it and are not
  printed under existing slides; the "master" every slide links is the background (Options >
  Edit Background). AppleWorks prints one page per slide and no notes.
- Scoring (`compare.sh`): 12 of the templates' 15 printed pages were rasterised on A4 although
  their PostScript says `%%DocumentMedia: (Default) 792 612` (no `PageSize` feature), so they
  count as "page size differs"; the synthetic documents' pages came out on US Letter. Check
  the paper there before reading a layout difference as a renderer fault.

## ClarisWorks 5 clip-art libraries (ADR 0073)

- AppleWorks 6 has no libraries (its Clippings are folders of EPS, JPEG and PICT files), so
  `tools/emulator/fetch_clarisworks5.py` takes ClarisWorks 5.0 from Infinite Mac's public
  `ClarisWorks.zip` (pinned SHA-256) and writes it as MacBinary (`macbinary.py`);
  `make_docs.sh` copies `*.bin` inputs with `hcopy -m`, keeping the resource fork. It runs
  from `Work:in:` on the ready image without an installer and opens on the New Document
  dialog (Down, Return: a drawing).
- ClarisWorks 5 cannot script libraries, so `make_libraries.py` drives the palette by hand
  (`guest/make-libraries.applescript` starts the app and copies `CWLi` files out). Facts:
  File > Library > New opens a palette with its own File and Edit menus; Add puts the
  current selection in as "Object N"; the disclosure triangle opens a Name field and a
  Rename button (select the field's text with Backspace: Command-A selects the drawing);
  the palette's File > Save As saves into the folder of the application.
- Menus are sticky: choose an item in the same QMP session that opened the menu (a later
  session's click is ignored). Quitting asks to save the drawing; Command-D is Don't Save.
