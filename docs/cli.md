# `cwk` command reference

<!-- Generated from the help text by `make cli-docs`; a test fails when it drifts. -->

The same text is printed by `cwk --help`, `cwk help <command>` and `cwk <command> --help`.
Exit codes: 0 success (and help), 1 the conversion failed, 2 a usage error.

## `cwk --help`

```text
cwk 1.3.0: open ClarisWorks and AppleWorks documents as text, JSON, CSV, pictures,
PDF, HTML, Markdown, Word or Excel, or browse a folder of them.

Usage: cwk <command> [options] <file>
       cwk serve [options]
       cwk version | self-update

Inspect:
  info         Show what a document holds: kind, version, page, fonts, pictures
  text         Print the plain text in reading order
  json         Print the parsed document model as JSON

Convert:
  pdf          Render the pages to PDF
  html         Render the pages to one self-contained HTML file
  md           Convert to Markdown (CommonMark + GFM) in reading order
  svg          Write one SVG per page
  docx         Convert to a Word document (.docx)
  xlsx         Convert spreadsheets and databases to an Excel workbook (.xlsx)

Extract:
  images       Save every picture, painting and EPS at full resolution
  table        Spreadsheets and databases as CSV

Browse:
  serve        Browse a folder of documents in a web browser

Program:
  version      Print the version, commit, build date, target and features
  self-update  Replace this cwk with the latest release

Options:
  -h, --help     Print this help
  -V, --version  Print the version

Examples:
  cwk info letter.cwk                What the document holds
  cwk pdf letter.cwk                 Write letter.pdf
  cwk md --out export/ letter.cwk    Write export/letter.md and its pictures
  cwk table budget.cws > budget.csv  A spreadsheet as CSV
  cwk serve --root old-docs          Browse a folder at http://127.0.0.1:8640/
  cwk self-update                    Install the latest release

Run 'cwk help <command>' (or 'cwk <command> --help') for its options.
Exit codes: 0 success, 1 the conversion failed, 2 a usage error.
```

## `cwk info`

```text
cwk info: Show what a document holds: kind, version, page, fonts, pictures

Prints a report of the parsed document: its kind and AppleWorks generation, the
versions that saved and created it (with the platform, Mac or Windows) and its PRONOM
format id, the text frames, spreadsheets and databases, page size and margins, fonts,
styles, document summary, and every picture, bitmap and EPS with its size. A ClarisWorks 5
clip-art library also lists its entries in palette order: name, kind and size.

Usage: cwk info <file>

Arguments:
  <file>  A ClarisWorks or AppleWorks document (.cwk, .cws, or none)

Options:
  -h, --help  Print this help

Output:
  The report on standard output; nothing is written to disk.

Examples:
  cwk info letter.cwk                    Kind, version, pages, fonts, pictures
  cwk info letter.cwk | grep '^kind'     Just the document kind
  cwk info old.cwk | grep '^created by'  Which version and platform made it
```

## `cwk text`

```text
cwk text: Print the plain text in reading order

Prints the document's text in reading order, without formatting.
Date and time fields are left empty. A clip-art library: each entry's name, then the
text of its text boxes.

Usage: cwk text [--encoding NAME] <file>

Arguments:
  <file>  A ClarisWorks or AppleWorks document (.cwk, .cws, or none)

Options:
      --encoding NAME  Text encoding: auto, mac-roman, windows-1252 or shift-jis
                       (default: auto, detected per document)
  -h, --help           Print this help

Output:
  UTF-8 text on standard output.

Examples:
  cwk text letter.cwk                     The text, encoding detected
  cwk text --encoding shift-jis memo.cwk  Force Japanese (Shift-JIS)
  cwk text letter.cwk > letter.txt        Save it to a file
```

## `cwk json`

```text
cwk json: Print the parsed document model as JSON

Prints everything the parser read (header, text frames with style runs, tables,
graphics, pictures, page setup, styles) as pretty-printed JSON. The shape is described
in docs/HOW-IT-WORKS.md; it is the same JSON the WebAssembly parseToJson returns.

Usage: cwk json <file>

Arguments:
  <file>  A ClarisWorks or AppleWorks document (.cwk, .cws, or none)

Options:
  -h, --help  Print this help

Output:
  JSON on standard output.

Examples:
  cwk json letter.cwk > letter.json  Save the model
  cwk json letter.cwk | jq .header   Kind and generation only
```

## `cwk pdf`

