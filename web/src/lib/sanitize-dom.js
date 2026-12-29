// Defence in depth for the markdown preview: the wasm side already writes safe HTML
// (raw HTML as text, safe links only); this walks the parsed tree again and keeps only the
// allowed elements and attributes (safety.js) before anything reaches the page.
import { allowedAttribute, allowedElement } from "./safety.js";

/** A DocumentFragment holding `html` reduced to the allow-list (no scripts ever run). */
export function sanitizedFragment(html) {
  const parsed = new DOMParser().parseFromString(html, "text/html");
  const fragment = document.createDocumentFragment();
  for (const node of Array.from(parsed.body.childNodes)) {
    const clean = cleanNode(node);
    if (clean) {
      fragment.appendChild(clean);
    }
  }
  return fragment;
}

function cleanNode(node) {
  if (node.nodeType === Node.TEXT_NODE) {
    return document.createTextNode(node.nodeValue);
  }
  if (node.nodeType !== Node.ELEMENT_NODE) {
    return null;
  }
  const tag = node.tagName.toLowerCase();
  if (!allowedElement(tag)) {
    // Unknown markup keeps its text only (never a script's or a style's).
    return tag === "script" || tag === "style" ? null : document.createTextNode(node.textContent);
  }
  const element = document.createElement(tag);
  for (const attribute of Array.from(node.attributes)) {
    const value = allowedAttribute(tag, attribute.name.toLowerCase(), attribute.value);
    if (value !== null) {
      element.setAttribute(attribute.name.toLowerCase(), value);
    }
  }
  if (tag === "a" && element.hasAttribute("href")) {
    element.setAttribute("rel", "noopener noreferrer");
    element.setAttribute("target", "_blank");
  }
  for (const child of Array.from(node.childNodes)) {
    const clean = cleanNode(child);
    if (clean) {
      element.appendChild(clean);
    }
  }
  return element;
}
