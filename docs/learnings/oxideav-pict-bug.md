# oxideav-pict: `fontName` (`$002C`) dataLength read as inclusive of itself

Draft of an upstream issue for <https://github.com/OxideAV/oxideav-pict>. **Not filed**; the
maintainer of this repo decides whether to file it. Version checked: `oxideav-pict 0.0.8`
(the version `cwk-cli` pins).

## Title

`decode` rejects real-world PICTs: `fontName nameLength 9 exceeds remaining 7 bytes`

## Summary

`decode()` fails on every version 2 picture in our corpus that contains a `FontName`
opcode (`$002C`), with `invalid data: fontName nameLength 9 exceeds remaining 7 bytes`. The
decoder treats the opcode's 16-bit `dataLength` as *including the length word itself*
(`decoder.rs`, `OP_FONT_NAME` arm: `remaining = n - 5`), but the files store the number of
bytes *after* the length word (`3 + nameLength`). `ops::build_font_name` writes the same
inclusive value, so the crate round-trips its own output and the bug does not show in its tests.

## Evidence

Seven pictures in four ClarisWorks 5 stationery documents (Infinite Mac's ClarisWorks 5 disk
image; public), all produced by the classic Mac OS QuickDraw picture recorder. Each contains one
`FontName` opcode, always the same bytes:

```text
00 2c  00 0c  00 15  09  48 65 6c 76 65 74 69 63 61
opcode len=12 id=21  n=9 "Helvetica"
```

`12 = 2 (old font id) + 1 (name length) + 9 (name)`: the bytes after the length word. The
crate computes `remaining = 12 - 5 = 7 < 9` and errors.

| Picture (document, n-th picture) | Frame | `$002C` offset in the PICT data |
|---|---|---|
| Family and Friends List, 1 | 453x235 | 0x100 |
| Lab Report, 2 | 332x193 | 0x86 |
| Lease vs Purchase, 1 | 172x53 | 0x88 |
| Lease vs Purchase, 2 | 18x32 | 0x5c |
| Lease vs Purchase, 3 | 18x32 | 0x5c |
| Lease vs Purchase, 4 | 18x32 | 0x5c |
| Names and Addresses, 2 | 123x68 | 0x1bae |

Offsets are from the start of the picture (the size word), without the 512-byte file header.
Across all 178 PICTs in the corpus every `FontName` opcode uses `3 + nameLength`; none uses
`5 + nameLength`.

Confirmation: patching only the length word of each `$002C` from 12 to 14 (the value the crate
expects) makes all seven decode (`Ok` with the frame sizes above). Nothing else in these
pictures trips the decoder.

Inside Macintosh: Imaging With QuickDraw, Table A-2 gives the opcode's total additional data as
`5 + nameLength`; with a 2-byte length word that leaves `3 + nameLength` for the length value,
which is what the files contain, and it matches how every other length-prefixed opcode (for
example `LongComment`, the reserved `$00xx` opcodes) counts bytes after the length word.

## Minimal reproduction

```rust
// Version 2 header, then FontName as QuickDraw writes it, then OpEndPic.
let mut pict = vec![0, 0, 0, 0, 0, 0, 0, 10, 0, 10];          // size, frame 10x10
pict.extend([0x00, 0x11, 0x02, 0xff, 0x0c, 0x00]);           // version 2, header op
pict.extend([0xff, 0xfe, 0, 0]);
pict.extend([0; 20]);
pict.extend([0x00, 0x2c, 0x00, 0x0c, 0x00, 0x15, 0x09]);     // FontName, len 12, id 21, n 9
pict.extend(b"Helvetica");
pict.extend([0x00, 0xff]);                                   // OpEndPic
assert!(oxideav_pict::decode(&pict).is_ok());                // fails on 0.0.8
```

## Suggested fix

- Decoder: read `n`, then old font id and name length; the name must fit in `n - 3`; then
  skip to the end of the `n` bytes after the length word (`n - 3 - nameLength` padding).
- Encoder (`build_font_name`): write `3 + name.len()`.
- Optionally tolerate the old inclusive form when `nameLength == n - 5` (only the crate itself
  wrote it), so pictures made by earlier versions still decode.

## Workaround on our side

None applied. `cwk images` writes these seven as `.pct` files with a note. Patching the
length word before decoding would work but needs the opcode's position, which only a full
opcode walk gives reliably; a byte-pattern search could also hit pixel data. Fixing it upstream
(and bumping the pin) is the clean route.
