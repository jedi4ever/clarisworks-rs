# 0039. Print on the print record's paper, lay out on the DocHeader page

Status: accepted (2026-12-30)

## Context

The page size we used came from the `DocHeader` (`docs/format/page-setup.md`). AppleWorks's
own prints (ADR 0031, emulator on the private set) showed 64 of 800 printed documents on US
Letter (`%%BeginFeature: *PageSize Letter`) where that size says A4; reprinting 10 of them
with an A4 default printer still gave Letter, so the paper is stored in the document.

Measured on tatoine (`cwk json` page setup against each print's PostScript header, counts
only):

| | private (800) | public (341) |
|---|---|---|
| `DocHeader` size = printed paper | 735 | 324 |
| print record paper (`rPaper`, scaled by its dpi) = printed paper | 797 | 321 |
| `DocHeader` ≠ print record (both valid) | 64 | 3 (orientation only: portrait `DocHeader`, landscape record) |
| of those, AppleWorks printed the print record's paper | 63: 59 A4 → Letter, 3 A4 landscape → Letter landscape, 1 Letter → A4 (an 80 dpi record, i.e. a 90 % reduction) | 3, landscape (teacurran `blank`, `brownfoxstyle`, `lorem` `_5.0v1_win-6.2.9_osx.cwk`) |
| of those, AppleWorks printed the `DocHeader` size | 1 (a record from another driver, `wDev` 0x1f03, that LaserWriter 8 replaced by its defaults) | — |
| AppleWorks's page clip (`gS 0 0 W H rC`) = print record page rectangle | 797 | 197 |
| text area origin = `DocHeader` margins − print record paper offset | 795 | 171 |

In the 63 documents the text area AppleWorks clips to is the `DocHeader` page minus its
margins (for example 451 × 716 pt for A4 with 72/54 pt margins) placed at the margins from
the Letter sheet's top-left corner; where it runs past the printable rectangle it is clipped
(5 documents with margins under the printer's minimum).

The other misses are records LaserWriter 8 replaced by its defaults (`LetterSmall` media,
records of other drivers: 3 private, 17 public, all but one with a record equal to the
`DocHeader`). The record's `prStl` paper size (1/120 inch, after `rPaper`) gives the physical
sheet of reduced records (all 13 public `wDev` 0x0367 reductions); it is not used, because
the layout of a reduced page would also need the scale.

libmwaw (black box) reads only the `DocHeader` for v6: on the three public files it reports a
portrait Letter page span (8.5 × 11 in, `print-orientation: portrait`), and a byte experiment
on a public Letter file whose `DocHeader` was patched to A4 gives an A4 span (8.26 × 11.69 in)
with the record still Letter.

The saved 128 × 128 preview gives no second signal: in all 800 private and 53 public
thumbnails the light page area touches all four edges (a window crop, no page edge).

## Decision

- `PageSetup::paper_size()` (parser, `style/printed_paper.rs`): the print record's paper in
  points when its resolutions are positive and its sides sane, else the `DocHeader` size.
- The renderer writes pages of that size (`PageGeometry.paper`; `PageLayout` width/height),
  and keeps everything else on the `DocHeader` page: margins, text area, pagination, header
  and footer boxes, all measured from the paper's top-left corner.
- `cwk info` adds `printed on: W x H pt (print record)` when the two differ.
- The model's `width_pt`/`height_pt` stay the stored `DocHeader` values (the differential's
  libmwaw comparison is unchanged).

## Consequences

- Pages whose size differs from AppleWorks's print: private 204 → 5 of 1,962 (mean layout
  0.111 → 0.090); public: the two non-blank landscape files' layout difference 1.000 → 0.034
  and 0.232 → 0.080 (public mean 0.272 → 0.271). Details in
  `docs/learnings/print-comparison.md`.
- The differential's page comparison is unchanged (it compares the stored `DocHeader` with
  libmwaw's page, 341 of 345).
- A document whose text area is taller than the paper prints its last lines off the sheet,
  as AppleWorks clips them.
- libmwaw finding (upstream-issues L15): it uses the `DocHeader` size for the page.
- Open: records LaserWriter replaces with its defaults.

## Addendum (2026-12-30): Reduce or Enlarge

A LaserWriter 8 record (`wDev` 0x0367) whose paper is the sheet in its style record
(`prStl`, 1/120 inch) times one factor on both sides is a reduced or enlarged print: the
PDF page is the sheet and the page is drawn scaled by that factor
(`PrintRecord::print_scale`, `DocumentInfo::print_scale`; `docs/format/page-setup.md`).
Layout, margins and pagination stay on the stored (scaled) paper. Public teacurran
`alice_N%` (37 to 90 %): AppleWorks printed all of them on Letter. A factor outside
LaserWriter 8's 25–400 % range (`alice_10%`) keeps the stored sheet: AppleWorks printed
that one unscaled, a few full-size words per page. HTML and SVG keep the
logical page; numbers in `docs/learnings/print-comparison.md`.
