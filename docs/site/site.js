/* The first-paint script of UiThemePanel and `<ui-appearance>` as a file, for a page whose content security policy
 * forbids inline scripts (a browser extension page, or `script-src 'self'`):
 * `<\script src="theme-init.js" data-key="my.key"><\/script>` in `<head>`. It paints the remembered choice before the first
 * paint (theme, contrast, colour variables, font size, reduced motion), then keeps it right while the page lives: it
 * follows the system scheme and contrast and another window's change. With nothing chosen it changes nothing.
 * Optional attributes on the `<\script>` tag:
 *   data-key, data-theme-key   panel storage key (default "ui.theme-panel.v2")
 *   data-theme-mode-key        theme switch preference key (default "ui.theme.v1")
 * Plain ES2019 with `var`, so it runs as a classic script. Keep it that way. */
(function () {
  /* BEGIN themeCore: generated from src/theme/themeCore.js by `just release-static-build`; do not edit here */
  var THEME_KEY = "ui.theme.v1";

  /** `light`, `dark` or `system`; anything else is `undefined`. */
  function parsePreference(raw) {
    return raw === "light" || raw === "dark" || raw === "system" ? raw : undefined;
  }

  /** `system` follows the OS; the other two are themselves. */
  function resolveTheme(preference, prefersDark) {
    if (preference === "system") return prefersDark ? "dark" : "light";
    return preference;
  }

  /** The remembered preference, or `undefined` when nothing valid is stored or storage is blocked. */
  function readPreference(storage, key) {
    try {
      return parsePreference(storage.getItem(key));
    } catch (e) {
      return undefined;
    }
  }

  /** Sets `data-theme` (light|dark) and `color-scheme` on `root`; returns what was applied. */
  function applyThemeTo(root, preference, prefersDark) {
    var resolved = resolveTheme(preference, prefersDark);
    root.setAttribute("data-theme", resolved);
    root.style.colorScheme = resolved;
    return resolved;
  }
  /* END themeCore */
  /* BEGIN appearanceCore: generated from src/theme/appearanceCore.js by `just release-static-build`; do not edit here */
  var PANEL_KEY = "ui.theme-panel.v2";
  var APPEARANCE_KEY = "ui.appearance.v1";

  /** `default`, `strong` or `system`; anything else is `undefined`. */
  function parseContrast(raw) {
    return raw === "default" || raw === "strong" || raw === "system" ? raw : undefined;
  }

  function resolveContrast(contrast, prefersMore) {
    if (contrast === "system") return prefersMore ? "strong" : "default";
    return contrast;
  }

  /** The stored object under `key + suffix` and where it sits; the panel's v1 key counts while v2 is absent. */
  function readStored(storage, key, suffix) {
    var keys = [key + suffix];
    if (key === PANEL_KEY) keys.push("ui.theme-panel.v1" + suffix);
    try {
      for (var i = 0; i < keys.length; i++) {
        var raw = storage.getItem(keys[i]);
        if (raw) {
          var value = JSON.parse(raw);
          return value && typeof value === "object" ? { key: keys[i], value: value } : undefined;
        }
      }
    } catch (e) {
      /* Blocked or broken: as if nothing is stored. */
    }
    return undefined;
  }

  /** The stored appearance object made safe and, with a `root`, painted on it: font, font size, reduced motion, the
   * context menu choice and the screen reader hint. A default removes its attribute, so the page's own look stays.
   * Self-contained on purpose: `appearanceInitScript` puts this function's own source in an inline script. */
  function paintAppearance(root, stored) {
    var fonts = {
      system: 'system-ui, -apple-system, "Segoe UI", Roboto, sans-serif',
      sans: 'Arial, "Helvetica Neue", Helvetica, sans-serif',
      serif: 'Georgia, "Times New Roman", serif',
      mono: 'ui-monospace, "Cascadia Code", Menlo, Consolas, monospace',
    };
    var extra = stored && typeof stored === "object" ? stored : {};
    var size = extra.fontSize;
    var state = {
      font: Object.prototype.hasOwnProperty.call(fonts, extra.font) ? extra.font : "default",
      fontSize: typeof size === "number" && size >= 0.8 && size <= 2 ? size : 1,
      motion: extra.motion === "reduce" ? "reduce" : "system",
      customContextMenus: extra.customContextMenus !== false,
      screenReaderMode: extra.screenReaderMode === true,
    };
    if (!root) return state;
    var flag = function (name, value) {
      if (value === null) root.removeAttribute(name);
      else root.setAttribute(name, value);
    };
    var names = ["--ui-font-user", "--ui-font-body", "--ui-font-display"];
    if (state.font !== "default") {
      for (var i = 0; i < names.length; i++) root.style.setProperty(names[i], fonts[state.font]);
    } else if (root.hasAttribute("data-font")) {
      for (var j = 0; j < names.length; j++) root.style.removeProperty(names[j]);
    }
    flag("data-font", state.font === "default" ? null : state.font);
    if (state.fontSize === 1) root.style.removeProperty("--ui-font-scale");
    else root.style.setProperty("--ui-font-scale", String(state.fontSize));
    flag("data-font-size", state.fontSize === 1 ? null : "");
    flag("data-motion", state.motion === "reduce" ? "reduce" : null);
    flag("data-context-menus", state.customContextMenus ? null : "native");
    flag("data-sr-mode", state.screenReaderMode ? "" : null);
    return state;
  }

  /** Paints what is stored on `root` and returns it with the colour variables set. `options`: `key` (panel), `modeKey`,
   * `dark` and `strong` (what the OS asks for), `all` (also paint the defaults when nothing is chosen). */
  function paintStored(root, storage, options) {
    var cache = readStored(storage, options.key, ".paint");
    var paint = cache && cache.value;
    var panel = readStored(storage, options.key, "");
    var value = panel ? panel.value : {};
    var look = readStored(storage, APPEARANCE_KEY, "");
    var extra = look ? look.value : {};
    var mode = (paint && parsePreference(paint.m)) || readPreference(storage, options.modeKey) || parsePreference(value.mode);
    var contrast = (paint && parseContrast(paint.c)) || parseContrast(value.contrast);
    var own = paintAppearance(null, extra);
    var state = {
      mode: mode || "system",
      contrast: contrast || "system",
      fontSize: own.fontSize,
      motion: own.motion,
      vars: [],
    };
    var scheme = resolveTheme(state.mode, options.dark);
    var dark = scheme === "dark";
    var strong = resolveContrast(state.contrast, options.strong) === "strong";
    var entry = paint && ((strong ? (dark ? paint.ds : paint.ls) : null) || (dark ? paint.d : paint.l));
    // A cache written by an older release may hold one scheme only: never paint it over the other one.
    if (entry && entry.v && entry.t === scheme) {
      root.setAttribute("data-theme", entry.t);
      if (entry.c) root.setAttribute("data-contrast", entry.c);
      root.style.colorScheme = entry.t;
      for (var name in entry.v) {
        root.style.setProperty(name, entry.v[name]);
        state.vars.push(name);
      }
    } else if (options.all || mode || contrast) {
      if (options.all || mode) applyThemeTo(root, state.mode, options.dark);
      root.setAttribute("data-contrast", resolveContrast(state.contrast, options.strong));
    }
    paintAppearance(root, extra);
    return state;
  }
  /* END appearanceCore */

  var script = document.currentScript;
  var attribute = function (name) {
    return script && script.getAttribute(name);
  };
  var key = attribute("data-key") || attribute("data-theme-key") || PANEL_KEY;
  var modeKey = attribute("data-theme-mode-key") || THEME_KEY;
  var painted = [];

  function matches(query) {
    try {
      return matchMedia(query).matches;
    } catch (e) {
      return false;
    }
  }
  function paint() {
    try {
      var root = document.documentElement;
      painted.forEach(function (name) {
        root.style.removeProperty(name);
      });
      painted = paintStored(root, localStorage, {
        key: key,
        modeKey: modeKey,
        dark: matches("(prefers-color-scheme: dark)"),
        strong: matches("(prefers-contrast: more)"),
      }).vars;
    } catch (e) {
      /* Storage blocked: the page keeps its own look. */
    }
  }
  paint();
  ["(prefers-color-scheme: dark)", "(prefers-contrast: more)"].forEach(function (query) {
    try {
      matchMedia(query).addEventListener("change", paint);
    } catch (e) {
      /* No matchMedia: `system` stays light. */
    }
  });
  addEventListener("storage", function (event) {
    if (event.key === null || [key, key + ".paint", modeKey, APPEARANCE_KEY].indexOf(event.key) >= 0) paint();
  });
})();

;
/* Framework-free kit layer: docs/static-layer.md. ES2019, no dependencies, no network, no eval. */
(function (w, d) {
  if (!w.customElements) return;
  /* BEGIN themeCore: generated from src/theme/themeCore.js by `just release-static-build`; do not edit here */
  var THEME_KEY = "ui.theme.v1";

  /** `light`, `dark` or `system`; anything else is `undefined`. */
  function parsePreference(raw) {
    return raw === "light" || raw === "dark" || raw === "system" ? raw : undefined;
  }

  /** `system` follows the OS; the other two are themselves. */
  function resolveTheme(preference, prefersDark) {
    if (preference === "system") return prefersDark ? "dark" : "light";
    return preference;
  }

  /** The remembered preference, or `undefined` when nothing valid is stored or storage is blocked. */
  function readPreference(storage, key) {
    try {
      return parsePreference(storage.getItem(key));
    } catch (e) {
      return undefined;
    }
  }

  /** Sets `data-theme` (light|dark) and `color-scheme` on `root`; returns what was applied. */
  function applyThemeTo(root, preference, prefersDark) {
    var resolved = resolveTheme(preference, prefersDark);
    root.setAttribute("data-theme", resolved);
    root.style.colorScheme = resolved;
    return resolved;
  }
  /* END themeCore */
  var KEY = THEME_KEY;
  var root = d.documentElement;
  var dark = function () {
    try {
      return w.matchMedia("(prefers-color-scheme: dark)").matches;
    } catch (e) {
      return false;
    }
  };
  var store = function () {
    try {
      return w.localStorage;
    } catch (e) {
      return undefined;
    }
  };
  var read = function () {
    return readPreference(store(), KEY) || "system";
  };
  function apply(pref) {
    applyThemeTo(root, pref, dark());
  }

  /* <ui-theme-switch> wraps radio inputs (name, value light|dark|system); without script they are plain radios. */
  customElements.define(
    "ui-theme-switch",
    class extends HTMLElement {
      connectedCallback() {
        var self = this;
        var pref = read();
        var radios = [].slice.call(self.querySelectorAll('input[type="radio"]'));
        radios.forEach(function (r) {
          r.checked = r.value === pref;
        });
        apply(pref);
        self.addEventListener("change", function (e) {
          var v = e.target && e.target.value;
          if (v !== "light" && v !== "dark" && v !== "system") return;
          try {
            if (v === "system") w.localStorage.removeItem(KEY);
            else w.localStorage.setItem(KEY, v);
          } catch (x) {
            /* private mode: the choice lasts for this page only */
          }
          apply(v);
        });
        try {
          w.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", function () {
            if (read() === "system") apply("system");
          });
        } catch (x) {
          /* no matchMedia: system stays light */
        }
      }
    },
  );

  /* <ui-about> wraps a <button data-open> and a <dialog>; without script the dialog's content shows inline (ui.css). */
  customElements.define(
    "ui-about",
    class extends HTMLElement {
      connectedCallback() {
        var self = this;
        var dlg = self.querySelector("dialog");
        if (!dlg) return;
        self.addEventListener("click", function (e) {
          var t = e.target;
          if (t && t.closest && t.closest("button[data-open]")) {
            if (dlg.showModal) dlg.showModal();
            else dlg.setAttribute("open", "");
          } else if (t === dlg && dlg.close) {
            dlg.close(); /* a click on the backdrop lands on the dialog element itself */
          }
        });
      }
    },
  );

  /* <ui-copy data-text="..."> or <ui-copy data-target="#id"> around a <button>; sets data-state="copied" for 2 s. */
  customElements.define(
    "ui-copy",
    class extends HTMLElement {
      connectedCallback() {
        var self = this;
        self.addEventListener("click", function (e) {
          var b = e.target && e.target.closest && e.target.closest("button");
          if (!b || !self.contains(b)) return;
          var el = self.dataset.target ? d.querySelector(self.dataset.target) : null;
          var text = el ? el.textContent : self.dataset.text || "";
          var done = function (ok) {
            self.dataset.state = ok ? "copied" : "failed";
            w.setTimeout(function () {
              delete self.dataset.state;
            }, 2000);
          };
          try {
            w.navigator.clipboard.writeText(text).then(
              function () {
                done(true);
              },
              function () {
                done(false);
              },
            );
          } catch (x) {
            done(false);
          }
        });
      }
    },
  );
})(window, document);

