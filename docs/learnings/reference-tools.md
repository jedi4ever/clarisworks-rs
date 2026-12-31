# Reference tools (checked 2026-12-29)

Other readers and identification tools (OFV, teacurran, AbiWord, Siegfried, file, Tika) and how
each may be used: [other-parsers.md](other-parsers.md).

## libmwaw command-line tools

Debian/Ubuntu `libmwaw-tools` (0.3.22): `mwaw2text`, `mwaw2html`, `mwaw2raw`. `mwaw2csv` and
`mwaw2svg` exist in the source tree (`src/conv/`) but are not packaged; build from source to get
them.

## Full-debug dumps

`scripts/build-libmwaw-debug.sh` builds libmwaw with `--enable-full-debug`
(`-DDEBUG -DDEBUG_WITH_FILES`). Then

```sh
LD_LIBRARY_PATH=vendor-build/libmwaw-debug/src/lib/.libs \
  vendor-build/libmwaw-debug/src/conv/raw/.libs/mwaw2raw file.cwk
```

writes into the current directory `main-1.ascii` (every structure with offset, decoded fields
and hex) plus extracted pictures (`SNAP1.pct`) and resources (`*.plist`). Example lines from an
AppleWorks 6 drawing:

```text
0008c4 [GroupDef:f0=14,box=(55.2383x187.793<->269.289x423.887),ordering=1,zoneType=1,polygon,...]
000be0 [Entries(BitmapDef):bitmap,id=4,N=2,dataSz=22,headerSz=218,...,sz=138x152,]
```

`tools/coverage/ascii_dump.py` parses this format; `reports/coverage.md` summarises it.

## Generations seen by the coverage report

AppleWorks 6 files are the least explained by libmwaw (14.6% of bytes annotated, 47% bulk
data such as bitmaps, 38% not printed in the dump), against 93–96% for generations 1–2.
