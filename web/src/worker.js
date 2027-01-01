// The viewer's Web Worker (ADR 0032): holds the wasm module and one parsed document, so a
// large file never blocks the page. Messages in: {id, op: "open", file, now} or
// {id, op: "tab", tab, encoding} or {id, op: "page", page, encoding} (one page as a screen
// SVG for the page grid, ADR 0060); out: {id, progress} while working, then {id, result} or
// {id, error, fatal}. `fatal` means the wasm instance trapped (a panic): the page then
// replaces this worker. The first message is {op: "init", module}: the compiled module.
import init, { ViewerDocument } from "./pkg/clarisworks_wasm.js";

let markReady;
const ready = new Promise((resolve) => {
  markReady = resolve;
});
let current = null;

function files(list) {
  const out = list.map((file) => ({ name: file.name, mime: file.mime, note: file.note, bytes: file.bytes }));
  list.forEach((file) => file.free());
  return out;
}

async function open(id, file, now) {
  const limit = ViewerDocument.maxFileBytes();
  if (file.size > limit) {
    throw new Error(`the file is ${file.size} bytes, more than the limit of ${limit} bytes; not parsed`);
  }
  self.postMessage({ id, progress: `reading ${(file.size / 1048576).toFixed(1)} MB` });
  const bytes = new Uint8Array(await file.arrayBuffer());
  self.postMessage({ id, progress: "parsing" });
  if (current) {
    current.free();
    current = null;
  }
  current = new ViewerDocument(bytes, file.name);
  current.setClock(...now);
  return JSON.parse(current.summaryJson());
}

function tab(id, name, encoding) {
  if (!current) {
    throw new Error("no document is open");
  }
  self.postMessage({ id, progress: `rendering ${name}` });
  switch (name) {
    case "document":
      return { html: current.html(encoding, true), warnings: current.pdfWarnings(encoding) };
    case "pages":
      return { count: current.pageCount(encoding) };
    case "facts":
      return { info: JSON.parse(current.documentInfo(encoding)) };
    case "document-full":
      return { html: current.html(encoding, false) };
    case "text":
      return { text: current.text(encoding) };
    case "tables":
      return { files: files(current.tables(encoding)) };
    case "pictures":
      return { files: files(current.pictures()) };
    case "pdf":
      return { bytes: current.pdf(encoding), warnings: current.pdfWarnings(encoding) };
    case "docx":
      return { bytes: current.docx(encoding) };
    case "xlsx":
      return { bytes: current.xlsx(encoding) };
    case "json":
      return { text: current.json() };
    case "markdown":
      return { source: current.markdown(encoding), preview: current.markdownPreview(encoding) };
    default:
      throw new Error(`unknown tab ${name}`);
  }
}

/** One page as SVG, quietly (no progress: thumbnails load in the background). */
function page(number, encoding) {
  if (!current) {
    throw new Error("no document is open");
  }
  return { svg: current.pageSvg(encoding, number) };
}

function transferables(result) {
  const buffers = [];
  if (result && result.bytes) {
    buffers.push(result.bytes.buffer);
  }
  (result && result.files ? result.files : []).forEach((file) => buffers.push(file.bytes.buffer));
  return buffers;
}

self.onmessage = async (event) => {
  const { id, op } = event.data;
  if (op === "init") {
    markReady(init({ module_or_path: event.data.module }));
    return;
  }
  try {
    await ready;
    let result;
    if (op === "open") {
      result = await open(id, event.data.file, event.data.now);
    } else if (op === "page") {
      result = page(event.data.page, event.data.encoding);
    } else {
      result = tab(id, event.data.tab, event.data.encoding);
    }
    self.postMessage({ id, result }, transferables(result));
  } catch (error) {
    const fatal = error instanceof WebAssembly.RuntimeError;
    self.postMessage({ id, error: String(error && error.message ? error.message : error), fatal });
  }
};
