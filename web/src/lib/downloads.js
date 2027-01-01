// Saves what a tab shows (the download menu, File > Save As…), at full resolution, under
// cwk's file names.
import { saveNow } from "./dom.js";

/** Saves tab `tab`'s result `value` for a document whose file name stem is `stem`. */
export function saveTab(urls, tab, value, stem) {
  const save = (data, mime, name) => saveNow(urls, data, mime, name);
  if (tab === "info") {
    save(JSON.stringify(value, null, 2), "application/json", `${stem}-info.json`);
  } else if (tab === "text") {
    save(value.text, "text/plain;charset=utf-8", `${stem}.txt`);
  } else if (tab === "json") {
    save(value.text, "application/json", `${stem}.json`);
  } else if (tab === "markdown") {
    save(value.source, "text/markdown;charset=utf-8", `${stem}.md`);
  } else if (tab === "html") {
    save(value.html, "text/html;charset=utf-8", `${stem}.html`);
  } else if (tab === "pdf") {
    save(value.bytes, "application/pdf", `${stem}.pdf`);
  } else {
    value.files.forEach((file) => save(file.bytes, file.mime, file.name));
  }
}

const OFFICE_TYPES = {
  docx: "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
  xlsx: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
};

/** Makes the open document's DOCX or XLSX in the worker (ADR 0078) and saves it now. */
export async function saveOffice({ engine, urls, index, file, encoding, stem, status }, format) {
  await engine.open(index, file, status);
  const made = await engine.tab(format, encoding, status);
  saveNow(urls, made.bytes, OFFICE_TYPES[format], `${stem}.${format}`);
}
