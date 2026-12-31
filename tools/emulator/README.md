# Emulator ground truth: AppleWorks 6 prints our test documents

Runs the real AppleWorks 6.0.4 on Mac OS 9.2.2 in QEMU (PowerPC `mac99`), sandboxed in Docker
without network, and prints documents to PostScript through the LaserWriter 8 driver. The
pages AppleWorks prints are the ground truth for `cwk pdf` (full pages, every page), unlike
the 128 px preview thumbnails `tools/visual` uses. Decision and licensing: ADR 0031.
Learnings, timings and dead ends: `docs/learnings/emulator.md`. Spikes: `spikes/00*`.

No Apple software is in this repository: `fetch.sh` downloads it into a cache outside the
repo, checks SHA-256 (`SOURCES.md`) and only the emulator runs it.

## Requirements

Linux x86-64 with Docker (no root needed, no KVM needed), about 2 GB of disk for the cache,
2 CPU cores and 600 MB of RAM per emulator running at once (more with `CWK_EMU_RAM`).

## Steps

```sh
export CWK_EMU_HOME=~/cwk-emu        # cache, work and run dirs (default ~/cwk-emu)
tools/emulator/setup.sh              # once: about 8 min, plus 8 min of downloads the first time
tools/emulator/print_docs.sh SRC_DIR OUT_DIR
tools/emulator/compare.sh path/to/cwk SRC_DIR OUT_DIR
```

