// Preview: a live Ryuko canvas when the WebAssembly module has a scene for the
// component, and the gallery PNG otherwise.
//
// The C library behind Ryuko renders its own pixels in WebAssembly; this class
// keeps the small surface `app.js` expects (theme, accent, width, fit, stats)
// and forwards pointer and keyboard input to the running instance.

// Keep the runtime module in step with the version query `app.js` was loaded
// with, so only one copy of its module-level state exists.
const V = new URL(import.meta.url).search;
const { loadModule } = await import(`./runtime.js${V}`);

export const settings = {
  renderer: 'gpu', speed: 1, reducedMotion: false, pixelRatio: 'auto',
  dark: false, accent: 0, accentTouched: false,
};

const live = new Set();
export function allLive() { return [...live]; }

const shot = (name, dark) => `images/components/${name}${dark ? '-dark' : ''}.png`;

// cui_key values (include/cui/cui.h)
const MODKEYS = new Set(['Shift', 'Control', 'Alt', 'Meta']);
const KEYS = {
  Tab: 1, Enter: 2, NumpadEnter: 2, Escape: 3, Backspace: 4, Delete: 5, Space: 6,
  ArrowLeft: 7, ArrowRight: 8, ArrowUp: 9, ArrowDown: 10, Home: 11, End: 12, PageUp: 13,
  PageDown: 14, Minus: 51, Equal: 52, Comma: 53, Period: 54, Slash: 55,
  BracketLeft: 68, BracketRight: 69, Semicolon: 70, Quote: 71, Backslash: 72, Backquote: 73,
};
for (let i = 0; i < 26; i++) KEYS['Key' + String.fromCharCode(65 + i)] = 15 + i;
for (let i = 0; i < 10; i++) { KEYS['Digit' + i] = 41 + i; KEYS['Numpad' + i] = 41 + i; }
for (let i = 1; i <= 12; i++) KEYS['F' + i] = 55 + i;
const CURSORS = ['default', 'pointer', 'text', 'ew-resize', 'ns-resize', 'move', 'not-allowed'];
const PASS = new Set(['F5', 'F11', 'F12']);
const PASS_CTRL = new Set(['KeyR', 'KeyT', 'KeyW', 'KeyL', 'Tab', 'PageUp', 'PageDown']);

let modulePromise = null;

export class Preview {
  constructor(opts) {
    this.opts = opts;
    this.name = opts.content;
    this.dark = opts.dark === undefined ? settings.dark : !!opts.dark;
    this.el = document.createElement('div');
    this.el.className = 'canvas-wrap live';
    this.w = 0;
    this.h = 0;
    this.fit = 1;
    this.animating = false;
    this.natural = { w: 720, h: 420 };
    this.cropH = 0;
    this.stats = { build: 0, paint: 0, tris: 0 };
    this.inst = 0;
    this.content = null;
    this.mod = null;
    this._width = opts.width || 0;
    this._height = opts.height || 0;
    this._ro = null;
    this._raf = 0;
    this._dirty = true;
    this._last = 0;
    this._focused = false;
    this._canvas = null;
    this._ctx2d = null;
    this._img = null;
  }

  async start() {
    try {
      modulePromise ||= loadModule('wasm/ryuko-preview.wasm');
      const mod = await modulePromise;
      const content = mod.find(this.name);
      if (!content) return this._startShot();
      this.mod = mod;
      this.content = content;
      this.natural = { w: content.width, h: content.height };
      this._makeCanvas();
      this._layout();
      this._create();
      this._crop();
      this._layout();
      live.add(this);
      this._listen();
      this._tick(performance.now());
    } catch (e) {
      console.info(`preview ${this.name}: using the screenshot`, e);
      this._startShot();
    }
  }

  _makeCanvas() {
    const c = document.createElement('canvas');
    c.setAttribute('role', 'img');
    c.setAttribute('aria-label', `${this.opts.title || this.name} live preview`);
    this._canvas = c;
    this._ctx2d = c.getContext('2d', { alpha: false });
    this.el.tabIndex = 0;
    this.el.append(c);
  }

  _create() {
    const x = this.mod.exports;
    const scale = this._scale();
    // opts.accent pins one scene to one accent (the accents page); otherwise the
    // scene's own accent wins, and finally the accent picked in the top bar.
    const accent = this.opts.accent ?? (this.content.accent >= 0 ? this.content.accent : settings.accent);
    this.inst = x.inst_new(this.content.index, this.w, this.h, scale, this.dark ? 1 : 0, accent, 0);
    if (this.opts.onStats) this._readStats();
  }