/* Language picker (same code as language-picker.js): docs/static-language-picker.md. */
(function (d) {
  var root = d.documentElement;
  if (root.hasAttribute("data-ui-lang-ready")) return;
  root.setAttribute("data-ui-lang-ready", "");
  var KEY = "ui-lang";
  var pickers = [].slice.call(d.querySelectorAll("[data-ui-lang]"));
  var code = function (el) {
    return el.getAttribute("data-lang") || el.getAttribute("lang") || el.value || "";
  };
  var items = function (p) {
    return [].slice.call(p.querySelectorAll("option,a,button"));
  };
  var find = function (c) {
    for (var i = 0; i < pickers.length; i++)
      for (var list = items(pickers[i]), j = 0; j < list.length; j++) if (code(list[j]) === c) return list[j];
  };
  var isLink = (el) => el.tagName === "A" && (el.getAttribute("href") || "#")[0] !== "#";
  function show(c) {
    pickers.forEach(function (p) {
      if (p.tagName === "SELECT") p.value = c;
      items(p).forEach(function (el) {
        if (code(el) === c) el.setAttribute("aria-current", "true");
        else el.removeAttribute("aria-current");
      });
    });
  }
  function pick(c, save) {
    var el = find(c);
    if (!el) return;
    root.lang = c;
    root.dir = el.getAttribute("dir") === "rtl" ? "rtl" : "ltr";
    show(c);
    if (save)
      try {
        localStorage.setItem(KEY, c);
      } catch (e) {
        /* private mode: the choice lasts for this page only */
      }
    d.dispatchEvent(new CustomEvent("ui-language", { detail: { lang: c } }));
  }
  var saved;
  try {
    saved = localStorage.getItem(KEY);
  } catch (e) {
    saved = null;
  }
  var was = saved && find(saved);
  if (was && !isLink(was)) pick(saved, false);
  else show(root.lang);
  pickers.forEach(function (p) {
    p.addEventListener(p.tagName === "SELECT" ? "change" : "click", function (e) {
      var t = p.tagName === "SELECT" ? p.selectedOptions[0] : e.target.closest("a,button");
      if (!t || !p.contains(t)) return;
      if (!isLink(t)) e.preventDefault();
      pick(code(t), true);
    });
  });
})(document);

;
/* `<ui-appearance>` (docs/static-layer.md), opt-in beside appearance.css: mode, contrast, font size, reduced motion and
 * reset, one choice with the Vue theme switch and panel. ES2019, no dependencies, no network, no eval. */
(function (w, d) {
  if (!w.customElements) return;
  /* BEGIN themeCore: generated from src/theme/themeCore.js by `just release-static-build`; do not edit here */
  var THEME_KEY = "ui.theme.v1";

  /** `light`, `dark` or `system`; anything else is `undefined`. */
  function parsePreference(raw) {
    return raw === "light" || raw === "dark" || raw === "system" ? raw : undefined;
  }

  /** `system` follows the OS; the other two are themselves. */
  function resolveTheme(preference, prefersDark) {
    if (preference === "system") return prefersDark ? "dark" : "light";
    return preference;
  }

  /** The remembered preference, or `undefined` when nothing valid is stored or storage is blocked. */
  function readPreference(storage, key) {
    try {
      return parsePreference(storage.getItem(key));
    } catch (e) {
      return undefined;
    }
  }

  /** Sets `data-theme` (light|dark) and `color-scheme` on `root`; returns what was applied. */
  function applyThemeTo(root, preference, prefersDark) {
    var resolved = resolveTheme(preference, prefersDark);
    root.setAttribute("data-theme", resolved);
    root.style.colorScheme = resolved;
    return resolved;
  }
  /* END themeCore */
  /* BEGIN appearanceCore: generated from src/theme/appearanceCore.js by `just release-static-build`; do not edit here */
  var PANEL_KEY = "ui.theme-panel.v2";
  var APPEARANCE_KEY = "ui.appearance.v1";

  /** `default`, `strong` or `system`; anything else is `undefined`. */
  function parseContrast(raw) {
    return raw === "default" || raw === "strong" || raw === "system" ? raw : undefined;
  }

  function resolveContrast(contrast, prefersMore) {
    if (contrast === "system") return prefersMore ? "strong" : "default";
    return contrast;
  }

  /** The stored object under `key + suffix` and where it sits; the panel's v1 key counts while v2 is absent. */
  function readStored(storage, key, suffix) {
    var keys = [key + suffix];
    if (key === PANEL_KEY) keys.push("ui.theme-panel.v1" + suffix);
    try {
      for (var i = 0; i < keys.length; i++) {
        var raw = storage.getItem(keys[i]);
        if (raw) {
          var value = JSON.parse(raw);
          return value && typeof value === "object" ? { key: keys[i], value: value } : undefined;
        }
      }
    } catch (e) {
      /* Blocked or broken: as if nothing is stored. */
    }
    return undefined;
  }

  /** The stored appearance object made safe and, with a `root`, painted on it: font, font size, reduced motion, the
   * context menu choice and the screen reader hint. A default removes its attribute, so the page's own look stays.
   * Self-contained on purpose: `appearanceInitScript` puts this function's own source in an inline script. */
  function paintAppearance(root, stored) {
    var fonts = {
      system: 'system-ui, -apple-system, "Segoe UI", Roboto, sans-serif',
      sans: 'Arial, "Helvetica Neue", Helvetica, sans-serif',
      serif: 'Georgia, "Times New Roman", serif',
      mono: 'ui-monospace, "Cascadia Code", Menlo, Consolas, monospace',
    };
    var extra = stored && typeof stored === "object" ? stored : {};
    var size = extra.fontSize;
    var state = {
      font: Object.prototype.hasOwnProperty.call(fonts, extra.font) ? extra.font : "default",
      fontSize: typeof size === "number" && size >= 0.8 && size <= 2 ? size : 1,
      motion: extra.motion === "reduce" ? "reduce" : "system",
      customContextMenus: extra.customContextMenus !== false,
      screenReaderMode: extra.screenReaderMode === true,
    };
    if (!root) return state;
    var flag = function (name, value) {
      if (value === null) root.removeAttribute(name);
      else root.setAttribute(name, value);
    };
    var names = ["--ui-font-user", "--ui-font-body", "--ui-font-display"];
    if (state.font !== "default") {
      for (var i = 0; i < names.length; i++) root.style.setProperty(names[i], fonts[state.font]);
    } else if (root.hasAttribute("data-font")) {
      for (var j = 0; j < names.length; j++) root.style.removeProperty(names[j]);
    }
    flag("data-font", state.font === "default" ? null : state.font);
    if (state.fontSize === 1) root.style.removeProperty("--ui-font-scale");
    else root.style.setProperty("--ui-font-scale", String(state.fontSize));
    flag("data-font-size", state.fontSize === 1 ? null : "");
    flag("data-motion", state.motion === "reduce" ? "reduce" : null);
    flag("data-context-menus", state.customContextMenus ? null : "native");
    flag("data-sr-mode", state.screenReaderMode ? "" : null);
    return state;
  }

  /** Paints what is stored on `root` and returns it with the colour variables set. `options`: `key` (panel), `modeKey`,
   * `dark` and `strong` (what the OS asks for), `all` (also paint the defaults when nothing is chosen). */
  function paintStored(root, storage, options) {
    var cache = readStored(storage, options.key, ".paint");
    var paint = cache && cache.value;
    var panel = readStored(storage, options.key, "");
    var value = panel ? panel.value : {};
    var look = readStored(storage, APPEARANCE_KEY, "");
    var extra = look ? look.value : {};
    var mode = (paint && parsePreference(paint.m)) || readPreference(storage, options.modeKey) || parsePreference(value.mode);
    var contrast = (paint && parseContrast(paint.c)) || parseContrast(value.contrast);
    var own = paintAppearance(null, extra);
    var state = {
      mode: mode || "system",
      contrast: contrast || "system",
      fontSize: own.fontSize,
      motion: own.motion,
      vars: [],
    };
    var scheme = resolveTheme(state.mode, options.dark);
    var dark = scheme === "dark";
    var strong = resolveContrast(state.contrast, options.strong) === "strong";
    var entry = paint && ((strong ? (dark ? paint.ds : paint.ls) : null) || (dark ? paint.d : paint.l));
    // A cache written by an older release may hold one scheme only: never paint it over the other one.
    if (entry && entry.v && entry.t === scheme) {
      root.setAttribute("data-theme", entry.t);
      if (entry.c) root.setAttribute("data-contrast", entry.c);
      root.style.colorScheme = entry.t;
      for (var name in entry.v) {
        root.style.setProperty(name, entry.v[name]);
        state.vars.push(name);
      }
    } else if (options.all || mode || contrast) {
      if (options.all || mode) applyThemeTo(root, state.mode, options.dark);
      root.setAttribute("data-contrast", resolveContrast(state.contrast, options.strong));
    }
    paintAppearance(root, extra);
    return state;
  }
  /* END appearanceCore */

  var root = d.documentElement;
  var QUERIES = ["(prefers-color-scheme: dark)", "(prefers-contrast: more)"];
  var matches = function (query) {
    try {
      return w.matchMedia(query).matches;
    } catch (e) {
      return false;
    }
  };
  /* localStorage; what it refuses (private mode, blocked) is kept for this page only. */
  var memory = {};
  var storage = {
    getItem: function (k) {
      if (k in memory) return memory[k];
      try {
        return w.localStorage.getItem(k);
      } catch (e) {
        return null;
      }
    },
    setItem: function (k, v) {
      try {
        if (v === null) w.localStorage.removeItem(k);
        else w.localStorage.setItem(k, v);
        delete memory[k];
      } catch (e) {
        memory[k] = v;
      }
    },
    removeItem: function (k) {
      storage.setItem(k, null);
    },
  };
  var painted = [];
  var render = function (key) {
    painted.forEach(function (name) {
      root.style.removeProperty(name);
    });
    var state = paintStored(root, storage, { key: key, modeKey: THEME_KEY, dark: matches(QUERIES[0]), strong: matches(QUERIES[1]), all: true });
    painted = state.vars;
    return state;
  };
  /* Changes fields of a stored object (`undefined` drops one) and keeps the rest: the Vue panel's presets and colours
   * stay. Returns the key removed because nothing was left. */
  var patch = function (key, suffix, changes, create) {
    var found = readStored(storage, key, suffix);
    if (!found && !create) return undefined;
    var value = found ? found.value : {};
    var to = found ? found.key : key + suffix;
    for (var name in changes) {
      if (changes[name] === undefined) delete value[name];
      else value[name] = changes[name];
    }
    if (Object.keys(value).length) {
      storage.setItem(to, JSON.stringify(value));
      return undefined;
    }
    storage.removeItem(to);
    return to;
  };
  /* `mode` and `contrast` go where the Vue switch and panel read them, the panel's first-paint cache included. */
  var choose = function (key, changes, create) {
    var cache = {};
    if ("mode" in changes) {
      if (changes.mode && changes.mode !== "system") storage.setItem(THEME_KEY, changes.mode);
      else storage.removeItem(THEME_KEY);
      cache.m = changes.mode;
    }
    if ("contrast" in changes) cache.c = changes.contrast;
    var gone = patch(key, "", changes, create);
    if (gone) storage.removeItem(gone + ".paint");
    else patch(key, ".paint", cache, false);
  };
  /* Every control on the page, and the page's own scripts, hear a choice as the `ui-appearance` event. */
  var changed = function () {
    d.dispatchEvent(new CustomEvent("ui-appearance"));
  };

  /* A `<ui-theme-switch>` of ui.js on the same page: its choice reaches a saved panel choice too. */
  d.addEventListener("change", function (e) {
    var el = e.target;
    var box = el && el.closest && el.closest("ui-theme-switch");
    var v = box && parsePreference(el.value);
    if (!v) return;
    choose(box.getAttribute("data-key") || PANEL_KEY, { mode: v }, false);
    changed();
  });

  /* <ui-appearance> wraps controls named ui-mode, ui-contrast (radios), ui-font-size (select), ui-motion (checkbox) and
   * a <button data-reset>; without script it is hidden (appearance.css). */
  customElements.define(
    "ui-appearance",
    class extends HTMLElement {
      connectedCallback() {
        var self = this;
        var key = self.getAttribute("data-key") || PANEL_KEY;
        var sync = function () {
          var state = render(key);
          [].forEach.call(self.querySelectorAll("input,select"), function (el) {
            if (el.name === "ui-mode") el.checked = el.value === state.mode;
            else if (el.name === "ui-contrast") el.checked = el.value === state.contrast;
            else if (el.name === "ui-font-size") el.value = String(state.fontSize);
            else if (el.name === "ui-motion") el.checked = state.motion === "reduce";
          });
        };
        sync();
        /* A choice, a change of the OS settings or one in another window. */
        d.addEventListener("ui-appearance", sync);
        w.addEventListener("storage", sync);
        QUERIES.forEach(function (query) {
          try {
            w.matchMedia(query).addEventListener("change", sync);
          } catch (e) {
            /* no matchMedia: system stays light */
          }
        });
        self.addEventListener("change", function (e) {
          var el = e.target;
          var v = el.value;
          if (el.name === "ui-mode" && parsePreference(v)) choose(key, { mode: v }, true);
          else if (el.name === "ui-contrast" && parseContrast(v)) choose(key, { contrast: v }, true);
          else if (el.name === "ui-font-size") patch(APPEARANCE_KEY, "", { fontSize: +v === 1 ? undefined : +v }, true);
          else if (el.name === "ui-motion") patch(APPEARANCE_KEY, "", { motion: el.checked ? "reduce" : undefined }, true);
          else return;
          changed();
        });
        self.addEventListener("click", function (e) {
          if (!e.target.closest("button[data-reset]")) return;
          choose(key, { mode: undefined, contrast: undefined }, false);
          var none = { font: undefined, fontSize: undefined, motion: undefined, customContextMenus: undefined, screenReaderMode: undefined };
          patch(APPEARANCE_KEY, "", none, false);
          changed();
        });
      }
    },
  );
})(window, document);

