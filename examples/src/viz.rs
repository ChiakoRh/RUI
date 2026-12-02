use ryuko::{
    BoxOpts, CalendarHeatmapOpts, Context, Date, FunnelOpts, HeatmapOpts, LoaderOpts, LoaderStyle,
    MeterPart, PatternMeterOpts, RadarOpts, RingsOpts, SankeyLink, SankeyOpts, ScatterOpts,
    ScatterSeries, Series, Size, SpotlightOpts, TreemapOpts, VizItem,
};

const HEAT: [f32; 12] = [1.0, 2.0, 3.0, 4.0, 2.0, 1.0, 3.0, 4.0, 2.0, 1.0, 0.0, 3.0];

const POINTS: [(f32, f32); 4] = [(1.0, 2.0), (2.0, 3.5), (3.0, 2.8), (4.0, 4.1)];
const SIZES: [f32; 4] = [4.0, 9.0, 6.0, 12.0];

fn main() {
    let mut ctx = Context::headless(980, 1700);
    ctx.set_reduced_motion(true);

    let days: Vec<f32> = (0..140).map(|i| ((i * 7) % 5) as f32).collect();

    let mut selected = -1;
    let mut order = [0, 1, 2];

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(20.0).gap(18.0), |ui| {
                ui.heading("Visualization", 1);

                ui.row(BoxOpts::new().gap(24.0), |ui| {
                    ui.column(BoxOpts::new().gap(8.0), |ui| {
                        ui.secondary("Heatmap");
                        ui.heatmap(
                            "heat",
                            &HEAT,
                            3,
                            4,
                            HeatmapOpts::new()
                                .row_labels(&["a", "b", "c"])
                                .col_labels(&["1", "2", "3", "4"])
                                .cell(30.0),
                        );
                    });
                    ui.column(BoxOpts::new().gap(8.0).width(Size::Fill), |ui| {
                        ui.secondary("Calendar");
                        ui.calendar_heatmap(
                            "cal",
                            Date::new(2026, 1, 1),
                            &days,
                            CalendarHeatmapOpts::new().unit("hits"),
                        );
                    });
                });

                ui.row(BoxOpts::new().gap(24.0), |ui| {
                    ui.column(BoxOpts::new().gap(8.0).width(Size::Fill), |ui| {
                        ui.secondary("Bar list");
                        ui.bar_list(
                            "bars",
                            &[
                                VizItem::new("Desktop", 120.0),
                                VizItem::new("Mobile", 86.0),
                                VizItem::new("Tablet", 21.0),
                            ],
                            Default::default(),
                        );
                    });
                    ui.activity_rings(
                        "rings",
                        &[
                            VizItem::new("Move", 0.8),
                            VizItem::new("Exercise", 0.5),
                            VizItem::new("Stand", 1.2),
                        ],
                        RingsOpts::new().size(150.0).legend(true),
                    );
                });

                ui.row(BoxOpts::new().gap(24.0), |ui| {
                    ui.column(BoxOpts::new().gap(8.0).width(Size::Fill), |ui| {
                        ui.secondary("Treemap");
                        ui.treemap(
                            "tree",
                            &[
                                VizItem::new("src", 60.0),
                                VizItem::new("docs", 25.0),
                                VizItem::new("tests", 15.0),
                            ],
                            &mut selected,
                            TreemapOpts::new().height(170.0),
                        );
                    });
                    ui.column(BoxOpts::new().gap(8.0).width(Size::Fill), |ui| {
                        ui.secondary("Funnel");
                        ui.funnel(
                            "funnel",
                            &[
                                VizItem::new("Visited", 1000.0),
                                VizItem::new("Signed up", 420.0),
                                VizItem::new("Paid", 96.0),
                            ],
                            FunnelOpts::new().height(170.0),
                        );
                    });
                });

                ui.secondary("Sankey");
                ui.sankey(
                    "sankey",
                    &["Search", "Direct", "Email", "Signup", "Paid", "Churn"],
                    &[
                        SankeyLink::new(0, 3, 620.0),
                        SankeyLink::new(1, 3, 280.0),
                        SankeyLink::new(2, 3, 140.0),
                        SankeyLink::new(3, 4, 310.0),
                        SankeyLink::new(3, 5, 730.0),
                    ],
                    SankeyOpts::new().width(Size::Fill).height(230.0),
                );

                ui.row(BoxOpts::new().gap(24.0), |ui| {
                    ui.column(BoxOpts::new().gap(8.0).width(Size::Fill), |ui| {
                        ui.secondary("Scatter");
                        ui.scatter_chart(
                            "scatter",
                            &[ScatterSeries::new(&POINTS).name("Runs").sizes(&SIZES)],
                            ScatterOpts::new().height(190.0).x_label("t").y_label("v"),
                        );
                    });
                    ui.column(BoxOpts::new().gap(8.0), |ui| {
                        ui.secondary("Radar");
                        ui.radar_chart(
                            "radar",
                            &[
                                Series::new(&[3.0, 2.0, 4.0, 1.0]).name("Now"),
                                Series::new(&[2.0, 3.0, 2.0, 3.0]).name("Before"),
                            ],
                            &["speed", "size", "cost", "risk"],
                            RadarOpts::new().size(170.0),
                        );
                    });
                });

                ui.column(BoxOpts::new().gap(8.0), |ui| {
                    ui.secondary("Pattern meter");
                    ui.pattern_meter(
                        "pattern",
                        &[
                            MeterPart::new("Apps", 120.0),
                            MeterPart::new("Photos", 80.0),
                            MeterPart::new("Docs", 40.0),
                        ],
                        PatternMeterOpts::new()
                            .total(320.0)
                            .label("Storage")
                            .unit("GB"),
                    );
                });

                ui.row(BoxOpts::new().gap(20.0).pad(10.0), |ui| {
                    for style in [
                        LoaderStyle::Dots,
                        LoaderStyle::Bars,
                        LoaderStyle::Pulse,
                        LoaderStyle::Orbit,
                        LoaderStyle::Grid,
                    ] {
                        ui.loader(LoaderOpts::new().style(style).size(30.0));
                    }
                });

                ui.spotlight("spot", SpotlightOpts::new().beam(true), |ui| {
                    ui.text("Highlighted card");
                });

                ui.reorder("order", &mut order, |ui, position| {
                    ui.list_item(&format!("row {position}"), Default::default());
                });
            });
        });
    }

    let path = "assets/screenshots/ryuko-viz.png";
    assert!(ctx.write_png(path), "could not write {path}");
    println!("wrote {path}");
}
