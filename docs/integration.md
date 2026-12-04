# Integration

Ryuko has two entry points. `App` opens a window and runs the platform loop;
`Context` is the frame without a window, which is what tests and embedding use.

## A window

```rust
use ryuko::{App, AppDesc, BoxOpts, ButtonOpts, ButtonVariant, Ui};

fn main() {
    let mut app = App::new(AppDesc::new("Notes").size(900, 640));
    let mut saved = 0;

    while app.frame(|ui: &mut Ui| {
        ui.column(BoxOpts::new().pad(24.0).gap(12.0), |ui| {
            ui.heading("Notes", 1);
            if ui.button("Save", ButtonOpts::new().variant(ButtonVariant::Primary)) {
                saved += 1;
            }
        });
    }) {}
}
```

`App::new` creates the window, loads the renderer and installs the input hook.
`frame` returns `false` when the window closed, so the `while` loop is the whole
event loop. State lives outside the closure; the closure only reads and writes
it.

`AppDesc` sets the title and the logical size. For DPI, `app.set_scale(1.5)`
before the loop, or let the platform report it.

## Without a window

```rust
use ryuko::Context;

let mut ctx = Context::headless(800, 600);
for _ in 0..3 {
    ctx.frame(1.0 / 60.0, |ui| {
        ui.text("hello");
    });
}
```

A headless context draws into its own target: no window, no GPU, no OS. This is
how every widget test in `ryuko/tests` runs, and it is the cheapest way to check
that a screen builds.

## The frame contract

1. The frame starts. CUI resets the node tree and the draw list.
2. Your closure runs once, top to bottom, calling widget methods.
3. Each widget appends nodes to the tree and returns its event for this frame.
4. The frame ends. Layout, then paint; strings live until this point.
5. Input for the next frame arrives.

There is no diffing. Redrawing the whole UI every frame is the model, and CUI
keeps it cheap: it skips layout for subtrees whose inputs did not change.

## Strings

Every `&str` you pass is copied into a frame arena before it reaches C. That is
why `ui.text(&format!(...))` is fine and why a temporary never outlives its use.
The arena is reused each frame, so do not keep a pointer; keep the `String` in
your state if you need it next frame.

## Input and focus

Widgets that take keyboard focus register themselves and receive input from
`App` automatically. To route an event yourself, `dispatch_input` walks the tree
with your callback, which is what a custom host uses.

## Where the C is

`ryuko-sys` compiles the vendored CUI and exposes raw bindings. `ryuko` wraps
them; the public API has no `unsafe`. If the vendored tree moves, regenerate the
bindings with `cargo run -p ryuko-sys --example regen-bindings` and rebuild.

Next: [Migration](migration) if you are coming from the C API.
