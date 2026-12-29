# Text encoding

ClarisWorks stores text bytes with no encoding tag (ADR 0007). Detection:
`encoding_detection/`, `Document::detect_encoding` (ADR 0010). Report: `reports/encodings.md`.

## What the corpus shows

- **No header hint.** Header bytes 1–2 and 8–10 hold the creating application's version
  (`0299`/`050299` for ClarisWorks 5.0v1 for Windows, `07e1` for AppleWorks 6.2.9). The 8
  teacurran `_win` files and dexvert `example.cwk`/`example.cws` carry the Windows version,
  yet their high bytes are Mac Roman: `example.cwk` stores `\xd2Example content\xd3`, which
  libmwaw and Mac Roman decode as “Example content”. ClarisWorks for Windows converts to Mac
  Roman when saving; so a Windows version is no reason to pick Windows-1252.
- **Japanese files** (dexvert `書中見舞`, `差込データ`; generation byte 2, version `0649`) hold
  Shift-JIS: 161 and 23 double-byte lead bytes, 93 and 18 of them with a trail byte ≥ 0x80;
  they decode without error to 《ファックス番号》, 暑中お見舞い, 社名, 電話番号. libmwaw reads
  them as Mac Roman (mojibake in `corpus/oracle/`).
- **No Windows-1252 file** in the corpus that we know of. Spot checks of files with high bytes
  (`CSTReferralForm.cwk`, `DANSE.CWK`, `URGENCE.CWS`, the French and German address books)
  give sensible Mac Roman (’ “ ” é à ü •), matching libmwaw.

## Rules

1. **Shift-JIS** when every frame's text and field name decodes without error, Japanese
   characters (CJK punctuation, kana, kanji, full-width forms) are at least twice the other
   non-ASCII characters (and at least two), and at least two lead bytes — and a quarter of
   them — have a trail byte ≥ 0x80. The last rule rejects Mac Roman French
   (`Clients Horizons d'Aventures`: `Cat\x8egorie`, `effectu\x8es` decode without error to
   kanji, but all three pairs have an ASCII trail byte).
2. **Windows-1252** when its decoding scores higher than Mac Roman's: +2 per typographic
   punctuation mark, +1 per letter next to an ASCII letter (0 for a capital right after a
   lowercase letter), −5 per byte the encoding leaves undefined. Ties go to Mac Roman.
3. Otherwise **Mac Roman** (also pure ASCII).

Corpus result: 347 Mac Roman, 2 Shift-JIS (the two Japanese files), 0 Windows-1252; the
differential fails if this set changes (`reports/encodings-expected.txt`).
