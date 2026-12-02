use ryuko::{
    BoxOpts, CalendarHeatmapOpts, Context, Date, FunnelOpts, HeatmapOpts, Id, LoaderOpts,
    LoaderStyle, MeterPart, PatternMeterOpts, Placement, RadarOpts, RingsOpts, SankeyLink,
    SankeyOpts, ScatterOpts, ScatterSeries, Series, SpotlightOpts, TourAction, TourOpts, TourStep,
    TreemapOpts, VizItem,
};

const HEAT: [f32; 12] = [1.0, 2.0, 3.0, 4.0, 2.0, 1.0, 3.0, 4.0, 2.0, 1.0, 0.0, 3.0];

const POINTS: [(f32, f32); 4] = [(1.0, 2.0), (2.0, 3.5), (3.0, 2.8), (4.0, 4.1)];
const SIZES: [f32; 4] = [4.0, 9.0, 6.0, 12.0];

#[test]
fn viz_widgets_render() {
    let mut ctx = Context::headless(900, 1100);
    ctx.set_reduced_motion(true);

    let mut selected = -1;
    let mut order = [0, 1, 2];
    let mut step = 0;
    let mut tour_id = Id::NONE;

    for frame in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(16.0).gap(12.0), |ui| {
                ui.heatmap(
                    "heat",
                    &HEAT,
                    3,
                    4,
                    HeatmapOpts::new()
                        .row_labels(&["a", "b", "c"])
                        .col_labels(&["1", "2", "3", "4"])
                        .cell(28.0),
                );

                ui.calendar_heatmap(
                    "cal",
                    Date::new(2026, 1, 1),
                    &HEAT,
                    CalendarHeatmapOpts::new().unit("hits"),
                );

                ui.bar_list(
                    "bars",
                    &[
                        VizItem::new("Desktop", 120.0),
                        VizItem::new("Mobile", 86.0),
                        VizItem::new("Tablet", 21.0),
                    ],
                    Default::default(),
                );

                ui.treemap(
                    "tree",
                    &[
                        VizItem::new("src", 60.0),
                        VizItem::new("docs", 25.0),
                        VizItem::new("tests", 15.0),
                    ],
                    &mut selected,
                    TreemapOpts::new().height(180.0),
                );

                ui.activity_rings(
                    "rings",
                    &[
                        VizItem::new("Move", 0.8),
                        VizItem::new("Exercise", 0.5),
                        VizItem::new("Stand", 1.2),
                    ],
                    RingsOpts::new().size(160.0).center("82%").legend(true),
                );

                ui.scatter_chart(
                    "scatter",
                    &[ScatterSeries::new(&POINTS).name("Runs").sizes(&SIZES)],
                    ScatterOpts::new().height(200.0).x_label("t").y_label("v"),
                );

                ui.radar_chart(
                    "radar",
                    &[
                        Series::new(&[3.0, 2.0, 4.0, 1.0]).name("Now"),
                        Series::new(&[2.0, 3.0, 2.0, 3.0]).name("Before"),
                    ],
                    &["speed", "size", "cost", "risk"],
                    RadarOpts::new().size(180.0),
                );

                ui.funnel(
                    "funnel",
                    &[
                        VizItem::new("Visited", 1000.0),
                        VizItem::new("Signed up", 420.0),
                        VizItem::new("Paid", 96.0),
                    ],
                    FunnelOpts::new().height(180.0),
                );

                let clicked = ui.sankey(
                    "sankey",
                    &["Search", "Direct", "Signup", "Paid"],
                    &[
                        SankeyLink::new(0, 2, 620.0),
                        SankeyLink::new(1, 2, 280.0),
                        SankeyLink::new(2, 3, 310.0),
                    ],
                    SankeyOpts::new().height(200.0),
                );
                assert_eq!(clicked, -1, "a sankey click without input");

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

                ui.loader(LoaderOpts::new().style(LoaderStyle::Orbit).size(28.0));

                ui.spotlight("spot", SpotlightOpts::new().beam(true), |ui| {
                    ui.text("Highlighted");
                });

                ui.button("Target", Default::default());
                tour_id = ui.last_id();
                let action = ui.tour(
                    "tour",
                    &[
                        TourStep::new(tour_id)
                            .title("Start here")
                            .body("The first step."),
                        TourStep::centered().title("Done").placement(Placement::Top),
                    ],
                    &mut step,
                    TourOpts::new().width(280.0),
                );
                if frame == 1 {
                    assert_eq!(
                        action,
                        TourAction::None,
                        "the tour advanced without a click"
                    );
                }

                ui.reorder("order", &mut order, |ui, position| {
                    ui.list_item(&format!("row {position}"), Default::default());
                });
            });
        });
    }

    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "empty draw data");
    assert_eq!(order, [0, 1, 2], "the order changed without a drag");
    assert_eq!(selected, -1, "the treemap selected without a click");
    assert_eq!(step, 0, "the tour step moved without a click");
}
