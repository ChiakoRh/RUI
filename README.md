<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/ryuko-mark-dark.svg">
  <img src="assets/ryuko-mark-light.svg" width="64" height="64" alt="">
</picture>

# Ryuko

**A safe Rust API for CUI, an immediate-mode UI library written in C.**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/ryuko-kana-dark.svg">
  <img src="assets/ryuko-kana-light.svg" height="26" alt="リュウコ">
</picture>

[![crates.io](https://img.shields.io/crates/v/ryuko.svg?style=flat-square&labelColor=24292f&color=57606a)](https://crates.io/crates/ryuko)
[![License: MIT](https://img.shields.io/badge/license-MIT-57606a.svg?style=flat-square&labelColor=24292f&color=57606a)](LICENSE)

[Examples](#examples) ·
[What is wrapped](#what-is-wrapped) ·
[Getting started](docs/getting-started.md) ·
[Building](#building-and-testing) ·
[Limitations](#limitations)

<br>

<img src="assets/screenshots/ryuko-chrome.png" width="900" alt="A Ryuko window: a menu bar, a toolbar, document tabs, three metric cards, two progress rings, three meters, a dock and a status bar">

<sub>Drawn by Ryuko in a headless context: no window, no screenshot tool, no image editor.</sub>

<br><br>

</div>

Ryuko wraps [CUI](https://github.com/yappologistic/CUI) 1.5.0, a UI library in C99
that draws every component itself. The C engine is vendored and untouched; Ryuko
adds the Rust side: typed option builders, container closures that cannot be left
unbalanced, and an API that is safe by default.

- **Safe by default.** `unsafe` lives in `ryuko-sys` and at the FFI edge of `ryuko`.
  The public API has none, and no panic crosses the boundary.
- **The engine stays CUI's.** Same components, themes, renderers and platform
  backends. A bug is fixed upstream, then the vendored copy moves forward.
- **Options are builders.** Every `*_opts` struct in CUI has a Rust mirror with
  `Default`, so you name only what you change.
- **Headless by design.** A `Context` draws to memory, so tests and documentation
  images are real frames, not mockups.

## A small program

```rust
use ryuko::{App, AppDesc, BoxOpts, ButtonOpts, ButtonVariant};

fn main() {
    let mut app = App::new(AppDesc::new("Hello").size(420, 260));
    let mut clicks = 0;

    while app.frame(|ui| {
        ui.column(BoxOpts::new().pad(24.0).gap(12.0), |ui| {
            ui.heading("Hello, Ryuko", 1);
            ui.secondary("A native window, a few components and one dependency.");
            ui.text(&format!("Clicked {clicks} times"));
            if ui.button("Click me", ButtonOpts::new().variant(ButtonVariant::Primary)) {
                clicks += 1;
            }
        });
    }) {}
}
```

<table>
<tr>
<td width="45%" valign="middle"><img src="assets/screenshots/ryuko-snapshot.png" alt="The form widgets: checkboxes, radio buttons, switches, sliders, text fields, a select, badges, progress bars and a dialog"></td>
<td valign="middle">

**A component is a method call.** It draws itself, handles input and returns what
happened: `ui.button` returns `true` on the frame it is clicked.

**Your variables are the state.** The screen is described again every frame, so
there are no widgets to create, keep or update.

**Containers are closures.** A `Drop` guard ends the container, so a `return` or
a panic cannot leave CUI unbalanced.

</td>
</tr>
</table>

The same widgets render without a window:

```rust
use ryuko::{BoxOpts, Context};

let mut ctx = Context::headless(640, 480);
ctx.frame(1.0 / 60.0, |ui| {
    ui.column(BoxOpts::new().pad(20.0), |ui| ui.text("Rendered to memory"));
});
assert!(ctx.write_png("shot.png"));
```

## What it is, and what it is not

Ryuko is a wrapper, not a new toolkit. It does not reimplement layout, text or
painting, and it adds no second renderer. Everything CUI can do is one layer away,
and everything Ryuko exposes is the same component with a Rust signature.

It is not a stable API yet: the version is `0.3`, and option structs follow CUI's
own `*_opts` structs, so they move when the vendored version moves. It is not a
replacement for a
retained-mode toolkit such as GTK or Qt: CUI has no accessibility tree, and Ryuko
does not add one.

## Layout

```
ryuko-sys/            raw FFI, the native build (cc), bindgen at build time
  upstream/cui/     vendored CUI 1.5.0 at a86276d, never edited
ryuko/                the safe API: App, Context, Ui, option types, widgets
examples/           runnable demos; all but `hello` write a PNG
assets/             the Ryuko mark and the screenshots on this page
web/                the docs site and the WebAssembly preview module
```

The docs site runs its component previews live: `web/preview` builds the C
library for `wasm32` and `tools/build_web.py` copies the module into the site.
Components without a live scene show a screenshot instead.

## What is wrapped

| Group | Widgets |
|---|---|
| **Core** | `column`, `row`, `boxed`, `text`, `secondary`, `heading`, `button`, `icon`, `separator` |
| **Forms** | `checkbox`, `radio`, `radio_group`, `switch`, `slider`, `histogram_slider`, `number`, `input`, `textarea`, `select`, `date_picker`, `calendar`, `color_picker` |
| **Feedback** | `badge`, `progress`, `toast`, `dialog`, `alert`, `spinner`, `skeleton`, `loader` |
| **Layout and data** | `card`, `scroll`, `split`, `tabs`, `list_item`, `virtual_list`, `table`, `accordion`, `tree_node`, `nav_item`, `breadcrumb`, `pagination`, `stepper`, `reorder` |
| **Overlays** | `popover`, `menu`, `context_menu`, `tooltip`, `sheet`, `spotlight`, `tour` |
| **Chrome** | `menu_bar`, `toolbar`, `status_bar`, `dock`, `doc_tabs`, `tab_bar`, `progress_ring`, `meter` |
| **Display** | `avatar`, `metric`, `timeline_item`, `empty_state` |
| **Charts** | `line_chart`, `bar_chart`, `donut_chart`, `sparkline`, `gauge` |
| **Visualization** | `heatmap`, `calendar_heatmap`, `bar_list`, `treemap`, `activity_rings`, `scatter_chart`, `radar_chart`, `funnel`, `sankey`, `pattern_meter` |
| **Content** | `markdown`, `code_block`, `code_editor`, `diff_view`, `json_view` |
| **Drawing** | `canvas` with rect, line, circle, text and icon primitives; `Color` with theme tokens; all 168 CUI icons in `ryuko::icons` |

Interaction is reported by return values, not callbacks: a chart returns the index
under the pointer or `-1`, a tour returns a `TourAction`, a reorder returns whether
the order changed. Nothing in the public API hands a Rust closure to C.

## Examples

Every image below is written by the example beside it, from the repository root.

| | |
|---|---|
| <img src="assets/screenshots/ryuko-layout.png" alt="A dashboard: tabs, three metric cards, an activity list and a table"> | <img src="assets/screenshots/ryuko-charts.png" alt="A line chart, a bar chart, a donut, a sparkline and a gauge"> |
| <sub><b>layout</b>: tabs, metric cards, a scrollable activity list, a table</sub> | <sub><b>charts</b>: line, bar, donut, sparkline, gauge</sub> |
| <img src="assets/screenshots/ryuko-content.png" alt="Markdown, a code block, a JSON viewer and date and color pickers"> | <img src="assets/screenshots/ryuko-more.png" alt="A settings page: navigation, accordions, trees, avatars, a timeline and an empty state"> |
| <sub><b>content</b>: markdown, code, JSON, date and color pickers</sub> | <sub><b>more</b>: navigation, accordions, trees, avatars, a timeline</sub> |
| <img src="assets/screenshots/ryuko-canvas.png" alt="A line chart painted by hand on a canvas"> | <img src="assets/screenshots/ryuko-snapshot.png" alt="The form widgets on one page"> |
| <sub><b>canvas</b>: a chart painted with the canvas primitives</sub> | <sub><b>snapshot</b>: the form widgets</sub> |

<img src="assets/screenshots/ryuko-viz.png" width="900" alt="Visualization widgets: a heatmap, a calendar heatmap, a bar list, activity rings, a treemap, a funnel, a scatter chart, a radar chart, a pattern meter, loaders, a spotlight card and a reorderable list">

<sub><b>viz</b>: heatmap, calendar, bar list, rings, treemap, funnel, sankey, scatter,
radar, pattern meter, loaders, spotlight, reorder.</sub>

<img src="assets/screenshots/ryuko-media.png" width="820" alt="An image with rounded corners, a zoomable viewer, a cropper and a before and after comparison">

<sub><b>media</b>: an image, a zoomable viewer, a cropper, a before/after compare.</sub>

```sh
cargo run -p ryuko-examples --bin hello      # a real window
cargo run -p ryuko-examples --bin dashboard  # a full dashboard app
cargo run -p ryuko-examples --bin chrome     # the image at the top of this page
cargo run -p ryuko-examples --bin viz        # the image above
```

The rest: `snapshot`, `layout`, `canvas`, `more`, `charts`, `content`, `media`.

Whole apps: `dashboard`, `todo`, `notes`, `settings`, `mail`, `finance`.

## Building and testing

```sh
git clone https://github.com/ChiakoRh/Ryuko.git
cd Ryuko
cargo test --workspace
cargo run -p ryuko-examples --bin hello
```

- Rust 1.75 or newer.
- No LLVM: the CUI bindings are generated ahead of time and committed, so the
  build only runs `cc`. After `upstream/cui` moves, regenerate them with
  `cargo run -p ryuko-sys --example regen-bindings`.
- Windows (MSVC) is tested. Linux (X11) and macOS (Cocoa) build paths are present
  but untested here.
- The first build compiles CUI and takes about 45 seconds; later builds are
  incremental.

The tests build real frames in a headless context and check draw data, pixels and
widget state. They never open a window.

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Limitations

- **The API is 0.3 and will change.** Names follow CUI's, but nothing is frozen.
- **Media is image only.** CUI has no video or audio widget; `Texture`, `image`,
  `image_viewer`, `cropper` and `image_compare` are wrapped.
- **Not every C function is wrapped.** The `cui_viz_*` state helpers and some
  low-level pieces are still C only; `tools/coverage.py` tracks the count.
- **No accessibility tree.** CUI draws its own components, and neither CUI nor Ryuko
  exposes one to a screen reader. This rules Ryuko out for apps that must be
  accessible to blind users.
- **Windows first.** Linux and macOS have build paths in `build.rs` and CUI
  supports both, but no one has run Ryuko there yet.
- **CUI is pinned.** `ryuko-sys/upstream/cui` is CUI 1.5.0 at commit
  `a86276d`. Updating it means replacing that copy deliberately and regenerating
  the bindings.
- **One thread.** `App`, `Context` and `Ui` are `!Send` and `!Sync`, because CUI
  is not thread-safe.

## Credits

CUI is MIT, by [yappologistic](https://github.com/yappologistic). The docs site's
design is based on CUI's own site, so its stylesheet, fonts and motion are
theirs too. Fonts are
[Inter](https://rsms.me/inter/) and [Geist](https://vercel.com/font) (SIL Open Font
License), icons are [Lucide](https://lucide.dev) (ISC), and font rasterization,
image decoding and PNG output come from [stb](https://github.com/nothings/stb)
(public domain). The full notices ship with the vendored copy in
`ryuko-sys/upstream/cui/THIRD_PARTY.md`.

## License

MIT. See [LICENSE](LICENSE).
