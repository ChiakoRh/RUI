use ryuko::{BoxOpts, ChartAnnotation, ChartOpts, Color, Context, Series, Size, Token};

#[test]
fn charts_render() {
    let mut ctx = Context::headless(760, 760);
    ctx.set_reduced_motion(true);

    let this_week = [12.0, 18.0, 15.0, 22.0, 19.0, 26.0, 24.0];
    let last_week = [9.0, 14.0, 13.0, 17.0, 16.0, 19.0, 21.0];

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(16.0).gap(12.0), |ui| {
                ui.line_chart(
                    "line",
                    &[
                        Series::new(&this_week).name("This week"),
                        Series::new(&last_week).name("Last week"),
                    ],
                    ChartOpts::new()
                        .height(180.0)
                        .area(true)
                        .smooth(true)
                        .labels(&["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"])
                        .annotations(&[
                            ChartAnnotation::x(3.0).label("LAUNCH").detail("Wed"),
                            ChartAnnotation::y(20.0).label("TARGET"),
                            ChartAnnotation::point(5.0, 26.0).label("PEAK").accent(true),
                        ]),
                );

                ui.bar_chart(
                    "bar",
                    &[Series::new(&this_week).name("Deploys")],
                    ChartOpts::new().height(160.0).stacked(true),
                );

                ui.row(BoxOpts::new().gap(16.0), |ui| {
                    ui.donut_chart(
                        "donut",
                        &[52.0, 30.0, 18.0],
                        &["Desktop", "Mobile", "Tablet"],
                        ChartOpts::new().height(160.0),
                    );
                    ui.column(BoxOpts::new().gap(10.0), |ui| {
                        ui.sparkline(
                            &this_week,
                            Size::Px(160.0),
                            32.0,
                            Color::token(Token::Accent),
                        );
                        ui.gauge("Storage", 0.72, 120.0);
                    });
                });
            });
        });
    }

    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "empty draw data");
}
