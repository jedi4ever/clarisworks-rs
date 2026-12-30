// The tab bar: one button per tab with its number key; empty tabs are disabled and say why.
import { el } from "./dom.js";
import { TABS } from "./tabs.js";

/** Draws the tabs into `container`; `state`: {current, closed, empty}; `onTab(id)` on click. */
export function renderTabBar(container, state, onTab) {
  container.replaceChildren(...TABS.map((tab, i) => {
    const empty = state.empty.includes(tab.id);
    const button = el("button", { type: "button", "data-tab": tab.id, class: tab.id === state.current ? "current" : null,
      disabled: state.closed || empty, title: empty ? `no ${tab.id} in this document` : `key ${i + 1}` },
    tab.label, " ", el("kbd", null, String(i + 1)));
    button.addEventListener("click", () => onTab(tab.id));
    return button;
  }));
}
