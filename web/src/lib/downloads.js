// The d key: saves what the current tab shows, at full resolution, under cwk's file names.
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
  } else if (tab === "pdf") {
    save(value.bytes, "application/pdf", `${stem}.pdf`);
  } else {
    value.files.forEach((file) => save(file.bytes, file.mime, file.name));
  }
}
