use ryuko::{
    icons, BoxOpts, ChartAnnotation, ChartOpts, Color, Context, MetricOpts, Series, Size, Token,
};

fn main() {
    let mut ctx = Context::headless(820, 700);
    ctx.set_reduced_motion(true);

    let this_week = [12.0, 18.0, 15.0, 22.0, 19.0, 26.0, 24.0];
    let last_week = [9.0, 14.0, 13.0, 17.0, 16.0, 19.0, 21.0];
    let days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(20.0).gap(14.0), |ui| {
                ui.heading("Charts", 2);

                ui.row(BoxOpts::new().gap(12.0), |ui| {
                    ui.metric(
                        "Requests",
                        "1.2M",
                        MetricOpts::new()
                            .delta(4.2)
                            .spark(&this_week)
                            .width(Size::Fill),
                    );
                    ui.metric(
                        "Errors",
                        "512",
                        MetricOpts::new()
                            .delta(-8.0)
                            .lower_is_better(true)
                            .width(Size::Fill),
                    );
                    ui.metric("p95", "82ms", MetricOpts::new().width(Size::Fill));
                });

                ui.line_chart(
                    "line",
                    &[
                        Series::new(&this_week).name("This week"),
                        Series::new(&last_week)
                            .name("Last week")
                            .color(Color::token(Token::Series2)),
                    ],
                    ChartOpts::new()
                        .height(200.0)
                        .area(true)
                        .smooth(true)
                        .labels(&days)
                        .annotations(&[
                            ChartAnnotation::x(4.0).label("RELEASE").detail("Fri"),
                            ChartAnnotation::y(20.0).label("SLO"),
                            ChartAnnotation::point(5.0, 26.0)
                                .label("PEAK 26K")
                                .accent(true),
                        ]),
                );

                ui.row(BoxOpts::new().gap(16.0), |ui| {
                    ui.bar_chart(
                        "bar",
                        &[
                            Series::new(&this_week).name("Web"),
                            Series::new(&last_week).name("Mobile"),
                        ],
                        ChartOpts::new()
                            .height(170.0)
                            .width(Size::Fill)
                            .stacked(true)
                            .labels(&days),
                    );

                    ui.donut_chart(
                        "donut",
                        &[52.0, 30.0, 18.0],
                        &["Desktop", "Mobile", "Tablet"],
                        ChartOpts::new().height(170.0),
                    );
                });

                ui.row(BoxOpts::new().gap(24.0).pad(8.0), |ui| {
                    ui.sparkline(
                        &this_week,
                        Size::Px(200.0),
                        36.0,
                        Color::token(Token::Accent),
                    );
                    ui.gauge("Storage", 0.72, 110.0);
                    ui.icon(icons::ACTIVITY, 20.0, Color::token(Token::Accent));
                });
            });
        });
    }

    let path = "assets/screenshots/ryuko-charts.png";
    assert!(ctx.write_png(path), "could not write {path}");
    println!("wrote {path}");
}
