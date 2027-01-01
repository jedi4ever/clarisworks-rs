// cwk serve: the web viewer's page grid (g), info pane (i), pager (n/p) and ?page=N on the
// file page (ADR 0065). The grid, pane, thumbnails and page logic are the web viewer's own
// modules (web/src/lib, served from /assets/lib/); this file only feeds them from the
// server's read-only routes: /info.json (facts), /page.svg (one page), /media.json (the
// pictures tab's files and their /asset URLs). Every request stays on this origin.
import { BlobUrls } from "./lib/dom.js";
import { DownloadMenu, startItem } from "./lib/download-menu.js";
import { PageNavigator } from "./lib/page-nav.js";
import { pageHref } from "./lib/page-url.js";

const config = document.getElementById("pages");
const downloads = document.getElementById("downloads");
const menu = downloads ? new DownloadMenu(downloads) : null;
if (config) {
  start(config.dataset);
}

function isTyping(target) {
  const tag = target && target.tagName;
  return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || Boolean(target && target.isContentEditable);
}

async function get(url, asText) {
  const response = await fetch(url, { credentials: "same-origin" });
  if (!response.ok) {
    throw new Error(`${response.status} ${(await response.text()).trim()}`);
  }
  return asText ? response.text() : response.json();
}

/** The views that show pages: the document frame (fragment links) and the PDF object. */
function pageView(tab) {
  if (tab === "document") {
    const frame = document.querySelector("iframe.document");
    return frame && { go: (page) => {
      const next = `${frame.src.split("#")[0]}#page-${page}`;
      if (frame.src !== next) {
        frame.src = next;
      }
    } };
  }
  const pdf = tab === "pdf" ? document.querySelector("object.pdf") : null;
  return pdf && { go: (page) => {
    const next = `${pdf.data.split("#")[0]}#page=${page}`;
    if (pdf.data !== next) {
      pdf.data = next;
    }
  } };
}

function start({ path, enc, tab }) {
  const route = (name, extra) => `${name}?${new URLSearchParams({ p: path, enc, ...extra })}`;
  const asked = Number.parseInt(new URLSearchParams(window.location.search).get("page"), 10);
  let doc = null;
  let facts = null;
  const loadFacts = () => {
    facts = facts || get(route("/info.json"));
    return facts;
  };
  const tabLink = (name) => document.querySelector(`nav.tabs a[data-tab-name="${name}"]`);
  const nav = new PageNavigator({
    initial: Number.isInteger(asked) && asked > 0 ? asked : null,
    urls: new BlobUrls(),
    current: () => doc,
    drawPage: (n) => get(route("/page.svg", { n }), true),
    async result(what) {
      if (what === "pictures") {
        return get(route("/media.json"));
      }
      const { info } = await loadFacts();
      return what === "pages" ? { count: info.pages } : { info };
    },
    showTab(name) {
      const link = tabLink(name);
      if (link) {
        window.location.href = pageHref(link.href, nav.page);
      }
    },
  });
  // The document and PDF tab links keep the current page, as the web viewer's tabs do.
  const writeUrl = nav.writeUrl.bind(nav);
  nav.writeUrl = () => {
    writeUrl();
    for (const name of ["document", "pdf"]) {
      const link = tabLink(name);
      if (link) {
        link.href = pageHref(link.href, nav.page);
      }
    }
  };
  document.addEventListener("keydown", (event) => keys(event, nav), true);
  loadFacts().then((data) => {
    doc = { summary: data.summary, entry: { file: data.file }, tab };
    nav.opened();
    const view = pageView(tab);
    if (view) {
      document.getElementById("pager-slot").replaceChildren(nav.pager());
      nav.attach(view);
    }
  }).catch((error) => {
    nav.note(`pages and info: ${error.message}`);
  });
}

/** d the download menu, g grid, i pane, n/p page; Esc closes the menu, else the grid, else
 * the pane (before app.js's Esc). */
function keys(event, nav) {
  const help = document.getElementById("help");
  const helpOpen = help && (help.classList.contains("open") || window.location.hash === "#help");
  if (event.defaultPrevented || event.ctrlKey || event.metaKey || event.altKey || isTyping(event.target) || helpOpen) {
    return;
  }
  const key = event.key;
  if (menu && key === "d") {
    menu.toggle(startItem(config && config.dataset.tab));
  } else if (menu && key === "Escape" && menu.isOpen) {
    menu.close();
  } else if (key === "g" || key === "G") {
    nav.toggleGrid();
  } else if (key === "i" || key === "I") {
    nav.togglePane();
  } else if (key === "n" || key === "p") {
    nav.step(key === "n" ? 1 : -1);
  } else if (key === "Escape" && nav.grid.isOpen) {
    nav.grid.close();
  } else if (key === "Escape" && nav.pane.isOpen) {
    nav.pane.setOpen(false);
  } else {
    return;
  }
  event.preventDefault();
  event.stopPropagation();
}
