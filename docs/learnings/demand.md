# Who needs this: asks, complaints and other tools

What people ask for when they try to open ClarisWorks and AppleWorks files, gathered
from public forums, bug trackers and tool pages (searched 2026-12-29). It tells us which
gaps matter to real users, not just to the corpus.

## What people ask for

| Ask or complaint | Where | Status here |
|---|---|---|
| Pictures show "QuickTime and a decompressor are needed" | [Ask LibreOffice](https://ask.libreoffice.org/t/quicktime-and-a-decompressor/55636) | done: QuickTime JPEG and TIFF pictures |
| Pictures in a document open as empty boxes; each saved by hand through Preview | [Apple Community 255499493](https://discussions.apple.com/thread/255499493) | done: `cwk images`, pictures in PDF and HTML |
| Drawings open as text only, or as a Writer document that cannot become a drawing | [TDF 128311](https://bugs.documentfoundation.org/show_bug.cgi?id=128311), [Ask LibreOffice 25447](https://ask.libreoffice.org/t/converting-writer-files-to-draw-files/25447), [macintoshhowto](https://www.macintoshhowto.com/software/open-old-clarisworks-appleworks-documents.html) | done: drawings laid out as pages (PDF, SVG) |
| 2,000 member cards with photos in drawing files, each photo to be saved as a JPEG | [Apple Community 7432751](https://discussions.apple.com/thread/7432751) | done: `cwk images` |
| Newsletters and cards with "structured images" lose most of their content | [r/applehelp](https://www.reddit.com/r/applehelp/comments/2n47h2/clarisworks_appleworks_cwk_conversion/) | done: layout and pictures |
| Painting documents: "extremely difficult to retrieve"; someone wrote a raw bitmap tool (bin2png) to get artwork out of an AppleWorks 6 file | [Apple Community 250494420](https://discussions.apple.com/thread/250494420), [kreativekorp/bin2png](https://github.com/kreativekorp/bin2png) | to check across both corpora |
| Database layouts and reports lost; only fields come across | FitzTopPicks (Vintage Disk Reader notes) | gap: layouts and reports |
| Move an AppleWorks 6 database to FileMaker: no DBF export, one file at a time | [Claris Community](https://community.claris.com/en/s/question/0D53w00005T07UPCAZ/) | partly: CSV with real field names; batch command missing |
| Hundreds of files to convert: family archives, a teacher's files, an office server kept on Mac OS X 10.4 for this | [Apple Community 4081411](https://discussions.apple.com/thread/4081411), [r/macsysadmin](https://www.reddit.com/r/macsysadmin/comments/4gv99n/) | partly: CLI per file; batch command missing |
| Files with no extension or lost resource fork look like unknown files | [Apple Community 253943032](https://discussions.apple.com/thread/253943032) | done: detected by content |
| A Linux distribution ships LibreOffice without the filter | [TDF 159542](https://bugs.documentfoundation.org/show_bug.cgi?id=159542) | done: one binary, no dependencies |
| Presentations and AppleWorks "Assistants"; Keynote stopped opening AppleWorks in 2013 | [Apple Community 3843329](https://discussions.apple.com/thread/3843329) | gap: AppleWorks 6 presentations |
| Japanese text comes out wrong in a 2026 Windows viewer | [SoyaTools](https://soyatools.com/wpd-viewer/) | to check: Japanese files in the corpus |
| "Only AppleWorks 6.2.9 on Mac OS X 10.6.8 opens them faithfully" (the stock answer) | Apple Community, many threads | the emulator reference measures this |
| French, German and Japanese users with the same problems; a Geneva school guide for teachers | [commentcamarche](https://forums.commentcamarche.net/forum/affich-30654916-applework-et-cwk), [edurec.ge.ch](https://edurec.ge.ch/site/utilisation-logiciel/tag/appleworks/), [note.com](https://note.com/ito3com/n/n14a9be359b5a?hl=en) | localised help text later |
| A ClarisWorks importer requested for OpenOffice since 2002 | [Super User 311673](https://superuser.com/questions/311673/importer-or-converter-for-clarisworks-cwk-format) | history |

## Archives

- [PRONOM](https://pronom.nationalarchives.gov.uk/fmt/736) asks for ClarisWorks 1 sample
  files; it has signatures per version and kind (for example `fmt/751`, AppleWorks 6
  database). Our kind and version detection could feed signature fixes.
- Libraries and archives (Canadian Centre for Architecture, Alexander Turnbull Library,
  university preservation plans) receive these files from donors and list them as at risk.
  They need checked output (PDF/A), a report of what was not converted, and format IDs.

## Other tools (all text or libmwaw based)

| Tool | Kind | Engine | Notes |
|---|---|---|---|
| [libmwaw online converter](http://libmwaw.sourceforge.net/convertMWAW.html) | browser | libmwaw (emscripten) | the original in-browser converter |
| [johnmcm.com AppleWorks viewer](https://johnmcm.com/appleworks-viewer) | browser | libmwaw (WASM) | Word, Excel, PDF, PNG, SVG; nothing uploaded |
| [filepeek.io](https://filepeek.io/cwk), [openoldfile.com](https://openoldfile.com/open/cwk/) | browser | libmwaw | PDF, ODT, Excel |
| [thawfile.com](https://thawfile.com) | browser | own | says spreadsheets, databases and drawings are not supported yet |
| [Legacy File Converter](https://legacyfileconverter.com/blog/appleworks-clarisworks-cwk) | Windows app | unknown | word processing only, to DOCX or PDF |
| [SoyaTools WPD viewer](https://soyatools.com/wpd-viewer/) | Windows app | unknown | tested on 48 files; Japanese text wrong |
| [Filixir](https://quartifex.com/work/filixir) | Windows app | unknown | finds old files across the PC |
| Key, Pages & Numbers File Opener | Windows app | unknown | also opens `.cwk` |
| [Document Converter](https://apps.apple.com/gb/app/document-converter/id957345035) | Mac app | libmwaw (likely) | batch to Office formats |
| Vintage Disk Reader | Mac app | libmwaw | reads disk images too |
| EazyDraw Retro | Mac app | own | imports AppleWorks drawings; only the old 32-bit version |
| [RetroFloppy](https://retrofloppy.com/formats/) | paid service | own and originals | converts per job |

None of them lays out pages from the file's own geometry or checks the result against
AppleWorks.

## What this means for the roadmap

1. The gaps closed so far (pictures, drawings, layout) are the most common complaints.
2. Next by demand: a batch command (`cwk convert DIR`), database layouts and reports,
   painting documents checked across the corpus, AppleWorks 6 presentations.
3. For archives: PDF/A output, a per-file report of what was skipped, PRONOM IDs.
