# Web

A static landing page for Ryuko, in the same visual language as CUI.

```
web/
  index.html     the page
  site.css       layout only; colour, type and motion come from cui/
  cui/           tokens.css, components.css and the Geist fonts
```

Serve the repository root, not this folder, because the page uses the screenshots
in `../assets`:

```sh
python -m http.server 8123
# open http://127.0.0.1:8123/web/
```

There is no WebAssembly demo yet. CUI builds for `wasm32`, but the Rust side would
need a `wasm32` target and a canvas backend, and neither exists. The page shows
real frames from the example binaries instead.
