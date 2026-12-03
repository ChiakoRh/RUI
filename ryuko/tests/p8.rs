use ryuko::{
    Context, DotDisplayOpts, FaderOpts, GaugeBand, GaugeStyle, KnobOpts, LevelMeterOpts,
    RadialGaugeOpts, ReadoutOpts, Tone,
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
