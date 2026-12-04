use ryuko::{
    curve_eval, gradient_eval, icons, AspectPickerOpts, ButtonOpts, Candle, CandlestickOpts,
    CanvasControlsOpts, CanvasToggle, Color, Context, ControlTileOpts, CurveKey, CurveOpts, Date,
    DotChartOpts, DotDisplayOpts, DotSeries, EventTrackOpts, FaderOpts, Format, FormatBarOpts,
    GaugeBand, GaugeStyle, GradientOpts, GradientSliderOpts, GradientStop, HistogramSeries,
    KnobOpts, LevelMeterOpts, NodeView, OptionActionOpts, PaletteStripOpts, RadialGaugeOpts,
    RatioSliderOpts, ReadoutOpts, RulerSliderOpts, ScrubOpts, SeedFieldOpts, SelectionAction,
    SelectionBarOpts, SelectionRingOpts, SignatureOpts, SpeedAction, SpeedDialOpts, SplitBarOpts,
    StepSliderOpts, TextStyle, TimeHistogramOpts, Tone, UptimeOpts, UptimeService, VizItem,
    WaffleOpts,
};

#[test]
fn p8_instruments_leave_the_values_alone_without_input() {
    let mut ctx = Context::headless(720, 720);
    ctx.set_reduced_motion(true);

    let mut gain = 0.6_f32;
    let mut pan = -0.2_f32;
    let channels = [0.7, 0.4];

    for _ in 0..2 {
        ctx.frame(0.016, |ui| {
            ui.radial_gauge(
                "cpu",
                62.0,
                0.0,
                100.0,
                RadialGaugeOpts::new()
                    .label("CPU load")
                    .unit("%")
                    .detail("8 of 12 threads")
                    .bands([
                        GaugeBand::new(60.0, Tone::Success),
                        GaugeBand::new(85.0, Tone::Warning).name("Elevated"),
                        GaugeBand::new(100.0, Tone::Danger),
                    ]),
            );
            ui.radial_gauge(
                "disk",
                38.0,
                0.0,
                100.0,
                RadialGaugeOpts::new()
                    .style(GaugeStyle::Ring)
                    .unit("%")
                    .detail("190 of 500 GB"),
            );
            let _ = ui.knob("gain", &mut gain, -60.0, 6.0, KnobOpts::new().unit("dB"));
            let _ = ui.fader("pan", &mut pan, -1.0, 1.0, FaderOpts::new());
            assert!(!ui.level_meter(
                "meter",
                &channels,
                LevelMeterOpts::new().segmented(true).scale(true),
            ));
            ui.readout(
                "TOTAL",
                "1,842",
                ReadoutOpts::new().unit("ms").detail("p95 of the last hour"),
            );
            ui.dot_display("12:04", DotDisplayOpts::new().accent(true));
        });
    }

    assert!((gain - 0.6).abs() < 0.01, "the knob was not turned");
    assert!((pan + 0.2).abs() < 0.01, "the fader was not moved");
}

#[test]
fn p8_curve_and_gradient_editors_keep_their_arrays() {
    let mut ctx = Context::headless(640, 640);
    ctx.set_reduced_motion(true);

    let mut keys = [
        CurveKey::new(0.0, 0.0),
        CurveKey::new(0.5, 0.4),
        CurveKey::new(1.0, 1.0),
    ];
    let mut count = 3_usize;
    let mut selected = -1_i32;

    let mut stops = [
        GradientStop::new(0.0, Color::rgb(0x0E, 0x9F, 0x6E)),
        GradientStop::new(1.0, Color::rgb(0x38, 0xBD, 0xF8)),
    ];
    let mut stop_count = 2_usize;

    let mut hue = 200.0_f32;
    let mut under = Color::TRANSPARENT;

    for _ in 0..2 {
        ctx.frame(0.016, |ui| {
            let curve = ui.curve_editor(
                "ease",
                &mut keys,
                &mut count,
                Some(&mut selected),
                CurveOpts::new().snap(true),
            );
            assert!(!curve.changed, "nothing was dragged");
            assert_eq!(curve.selected, None);

            let ramp = ui.gradient_editor(
                "ramp",
                &mut stops,
                &mut stop_count,
                None,
                GradientOpts::new().height(24.0),
            );
            assert!(!ramp.changed, "no stop was moved");

            let well = ui.gradient_slider(
                "Hue",
                &mut hue,
                0.0,
                360.0,
                Some(&mut under),
                GradientSliderOpts::new().swatch(true),
            );
            assert!(well.is_empty(), "the slider was not touched");
        });
    }

    assert_eq!(count, 3);
    assert_eq!(selected, -1);
    assert_eq!(stop_count, 2);
    assert!((curve_eval(&keys, 0.0) - 0.0).abs() < 0.01);
    assert!((curve_eval(&keys, 1.0) - 1.0).abs() < 0.01);
    assert_eq!(gradient_eval(&stops, 0.0), stops[0].color);
}

