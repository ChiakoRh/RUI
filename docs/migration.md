# Migration from C

Ryuko is a thin layer, so the move is mechanical: one C call becomes one method
with the same name and an option struct instead of a `*_opts`. This page is the
translation table and the three places where Rust changes the shape.

## The translation

| C | Ryuko |
| --- | --- |
| `cui_button(ui, "Save", NULL)` | `ui.button("Save", ButtonOpts::new())` |
| `cui_button_ex(ui, "Save", &opts)` | `ui.button("Save", ButtonOpts::new().variant(..))` |
| `cui_text(ui, "hi")` | `ui.text("hi")` |
| `cui_input_ex(ui, id, &mut s, &opts)` | `ui.input(id, &mut s, InputOpts::new())` |
| `cui_grid_ex(.., &mut state, ..)` | `ui.data_grid(id, &cols, rows, &mut state, opts, closure)` |
| `cui_inspector_begin/end` | `ui.inspector(id, opts, closure)` |
| `cui_fs_list(..)` | `fs_list(path, hidden)` |

The C macros that take named arguments (`CUI_BUTTON(...)`, and every `_ex` call
written through a macro) map to the `_ex` function plus an option struct; call
the method, not the macro.

## 1. Option structs are values

C fills a `cui_*_opts` on the stack. In Rust the option type is a value with
builder methods and a `Default`; you build it inline and pass it by value. There
is no `NULL` option anywhere: `ButtonOpts::new()` is the empty one.

## 2. Out-parameters stay out-parameters

A C function that writes through a pointer becomes a method that takes `&mut` for
the same thing. Where C uses `-1` as "none", Ryuko uses `Option<usize>` if the
index is an output, and keeps `-1` on an `i32` if it is a value the user picks
from. That is why `path_bar` returns `Option<usize>` for the clicked segment but
`selected` on a grid is just `bool`.

## 3. Begin/end pairs become closures

Everything with a `_begin` and an `_end` is a method that takes a closure. A
`Drop` guard calls the matching `_end`, so a panic cannot leave CUI unbalanced.
You never call `_end` yourself.

```rust
// C: cui_inspector_begin(ui, "id", &opts); ... cui_inspector_end(ui);
ui.inspector("id", InspectorOpts::new(), |ui| {
    ui.prop_bool("Enabled", &mut enabled, PropOpts::new());
});
```

## 4. Strings are copied

In C you keep a `char *` alive for the call. Pass a `&str`; Ryuko copies it into
the frame arena before the call, and the copy lives until the frame ends. Do not
try to hand over a buffer you plan to free mid-frame.

## 5. State

C apps keep a state struct on the side. Keep it; Ryuko does not hide it. The
difference is that a widget's changed value is written into your `&mut` and its
event is returned, so you update the state in the same closure.

## What does not exist

Every function in `cui.h` has a safe counterpart in `reference.md`. Some are
lower level and rarely needed: `Ui::text_fmt` and `Row::text_fmt` format into
CUI, `frame_alloc` / `frame_strdup` reach the frame arena, `state_box` frees a
value when CUI drops its state, and `Context::set_input_hook` /
`set_platform` / `set_renderer` install host hooks. The usual API stays
`format!`, `&mut` state and `App`'s own host setup.

Next: [Getting started](getting-started) to build the first window.
