# Control bytes inside text

From libmwaw `ClarisWksText::sendText`; how `plain_text.rs` renders them.

| Byte | Meaning | Plain text |
|---|---|---|
| 0x00 | end of text (only as the final byte) | removed |
| 0x01 | column break | removed |
| 0x02 | footnote anchor (token) | removed |
| 0x03 | graphic anchor (token) | removed |
| 0x04 | date field | removed |
| 0x05 | time field | removed |
| 0x06 | page-number field | removed |
| 0x07 | footnote index | removed |
| 0x08 | optional hyphen | removed |
| 0x09 | tab | tab |
| 0x0a | line break inside a paragraph | newline |
| 0x0b | page break | newline (libmwaw's text output writes one; corpus) |
| 0x0c | section break | removed |
| 0x0d | end of paragraph; the final one is dropped | newline |

Fields and anchors will become model nodes when the token block is decoded (roadmap 0.2).
