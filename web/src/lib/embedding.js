// Embedding, the viewer's side (ADR 0050, docs/embedding.md): ?src= opens a remote file,
// embed=1 switches to the minimal chrome, and inside an iframe the page listens for files
// the host page posts, and pages it asks for (clarisworks:goto, ADR 0060). Out to the host go
// only clarisworks:ready, and for a file the host sent or the URL named, {kind, pages} or a
// bare clarisworks:failed.
import { viewerUrl } from "../embed.js";
import { failedMessage, gotoRequest, openRequest, openedMessage, readyMessage } from "./messages.js";
import { fetchRemote } from "./remote.js";
import { showShare } from "./share.js";

function link(doc, id, href, download) {
  const a = doc.getElementById(id);
  a.hidden = !href;
  if (href) {
    a.setAttribute("href", href);
  }
  if (download) {
    a.setAttribute("download", download);
  }
}

/**
 * Wires the URL parameters and the message listener. `viewer`: {addFiles(entries, open)
 * resolving the summary or null, showError(text), status(text), documentPages(), goto(page)}.
 */
export function installEmbedding(params, viewer, doc = document, win = window, fetchFile = fetchRemote) {
  const base = new URL("./", doc.baseURI).href;
  const framed = Boolean(win.parent) && win.parent !== win;
  let blobUrl = null;
  if (params.embed) {
    doc.body.classList.add("embed");
  }
  if (params.problems.length) {
    viewer.showError(`ignored in the address: ${params.problems.join("; ")}`);
  }
  const embedBar = (name, full, download) => {
    if (!params.embed) {
      return;
    }
    doc.getElementById("embed-bar").hidden = false;
    link(doc, "embed-full", full);
    link(doc, "embed-download", download, name);
  };
  const notify = async (summary, target, origin) => {
    if (!target) {
      return;
    }
    const pages = summary ? await viewer.documentPages().catch(() => null) : null;
    target.postMessage(summary ? openedMessage(summary, pages) : failedMessage(), origin);
  };
  const open = (file) => viewer.addFiles([{ path: file.name, file, fromFolder: false }], true);

  if (params.src) {
    const src = params.src;
    fetchFile(src, { onProgress: viewer.status })
      .then(async (file) => {
        viewer.status(null);
        embedBar(file.name, viewerUrl(base, { src, view: params.view, page: params.page, embed: false }), src);
        const summary = await open(file);
        if (summary && !params.embed) {
          showShare(doc, base, { src, view: params.view, page: params.page });
        }
        notify(summary, framed ? win.parent : null, "*");
      }, (error) => {
        viewer.status(null);
        viewer.showError(error.message);
        notify(null, framed ? win.parent : null, "*");
      });
  }

  if (!framed) {
    return;
  }
  win.addEventListener("message", async (event) => {
    if (event.source !== win.parent) {
      return;
    }
    const page = gotoRequest(event.data);
    if (page) {
      viewer.goto(page);
      return;
    }
    const request = openRequest(event.data);
    if (!request) {
      return;
    }
    const file = new File([request.bytes], request.name, { type: "application/octet-stream" });
    if (blobUrl) {
      URL.revokeObjectURL(blobUrl);
    }
    blobUrl = URL.createObjectURL(file);
    embedBar(file.name, base, blobUrl);
    const summary = await open(file);
    notify(summary, event.source, event.origin && event.origin !== "null" ? event.origin : "*");
  });
  win.parent.postMessage(readyMessage(), "*");
}
