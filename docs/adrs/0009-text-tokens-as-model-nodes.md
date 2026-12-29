# 0009. Text tokens are model nodes; plain text follows libmwaw's reading order

Status: accepted (2026-12-29)

## Context

Footnotes, mail-merge fields, page-number fields and inline graphics are stored in a token
block next to the text, each pointing at a character position (and, for footnotes and
graphics, at another zone). Six word-processing files differed from libmwaw because the
tokens were ignored. Inline graphics are graphics groups; fully decoding groups (boxes,
styles, z-order) is roadmap 0.4.

## Decision

- `TextFrame.tokens: Vec<Token>` holds every token with its position, decoded `TokenKind` and
  file offset; field names are read into `TokenKind::Field`. A token block that does not
  validate is dropped, the text kept.
- `Document.zones: Vec<ZoneSummary>` summarises every non-text zone: id, kind and, for
  graphics groups, the object type list with referenced zone ids. Only what inline graphics
  need; the full graphics model can replace or extend it.
- `Document::plain_text` renders a `Renderer` over frames and zones: footnote markers and
  footnote text, `«field»` names, and the text boxes of inline graphics that libmwaw sends as
  text rather than as a picture (rules in `docs/format/text-tokens.md`).

## Consequences

The 6 files match (159 → 164 matches). Text that libmwaw puts inside drawn pictures is left
out, as libmwaw does, even though it is real text; a later "all text" mode could include it.
The drawability rule mirrors libmwaw's output choice, not a format fact; if a renderer of our
own (SVG) lands, the plain-text rule may diverge from it on purpose.

## Update: merged with the graphics model (ADR 0014)

`Document.zones` / `ZoneSummary` / `GroupObject` were replaced by `Document.graphics`
(`GraphicsZone`, with one `ZoneKind`). The `Renderer` was folded into the zone-graph reading
order: tokens are walked by `layout/text_pieces.rs` (footnotes `[n]` in place and `[n] text`
after the paragraph, `«field»` names, inline groups and inline text zones), and the
drawability rule is `layout/picture_rules.rs`. `TextFrame.tokens` is unchanged.
