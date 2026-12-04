# Creative

The creative widgets are still views: a value, a range, and a callback. The ones
that look like custom drawing (the signature pad, the curve editor) hand back
points or values instead of hiding a scene graph.

## Instruments

```rust
use ryuko::{FaderOpts, KnobOpts, LevelMeterOpts, Ui};

fn mixer(ui: &mut Ui, gain: &mut f32, level: &mut f32, channels: &[f32]) {
    ui.knob(
        "gain",
        gain,
        -60.0,
        6.0,
        KnobOpts::new().label("Gain").unit("dB").size(72.0),
    );
    ui.fader(
        "level",
        level,
        0.0,
        100.0,
        FaderOpts::new()
            .label("Level")
            .horizontal(true)
            .length(280.0)
            .ticks([0.0, 25.0, 50.0, 75.0, 100.0])
            .meter([0.82, 0.54]),
    );
    ui.level_meter(
        "stereo",
        channels,
        LevelMeterOpts::new().segmented(true).scale(true).length(140.0),
    );
}
```

`knob` and `fader` return `true` on the frame the value moved. `bipolar(true)`
draws the knob arc from the centre, which is what a pan control needs.
`level_meter` takes a slice of channel levels.

`radial_gauge(id, value, min, max, opts)` is the read-only dial, and `readout`
is the big number with a unit and a detail line. `dot_display` renders text as a
dot matrix, for clocks and counters.

## Curves and gradients

```rust
use ryuko::{CurveKey, CurveOpts, GradientOpts, GradientStop};

let mut keys = [CurveKey::new(0.0, 0.0), CurveKey::new(1.0, 1.0)];
let mut key_count = keys.len();
let mut stops = [
    GradientStop::new(0.0, Color::rgb(0x0E, 0x9F, 0x6E)),
    GradientStop::new(1.0, Color::rgb(0x6E, 0x56, 0xD9)),
];
let mut stop_count = stops.len();

ui.curve_editor("curve", &mut keys, &mut key_count, None, CurveOpts::new());
ui.gradient_editor("gradient", &mut stops, &mut stop_count, None, GradientOpts::new());
```

The keys, the stops and their counts are caller-owned, so the same curve can be
saved, undone or shared without asking the widget. The `Option<&mut i32>` is the
selected key or stop. `curve_eval` and `gradient_eval` are free functions that
sample the result.

## Signature and hand drawing

`signature_pad(id, opts)` returns `true` on the frame the signature changed; the
strokes stay in CUI's buffer for that frame. `canvas` is the general tool: a
closure with a `Canvas` that draws rectangles, lines, circles, icons and text
into the component's rect.

`Canvas::text_font(text, position, size, color, role)` draws text in any of the
six font roles (`Body`, `Medium`, `Display`, `Mono`, `Icons`, `MonoOpen`).

## Canvas chrome

When you build an editor on top of a canvas, the chrome is ready:

- `event_track(id, &mut times, &mut count, selected, opts)` is the zoomable
  strip of clips.
- `format_bar(id, &mut Format, opts)` is the bold/italic/align toolbar.
- `canvas_controls(id, &mut NodeView, opts)` is the zoom and pan row.
- `selection_ring` and `selection_bar` are the two selection affordances.

Each reports what changed; nothing is written behind your back.

Next: [Files](files) for the file dialogs and the pickers.
