use ryuko::{
    icons, BoxOpts, Context, DocTab, DocTabsOpts, DockItemOpts, DockOpts, MenuBarMenuOpts,
    MenuBarOpts, Size, StatusBarOpts, StatusItemOpts, StatusProgressOpts, TabBarItem, TabBarOpts,
    ToolOpts, ToolbarOpts, ToolbarStyle,
};

#[test]
fn chrome_widgets_render() {
    let mut ctx = Context::headless(900, 700);
    ctx.set_reduced_motion(true);

    let mut selected = 0;
    let mut mode = 0;
    let mut zoom = 1;
    let mut bold = false;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().width(Size::Fill), |ui| {
                ui.menu_bar("bar", MenuBarOpts::new(), |ui| {
                    ui.menu_bar_menu("File", MenuBarMenuOpts::new(), |ui| {
                        ui.menu_item("New", Default::default());
                        ui.menu_separator();
                        ui.menu_item("Quit", Default::default());
                    });
                    ui.menu_bar_menu("Edit", MenuBarMenuOpts::new().mnemonic('e'), |ui| {
                        ui.menu_item("Undo", Default::default());
                    });
                });

                ui.toolbar(
                    "tools",
                    ToolbarOpts::new().style(ToolbarStyle::Grouped),
                    |ui| {
                        ui.toolbar_group(|ui| {
                            ui.toolbar_button(icons::UNDO_2, ToolOpts::new().tooltip("Undo"));
                            ui.toolbar_toggle(
                                icons::BOLD,
                                &mut bold,
                                ToolOpts::new().tooltip("Bold"),
                            );
                        });
                        ui.toolbar_group(|ui| {
                            ui.toolbar_radio(
                                "align",
                                &[icons::ALIGN_LEFT, icons::LIST, icons::TYPE],
                                &mut mode,
                                &["Left", "Center", "Right"],
                            );
                            ui.toolbar_cycle(
                                "zoom",
                                &["1x", "2x", "4x"],
                                &mut zoom,
                                ToolOpts::new(),
                            );
                        });
                        ui.toolbar_spacer();
                        ui.toolbar_primary(icons::SPARKLES, ToolOpts::new().tooltip("Generate"));
                    },
                );

                ui.doc_tabs(
                    "docs",
                    &[
                        DocTab::new("main.rs").dirty(true),
                        DocTab::new("lib.rs").icon(icons::FILE_TEXT),
                    ],
                    &mut selected,
                    DocTabsOpts::new().shortcuts(true),
                );

                ui.row(BoxOpts::new().gap(16.0).pad(12.0), |ui| {
                    ui.progress_ring("CPU", 0.64, 96.0);
                    ui.meter("Storage", 320.0, 512.0, "GB");
                });

                ui.button("Right click me", Default::default());
                ui.context_menu("ctx", |ui| {
                    ui.menu_item("Copy", Default::default());
                });

                ui.dock("dock", DockOpts::new(), |ui| {
                    ui.dock_item(
                        icons::TERMINAL,
                        "Terminal",
                        DockItemOpts::new().running(true),
                    );
                    ui.dock_item(icons::MAIL, "Mail", DockItemOpts::new().badge(4));
                    ui.dock_separator();
                });

                ui.tab_bar(
                    "tabs",
                    &[
                        TabBarItem::new("Home").icon(icons::HOUSE).badge(2),
                        TabBarItem::new("Search").icon(icons::SEARCH),
                    ],
                    &mut selected,
                    TabBarOpts::new(),
                );

                ui.status_bar("status", StatusBarOpts::new(), |ui| {
                    ui.status_text("Ready", StatusItemOpts::new().tone(ryuko::Tone::Success));
                    ui.status_spacer();
                    ui.status_progress(0.4, StatusProgressOpts::new().width(80.0));
                    ui.status_item("UTF-8", StatusItemOpts::new());
                });
            });
        });
    }

    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "empty draw data");
    assert_eq!(selected, 0, "the selection changed without a click");
    assert_eq!(mode, 0, "the radio changed without a click");
    assert!(!bold, "the toggle flipped without a click");
}