```text
cwk pdf: Render the pages to PDF

Lays the pages out with the document's page size, margins, fonts (bundled Liberation
fonts), columns, text wrap, pictures and shapes, breaking pages where AppleWorks did.
No external programs are needed. A clip-art library becomes a contact sheet: every entry
at its own size with its name under it.

Usage: cwk pdf [--out FILE] [--encoding NAME] [--slide-notes] <file>

Arguments:
  <file>  A ClarisWorks or AppleWorks document (.cwk, .cws, or none)

Options:
      --out FILE       Write the PDF to FILE (default: <stem>.pdf in the current folder)
      --encoding NAME  Text encoding: auto, mac-roman, windows-1252 or shift-jis
                       (default: auto, detected per document)
      --slide-notes    Presentations: each slide's notes page after it (AppleWorks prints
                       the slides only)
  -h, --help           Print this help

Output:
  <stem>.pdf (the file name without its extension), or --out FILE; prints
  'wrote FILE (N pages, B bytes)' and any warnings. Date and time fields show the
  conversion time; set CWK_NOW=2026-07-03T09:05 for reproducible output. Characters
  outside the bundled fonts (CJK) are drawn as boxes; html and text keep them.

Examples:
  cwk pdf letter.cwk                       Write letter.pdf
  cwk pdf --out pdf/letter.pdf letter.cwk  Choose the output file
  CWK_NOW=2026-01-01 cwk pdf letter.cwk    Fixed date fields
```

## `cwk html`

```text
cwk html: Render the pages to one self-contained HTML file

The same page layout as pdf, as one HTML file with real, selectable text, pictures
embedded at full resolution and no scripts. It uses the browser's fonts.

Usage: cwk html [--out FILE] [--encoding NAME] [--slide-notes] <file>

Arguments:
  <file>  A ClarisWorks or AppleWorks document (.cwk, .cws, or none)

Options:
      --out FILE       Write the HTML to FILE (default: <stem>.html in the current folder)
      --encoding NAME  Text encoding: auto, mac-roman, windows-1252 or shift-jis
                       (default: auto, detected per document)
      --slide-notes    Presentations: each slide's notes page after it (AppleWorks prints
                       the slides only)
  -h, --help           Print this help

Output:
  <stem>.html, or --out FILE; prints 'wrote FILE'. Date and time fields show
  the conversion time (CWK_NOW fixes it, as for pdf).

Examples:
  cwk html letter.cwk                         Write letter.html
  cwk html --out site/letter.html letter.cwk  Choose the output file
```

## `cwk md`

```text
cwk md: Convert to Markdown (CommonMark + GFM) in reading order

Writes headings, emphasis, lists, footnotes, tables, links and pictures in reading
order. Pictures are written as files and linked, embedded as data: URIs, or left as
placeholders. A clip-art library is a gallery: a heading per entry, its picture (an SVG
file) and its text. Spec: docs/specs/markdown.md.

Usage: cwk md [--out FILE|DIR] [--images DIR|--no-images|--embed] [options] <file>
Also: cwk markdown

Arguments:
  <file>  A ClarisWorks or AppleWorks document (.cwk, .cws, or none)

Options:
      --out FILE|DIR      Write to FILE, or to DIR/<stem>.md with the pictures next to it
                          (DIR: an existing folder, a path ending in '/' or without an
                          extension; default: standard output)
      --images DIR        Write the pictures to DIR and link them
      --no-images         Placeholders only, no picture files
      --embed             Pictures inline as data: URIs (one file, larger)
      --html-inline       Underline as <u> (plain Markdown has none)
      --no-heading-guess  Headings from named styles only, not from big bold lines
      --headers           Include header and footer text
      --front-matter      Start with YAML front matter (title, source)
      --encoding NAME     Text encoding: auto, mac-roman, windows-1252 or shift-jis
                          (default: auto, detected per document)
  -h, --help              Print this help

Output:
  Markdown on standard output, or the file 'wrote FILE (B bytes)'. Pictures are
  named as by 'cwk images' (<stem>-picture-<n>.png, ...); with neither --out DIR,
  --images nor --embed they are placeholders.

Examples:
  cwk md letter.cwk > letter.md               Text only, picture placeholders
  cwk md --out export/ letter.cwk             export/letter.md and its pictures
  cwk md --embed --out letter.md letter.cwk   One file, pictures inside
  cwk md --front-matter --headers letter.cwk  With metadata and headers
```

## `cwk svg`

```text
cwk svg: Write one SVG per page

Draws each page as an SVG file: the same laid-out pages as pdf and html (text,
tables, shapes, pictures), text as real <text> spread to the PDF's widths. Date and time
fields show the conversion time (CWK_NOW).

Usage: cwk svg [--out DIR] [--encoding NAME] [--slide-notes] <file>

Arguments:
  <file>  A ClarisWorks or AppleWorks document (.cwk, .cws, or none)

Options:
      --out DIR        Folder for the pages, created if needed (default: current folder)
      --encoding NAME  Text encoding: auto, mac-roman, windows-1252 or shift-jis
                       (default: auto, detected per document)
      --slide-notes    Presentations: each slide's notes page after it (AppleWorks prints
                       the slides only)
  -h, --help           Print this help

Output:
  DIR/<stem>-page-<n>.svg for every page; prints 'wrote FILE' per page.

Examples:
  cwk svg drawing.cwk              drawing-page-1.svg, ... here
  cwk svg --out pages drawing.cwk  Into the folder pages/
```

## `cwk images`

