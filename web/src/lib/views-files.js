// The tabs that show rendered files: document (sandboxed frame), tables, pictures, PDF.
import { downloadLink, el, warningsBox } from "./dom.js";
import { parseCsv } from "./csv.js";

const MAX_TABLE_ROWS = 1000;

/** The document HTML in a frame that runs no script (sandbox without allow-scripts). */
export function documentView(result, ctx) {
  const url = ctx.urls.make(result.html, "text/html;charset=utf-8");
  const full = el("button", { type: "button", "data-action": "download-full" }, "download HTML (full-resolution pictures)");
  full.addEventListener("click", () => ctx.downloadFullHtml());
  const hint = el("p", { id: "frame-hint", class: "hint" },
    "The document frame has the keyboard: click outside it (or press Tab) for the shortcuts.");
  const frame = el("iframe", { class: "document", sandbox: "", src: url, title: "document", referrerpolicy: "no-referrer" });
  return [el("div", { class: "bar" }, full, el("span", { class: "meta" }, "pictures on screen are shrunk to their frames")),
    warningsBox(result.warnings), hint, frame];
}

function csvTable(csv) {
  const { rows, truncated } = parseCsv(csv, MAX_TABLE_ROWS);
  const body = rows.map((row) => el("tr", null, row.map((cell) => el("td", null, cell))));
  const table = el("table", { class: "csv" }, el("tbody", null, body));
  return truncated ? [table, el("p", { class: "meta" }, `first ${MAX_TABLE_ROWS} rows; the CSV has them all`)] : [table];
}

/** Every spreadsheet and database: CSV download and an HTML table. */
export function tablesView(result, ctx) {
  if (result.files.length === 0) {
    return [el("p", null, "no spreadsheet or database in this document")];
  }
  return result.files.map((file) => {
    const csv = new TextDecoder().decode(file.bytes);
    return el("section", { class: "table" }, el("h3", null, file.name),
      downloadLink(ctx.urls, file.bytes, file.mime, file.name), ...csvTable(csv));
  });
}

const SHOWN = new Set(["image/png", "image/jpeg"]);

/** Pictures, preview, bitmaps and EPS: PNG and JPEG shown, everything downloadable. */
export function picturesView(result, ctx) {
  if (result.files.length === 0) {
    return [el("p", null, "no pictures, bitmaps or EPS in this document")];
  }
  const figures = result.files.map((file) => {
    const url = ctx.urls.make(file.bytes, file.mime);
    const image = SHOWN.has(file.mime) ? el("img", { src: url, alt: file.name, loading: "lazy" }) : el("p", { class: "meta" }, "no preview");
    return el("figure", null, image, el("figcaption", null, el("a", { href: url, download: file.name }, file.name),
      el("br"), `${file.note} · ${file.bytes.length} bytes`));
  });
  return [el("div", { class: "grid" }, figures)];
}

/** The PDF in the browser's viewer (at page `ctx.page` when the URL asked), with links. */
export function pdfView(result, ctx) {
  const blob = ctx.urls.make(result.bytes, "application/pdf");
  const url = ctx.page ? `${blob}#page=${ctx.page}` : blob;
  const name = `${ctx.stem}.pdf`;
  return [el("div", { class: "bar" },
    el("a", { href: url, target: "_blank", rel: "noopener", class: "button" }, "open in a new tab"),
    el("a", { href: blob, download: name, class: "button" }, `download ${name}`),
    el("span", { class: "meta" }, `${result.bytes.length} bytes`)),
  warningsBox(result.warnings),
  el("object", { class: "pdf", type: "application/pdf", data: url }, el("p", null, "This browser shows no PDF inline; use the links above."))];
}