#[test]
fn p8_signature_pad_starts_empty_and_stays_empty_without_input() {
    let mut ctx = Context::headless(640, 640);
    ctx.set_reduced_motion(true);

    for _ in 0..2 {
        ctx.frame(0.016, |ui| {
            assert!(!ui.signature_pad(
                "sign",
                SignatureOpts::new()
                    .height(160.0)
                    .ink(Color::rgb(0x11, 0x18, 0x27))
                    .placeholder("Draw your mark"),
            ));
            let points = ui.signature_points("sign");
            assert!(points.points.is_empty(), "nobody drew anything");
            assert!(points.stroke_ends.is_empty());
            ui.signature_clear("sign");
        });
    }
}

#[test]
fn p8_adjusters_leave_their_values_alone_without_input() {
    let mut ctx = Context::headless(640, 640);
    ctx.set_reduced_motion(true);

    let mut lo = 20.0_f32;
    let mut hi = 80.0_f32;
    let mut coffee = 0.4_f32;
    let mut size = 12.0_f32;
    let mut blur = 4.0_f32;
    let mut variations = 2_i32;

    for _ in 0..2 {
        ctx.frame(0.016, |ui| {
            assert!(!ui.range_slider("RANGE", &mut lo, &mut hi, 0.0, 100.0));
            assert!(!ui.ratio_slider(
                "COFFEE",
                "MILK",
                &mut coffee,
                RatioSliderOpts::new().tone(Tone::Warning),
            ));
            assert!(!ui.ruler_slider(
                "SIZE",
                &mut size,
                0.0,
                64.0,
                RulerSliderOpts::new().step(1.0).unit("mm"),
            ));
            assert!(!ui.scrub(
                "BLUR",
                &mut blur,
                0.0,
                32.0,
                ScrubOpts::new().suffix("px").step(0.5),
            ));
            let event = ui.step_slider(
                "VARIATIONS",
                &mut variations,
                1,
                4,
                StepSliderOpts::new().labels(["One", "Two", "Three", "Four"]),
            );
            assert!(event.is_empty(), "nothing was clicked");
        });
    }

    assert!((lo - 20.0).abs() < 0.01 && (hi - 80.0).abs() < 0.01);
    assert!((coffee - 0.4).abs() < 0.01);
    assert!((size - 12.0).abs() < 0.01);
    assert!((blur - 4.0).abs() < 0.01);
    assert_eq!(variations, 2);
}

#[test]
fn p8_pickers_leave_their_state_alone_without_input() {
    let mut ctx = Context::headless(720, 900);
    ctx.set_reduced_motion(true);

    let mut on = true;
    let mut aspect = 1_i32;
    let mut format = 0_i32;
    let mut seed = 7_u32;
    let mut locked = false;
    let mut hour = 9_i32;
    let mut minute = 30_i32;
    let mut palette = [
        Color::rgb(0x0E, 0x9F, 0x6E),
        Color::rgb(0x38, 0xBD, 0xF8),
        Color::rgb(0x8B, 0x5C, 0xF6),
        Color::rgb(0xF5, 0x9E, 0x0B),
    ];
    let mut palette_locked = [false; 4];
    let mut shuffle = 3_u32;

    for _ in 0..2 {
        ctx.frame(0.016, |ui| {
            assert!(!ui.control_tile(
                "Grid",
                &mut on,
                ControlTileOpts::new().detail("Snap to 8 px"),
            ));
            assert_eq!(
                ui.speed_dial(
                    "create",
                    &[SpeedAction::new("Note"), SpeedAction::new("Image")],
                    SpeedDialOpts::new(),
                ),
                None
            );
            assert!(!ui.time_dial("clock", &mut hour, &mut minute, 120.0));
            let event = ui.palette_strip(
                "palette",
                &mut palette,
                &mut palette_locked,
                Some(&mut shuffle),
                PaletteStripOpts::new(),
            );
            assert!(event.is_empty(), "no swatch was clicked");
            assert!(!ui.aspect_picker("ratio", &mut aspect, AspectPickerOpts::new().custom(true),));
            let event = ui.option_action(
                "save",
                &["PNG", "JPG"],
                &mut format,
                icons::DOWNLOAD,
                OptionActionOpts::new(),
            );
            assert!(event.is_empty(), "no action was clicked");
            let event = ui.seed_field("seed", &mut seed, &mut locked, SeedFieldOpts::new());
            assert!(event.is_empty(), "the dice was not rolled");
        });
    }

    assert!(on);
    assert_eq!(aspect, 1);
    assert_eq!(format, 0);
    assert_eq!(seed, 7);
    assert!(!locked);
    assert_eq!((hour, minute), (9, 30));
    assert_eq!(shuffle, 3);
    assert_eq!(palette[0], Color::rgb(0x0E, 0x9F, 0x6E));
    assert!(palette_locked.iter().all(|locked| !locked));
}

