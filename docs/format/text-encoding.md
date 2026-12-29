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

## What a larger private test set shows

A private set of 1367 readable documents (mostly AppleWorks 6, Dutch; not published) has
1027 files with non-ASCII text, and in all of them libmwaw's text agrees with Mac Roman
(`tools/survey/encoding_check.py` compares the non-ASCII characters of `cwk text --encoding
E` with the oracle, counts only). The first rules read 242 of them as Windows-1252 and 3 as
Shift-JIS. Why, by byte (counts over the 245 files):

- Mac Roman `ë` (0x91) is Windows `‘`: 1193 times, 843 of them after a letter and before a
  space (`Belgi‘ `), 160 inside a word. `ï` (0x95) is `•` inside a word 100 times. Scored as
  typographic punctuation, each outweighed the Mac letter.
- Mac Roman no-break space (0xca, option-space) is Windows `Ê`, a letter next to a letter: 871
  times.
- Mac Roman `†` (0xa0) is the Windows no-break space; genealogy text uses it before dates.
- Mac Roman `ç` and `è` (0x8d, 0x8f) are bytes Windows-1252 leaves undefined (33 times).
- The 3 Shift-JIS files decode without error to kanji, but have no Japanese font.

## Rules

1. **Shift-JIS** when the document uses a Japanese font (a run's font or a font-table entry
   with a Japanese script number or an Osaka-like name, `style/font_encoding.rs`) and every
   frame's text and field name decodes without error, Japanese
   characters (CJK punctuation, kana, kanji, full-width forms) are at least twice the other
   non-ASCII characters (and at least two), and at least two lead bytes — and a quarter of
   them — have a trail byte ≥ 0x80. The last rule rejects Mac Roman French
   (`Clients Horizons d'Aventures`: `Cat\x8egorie`, `effectu\x8es` decode without error to
   kanji, but all three pairs have an ASCII trail byte).
2. **Windows-1252** only with positive evidence, and when its decoding scores higher than
   Mac Roman's:
   - no byte Windows-1252 leaves undefined (0x81, 0x8d, 0x8f, 0x90, 0x9d);
   - at least one Windows lowercase accented letter (0xdf–0xff except 0xf7) next to an ASCII
     letter, or a Windows apostrophe (0x92) inside a word;
   - score: +2 per typographic punctuation mark where it fits (an opening quote not after a
     letter or digit, a closing quote or dash not inside a word, a bullet after a space or at
     the start), −2 where it does not; +1 per letter next to an ASCII letter (0 for a capital
     right after a lowercase letter); +1 per no-break space next to a letter or high byte;
     −5 per undefined byte. Ties go to Mac Roman.
3. Otherwise **Mac Roman** (also pure ASCII).

Corpus result: 347 Mac Roman, 2 Shift-JIS (the two Japanese files), 0 Windows-1252; the
differential fails if this set changes (`reports/encodings-expected.txt`). Private set: 1367
Mac Roman, 0 Windows-1252, 0 Shift-JIS (was 1122 / 242 / 3). The Windows-1252 rule is still
checked only on synthetic text: no Windows-1252 document is known.
