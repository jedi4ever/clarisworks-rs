// cwk serve: keyboard shortcuts and filter-as-you-type (docs/viewer.md, ADR 0022).
// Progressive enhancement only: every action is a real link of the page. The script reads
// rel and data-* attributes and the search box; it never holds document names or text.
(function () {
  "use strict";
  var body = document.body;
  var page = body.getAttribute("data-page");
  var help = document.getElementById("help");
  var search = document.getElementById("q");

  function isTyping(target) {
    var tag = target && target.tagName;
    return tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" ||
      Boolean(target && target.isContentEditable);
  }

  function follow(selector) {
    var link = document.querySelector(selector);
    if (link && link.href) {
      window.location.href = link.href;
      return true;
    }
    return false;
  }

  function helpOpen() {
    return Boolean(help) && (help.classList.contains("open") || window.location.hash === "#help");
  }

  function showHelp(open) {
    if (!help) {
      return;
    }
    help.classList.toggle("open", open);
    if (!open && window.location.hash === "#help") {
      window.history.replaceState(null, "", window.location.pathname + window.location.search);
    }
  }

  // ---- index: a highlighted selection through the visible files -------------------------
  var selected = null;

  function visibleFiles() {
    return Array.prototype.filter.call(document.querySelectorAll("li.file"), function (item) {
      return item.offsetParent !== null;
    });
  }

  function select(item) {
    if (selected) {
      selected.classList.remove("selected");
    }
    selected = item;
    if (item) {
      item.classList.add("selected");
      item.scrollIntoView({ block: "nearest" });
    }
  }

  function move(step) {
    var files = visibleFiles();
    if (files.length === 0) {
      return;
    }
    var at = files.indexOf(selected);
    var next = at < 0 ? (step > 0 ? 0 : files.length - 1) : at + step;
    select(files[Math.max(0, Math.min(files.length - 1, next))]);
  }

  function filter() {
    var words = search.value.toLowerCase().split(/\s+/).filter(Boolean);
    var shown = 0;
    document.querySelectorAll("li.file").forEach(function (item) {
      var path = (item.getAttribute("data-path") || "").toLowerCase();
      var match = words.every(function (word) { return path.indexOf(word) >= 0; });
      item.hidden = !match;
      shown += match ? 1 : 0;
    });
    var folders = Array.prototype.slice.call(document.querySelectorAll("details[data-folder]"));
    folders.reverse().forEach(function (folder) {
      if (!folder.hasAttribute("data-was-open")) {
        folder.setAttribute("data-was-open", folder.open ? "1" : "");
      }
      var any = folder.querySelector("li.file:not([hidden])") !== null;
      folder.parentElement.hidden = !any;
      folder.open = words.length > 0 ? any : folder.getAttribute("data-was-open") === "1";
      var badge = folder.querySelector("summary > [data-count]");
      if (badge) {
        var visible = folder.querySelectorAll("li.file:not([hidden])").length;
        var all = badge.getAttribute("data-count");
        badge.textContent = words.length > 0 ? visible + " of " + all + " files" : all + " files";
      }
    });
    var count = document.getElementById("count");
    if (count) {
      count.textContent = shown + " of " + count.getAttribute("data-total") + " documents shown";
    }
    if (selected && selected.offsetParent === null) {
      select(null);
    }
  }

  function indexKey(key) {
    if (key === "ArrowDown" || key === "j") {
      move(1);
    } else if (key === "ArrowUp" || key === "k") {
      move(-1);
    } else if (key === "Enter" && selected) {
      return follow("li.file.selected > a");
    } else {
      return false;
    }
    return true;
  }

  // ---- file page: previous / next, tabs, back to the index -----------------------------
  function fileKey(key) {
    if (key === "ArrowLeft" || key === "k") {
      return follow("a[rel~=prev]");
    }
    if (key === "ArrowRight" || key === "j") {
      return follow("a[rel~=next]");
    }
    if (key === "u" || key === "Backspace" || key === "Escape") {
      return follow("a[data-nav=up]");
    }
    if (/^[1-8]$/.test(key)) {
      return follow("nav.tabs a[data-tab=\"" + key + "\"]");
    }
    return false;
  }

  document.addEventListener("keydown", function (event) {
    if (event.ctrlKey || event.metaKey || event.altKey || event.defaultPrevented) {
      return;
    }
    var key = event.key;
    var handled = false;
    if (isTyping(event.target)) {
      if (event.target === search && key === "Escape") {
        search.blur();
        handled = true;
      } else if (event.target === search && key === "ArrowDown" && page === "index") {
        search.blur();
        move(1);
        handled = true;
      }
    } else if (key === "?") {
      showHelp(!helpOpen());
      handled = true;
    } else if (helpOpen() && key === "Escape") {
      showHelp(false);
      handled = true;
    } else if (key === "/" && search) {
      search.focus();
      search.select();
      handled = true;
    } else if (page === "index") {
      handled = indexKey(key);
    } else if (page === "file") {
      handled = fileKey(key);
    }
    if (handled) {
      event.preventDefault();
    }
  });

  if (help) {
    help.addEventListener("click", function (event) {
      if (event.target === help || event.target.getAttribute("data-nav") === "close-help") {
        event.preventDefault();
        showHelp(false);
      }
    });
  }

  if (page === "index" && search) {
    search.addEventListener("input", filter);
    var current = document.getElementById("current");
    if (current && current.classList.contains("file")) {
      select(current);
      current.scrollIntoView({ block: "center" });
    }
  }

  if (page === "file") {
    var sidebar = document.querySelector("nav.sidebar");
    var here = sidebar && sidebar.querySelector("[aria-current=page]");
    if (here) {
      sidebar.scrollTop = here.offsetTop - sidebar.clientHeight / 2;
    }
    // A sandboxed frame without scripts keeps the keyboard once clicked: say so.
    var hint = document.getElementById("frame-hint");
    window.addEventListener("blur", function () {
      window.setTimeout(function () {
        var active = document.activeElement;
        if (hint && active && active.tagName === "IFRAME") {
          hint.classList.add("open");
        }
      }, 0);
    });
    window.addEventListener("focus", function () {
      if (hint) {
        hint.classList.remove("open");
      }
    });
  }
})();
