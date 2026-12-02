use ryuko::{
    BoxOpts, CardOpts, Column, Context, ListItemOpts, ScrollOpts, Size, SplitOpts, TableOpts,
    TabsOpts, TextAlign,
};

fn main() {
    let mut ctx = Context::headless(720, 640);
    ctx.set_reduced_motion(true);

    let mut tab = 0;
    let mut ratio = 0.45f32;

    ctx.frame(1.0 / 60.0, |ui| {
        ui.column(BoxOpts::new().pad(20.0).gap(12.0), |ui| {
            ui.heading("Layout", 2);
            ui.tabs(
                "tabs",
                &["Overview", "Details", "History"],
                &mut tab,
                TabsOpts::new(),
            );

            ui.row(BoxOpts::new().gap(12.0), |ui| {
                for (title, value) in [
                    ("Requests", "1.2M"),
                    ("Errors", "0.4%"),
                    ("Latency", "82ms"),
                ] {
                    ui.card(CardOpts::new().pad(16.0).width(Size::Fill), |ui| {
                        ui.secondary(title);
                        ui.heading(value, 3);
                    });
                }
            });

            ui.split(
                "split",
                &mut ratio,
                SplitOpts::new().vertical(false).height(Size::Px(220.0)),
                |ui| {
                    ui.card(CardOpts::new().pad(12.0).gap(4.0), |ui| {
                        ui.secondary("Activity");
                        ui.scroll(ScrollOpts::new().height(Size::Px(150.0)), |ui| {
                            for index in 0..20 {
                                ui.list_item(
                                    &format!("Event {index}"),
                                    ListItemOpts::new().trailing("now"),
                                );
                            }
                        });
                    });
                },
                |ui| {
                    ui.table(
                        "table",
                        &[
                            Column::new("Name"),
                            Column::new("Value").align(TextAlign::Right),
                        ],
                        TableOpts::new().striped(true),
                        |table| {
                            for (name, value) in [("Alpha", "1"), ("Beta", "2"), ("Gamma", "3")] {
                                table.row(false, |row| {
                                    row.text(name);
                                    row.text(value);
                                });
                            }
                        },
                    );
                },
            );
        });
    });

    let path = "assets/screenshots/ryuko-layout.png";
    assert!(ctx.write_png(path), "could not write {path}");
    println!("wrote {path}");
}
