# 0028. Links and bookmarks in every writer; Markdown pictures in place; the markdown tab with pictures

Status: accepted (2026-12-29)

## Context

ClarisWorks 5 keeps bookmarks, URL links and document links in the `MARK` zone of the end
table (`docs/format/marks.md`). libmwaw reads only the zone header and emits nothing, so
no converter showed them. In the public corpus 49 stationery files hold 53 bookmarks, 24
URL links and 361 document links (54 of them to a bookmark of the same file); the private
set (all AppleWorks 6) has none. The Markdown writer put every picture that no token shows
after the text, far from where the page shows it, and the viewer's markdown tab showed the
Markdown source with placeholders instead of pictures.

The document is untrusted: a URL stored in it may be `javascript:`, `data:` or `file:`, and
its text may hold HTML.

## Decision

1. **Model.** `Document::marks` (`Mark`: id, name, `MarkKind` bookmark / URL / document
   link, `MarkAnchor` text range / object / unplaced). v5 only: v6 lists are laid out
   differently and no file has one to check against. `Limits::max_marks` caps them.
2. **One allow-list for every writer.** `clarisworks_render::links::safe_url` keeps only
   absolute `http`, `https` and `mailto` URLs of printable ASCII without `<>"'\` or the
   backquote; everything else stays plain text in PDF, HTML, Markdown and the viewer preview.
3. **Marks ride on the text style.** `TextStyle::link` and `TextStyle::bookmark` hold the
   mark index; text is cut at mark edges, so layout carries them to every segment without
   new layout code. A `LinkTable` (in `DocumentInfo`) resolves indexes to targets. A bookmark
   covers everything from its position to the next bookmark: its own character is usually
   an inline graphic that draws nothing (all 5 bookmarks of the web page stationery), so
   its place is the first text shown at or after it. An inline object that carries a mark
   leaves an empty segment of its width behind.
4. **PDF.** One link annotation per line and run of linked segments (URI action, or the
   bookmark's named destination); each bookmark is a named destination at its first
   segment; the outline lists the bookmarks in page order. Without bookmarks the outline
   lists the body's headings (the Markdown writer's detection, placed by the body flow),
   nested by level.
5. **HTML.** `<a href rel="noopener noreferrer">` around linked spans; the first span of a
   bookmark gets `id="bookmark-N"`; links to bookmarks that are not laid out stay text.
6. **Markdown.** `[text](url)` for allowed URLs; bookmarks as `<a id>` anchors and links to
   them as `[text](#bookmark-N)` only with `--html-inline` (otherwise nothing and plain
   text). Plain text output is unchanged (libmwaw does not emit marks either).
7. **Markdown pictures in place.** A page-anchored picture goes after the last body
   paragraph that starts above it on its page: paragraph places come from the PDF body flow
   run without drawing (`build::body_paragraph_places`), picture places from
   `Document::layout`. Inline pictures stay at their token; other documents keep pictures
   after the text.
8. **Viewer markdown tab.** The server renders the Markdown with **pulldown-cmark** (MIT,
   pinned `=0.13.6`, already a dev-dependency; feature `html`) and filters its events: raw
   HTML becomes text, links are kept only through `safe_url` (written by us with
   `rel="noopener noreferrer"`), images only when their `pictures/<file>` path is an asset of
   the conversion (served by `/asset?step=markdown`). The source stays below in a
   `<details>`. Downloads: `/md` (placeholders, as before) and `/mdzip`, a `.zip` of
   `<stem>.md` and `pictures/` at full resolution.
9. **ZIP without a dependency.** The archive is written by our own 100-line stored-only
   writer (`serve/zip.rs`: CRC-32, UTF-8 names, no ZIP64; names that are absolute or climb
   out are refused). Pictures are PNG or JPEG already, so deflate would save little; the
   `zip` crate would bring deflate and its dependencies for nothing.

## Consequences

- Links and bookmarks work in the 49 public files; 0 private files have marks.
- Links on an inline picture are lost in HTML (the picture is lifted out of the text); in
  the PDF they keep an annotation over the picture's width.
- Document links to other files (alias records) and object-anchored marks (274) are not
  shown: there is no file to link to and objects carry no style.
- The heading outline costs one more body flow per PDF of a document without bookmarks.
