// The site used to load CUI's WebAssembly scenes here. Ryuko has none: every
// demo on the site is a PNG drawn by the gallery binary, so thumbnails are
// static and this only keeps the import in app.js resolvable.

export function loadModule() {
  return Promise.reject(new Error('no WebAssembly scenes: this site uses screenshots'));
}
