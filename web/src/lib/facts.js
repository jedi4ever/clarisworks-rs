// The info pane's facts as label/value rows (ADR 0060), from the summary (summaryJson), the
// document facts (documentInfo) and the File. Pure, so it is tested; the pane renders the rows
// as text only.
import { formatBytes } from "./files.js";

const PAPERS = [
  ["US Letter", 612, 792], ["US Legal", 612, 1008], ["Tabloid", 792, 1224], ["A3", 842, 1191],
  ["A4", 595, 842], ["A5", 420, 595], ["B5", 499, 709], ["Executive", 522, 756],
];

/** The paper's name for a page of `width` × `height` points (2 pt tolerance), or null. */
export function paperName(width, height) {
  const near = (a, b) => Math.abs(a - b) <= 2;
  for (const [name, w, h] of PAPERS) {
    if (near(width, w) && near(height, h)) {
      return name;
    }
    if (near(width, h) && near(height, w)) {
      return `${name}, landscape`;
    }
  }
  return null;
}

const round = (n) => Math.round(n * 10) / 10;

/** "612 × 792 pt (US Letter; 8.5 × 11 in)". */
export function pageSize(page) {
  if (!page) {
    return null;
  }
  const name = paperName(page.width_pt, page.height_pt);
  const inches = `${round(page.width_pt / 72)} × ${round(page.height_pt / 72)} in`;
  return `${round(page.width_pt)} × ${round(page.height_pt)} pt (${name ? `${name}; ` : ""}${inches})`;
}

/** "top 36, left 36, bottom 36, right 36 pt". */
export function margins(page) {
  const m = page && page.margins;
  return m ? `top ${round(m.top)}, left ${round(m.left)}, bottom ${round(m.bottom)}, right ${round(m.right)} pt` : null;
}

const KINDS = { WordProcessing: "word processing", Drawing: "drawing", Spreadsheet: "spreadsheet",
  Database: "database", Painting: "painting", Presentation: "presentation" };

/** The document kind as words ("word processing"), from the header's kind. */
export function kindName(kind) {
  if (typeof kind === "string") {
    return KINDS[kind] || kind;
  }
  return kind && typeof kind === "object" ? `unknown (${JSON.stringify(kind)})` : null;
}

const plural = (n, one, many) => `${n} ${n === 1 ? one : many}`;

/**
 * [label, value] rows: kind, version, creator, PRONOM id, pages or slides, page size,
 * margins, encoding, words, characters, fonts, pictures, tables, charts, movies, the stored
 * summary fields, file size and the file's date. Rows without a value are left out.
 */
export function factRows(summary, info, file) {
  const counts = (summary && summary.counts) || {};
  const facts = info || {};
  const rows = [
    ["kind", summary && summary.library ? "clip-art library" : kindName(summary && summary.kind)],
    ["saved by", facts.version || (summary && summary.generation)],
    ["created by", facts.created_by],
    ["PRONOM", facts.pronom],
    ["pages", Number.isInteger(facts.pages) ? facts.pages : null],
    ["library entries", Number.isInteger(facts.entries) ? facts.entries : null],
    ["slides", Number.isInteger(facts.slides) ? `${facts.slides}${facts.masters ? ` (${plural(facts.masters, "master", "masters")})` : ""}` : null],
    ["page size", pageSize(summary && summary.page)],
    ["margins", margins(summary && summary.page)],
    ["text encoding", summary && summary.detected_encoding],
    ["words", facts.words],
    ["characters", facts.characters],
    ["fonts", Array.isArray(facts.fonts) && facts.fonts.length ? facts.fonts.join(", ") : null],
    ["pictures", counts.pictures],
    ["tables", counts.tables],
    ["charts", facts.charts || null],
    ["movies", facts.movies || null],
  ];
  for (const [name, value] of Object.entries((summary && summary.summary) || {})) {
    rows.push([name, value]);
  }
  if (file) {
    rows.push(["file size", `${formatBytes(file.size)} (${file.size} bytes)`]);
    rows.push(["file date", file.lastModified ? new Date(file.lastModified).toLocaleString() : null]);
  }
  return rows.filter(([, value]) => value !== null && value !== undefined && value !== "");
}
