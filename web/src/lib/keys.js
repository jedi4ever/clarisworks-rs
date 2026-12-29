// Keyboard shortcuts as in cwk serve's file page (ADR 0022): j/k or arrows for the next or
// previous file, 1 to 8 for the tabs, ? for help, / for the filter. Pure, so it is tested.
import { TABS } from "./tabs.js";

/**
 * The action for `key`, or null. `state`: typing (focus in an input, select or text
 * area), modifier (Ctrl, Alt or Cmd held), helpOpen.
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
    return state.helpOpen ? { type: "close-help" } : null;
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
  const simple = { "/": "search", o: "open", d: "download" };
  return simple[key] ? { type: simple[key] } : null;
}
