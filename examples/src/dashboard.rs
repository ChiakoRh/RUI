//! A dashboard window: metrics, a chart, a grid and an activity feed.

use ryuko::{
    App, AppDesc, BoxOpts, ButtonOpts, ButtonVariant, ChartOpts, GridColumn, GridOpts, GridState,
    MetricOpts, Series, Size, TextAlign, TimelineOpts, Token, Ui,
};

struct Deploy {
    name: &'static str,
    env: &'static str,
    status: &'static str,
}

fn main() {
    let mut app = App::new(AppDesc::new("Ryuko Dashboard").size(1080, 720));

    let weeks: [f32; 12] = [
        32.0, 41.0, 38.0, 52.0, 49.0, 61.0, 58.0, 72.0, 69.0, 81.0, 77.0, 92.0,
    ];
    let previous: [f32; 12] = [
        24.0, 30.0, 35.0, 39.0, 44.0, 41.0, 52.0, 55.0, 61.0, 63.0, 70.0, 74.0,
    ];
    let deploys = [
        Deploy {
            name: "api",
            env: "production",
            status: "shipped",
        },
        Deploy {
            name: "web",
            env: "production",
            status: "shipped",
        },
        Deploy {
            name: "api",
            env: "staging",
            status: "running",
        },
        Deploy {
            name: "worker",
            env: "staging",
            status: "running",
        },
        Deploy {
            name: "docs",
            env: "production",
            status: "queued",
        },
    ];
    let mut selected = GridState::new(deploys.len());

    while app.frame(|ui| {
        ui.row(
            BoxOpts::new().width(Size::Fill).height(Size::Fill).gap(0.0),
            |ui| {
                sidebar(ui);
                ui.column(
                    BoxOpts::new()
                        .width(Size::Grow(1.0))
                        .height(Size::Fill)
                        .pad(24.0)
                        .gap(18.0),
                    |ui| {
                        header(ui);
                        metrics(ui);
                        ui.boxed(
                            BoxOpts::new().width(Size::Fill).pad(16.0).radius(10.0),
                            |ui| {
                                ui.secondary("Requests per minute");
                                ui.line_chart(
                                    "traffic",
                                    &[
                                        Series::new(&weeks).name("This quarter"),
                                        Series::new(&previous).name("Last quarter"),
                                    ],
                                    ChartOpts::new().height(180.0).area(true),
                                );
                            },
                        );
                        ui.row(BoxOpts::new().width(Size::Fill).gap(18.0), |ui| {
                            ui.column(BoxOpts::new().width(Size::Grow(1.0)).gap(8.0), |ui| {
                                ui.secondary("Recent deploys");
                                ui.data_grid(
                                    "deploys",
                                    &[
                                        GridColumn::new("Service").width(120.0),
                                        GridColumn::new("Environment").width(130.0),
                                        GridColumn::new("Status").align(TextAlign::End),
                                    ],
                                    deploys.len() as i32,
                                    &mut selected,
                                    GridOpts::new()
                                        .striped(true)
                                        .selectable(true)
                                        .height(Size::Px(200.0)),
                                    |ui, row, _| {
                                        let deploy = &deploys[row as usize];
                                        ui.grid_cell_text(deploy.name);
                                        ui.grid_cell_text(deploy.env);
                                        ui.grid_cell_text(deploy.status);
                                    },
                                );
                            });
                            activity(ui);
                        });
                    },
                );
            },
        );
    }) {}
}

fn sidebar(ui: &mut Ui) {
    let edge = ui.token_color(Token::Border);
    ui.column(
        BoxOpts::new()
            .width(Size::Px(196.0))
            .height(Size::Fill)
            .pad(16.0)
            .gap(6.0)
            .border(1.0, edge),
        |ui| {
            ui.heading("Ryuko", 2);
            ui.muted("Operations");
            ui.gap(10.0);
            for (label, primary) in [
                ("Overview", true),
                ("Deploys", false),
                ("Incidents", false),
                ("Usage", false),
                ("Settings", false),
            ] {
                let opts = if primary {
                    ButtonOpts::new()
                        .variant(ButtonVariant::Secondary)
                        .full_width(true)
                } else {
                    ButtonOpts::new()
                        .variant(ButtonVariant::Ghost)
                        .full_width(true)
                };
                ui.button(label, opts);
            }
            ui.spacer();
            ui.muted("CUI 1.5.0 · MIT");
        },
    );
}

fn header(ui: &mut Ui) {
    ui.row(BoxOpts::new().width(Size::Fill).gap(12.0), |ui| {
        ui.column(BoxOpts::new().width(Size::Grow(1.0)).gap(2.0), |ui| {
            ui.heading("Overview", 1);
            ui.muted("Last 90 days, production only");
        });
        ui.button("Export", ButtonOpts::new().variant(ButtonVariant::Outline));
        ui.button(
            "New deploy",
            ButtonOpts::new().variant(ButtonVariant::Primary),
        );
    });
}

fn metrics(ui: &mut Ui) {
    let cards = [
        (
            "Requests",
            "1.84M",
            MetricOpts::new().delta(12.4).delta_label("vs last quarter"),
        ),
        (
            "Error rate",
            "0.21%",
            MetricOpts::new().delta(-0.08).lower_is_better(true),
        ),
        ("p95 latency", "184 ms", MetricOpts::new().delta(6.0)),
    ];
    ui.row(BoxOpts::new().width(Size::Fill).gap(12.0), |ui| {
        for (label, value, opts) in cards {
            ui.boxed(
                BoxOpts::new().width(Size::Grow(1.0)).pad(14.0).radius(10.0),
                |ui| {
                    ui.metric(label, value, opts);
                },
            );
        }
    });
}

fn activity(ui: &mut Ui) {
    let edge = ui.token_color(Token::Border);
    ui.column(
        BoxOpts::new()
            .width(Size::Px(300.0))
            .pad(16.0)
            .gap(4.0)
            .radius(10.0)
            .border(1.0, edge),
        |ui| {
            ui.secondary("Activity");
            ui.timeline_item(
                "api shipped to production",
                TimelineOpts::new()
                    .time("09:42")
                    .description("ada · 2m 14s"),
            );
            ui.timeline_item(
                "web shipped to production",
                TimelineOpts::new()
                    .time("09:20")
                    .description("grace · 1m 51s"),
            );
            ui.timeline_item(
                "rollback window closed",
                TimelineOpts::new()
                    .time("08:05")
                    .description("no incidents"),
            );
            ui.gap(10.0);
            ui.muted("Next deploy window at 14:00.");
        },
    );
}
