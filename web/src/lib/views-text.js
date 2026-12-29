// The tabs that show text: info, text, JSON, markdown (preview and source).
import { downloadLink, el } from "./dom.js";
import { formatBytes } from "./files.js";
import { sanitizedFragment } from "./sanitize-dom.js";

const MAX_SHOWN_CHARS = 2 << 20;

function shown(text) {
  return text.length > MAX_SHOWN_CHARS ? `${text.slice(0, MAX_SHOWN_CHARS)}\n... (${text.length - MAX_SHOWN_CHARS} more characters in the download)` : text;
}

function rows(pairs) {
  return el("table", { class: "facts" }, el("tbody", null,
    pairs.filter(([, v]) => v !== null && v !== undefined && v !== "").map(([k, v]) => el("tr", null, el("th", null, k), el("td", null, String(v))))));
}

/** What cwk info says: header, encoding, counts, page, summary fields. */
export function infoView(summary, ctx) {
  const file = ctx.entry.file;
  const page = summary.page;
  const counts = Object.entries(summary.counts).map(([k, v]) => [k.replace(/_/g, " "), v]);
  return [
    rows([["path", ctx.entry.path], ["size", `${formatBytes(file.size)} (${file.size} bytes)`],
      ["modified", file.lastModified ? new Date(file.lastModified).toLocaleString() : ""],
      ["generation", `${summary.generation} (byte ${summary.generation_byte})`], ["kind", summary.kind],
      ["encoding (auto)", summary.detected_encoding],
      ["page", page ? `${page.width_pt} × ${page.height_pt} pt` : "none"]]),
    el("h3", null, "structures"), rows(counts),
    el("h3", null, "document summary"),
    Object.keys(summary.summary).length ? rows(Object.entries(summary.summary)) : el("p", null, "none"),
  ];
}

/** The body text in the chosen encoding, and its download. */
export function textView(result, ctx) {
  const name = `${ctx.stem}.txt`;
  return [el("div", { class: "bar" }, downloadLink(ctx.urls, result.text, "text/plain;charset=utf-8", name)),
    el("pre", { class: "text" }, result.text.length ? shown(result.text) : "(no text)")];
}

/** The model as JSON (shown up to 2 MiB) and its download. */
export function jsonView(result, ctx) {
  const name = `${ctx.stem}.json`;
  return [el("div", { class: "bar" }, downloadLink(ctx.urls, result.text, "application/json", name)),
    el("pre", { class: "json" }, shown(result.text))];
}

/** The Markdown: safe preview, the source, and the .md download. */
export function markdownView(result, ctx) {
  const name = `${ctx.stem}.md`;
  const article = el("article", { class: "md-preview" });
  article.append(sanitizedFragment(result.preview));
  if (!result.source.trim()) {
    article.append(el("p", { class: "meta" }, "(no text)"));
  }
  return [el("div", { class: "bar" }, downloadLink(ctx.urls, result.source, "text/markdown;charset=utf-8", name),
    el("span", { class: "meta" }, "pictures are placeholders; links only to http, https and mailto")),
  article,
  el("details", { class: "md-source" }, el("summary", null, "Markdown source"), el("pre", null, shown(result.source)))];
}
