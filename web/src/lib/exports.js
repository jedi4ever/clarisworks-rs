// The static viewer's exports behind the download menu (download-menu.js): what each entry
// saves, at full resolution and under cwk's file names. The desktop app saves the same
// links through its native save panel (native.js).
import { el, errorBox } from "./dom.js";
import { DownloadMenu, downloadItems, startItem } from "./download-menu.js";
import { saveOffice, saveTab } from "./downloads.js";
import { fileStem } from "./files.js";

/** Entries that save a tab's own result (cached with the tab). */
const TAB_RESULTS = new Set(["pdf", "text", "markdown", "json"]);

export class Exports {
  /**
   * `viewer`: {engine, urls, bar (StatusBar), status(text), result(tab, onProgress),
   * open() ({index, entry, tab, hasTables} of the document on screen, or null),
   * content() (the element errors go above)}.
   */
  constructor(details, viewer) {
    this.details = details;
    this.viewer = viewer;
    this.menu = new DownloadMenu(details);
    this.render();
  }

  /** Redraws the entries for the document on screen; without one the menu stays shut. */
  render() {
    const doc = this.viewer.open();
    this.details.classList.toggle("off", !doc);
    this.details.querySelector("summary").setAttribute("aria-disabled", doc ? "false" : "true");
    if (!doc && this.menu.isOpen) {
      this.menu.close(false);
    }
    const items = downloadItems({ hasTables: Boolean(doc && doc.hasTables) }).map((item) => {
      const off = item.disabled || !doc;
      const button = el("button", { type: "button", "data-download": item.id, "aria-disabled": off ? "true" : null,
        title: item.why || null }, item.text, item.disabled ? el("span", { class: "why" }, "no tables") : null);
      button.addEventListener("click", () => !off && this.save(item.id));
      return el("li", null, button);
    });
    this.details.querySelector("ul").replaceChildren(...items);
  }

  /** The d key: opens the menu on the current tab's format, or closes it. */
  toggle() {
    const doc = this.viewer.open();
    this.menu.toggle(startItem(doc && doc.tab));
  }

  /** Saves entry `id` (pdf, docx, xlsx, html, markdown, text, json). */
  save(id) {
    const doc = this.viewer.open();
    if (!doc) {
      return Promise.resolve();
    }
    const stem = fileStem(doc.entry.path);
    const { engine, urls, status } = this.viewer;
    if (id === "html") {
      return this.fullHtml();
    }
    if (id === "docx" || id === "xlsx") {
      return this.saving(() => saveOffice({ engine, urls, index: doc.index, file: doc.entry.file,
        encoding: this.viewer.encoding(), stem, status }, id));
    }
    return this.saving(async () => saveTab(urls, id, await this.viewer.result(id, status), stem));
  }

  /** The document HTML with full-resolution pictures (what `cwk html` writes). */
  fullHtml() {
    const doc = this.viewer.open();
    return this.saving(async () => {
      const full = await this.viewer.result("document-full", this.viewer.status);
      saveTab(this.viewer.urls, "html", full, fileStem(doc.entry.path));
    });
  }

  /** What the current tab shows (the desktop app's File > Save As…). */
  saveCurrent() {
    const doc = this.viewer.open();
    if (!doc) {
      return Promise.resolve();
    }
    if (doc.tab === "document") {
      return this.fullHtml();
    }
    if (TAB_RESULTS.has(doc.tab)) {
      return this.save(doc.tab);
    }
    return this.saving(async () => saveTab(this.viewer.urls, doc.tab, await this.viewer.result(doc.tab, this.viewer.status),
      fileStem(doc.entry.path)));
  }

  /** Runs one download, its progress in the status bar and any error above the content. */
  saving(job) {
    this.viewer.bar.reset();
    return job().catch((error) => this.viewer.content().prepend(errorBox(`download: ${error.message}`)))
      .finally(() => this.viewer.status(null));
  }
}