  async _startShot() {
    this.el.classList.remove('live');
    this.el.classList.add('shot');
    const img = document.createElement('img');
    img.alt = '';
    img.decoding = 'async';
    img.src = shot(this.name, this.dark);
    this._img = img;
    this.el.append(img);
    try { await img.decode(); } catch (e) { /* a missing image keeps its box */ }
    this.natural = { w: img.naturalWidth || 1280, h: img.naturalHeight || 720 };
    this._layout();
    if (typeof ResizeObserver === 'function') {
      this._ro = new ResizeObserver(() => this._layout());
      this._ro.observe(this.el.parentElement || this.el);
    }
  }

  _scale() {
    const dpr = Math.max(1, Math.min(2, window.devicePixelRatio || 1));
    return dpr * this.fit;
  }

  _layout() {
    const host = this.el.parentElement;
    if (!host) return;
    const dpr = Math.max(1, Math.min(2, window.devicePixelRatio || 1));
    // PNGs are stored at twice the logical size; wasm scenes are already in points.
    const nw = this.content ? this.content.width : this.natural.w / dpr;
    const nh = this.content ? (this.cropH || this.natural.h) : this.natural.h / dpr;
    const cs = getComputedStyle(host);
    const padX = (parseFloat(cs.paddingLeft) || 0) + (parseFloat(cs.paddingRight) || 0);
    const padY = (parseFloat(cs.paddingTop) || 0) + (parseFloat(cs.paddingBottom) || 0);
    const availW = Math.max(80, (host.clientWidth || nw) - padX);
    const availH = host.clientHeight ? Math.max(80, host.clientHeight - padY) : 0;
    // A live scene is laid out at the width it is given, like CUI's own site,
    // so it fills the stage instead of floating in it at its natural width.
    // A scene narrower than its natural width is scaled down, not clipped: the
    // phone and tablet buttons then show the whole component, not a cut slice.
    const target = this._width || (this.content ? Math.max(nw, Math.round(availW)) : nw);
    let min = 0;
    if (this.inst) min = this.mod.exports.inst_min_width(this.inst);
    const floor = this._width && this._width < nw ? nw : 0;
    const wantW = this.content ? Math.max(target, min, floor) : nw;
    const fitH = this.opts.fill && availH ? availH / nh : 1;
    this.fit = Math.max(0.2, this._width ? target / wantW : Math.min(1, availW / wantW, fitH));
    this.w = this.content ? wantW : Math.round(nw * this.fit);
    this.h = this._height || (this.content ? this.cropH || this.content.height : Math.round(nh * this.fit));
    const cssW = Math.round(this.w * this.fit);
    const cssH = Math.round(this.h * this.fit);
    this.el.style.width = `${cssW}px`;
    if (this._img) {
      this._img.style.width = '100%';
      this._img.style.height = 'auto';
      this._img.style.display = 'block';
    }
    if (this.inst) {
      this.mod.exports.inst_resize(this.inst, this.w, this.h, this._scale());
      this.el.style.height = `${cssH}px`;
      this._dirty = true;
    }
  }

  // The gallery draws every demo in a tall box and trims the empty part. Do the
  // same here: run a few frames, find the last inked row, and resize the
  // instance so the preview has the demo's real height instead of 620 points.
  _crop() {
    const x = this.mod.exports;
    for (let k = 0; k < 3; k++) x.inst_frame(this.inst, 1 / 60, 1);
    const { w, h, data } = this.mod.pixels(this.inst);
    if (!w || !h) return false;
    const bg = [data[0], data[1], data[2]];
    let last = 0;
    for (let y = 0; y < h; y++) {
      const row = y * w * 4;
      for (let k = 0; k < w * 4; k += 4) {
        const d = Math.abs(data[row + k] - bg[0]) + Math.abs(data[row + k + 1] - bg[1])
          + Math.abs(data[row + k + 2] - bg[2]);
        if (d > 24) { last = y; break; }
      }
    }
    const scale = this._scale();
    const points = Math.ceil((last + 1 + 12 * scale) / scale);
    this.cropH = Math.max(60, points);
    this.natural = { w: this.content.width, h: this.cropH };
    this.h = this.cropH;
  }

  _readStats() {
    const x = this.mod.exports;
    this.stats = {
      build: x.inst_build_ms(this.inst),
      paint: x.inst_paint_ms(this.inst),
      tris: x.inst_triangles(this.inst),
    };
    this.animating = x.inst_needs_redraw(this.inst) !== 0;
  }

  _blit() {
    if (!this._canvas || !this.inst) return;
    const { w, h, data } = this.mod.pixels(this.inst);
    if (!w || !h) return;
    if (this._canvas.width !== w || this._canvas.height !== h) {
      this._canvas.width = w;
      this._canvas.height = h;
    }
    this._ctx2d.putImageData(new ImageData(data, w, h), 0, 0);
    this._canvas.style.width = '100%';
    this._canvas.style.height = '100%';
    this._canvas.style.display = 'block';
  }

