# Markdown export

`cwk md`, WASM `renderMarkdown`, and the markdown tab of `cwk serve` write a document as
CommonMark with three GitHub extensions (pipe tables, footnotes, strike-through), in reading
order. Decision record: [ADR 0026](../adrs/0026-markdown-reading-order-writer.md). Code:
`crates/clarisworks-render/src/markdown_writer/`.

## Command line

```sh
cwk md letter.cwk > letter.md                  # placeholders for pictures
cwk md --out export/ letter.cwk                # export/letter.md + export/letter-picture-1.png ...
cwk md --out letter.md --images pics letter.cwk
cwk md --embed --front-matter letter.cwk       # pictures as data: URIs, YAML header
```

| Option | Effect |
|---|---|
| `--out FILE` | write the Markdown there (no pictures unless `--images`) |
| `--out DIR` | an existing directory, or a path ending in `/` or without extension: `DIR/<stem>.md`, pictures in `DIR` |
| `--images DIR` | write the pictures to `DIR` as `cwk images` does and link them |
| `--no-images` | placeholders only, even with `--out DIR` |
| `--embed` | pictures as PNG/JPEG `data:` URIs |
| `--html-inline` | underline as `<u>…</u>` (raw HTML) |
| `--no-heading-guess` | headings from named styles only |
| `--headers` | header text before the body, footer text after it |
| `--front-matter` | YAML front matter |
| `--encoding NAME` | as `cwk text` (`auto` by default) |

## Mapping

| ClarisWorks | Markdown | Notes |
|---|---|---|
| paragraph end (CR), page break | blank line between blocks | page, column and section breaks write nothing |
| line break inside a paragraph (LF) | hard break `\` at line end | |
| empty paragraph | nothing | spacing only |
| bold | `**text**` | |
| italic | `*text*` | |
| strike-through | `~~text~~` | GFM |
| underline | nothing, or `<u>text</u>` with `--html-inline` | |
| outline, shadow, size, font, colour | nothing | adjacent runs that differ only here merge |
| named style "Heading 2", "Title", "Kop 1", "Überschrift", "Titre", "見出し" … | `## text` | level from the first number (1–6); title words 1, others 2; "Header" needs a digit |
| short bold paragraph ≥ 2 pt above the body size | `#`…`######` by size rank | heuristic, `--no-heading-guess` turns it off |
| paragraph starting `•`, `-`, `–`, `*`, `·`, `◦`, `▪`, … + space/tab | `- text` | marker removed |
| paragraph starting `12.` or `3)` + space/tab | `12. text` / `3) text` | number and delimiter kept |
| list indent (ruler left indent) | nested items | indents ranked within a run of items, one level deeper at most |
| footnote anchor | `[^n]` | numbered in citation order |
| footnote frame | `[^n]: text` at the end | later paragraphs indented 4 spaces; uncited notes as plain paragraphs |
| merge field | `«name»` | as `cwk text` |
| date, time, page number fields | nothing | as `cwk text` |
| inline picture (graphic token) | `![picture N](file)` where the token is | |
| page-anchored picture (word processing) | between the body paragraphs around it | after the last paragraph that starts above it on its page (PDF body flow vs `Document::layout`; ADR 0028) |
| other pictures, bitmaps | after the text, file order | `picture N` = numbering of `cwk images` |
| URL link (`MARK` `LURL`) | `[text](url)` | only `http`, `https`, `mailto` (`links::safe_url`); others plain text |
| bookmark | nothing, or `<a id="bookmark-N"></a>` with `--html-inline` | |
| link to a bookmark | plain text, or `[text](#bookmark-N)` with `--html-inline` | links to other files: plain text |
| EPS | `[EPS N](file.eps)` link | browsers cannot show EPS |
| picture without a file | `\[picture N\]` | default without an output directory |
| text boxes, frames | own blocks, zone reading order | |
| headers, footers | omitted | `--headers` |
| spreadsheet document | pipe table, header `A`, `B`, `C` … | first row is not assumed to be a header |
| database document | pipe table, header = field names | |
| spreadsheet frame | pipe table after the text | |
| numeric column | `---:` (right-aligned) | every filled cell is a number |
| `\|` or line break in a cell | `\|`, `<br>` | |
| more than 2000 rows or 64 columns | cut, with an italic note under the table | |
| saved preview picture | nothing | |

## Escaping

- Inline, everywhere: `` \ * _ ` [ ] < ~ | `` get a backslash; `&` before a letter, digit, `#`
  or at the end of a piece (an entity could start).
- At the start of every output line: `#`, `>`, `-`, `+`, `=` and an ordered-list number
  (`1.`, `2)`).
- In headings every `#` (a trailing `#` would close the heading).
- Leading and trailing white space of a line is dropped (four spaces would start a code
  block, two trailing spaces a hard break).
- Link destinations: `%` becomes `%25`; names with other characters than letters, digits and
  `-_./~+` go in `<…>`.

## Emphasis placement

CommonMark only takes `*` and `~` runs as markers when they flank text, so:

1. white space at a face change goes outside the markers;
2. a piece with no letter or digit keeps the faces already open (a bold `.` after plain
   text stays plain);
3. punctuation between a marker and a letter moves outside the marker
   (`word**"x"**` → `word"**x"**`, `**Note:**Text` → `**Note**:Text`).

Checked by parsing the output with `pulldown-cmark` (tests only): on the 349 public corpus
files no `*`, `_`, `~`, backtick, backslash, `<`, `&`, `#` or `|` is lost or added in the
text a reader sees (`markdown_corpus_test.rs`).

## Front matter

```yaml
---
title: "letter"
kind: word-processing
generation: ClarisWorks 5
source: "letter.cwk"
---
```

The title and author come from the document summary (`Document::summary`,
`front_matter::summary_title`); without one the title is the file name.

## Not covered

- List labels stored in rulers (`Ruler::list`, `lists::ruler_list_label`) make list items:
  bullet, diamond, checkbox and leader labels become `-`, numbered styles `1.` (Markdown
  has no letter or Roman lists). Typed markers are still recognised in other paragraphs.
- Styles named through a parent ruler style (libmwaw `getRulerName`): hook
  `paragraphs::style_name`.
- Bullets after a line break inside one paragraph stay text.
- Page-anchored pictures are placed only among the paragraphs of a word-processing body;
  in drawings and other frames they still follow the text.
- Links anchored on objects (pictures, buttons) and links to other files are not written.
- AppleWorks 6 table frames (cells stored as text frames) are not written as tables.
