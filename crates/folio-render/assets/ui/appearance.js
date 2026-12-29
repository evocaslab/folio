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
