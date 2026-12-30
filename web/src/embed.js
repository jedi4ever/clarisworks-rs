// The drop-in embed script (docs/embedding.md, ADR 0050). On a host page:
//   <script type="module" src="https://jedi4ever.github.io/clarisworks-rs/embed.js"></script>
//   <clarisworks-viewer src="https://raw.githubusercontent.com/.../letter.cwk" view="document" height="600"></clarisworks-viewer>
// The element makes a sandboxed iframe of the viewer in its embed mode (?embed=1&src=...).
// Without CORS on the file's host, give it the bytes instead: element.open(name, arrayBuffer).
// The viewer is the one beside this script unless the `viewer` attribute names another.
// Self-contained on purpose (no imports), so it can be copied to any host as it is.

/** The public viewer (GitHub Pages). */
export const VIEWER_URL = "https://jedi4ever.github.io/clarisworks-rs/";

/**
 * The iframe's sandbox: allow-scripts (the viewer is JavaScript, WebAssembly and a worker);
 * allow-same-origin (the viewer keeps its own origin, so its module worker and wasm fetch
 * load; it gives no access to the host, which is another origin); allow-downloads (the
 * download links); allow-popups and allow-popups-to-escape-sandbox ("open in full viewer"
 * and "PDF in a new tab" open as normal pages). Not given: forms, modals, top navigation.
 */
export const SANDBOX = "allow-scripts allow-same-origin allow-downloads allow-popups allow-popups-to-escape-sandbox";
const VIEWS = ["document", "info", "text", "tables", "pictures", "pdf", "json", "markdown"];
const DEFAULT_HEIGHT = 600;

/** The https URL `raw` names (relative URLs resolve against `base`), or null. */
export function httpsUrl(raw, base) {
  try {
    const url = new URL(String(raw || "").trim(), base);
    return url.protocol === "https:" && !url.username && !url.password ? url.href : null;
  } catch {
    return null;
  }
}

/** The viewer URL for a file: `base` + ?embed=1&src=..&view=..&page=.. (unknown values dropped). */
export function viewerUrl(base, { src, view, page, embed = true } = {}) {
  const url = new URL(base);
  url.search = "";
  url.hash = "";
  if (embed) {
    url.searchParams.set("embed", "1");
  }
  const file = src ? httpsUrl(src) : null;
  if (file) {
    url.searchParams.set("src", file);
  }
  if (VIEWS.includes(String(view || "").toLowerCase())) {
    url.searchParams.set("view", String(view).toLowerCase());
  }
  if (/^[1-9][0-9]{0,5}$/.test(String(page || ""))) {
    url.searchParams.set("page", String(page));
  }
  return url.href;
}

/** A CSS height from the `height` attribute: pixels 100..10000, else 600. */
export function frameHeight(raw) {
  const value = Number(raw);
  return Number.isInteger(value) && value >= 100 && value <= 10000 ? value : DEFAULT_HEIGHT;
}

const attr = (text) => String(text).replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

/** The copy-paste <iframe> for a viewer URL. */
export function iframeSnippet(url, height = DEFAULT_HEIGHT) {
  return `<iframe src="${attr(url)}" width="100%" height="${frameHeight(height)}" style="border:1px solid #ccc"`
    + ` sandbox="${SANDBOX}" referrerpolicy="no-referrer" loading="lazy" title="ClarisWorks document"></iframe>`;
}

/** The copy-paste custom element (and its script tag) for a file. */
export function elementSnippet({ src, view, height }, scriptUrl = `${VIEWER_URL}embed.js`) {
  const parts = [`src="${attr(src)}"`];
  if (view) {
    parts.push(`view="${attr(view)}"`);
  }
  parts.push(`height="${frameHeight(height)}"`);
  return `<script type="module" src="${attr(scriptUrl)}"></script>\n<clarisworks-viewer ${parts.join(" ")}></clarisworks-viewer>`;
}

function defaultViewer() {
  try {
    return new URL("./", import.meta.url).href;
  } catch {
    return VIEWER_URL;
  }
}

function defineElement(registry, Base) {
  class ClarisWorksViewer extends Base {
    static get observedAttributes() {
      return ["src", "view", "page", "height", "viewer", "title"];
    }

    connectedCallback() {
      this.render();
    }

    attributeChangedCallback(name, before, after) {
      // A new page goes to the open frame as a message: reloading would lose a posted file.
      if (name === "page" && this.frame && this.loaded) {
        this.goto(after);
        return;
      }
      if (this.isConnected) {
        this.render();
      }
    }

    viewerBase() {
      return httpsUrl(this.getAttribute("viewer") || defaultViewer(), document.baseURI) || VIEWER_URL;
    }

    render() {
      const root = this.shadowRoot || this.attachShadow({ mode: "open" });
      const base = this.viewerBase();
      const src = this.getAttribute("src");
      const file = src ? httpsUrl(src, document.baseURI) : null;
      const frame = document.createElement("iframe");
      frame.src = viewerUrl(base, { src: file, view: this.getAttribute("view"), page: this.getAttribute("page") });
      frame.setAttribute("sandbox", SANDBOX);
      frame.setAttribute("referrerpolicy", "no-referrer");
      frame.setAttribute("loading", "lazy");
      frame.title = this.getAttribute("title") || "ClarisWorks document";
      frame.style.cssText = `display:block;width:100%;height:${frameHeight(this.getAttribute("height"))}px;border:1px solid #ccc;box-sizing:border-box`;
      const note = document.createElement("p");
      note.textContent = src && !file ? `clarisworks-viewer: src must be an https URL (${src})` : "";
      note.hidden = !note.textContent;
      root.replaceChildren(note, frame);
      this.frame = frame;
      this.origin = new URL(base).origin;
      this.loaded = false;
      this.ready = new Promise((resolve) => {
        this.markReady = resolve;
      });
      if (!this.listening) {
        this.listening = true;
        window.addEventListener("message", (event) => this.receive(event));
      }
    }

    receive(event) {
      if (!this.frame || event.source !== this.frame.contentWindow || event.origin !== this.origin) {
        return;
      }
      const data = event.data;
      if (data && typeof data.type === "string" && data.type.startsWith("clarisworks:")) {
        if (data.type === "clarisworks:ready") {
          this.loaded = true;
          this.markReady();
        }
        this.dispatchEvent(new CustomEvent(data.type.replace(":", "-"), { detail: data }));
      }
    }

    /** Shows page `page` (from 1; past the end the viewer clamps it) in the frame. */
    async goto(page) {
      const number = Number(page);
      if (Number.isInteger(number) && number >= 1 && number <= 100000) {
        await this.ready;
        this.frame.contentWindow.postMessage({ type: "clarisworks:goto", page: number }, this.origin);
      }
    }

    /** Opens `bytes` (an ArrayBuffer, transferred) named `name` in the frame. */
    async open(name, bytes) {
      await this.ready;
      this.frame.contentWindow.postMessage({ type: "clarisworks:open", name: String(name), bytes }, this.origin, [bytes]);
    }
  }
  if (!registry.get("clarisworks-viewer")) {
    registry.define("clarisworks-viewer", ClarisWorksViewer);
  }
}

if (typeof customElements !== "undefined" && typeof HTMLElement !== "undefined") {
  defineElement(customElements, HTMLElement);
}
