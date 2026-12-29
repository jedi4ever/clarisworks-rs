# Visual comparison: saved previews against our PDF page 1

AppleWorks 6 files store the application's own thumbnail of page 1. These tools render
every file with `cwk pdf`, rasterise page 1 and score it against that thumbnail, so a
renderer change can be measured over a whole folder. Method, metric definitions and the
latest findings: `docs/learnings/visual-checks.md`.

| File | What it does |
|---|---|
| `run.sh` | the whole run: render, score, report (Docker for the scoring stage) |
| `compare_previews.py` | stage `render` (stdlib, runs `cwk`) and stage `score` (pdftoppm + `score.py`) |
| `score.py` | the metrics for one preview / page pair (numpy + Pillow) |
| `report.py` | summary line, flag counts, distributions, worst files, cluster table |
| `symptoms.py` | one structural symptom per file (the clusters) |
| `sheet.py` | contact sheets (preview, ours) with the scores in the label |
| `Dockerfile` | `cwk-visual` image: poppler-utils, python3-numpy, python3-pil |

## Run

```sh
tools/visual/run.sh target/release/cwk corpus/files WORK       # Docker scores
VISUAL_NATIVE=1 tools/visual/run.sh target/release/cwk corpus/files WORK   # host has the tools
```

`WORK` gets `<id>.preview.png`, `<id>.pdf`, `<id>.page.png`, `render.jsonl`,
`scores.jsonl` and `report.txt`. Its first line is the summary to compare between runs:

```text
visual score: 39/41 match (95.1%); median layout 0.277; no-page 0; blank-ours 2; ...
```

Contact sheets (inside the image: `docker run --rm -v WORK:/work cwk-visual python3
/tools/sheet.py ...`):

```sh
tools/visual/sheet.py WORK/scores.jsonl --work WORK --select worst --count 48 --out worst.png
tools/visual/sheet.py WORK/scores.jsonl --work WORK --select good --count 24 --out good.png
tools/visual/sheet.py WORK/scores.jsonl --work WORK --select symptom:picture-black --columns 2 --count 8 --out s.png
```

`WORK` and the sheets name and show the documents: for private files keep them on the
machine that holds the files, and report only ids and counts.

## Tests

`cd tools/visual && python3 -m unittest -q test_report test_score` (synthetic images;
`test_score` is skipped without numpy and Pillow).
