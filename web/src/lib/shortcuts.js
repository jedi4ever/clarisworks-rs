// Wires the keyboard (keys.js decides), the help overlay and the document frame's hint.
import { keyAction } from "./keys.js";

function isTyping(target) {
  const tag = target && target.tagName;
  return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || Boolean(target && target.isContentEditable);
}

/**
 * `actions`: {move(step), tab(id), search(), open(), downloads(), grid(), pane(), page(step),
 * panels() ({gridOpen, paneOpen, menuOpen})}.
 */
export function installShortcuts(actions) {
  const help = document.getElementById("help");
  // The overlay is opened by class only: `:target` (the old `#help` link) is not cleared by
  // history.replaceState, so the overlay stayed on screen after "close".
  const helpOpen = () => help.classList.contains("open");
  const showHelp = (open) => {
    help.classList.toggle("open", open);
    if (window.location.hash === "#help") {
      window.history.replaceState(null, "", window.location.pathname + window.location.search);
    }
  };
  const helpLink = document.getElementById("help-link");
  if (helpLink) {
    helpLink.addEventListener("click", (event) => {
      event.preventDefault();
      showHelp(true);
    });
  }
  if (window.location.hash === "#help") {
    showHelp(true);
  }
  document.addEventListener("keydown", (event) => {
    if (event.defaultPrevented) {
      return;
    }
    const action = keyAction(event.key, {
      typing: isTyping(event.target),
      modifier: event.ctrlKey || event.metaKey || event.altKey,
      helpOpen: helpOpen(),
      ...(actions.panels ? actions.panels() : {}),
    });
    if (!action) {
      return;
    }
    event.preventDefault();
    if (action.type === "blur") {
      event.target.blur();
    } else if (action.type === "help") {
      showHelp(!helpOpen());
    } else if (action.type === "close-help") {
      showHelp(false);
    } else if (action.type === "move" || action.type === "page") {
      actions[action.type](action.step);
    } else {
      actions[action.type](action.tab);
    }
  });
  help.addEventListener("click", (event) => {
    if (event.target === help || event.target.getAttribute("data-nav") === "close-help") {
      event.preventDefault();
      showHelp(false);
    }
  });
  // A sandboxed frame without scripts keeps the keyboard once clicked: say so.
  window.addEventListener("blur", () => window.setTimeout(() => {
    const hint = document.getElementById("frame-hint");
    if (hint && document.activeElement && document.activeElement.tagName === "IFRAME") {
      hint.classList.add("open");
    }
  }, 0));
  window.addEventListener("focus", () => {
    const hint = document.getElementById("frame-hint");
    if (hint) {
      hint.classList.remove("open");
    }
  });
}
