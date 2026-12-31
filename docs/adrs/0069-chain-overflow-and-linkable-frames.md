# 0069. Chain overflow prints nothing; text frames wrap when their zone is linkable

Status: accepted (2026-12-31). Replaces ADR 0067's rule 1 (which frames wrap).

## Context

ADR 0067 left three leads. (a) `Newsletter 1` (public f0187): the word list counts text
AppleWorks prints below the page edge (248 words on page 1 counted by `words.tsv`), which our
drawing drops (ADR 0041): words 0.673 → 0.559. Does AppleWorks print that text, on extra pages
or visibly, or is it off the paper? (b) Why do documents with linked frames wrap their text
frames round the wrap objects in front of them? Options > Frame Links on an open document
changed nothing, and flipping object-record byte 3 makes AppleWorks refuse the file. (c) Text
boxes of word-processing documents with objects in front: we always wrapped them, unmeasured.

## Findings

**(a) Overflow is drawn under the frame's clip.** In f0187's PostScript the third column of
the linked chain is drawn inside `gS 394 143 170 385 rC` (the frame, y 143–528), and the text
it cannot hold continues line by line under that same clip down to y 1076; page 1 lists words
down to y 2,739, page 2 to 1,064. The page images have no ink below 750 points, AppleWorks
printed 2 pages (the `DocInfo` grid), and the overflow never shows: nothing is printed beyond
the grid, the frames clip it. Tracking the clips through the PostScript (`gS` / `rC` / `gR`),
page 1 draws 612 words on visible lines and 894 on clipped ones, page 2 587 and 256. ADR
0041's drop is what AppleWorks prints. The word list counted the overflow because
`aw_words.py` took a page with a word more than 12 points below its bottom for a Reduce or
Enlarge print (txtwrite lists those in the unscaled layout) and then kept every word.

**(b) The stored state is the text zone's linkable bit.** Byte 18 of a text `DSET` zone (the
text type, high nibble 8 for frames) has bit 0x04 set for frames made with Options > Frame
Links on: 0x86 (and 0x8e) against 0x82 for plain frames. Public corpus (`cwk json` plus the
byte, counts): every frame of a linked chain has it (6 documents, 2 of them spreadsheets),
and lone frames have it in 31 drawings and 7 word-processing documents without any chain
(`Newsletter 4`, `Newsletter 5`, slide and letter templates); `Holiday Letter`, `Business
Plan`, `Direct Mail`, `Purchase Order` and every AppleWorks 6 drawing of
`drawing_wrap_specs.py` have none. Private set: no frame has it (1,367 documents).

Rectangles with regular wrap added through AppleScript in front of frames, printed by
AppleWorks 6 (`guest/modify-print-documents.applescript`), words compared with the plain
print:

| Document | Frame | Linked frames in the document | Words moved |
|---|---|---|---|
| `Annual Report` | zone 6 (0x82, title line) | yes | 0 of 187 |
| `Newsletter 1` | zone 15 (0x82, 123 characters) | yes | 0 of 1,504 |
| `Newsletter 5` | zone 12 (0x86, lone) | no | 194 (lines start right of the rectangle) |
| `Newsletter 5` | zone 11 (0x82) | no | 0 |
| `Newsletter 4` | zone 5 (0x8e, lone) | no | 122 |

So the frame's own zone decides, not the document: a linkable frame wraps (alone or
chained), a plain one runs under the object, in a document with chains or without. ADR
0067's "documents with linked frames" agreed with this on every public document because
their wrap objects lie in front of linkable frames only. Choosing Frame Links before pasting
a new frame (`L` spec line, `dl_*`) still makes a plain frame (0x82, no wrap): a pasted
string makes a plain frame, and AppleScript cannot draw with the text tool.

**(c) Word-processing text boxes follow the same bit.** Synthetic documents AppleWorks 6
made (`drawing_wrap_specs.py links`, `wb_*`): a plain text box at the drawing area with a
rectangle with regular wrap, a rectangle without wrap, or an oval with irregular wrap in
front prints its lines full width under all three (rows identical to the no-wrap one), while
the body wraps round the rectangle. Frame Links cannot be chosen through AppleScript in a
word-processing document (-1700), so a linkable text box there is unmeasured; the corpus has
7 such documents, none with a wrap object in front of the box.

## Decision

1. **Measure what prints** (`tools/emulator/aw_words.py`, `compare_pages.py`): whether a page
   was printed scaled comes from the PostScript (`print_area`: the page clip, the first `rC`
   after `%%EndPageSetup`, larger than `/PageSize` both ways, in either orientation; public
   `alice_37%` clips 1557 × 1984 on Letter), not from where its words lie. On an unscaled
   page a word wholly below the printable area (`%ADO_ImageableArea`; its baseline less its
   size at or past the bottom) does not print and is left out, as words left of the page are
   (ADR 0062). Without a PostScript the old guess stays.
2. **Text frames wrap when their zone is linkable** (`TextFrame::linkable`, text-type bit
   0x04), in every kind of document, alone or chained (`wrap_objects::frame_wraps`); the
   word-processing body keeps wrapping round every wrap object (ADR 0023).
3. Drawings keep dropping a chain's overflow (ADR 0041).

## Consequences

Measurement (renders unchanged, main ef535dc, public): drawings words 0.982 → 0.985 (layout
0.052), word processing, spreadsheets, databases and painting unchanged by kind; 2 documents
change: f0187 `Newsletter 1` words 0.559 → 0.803 (page 1 0.688, page 2 0.918) and f0142
`Investment Tracker` (landscape sheet, words past the paper) 0.989 → 1.000. The `alice_10%`
copies (f0018, f0286: 10 % is outside the driver's range, so printed unscaled) are no
longer taken as scaled, but their pages are too large to score either way. Private 800: see
`docs/learnings/print-comparison.md`.

Rendering: all 341 public PDFs are byte-identical to main's; the private set has no
linkable frame and no wrap object, so nothing changes there. Synthetic prints (`wb_*`):
layout 0.097 → 0.083, 0.045 → 0.029, 0.045 → 0.028 for the three boxes with wrap set in
front, the no-wrap control 0.021 both; drawings (`dl_*`) unchanged (0.013–0.017).

Open: f0187 still counts overflow lines its frames clip inside the page (about 126 words on
page 1 and 68 on page 2 beyond the clip-tracked visible count): a word list that follows each
page's clips (`gS` / `rC` / `gR`, as counted above) would remove them;
in `wb_01` AppleWorks keeps the body one line further below the rectangle than we do; a
linkable word-processing text box with a wrap object in front is unmeasured.
