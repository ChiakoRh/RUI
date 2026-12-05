# Tools

Python 3 scripts, standard library only. Run them from anywhere; they find the
repository root themselves.

| Script | What it does |
|---|---|
| `screenshots.py` | Runs every example that writes a PNG, then checks the files in `assets/screenshots`. `--check` only checks. |
| `icons.py` | Regenerates `ryuko/src/icons.rs` from CUI's `cui_icons.h`. `--check` fails if it is out of date. |
| `coverage.py` | Counts the `CUI_API` functions in `cui.h` against the ones `ryuko` reaches. `--missing` lists them. |
| `docs.py` | Builds `docs/reference.md` from the doc comments on public methods. `--check` fails if it is out of date. |
| `site.py` | Builds `web/catalog.json`, `web/site/catalog.js` and the images the SPA reads. |
| `check_site.py` | Fails when a demo has no light or dark screenshot, a catalog image was not copied, a guide is missing from the site, or a gallery demo has no `match` arm. |
| `build_web.py` | Builds `web/preview` for `wasm32` and copies the module to `web/site/wasm/ryuko-preview.wasm`, where the live previews load it. |
| `check_shape_size.py` | Weighs release executables against a ceiling, so a blob cannot creep into the widget layer. |
| `build_fonts.py` | Subsets a TTF and packs it into a raw-DEFLATE C array in CUI's font format. |
| `gen_emoji.py` | Builds CUI's emoji table from Unicode's `emoji-test.txt`. |
| `gen_bidi.py` | Builds the bidi class, bracket and mirroring tables from an extracted UCD directory. |
| `gen_joining.py` | Builds the joining, composition and combining tables, downloading the UCD unless local files are given. |

```sh
python tools/screenshots.py
python tools/icons.py --check
python tools/coverage.py --missing
python tools/docs.py
python tools/site.py
python tools/check_site.py --rebuild
python tools/build_web.py
python tools/check_shape_size.py target/release/hello.exe
python tools/build_fonts.py --font web/site/fonts/OpenMono-Regular.ttf --name openmono --out font.c
```

The `--check` flags are what a CI job would run: they change nothing and fail
when a generated file or a screenshot is stale.

The font, emoji, bidi and joining generators write headers in the format the
vendored CUI compiles against. They are only needed when `ryuko-sys/upstream/cui`
moves to a new Unicode or font version; a normal build reads the committed files
and needs none of them.