```text
cwk images: Save every picture, painting and EPS at full resolution

Writes each picture in the document as a file: QuickDraw pictures as PNG, stored
JPEGs as .jpg, paintings as PNG, EPS copied as is, and the thumbnail AppleWorks saved.
Pictures that cannot be decoded are kept in their original form with a note. A clip-art
library also writes each entry as <stem>-entry-N.svg, cut to its art.

Usage: cwk images [--out DIR] [--format png|pict] [--no-preview] <file>

Arguments:
  <file>  A ClarisWorks or AppleWorks document (.cwk, .cws, or none)

Options:
      --out DIR          Folder for the files, created if needed (default: current folder)
      --format png|pict  png also draws PDF pictures as PNG (default: PDF kept); pict keeps .pct
      --no-preview       Skip the saved thumbnail (<stem>-preview.png)
  -h, --help             Print this help

Output:
  DIR/<stem>-picture-<n>.png (.jpg, .pct, .pdf or .bin), <stem>-bitmap-<n>.png,
  <stem>-eps-<n>.eps and <stem>-preview.png; prints 'wrote FILE (note)' per file,
  or 'no pictures found'.

Examples:
  cwk images letter.cwk                              Pictures into the current folder
  cwk images --out pictures --no-preview letter.cwk  Into pictures/, no thumbnail
  cwk images --format pict letter.cwk                Original QuickDraw pictures
```

## `cwk table`

```text
cwk table: Spreadsheets and databases as CSV

Prints the document's spreadsheet or database as CSV: formula results, formatted
numbers and dates as shown, and the real field names as the header row. With --out,
writes every spreadsheet and database in the document.

Usage: cwk table [--out DIR] [--encoding NAME] <file>

Arguments:
  <file>  A ClarisWorks or AppleWorks document (.cwk, .cws, or none)

Options:
      --out DIR        Write every table to DIR, created if needed
                       (default: print the main table)
      --encoding NAME  Text encoding: auto, mac-roman, windows-1252 or shift-jis
                       (default: auto, detected per document)
  -h, --help           Print this help

Output:
  CSV on standard output; with --out, DIR/<stem>-sheet<zone>.csv and
  DIR/<stem>-db<zone>.csv, printing 'wrote FILE' per table.

Examples:
  cwk table budget.cws > budget.csv  The spreadsheet as CSV
  cwk table --out csv report.cwk     Every table into csv/
```

## `cwk serve`

```text
cwk serve: Browse a folder of documents in a web browser

Serves a folder to a browser: a searchable file tree and, per document, the page
view, info, text, tables, pictures, PDF, JSON and Markdown, with a pages grid (g), an
info pane (i) and the page in the address (?page=N). Nothing outside --root is
reachable. There is no login: keep it on a private address. See docs/viewer.md.

Usage: cwk serve [--root DIR] [--host ADDR] [--port N] [options]

Options:
      --root DIR        Folder to serve (default: the current folder)
      --host ADDR       Address to bind (default: 127.0.0.1)
      --port N          Port (default: 8640; 0 picks a free one)
      --allow-any-host  Allow binding every interface (0.0.0.0, ::)
      --encoding NAME   Default text encoding: auto, mac-roman, windows-1252 or
                        shift-jis (default: auto)
      --workers N       Requests handled at once, 1 to 64 (default: 4)
      --cache-mb N      Conversion cache size in MiB (default: 256)
  -h, --help            Print this help

Output:
  Prints 'cwk serve: serving on http://ADDR:PORT/' on standard error and runs
  until stopped. Pictures are shrunk for the screen only; downloads are full size.

Examples:
  cwk serve --root old-docs                http://127.0.0.1:8640/
  cwk serve --root old-docs --port 0       Any free port
  cwk serve --host 100.64.0.1 --root docs  A private (e.g. VPN) address
```

## `cwk version`

```text
cwk version: Print the version, commit, build date, target and features

Says exactly which cwk this is: the version, the git commit and date it was built
from (SOURCE_DATE_EPOCH or the commit's date, so builds stay reproducible), the target it
was built for and the cargo features compiled in. 'cwk --version' prints the short form.

Usage: cwk version [--json]

Options:
      --json  One JSON object instead of text
  -h, --help  Print this help

Output:
  Text (or JSON) on standard output.

Examples:
  cwk version                         Version, commit, date, target, features
  cwk version --json | jq -r .commit  Just the commit
```

## `cwk self-update`

```text
cwk self-update: Replace this cwk with the latest release

Asks GitHub for the latest release of jedi4ever/clarisworks-rs, and when it is newer
downloads this platform's archive over HTTPS, checks it against the release's SHA256SUMS
(a mismatch changes nothing) and swaps the running binary for the new one. Copies owned
by a package manager (Homebrew, /usr/bin, cargo install) are left to it. See docs/install.md.

Usage: cwk self-update [--check]
Also: cwk update

Options:
      --check  Only report whether a newer release exists
  -h, --help   Print this help

Output:
  What it found and did on standard output; download progress on standard error.
  Exit code 1 when no release exists yet, the download fails or the checksum differs.

Examples:
  cwk self-update --check  Is there a newer release?
  cwk self-update          Install it
```
