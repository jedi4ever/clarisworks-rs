# 0059. Presentations: one page per slide, the master underneath

Status: accepted (2026-12-30). Builds on [ADR 0014](0014-graphics-zones-and-reading-order.md)
(zone graph), [ADR 0041](0041-drawing-page-grid.md) (clipped drawing pages) and
[ADR 0052](0052-character-styles-and-record-pictures.md) (documents made in the emulator).

## Context

AppleWorks 6 added presentations (document kind 5). libmwaw reads them
(`ClarisWksPRParser`, `ClarisWksPresentation`); we treated them like any other document: every
text box of every slide, master slide and notes page flowed onto one page. No public or
private file is a presentation, and AppleScript can make an empty presentation but cannot add
slides, text or notes, so there was nothing to decode from. The emulator disk, though, holds
AppleWorks's own six presentation templates, and the interface can be driven over QMP.

## Decision

1. **Evidence without committing Apple's files.** The six templates are decoded and printed
   on the emulator host only (like the corpus). Our own documents come from
   `guest/make-slides.applescript` + `make_slides.py`: the guest makes a presentation and
   signals the steps; the host types and draws with the arrow pointer it finds in screendumps
   (`slide_gui.py`: steer to the start with the pointer tool, steer to the tool while recording
   the moves, click, replay the moves backwards, drag). Those documents are ours and are
   committed as fixtures with libmwaw's text for them.
2. **Model** (`Document::presentation`): the background zone and master group named by the
   presentation zone, then the master slides, the slides in show order and the notes pages
   from the three lists after it (`docs/format/presentations.md`). The n-th notes page belongs
   to the n-th slide.
3. **Pages.** `Document::layout()` gives one page per slide: the slide zone's objects, whose
   first is the link to the master group, so the background is drawn underneath. Master
   slides are templates AppleWorks copies into new slides and never prints: they are not drawn.
   Writers clip each page to the content area, as AppleWorks cuts objects at the slide edge.
4. **Notes are an option**, off by default as in AppleWorks (which printed 15 pages for the
   templates' 15 slides): `RenderOptions::slide_notes`, `cwk pdf|html|svg --slide-notes`. A
   notes page is drawn from its zone without the master.
5. **Text as libmwaw.** `plain_text` sends slide by slide the slide's text boxes in drawing
   order, then its notes text; Markdown writes `## Slide N: name` before each slide. The
   comparison with `mwaw2text` drops its `##### Page N #####` separator lines.

## Consequences

- Presentations print the right number of pages with the background under each slide; the
  text matches libmwaw word for word on all templates and synthetic documents.
- Transitions and other show settings (the list entries' last value, the folder record) and
  the notes page's half-size slide picture are not read. The GUI generator depends on the
  palette positions of AppleWorks 6.0.4 at 1024 × 768 on the ready image; a moved palette
  breaks it (each document's screenshot shows what happened).
