# Layout

Ryuko has one layout model: a vertical or horizontal flow, built by closures.
There is no separate stylesheet, no grid template and no retained tree. A
container is a method call; the content is the closure it runs.

```rust
use ryuko::{BoxOpts, ButtonOpts, Size, Ui};

fn page(ui: &mut Ui) {
    ui.column(
        BoxOpts::new().width(Size::Fill).height(Size::Fill).pad(24.0).gap(16.0),
        |ui| {
            ui.heading("Inbox", 1);
            ui.row(BoxOpts::new().gap(8.0), |ui| {
                ui.button("Archive", ButtonOpts::new());
                ui.button("Delete", ButtonOpts::new());
            });
            ui.boxed(BoxOpts::new().pad(12.0).radius(8.0), |ui| {
                ui.text("Everything inside this box moves with it.");
            });
        },
    );
}
```

## The three containers

| Method | Direction | Typical use |
| --- | --- | --- |
| `column` | top to bottom | a page, a form, a sidebar |
| `row` | left to right | a toolbar, a field and its button |
| `boxed` | top to bottom, with a border and a background | a card, a panel, a callout |

`BoxOpts` is shared by all three:

- `pad(..)` and `pad_xy(..)` inset the content. A bordered box needs padding, or
  the text sits against the edge.
- `gap(..)` spaces the children.
- `width(..)`, `height(..)` take a `Size`.
- `bg(..)`, `radius(..)`, `border(width, color)` style the box.
- `id(..)` gives the box an identity for focus and state.

## Sizes

```rust
use ryuko::Size;

let _ = Size::Fit;          // as large as the content needs
let _ = Size::Fill;         // all the space the parent offers
let _ = Size::Grow(1.0);    // a share of the leftover space
let _ = Size::Px(240.0);    // a fixed size
let _ = Size::Pct(50.0);    // half of the parent
```

`Grow` is how you split a row: give each child `Size::Grow(1.0)` and they share
the width equally; `Grow(2.0)` takes twice as much as `Grow(1.0)`.

## Scrolling

Content taller than its box scrolls when you wrap it:

```rust
use ryuko::{ScrollOpts, Size};

ui.scroll(ScrollOpts::new().height(Size::Px(320.0)).gap(8.0), |ui| {
    for row in 0..200 {
        ui.text(&format!("Row {row}"));
    }
});
```

`ScrollOpts` also has `width`, `horizontal`, `pad`, `fade_edges` and
`fade_color`. `scroll_to(id, y)` jumps a named scroll box in the next frame.

## Splits and docks

`ui.split(ratio, first, second)` gives two panes with a draggable divider, where
`ratio` is the first pane's share in `0..1`. For a whole app shell with
resizable panels, `dockspace` and `dock_panel` keep the layout in
`DockspaceState`, so panels remember their size across frames.

## Spacing rules that age well

- 4-point steps: 4, 8, 12, 16, 24, 32.
- Page padding 16 or 24; card padding 12 to 16; gap inside a card 8 to 12.
- One accent colour per screen. Everything else is a theme token, so light and
  dark keep working.

Next: [Theming](theming) for the colours those tokens resolve to.
