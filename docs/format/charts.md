# Charts

A chart is a graphics object of type 9 (generation 1: 12) whose record is followed by two
data blocks in the zone's group data (`graphics.md`, "Data after the zone"; generation 1 has
one). libmwaw skips both blocks; everything below comes from corpus experiments: the 13
charts of the public corpus (generation 5) against the pages AppleWorks 6 printed in the
emulator (ADR 0031). Parser: `crates/clarisworks/src/graphics/chart.rs` (`Chart`, on
`ObjectKind::Chart`); renderer: `crates/clarisworks-render/src/build/chart_items.rs`.

## First block: chart settings

1260 bytes, then one 206-byte record per entry of a list (1 to 9 in the corpus; 1466, 1672,
1878, 2084 and 3114 bytes). A block of another size is not read. Offsets from the block body:

| Offset | Size | Field | Evidence |
|---|---|---|---|
| 16 | 4 | spreadsheet zone of the charted cells (1 = the document's own sheet) | the zone is a spreadsheet frame of the same document in all 13: `Annual Report` 17, `Memo 1` 6 |
| 20 | 2 × 4 | charted range: top row, left column, bottom row, right column | `Annual Report` rows 17–18, B–D (Year, Gross Profit in $000); `Memo 1` A1:C5, the table next to the chart |
| 30 | 2 | 1–6; the number of series AppleWorks drew in `Memo 1` (2), `Event Budget` (2), `Mortgage Analyzer` (2) and `Olympic Project` (3), but 2 in `Investment Tracker`'s five-bar chart | not used |
| 34 | 2 | gallery code | below |
| 37 | 1 | bit 0x40 set in the six charts printed in 3D (bars with depth, a tilted pie) and in the two `Home Budget` pies, which are outside the printed pages | not used |
| 226 | 2 × 4 | title box: top, left, bottom, right, points from the chart's corner | `Memo 1` 10, 100, 28, 260: AppleWorks's box is 160 × 18 points, 10 below the chart's top |
| 290 | 2 × 4 | category label strip under the plot | |
| 576 | 2 × 4 | value label strip left of the plot | |
| 810 | 2 × 4 | legend box (stored also when no legend is shown: `Annual Report`) | `Lab Report`'s legend at its top right |
| 832 | 4 + 2 + 2 | 0, chart height, chart width (the object's size) | all 13 |
| 840 | 2 × 4 | plot area | |

Gallery codes seen (with what AppleWorks printed): 0 bar (`Memo 1`, `Event Budget`,
`Investment Tracker` "Annual Return"), 1 stacked bar (`Mortgage Analyzer`, `Newsletter 2`,
`Olympic Project`), 2 pictogram (`Annual Report`, `Lease vs Purchase`), 4 line
(`Function Lesson`), 8 pie (`Home Budget` twice, `Investment Tracker` "% of Portfolio"),
11 X-Y scatter (`Lab Report`). Other codes are not confirmed.

The 206-byte records start with `06 01` and a palette colour index at byte 2 (`Memo 1`: 1
black, 65 grey for its two series); `Investment Tracker`'s bar chart shows five coloured bars
but stores four records, so they are not one per series. Not decoded.

## Second block: title

A Pascal string: length byte, then the title in the document's encoding; the block is one
byte longer than the text (10 of the 13; empty for the three charts without a title).

## How we print a chart

The chart object's own rectangle (its stored fill and border: `Annual Report`'s grey ground
and black line) and, when the chart has a title and a title box, a white box with a 1-point
border and the title in 9-point sans, 4 points in (AppleWorks: Helvetica 9, baseline 12 to
13 points below the box's top). The plot is not drawn.

## What is missing for the plot

- How the range splits into series, category labels and series names: the cells of the
  range alone do not say it (`Annual Report` takes its first row as labels although it holds
  numbers; `Investment Tracker`'s bar chart shows one bar per row of a two-column range, each
  in its own colour with a legend).
- Which of the title, legend and axis labels are shown (the boxes are always stored).
- The value axis: AppleWorks picks round steps (`Event Budget` $0 to $120,000 by $10,000,
  `Annual Report` $0 to $7,000 by $1,000); minimum, maximum and step are not found yet.
- Series colours and patterns (striped bars in `Event Budget`), the pictures of pictograms,
  3D depth, and the title box's fill (`Annual Report`'s is pale yellow).