;
(function(){
 var root=document.documentElement, LANGS=["en"], THEMES=['light','dark','system'], KEY="folio-overview";
 var TABS=["start","use","flow","agents"];
 var PALS=['current','a','b'];
 var st={lang:LANGS[0],tab:TABS[0],pal:'current',level:'plain',all:false}, hashTheme;
 var LEVELS=['plain','scientific'];
 function rd(){try{return JSON.parse(localStorage.getItem(KEY)||'{}')}catch(e){return {}}}
 function wr(){try{localStorage.setItem(KEY,JSON.stringify({lang:st.lang,pal:st.pal,level:st.level}))}catch(e){}}
 var s=rd();
 if(LANGS.indexOf(s.lang)>=0)st.lang=s.lang;
 else{var nl=((navigator.languages&&navigator.languages[0])||navigator.language||'').slice(0,2).toLowerCase();
  if(LANGS.indexOf(nl)>=0)st.lang=nl;}
 if(PALS.indexOf(s.pal)>=0)st.pal=s.pal;
 if(LEVELS.indexOf(s.level)>=0)st.level=s.level;
 location.hash.replace(/^#/,'').split(/[,;&]/).forEach(function(x){x=x.trim();
  if(LANGS.indexOf(x)>=0)st.lang=x; else if(THEMES.indexOf(x)>=0)hashTheme=x; else if(TABS.indexOf(x)>=0)st.tab=x;
  else if(x.indexOf('pal-')===0&&PALS.indexOf(x.slice(4))>=0)st.pal=x.slice(4);
  else if(x.indexOf('level-')===0&&LEVELS.indexOf(x.slice(6))>=0)st.level=x.slice(6);});
 function frame(){return document.getElementById('bookFrame')}
 function fit(){var f=frame(); if(!f)return; try{var d=f.contentDocument; if(!d||!d.documentElement)return;
  f.style.height='auto'; var h=Math.max(d.documentElement.scrollHeight,d.body?d.body.scrollHeight:0); if(h>0)f.style.height=(h+4)+'px';}catch(e){}}
 function syncBook(){var f=frame(); if(!f)return; try{var d=f.contentDocument; if(!d||!d.documentElement)return;
  var r=d.documentElement; r.lang=st.lang;
  var theme=root.getAttribute('data-theme'); if(theme)r.setAttribute('data-theme',theme);
  r.setAttribute('data-still',''); fit();}catch(e){}}
 /* the theme itself is the kit's (ui-theme-switch); a theme in the link overrides it without being remembered */
 function linkTheme(){
  if(!hashTheme)return;
  var radio=document.querySelector('input[name="ui-theme"][value="'+hashTheme+'"]'); if(radio)radio.checked=true;
  var t=hashTheme==='system'?(window.matchMedia&&matchMedia('(prefers-color-scheme: dark)').matches?'dark':'light'):hashTheme;
  root.setAttribute('data-theme',t); root.style.colorScheme=t;}
 /* the language and theme lines of the About diagnostics */
 function about(){
  var l=document.getElementById('folio-about-lang'), t=document.getElementById('folio-about-theme'), r=document.querySelector('input[name="ui-theme"]:checked');
  if(l)l.textContent=st.lang; if(t&&r)t.textContent=r.value;}
 function apply(){
  root.lang=st.lang;
  if(st.pal==='current')root.removeAttribute('data-palette'); else root.setAttribute('data-palette',st.pal);
  [].forEach.call(document.querySelectorAll('[data-setlang]'),function(b){b.setAttribute('aria-pressed',b.getAttribute('data-setlang')===st.lang?'true':'false')});
  [].forEach.call(document.querySelectorAll('[data-setpalette]'),function(b){b.setAttribute('aria-pressed',b.getAttribute('data-setpalette')===st.pal?'true':'false')});
  var sl=document.querySelectorAll('[data-setlevel]'); if(sl.length)root.setAttribute('data-level',st.level);
  [].forEach.call(sl,function(b){b.setAttribute('aria-pressed',b.getAttribute('data-setlevel')===st.level?'true':'false')});
  about(); syncBook(); build(); mentions();
 }
 /* the text of an element in the current language */
 function tx(n){var o='';for(var c=n.firstChild;c;c=c.nextSibling){
  if(c.nodeType===3)o+=c.nodeValue; else if(c.nodeType===1){var l=c.getAttribute('data-l'); if(!l||l===st.lang)o+=tx(c);}}
  return o.replace(/\s+/g,' ').trim();}
 /* filter and sort: controls for the blocks marked data-filter / data-sort, made again when the language changes */
 var TEXT={"en":["Filter","Sort","No matches","Copy","Copied","Wrap lines"]}, blocks=[], built;
 function make(tag,cls,text){var e=document.createElement(tag); e.className=cls; if(text)e.textContent=text; if(tag==='button')e.type='button'; return e;}
 function enhance(box){
  var t=/^(TABLE|UL|OL)$/.test(box.tagName)?box:box.querySelector('table,ul,ol'); if(!t)return;
  var table=t.tagName==='TABLE', words=TEXT[st.lang], filter=box.hasAttribute('data-filter'), sort=box.hasAttribute('data-sort');
  var items=[].filter.call(table?t.rows:t.children,function(r){return table?!/^T(HEAD|FOOT)$/.test(r.parentNode.tagName)&&!!r.querySelector('td'):r.tagName==='LI'});
  var homes=items.map(function(r){return r.parentNode}), undo=[];
  var heads=table&&t.tHead?[].slice.call(t.tHead.rows[t.tHead.rows.length-1].cells):[];
  function cell(i){return function(r){return r.cells[i]?tx(r.cells[i]):''}}
  function whole(r){return table?[].map.call(r.cells,tx).join(' '):tx(r)}
  function order(get,dir){var list=items.slice(); if(dir)list.sort(function(a,b){return dir*get(a).localeCompare(get(b),st.lang,{numeric:true})});
   list.forEach(function(r){homes[items.indexOf(r)].appendChild(r)});}
  var bar=make('div','fbar'), input, facets=[], count=make('span','fcount'); count.setAttribute('role','status');
  function update(){var q=input.value.trim().toLowerCase().split(/\s+/),n=0;
   items.forEach(function(r){var k=whole(r).toLowerCase();
    var ok=q.every(function(w){return k.indexOf(w)>=0})&&facets.every(function(f){return !f.on.length||f.on.indexOf(f.get(r))>=0});
    if(ok){r.removeAttribute('data-out');n++;}else r.setAttribute('data-out','');});
   var active=input.value.trim()||facets.some(function(f){return f.on.length});
   count.textContent=!active?'':n?n+' / '+items.length:words[2];}
  function clear(){if(!input)return; input.value=''; facets.forEach(function(f){f.on=[]});
   [].forEach.call(bar.querySelectorAll('[aria-pressed]'),function(b){b.setAttribute('aria-pressed','false')}); update();}
  /* a facet: two to six short values that repeat, in a table column or in the .chip of the list items */
  function facet(name,get){
   var values=[]; items.forEach(function(r){var v=get(r); if(v&&values.indexOf(v)<0)values.push(v);});
   if(values.length<2||values.length>6||values.length>=items.length||values.some(function(v){return v.length>24}))return;
   var f={get:get,on:[]}, g=make('div','fgroup'); g.setAttribute('role','group'); g.setAttribute('aria-label',name||words[0]);
   if(name)g.appendChild(make('span','',name));
   values.forEach(function(v){var b=make('button','',v); b.setAttribute('aria-pressed','false');
    b.addEventListener('click',function(){var i=f.on.indexOf(v); if(i<0)f.on.push(v); else f.on.splice(i,1);
     b.setAttribute('aria-pressed',i<0?'true':'false'); update();});
    g.appendChild(b);});
   facets.push(f); bar.appendChild(g);}
  if(filter){
   input=make('input',''); input.type='search'; input.placeholder=words[0]; input.setAttribute('aria-label',words[0]);
   input.addEventListener('input',update);
   input.addEventListener('keydown',function(e){if(e.key==='Escape'){e.preventDefault();input.value='';update();}});
   bar.appendChild(input);
   if(table)heads.forEach(function(h,i){facet(tx(h),cell(i))});
   else facet('',function(r){var c=r.querySelector('.chip'); return c?tx(c):''});
  }
  if(sort&&table)heads.forEach(function(th,i){
   if(!tx(th)||th.querySelector('a,button,input'))return;
   var b=make('button','sortb'); while(th.firstChild)b.appendChild(th.firstChild); th.appendChild(b); th.setAttribute('aria-sort','none');
   b.addEventListener('click',function(){var was=th.getAttribute('aria-sort'), dir=was==='none'?1:was==='ascending'?-1:0;
    heads.forEach(function(h){if(h.hasAttribute('aria-sort'))h.setAttribute('aria-sort','none')});
    th.setAttribute('aria-sort',dir>0?'ascending':dir<0?'descending':'none'); order(cell(i),dir);});
   undo.push(function(){while(b.firstChild)th.appendChild(b.firstChild); th.removeChild(b); th.removeAttribute('aria-sort');});
   t.classList.add('sorting');});
  if(sort&&!table){var sb=make('button','',words[1]), dir=0;
   sb.addEventListener('click',function(){dir=dir===0?1:dir===1?-1:0;
    sb.textContent=words[1]+(dir>0?': A–Z':dir<0?': Z–A':''); order(whole,dir);});
   bar.appendChild(sb);}
  if(filter)bar.appendChild(count);
  if(bar.firstChild)t.parentNode.insertBefore(bar,t);
  return {box:box,clear:clear,undo:function(){order(null,0); items.forEach(function(r){r.removeAttribute('data-out')});
   undo.forEach(function(u){u()}); if(bar.parentNode)bar.parentNode.removeChild(bar);}};
 }
 function build(){
  if(built===st.lang)return; built=st.lang;
  blocks.forEach(function(b){b.undo()}); blocks=[];
  [].forEach.call(document.querySelectorAll('[data-filter],[data-sort]'),function(box){var b=enhance(box); if(b)blocks.push(b);});
  pres();
 }
 /* code blocks: a copy button and a wrap toggle on each pre, made again when the language changes */
 var codes=[];
 function pres(){codes.forEach(function(c){if(c.parentNode)c.parentNode.removeChild(c)}); codes=[]; var w=TEXT[st.lang]; if(!w)return;
  [].forEach.call(document.querySelectorAll('[role=tabpanel] pre'),function(p){
   var lb=p.closest('[data-l]'); if(lb&&lb.getAttribute('data-l')!==st.lang)return;
   p.tabIndex=0; var bar=make('div','cbar'), cp=make('button','',w[3]), wr=make('button','',w[5]); wr.setAttribute('aria-pressed',p.hasAttribute('data-wrap')?'true':'false');
   cp.addEventListener('click',function(){var t=p.textContent;
    function ok(){cp.textContent=w[4]; setTimeout(function(){cp.textContent=w[3]},1500)}
    if(navigator.clipboard&&navigator.clipboard.writeText)navigator.clipboard.writeText(t).then(ok,function(){});
    else{var a=document.createElement('textarea'); a.value=t; document.body.appendChild(a); a.select(); try{document.execCommand('copy');ok()}catch(e){} document.body.removeChild(a);}});
   wr.addEventListener('click',function(){var on=!p.hasAttribute('data-wrap'); if(on)p.setAttribute('data-wrap',''); else p.removeAttribute('data-wrap'); wr.setAttribute('aria-pressed',on?'true':'false')});
   cp.setAttribute('aria-live','polite'); bar.appendChild(cp); bar.appendChild(wr); p.parentNode.insertBefore(bar,p); codes.push(bar);});}
 /* a link or a search hit into a filtered-out row clears that filter */
 function reveal(el){var lv=el.closest('[data-lv]'); if(lv&&lv.getAttribute('data-lv')!==st.level){st.level=lv.getAttribute('data-lv');wr();apply();}
  var r=el.closest('[data-out]'); if(r)blocks.forEach(function(b){if(b.box.contains(r))b.clear();});}
 function show(id,focus,keep){
  st.tab=id;
  TABS.forEach(function(t){var tab=document.getElementById('tab-'+t),p=document.getElementById('pan-'+t),on=t===id;
   tab.setAttribute('aria-selected',on?'true':'false'); tab.tabIndex=on?0:-1; if(on||st.all)p.removeAttribute('hidden'); else p.setAttribute('hidden','until-found'); if(on&&focus)tab.focus();});
  fit(); setTimeout(fit,60);
  if(!keep){try{history.replaceState(null,'','#'+id)}catch(e){}}
 }
 function jump(id){var el=document.getElementById(id); if(!el||TABS.indexOf(id)>=0)return false;
  var p=el.closest('[role=tabpanel]'); if(p)show(p.id.slice(4),false,true);
  for(var d=el.closest('details');d;d=d.parentElement&&d.parentElement.closest('details'))d.open=true;
  reveal(el); fit(); el.scrollIntoView(); pin(el); return true;}
 function shown(e){for(var n=e;n&&n!==document.body;n=n.parentElement){var l=n.getAttribute('data-l'); if(l&&l!==st.lang)return false;}return true;}
 /* diagrams: a link or a search hit to a box pins it, so Atlas lights its path (its script runs after this one) */
 var BOXES='svg[data-atlas] g.node,svg[data-atlas] .atlas-node';
 function box(el){return el&&el.matches&&el.matches(BOXES)?el:null;}
 function pin(el){var b=box(el); if(!b)return;
  function go(){if(b.classList.contains('atlas-sel'))return; var ev=new MouseEvent('click',{bubbles:true,cancelable:true}); ev.preventDefault(); b.dispatchEvent(ev);}
  if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',go); else go();}
 function boxName(b){var t=b.querySelector('title'); return (b.getAttribute('aria-label')||(t&&t.textContent)||'').trim();}
 /* a box's tooltip also lists the sections that link to it, in the page's language */
 function mentions(){
  var heads={},head='';
  [].forEach.call(document.querySelectorAll('[role=tabpanel] h2,[role=tabpanel] h3,[role=tabpanel] h4,[role=tabpanel] a[href^="#"]'),function(e){
   if(!shown(e))return; if(/^h\d$/i.test(e.tagName)){head=tx(e);return;}
   var id=(e.getAttribute('href')||'').slice(1); if(!box(document.getElementById(id)))return;
   var list=heads[id]=heads[id]||[]; if(head&&list.indexOf(head)<0)list.push(head);});
  [].forEach.call(document.querySelectorAll(BOXES),function(b){
   var t=b.querySelector('title'),f=b.closest('figure'),w=f&&(f.querySelector('[data-mentioned] [data-l="'+st.lang+'"]')||f.querySelector('[data-mentioned]')); if(!t||!w)return;
   if(!b.hasAttribute('aria-label'))b.setAttribute('aria-label',boxName(b));
   var list=heads[b.id]; t.textContent=b.getAttribute('aria-label')+(list?' · '+tx(w)+': '+list.join(', '):'');});}
 /* a box that is a link to its inside view is no toggle button: drop the state Atlas writes on it */
 if(window.MutationObserver)[].forEach.call(document.querySelectorAll('svg[data-atlas] a.atlas-node'),function(a){
  new MutationObserver(function(){if(a.hasAttribute('aria-pressed'))a.removeAttribute('aria-pressed')}).observe(a,{attributes:true,attributeFilter:['aria-pressed']});});
 document.addEventListener('click',function(e){
  var a=e.target.closest&&e.target.closest('a[href^="#"]'); if(!a||e.defaultPrevented||e.button||e.ctrlKey||e.metaKey||e.shiftKey)return;
  var id=(a.getAttribute('href')||'').slice(1); if(!box(document.getElementById(id)))return;
  e.preventDefault(); try{history.pushState(null,'','#'+id)}catch(x){} jump(id);});
 function route(){location.hash.replace(/^#/,'').split(/[,;&]/).forEach(function(x){x=x.trim();
  try{x=decodeURIComponent(x)}catch(e){} if(TABS.indexOf(x)>=0)show(x,false,true); else if(x)jump(x);});}
 window.addEventListener('hashchange',route);
 root.classList.remove('no-js');
 document.addEventListener('click',function(e){
  var b=e.target.closest&&e.target.closest('[data-setlang],[data-setlevel],[data-setpalette],[data-tab],[data-folds],[data-alltabs],[data-printtab],#printBtn'); if(!b)return;
  if(b.hasAttribute('data-setlang')){st.lang=b.getAttribute('data-setlang');wr();apply();fit();}
  else if(b.hasAttribute('data-setlevel')){st.level=b.getAttribute('data-setlevel');wr();apply();fit();}
  else if(b.hasAttribute('data-setpalette')){st.pal=b.getAttribute('data-setpalette');wr();apply();}
  else if(b.hasAttribute('data-tab')){show(b.getAttribute('data-tab'),false);}
  else if(b.id==='printBtn'){window.print();}
  else if(b.hasAttribute('data-folds')){var open=b.getAttribute('data-folds')==='expand';
   [].forEach.call(b.closest('[role=tabpanel]').querySelectorAll('details.fold'),function(d){d.open=open});fit();}
  else if(b.hasAttribute('data-alltabs')){st.all=!st.all; b.setAttribute('aria-pressed',st.all?'true':'false'); show(st.tab,false,true);}
  else if(b.hasAttribute('data-printtab')){root.classList.add('print-one'); window.print();}
 });
 /* folds: a click or key on a summary keeps the fold's id in the link (after the browser has toggled it) */
 document.addEventListener('click',function(e){
  var s=e.target.closest&&e.target.closest('details.fold>summary'); if(!s)return; var d=s.parentNode;
  setTimeout(function(){try{history.replaceState(null,'','#'+d.id)}catch(x){} fit();},0);});
 /* the folds that start closed (the markup is open, so a page without script shows everything) */
 [].forEach.call(document.querySelectorAll('details.fold[data-start=closed]'),function(d){d.open=false});
 [].forEach.call(document.querySelectorAll('.foldbar,.tabtools'),function(e){e.hidden=false});
 /* the browser's find in page opens the tab that holds the match */
 TABS.forEach(function(t){document.getElementById('pan-'+t).addEventListener('beforematch',function(){
  /* a link into a hidden tab reveals it first: keep the link's address */
  var h=document.getElementById(location.hash.slice(1)); show(t,false,!!h&&document.getElementById('pan-'+t).contains(h));});});
 var tl=document.querySelector('[role=tablist]');
 tl.addEventListener('keydown',function(e){
  var i=TABS.indexOf(st.tab),n=null;
  if(e.key==='ArrowRight')n=(i+1)%TABS.length;
  else if(e.key==='ArrowLeft')n=(i+TABS.length-1)%TABS.length;
  else if(e.key==='Home')n=0; else if(e.key==='End')n=TABS.length-1;
  if(n!==null){e.preventDefault();show(TABS[n],true);}
 });
 var f=frame(); if(f){f.addEventListener('load',function(){syncBook();setTimeout(fit,100);setTimeout(fit,500)});}
 window.addEventListener('resize',fit);
 document.addEventListener('change',function(e){if(e.target.name==='ui-theme'){hashTheme=undefined; about();}});
 /* the appearance panel painted the stored theme again (a reset forgets it): the switch follows, a link still wins */
 document.addEventListener('ui-appearance',function(){
  var v=null; try{v=localStorage.getItem('ui.theme.v1')}catch(e){}
  var r=document.querySelector('input[name="ui-theme"][value="'+(v==='light'||v==='dark'?v:'system')+'"]'); if(r)r.checked=true;
  linkTheme(); about();});
 if(window.MutationObserver)new MutationObserver(syncBook).observe(root,{attributes:true,attributeFilter:['data-theme']});
 /* paper is white: a page shown dark prints with the light tokens */
 var screenTheme;
 /* print shows every fold open, then puts each back as it was */
 var folds;
 window.addEventListener('beforeprint',function(){screenTheme=root.getAttribute('data-theme'); if(screenTheme)root.setAttribute('data-theme','light');
  if(!folds){folds=[].map.call(document.querySelectorAll('details.fold'),function(d){var o=d.open; d.open=true; return [d,o]});} fit()});
 window.addEventListener('afterprint',function(){if(screenTheme)root.setAttribute('data-theme',screenTheme);
  if(folds){folds.forEach(function(f){f[0].open=f[1]}); folds=undefined;} root.classList.remove('print-one');});
 var qi=document.getElementById('q');
 if(qi){
  var sw=document.getElementById('search'),hl=document.getElementById('hits'),nh=document.getElementById('nohits'),cur=-1,hits=[];
  sw.hidden=false;
  function mark(i){var o=hl.children; if(cur>=0&&o[cur])o[cur].setAttribute('aria-selected','false');
   cur=i; if(o[i]){o[i].setAttribute('aria-selected','true'); qi.setAttribute('aria-activedescendant',o[i].id); o[i].scrollIntoView({block:'nearest'});}
   else qi.removeAttribute('aria-activedescendant');}
  function clear(){hl.textContent='';hl.hidden=true;nh.hidden=true;qi.setAttribute('aria-expanded','false');hits=[];mark(-1);}
  function go(e){clear();var p=e.closest('[role=tabpanel]'); if(p)show(p.id.slice(4),false,true);
   for(var d=e.closest('details');d;d=d.parentElement&&d.parentElement.closest('details'))d.open=true;
   reveal(e); fit(); e.scrollIntoView({block:'center'});e.classList.add('hit'); setTimeout(function(){e.classList.remove('hit')},2500); pin(e);}
  function find(){clear(); var q=qi.value.trim().toLowerCase(); if(q.length<2)return;
   var els=document.querySelectorAll('[role=tabpanel] h2,[role=tabpanel] h3,[role=tabpanel] h4,[role=tabpanel] p,[role=tabpanel] li,[role=tabpanel] td,[role=tabpanel] th,[role=tabpanel] pre,[role=tabpanel] summary,[role=tabpanel] svg[data-atlas] g.node,[role=tabpanel] svg[data-atlas] .atlas-node');
   var head='';
   for(var i=0;i<els.length&&hits.length<30;i++){var e=els[i];
    if(/^H/.test(e.tagName)){if(shown(e))head=tx(e);}
    if(!shown(e)||e.querySelector('p,li,td,th,pre,summary'))continue;
    var t=box(e)?boxName(e):tx(e),k=t.toLowerCase().indexOf(q); if(k<0)continue;
    var pn=e.closest('[role=tabpanel]');
    hits.push({e:e,tab:pn.getAttribute('data-title')||'',head:head,snip:(k>40?'…':'')+t.slice(Math.max(0,k-40),k+80)});}
   if(!hits.length){nh.hidden=false;return;}
   hits.forEach(function(h,i){var li=document.createElement('li'); li.id='hit-'+i; li.setAttribute('role','option'); li.setAttribute('aria-selected','false');
    var a=document.createElement('b'); a.textContent=h.tab+(h.head&&h.head!==h.tab?' › '+h.head:''); var s=document.createElement('span'); s.textContent=h.snip;
    li.appendChild(a); li.appendChild(s); hl.appendChild(li);});
   hl.hidden=false; qi.setAttribute('aria-expanded','true');}
  qi.addEventListener('input',find);
  qi.addEventListener('keydown',function(e){
   if(e.key==='ArrowDown'||e.key==='ArrowUp'){if(!hits.length)return; e.preventDefault(); mark(e.key==='ArrowDown'?(cur+1)%hits.length:(cur<=0?hits.length-1:cur-1));}
   else if(e.key==='Enter'){if(hits.length){e.preventDefault();go(hits[cur>=0?cur:0].e);}}
   else if(e.key==='Escape'){if(qi.value||hits.length){e.preventDefault();qi.value='';clear();}}});
  hl.addEventListener('mousedown',function(e){e.preventDefault();});
  hl.addEventListener('click',function(e){var li=e.target.closest('li'); if(li)go(hits[+li.id.slice(4)].e);});
  document.addEventListener('keydown',function(e){
   if(e.key==='/'&&!e.ctrlKey&&!e.metaKey&&!e.altKey&&!/^(INPUT|TEXTAREA|SELECT)$/.test((e.target.tagName||''))){e.preventDefault();qi.focus();qi.select();}});
  document.addEventListener('click',function(e){if(!sw.contains(e.target))clear();});
 }
 linkTheme(); apply(); show(st.tab,false,true); route();
})();

