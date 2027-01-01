// Keyboard shortcuts as in cwk serve's file page (ADR 0022): j/k or arrows for the next or
// previous file, 1 to 8 for the tabs, ? for help, / for the filter; g the page grid, i the
// info pane, n/p the next or previous page (ADR 0060), d the download menu. Pure, so it is
// tested.
import { TABS } from "./tabs.js";

/**
 * The action for `key`, or null. `state`: typing (focus in an input, select or text
 * area), modifier (Ctrl, Alt or Cmd held), helpOpen, gridOpen, paneOpen, menuOpen. Esc
 * closes the help, else the download menu, else the grid, else the pane.
 */
export function keyAction(key, state) {
  if (state.modifier) {
    return null;
  }
  if (state.typing) {
    return key === "Escape" ? { type: "blur" } : null;
  }
  if (key === "?") {
    return { type: "help" };
  }
  if (key === "Escape") {
    if (state.helpOpen) {
      return { type: "close-help" };
    }
    if (state.menuOpen) {
      return { type: "downloads" };
    }
    if (state.gridOpen) {
      return { type: "grid" };
    }
    return state.paneOpen ? { type: "pane" } : null;
  }
  if (key === "j" || key === "ArrowRight") {
    return { type: "move", step: 1 };
  }
  if (key === "k" || key === "ArrowLeft") {
    return { type: "move", step: -1 };
  }
  if (/^[1-8]$/.test(key)) {
    return { type: "tab", tab: TABS[Number(key) - 1].id };
  }
  const simple = { "/": "search", o: "open", d: "downloads", g: "grid", G: "grid", i: "pane", I: "pane" };
  if (key === "n" || key === "p") {
    return { type: "page", step: key === "n" ? 1 : -1 };
  }
  return simple[key] ? { type: simple[key] } : null;
}
