# Forms

Every form control in Ryuko is a `Ui` method that takes an `id`, the value it
edits, and an option struct named after the C `*_opts` struct. The value is
yours: the widget writes into it and returns what happened.

```rust
use ryuko::{
    ButtonOpts, ButtonVariant, BoxOpts, InputOpts, SelectOpts, SliderOpts, Ui,
};

fn form(ui: &mut Ui, name: &mut String, plan: &mut i32, volume: &mut f32) {
    ui.column(BoxOpts::new().pad(16.0).gap(10.0), |ui| {
        ui.input("name", name, InputOpts::new().label("Name"));
        ui.select(
            "plan",
            &["Free", "Team", "Business"],
            plan,
            SelectOpts::new().label("Plan"),
        );
        ui.slider("volume", volume, 0.0, 100.0, SliderOpts::new().show_value(true));
        ui.button("Save", ButtonOpts::new().variant(ButtonVariant::Primary));
    });
}
```

## Buttons that report more than a click

A plain `button` returns `bool`. When the action is irreversible, make the user
hold it or confirm it:

```rust
use ryuko::{ConfirmOpts, HoldOpts};

let cleared = ui.hold_button("Delete everything", HoldOpts::new());
let paid = ui.confirm_button("Pay 42.00", ConfirmOpts::new());
```

`copy_button` writes to the clipboard and returns `true` on the frame it copied.
`split_button` returns the index of the chosen item, or `-1` for the main action.

## Text

The text widgets work on a `TextBuffer` rather than a `String`, because they
keep a cursor and a selection:

```rust
use ryuko::{InputOpts, TagOpts, TextBuffer};

let mut notes = TextBuffer::new();
let mut mail = TextBuffer::new();
let mut query = TextBuffer::new();
let mut tags = TextBuffer::new();

let mut query = String::new();

ui.textarea("notes", &mut notes, InputOpts::new().label("Notes").height(120.0));
ui.search("mail", &mut mail, InputOpts::new().placeholder("Search mail"));
ui.input("query", &mut query, InputOpts::new().placeholder("Name"));
ui.tag_input("tags", &mut tags, TagOpts::new());
```

- `inline_edit` edits a `String` in place, for renaming a row without a dialog.
- `money_input` takes a `&mut f64` and a `MoneyOpts`.
- `otp_input` takes a `TextBuffer` and a digit count.
- `password_strength` scores a password from 0 to 4; `InputOpts::password` masks
  the value.

## Selection

| Need | Method | Value |
| --- | --- | --- |
| one of a few | `radio(label, &mut i32, index, CheckOpts)` | index |
| a few in a row | `radio_group(id, items, &mut i32)` | index |
| on or off | `checkbox(label, &mut bool, CheckOpts)` | bool |
| one of many | `select(id, items, &mut i32, SelectOpts)` | index |
| a few options side by side | `segmented(id, items, &mut i32, SegmentedOpts)` | index |
| cards with a description | `radio_cards` | index |
| many of many | `multi_select` | set |

CUI's `-1` for "nothing chosen" stays `-1` on an `i32`; there is no wrapper type
in the way.

## Validation

There is no validation engine and no hidden error state. You compute the
message and draw it:

```rust
use ryuko::{BannerOpts, Tone};

let mut show_error = !name.trim().is_empty();
if !show_error {
    ui.banner("Name is required", &mut show_error, BannerOpts::new().tone(Tone::Danger));
}
```

`banner` takes a `&mut bool` that tracks whether it is open, and its `tone`
picks the colour. Disable the submit button with
`ButtonOpts::new().disabled(!valid)`. That is the whole contract: the frame
shows what your state says.

Next: [Data](data) for the tables those values live in, or
[Layout](layout) for the boxes that hold them.