;
Array.prototype.forEach.call(document.querySelectorAll("svg[data-atlas]"), function (svg) {
  if (svg.__atlas) return;
  svg.__atlas = 1;
  var all = function (sel) { return Array.prototype.slice.call(svg.querySelectorAll(sel)); };
  // Flow views mark their parts with atlas-* classes; C4 views draw g.node, g.edge and g.trunk. Both end up with the
  // same classes, so one set of rules and one script serve every view kind.
  var nodes = all(".atlas-node,g.node"), edges = all(".atlas-edge,g.edge,g.trunk"), labels = all(".atlas-label");
  svg.classList.add("atlas-i");
  if (svg.querySelector("g.node")) svg.classList.add("atlas-c4");
  var nid = function (n) { return n.getAttribute("data-atlas-id") || n.getAttribute("data-id"); };
  var efrom = function (e) { return e.getAttribute("data-from") || e.getAttribute("data-source"); };
  var eto = function (e) { return e.getAttribute("data-to"); };
  var byId = {};
  nodes.forEach(function (n) {
    n.classList.add("atlas-node");
    n.setAttribute("aria-pressed", "false");
    byId[nid(n)] = n;
  });
  edges.forEach(function (e) {
    e.classList.add("atlas-edge");
    // A wide invisible copy of the line, so a thin line is easy to point at.
    var p = e.querySelector("path");
    if (p) {
      var h = p.cloneNode(false);
      ["class", "data-hops", "stroke-dasharray", "marker-end", "marker-start"].forEach(function (a) { h.removeAttribute(a); });
      h.setAttribute("class", "atlas-hit");
      h.setAttribute("fill", "none");
      h.setAttribute("stroke", "transparent");
      h.setAttribute("stroke-width", "14");
      p.parentNode.insertBefore(h, p);
    }
  });
  var reduce = window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches;
  var playing = false, level = -1, timer = 0, pin = null, hov = null, loop = false, moving = !reduce, speed = 1;
  var btn = svg.querySelector(".atlas-play");
  svg.classList.add("atlas-js");
  // Loop and speed are kept for the session (a private window may refuse the storage: then they are not kept).
  function load(k) { try { return sessionStorage.getItem("atlas." + k); } catch (e) { return null; } }
  function save(k, v) { try { sessionStorage.setItem("atlas." + k, String(v)); } catch (e) { return; } }
  if (!reduce) loop = load("loop") === "1";
  if (/^[012]$/.test(load("speed") || "")) speed = +load("speed");

  // A visible line under the picture: what to do, and while something is lit, what is traced. The viewBox grows by
  // one line; the words follow the language of the nearest `lang` (Ukrainian or English).
  var lang = ((svg.closest && svg.closest("[lang]")) || document.documentElement).getAttribute("lang") || "en";
  // `rates` are the speeds as the button shows them; `count` is the readout next to the slider.
  var say = /^uk/i.test(lang) ? {
    hint: "Наведіть або натисніть блок, щоб простежити шлях · Esc скидає",
    node: "{n}: {b} до нього (синій), {a} після нього (помаранчевий) · Esc скидає",
    line: "Лінія {n}: {b} до неї (синій), {a} після неї (помаранчевий) · Esc скидає",
    step: "Крок {k} з {m}: {t}", count: "Крок {k} з {m}",
    play: "Показати хід", pause: "Пауза", replay: "Ще раз", next: "Крок уперед", back: "Крок назад", reset: "На початок",
    loop: "Повтор", speed: "Швидкість", flow: "Рух ліній", clear: "Скинути все", on: "увімкнено", off: "вимкнено",
    rates: ["0,5×", "1×", "2×"], change: "натисніть, щоб змінити", space: "Пробіл",
    bar: "Керування діаграмою", jump: "Перейти до кроку", start: "Початок"
  } : {
    hint: "Hover or click a box to trace its path · Esc clears",
    node: "{n}: {b} before it (blue), {a} after it (orange) · Esc clears",
    line: "Line {n}: {b} before it (blue), {a} after it (orange) · Esc clears",
    step: "Step {k} of {m}: {t}", count: "Step {k} of {m}",
    play: "Show the flow", pause: "Pause", replay: "Replay", next: "Step forward", back: "Step back", reset: "Back to start",
    loop: "Loop", speed: "Speed", flow: "Moving lines", clear: "Clear all", on: "on", off: "off",
    rates: ["0.5×", "1×", "2×"], change: "click to change", space: "Space",
    bar: "Diagram controls", jump: "Jump to step", start: "Start"
  };
  // fs: the type size and bh: the button height, in picture units; base: the viewBox and height before the bar.
  var hint = null, bar = null, tip = null, ruler = null, fs = 13, bh = 30, vbs = null, base = null, y0 = 0;
  var said = say.hint, room = 0, lines = 0, built = 0;
  function mk(tag, attrs, parent) {
    var e = document.createElementNS(svg.namespaceURI, tag);
    for (var k in attrs) e.setAttribute(k, attrs[k]);
    if (parent) parent.appendChild(e);
    return e;
  }
  // The picture's own background rect, if it has one: it grows with the picture, so the hint stands on it.
  var bg = null, open = false;
  function paint() { if (bg) bg.setAttribute("height", String(vbs[1] + vbs[3])); }
  // Give the picture `dy` more units of height under it (a negative `dy` gives room back).
  function grow(dy) {
    var h = svg.getAttribute("height"), hn = parseFloat(h);
    if (hn > 0 && /^[\d.]+(px)?$/.test(h)) svg.setAttribute("height", String(Math.round(hn * (vbs[3] + dy) / vbs[3])));
    vbs[3] += dy;
    svg.setAttribute("viewBox", vbs.join(" "));
    paint();
  }
  (function () {
    var vb = (svg.getAttribute("viewBox") || "").split(/[ ,]+/).map(Number);
    if (vb.length !== 4 || vb.some(isNaN)) return;
    vbs = vb;
    bg = all("rect").filter(function (r) { return r.parentNode === svg && +r.getAttribute("width") === vb[2] && +r.getAttribute("height") === vb[3]; })[0];
    // The flow's own play button gives its row to the bar.
    if (btn) { grow(-40); btn.parentNode.removeChild(btn); btn = null; }
    base = { vb: vbs.slice(), h: svg.getAttribute("height") };
  })();
  // The type size for the width the picture has on screen: at least 12 px when a wide diagram is scaled down to a
  // phone, and never more than a sixteenth of the picture. Without a width on screen (hidden), it grows with the picture.
  function sizeFor() {
    var f = Math.max(13, Math.round(base.vb[2] / 85)), r = 0;
    try { r = svg.getBoundingClientRect().width; } catch (e) { r = 0; }
    if (r > 0) f = Math.min(Math.max(f, Math.ceil(12 * base.vb[2] / r)), Math.round(base.vb[2] / 16));
    return f;
  }
  // The width of `s` in the bar's type: measured when the picture is on screen, estimated otherwise.
  function measure(s) {
    var w = 0;
    ruler.textContent = s;
    try { w = ruler.getComputedTextLength(); } catch (e) { w = 0; }
    return w > 0 ? w : s.length * fs * 0.6;
  }
  // The hint under the bar, wrapped into lines as wide as the picture; the picture grows when the text needs more
  // lines than it has room for (it never shrinks back, so the page does not jump while the pointer moves).
  function setHint(s) {
    if (s === said && hint && hint.firstChild) return;
    said = s;
    if (!hint) return;
    var out = [], cur = "", lh = Math.round(fs * 1.35);
    s.split(" ").forEach(function (w) {
      var t = cur ? cur + " " + w : w;
      if (cur && measure(t) > room) { out.push(cur); cur = w; } else cur = t;
    });
    out.push(cur);
    if (out.length > lines) { grow((out.length - lines) * lh); lines = out.length; }
    while (hint.firstChild) hint.removeChild(hint.firstChild);
    out.forEach(function (l, i) { mk("tspan", { x: hint.getAttribute("x"), dy: String(i ? lh : 0) }, hint).textContent = l; });
  }
  function name(el) {
    var t = el.querySelector && el.querySelector("title");
    return (el.getAttribute("aria-label") || (t && t.textContent) || nid(el) || "").trim();
  }
  function tell(kind, who, before, after) {
    setHint(kind ? say[kind].replace("{n}", who).replace("{b}", before).replace("{a}", after) : say.hint);
  }
  function clear() {
    svg.classList.remove("atlas-dim", "atlas-pinned");
    all(".atlas-on,.atlas-seen,.atlas-path,.atlas-sel,.atlas-up,.atlas-down").forEach(function (e) { e.classList.remove("atlas-on", "atlas-seen", "atlas-path", "atlas-sel", "atlas-up", "atlas-down"); });
    tell(null);
  }
  function same(l, e) {
    var a = l.getAttribute("data-atlas-id"), b = e.getAttribute("data-atlas-id");
    if (a && b) return a === b;
    return l.getAttribute("data-from") === efrom(e) && l.getAttribute("data-to") === eto(e);
  }
  function onEdge(e, cls) {
    e.classList.add(cls);
    labels.forEach(function (l) { if (same(l, e)) l.classList.add(cls); });
  }
  // The boxes and lines reachable from box `id` along the arrows (dir 1) or against them (dir -1).
  function reach(id, dir) {
    var seen = {}, lines = [], todo = [id];
    seen[id] = 1;
    while (todo.length) {
      var i = todo.shift();
      edges.forEach(function (e) {
        var a = dir > 0 ? efrom(e) : eto(e), b = dir > 0 ? eto(e) : efrom(e);
        if (a !== i) return;
        if (lines.indexOf(e) < 0) lines.push(e);
        if (!seen[b]) { seen[b] = 1; todo.push(b); }
      });
    }
    return { ids: Object.keys(seen), lines: lines };
  }
  // `dir` is "atlas-down" for what comes after the lit box and "atlas-up" for what comes before it.
  function trace(ids, lines, cls, dir) {
    ids.forEach(function (i) { if (byId[i]) byId[i].classList.add(cls, dir); });
    lines.forEach(function (e) { onEdge(e, cls); e.classList.add(dir); });
  }
  // Light `el` (a box or a line): the box and the lines at it strongly, their neighbours next, and the rest of the
  // path in both directions fainter; a pinned selection shows the whole path at full strength.
  function light(el, pinned) {
    clear();
    if (!el) return;
    svg.classList.add("atlas-dim");
    if (pinned) svg.classList.add("atlas-pinned");
    if (el.classList.contains("atlas-node")) {
      var id = nid(el), down = reach(id, 1), up = reach(id, -1);
      trace(up.ids, up.lines, "atlas-path", "atlas-up");
      trace(down.ids, down.lines, "atlas-path", "atlas-down");
      tell("node", name(el), up.ids.length - 1, down.ids.length - 1);
      edges.forEach(function (e) {
        var f = efrom(e), t = eto(e);
        if (f === id || t === id) {
          onEdge(e, "atlas-on");
          var o = byId[f === id ? t : f];
          if (o) o.classList.add("atlas-seen");
        }
      });
      el.classList.add("atlas-on");
      if (pinned) el.classList.add("atlas-sel");
    } else {
      var f2 = efrom(el), t2 = eto(el), after = reach(t2, 1), before = reach(f2, -1);
      trace(before.ids, before.lines, "atlas-path", "atlas-up");
      trace(after.ids, after.lines, "atlas-path", "atlas-down");
      tell("line", (byId[f2] ? name(byId[f2]) : f2) + " → " + (byId[t2] ? name(byId[t2]) : t2), before.ids.length - 1, after.ids.length - 1);
      onEdge(el, "atlas-on");
      [f2, t2].forEach(function (i) { if (byId[i]) byId[i].classList.add("atlas-on"); });
    }
  }
  function refresh() {
    if (playing || level >= 0) return;
    nodes.forEach(function (n) { n.setAttribute("aria-pressed", n === pin ? "true" : "false"); });
    if (pin) light(pin, true);
    else light(hov, false);
  }
  function target(ev) {
    var t = ev.target;
    return t && t.closest ? t.closest(".atlas-node,.atlas-edge,.atlas-label") : null;
  }
  function pick(el) {
    if (el && el.classList.contains("atlas-label")) {
      return edges.filter(function (e) { return same(el, e); })[0] || null;
    }
    return el;
  }
  svg.addEventListener("mouseover", function (ev) { hov = pick(target(ev)); refresh(); });
  svg.addEventListener("mouseout", function () { hov = null; refresh(); });
  svg.addEventListener("focusin", function (ev) { hov = pick(target(ev)); refresh(); });
  svg.addEventListener("focusout", function () { hov = null; refresh(); });
  // A click pins the box or line under it (the path through it stays lit); the same one again, or the background,
  // lets go. Enter and Space do the same on a focused box.
  function toggle(el) {
    if (playing || level >= 0) { stop(); level = -1; words(); }
    pin = el && el !== pin ? el : null;
    refresh();
  }
  svg.addEventListener("click", function (ev) {
    if (ev.target.closest && ev.target.closest(".atlas-bar")) return;
    toggle(pick(target(ev)));
  });

  // Steps: breadth-first from the start boxes; each step lights the boxes it reaches and the arrows into them.
  var steps = (function () {
    var starts = nodes.filter(function (n) { return n.classList.contains("atlas-initial"); });
    if (!starts.length) {
      starts = nodes.filter(function (n) {
        var i = nid(n);
        return !edges.some(function (e) { return eto(e) === i; });
      });
    }
    if (!starts.length && nodes.length) starts = [nodes[0]];
    var seen = {}, out = [{ n: starts, e: [] }];
    starts.forEach(function (n) { seen[nid(n)] = 1; });
    for (var k = 0; k < out.length; k++) {
      var next = [], arrows = [];
      out[k].n.forEach(function (n) {
        var i = nid(n);
        edges.forEach(function (e) {
          var t = eto(e);
          if (efrom(e) !== i || !byId[t]) return;
          if (!seen[t]) { seen[t] = 1; next.push(byId[t]); }
          if (next.indexOf(byId[t]) >= 0) arrows.push(e);
        });
      });
      if (next.length) out.push({ n: next, e: arrows });
    }
    return out;
  })();

  function show(k) {
    clear();
    svg.classList.add("atlas-dim");
    for (var j = 0; j <= k; j++) {
      var cls = j === k ? "atlas-on" : "atlas-seen";
      steps[j].n.forEach(function (n) { n.classList.add(cls); });
      steps[j].e.forEach(function (e) { onEdge(e, cls); });
    }
  }
  // The three speeds are 0.5×, 1× and 2× of 900 ms a step.
  var last = steps.length - 1, MS = [1800, 900, 450], ctl = {};
  function stepText(k) {
    return steps[k].n.map(name).join(", ");
  }
  // Light step `k` and say which one it is; -1 is the start: nothing lit.
  function stepSay(k) { return say.step.replace("{k}", k + 1).replace("{m}", steps.length).replace("{t}", stepText(k)); }
  function go(k) {
    level = k;
    if (k < 0) { clear(); } else {
      show(k);
      setHint(stepSay(k));
    }
    words();
  }
  function stop() { clearTimeout(timer); timer = 0; playing = false; words(); }
  function tick() {
    timer = 0;
    if (!playing) return;
    if (level >= last) level = -1;
    go(level + 1);
    if (level >= last && !loop) { stop(); return; }
    // After the last step a loop waits a little longer, then starts again.
    timer = setTimeout(tick, level >= last ? MS[speed] * 2 : MS[speed]);
  }
  function play() {
    pin = null;
    if (playing) { stop(); return; }
    if (level >= last) level = -1;
    playing = true; words();
    tick();
  }
  function stepBy(d) {
    pin = null; stop();
    var k = level + d;
    go(k < -1 ? last : k > last ? -1 : k);
  }
  function reset() { pin = null; hov = null; stop(); go(-1); refresh(); }
  // Jump straight to step `k` (-1 is the start), from the slider.
  function jumpTo(k) {
    k = Math.max(-1, Math.min(last, k));
    if (k === level && !playing) return;
    pin = null; stop(); go(k); refresh();
  }
  function clearAll() { stop(); level = -1; pin = null; hov = null; clear(); refresh(); words(); }
  // Under reduced motion the main button steps by hand; nothing runs by itself.
  function main() { if (reduce) stepBy(1); else play(); }

  // The control bar: buttons drawn as SVG groups (an icon, and words where there is room), so a copied diagram keeps
  // them. Four groups with a thin line between them: playback (the main button first, filled and wider), the step
  // slider with its "step n of m" readout, the view toggles, and clear. Each control works with Tab, Enter and Space
  // and with the mouse, has a name in the page's language, a tooltip on hover and on focus that names its key, and
  // aria-keyshortcuts; the toggles say their state with aria-pressed.
  var ICON = {
    play: "M0,0l10,6l-10,6z", pause: "M0,0h3.5v12h-3.5zM6.5,0h3.5v12h-3.5z", next: "M7.5,0h2.5v12h-2.5zM0,0l7,6l-7,6z",
    back: "M0,0h2.5v12h-2.5zM10,0v12l-7,-6z", replay: "M2,7a4,4 0 1 0 1.2,-3.2M1,0.5v4h4", loop: "M1,6v-1a3,3 0 0 1 3,-3h6M8,0l2.5,2l-2.5,2M11,7v1a3,3 0 0 1 -3,3h-6M4,13l-2.5,-2l2.5,-2",
    flow: "M0,6h2M3.5,6h2M7,6h4.5M8.5,3l3,3l-3,3", clear: "M1,1l10,10M11,1l-10,10", reset: "M1,6a5,5 0 1 0 1.5,-3.5M1,0v4h4"
  };
  var STROKED = { replay: 1, loop: 1, flow: 1, clear: 1, reset: 1 };
  // The key each control answers to: as the tooltip writes it, and as aria-keyshortcuts names it.
  var KEYS = { main: [say.space, "Space"], back: ["←", "ArrowLeft"], next: ["→", "ArrowRight"], reset: ["Home", "Home"], clear: ["Esc", "Escape"], jump: ["← → Home End", ""] };
  var GROUPS = [["main", "back", "next", "reset"], ["jump", "count"], ["loop", "speed", "flow"], ["clear"]];
  function widest(list) { return list.reduce(function (a, s) { return Math.max(a, Math.ceil(measure(s))); }, 0); }
  // `name` is the accessible name. `o.label`: 0 an icon only, 1 words too where the row has room, 2 always words (no
  // icon); `o.widest` lists every text the button may show (the longest sets its width); `o.toggle` adds aria-pressed.
  function add(id, icon, name, fn, o) {
    o = o || {};
    var g = mk("g", { "class": "atlas-btn" + (id === "main" ? " atlas-main" : ""), role: "button", tabindex: "0", "aria-label": name, "data-ctl": id }, bar);
    if (o.toggle) g.setAttribute("aria-pressed", "false");
    if (KEYS[id]) g.setAttribute("aria-keyshortcuts", KEYS[id][1]);
    g.__r = mk("rect", { height: String(bh), rx: String(bh / 2) }, g);
    g.__ic = icon ? mk("path", { "class": STROKED[icon] ? "s" : "f", d: ICON[icon] }, g) : null;
    g.__t = mk("text", { y: String(Math.round(bh / 2 + fs * 0.35)), "font-size": String(fs) }, g);
    g.__t.textContent = name;
    g.__icon = icon; g.__label = o.label || 0; g.__tw = widest(o.widest || [name]);
    g.addEventListener("click", function (ev) { ev.stopPropagation(); fn(); });
    g.addEventListener("keydown", function (ev) {
      if (ev.key === "Enter" || ev.key === " ") { ev.preventDefault(); ev.stopPropagation(); fn(); }
    });
    hover(g);
    ctl[id] = g;
  }
  // Size button `g` as an icon or with its words (`words`: 2 on every button that has them, 1 on the main one only,
  // 0 on none); returns its width.
  function fit(g, words) {
    var pad = Math.round(bh * 0.42), iw = Math.round(bh * 0.5);
    var wide = g.__label === 2 || (g.__label === 1 && (words === 2 || (words === 1 && g.__main)));
    var tx = g.__ic ? pad + iw + Math.round(fs * 0.5) : pad;
    var w = wide ? Math.max(bh, tx + g.__tw + pad) : g.__main ? Math.round(bh * 1.6) : bh;
    if (g.__ic) g.__ic.setAttribute("transform", "translate(" + (wide ? pad : Math.round((w - iw) / 2)) + "," + Math.round((bh - iw) / 2) + ") scale(" + iw / 12 + ")");
    g.__t.setAttribute("x", String(tx));
    if (wide) g.__t.removeAttribute("display"); else g.__t.setAttribute("display", "none");
    g.__r.setAttribute("width", String(w));
    g.__w = w;
    return w;
  }
  function hover(g) {
    g.addEventListener("pointerenter", function () { showTip(g); });
    g.addEventListener("pointerleave", hideTip);
    g.addEventListener("focus", function () { showTip(g); });
    g.addEventListener("blur", hideTip);
  }
  function tipText(id) {
    var g = ctl[id], n = g.getAttribute("aria-label"), k = KEYS[id];
    if (g.hasAttribute("aria-pressed")) n += ": " + (g.getAttribute("aria-pressed") === "true" ? say.on : say.off);
    if (id === "speed") n += " · " + say.change;
    return k ? n + " (" + k[0] + ")" : n;
  }
  // The tooltip: above the control, inside the picture's width, gone on leave, blur and Esc.
  function showTip(g) {
    if (!tip) return;
    var s = tipText(g.getAttribute("data-ctl")), h = Math.round(fs * 1.9), w = Math.ceil(measure(s)) + fs;
    var x = Math.max(vbs[0] + 2, Math.min(vbs[0] + 12 + g.__x + g.__w / 2 - w / 2, vbs[0] + vbs[2] - w - 2));
    tip.__for = g;
    tip.firstChild.setAttribute("width", String(w));
    tip.firstChild.setAttribute("height", String(h));
    tip.lastChild.textContent = s;
    tip.lastChild.setAttribute("y", String(Math.round(h / 2 + fs * 0.35)));
    tip.setAttribute("transform", "translate(" + Math.round(x) + "," + Math.max(vbs[1], y0 + g.__y - h - 6) + ")");
    tip.removeAttribute("display");
  }
  function hideTip() { if (tip) { tip.setAttribute("display", "none"); tip.__for = null; } }
  // Jump to a step: a slider (role "slider"), a dot per position, 0 the start and 1..m the steps. The arrows, Home,
  // End, Page Up and Page Down move it, Space plays or pauses; a click or a drag on it scrubs.
  function slider(w) {
    var n = steps.length, x0 = bh / 2, x1 = w - bh / 2, y = String(bh / 2);
    var g = mk("g", { "class": "atlas-btn atlas-jump", role: "slider", tabindex: "0", "aria-label": say.jump, "aria-valuemin": "0", "aria-valuemax": String(n), "data-ctl": "jump" }, bar);
    mk("rect", { width: String(w), height: String(bh), rx: String(bh / 2) }, g);
    mk("path", { "class": "s", d: "M" + x0 + "," + y + "H" + x1 }, g);
    var pos = function (k) { return String(Math.round(x0 + (x1 - x0) * (k + 1) / n)); };
    for (var k = -1; k < n; k++) mk("circle", { "class": "atlas-tick", cx: pos(k), cy: y, r: String(Math.max(1.5, fs * 0.15)) }, g);
    g.__th = mk("circle", { "class": "atlas-thumb", cy: y, r: String(Math.round(bh * 0.3)) }, g);
    g.__pos = pos; g.__fixed = w; g.__w = w;
    var drag = false;
    function at(ev) {
      var m = g.getScreenCTM && g.getScreenCTM();
      if (!m) return;
      var p = svg.createSVGPoint();
      p.x = ev.clientX; p.y = ev.clientY;
      jumpTo(Math.round((p.matrixTransform(m.inverse()).x - x0) / (x1 - x0) * n) - 1);
    }
    g.addEventListener("pointerdown", function (ev) { drag = true; try { g.setPointerCapture(ev.pointerId); } catch (e) { drag = true; } at(ev); });
    g.addEventListener("pointermove", function (ev) { if (drag) at(ev); });
    g.addEventListener("pointerup", function () { drag = false; });
    g.addEventListener("pointercancel", function () { drag = false; });
    g.addEventListener("click", function (ev) { ev.stopPropagation(); });
    g.addEventListener("keydown", function (ev) {
      if (ev.key === " ") { ev.preventDefault(); ev.stopPropagation(); main(); return; }
      var d = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1, PageUp: 3, PageDown: -3 }[ev.key];
      var to = ev.key === "Home" ? -1 : ev.key === "End" ? last : d ? level + d : null;
      if (to === null) return;
      ev.preventDefault(); ev.stopPropagation(); jumpTo(to);
    });
    hover(g);
    ctl.jump = g;
  }
  function relabel(id, icon, name, show) {
    var g = ctl[id];
    if (g.__t.textContent !== show) g.__t.textContent = show;
    g.setAttribute("aria-label", name);
    if (icon && g.__icon !== icon) { g.__icon = icon; g.__ic.setAttribute("d", ICON[icon]); g.__ic.setAttribute("class", STROKED[icon] ? "s" : "f"); }
  }
  function count(k) { return say.count.replace("{k}", k).replace("{m}", steps.length); }
  function words() {
    if (!bar || !open) return;
    // The main button changes its name and icon (play, pause, replay); it has no aria-pressed, as the name says it.
    var key = reduce ? "next" : playing ? "pause" : level >= last && level >= 0 ? "replay" : "play";
    relabel("main", key, say[key], say[key]);
    ctl.loop.setAttribute("aria-pressed", loop ? "true" : "false");
    ctl.flow.setAttribute("aria-pressed", moving ? "true" : "false");
    relabel("speed", null, say.speed + " " + say.rates[speed], say.rates[speed]);
    svg.classList.toggle("atlas-go", moving);
    ctl.back.classList.toggle("atlas-off", level < 0);
    ctl.reset.classList.toggle("atlas-off", level < 0 && !playing);
    var j = ctl.jump;
    j.__th.setAttribute("cx", j.__pos(level));
    j.setAttribute("aria-valuenow", String(level + 1));
    j.setAttribute("aria-valuetext", level < 0 ? say.start : stepSay(level));
    ctl.count.__t.textContent = count(level + 1);
    if (tip && tip.__for) showTip(tip.__for);
  }
  // Until the reader asks for them, the controls are one button. It opens the bar, starts, and keeps the focus.
  function expand() { open = true; build(); main(); ctl.main.focus(); }
  function controls() {
    add("main", "play", say.play, open ? main : expand, { label: 1, widest: open ? [say.play, say.pause, say.replay, say.next] : [say.play] });
    // Its words are semibold: a tenth more room than the ruler measures.
    ctl.main.__main = 1; ctl.main.__tw = Math.ceil(ctl.main.__tw * 1.1);
    if (!open) { ctl.main.setAttribute("aria-expanded", "false"); return; }
    add("back", "back", say.back, function () { stepBy(-1); });
    if (!reduce) add("next", "next", say.next, function () { stepBy(1); });
    add("reset", "reset", say.reset, reset);
    // The slider takes up to a width that grows with the number of steps; the readout beside it is as wide as its
    // longest text.
    var cw = widest([count(steps.length)]), gap = Math.round(fs * 0.45);
    var want = Math.round(Math.min(fs * 14, Math.max(fs * 6, steps.length * fs * 1.2)) + bh);
    slider(Math.max(bh * 3, Math.min(want, room - cw - gap)));
    var c = mk("g", { "class": "atlas-count", "aria-hidden": "true", "data-ctl": "count" }, bar);
    c.__t = mk("text", { y: String(Math.round(bh / 2 + fs * 0.35)), "font-size": String(fs) }, c);
    c.__fixed = cw; c.__w = cw;
    ctl.count = c;
    add("loop", "loop", say.loop, reduce ? function () { return; } : function () { loop = !loop; save("loop", loop ? 1 : 0); words(); }, { toggle: 1, label: 1 });
    if (reduce) ctl.loop.setAttribute("aria-disabled", "true");
    add("speed", null, say.speed, function () { speed = (speed + 1) % 3; save("speed", speed); words(); }, { label: 2, widest: say.rates });
    add("flow", "flow", say.flow, function () { moving = !moving; words(); }, { toggle: 1, label: 1 });
    add("clear", "clear", say.clear, clearAll);
  }
  // Place the groups in rows as wide as the picture, a new row when a group does not fit; `apply` moves the controls
  // and draws the lines between groups. Returns the rows and their height.
  function layout(words, apply) {
    var gap = Math.round(fs * 0.45), split = Math.round(fs * 1.4), rg = Math.round(fs * 0.6), x = 0, row = 0, seps = [];
    GROUPS.forEach(function (ids) {
      ids = ids.filter(function (i) { return ctl[i]; });
      if (!ids.length) return;
      var ws = ids.map(function (i) { return ctl[i].__fixed || fit(ctl[i], words); });
      var gw = ws.reduce(function (a, b) { return a + b; }, 0) + gap * (ws.length - 1);
      if (x > 0 && x + split + gw > room) { row++; x = 0; } else if (x > 0) { seps.push([x + split / 2, row]); x += split; }
      ids.forEach(function (i, k) {
        var g = ctl[i];
        if (apply) { g.__x = x; g.__y = row * (bh + rg); g.setAttribute("transform", "translate(" + x + "," + g.__y + ")"); }
        x += ws[k] + gap;
      });
      x -= gap;
    });
    if (apply) {
      seps.forEach(function (s) { mk("path", { "class": "atlas-sep", d: "M" + s[0] + "," + (s[1] * (bh + rg) + Math.round(bh * 0.2)) + "v" + Math.round(bh * 0.6) }, bar); });
    }
    return { rows: row + 1, h: (row + 1) * bh + row * rg };
  }
  // Draw the bar, the hint and the tooltip for the width the picture has now (again when that width changes a lot).
  function build() {
    [bar, hint, tip, ruler].forEach(function (e) { if (e && e.parentNode) e.parentNode.removeChild(e); });
    vbs = base.vb.slice();
    if (base.h === null) svg.removeAttribute("height"); else svg.setAttribute("height", base.h);
    svg.setAttribute("viewBox", vbs.join(" "));
    paint();
    fs = built = sizeFor(); bh = Math.round(fs * 2.3); room = vbs[2] - 24; ctl = {}; hint = null;
    y0 = vbs[1] + vbs[3] + 4;
    ruler = mk("text", { "font-size": String(fs), visibility: "hidden", "aria-hidden": "true" }, svg);
    bar = mk("g", { "class": "atlas-bar", role: "group", "aria-label": say.bar, transform: "translate(" + (vbs[0] + 12) + "," + y0 + ")" }, svg);
    // In the bar, the arrows step, Home goes to the start and End to the last step (the slider handles its own keys).
    bar.addEventListener("keydown", function (ev) {
      if (!open || ev.ctrlKey || ev.altKey || ev.metaKey) return;
      var f = { ArrowLeft: function () { stepBy(-1); }, ArrowRight: function () { stepBy(1); }, Home: reset, End: function () { jumpTo(last); } }[ev.key];
      if (!f) return;
      ev.preventDefault(); ev.stopPropagation(); f();
    });
    controls();
    // Words on the buttons as far as they cost no extra row: on all of them, else on the main one, else icons only.
    var least = layout(0, false).rows, wide = [2, 1, 0].filter(function (k) { return layout(k, false).rows <= least; })[0];
    var res = layout(wide, true), lh = Math.round(fs * 1.35);
    // Room for two lines of hint; setHint grows it when a text needs more.
    grow(4 + res.h + Math.round(fs * 2) + lh);
    lines = 2;
    hint = mk("text", { "class": "atlas-hint", x: String(vbs[0] + 12), y: String(y0 + res.h + Math.round(fs * 1.3)), "font-size": String(fs), "aria-live": "polite" }, svg);
    tip = mk("g", { "class": "atlas-tip", "aria-hidden": "true", display: "none" }, svg);
    mk("rect", { rx: String(Math.round(fs * 0.4)) }, tip);
    mk("text", { x: String(Math.round(fs / 2)), "font-size": String(fs) }, tip);
    words();
    var s = said;
    said = null;
    setHint(s);
  }
  if (base) {
    build();
    // A picture hidden at load (a closed tab, the other language) or resized to a phone gets its bar drawn again.
    if (window.ResizeObserver) new ResizeObserver(function () { if (Math.abs(sizeFor() - built) > 1) build(); }).observe(svg);
  }

  // Keyboard: Enter or Space pins the focused box, Escape lets go; the arrows walk the graph (right along an arrow,
  // left against it, up and down through the boxes in reading order) and carry the pin with them.
  function walk(from, key) {
    var id = nid(from), i = nodes.indexOf(from);
    if (key === "ArrowUp" || key === "ArrowDown") return nodes[i + (key === "ArrowDown" ? 1 : -1)] || null;
    var out = key === "ArrowRight";
    if (!out && key !== "ArrowLeft") return null;
    var hit = edges.filter(function (e) { return (out ? efrom(e) : eto(e)) === id && byId[out ? eto(e) : efrom(e)]; })[0];
    return hit ? byId[out ? eto(hit) : efrom(hit)] : null;
  }
  svg.addEventListener("keydown", function (ev) {
    var el = ev.target && ev.target.classList && ev.target.classList.contains("atlas-node") ? ev.target : null;
    if (ev.key === "Escape") { hideTip(); clearAll(); return; }
    if (!el) return;
    if (ev.key === "Enter" || ev.key === " ") { ev.preventDefault(); toggle(el); return; }
    if (ev.key.indexOf("Arrow") === 0) {
      var next = walk(el, ev.key);
      if (next) { ev.preventDefault(); if (pin) pin = next; next.focus(); refresh(); }
    }
  });
});

;
/* A site's share button (the system's share sheet, else copy the address) and copy-on-click of heading links. */
(function () {
  var button = document.getElementById('shareBtn');
  var status = document.getElementById('shareStatus');
  function copy(address) {
    if (!navigator.clipboard) return;
    navigator.clipboard.writeText(address).then(function () {
      if (!button || !status) return;
      status.textContent = button.getAttribute('data-copied');
      setTimeout(function () { status.textContent = ''; }, 2000);
    }, function () {});
  }
  if (button && (navigator.share || navigator.clipboard)) {
    button.hidden = false;
    button.addEventListener('click', function () {
      if (navigator.share) navigator.share({ title: document.title, url: location.href }).catch(function () {});
      else copy(location.href);
    });
  }
  document.addEventListener('click', function (e) {
    var link = e.target.closest && e.target.closest('a.anchor');
    if (link) copy(link.href);
  });
})();
