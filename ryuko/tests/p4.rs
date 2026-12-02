use ryuko::{
    icons, BoxOpts, CardStackOpts, CarouselOpts, Context, DockPanelOpts, DockspaceOpts,
    MenuItemOpts, ScrollOpts, SwipeAction, TocItem, Tone, UserMenuOpts,
};

#[test]
fn p4_navigation_renders() {
    let mut ctx = Context::headless(900, 700);
    ctx.set_reduced_motion(true);

    let mut stack = 0;
    let mut swipe = -1;
    let mut slide = 0;
    let mut active = -1;
    let mut menu_open = false;
    let mut panels = [true, true];
    let mut layout = None;

    for frame in 0..3 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(16.0).gap(12.0), |ui| {
                ui.button_group(|ui| {
                    ui.button("Day", ryuko::ButtonOpts::new());
                    ui.button("Week", ryuko::ButtonOpts::new());
                    ui.button("Month", ryuko::ButtonOpts::new());
                });

                stack = ui.card_stack("deck", 3, CardStackOpts::new().height(120.0), |ui| {
                    for depth in 0..3 {
                        ui.card_stack_item(depth, |ui| ui.text("card"));
                    }
                });

                ui.carousel(
                    "tour",
                    2,
                    &mut slide,
                    CarouselOpts::new().height(100.0).looping(true),
                    |ui| {
                        for _ in 0..2 {
                            ui.carousel_slide(|ui| ui.text("slide"));
                        }
                    },
                );

                swipe = ui.swipe_item(
                    "row",
                    &[SwipeAction::new(icons::TRASH_2, "Delete").tone(Tone::Danger)],
                    &[SwipeAction::new(icons::STAR, "Star")],
                    |ui| ui.text("Swipe me"),
                );

                ui.scroll(
                    ScrollOpts::new().id("body").height(ryuko::Size::Px(120.0)),
                    |ui| {
                        ui.toc_anchor("one");
                        ui.text("Section one");
                        ui.toc_anchor("two");
                        ui.text("Section two");
                    },
                );
                active = ui.toc(
                    "body",
                    &[
                        TocItem::new("One", "one"),
                        TocItem::new("Two", "two").level(1),
                    ],
                );

                menu_open = ui.user_menu(
                    "Ada Lovelace",
                    UserMenuOpts::new()
                        .detail("ada@example.com")
                        .status("online"),
                    |ui| {
                        ui.menu_item("Settings", MenuItemOpts::new());
                        ui.menu_item("Sign out", MenuItemOpts::new().danger(true));
                    },
                );

                ui.dockspace(
                    "dock1",
                    DockspaceOpts::new()
                        .height(ryuko::Size::Px(200.0))
                        .layout("dock1 h0.5([*Scene],v0.6([*Viewport],[*Log]))"),
                    |ui| {
                        for (index, title) in ["Scene", "Viewport", "Log"].iter().enumerate() {
                            ui.dock_panel(
                                title,
                                &mut panels[index % 2],
                                DockPanelOpts::new(),
                                |ui| ui.text("panel body"),
                            );
                        }
                    },
                );

                if frame == 2 {
                    layout = ui.dock_save("dock1");
                }
            });
        });
    }

    assert_eq!(stack, 0, "no input must not flick a card");
    assert_eq!(swipe, -1, "no input must not choose a swipe action");
    assert_eq!(slide, 0, "the first slide stays shown");
    assert!(
        (0..2).contains(&active),
        "active section out of range: {active}"
    );
    assert!(!menu_open, "a closed user menu stays closed");
    assert!(panels[0] && panels[1], "panels stay open");

    let saved = layout.expect("a dockspace with panels saves a layout");
    assert!(saved.starts_with("dock1"), "unexpected layout: {saved}");
    assert!(saved.contains("Scene"), "unexpected layout: {saved}");
}

#[test]
fn p4_dock_load_rejects_malformed_text() {
    let mut ctx = Context::headless(400, 300);
    let mut open = true;
    ctx.frame(1.0 / 60.0, |ui| {
        ui.dockspace("d", DockspaceOpts::new(), |ui| {
            ui.dock_panel("A", &mut open, DockPanelOpts::new(), |ui| ui.text("a"));
        });
    });

    let mut loaded = None;
    ctx.frame(1.0 / 60.0, |ui| {
        loaded = Some(ui.dock_load("d", "h0.5([*A],)"));
    });
    assert_eq!(loaded, Some(false), "malformed text must be rejected");
}