- `setup.sh`: builds the `cwk-emu` image, `fetch.sh` (downloads, checksums), prepares the
  disks (`prepare_system.sh`), then boots four times and replays `steps/*.txt` (install
  AppleWorks from its CD, compile the runner applet, create the desktop printer, set
  LaserWriter's "Save as File" options), then gives AppleWorks a 320 MB memory partition
  offline (`set_memory.sh`: its `SIZE` resource, `CWK_EMU_AW_MEMORY="320 64"`). The desktop
  printer uses `guest/cwk.ppd` with A4 as default paper (`CWK_EMU_PAPER=Letter` for US
  Letter). Result: `$CWK_EMU_HOME/cache/ready.img` and its SHA-256. A checkpoint mismatch
  stops it and saves `setup/FAILED-<checkpoint>.png`. Guest RAM: `CWK_EMU_RAM` (MB, default
  512; 1024 boots, 2047 does not).
- `print_docs.sh SRC_DIR OUT_DIR`: every file under SRC_DIR, in batches
  (`CWK_EMU_BATCH`, default 20 per boot; `CWK_EMU_JOBS`, default 4 boots at a time), then
  a second pass, one file per boot, for whatever a hanging document kept from printing.
  Output: `manifest.jsonl` (`id`, `source`, `status` printed/failed/not-run, `pages`,
  `seconds`, `bytes`), `sources.tsv`, and per document `fNNNN/fNNNN.ps`, `page-NNN.png`
  (150 dpi, `CWK_EMU_DPI`), `page-NNN.txt` (ghostscript txtwrite: spans with font, size and
  per-glyph boxes) and `page-NNN.words.tsv` (word, x0, baseline y, x1, font, size; points
  from the top-left). Batch logs, guest logs and screenshots of stuck states are in
  `OUT_DIR/batches/`.
- `compare.sh CWK SRC_DIR OUT_DIR`: renders each printed document with `cwk pdf`, then
  `compare_pages.py` writes `compare.jsonl`: page counts (AppleWorks, ours, stored in the
  file) and per page `layout` (tools/visual darkness-map difference of the full pages,
  0 = same), `words` (share of AppleWorks's words found in order on our page, both sides in
  drawing order: txtwrite and `pdftotext -raw`), `size_match`
  and `turned` (landscape: LaserWriter prints it as turned portrait media).

Measuring Mac font metrics (ADR 0046, `docs/format/text-measure.md`):

```sh
tools/emulator/metrics_specs.py specs "Times New Roman,Arial" 6-18,20,24,36 plain,bold,italic,bolditalic
CWK_EMU_JOB=$PWD/tools/emulator/guest/metrics-documents.applescript CWK_EMU_BATCH=16 \
  tools/emulator/print_docs.sh specs prints
tools/emulator/glyph_advances.py prints > metrics.tsv
tools/emulator/metrics_table.py crates/clarisworks-render/src/fonts/mac_metrics/measured.bin metrics.tsv ...
```

`metrics_table.py` takes every measured TSV at once (the table is rebuilt whole);
`--dump TABLE` lists its entries.

Measuring line spacing (ADR 0057, `docs/format/text-measure.md`):

```sh
tools/emulator/spacing_specs.py specs "Times,Arial" 9-12,14,18,24,36,48
tools/emulator/spacing_specs.py specs "Helvetica" 12 --space
CWK_EMU_JOB=$PWD/tools/emulator/guest/spacing-documents.applescript CWK_EMU_KEEP_SAVED=1 \
  tools/emulator/print_docs.sh specs prints
tools/emulator/spacing_lines.py prints specs > lines.tsv
tools/emulator/spacing_fit.py lines.tsv
```

`record.sh CWK DOCUMENT [OUT_DIR]` records one print run as `demo.mp4` (20 to 45 s) and
`demo.jpg`; public documents only.

Private documents: run on the machine that holds them, keep `OUT_DIR` there (it contains
renders and text), report only counts.

## How a print run works

1. A fresh 200 MB HFS disk "Work" gets the documents (`in:dNNN`, type `CWWP`, creator `BOBO`)
   and `job.applescript` (`guest/print-documents.applescript`, Mac Roman, CR).
2. The ready image boots through a throw-away qcow2 overlay. The `cwk-runner` applet in
   Startup Items runs the job with `run script`.
3. The job opens one document, tells the host "ready" (an HTTP GET to 10.0.2.101, which
   QEMU's user network hands to `signal_receive.py` inside the container), waits until
   `Macintosh HD:AppleWorks 6:<window>.ps` stops growing, closes the document, next.
4. `print_loop.py` answers each "ready": Cmd-P, Destination popup to "File" (checked by the
   colour of the popup), Save, Return. AppleWorks alerts ("previous version", "margins
   smaller than the minimum") are recognised by their OK button and accepted; anything else
   that stalls gets a screenshot and Escape. AppleScript's own `print` does not work in
   AppleWorks 6.0.4 (error -10000).
5. After the last document the guest shuts down (that flushes the disk), `print_batch.sh`
   copies the `.ps` files out of the overlay with hfsutils.

## Files

| File | Role |
|---|---|
| `Dockerfile` | Ubuntu 24.04 + QEMU 8.2 (ppc), hfsutils, 7z, bchunk, ghostscript, poppler |
| `fetch.sh`, `fetch_infinite_mac_disk.py`, `SOURCES.md` | downloads and their checksums |
| `apm.py`, `prepare_system.sh` | partition map + drivers around the bare volume; disk edits |
| `boot.sh` | one emulator in a container (`--network none`), QMP sockets |
| `qmp.py`, `pointer.py`, `replay.py`, `steps/` | keys, closed-loop mouse, recorded GUI steps |
| `setup.sh` | the whole unattended install, snapshot `ready.img` |
| `set_memory.sh`, `size_resource.py` | AppleWorks's memory partition, edited on the image |
| `guest/cwk.ppd` | printer description: default paper |
| `guest/memory-probe.applescript` | logs free memory and partitions (`CWK_EMU_JOB`) |
| `guest/` | AppleScript run in the guest (runner, print job, printer utility) |
| `print_docs.sh`, `print_batch.sh`, `print_loop.py`, `signal_receive.py` | batch printing |
| `manifest.py`, `rasterize.sh`, `words.py` | manifest, page PNGs, text boxes |
| `compare.sh`, `compare_pages.py`, `compare_report.py` | page-by-page comparison with `cwk pdf`, summary |
| `word_misses.py` | why AppleWorks's words are missed on our pages: counts by cause (`docs/learnings/print-comparison.md`) |
| `print_time.py` | the print moment from the PostScript (`CWK_NOW` for `compare.sh`: date fields print it) |
| `line_offsets.py`, `line_stats.py` | per printed line, our baseline and line start against AppleWorks's; aggregates and jumps (PyMuPDF, `docs/format/text-measure.md`) |
| `line_breaks.py`, `line_break_stats.py` | every line AppleWorks breaks at another word than we do: earlier or later, the width difference over the shared words, justified, tab, hyphen; counts by font, size and document (PyMuPDF, ADR 0074) |
| `ps_clips.py` | which of AppleWorks's words a clip hides inside the page, from the PostScript's `gS`/`rC`/`gR` (used by `compare_pages.py`, ADR 0074) |
| `run_widths.py` | the widths AppleWorks laid text runs out with, from its PostScript, against width models (fontTools) |
| `metrics_specs.py`, `guest/metrics-documents.applescript` | synthetic documents made by AppleWorks itself, one per font, size and style, every Mac Roman character on its own line (ADR 0046) |
| `glyph_advances.py`, `metrics_table.py` | the printed advances and line heights of those documents; packed into the renderer's `fonts/mac_metrics/measured.bin` |
| `spacing_specs.py`, `guest/spacing-documents.applescript` | synthetic documents made by AppleWorks itself, one per font and size, each paragraph with its own line spacing, space before/after and an outsized word (ADR 0057) |
| `spacing_lines.py`, `spacing_fit.py` | the printed baselines of those documents per paragraph; every step checked against the line-spacing rule |
| `guest/probe-spacing*.applescript` | which AppleScript terms set paragraph spacing (raw `pSpa`/`pSpB`/`pSpA` measurement records) |
| `record.sh`, `capture.py`, `video.py` | demo video of one print run (kept off git) |
| `make_docs.sh` | one boot that runs a guest job making synthetic documents into `Work:out:` and copies them out, with an optional host driver for dialogs |
| `guest/make-tables.applescript`, `make_tables.py` | synthetic AppleWorks 6 tables (Insert Table dialog answered by the host; `docs/format/aw6-tables.md`) |
| `guest/probe-scripting*.applescript` | which AppleScript terms AppleWorks 6.0.4 understands (log only; DEAD-ENDS) |
