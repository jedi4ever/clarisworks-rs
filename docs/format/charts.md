# Charts

A chart is a graphics object of type 9 (generation 1: 12) whose record is followed by two
data blocks in the zone's group data (`graphics.md`, "Data after the zone"; generation 1 has
one). libmwaw skips both blocks (`readChartData`: "not implemented"); its debug listing
(`mwaw2raw`, `main-1.ascii`) names only the first block's list head. Everything else comes
from corpus experiments: the 13 charts of the public corpus (generation 5) against the pages
AppleWorks 6 printed in the emulator (ADR 0031) and AppleWorks's own word positions on those
pages (`page-NNN.words.tsv`). Parser: `crates/clarisworks/src/graphics/chart/` (`Chart`,
`ChartAxis`, `ChartSeries`, `ChartText`, on `ObjectKind::Chart`); renderer:
`crates/clarisworks-render/src/build/chart/` (ADR 0051).

## First block: a list

The block is a ClarisWorks list (libmwaw's listing: `ChartData: N=4, data[sz]=206,
header[sz]=836`): record count (u16), -1, record size (u32, 206), header size (u16, 836), 1;
then the 836-byte header and the records. A block whose sizes do not add up is not read. (The
first reading took the header as 1,260 bytes: that is the header plus two records, so the
"records" it saw were shifted by two.) Offsets below count from the block body (after its
4-byte length), list head included.

| Offset | Size | Field | Evidence |
|---|---|---|---|
| 0 | 2 | record count (2 to 11 in the corpus) | size = 12 + 836 + 206 × count in all 13 |
| 16 | 4 | spreadsheet zone of the charted cells (1 = the document's own sheet) | always a sheet of the same document: `Annual Report` 17, `Memo 1` 6 |
| 20 | 2 × 4 | charted range: top row, left column, bottom row, right column | `Memo 1` A1:C5, the table next to the chart |
| 30 | 2 | 1–6, often the series count but not always | not used |
| 34 | 2 | gallery code | below |
| 36 | 1 | flags: 0x04 each row is a series (else each column), 0x40 the legend is shown | 0x04 in the 5 charts AppleWorks drew a series per row (`Newsletter 2`'s regions, `Investment Tracker`'s stocks); 0x40 clear only in `Annual Report`, the one chart printed without a legend |
| 37 | 1 | flags: 0x40 3D (bars with depth, tilted pies), 0x04 bars cast a shadow, 0x10 the first row labels the chart even though it holds numbers | 0x10 only in `Annual Report`, whose years (formula results) print as category labels; 0x04 in the five 3D bar and pictogram charts, whose bars print a shadow |
| 42 | 64 | title part, laid out as a series record from its offset 6: text style at +26, line and fill at +58 | `Newsletter 2` grey box (fill 15), `Annual Report` pale yellow (fill 16) |
| 226 | 2 × 4 | title box: top, left, bottom, right, points from the chart's corner | `Memo 1` 10, 100, 28, 260 |
| 236 | 286 | category axis (the x axis of a scatter chart) | below |
| 522 | 286 | value axis | below |
| 810 | 2 × 4 | legend box (stored also when no legend is shown) | `Lab Report`'s legend at its top right |
| 820 | 2 | bit 15: the title and legend boxes cast a shadow | set in `Memo 1`, `Mortgage Analyzer`, `Newsletter 2` (shadows printed), clear in the other 10 (none printed) |
| 832 | 4 + 2 + 2 | 0, chart height, chart width (the object's size) | all 13 |
| 840 | 2 × 4 | plot area (a 3D chart's back wall) | grid lines and value labels line up with it |

Gallery codes seen (with what AppleWorks printed): 0 bar (`Memo 1`, `Event Budget`,
`Investment Tracker` "Annual Return"), 1 stacked bar (`Mortgage Analyzer`, `Newsletter 2`,
`Olympic Project`), 2 pictogram (`Annual Report`, `Lease vs Purchase`), 4 line
(`Function Lesson`), 8 pie (`Home Budget` twice, `Investment Tracker` "% of Portfolio"),
11 X-Y scatter (`Lab Report`). Other codes are not confirmed and draw no plot.

### Axes

Each axis part (offsets from its start):

| Offset | Size | Field | Evidence |
|---|---|---|---|
| 2 | 10 | maximum (80-bit extended) | value axes: 8000 `Memo 1`, 120,000 `Event Budget`, 7000 `Annual Report`, the top label printed; 0 on category axes |
| 12 | 10 | minimum | -0.1 in `Investment Tracker`'s bars (labels -10.00% to 20.00%) |
| 22 | 10 | 10 in all (log base, presumably) | not used |
| 32 | 10 | step; 0 when AppleWorks picks it | 25 `Olympic Project` (labels 0 to 200 by 25), 0.2 and 10 `Lab Report`, 1 `Function Lesson`'s x axis |
| 52 | 2 | flags: 0x02 shows the axis title, 0x08 picks the step automatically | 0x02 exactly on the 6 axes that print a title; 0x08 clear exactly on the 4 axes with a typed-in scale |
| 88 | 8 | label text style | below |
| 120 | 8 | line and fill: the line pattern draws the grid lines (pattern 7, dotted) | all 26 axes |
| 248 | 1 + 37 | title, a Pascal string | "AMOUNT", "Number of Medals Won", "Country", "Ratio of Surface Area to Volume" |

Without a stored step AppleWorks labels every power of ten below the range, or every tenth of
it when the range is under 1.5 powers (`Event Budget`: $0 to $120,000 by $10,000; the six other
bar charts by 1,000, 100, 1,000, 1,000, 10,000 and 0.1); a typed-in scale without a step goes
in fifths (`Function Lesson`: 0 to 20 by 4). Both rules fit the corpus only.

### Records

One 206-byte record per series in series order, then (the last one) the legend's. A chart may
keep more records than series (`Event Budget`: 2 series, 4 records); a series without a record
takes the default colours AppleWorks stores for new series (`Home Budget`'s ten: palette 0x2a,
0x09, 0x04, 0x41, 0x03, 0xf5, 0x54, 0x0b, 0x72, 0x01).

| Offset | Size | Field | Evidence |
|---|---|---|---|
| 0 | 1 | marker size | 6 in all |
| 1 | 1 | marker shape: 1 a cross, 2 a dot | `Lab Report` crosses, `Function Lesson` dots |
| 2 | 1 | the default colour of the series' slot | not used |
| 32 | 8 | text style | below |
| 64 | 8 | line and fill as in an object record: line width (8.8 fixed point), line colour, fill colour, line pattern (u16), fill pattern (u16) | `Event Budget` blue stripes (9, 9, pattern 20) and green (12); `Olympic Project` yellow, blue lines (37), orange diagonals (28); `Memo 1` black, and black in pattern 7 (printed grey) |

A text style (title, axes, records): size (u8), colour (u8, palette), -1, 0, style lookup id
(i16), then two flag words not decoded. The lookup id leads, as a cell's does, to a character
style whose font draws the text (`Annual Report`'s category labels: Times, as printed; its value
labels: Helvetica). `Memo 1`'s legend text has colour 0, white: AppleWorks prints its names
invisibly. Bold and italic do not follow the character style reliably (`Memo 1`'s title printed
bold from a plain style) and are not decoded.

## Second block: title

A Pascal string: length byte, then the title in the document's encoding; the block is one byte
longer than the text (10 of the 13). A chart with a title box and no stored title prints the
range's top-left cell when both its first row and column label the chart (`Newsletter 2`:
"Revenue by Region").

## Series

Each column of the range is a series, or each row when flag 0x04 says so. The first line along
the series (the first row for column series) names them when one of its cells holds text (or a
formula with a text result), or when flag 0x10 makes the first row labels; the first line across
them labels the categories under the same rule. `Mortgage Analyzer` (numbers in its first
column) prints no category labels; `Investment Tracker`'s by-row charts take the stock names as
series names. Values are cell numbers or saved formula results. An X-Y scatter chart pairs the
data lines (x then y), named after the x line (`Lab Report`'s legend names its x column).

## How we print a chart

All writers draw the same items (`build/chart`): the PDF and HTML writers from the page items,
the SVG writer by writing those items as SVG.

1. The chart object's own rectangle (stored fill and border).
2. Bar, stacked bar, pictogram, line and scatter charts: grid lines across the plot at each value
   label in the value axis's line style; with depth, a floor in front of the plot. A category's
   bars stand side by side in slots of width / (bars + 0.4) (`Olympic Project`, `Annual Report`:
   one bar in 70 % of its category; `Memo 1`: two in 83 %), centred on it, stacked bars on top
   of each other; a 3D bar is 20 % of its slot deep, its front lowered by that depth so its back
   edge meets the value's grid line, its side and top in its own paint, with a grey shadow when
   the chart casts bar shadows. Pictograms are drawn as bars (their pictures are not decoded).
   Lines join a line chart's points; markers sit on every point.
3. Pies: a wedge per value clockwise from twelve o'clock in the series styles; a chart whose
   series hold one value each draws a wedge per series (`Investment Tracker`); a 3D pie is
   flattened to half its width over a dark band.
4. The axis lines and tick marks; value labels top down, ending 7 points left of the plot with
   their baseline a third of their size under their grid line, in the first value cell's number
   format (`$120,000.00`, `20.00%`, `8,000`); the value axis title one letter per line, centred
   on the plot; the category labels their size + 3 points under the plot (+ 1.5 × depth) and the
   category axis title the same again under them. AppleWorks prints them in this order.
5. The title box (stored line and fill, a 2-point black shadow when the chart says so) with the
   title centred (`Annual Report`: 12-point baseline 25 points under the chart's top).
6. The legend box, and per series (per wedge of a one-series pie) a 10-point swatch 8 points in
   and the name 21 points in, 17 points apart down the box, or side by side in a box too low for
   that (`Mortgage Analyzer`). Line and scatter charts show the framed marker.

Sheets with a saved print range leave out drawn objects whose centre lies right of it, as
AppleWorks does (`Home Budget`'s two pies, starting in column E of the range A–E and reaching
far past it, never print).

## Not decoded

- The pictures pictograms stack (`Annual Report`'s skier, `Lease vs Purchase`'s dollar sign).
- Bold and italic of chart texts, data labels, the 3D depth AppleWorks uses (we take 20 % of a
  bar's slot, and half the width for a tilted pie), the text styles' two flag words.
- Other gallery codes (area, hi-low and the rest) and their options.
