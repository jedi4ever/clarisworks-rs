// The current page (ADR 0060): one number shared by the document view, the PDF view, the page
// grid and the info pane, mirrored in the address as ?page=N with history.replaceState (never
// pushState: paging, grid jumps included, adds no history entries, so Back leaves the viewer
// as before). A page past the end is clamped with a notice once the page count is known.
import { el } from "./dom.js";
import { PageGrid } from "./grid.js";
import { InfoPane } from "./info-pane.js";
import { clampPage, pageHref } from "./page-url.js";
import { Thumbnails } from "./thumbs.js";

const $ = (id) => document.getElementById(id);
const PAGED = new Set(["document", "pdf"]);

export class PageNavigator {
  /**
   * `app`: {initial (the URL's page or null), urls, result(tab) (cached worker result),
   * drawPage(n) (resolves SVG text), current() ({summary, entry, tab} of the open document,
   * or null), showTab(tab)}.
   */
  constructor(app) {
    this.app = app;
    this.page = app.initial || 1;
    this.count = null;
    this.view = null;
    this.thumbs = new Thumbnails((n) => app.drawPage(n), app.urls);
    this.grid = new PageGrid($("grid"), $("content"), this.thumbs, (n) => this.choose(n));
    this.pane = new InfoPane($("info-pane"), this.thumbs, (n) => this.choose(n));
    $("grid-button").addEventListener("click", () => this.toggleGrid());
    $("info-button").addEventListener("click", () => this.togglePane());
    this.pagerEl = null;
  }

  /** Another file (or encoding): page 1 unless it is the first file and the URL named one. */
  reset(keepPage) {
    this.page = keepPage ? this.page : 1;
    this.count = null;
    this.view = null;
    this.thumbs.reset();
    this.grid.close();
    this.pane.clear();
    this.note(null);
    this.enable(false);
    if (!keepPage) {
      this.writeUrl();
    }
  }

  /** The open document's page count (laid out once, cached), or null without a document. */
  async pageCount() {
    if (this.count === null && this.app.current()) {
      this.count = (await this.app.result("pages")).count;
    }
    return this.count;
  }

  /** The document opened: buttons on; the pane refills when it is open. */
  opened() {
    this.enable(true);
    if (this.pane.isOpen) {
      this.fillPane();
    }
  }

  enable(on) {
    $("grid-button").disabled = !on;
    $("info-button").disabled = !on;
  }

  noun() {
    const doc = this.app.current();
    return doc && doc.summary && doc.summary.kind === "Presentation" ? "slide" : "page";
  }

  /** A view that shows pages registers here: `go(page)` scrolls or reopens it at a page. */
  attach(view) {
    this.view = view;
    this.goto(this.page);
  }

  /** Goes to `page` (clamped): the URL, the pager and the view follow. */
  async goto(page) {
    const count = await this.pageCount().catch(() => null);
    const clamped = clampPage(page, count);
    this.note(clamped.note);
    this.page = clamped.page;
    this.writeUrl();
    this.updatePager();
    if (this.view) {
      this.view.go(this.page);
    }
  }

  step(by) {
    return this.goto(this.page + by);
  }

  /** Grid or pane cell picked: that page in the document view (or the PDF, when shown). */
  choose(page) {
    this.grid.close();
    const doc = this.app.current();
    if (doc && !PAGED.has(doc.tab)) {
      this.page = page;
      this.view = null;
      this.app.showTab("document");
      return;
    }
    this.goto(page);
  }

  async toggleGrid() {
    if (this.grid.isOpen) {
      this.grid.close();
      return;
    }
    const doc = this.app.current();
    if (!doc) {
      return;
    }
    const count = await this.pageCount();
    const page = doc.summary && doc.summary.page;
    this.grid.open({ count, current: clampPage(this.page, count).page, noun: this.noun(),
      aspect: page ? page.width_pt / page.height_pt : undefined });
  }

  togglePane() {
    this.pane.setOpen(!this.pane.isOpen);
    if (this.pane.isOpen) {
      this.fillPane();
    }
  }

  fillPane() {
    const doc = this.app.current();
    if (!doc) {
      return;
    }
    const load = async () => {
      const info = (await this.app.result("facts")).info;
      const pictures = doc.summary.counts.pictures ? (await this.app.result("pictures")).files : [];
      return { summary: doc.summary, info, file: doc.entry.file, pictures };
    };
    this.pane.show(load, { urls: this.app.urls, noun: this.noun(), current: this.page });
  }

  /** The page navigator for a view's bar: ◀ [page] of N ▶. */
  pager() {
    const input = el("input", { type: "number", min: 1, value: this.page, id: "page-input", "aria-label": "page number" });
    input.addEventListener("change", () => this.goto(Number(input.value) | 0));
    const prev = el("button", { type: "button", "data-nav": "prev-page", title: "previous page (p)" }, "◀");
    const next = el("button", { type: "button", "data-nav": "next-page", title: "next page (n)" }, "▶");
    prev.addEventListener("click", () => this.step(-1));
    next.addEventListener("click", () => this.step(1));
    this.pagerEl = el("span", { class: "pager" }, prev, ` ${this.noun()} `, input, el("span", { class: "of" }, ""), next);
    this.updatePager();
    return this.pagerEl;
  }

  updatePager() {
    if (!this.pagerEl || !this.pagerEl.isConnected) {
      return;
    }
    this.pagerEl.querySelector("input").value = String(this.page);
    this.pagerEl.querySelector(".of").textContent = this.count === null ? "" : ` of ${this.count}`;
  }

  writeUrl() {
    const href = pageHref(window.location.href, this.page);
    if (href !== window.location.href) {
      window.history.replaceState(window.history.state, "", href);
    }
  }

  note(text) {
    const box = $("page-note");
    box.textContent = text || "";
    box.hidden = !text;
  }
}
