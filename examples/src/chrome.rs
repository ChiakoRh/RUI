use ryuko::{
    icons, BoxOpts, Color, Context, DocTab, DocTabsOpts, DockItemOpts, DockOpts, MenuBarMenuOpts,
    MenuBarOpts, MetricOpts, Size, StatusBarOpts, StatusItemOpts, StatusProgressOpts, TabBarItem,
    TabBarOpts, Tone, ToolOpts, ToolbarOpts, ToolbarStyle,
};

fn main() {
    let mut ctx = Context::headless(900, 720);
    ctx.set_reduced_motion(true);

    let mut doc = 0;
    let mut align = 0;
    let mut zoom = 1;
    let mut bold = false;
    let mut page = 0;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().width(Size::Fill), |ui| {
                ui.menu_bar("bar", MenuBarOpts::new(), |ui| {
                    ui.menu_bar_menu("File", MenuBarMenuOpts::new(), |ui| {
                        ui.menu_item("New", Default::default());
                        ui.menu_item("Open...", Default::default());
                        ui.menu_separator();
                        ui.menu_item("Quit", Default::default());
                    });
                    ui.menu_bar_menu("Edit", MenuBarMenuOpts::new().mnemonic('e'), |ui| {
                        ui.menu_item("Undo", Default::default());
                        ui.menu_item("Redo", Default::default());
                    });
                    ui.menu_bar_menu("View", MenuBarMenuOpts::new(), |ui| {
                        ui.menu_item("Zoom in", Default::default());
                        ui.menu_item("Zoom out", Default::default());
                    });
                });

                ui.toolbar(
                    "tools",
                    ToolbarOpts::new().style(ToolbarStyle::Grouped),
                    |ui| {
                        ui.toolbar_group(|ui| {
                            ui.toolbar_button(icons::UNDO_2, ToolOpts::new().tooltip("Undo"));
                            ui.toolbar_button(icons::REDO_2, ToolOpts::new().tooltip("Redo"));
                        });
                        ui.toolbar_group(|ui| {
                            ui.toolbar_toggle(
                                icons::BOLD,
                                &mut bold,
                                ToolOpts::new().tooltip("Bold"),
                            );
                            ui.toolbar_radio(
                                "align",
                                &[icons::ALIGN_LEFT, icons::LIST, icons::TYPE],
                                &mut align,
                                &["Left", "List", "Type"],
                            );
                        });
                        ui.toolbar_group(|ui| {
                            ui.toolbar_cycle(
                                "zoom",
                                &["1x", "2x", "4x"],
                                &mut zoom,
                                ToolOpts::new(),
                            );
                        });
                        ui.toolbar_spacer();
                        ui.toolbar_primary(icons::SPARKLES, ToolOpts::new().label("Generate"));
                    },
                );

                ui.doc_tabs(
                    "docs",
                    &[
                        DocTab::new("main.rs").dirty(true),
                        DocTab::new("lib.rs").icon(icons::FILE_TEXT),
                        DocTab::new("README.md").icon(icons::FILE_TEXT),
                    ],
                    &mut doc,
                    DocTabsOpts::new().shortcuts(true),
                );

                ui.column(BoxOpts::new().pad(16.0).gap(14.0), |ui| {
                    ui.row(BoxOpts::new().gap(12.0), |ui| {
                        ui.metric(
                            "CPU",
                            "64%",
                            MetricOpts::new()
                                .width(Size::Fill)
                                .spark(&[0.4, 0.5, 0.6, 0.55, 0.64]),
                        );
                        ui.metric(
                            "Memory",
                            "2.1 GB",
                            MetricOpts::new()
                                .width(Size::Fill)
                                .delta(-3.5)
                                .lower_is_better(true),
                        );
                        ui.metric("Uptime", "9d 4h", MetricOpts::new().width(Size::Fill));
                    });

                    ui.row(BoxOpts::new().gap(24.0).pad(8.0), |ui| {
                        ui.progress_ring("Disk", 0.62, 110.0);
                        ui.progress_ring("Load", 0.38, 110.0);
                        ui.column(BoxOpts::new().gap(10.0).width(Size::Fill), |ui| {
                            ui.meter("Storage", 320.0, 512.0, "GB");
                            ui.meter("Bandwidth", 68.0, 200.0, "GB");
                            ui.meter("Seats", 7.0, 12.0, "users");
                        });
                    });

                    ui.row(BoxOpts::new().gap(12.0), |ui| {
                        ui.button("Right click for menu", Default::default());
                        ui.icon(icons::TERMINAL, 18.0, Color::token(ryuko::Token::Accent));
                    });
                    ui.context_menu("ctx", |ui| {
                        ui.menu_item("Copy", Default::default());
                        ui.menu_item("Paste", Default::default());
                        ui.menu_separator();
                        ui.menu_item("Clear", Default::default());
                    });
                });

                ui.tab_bar(
                    "pages",
                    &[
                        TabBarItem::new("Home").icon(icons::HOUSE),
                        TabBarItem::new("Search").icon(icons::SEARCH).badge(2),
                        TabBarItem::new("Mail").icon(icons::MAIL).badge(4),
                    ],
                    &mut page,
                    TabBarOpts::new(),
                );

                ui.dock("dock", DockOpts::new(), |ui| {
                    ui.dock_item(
                        icons::TERMINAL,
                        "Terminal",
                        DockItemOpts::new().running(true),
                    );
                    ui.dock_item(
                        icons::FILE_TEXT,
                        "Editor",
                        DockItemOpts::new().running(true),
                    );
                    ui.dock_separator();
                    ui.dock_item(icons::MAIL, "Mail", DockItemOpts::new().badge(4));
                    ui.dock_item(
                        icons::SETTINGS,
                        "Settings",
                        DockItemOpts::new().color(Color::token(ryuko::Token::Series3)),
                    );
                });

                ui.status_bar("status", StatusBarOpts::new(), |ui| {
                    ui.status_text("Ready", StatusItemOpts::new().tone(Tone::Success));
                    ui.status_item("main.rs", StatusItemOpts::new().icon(icons::FILE_TEXT));
                    ui.status_spacer();
                    ui.status_progress(0.4, StatusProgressOpts::new().width(90.0));
                    ui.status_item("UTF-8", StatusItemOpts::new());
                    ui.status_item("Ln 12, Col 3", StatusItemOpts::new());
                });
            });
        });
    }

    let path = "assets/screenshots/ryuko-chrome.png";
    assert!(ctx.write_png(path), "could not write {path}");
    println!("wrote {path}");
}
