# Embedded PostScript (EPS)

A placed EPS graphic is stored like an embedded picture: a 32-bit length followed by that many
bytes, here the PostScript program text instead of PICT data. `postscript.rs` finds them
(`Document.postscript`); `cwk images` writes them byte for byte as `<name>-eps-<n>.eps`.

**corpus:** 2 programs, "One-Fold BW" (`CHAMP.EPS`, 70 906 bytes) and "Loan Calculator"
(`OLDCAR.EPS`, 45 536 bytes), both made by "CLARIS EPSF Export Filter V1.0". Each sits right
after the PICT picture that ClarisWorks shows on screen (the preview of the EPS), and the next
`DSET` zone starts right after its last byte (`%%Trailer` / `end`). libmwaw dumps the first as
`PICT-2` (its generic embedded-object path; `ClarisWksDocument::readZone`); it does not dump the
second.

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | length L |
| 4 | L | program: first line `%!PS-Adobe-<v> EPSF-<v>`, DSC comments, body |

Validation: the text starts with `%!PS-Adobe-` (Adobe Document Structuring Conventions 3.0),
its first line contains ` EPSF-` (Adobe EPSF 3.0 spec: an EPS file's first line names the EPSF
version), the 4 bytes before it hold a length that fits in the file. Programs without the EPSF
mark (plain PostScript, printing code) are not taken. Mentions of "EPSF" in other places (file
type codes, translator names in text) do not start with `%!PS-Adobe-` and are ignored.

`PostScript::bounding_box` reads the `%%BoundingBox: llx lly urx ury` header comment
(integers, points); `(atend)` or a missing comment gives `None`. Corpus: `21 630 231 774` for
`CHAMP.EPS`.
