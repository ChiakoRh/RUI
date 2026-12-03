use ryuko::{
    curve_eval, gradient_eval, Color, Context, CurveKey, CurveOpts, DotDisplayOpts, FaderOpts,
    GaugeBand, GaugeStyle, GradientOpts, GradientSliderOpts, GradientStop, KnobOpts,
    LevelMeterOpts, RadialGaugeOpts, RatioSliderOpts, ReadoutOpts, RulerSliderOpts, ScrubOpts,
    SignatureOpts, StepSliderOpts, Tone,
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
