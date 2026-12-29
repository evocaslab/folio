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
 var TABS=["start","use","agents"];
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
