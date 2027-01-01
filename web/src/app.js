// The static ClarisWorks viewer (docs/web-viewer.md, ADR 0032): files come from pickers or
// drops, the worker parses them with the wasm module, the tabs show what cwk shows.
// Nothing is uploaded; the page makes no network requests after loading.
import { BlobUrls, errorBox, saveNow } from "./lib/dom.js";
import { saveOffice, saveTab } from "./lib/downloads.js";
import { entriesFromInput, installDrop } from "./lib/pick.js";
import { fileStem } from "./lib/files.js";
import { installEmbedding } from "./lib/embedding.js";
import { installLanding } from "./lib/landing.js";
import { PageNavigator } from "./lib/page-nav.js";
import { viewerParams } from "./lib/params.js";
import { installShortcuts } from "./lib/shortcuts.js";
import { StatusBar } from "./lib/status.js";
import { Sidebar } from "./lib/sidebar.js";
import { renderTabBar } from "./lib/tab-bar.js";
import { cacheKey, emptyTabs } from "./lib/tabs.js";
import { wasmEngine } from "./lib/engine.js";
import { desktopApi, installDesktop } from "./lib/native.js";
import { documentView, pdfView, picturesView, tablesView } from "./lib/views-files.js";
import { infoView, jsonView, markdownView, textView } from "./lib/views-text.js";

const $ = (id) => document.getElementById(id);
const engine = wasmEngine(new URL("worker.js", import.meta.url), new URL("pkg/clarisworks_wasm_bg.wasm", import.meta.url));
const urls = new BlobUrls();
const params = viewerParams(window.location.search);
const state = { index: -1, tab: params.view || "document", summary: null, cache: new Map(), token: 0, empty: [], failed: false };
const sidebar = new Sidebar($("files"), $("count"), $("q"), (index) => select(index));
const VIEWS = { document: documentView, tables: tablesView, pictures: picturesView, pdf: pdfView,
  text: textView, json: jsonView, markdown: markdownView };

const bar = new StatusBar($("status"), $("status-text"));
const status = (text) => bar.show(text);

const renderTabs = () => renderTabBar($("tabs"), { current: state.tab, closed: state.index < 0 || state.failed, empty: state.empty }, showTab);
const encoding = () => $("enc").value;
const entry = () => sidebar.entries[state.index];
// The current page, the page grid and the info pane (ADR 0060).
const pages = new PageNavigator({ initial: params.page, urls, result: (tab) => result(tab),
  current: () => (state.summary && !state.failed ? { summary: state.summary, entry: entry(), tab: state.tab } : null),
  drawPage: async (n) => {
    await engine.open(state.index, entry().file);
    return (await engine.page(n, encoding())).svg;
  },
  showTab: (tab) => showTab(tab) });

/** Opens entry `index`; resolves its summary, or null when it did not open. */
async function select(index) {
  if (index < 0 || index >= sidebar.entries.length) {
    return null;
  }
  const token = ++state.token;
  urls.revokeAll();
  state.cache.clear();
  pages.reset(state.index < 0);
  state.index = index;
  state.summary = null;
  state.empty = [];
  state.failed = false;
  sidebar.setCurrent(index);
  $("title").textContent = entry().path;
  $("pos").textContent = sidebar.position();
  renderTabs();
  bar.reset();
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
    return null;
  }
  if (token !== state.token) {
    return null;
  }
  state.empty = emptyTabs(state.summary);
  pages.opened();
  showTab(state.empty.includes(state.tab) ? "document" : state.tab);
  return state.summary;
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
  bar.reset();
  const ctx = { urls, stem: fileStem(entry().path), entry: entry(), downloadFullHtml, downloadOffice, pages, hasTables: !state.empty.includes("tables") };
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

/** Runs one computed download, its progress in the bar and any error above the content. */
function saving(job) {
  bar.reset();
  return job().catch((error) => $("content").prepend(errorBox(`download: ${error.message}`))).finally(() => status(null));
}

const downloadFullHtml = () => saving(async () => {
  const full = await result("document-full", status);
  saveNow(urls, full.html, "text/html;charset=utf-8", `${fileStem(entry().path)}.html`);
});

/** The document as DOCX or XLSX (made on request in the worker, not cached). */
const downloadOffice = (format) => saving(() => saveOffice({ engine, urls, index: state.index, file: entry().file,
  encoding: encoding(), stem: fileStem(entry().path), status }, format));

async function download() {
  if (state.index < 0 || state.failed) {
    return undefined;
  }
  if (state.tab === "document") {
    return downloadFullHtml();
  }
  const value = await result(state.tab, status).finally(() => status(null));
  return saveTab(urls, state.tab, value, fileStem(entry().path));
}

const saveCurrent = () => download().catch((error) => $("content").prepend(errorBox(`download: ${error.message}`)));

/** Lists `raw`; opens the first new file when nothing is open, or always with `open`. */
async function addFiles(raw, open = false) {
  const first = await sidebar.add(raw);
  if (first >= 0 && (open || state.index < 0)) {
    return select(first);
  }
  $("pos").textContent = sidebar.position();
  return null;
}

for (const id of ["pick-files", "pick-folder"]) {
  $(id).addEventListener("change", (event) => {
    addFiles(entriesFromInput(event.target));
    event.target.value = "";
  });
}
$("enc").addEventListener("change", () => {
  pages.reset(true);
  pages.opened();
  showTab(state.tab);
});
$("cancel").addEventListener("click", () => {
  engine.cancel("cancelled");
  status(null);
});
installDrop(document, (entries) => addFiles(entries));
installShortcuts({
  move: (step) => select(sidebar.neighbour(step)),
  tab: (id) => showTab(id),
  search: () => $("q").focus(),
  open: () => $("pick-files").click(),
  download: saveCurrent,
  grid: () => pages.toggleGrid(),
  pane: () => pages.togglePane(),
  page: (step) => pages.step(step),
  panels: () => ({ gridOpen: pages.grid.isOpen, paneOpen: pages.pane.isOpen }),
});
renderTabs();
engine.ready.catch((error) => $("content").prepend(errorBox(`the WebAssembly module did not load: ${error.message}`)));
const desktop = desktopApi(window);
if (desktop) {
  installDesktop(desktop, { addFiles, download: saveCurrent, urls, ready: engine.ready }, (text) => $("content").prepend(errorBox(text)));
}
const showError = (text) => $("content").prepend(errorBox(text));
installLanding(document, (entries) => addFiles(entries, true), showError);
installEmbedding(params, { addFiles, showError, status, documentPages: () => pages.pageCount(), goto: (n) => pages.goto(n) });
// For tests and scripting: window.cwkViewer.addFiles([{path, file, fromFolder}]).
window.cwkViewer = { addFiles };
