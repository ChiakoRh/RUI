# Getting started

Ryuko is a safe Rust API over [CUI](https://github.com/yappologistic/CUI). You
describe the screen with method calls every frame; CUI lays it out, handles the
pointer and the keyboard, and draws it.

## Install

```sh
cargo add ryuko
```

That writes the same thing into `Cargo.toml`:

```toml
[dependencies]
ryuko = "0.3"
```

The `ryuko-sys` crate (the raw FFI and the pinned CUI copy) comes in as a
dependency of `ryuko`; add it yourself only if you need the raw C API.

- Rust 1.75 or newer.
- No LLVM: the bindings are committed, so the build only needs a C compiler.
- The first build compiles CUI and takes about 45 seconds.

## A window

```rust
use ryuko::{App, AppDesc, BoxOpts, ButtonOpts, ButtonVariant};

fn main() {
    let mut app = App::new(AppDesc::new("Hello").size(420, 260));
    let mut clicks = 0;

    while app.frame(|ui| {
        ui.column(BoxOpts::new().pad(24.0).gap(12.0), |ui| {
            ui.heading("Hello, Ryuko", 1);
            ui.text(&format!("Clicked {clicks} times"));
            if ui.button("Click me", ButtonOpts::new().variant(ButtonVariant::Primary)) {
                clicks += 1;
            }
        });
    }) {}
}
```

`App::frame` renders the frame that was built last time and then builds the next
one. It returns `false` once the window closes, which ends the loop.

## The frame model

There are no widgets to create, keep or update. Every frame starts from your own
variables:

- a widget returns what happened, such as `true` on the frame it was clicked;
- anything the user edits is passed in as `&mut`, such as a `bool` for a switch or
  a `TextBuffer` for a text field;
- containers are closures, and a `Drop` guard ends them, so a `return` or a panic
  cannot leave CUI unbalanced.

```rust
let mut notifications = true;
let mut name = ryuko::TextBuffer::new("Ada");
let mut volume = 0.5;
let mut plan = 1;

ui.checkbox("Notifications", &mut notifications, Default::default());
ui.input("name", &mut name, Default::default());
ui.slider("volume", &mut volume, 0.0, 1.0, Default::default());
ui.select("plan", &["Free", "Pro"], &mut plan, Default::default());
```

Options are builders that mirror CUI's `*_opts` structs. Every one has `Default`,
so `Default::default()` means "CUI's defaults", and you name only what changes:

```rust
use ryuko::{BoxOpts, Size};

ui.column(BoxOpts::new().width(Size::Fill).pad(16.0).gap(8.0), |ui| {
    ui.text("A full-width column");
});
```

## Without a window

A `Context` draws to memory. This is how the tests and the images in the README
are made:

```rust
use ryuko::{BoxOpts, Context};

let mut ctx = Context::headless(640, 480);
ctx.frame(1.0 / 60.0, |ui| {
    ui.column(BoxOpts::new().pad(20.0), |ui| ui.text("Rendered to memory"));
});
assert!(ctx.write_png("shot.png"));
```

Build two frames before reading layout or writing a PNG: CUI reports the previous
frame's rectangles, and the first frame is where everything gets measured.

`Context` also has `render_rgba` for pixels, `draw_counts` for the draw data, and
`type_text` / mouse helpers for driving a widget in a test.

## Where things live

| Module | What it holds |
|---|---|
| `ryuko` root | `App`, `Context`, `Ui`, `Color`, `Token`, and every option type |
| `ryuko::icons` | CUI's 168 Lucide glyphs as constants, such as `icons::ROCKET` |
| `ryuko::sys` | the raw bindings, for anything not wrapped yet |

Widgets are methods on `Ui`, grouped by what they do: layout (`column`, `row`,
`card`, `split`, `scroll`), forms, feedback, navigation, overlays, app chrome,
charts, visualization and content views. The generated [function
reference](reference.md) lists every public method with its signature and doc
comment.

## Next

- [Function reference](reference.md): every public method, generated from the
  source.
- [Examples](../examples): one binary per family of widgets. Most write a PNG, so
  they double as documentation.
- [README](../README.md): what is wrapped, what is not, and the limitations.
