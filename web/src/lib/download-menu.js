// The download menu: one "download ▾" control in the top bar, on every tab, in the static
// viewer, the desktop app and cwk serve (docs/web-viewer.md, docs/viewer.md). It is a
// <details> disclosure, so it opens with a click, Enter or Space even without this script;
// this adds the d key's start item, arrow keys, Esc and closing on a click elsewhere.
// cwk serve's page (crates/cwk-cli/src/serve/download_menu.rs) lists the same formats, in
// the same order with the same labels: a test there reads DOWNLOADS from this file.

/** Every export, in menu order: id, label and file extension. */
export const DOWNLOADS = [
  { id: "pdf", label: "PDF", ext: "pdf" },
  { id: "docx", label: "Word", ext: "docx" },
  { id: "xlsx", label: "Excel", ext: "xlsx" },
  { id: "html", label: "HTML", ext: "html" },
  { id: "markdown", label: "Markdown", ext: "md" },
  { id: "text", label: "plain text", ext: "txt" },
  { id: "json", label: "JSON", ext: "json" },
];

/** Why Excel is greyed out for a document without tables. */
export const NO_TABLES = "Excel export needs a spreadsheet or database; this document has none";

/** The menu's entries: {id, text ("Word (.docx)"), disabled, why}. */
export function downloadItems({ hasTables }) {
  return DOWNLOADS.map(({ id, label, ext }) => {
    const disabled = id === "xlsx" && !hasTables;
    return { id, text: `${label} (.${ext})`, disabled, why: disabled ? NO_TABLES : "" };
  });
}

const TAB_FORMAT = { document: "html", pdf: "pdf", text: "text", markdown: "markdown", json: "json" };

/** The entry the d key starts on: what the tab shows (d, Enter saves it), else PDF. */
export function startItem(tab) {
  return TAB_FORMAT[tab] || "pdf";
}

/** The index focus goes to from `at` for `key` among `count` entries, or null. */
export function moveIndex(count, at, key) {
  if (count === 0) {
    return null;
  }
  const steps = { ArrowDown: at + 1, ArrowUp: at < 0 ? count - 1 : at - 1, Home: 0, End: count - 1 };
  return key in steps ? (steps[key] + count) % count : null;
}

/** Drives one <details class="downloads"> with [data-download] entries inside. */
export class DownloadMenu {
  constructor(details, doc = document) {
    this.details = details;
    this.summary = details.querySelector("summary");
    details.addEventListener("keydown", (event) => this.key(event));
    this.summary.addEventListener("click", (event) => {
      if (details.classList.contains("off")) {
        event.preventDefault();
      }
    });
    details.addEventListener("click", (event) => {
      const item = event.target.closest("[data-download]");
      if (item && item.getAttribute("aria-disabled") === "true") {
        event.preventDefault();
      } else if (item) {
        this.close(false);
      }
    });
    doc.addEventListener("click", (event) => {
      if (this.isOpen && !details.contains(event.target)) {
        this.close(false);
      }
    });
  }

  get isOpen() {
    return this.details.open;
  }

  entries() {
    return [...this.details.querySelectorAll("[data-download]")];
  }

  /** Opens the menu with the focus on entry `id` (or the first that can be saved). */
  open(id) {
    if (this.details.classList.contains("off")) {
      return;
    }
    this.details.open = true;
    const entries = this.entries();
    const usable = (e) => e.getAttribute("aria-disabled") !== "true";
    const target = entries.find((e) => e.dataset.download === id && usable(e)) || entries.find(usable);
    if (target) {
      target.focus();
    }
  }

  /** Closes it; `refocus` puts the focus back on the "download ▾" summary. */
  close(refocus = true) {
    this.details.open = false;
    if (refocus) {
      this.summary.focus();
    }
  }

  toggle(id) {
    if (this.isOpen) {
      this.close();
    } else {
      this.open(id);
    }
  }

  key(event) {
    if (event.key === "Escape" && this.isOpen) {
      event.preventDefault();
      event.stopPropagation();
      this.close();
      return;
    }
    const entries = this.entries();
    const next = this.isOpen ? moveIndex(entries.length, entries.indexOf(event.target), event.key) : null;
    if (next !== null) {
      event.preventDefault();
      entries[next].focus();
    }
  }
}
