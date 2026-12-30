// The static ClarisWorks viewer (docs/web-viewer.md, ADR 0032): files come from pickers or
// drops, the worker parses them with the wasm module, the tabs show what cwk shows.
// Nothing is uploaded; the page makes no network requests after loading.
import { BlobUrls, el, errorBox, saveNow } from "./lib/dom.js";
import { saveTab } from "./lib/downloads.js";
import { entriesFromDrop, entriesFromInput } from "./lib/pick.js";
import { fileStem } from "./lib/files.js";
import { installShortcuts } from "./lib/shortcuts.js";
import { Sidebar } from "./lib/sidebar.js";
import { TABS, cacheKey, emptyTabs } from "./lib/tabs.js";
import { wasmEngine } from "./lib/engine.js";
import { desktopApi, installDesktop } from "./lib/native.js";
import { documentView, pdfView, picturesView, tablesView } from "./lib/views-files.js";
import { infoView, jsonView, markdownView, textView } from "./lib/views-text.js";

const $ = (id) => document.getElementById(id);
const engine = wasmEngine(new URL("worker.js", import.meta.url), new URL("pkg/clarisworks_wasm_bg.wasm", import.meta.url));
const urls = new BlobUrls();
const state = { index: -1, tab: "document", summary: null, cache: new Map(), token: 0, empty: [], failed: false };
const sidebar = new Sidebar($("files"), $("count"), $("q"), (index) => select(index));
const VIEWS = { document: documentView, tables: tablesView, pictures: picturesView, pdf: pdfView,
  text: textView, json: jsonView, markdown: markdownView };

let started = 0;
let ticker = null;
function status(text) {
  window.clearInterval(ticker);
  $("status").hidden = !text;
  if (!text) {
    return;
  }
  started = started || performance.now();
  const show = () => {
    $("status-text").textContent = `${text}… ${((performance.now() - started) / 1000).toFixed(1)} s`;
  };
  show();
  ticker = window.setInterval(show, 200);
}

function renderTabs() {
  $("tabs").replaceChildren(...TABS.map((tab, i) => {
    const empty = state.empty.includes(tab.id);
    const button = el("button", { type: "button", "data-tab": tab.id, class: tab.id === state.tab ? "current" : null,
      disabled: state.index < 0 || state.failed || empty, title: empty ? `no ${tab.id} in this document` : `key ${i + 1}` },
    tab.label, " ", el("kbd", null, String(i + 1)));
    button.addEventListener("click", () => showTab(tab.id));
    return button;
  }));
}

const encoding = () => $("enc").value;
const entry = () => sidebar.entries[state.index];

async function select(index) {
  if (index < 0 || index >= sidebar.entries.length) {
    return;
  }
  const token = ++state.token;
  urls.revokeAll();
  state.cache.clear();
  state.index = index;
  state.summary = null;
  state.empty = [];
  state.failed = false;
  sidebar.setCurrent(index);
  $("title").textContent = entry().path;
  $("pos").textContent = sidebar.position();
  renderTabs();
  started = 0;
  try {
    state.summary = await engine.open(index, entry().file, (p) => token === state.token && status(p));
    window.dispatchEvent(new CustomEvent("cwk:opened", { detail: { path: entry().path } }));
  } catch (error) {
    window.dispatchEvent(new CustomEvent("cwk:opened", { detail: { path: entry().path, error: error.message } }));
    if (token === state.token) {
      status(null);
      state.failed = true;
      renderTabs();
      const cancelled = error.message === "cancelled";
      if (!cancelled) {
        sidebar.markFailed(index);
      }
      $("content").replaceChildren(errorBox(cancelled ? "cancelled; choose the file again to retry"
        : `cannot open ${entry().path}: ${error.message}`));
    }
    return;
  }
  if (token !== state.token) {
    return;
  }
  state.empty = emptyTabs(state.summary);
  showTab(state.empty.includes(state.tab) ? "document" : state.tab);
}

async function result(tab, onProgress) {
  const key = cacheKey(state.index, tab, encoding());
  if (!state.cache.has(key)) {
    await engine.open(state.index, entry().file, onProgress);
    state.cache.set(key, tab === "info" ? state.summary : await engine.tab(tab, encoding(), onProgress));
  }
  return state.cache.get(key);
}

async function showTab(tab) {
  if (state.index < 0 || state.failed || state.empty.includes(tab)) {
    return;
  }
  const token = ++state.token;
  state.tab = tab;
  renderTabs();
  started = 0;
  const ctx = { urls, stem: fileStem(entry().path), entry: entry(), downloadFullHtml };
  try {
    const value = await result(tab, (p) => token === state.token && status(p));
    if (token === state.token) {
      $("content").replaceChildren(...(tab === "info" ? infoView(value, ctx) : VIEWS[tab](value, ctx)).filter(Boolean));
    }
  } catch (error) {
    if (token === state.token) {
      $("content").replaceChildren(errorBox(`${tab}: ${error.message}`));
    }
  } finally {
    if (token === state.token) {
      status(null);
    }
  }
}

async function downloadFullHtml() {
  started = 0;
  try {
    const full = await result("document-full", status);
    saveNow(urls, full.html, "text/html;charset=utf-8", `${fileStem(entry().path)}.html`);
  } catch (error) {
    $("content").prepend(errorBox(`download: ${error.message}`));
  } finally {
    status(null);
  }
}

async function download() {
  if (state.index < 0 || state.failed) {
    return;
  }
  if (state.tab === "document") {
    await downloadFullHtml();
    return;
  }
  const value = await result(state.tab, status).finally(() => status(null));
  saveTab(urls, state.tab, value, fileStem(entry().path));
}

function saveCurrent() {
  return download().catch((error) => $("content").prepend(errorBox(`download: ${error.message}`)));
}

async function addFiles(raw) {
  const first = await sidebar.add(raw);
  if (state.index < 0 && first >= 0) {
    select(first);
  } else {
    $("pos").textContent = sidebar.position();
  }
}

for (const id of ["pick-files", "pick-folder"]) {
  $(id).addEventListener("change", (event) => {
    addFiles(entriesFromInput(event.target));
    event.target.value = "";
  });
}
$("enc").addEventListener("change", () => showTab(state.tab));
$("cancel").addEventListener("click", () => {
  engine.cancel("cancelled");
  status(null);
});
document.addEventListener("dragover", (event) => {
  event.preventDefault();
  document.body.classList.add("dragging");
});
document.addEventListener("dragleave", (event) => {
  if (!event.relatedTarget) {
    document.body.classList.remove("dragging");
  }
});
document.addEventListener("drop", async (event) => {
  event.preventDefault();
  document.body.classList.remove("dragging");
  addFiles(await entriesFromDrop(event.dataTransfer));
});
installShortcuts({
  move: (step) => select(sidebar.neighbour(step)),
  tab: (id) => showTab(id),
  search: () => $("q").focus(),
  open: () => $("pick-files").click(),
  download: saveCurrent,
});
renderTabs();
engine.ready.catch((error) => $("content").prepend(errorBox(`the WebAssembly module did not load: ${error.message}`)));
const desktop = desktopApi(window);
if (desktop) {
  installDesktop(desktop, { addFiles, download: saveCurrent, urls, ready: engine.ready }, (text) => $("content").prepend(errorBox(text)));
}
// For tests and scripting: window.cwkViewer.addFiles([{path, file, fromFolder}]).
window.cwkViewer = { addFiles };
