# RUI

A safe, idiomatic Rust API over [CUI](https://github.com/yappologistic/CUI), a
single-header C99 immediate-mode UI library. RUI keeps the C engine untouched and
adds a Rust layer: typed option builders, container closures that cannot be left
unbalanced, and an API that is safe by default.

```rust
use rui::{App, AppDesc, BoxOpts, ButtonOpts, ButtonVariant};

fn main() {
    let mut app = App::new(AppDesc::new("Hello").size(420, 260));
    let mut clicks = 0;

    while app.frame(|ui| {
        ui.column(BoxOpts::new().pad(24.0).gap(12.0), |ui| {
            ui.heading("Hello, RUI", 1);
            ui.text(&format!("Clicked {clicks} times"));
            if ui.button("Click me", ButtonOpts::new().variant(ButtonVariant::Primary)) {
                clicks += 1;
            }
        });
    }) {}
}
```

Headless rendering works the same way, with no window:

```rust
use rui::{BoxOpts, Context};

let mut ctx = Context::headless(640, 480);
ctx.frame(1.0 / 60.0, |ui| {
    ui.column(BoxOpts::new().pad(20.0), |ui| ui.text("Rendered without a window"));
});
ctx.write_png("shot.png");
```

## Layout

```
rui-sys/            raw FFI, native build (cc), bindgen
  upstream/cui/     vendored CUI 1.5.0, never edited
rui/                safe API
examples/           runnable demos, most write a PNG
```

## What is wrapped

| Area | Widgets |
| --- | --- |
| Core | `column`, `row`, `boxed`, `text`, `secondary`, `heading`, `button`, `icon`, `separator` |
| Forms | `checkbox`, `radio`, `radio_group`, `switch`, `slider`, `number`, `input`, `textarea`, `select`, `date_picker`, `calendar`, `color_picker` |
| Feedback | `badge`, `progress`, `toast`, `dialog`, `alert`, `spinner`, `skeleton` |
| Layout | `card`, `scroll`, `split`, `tabs`, `list_item`, `virtual_list`, `table`, `accordion`, `tree_node`, `nav_item`, `breadcrumb`, `pagination`, `stepper` |
| Overlays | `popover`, `menu`, `context_menu`, `tooltip`, `sheet` |
| Chrome | `menu_bar`, `toolbar`, `status_bar`, `dock`, `doc_tabs`, `tab_bar`, `progress_ring`, `meter` |
| Data | `avatar`, `metric`, `timeline_item`, `empty_state` |
| Charts | `line_chart`, `bar_chart`, `donut_chart`, `sparkline`, `gauge` |
| Content | `markdown`, `code_block`, `json_view` |
| Drawing | `canvas` with rect, line, circle, text and icon primitives; `Color` with theme tokens; all 168 icons in `rui::icons` |

## Running the examples

```sh
cargo run -p rui-examples --bin hello     # a real window
cargo run -p rui-examples --bin snapshot  # PNG of the form widgets
cargo run -p rui-examples --bin layout    # PNG of a dashboard
cargo run -p rui-examples --bin canvas    # PNG of a canvas chart
cargo run -p rui-examples --bin more      # PNG of a settings page
cargo run -p rui-examples --bin charts    # PNG of the chart widgets
cargo run -p rui-examples --bin content   # PNG of markdown, code and pickers
cargo run -p rui-examples --bin chrome    # PNG of a full app window chrome
```

## Requirements

- Rust 1.75 or newer.
- `bindgen` needs LLVM/libclang at build time. On Windows, set `LIBCLANG_PATH`
  to the LLVM `bin` directory if it is not found automatically.
- Windows: supported and tested (MSVC). Linux (X11) and macOS (Cocoa) build
  paths are present but untested here.

## Tests

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

The tests build real frames in a headless context and check pixels, draw data and
widget state; no window is opened.

## License

MIT. CUI is MIT as well; its license and third-party notices are vendored in
`rui-sys/upstream/cui`.
