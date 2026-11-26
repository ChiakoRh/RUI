use rui::{
    BoxOpts, CodeOpts, Color, Context, Date, DateOpts, JsonOpts, MarkdownOpts, NumberOpts, Size,
    Token,
};

const MARKDOWN: &str = "\
# Release notes

The **1.5.0** release adds `canvas` drawing and a *markdown* view.

- [x] charts
- [ ] diff view

| Widget | Status |
| --- | --- |
| code | ready |
| json | ready |
";

const CODE: &str = "fn main() {\n    println!(\"hello\");\n}\n";

#[test]
fn content_widgets_render() {
    let mut ctx = Context::headless(760, 900);
    ctx.set_reduced_motion(true);

    let mut date = Date::new(2026, 11, 26);
    let mut color = Color::token(Token::Accent);
    let mut count = 3.0;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(16.0).gap(12.0), |ui| {
                ui.markdown("notes", MARKDOWN, MarkdownOpts::new().compact(true));

                ui.code_block(
                    "code",
                    CODE,
                    CodeOpts::new()
                        .lang("rust")
                        .title("main.rs")
                        .line_numbers(true)
                        .highlight(2, 2),
                );

                assert!(ui.json_view("json", r#"{"a": 1, "b": [true, null]}"#, JsonOpts::new()));
                assert!(!ui.json_view("bad", "{oops", JsonOpts::new()));

                ui.row(BoxOpts::new().gap(12.0), |ui| {
                    ui.date_picker("date", &mut date, DateOpts::new().label("Start"));
                    ui.number(
                        "count",
                        &mut count,
                        0.0,
                        10.0,
                        NumberOpts::new().suffix("items"),
                    );
                    ui.color_picker("color", &mut color);
                });

                ui.skeleton(Size::Pct(50.0), 8.0);
            });
        });
    }

    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "empty draw data");
    assert_eq!(
        date,
        Date::new(2026, 11, 26),
        "the date changed without input"
    );
    assert_eq!(count, 3.0, "the number changed without input");
}
