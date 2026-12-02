use ryuko::{
    icons, AlertOpts, AvatarOpts, BoxOpts, Context, MetricOpts, NavOpts, Size, SpinnerOpts,
    SpinnerStyle, TimelineOpts, Tone, TreeOpts,
};

fn main() {
    let mut ctx = Context::headless(820, 720);
    ctx.set_reduced_motion(true);

    let mut accordion_open = true;
    let mut tree_open = true;
    let mut leaf_open = false;
    let mut page = 0;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.row(BoxOpts::new().gap(20.0).pad(20.0), |ui| {
                ui.column(BoxOpts::new().width(Size::Px(180.0)).gap(4.0), |ui| {
                    ui.nav_section("Workspace");
                    ui.nav_item(
                        "Overview",
                        NavOpts::new().icon(icons::LAYOUT_DASHBOARD).selected(true),
                    );
                    ui.nav_item("Deployments", NavOpts::new().icon(icons::ROCKET).badge("3"));
                    ui.nav_item("Logs", NavOpts::new().icon(icons::TERMINAL));
                    ui.nav_section("Settings");
                    ui.nav_item("Members", NavOpts::new().icon(icons::USERS));
                    ui.nav_item("Billing", NavOpts::new().icon(icons::CREDIT_CARD));
                });

                ui.column(BoxOpts::new().gap(12.0).width(Size::Fill), |ui| {
                    ui.breadcrumb(&["Projects", "Ryuko", "Deployments"]);
                    ui.heading("Deployments", 2);
                    ui.stepper(&["Build", "Test", "Deploy"], 2);

                    ui.alert(
                        "Deploying to production",
                        AlertOpts::new()
                            .description("The last release is rolling out to 3 regions.")
                            .tone(Tone::Info),
                    );

                    ui.row(BoxOpts::new().gap(12.0), |ui| {
                        ui.metric(
                            "Requests",
                            "1.2M",
                            MetricOpts::new()
                                .delta(4.2)
                                .spark(&[3.0, 6.0, 4.0, 8.0, 7.0, 9.0])
                                .width(Size::Fill),
                        );
                        ui.metric(
                            "Error rate",
                            "0.4%",
                            MetricOpts::new()
                                .delta(-1.1)
                                .lower_is_better(true)
                                .width(Size::Fill),
                        );
                        ui.metric(
                            "p95 latency",
                            "82ms",
                            MetricOpts::new()
                                .delta(2.0)
                                .lower_is_better(true)
                                .width(Size::Fill),
                        );
                    });

                    ui.accordion("Pipeline", &mut accordion_open, |ui| {
                        ui.tree_node("src", &mut tree_open, TreeOpts::new(), |ui| {
                            ui.tree_node(
                                "main.rs",
                                &mut leaf_open,
                                TreeOpts::new().leaf(true),
                                |_| {},
                            );
                            ui.tree_node(
                                "lib.rs",
                                &mut leaf_open,
                                TreeOpts::new().leaf(true),
                                |_| {},
                            );
                        });
                    });

                    ui.heading("Activity", 3);
                    ui.timeline_item(
                        "Release 1.5.0 deployed",
                        TimelineOpts::new().time("2h ago").tone(Tone::Success),
                    );
                    ui.timeline_item(
                        "Tests passed",
                        TimelineOpts::new()
                            .time("3h ago")
                            .description("412 tests in 38s"),
                    );
                    ui.timeline_item(
                        "Build started",
                        TimelineOpts::new().time("3h ago").last(true),
                    );

                    ui.row(BoxOpts::new().gap(10.0), |ui| {
                        ui.avatar("Ada Lovelace", AvatarOpts::new().status("online"));
                        ui.avatar("Grace Hopper", AvatarOpts::new().status("busy"));
                        ui.spinner(20.0, SpinnerOpts::new().style(SpinnerStyle::Orbit));
                        ui.skeleton(Size::Px(120.0), 10.0);
                    });

                    ui.pagination("pages", &mut page, 6);
                });
            });
        });
    }

    let path = "assets/screenshots/ryuko-more.png";
    assert!(ctx.write_png(path), "could not write {path}");
    println!("wrote {path}");
}
