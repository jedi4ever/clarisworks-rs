// The "share / embed" panel, shown when the file came from ?src=: the link to this view, the
// copy-paste <iframe> and the <clarisworks-viewer> element (docs/embedding.md).
import { el } from "./dom.js";
import { elementSnippet, iframeSnippet, viewerUrl } from "../embed.js";

/** The three snippets for a file the URL names: {link, iframe, element}. */
export function shareSnippets(base, { src, view, page }) {
  return {
    link: viewerUrl(base, { src, view, page, embed: false }),
    iframe: iframeSnippet(viewerUrl(base, { src, view, page }), 600),
    element: elementSnippet({ src, view, height: 600 }, new URL("embed.js", base).href),
  };
}

function snippetRow(label, text) {
  const area = el("textarea", { readonly: true, rows: text.includes("\n") || text.length > 90 ? 3 : 1, "aria-label": label, spellcheck: "false" });
  area.value = text;
  const copy = el("button", { type: "button" }, "copy");
  copy.addEventListener("click", () => {
    area.select();
    const done = () => {
      copy.textContent = "copied";
    };
    if (navigator.clipboard) {
      navigator.clipboard.writeText(text).then(done, () => {});
    }
  });
  return el("div", { class: "snippet" }, el("label", null, label), area, copy);
}

/** Shows the #share button; it toggles #share-panel with the snippets. */
export function showShare(doc, base, file) {
  const button = doc.getElementById("share");
  const panel = doc.getElementById("share-panel");
  const snippets = shareSnippets(base, file);
  panel.replaceChildren(
    el("p", null, "Anyone with the link sees this file in their own browser; the file stays where it is hosted."),
    snippetRow("link", snippets.link),
    snippetRow("iframe", snippets.iframe),
    snippetRow("custom element", snippets.element),
  );
  button.hidden = false;
  button.onclick = () => {
    panel.hidden = !panel.hidden;
    button.setAttribute("aria-expanded", String(!panel.hidden));
  };
}
