// The info pane (key i, ADR 0060): beside the document, its facts (facts.js), a MEDIA section
// with a thumbnail of every picture the pictures tab offers (click: full size in a new tab;
// download link) and a PAGES section of small page thumbnails (the grid's, shared) that jump
// to their page. Everything is text or blob: images of what the tabs already show, so an
// embedding page learns nothing new from it. Closed by default; a narrow screen shows it over
// the page.
import { el } from "./dom.js";
import { factRows } from "./facts.js";

const SHOWN = new Set(["image/png", "image/jpeg", "image/svg+xml"]);
const MAX_PAGES = 500;

function factsTable(rows) {
  return el("table", { class: "facts" }, el("tbody", null,
    rows.map(([label, value]) => el("tr", null, el("th", null, label), el("td", null, String(value))))));
}

/**
 * The MEDIA section's figures for the pictures tab's files: {name, mime, note} with `bytes`
 * (shown from a blob: URL) or `url` (cwk serve's picture route, ADR 0065).
 */
export function mediaFigures(files, urls) {
  return files.map((file) => {
    const url = file.url || urls.make(file.bytes, file.mime);
    const label = file.mime.split("/").pop().replace(/^x-/, "").replace(/\+xml$/, "").toUpperCase();
    const preview = SHOWN.has(file.mime)
      ? el("img", { src: url, alt: file.name, loading: "lazy", class: "thumb" })
      : el("span", { class: "no-preview" }, label);
    return el("figure", { class: "media" },
      el("a", { href: url, target: "_blank", rel: "noopener", title: `${file.name}: open full size` }, preview),
      el("figcaption", { title: `${file.name}: ${file.note}` }, el("span", { class: "note" }, file.note || label),
        el("a", { href: url, download: file.name, class: "save" }, "download")));
  });
}

export class InfoPane {
  /** `root`: the pane's <aside>; `thumbs`: the grid's Thumbnails; `onPage(n)` jumps. */
  constructor(root, thumbs, onPage) {
    this.root = root;
    this.thumbs = thumbs;
    this.onPage = onPage;
    this.token = 0;
    root.addEventListener("click", (event) => {
      const page = event.target.closest("button[data-page]");
      if (page) {
        this.onPage(Number(page.getAttribute("data-page")));
      } else if (event.target.closest("[data-nav=close-pane]")) {
        this.setOpen(false);
      }
    });
  }

  get isOpen() {
    return !this.root.hidden;
  }

  setOpen(open) {
    this.root.hidden = !open;
    document.body.classList.toggle("pane-open", open);
    const button = document.getElementById("info-button");
    if (button) {
      button.setAttribute("aria-expanded", String(open));
    }
  }

  clear() {
    this.token += 1;
    this.root.replaceChildren(this.header());
  }

  header() {
    return el("div", { class: "pane-head" }, el("h2", null, "Document info"),
      el("button", { type: "button", "data-nav": "close-pane", title: "close (i or Esc)", "aria-label": "close the info pane" }, "×"));
  }

  /**
   * Fills the pane. `load` resolves {summary, info, file, pictures} (pictures: the pictures
   * tab's files, or null when the document has none); `noun` page or slide; `current` page.
   */
  async show(load, { urls, noun, current }) {
    const token = ++this.token;
    this.root.replaceChildren(this.header(), el("p", { class: "meta" }, "reading the document…"));
    let data;
    try {
      data = await load();
    } catch (error) {
      if (token === this.token) {
        this.root.replaceChildren(this.header(), el("pre", { class: "error" }, `info: ${error.message}`));
      }
      return;
    }
    if (token !== this.token) {
      return;
    }
    const pages = (data.info && data.info.pages) || 0;
    const media = data.pictures && data.pictures.length ? data.pictures : [];
    const listed = Math.min(pages, MAX_PAGES);
    const cells = [];
    for (let page = 1; page <= listed; page += 1) {
      cells.push(el("li", null, el("button", { type: "button", "data-page": page, "aria-label": `${noun} ${page}`, "aria-current": page === current ? "page" : null },
        this.thumbs.image(page, `${noun} ${page}`), el("span", { class: "num" }, String(page)))));
    }
    // replaceChildren would print a null as the text "null": leave the optional note out.
    const parts = [this.header(),
      factsTable(factRows(data.summary, data.info, data.file)),
      el("h3", null, `Media (${media.length})`),
      media.length ? el("div", { class: "media-list" }, mediaFigures(media, urls)) : el("p", { class: "meta" }, "no pictures, bitmaps or EPS"),
      el("h3", null, `${noun === "slide" ? "Slides" : "Pages"} (${pages})`),
      pages > listed ? el("p", { class: "meta" }, `the first ${listed}; the grid (g) shows them all`) : null,
      el("ol", { class: "pane-pages" }, cells)];
    this.root.replaceChildren(...parts.filter(Boolean));
  }
}