#[test]
fn p8_plots_leave_their_arrays_alone_without_input() {
    let mut ctx = Context::headless(720, 900);
    ctx.set_reduced_motion(true);

    let items = [VizItem::new("Passing", 72.0), VizItem::new("Failing", 28.0)];
    let candles = [
        Candle::new(10.0, 12.0, 9.5, 11.5).volume(120.0),
        Candle::new(11.5, 13.0, 11.0, 12.4).volume(90.0),
        Candle::new(12.4, 12.8, 10.2, 10.6).volume(140.0),
        Candle::new(10.6, 11.9, 10.1, 11.7).volume(80.0),
    ];
    let dots = [1.0, 3.0, 2.0, 4.0];
    let counts = [3.0, 5.0, 2.0];
    let days = [1.0, 0.99, 0.5, -1.0];
    let mut sel_start = 0.0_f64;
    let mut sel_end = 0.0_f64;

    for _ in 0..2 {
        ctx.frame(0.016, |ui| {
            assert_eq!(ui.waffle("waffle", &items, WaffleOpts::new()), None);
            assert_eq!(ui.split_bar("split", &items, SplitBarOpts::new()), None);
            assert_eq!(
                ui.candlestick(
                    "prices",
                    &candles,
                    CandlestickOpts::new().labels(["Mon", "Tue", "Wed", "Thu"]),
                ),
                None
            );
            let dot = ui.dot_chart(
                "dots",
                &[DotSeries::new(&dots)],
                dots.len(),
                DotChartOpts::new(),
            );
            assert_eq!(dot.hovered, None);
            assert!(!dot.clicked);
            let hist = ui.time_histogram(
                "hist",
                &[HistogramSeries::new(&counts)],
                &mut sel_start,
                &mut sel_end,
                TimeHistogramOpts::new().start(0.0).bucket_seconds(60.0),
            );
            assert!(!hist.selection_changed);
            assert_eq!(hist.hovered, None);
            let uptime = ui.uptime(
                "status",
                &[UptimeService::new(&days).name("API")],
                UptimeOpts::new().last_day(Date::new(2026, 12, 4)),
            );
            assert_eq!(uptime.service, None);
            assert_eq!(uptime.day, None);
        });
    }

    assert_eq!((sel_start, sel_end), (0.0, 0.0));
}

#[test]
fn p8_canvas_chrome_leaves_the_caller_state_alone_without_input() {
    let mut ctx = Context::headless(720, 900);
    ctx.set_reduced_motion(true);

    let mut times = [10.0_f64, 20.0, 30.0, 40.0, 50.0, 60.0];
    let mut count = 4_usize;
    let mut selected = -1_i32;
    let mut format = Format::default();
    let mut view = NodeView {
        x: 0.0,
        y: 0.0,
        zoom: 1.0,
    };
    let mut grid_on = true;
    let mut picked = [false; 3];
    let actions = [SelectionAction::new("Copy"), SelectionAction::new("Delete")];

    for _ in 0..2 {
        ctx.frame(0.016, |ui| {
            let track = ui.event_track(
                "events",
                &mut times,
                &mut count,
                Some(&mut selected),
                EventTrackOpts::new().step(1.0).range(0.0, 60.0),
            );
            assert!(!track.changed);
            assert_eq!(track.selected, None);
            assert!(!track.dragging);

            let bar = ui.format_bar(
                "format",
                &mut format,
                FormatBarOpts::new().styles([TextStyle::new("Body").size(16.0)]),
            );
            assert!(!bar.changed && !bar.link && !bar.delete && !bar.more);

            ui.button("Canvas", ButtonOpts::new());
            let event = ui.canvas_controls(
                "zoom",
                &mut view,
                CanvasControlsOpts::new().toggles([CanvasToggle::new(&mut grid_on)
                    .icon(icons::GRID_3X3)
                    .label("Grid")]),
            );
            assert!(!event.zoomed && !event.fit && !event.toggled);
            ui.selection_ring(
                Color::rgb(0x38, 0xBD, 0xF8),
                SelectionRingOpts::new().name("Ada"),
            );
            let picked_bar = ui.selection_bar(
                "bar",
                2,
                &actions,
                Some(&mut picked),
                SelectionBarOpts::new(),
            );
            assert_eq!(picked_bar.action, None);
            assert!(!picked_bar.cleared);
        });
    }

    assert_eq!(count, 4);
    assert_eq!(selected, -1);
    assert_eq!(times, [10.0, 20.0, 30.0, 40.0, 50.0, 60.0]);
    assert_eq!(view.zoom, 1.0);
    assert!(grid_on);
    assert!(picked.iter().all(|picked| !picked));
    assert!(!format.bold);
}
