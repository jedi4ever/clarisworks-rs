// The file list: entries added from pickers and drops, filtered as you type, the current
// one highlighted. Holds no document content, only paths and sizes.
import { el } from "./dom.js";
import { fileHead } from "./pick.js";
import { formatBytes, keepFile, sortEntries } from "./files.js";

export class Sidebar {
  constructor(list, count, search, onSelect) {
    this.list = list;
    this.count = count;
    this.search = search;
    this.onSelect = onSelect;
    this.entries = [];
    this.failed = new Set();
    this.current = -1;
    search.addEventListener("input", () => this.render());
    list.addEventListener("click", (event) => {
      const button = event.target.closest("button[data-index]");
      if (button) {
        onSelect(Number(button.getAttribute("data-index")));
      }
    });
  }

  /** Adds the ClarisWorks files among `raw`; returns the index of the first new one. */
  async add(raw) {
    const known = new Set(this.entries.map((e) => `${e.path}|${e.file.size}|${e.file.lastModified}`));
    let skipped = 0;
    const added = [];
    for (const entry of raw) {
      const key = `${entry.path}|${entry.file.size}|${entry.file.lastModified}`;
      if (known.has(key)) {
        continue;
      }
      const head = entry.fromFolder ? await fileHead(entry.file) : new Uint8Array(0);
      if (keepFile(entry.path, head, entry.fromFolder)) {
        known.add(key);
        added.push(entry);
      } else {
        skipped += 1;
      }
    }
    const currentEntry = this.entries[this.current];
    this.entries = sortEntries([...this.entries, ...added]);
    this.current = currentEntry ? this.entries.indexOf(currentEntry) : -1;
    this.skipped = (this.skipped || 0) + skipped;
    this.render();
    return added.length ? this.entries.indexOf(sortEntries(added)[0]) : -1;
  }

  visible() {
    const words = this.search.value.toLowerCase().split(/\s+/).filter(Boolean);
    return this.entries.map((entry, index) => ({ entry, index }))
      .filter(({ entry }) => words.every((word) => entry.path.toLowerCase().includes(word)));
  }

  /** The visible entry `step` places from the current one (clamped), or -1. */
  neighbour(step) {
    const shown = this.visible().map((v) => v.index);
    if (shown.length === 0) {
      return -1;
    }
    const at = shown.indexOf(this.current);
    const next = at < 0 ? (step > 0 ? 0 : shown.length - 1) : Math.max(0, Math.min(shown.length - 1, at + step));
    return shown[next];
  }

  /** Position text: `n / N` within the filter. */
  position() {
    const shown = this.visible().map((v) => v.index);
    const at = shown.indexOf(this.current);
    return at < 0 ? "" : `${at + 1} / ${shown.length}${shown.length < this.entries.length ? " found" : ""}`;
  }

  markFailed(index) {
    this.failed.add(index);
    this.render();
  }

  setCurrent(index) {
    this.current = index;
    this.render();
    const here = this.list.querySelector("[aria-current]");
    if (here) {
      here.scrollIntoView({ block: "nearest" });
    }
  }

  render() {
    const shown = this.visible();
    this.list.replaceChildren(...shown.map(({ entry, index }) => {
      const parts = entry.path.split("/");
      const name = parts.pop();
      const folder = parts.length ? el("span", { class: "folder" }, ` ${parts.join("/")}/`) : null;
      const button = el("button", { type: "button", "data-index": index, "aria-current": index === this.current ? "true" : null,
        title: `${entry.path} · ${formatBytes(entry.file.size)}` }, name, folder);
      return el("li", { class: this.failed.has(index) ? "failed" : null }, button);
    }));
    const skipped = this.skipped ? ` · ${this.skipped} other files skipped` : "";
    const filtered = shown.length < this.entries.length ? `${shown.length} of ` : "";
    this.count.textContent = this.entries.length ? `${filtered}${this.entries.length} documents${skipped}` : `no files yet${skipped}`;
  }
}
