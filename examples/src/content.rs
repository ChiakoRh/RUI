use ryuko::{
    BoxOpts, CodeEditorOpts, CodeOpts, Color, Context, Date, DateOpts, DiffOpts, JsonOpts,
    MarkdownOpts, NumberOpts, TextBuffer, Token,
};

const README: &str = "\
## What's new

Ryuko now wraps CUI's **content** widgets, so a page can mix rich text,
code and data without leaving the immediate-mode frame.

- [x] markdown with tables and task lists
- [x] syntax-highlighted code
- [x] a diff view
";

const CODE: &str = "\
fn main() {
    let mut ctx = Context::headless(820, 700);
    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| ui.heading(\"Hello\", 2));
    }
}
";

const BEFORE: &str = "\
fn radius(px: f32) -> f32 {
    let base = 6.0;
    base + px * 0.5
}
";

const AFTER: &str = "\
fn radius(px: f32, scale: f32) -> f32 {
    let base = 6.0 * scale;
    base + px * 0.5 * scale
}
";

const JSON: &str =
    r#"{"name": "ryuko", "version": "0.1.0", "tags": ["cui", "gui"], "done": false}"#;

fn main() {
    let mut ctx = Context::headless(820, 960);
    ctx.set_reduced_motion(true);

    let mut date = Date::new(2026, 11, 26);
    let mut color = Color::token(Token::Accent);
    let mut count = 4.0;
    let mut change = -1;
    let mut source = TextBuffer::with_capacity(
        "fn radius(px: f32) -> f32 {\n    let base = 6.0;\n    base + px * 0.5\n}\n",
        4096,
    );

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(20.0).gap(14.0), |ui| {
                ui.heading("Content", 2);
                ui.markdown("readme", README, MarkdownOpts::new());

                ui.code_block(
                    "code",
                    CODE,
                    CodeOpts::new()
                        .lang("rust")
                        .title("main.rs")
                        .line_numbers(true),
                );

                ui.row(BoxOpts::new().gap(14.0), |ui| {
                    ui.json_view("json", JSON, JsonOpts::new().expand_depth(1));

                    ui.column(BoxOpts::new().gap(10.0), |ui| {
                        ui.date_picker("date", &mut date, DateOpts::new().label("Release date"));
                        ui.number(
                            "count",
                            &mut count,
                            0.0,
                            20.0,
                            NumberOpts::new().label("Items").suffix("rows"),
                        );
                        ui.color_picker("color", &mut color);
                    });
                });

                ui.diff_view(
                    "diff",
                    BEFORE,
                    AFTER,
                    &mut change,
                    DiffOpts::new()
                        .language("rust")
                        .old_title("radius.rs (before)")
                        .new_title("radius.rs"),
                );

                ui.code_editor(
                    "editor",
                    &mut source,
                    CodeEditorOpts::new()
                        .lang("rust")
                        .height(170.0)
                        .placeholder("Type some Rust"),
                );
            });
        });
    }

    let path = "assets/screenshots/ryuko-content.png";
    assert!(ctx.write_png(path), "could not write {path}");
    println!("wrote {path}");
}
