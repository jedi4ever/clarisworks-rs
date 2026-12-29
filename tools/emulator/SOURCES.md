# Emulator sources

Everything `fetch.sh` downloads, pinned by SHA-256. None of it is in git (`.gitignore`), none
of it runs on Linux: QEMU runs the Mac software; disk images are read as data (hfsutils,
7z, bchunk) inside the offline container. Fetched 2026-12-29.

| File in the cache | What | Source | Size (bytes) | SHA-256 | Published hash |
|---|---|---|---|---|---|
| `macos922.dsk` | Mac OS 9.2.2 system disk, bare HFS volume ("Macintosh HD") | Infinite Mac (`https://infinitemac.org/Disk/<chunk>.chunk`, chunk list in the site's `Mac OS 9.2.2 HD.dsk-*.js` module; project github.com/mihaip/infinite-mac, Apache-2.0 code) | 314,572,800 | `7346ea9e3f9f6fb4a7926cb38fe142a09cff6cdb96654655c0f8623d57e9f42b` | each 256 KiB chunk is named by its BLAKE2b-128 digest (salt `raw`); all 1,200 verified |
| `all-drivers.hda` | Apple partition map + Apple's disk driver partitions (1,824 blocks), prepended to bare volumes | `https://raw.githubusercontent.com/mihaip/infinite-mac/main/src/Data/Device%20Image%20Header%20(All%20Drivers).hda` | 933,888 | `6f0e41c1f9694d25a9620e8d150c267bb07dca2ce06e85d51e3e3d53eab7b17b` | none (git blob in the repo) |
| `aw6.7z` | AppleWorks 6 for Mac OS, version 6.0.4, original Apple CD Z691-2722-A, BIN/CUE in 7z | `https://archive.org/download/Z691-2722-A/AppleWorks%206%20-%20For%20Mac%20OS%20%5BZ691-2722-A%5D.7z` | 143,036,667 | `7342b8fc526e0ede7331ba6a81f9d505877ac195520031d91044891067e15fdd` | archive.org `_files.xml`: SHA-1 `32ccf546b0cdee446c6c3512f7d23e87b45ab923`, MD5 `0b8aa826ead0d2740c0f2d915cf73b92` (both match) |
| `aw6/aw601.iso` | the CD as a 2048-byte-sector HFS image (bchunk from the BIN/CUE) | derived from `aw6.7z` | 367,333,376 | `3229cb98252b5705b58a8e6eafb2d2ed5cf11210b89a02f39c2b0b0cf0833674` | — |
| `ready.img` | the installed, configured system (output of `setup.sh`) | built locally | 315,506,688 | written to `ready.img.sha256` per build (the installer stamps dates, so builds differ) | — |

Software from Ubuntu 24.04 packages inside the Docker image (`Dockerfile`): QEMU 8.2.2
(`qemu-system-ppc`, OpenBIOS), hfsutils, p7zip, bchunk, ghostscript, poppler-utils,
ImageMagick.

## Licensing

Mac OS 9 and AppleWorks 6 are Apple's copyrighted software, no longer sold or supported
(abandonware, but not free software). We use them only to print the maintainer's own
documents and public sample files for comparison, never redistribute them, and keep them out
of this repository (ADR 0031).