  _tick = (t) => {
    if (!this.inst) return;
    const x = this.mod.exports;
    const dt = this._last ? Math.min(0.05, (t - this._last) / 1000) * (settings.speed || 1) : 1 / 60;
    this._last = t;
    if (this._dirty || x.inst_needs_redraw(this.inst)) {
      x.inst_frame(this.inst, dt, 1);
      this._blit();
      this._readStats();
      this._dirty = false;
      if (this.opts.onStats) this.opts.onStats(this);
    }
    this._raf = requestAnimationFrame(this._tick);
  };

  _listen() {
    const el = this.el;
    const local = (e) => {
      const r = this._canvas.getBoundingClientRect();
      return {
        x: (e.clientX - r.left) * (this.w / Math.max(1, r.width)),
        y: (e.clientY - r.top) * (this.h / Math.max(1, r.height)),
      };
    };
    const modsOf = (e) => (e.shiftKey ? 1 : 0) | (e.ctrlKey ? 2 : 0) | (e.altKey ? 4 : 0) | (e.metaKey ? 8 : 0);
    el.addEventListener('pointermove', (e) => {
      const p = local(e);
      this.mod.exports.inst_mouse_move(this.inst, p.x, p.y);
      const c = this.mod.exports.inst_cursor(this.inst);
      this._canvas.style.cursor = CURSORS[c] || 'default';
    });
    el.addEventListener('pointerdown', (e) => {
      el.focus({ preventScroll: true });
      const p = local(e);
      this.mod.exports.inst_mouse_move(this.inst, p.x, p.y);
      this.mod.exports.inst_mouse_button(this.inst, e.button, 1);
      el.setPointerCapture?.(e.pointerId);
      this._dirty = true;
    });
    el.addEventListener('pointerup', (e) => {
      this.mod.exports.inst_mouse_button(this.inst, e.button, 0);
      this._dirty = true;
    });
    el.addEventListener('pointerleave', () => {
      this.mod.exports.inst_mouse_leave(this.inst);
      this._dirty = true;
    });
    el.addEventListener('wheel', (e) => {
      e.preventDefault();
      this.mod.exports.inst_scroll(this.inst, e.deltaX / 40, -e.deltaY / 40);
      this._dirty = true;
    }, { passive: false });
    el.addEventListener('focus', () => {
      this._focused = true;
      this.mod.exports.inst_focus(this.inst, 1);
      this._dirty = true;
    });
    el.addEventListener('blur', () => {
      this._focused = false;
      this.mod.exports.inst_focus(this.inst, 0);
      this._dirty = true;
    });
    el.addEventListener('keydown', (e) => {
      if (!this._focused) return;
      if (PASS.has(e.code) || ((e.ctrlKey || e.metaKey) && PASS_CTRL.has(e.code))) return;
      const key = KEYS[e.code];
      if (key) {
        this.mod.exports.inst_key(this.inst, key, 1, modsOf(e));
        e.preventDefault();
      } else if (MODKEYS.has(e.key)) {
        this.mod.exports.inst_key(this.inst, 0, 1, modsOf(e));
      }
      if (e.key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey) {
        this.mod.text(this.inst, e.key);
        e.preventDefault();
      }
      this._dirty = true;
    });
    el.addEventListener('keyup', (e) => {
      if (!this._focused) return;
      const key = KEYS[e.code];
      if (key) this.mod.exports.inst_key(this.inst, key, 0, modsOf(e));
      else if (MODKEYS.has(e.key)) this.mod.exports.inst_key(this.inst, 0, 0, modsOf(e));
      this._dirty = true;
    });
  }

  setTheme(dark) {
    this.dark = !!dark;
    if (this.inst) {
      this.mod.exports.inst_set_theme(this.inst, this.dark ? 1 : 0);
      this._dirty = true;
    } else if (this._img) {
      this._img.src = shot(this.name, this.dark);
    }
  }

  setAccent(i) {
    if (this.opts.ownAccent) return;   // a pinned scene keeps its accent
    if (this.inst && i >= 0) {
      this.mod.exports.inst_set_accent(this.inst, i);
      this._dirty = true;
    }
  }

  setWidth(w) {
    this._width = w || 0;
    if (!this.inst) return this._layout();
    // A different width lays the scene out differently and changes its height,
    // so measure again instead of keeping the old crop.
    this.cropH = 0;
    this._layout();
    this._crop();
    this._layout();
  }
  resize(w) { this.setWidth(Math.round(w)); }
  refit() { this._layout(); }
  rendererName() { return this.inst ? 'wasm' : 'screenshot'; }
  hasKeyboard() { return !!this.inst; }

  async snapshot() {
    if (this._canvas) {
      return new Promise((resolve) => this._canvas.toBlob((b) => resolve(b), 'image/png'));
    }
    const r = await fetch(this._img.src);
    return r.blob();
  }

  dispose() {
    live.delete(this);
    cancelAnimationFrame(this._raf);
    if (this.inst) this.mod.exports.inst_free(this.inst);
    this.inst = 0;
    this._ro?.disconnect();
    this.el.remove();
  }
}
