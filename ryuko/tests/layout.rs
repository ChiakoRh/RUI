use ryuko::{
    BoxOpts, CardOpts, Column, Context, ScrollOpts, Size, SplitOpts, TableOpts, TabsOpts, TextAlign,
};

#[test]
fn layout_widgets_render() {
    let mut ctx = Context::headless(700, 700);
    ctx.set_reduced_motion(true);

    let mut tab = 0;
    let mut ratio = 0.5f32;
    let mut rows_built = 0;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(16.0).gap(8.0), |ui| {
                ui.card(CardOpts::new().hoverable(true), |ui| {
                    ui.text("Card body");
                });

                ui.tabs("tabs", &["One", "Two"], &mut tab, TabsOpts::new());

                ui.scroll(ScrollOpts::new().height(Size::Px(80.0)), |ui| {
                    for row in 0..10 {
                        ui.text(&format!("row {row}"));
                    }
                });

                ui.split(
                    "split",
                    &mut ratio,
                    SplitOpts::new()
                        .vertical(true)
                        .min_first(80.0)
                        .min_second(80.0),
                    |ui| ui.text("Left pane"),
                    |ui| ui.text("Right pane"),
                );

                ui.virtual_list("vlist", 1000, 24.0, Size::Px(100.0), |ui, index| {
                    rows_built += 1;
                    ui.text(&format!("item {index}"));
                });

                ui.table(
                    "table",
                    &[
                        Column::new("Name"),
                        Column::new("Value").align(TextAlign::Right),
                    ],
                    TableOpts::new().striped(true).compact(true),
                    |table| {
                        table.row(false, |row| {
                            row.text("Alpha");
                            row.text("1");
                        });
                        table.row(true, |row| {
                            row.text("Beta");
                            row.text("2");
                        });
                    },
                );
            });
        });
    }

    let (vertices, commands) = ctx.draw_counts();
    assert!(
        vertices > 0 && commands > 0,
        "empty draw data: {vertices} vertices, {commands} commands"
    );
    assert!(rows_built > 0, "the virtual list built no rows");
}
