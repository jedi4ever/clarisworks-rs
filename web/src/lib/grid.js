// The page grid (key g, ADR 0060): every page of the document as a thumbnail with its number,
// over the tab's content (which stays as it was underneath). Click or Enter opens the page in
// the document view (or the PDF view when that is the tab); arrow keys, Home, End, PageUp and
// PageDown move the focus; Esc or g leaves. Presentations show one cell per slide.
import { el } from "./dom.js";
import { columnsOf, gridStep } from "./page-url.js";

/** More cells than this are not listed (the note says so); thumbnails load lazily anyway. */
export const MAX_CELLS = 2000;

export class PageGrid {
  /** `root`: the grid's element; `content`: the tab content it covers; `thumbs`: Thumbnails. */
  constructor(root, content, thumbs, onChoose) {
    this.root = root;
    this.content = content;
    this.thumbs = thumbs;
    this.onChoose = onChoose;
    this.cells = [];
    root.addEventListener("click", (event) => {
      const button = event.target.closest("button[data-page]");
      if (button) {
        this.onChoose(Number(button.getAttribute("data-page")));
      }
    });
    document.addEventListener("keydown", (event) => this.key(event), true);
  }

  get isOpen() {
    return !this.root.hidden;
  }

  /** Shows `count` pages, focus on `current`; `noun` is "page" or "slide"; `aspect` w/h. */
  open({ count, current, noun = "page", aspect = 612 / 792 }) {
    const shown = Math.min(count, MAX_CELLS);
    const ratio = Number.isFinite(aspect) && aspect > 0 ? aspect.toFixed(4) : "0.7727";
    this.cells = [];
    const items = [];
    for (let page = 1; page <= shown; page += 1) {
      const button = el("button", { type: "button", "data-page": page, "aria-label": `${noun} ${page}`,
        "aria-current": page === current ? "page" : null, tabindex: page === current ? 0 : -1 },
        el("span", { class: "sheet", style: `aspect-ratio:${ratio}` }, this.thumbs.image(page, `${noun} ${page}`)),
        el("span", { class: "num" }, String(page)));
      this.cells.push(button);
      items.push(el("li", null, button));
    }
    const nouns = count === 1 ? noun : `${noun}s`;
    const more = count > shown ? ` (the first ${shown} listed)` : "";
    this.root.replaceChildren(
      el("p", { class: "meta grid-help" }, `${count} ${nouns}${more} · click or Enter opens one · arrows move · Esc or g goes back`),
      el("ol", { class: "cells" }, items));
    this.content.hidden = true;
    this.root.hidden = false;
    this.pressed(true);
    this.focus(Math.min(Math.max(current, 1), shown) - 1);
  }

  close() {
    if (!this.isOpen) {
      return;
    }
    this.root.hidden = true;
    this.content.hidden = false;
    this.pressed(false);
    this.root.replaceChildren();
    this.cells = [];
  }

  pressed(open) {
    const button = document.getElementById("grid-button");
    if (button) {
      button.setAttribute("aria-pressed", String(open));
    }
  }

  focus(index) {
    const cell = this.cells[index];
    if (!cell) {
      return;
    }
    this.cells.forEach((c) => c.setAttribute("tabindex", "-1"));
    cell.setAttribute("tabindex", "0");
    cell.focus();
    cell.scrollIntoView({ block: "nearest" });
  }

  key(event) {
    const tag = event.target && event.target.tagName;
    if (!this.isOpen || event.ctrlKey || event.metaKey || event.altKey || tag === "INPUT" || tag === "SELECT" || tag === "TEXTAREA") {
      return;
    }
    const at = this.cells.indexOf(document.activeElement);
    const next = gridStep(Math.max(at, 0), event.key, columnsOf(this.cells), this.cells.length);
    if (next === null) {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    this.focus(next);
  }
}
