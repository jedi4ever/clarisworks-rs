# Spike 005: can `docx-rs` write the five hard DOCX cases?

**Question** (maintainer decision for ADR 0078): use the `docx-rs` crate (MIT) for `cwk docx`
only if it writes all five hard cases without patching; otherwise write our own DOCX writer.

**Cases** (synthetic, US Letter, one-inch margins; `src/cases.rs`):

1. hanging indent with a tab stop (left 2 in, first line −1 in, a left tab at 2 in);
2. exact line spacing (18 pt) with space before (10 pt) and after (6 pt);
3. a text box floating at an exact page position over a shape;
4. a picture anchored at an exact page position (300, 500 pt);
5. a table in the body text between two paragraphs.

Each case is written three ways (`src/main.rs`): our PDF writer (the reference), our own DOCX
writer (`clarisworks-office`) and `docx-rs` 0.4.22 (`src/with_docx_rs.rs`). Both DOCX files go
through OnlyOffice (`tools/office/onlyoffice_render.sh`, x2t, `--network none`) and are scored
with the print scorer (`tools/emulator/compare_pages.py`, our PDF as the "AppleWorks" side) and
`tools/office/word_offsets.py` (median / largest shift of each matched word, points).

**Evidence** (tatoine, 2027-01-01; contact sheet `~/images/office-spike-cases.png`, not in
the repo):

| Case | `docx-rs` | ours | layout diff (docx-rs / ours) | word shift median dx, dy (pt) |
|---|---|---|---|---|
| 1 hanging indent | written | written | 0.060 / 0.060 | 4.3, 1.7 (both) |
| 2 exact spacing | written | written | 0.128 / 0.128 | 4.8, 11.1 (both) |
| 3 text box over shape | **panics**: `not implemented: TODO: Support textBox writer`; no shape writer at all | written | – / 0.008 | 1.7, 2.9 |
| 4 anchored picture | written, **not deterministic** (random ids per run) | written | 0.010 / 0.010 | 4.1, 2.9 (both) |
| 5 table in text | written | written | 0.152 / 0.142 | 1.0, 3.0 / 0.0, 3.2 |

Both writers give the same render for cases 1, 2, 4 and 5 (the differences from our PDF are
OnlyOffice's: it puts the first line's space-before at the top of the page, +10 pt in case 2,
lays out text with its own advances, a few points along a line, and draws case 5's single
grid lines heavier than our hairlines). The first run scored case 5 at 0.242 / 0.239 against
a reference with empty cells: its 14 pt rows were too low for a 12 pt line, which layout
drops rather than let it leave its cell; rows are 18 pt now. The first contact sheet showed
only the pages' top halves, hiding case 4's picture at y = 500 pt (it was in every PDF). Words found: 1.000 in
every render. `docx-rs` builds for `wasm32-unknown-unknown` (1.2 MB `.wasm` for a one-paragraph
document); our writer is deterministic in all five cases.

**Verdict: INVALIDATED** for `docx-rs`: case 3 needs a fork (text boxes and shapes), case 4
needs a workaround for determinism. `cwk docx` uses our own writer: WordprocessingML by hand,
ZIP with the `zip` crate `rust_xlsxwriter` already brings (ADR 0078).

Run: `cargo run --release -- OUT` here, then render `OUT/*.docx` with
`tools/office/onlyoffice_render.sh` and score as above.
