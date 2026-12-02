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

const CAT = () => window.RYUKO_CATALOG;

const shot = (name, dark) => `images/components/${name}${dark ? '-dark' : ''}.png`;

export class Preview {
  constructor(opts) {
    this.opts = opts;
    this.name = opts.content;
    // `undefined` means "follow the page", which is what app.js passes when
    // there is no light/dark pair on screen
    this.dark = opts.dark === undefined ? settings.dark : !!opts.dark;
    this.el = document.createElement('div');
    this.el.className = 'shot';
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
    this._box = { w: opts.width || 0, h: opts.height || 0 };
  }

  async start() {
    try { await this.img.decode(); } catch (e) { /* a missing image keeps its alt box */ }
    this.natural = { w: this.img.naturalWidth || 640, h: this.img.naturalHeight || 360 };
    this.w = this._box.w || this.natural.w;
    this.h = this._box.h || this.natural.h;
    this.apply();
  }

  apply() {
    this.img.style.width = this._width ? `${this._width}px` : '';
    if (this._box.w && this._box.h) {
      this.img.style.width = `${this._box.w}px`;
      this.img.style.height = `${this._box.h}px`;
      this.img.style.objectFit = 'cover';
    }
  }

  setTheme(dark) {
    this.dark = !!dark;
    this.img.src = shot(this.name, this.dark);
  }

  setAccent() { /* the screenshots ship in the neutral accent */ }
  setWidth(w) { this._width = w || 0; this.apply(); }
  resize(w, h) { this._box = { w: Math.round(w), h: Math.round(h) }; this.apply(); }
  refit() {}
  rendererName() { return 'screenshot'; }
  hasKeyboard() { return false; }

  async snapshot() {
    const r = await fetch(this.img.src);
    return r.blob();
  }

  dispose() { this.el.remove(); }
}
