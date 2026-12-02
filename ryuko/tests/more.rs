use ryuko::{
    AlertOpts, AvatarOpts, BoxOpts, Context, EmptyOpts, MenuItemOpts, MenuOpts, MetricOpts,
    NavOpts, PopoverOpts, SheetOpts, Size, SpinnerOpts, SpinnerStyle, TimelineOpts, Tone, TreeOpts,
};

#[test]
fn navigation_overlays_and_data_render() {
    let mut ctx = Context::headless(800, 800);
    ctx.set_reduced_motion(true);

    let mut page = 1;
    let mut accordion_open = true;
    let mut tree_open = true;
    let mut leaf_open = false;
    let mut sheet_open = false;
    let mut tree_hits = 0;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(16.0).gap(10.0), |ui| {
                ui.nav_section("Main");
                ui.nav_item("Dashboard", NavOpts::new().selected(true).badge("3"));
                ui.nav_item("Settings", NavOpts::new());

                assert_eq!(ui.breadcrumb(&["Home", "Projects", "Ryuko"]), None);
                ui.pagination("pages", &mut page, 8);
                ui.stepper(&["Cart", "Address", "Payment"], 1);

                ui.accordion("Advanced", &mut accordion_open, |ui| {
                    ui.text("Hidden until opened");
                });

                ui.tree_node("src", &mut tree_open, TreeOpts::new(), |ui| {
                    tree_hits += 1;
                    ui.tree_node(
                        "main.rs",
                        &mut leaf_open,
                        TreeOpts::new().leaf(true),
                        |_| {},
                    );
                });

                ui.alert(
                    "Heads up",
                    AlertOpts::new()
                        .description("This is an inline alert")
                        .tone(Tone::Info)
                        .dismissible(true),
                );

                ui.menu("Actions", MenuOpts::new(), |ui| {
                    ui.menu_label("File");
                    ui.menu_item("Rename", MenuItemOpts::new());
                    ui.menu_separator();
                    ui.menu_item("Delete", MenuItemOpts::new().danger(true));
                });

                ui.button("Anchor", Default::default());
                ui.popover("details", PopoverOpts::new(), |ui| {
                    ui.text("Never built: the popover starts closed");
                });
                ui.tooltip("A tooltip");

                ui.sheet("Filters", &mut sheet_open, SheetOpts::new(), |ui| {
                    ui.text("Never built: the sheet starts closed");
                });

                ui.row(BoxOpts::new().gap(8.0), |ui| {
                    ui.avatar("Ada Lovelace", AvatarOpts::new().status("online"));
                    ui.avatar_group(&["Ada", "Grace", "Alan", "Linus"], 3, 28.0);
                });

                ui.metric(
                    "Requests",
                    "1.2M",
                    MetricOpts::new()
                        .delta(4.2)
                        .spark(&[3.0, 6.0, 4.0, 8.0, 7.0])
                        .width(Size::Px(200.0)),
                );

                ui.timeline_item(
                    "Deployed",
                    TimelineOpts::new().time("2h ago").tone(Tone::Success),
                );
                ui.timeline_item("Opened", TimelineOpts::new().last(true));

                ui.empty_state(
                    "Nothing here",
                    EmptyOpts::new()
                        .description("Create the first item")
                        .action("New"),
                );

                ui.row(BoxOpts::new().gap(12.0), |ui| {
                    ui.spinner(24.0, SpinnerOpts::new());
                    ui.spinner(24.0, SpinnerOpts::new().style(SpinnerStyle::Orbit));
                    ui.skeleton(Size::Px(160.0), 12.0);
                });
            });
        });
    }

    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "empty draw data");
    assert_eq!(page, 1, "pagination changed without a click");
    assert!(tree_hits > 0, "the open tree node built no children");
}

#[test]
fn a_closed_accordion_builds_nothing() {
    let mut ctx = Context::headless(400, 300);
    ctx.set_reduced_motion(true);

    let mut open = false;
    let mut built = 0;

    ctx.frame(1.0 / 60.0, |ui| {
        ui.accordion("Closed", &mut open, |ui| {
            built += 1;
            ui.text("body");
        });
    });

    assert_eq!(built, 0, "a closed accordion built its body");
}
