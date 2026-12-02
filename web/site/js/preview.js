// Preview: the stand-in for CUI's live canvas.
//
// The C library renders its own pixels in WebAssembly; Ryuko's API is Rust, so
// the site ships the same demos as PNGs, one light and one dark, drawn headless
// by `cargo run -p ryuko-examples --bin gallery`. This class keeps the small
// surface `app.js` expects, so the page around it (toolbar, tabs, resize grip,
// side-by-side themes) works unchanged.

export const settings = {
  renderer: 'gpu', speed: 1, reducedMotion: false, pixelRatio: 'auto',
  dark: false, accent: 0, accentTouched: false,
};

export function allLive() { return []; }

const shot = (name, dark) => `images/components/${name}${dark ? '-dark' : ''}.png`;

export class Preview {
  constructor(opts) {
    this.opts = opts;
    this.name = opts.content;
    // `undefined` means "follow the page", which is what app.js passes when
    // there is no light/dark pair on screen
    this.dark = opts.dark === undefined ? settings.dark : !!opts.dark;
    // the same wrapper CUI gives its canvas, so the stage and pair layouts apply
    this.el = document.createElement('div');
    this.el.className = 'canvas-wrap shot';
    this.img = document.createElement('img');
    this.img.alt = '';
    this.img.decoding = 'async';
    this.img.src = shot(this.name, this.dark);
    this.el.append(this.img);
    this.w = 0;
    this.h = 0;
    this.fit = 1;
    this.animating = false;
    this.natural = { w: 0, h: 0 };
    this._width = opts.width || 0;
    this._ro = null;
  }

  async start() {
    try { await this.img.decode(); } catch (e) { /* a missing image keeps its box */ }
    this.natural = { w: this.img.naturalWidth || 1280, h: this.img.naturalHeight || 720 };
    this.layout();
    // a tile changes width with the grid, and the picture has to follow
    if (typeof ResizeObserver === 'function') {
      this._ro = new ResizeObserver(() => this.layout());
      this._ro.observe(this.el.parentElement || this.el);
    }
  }

  // The PNG is drawn at twice the logical size. Fit it inside the stage the way
  // CUI fits its canvas: by the tighter of width and height, with the scene's
  // own padding, so a bento tile shows the whole widget rather than a crop.
  layout() {
    const host = this.el.parentElement;
    if (!host) return;
    const dpr = Math.max(1, Math.min(2, window.devicePixelRatio || 1));
    const nw = this.natural.w / dpr, nh = this.natural.h / dpr;
    // the stage already carries its own padding; measure inside it rather than
    // adding the inset app.js asks for on top of it
    const cs = getComputedStyle(host);
    const padX = (parseFloat(cs.paddingLeft) || 0) + (parseFloat(cs.paddingRight) || 0);
    const padY = (parseFloat(cs.paddingTop) || 0) + (parseFloat(cs.paddingBottom) || 0);
    const availW = Math.max(80, (host.clientWidth || nw) - padX);
    const availH = host.clientHeight ? Math.max(80, host.clientHeight - padY) : 0;
    this.fit = Math.min(1, availW / nw, availH ? availH / nh : 1);
    const w = this._width || Math.round(nw * this.fit);
    this.w = w;
    this.h = Math.round(nh * this.fit);
    this.el.style.width = `${w}px`;
    this.img.style.width = '100%';
    this.img.style.height = 'auto';
    this.img.style.display = 'block';
  }

  setTheme(dark) {
    this.dark = !!dark;
    this.img.src = shot(this.name, this.dark);
  }

  setAccent() { /* the screenshots ship in the neutral accent */ }
  setWidth(w) { this._width = w || 0; this.layout(); }
  resize(w) { this.setWidth(Math.round(w)); }
  refit() { this.layout(); }
  rendererName() { return 'screenshot'; }
  hasKeyboard() { return false; }

  async snapshot() {
    const r = await fetch(this.img.src);
    return r.blob();
  }

  dispose() { this._ro?.disconnect(); this.el.remove(); }
}
