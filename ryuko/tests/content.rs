use ryuko::{
    BoxOpts, CodeEditorOpts, CodeOpts, Color, Context, Date, DateOpts, DiffOpts, JsonOpts,
    MarkdownOpts, NumberOpts, Size, TextBuffer, Token,
};

const MARKDOWN: &str = "\
# Release notes

The **1.5.0** release adds `canvas` drawing and a *markdown* view.

- [x] charts
- [x] diff view

| Widget | Status |
| --- | --- |
| code | ready |
| json | ready |
";

const CODE: &str = "fn main() {\n    println!(\"hello\");\n}\n";

const BEFORE: &str = "fn main() {\n    let x = 1;\n    println!(\"{}\", x);\n}\n";
const AFTER: &str =
    "fn main() {\n    let x = 2;\n    let y = x + 1;\n    println!(\"{}\", y);\n}\n";

#[test]
fn content_widgets_render() {
    let mut ctx = Context::headless(760, 900);
    ctx.set_reduced_motion(true);

    let mut date = Date::new(2026, 11, 26);
    let mut color = Color::token(Token::Accent);
    let mut count = 3.0;
    let mut change = -1;
    let mut source = TextBuffer::with_capacity("fn main() {\n    \n}\n", 4096);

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

                let diff = ui.diff_view(
                    "diff",
                    BEFORE,
                    AFTER,
                    &mut change,
                    DiffOpts::new()
                        .language("rust")
                        .old_title("before.rs")
                        .new_title("after.rs"),
                );
                assert!(diff.changes > 0, "the diff found no change");
                assert!(diff.added > 0 && diff.removed > 0, "no line counts");

                let editor = ui.code_editor(
                    "editor",
                    &mut source,
                    CodeEditorOpts::new()
                        .lang("rust")
                        .height(160.0)
                        .marks(&[ryuko::TextMark {
                            start: 12,
                            end: 16,
                            color: 0,
                        }]),
                );
                assert!(!editor.changed, "the editor changed without input");
                assert_eq!(editor.line_count, 4, "wrong line count");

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
    assert_eq!(
        source.as_str(),
        "fn main() {\n    \n}\n",
        "the editor text changed without input"
    );
}
