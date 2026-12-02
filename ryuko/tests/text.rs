use ryuko::{BoxOpts, Context, Font, FontRole, TextMetrics};

fn measure(ctx: &mut Context, text: &str) -> TextMetrics {
    let mut metrics = TextMetrics::default();
    ctx.frame(1.0 / 60.0, |ui| {
        metrics = ui.measure_text(text, 13.0, FontRole::Body);
    });
    metrics
}

#[test]
fn measures_text() {
    let mut ctx = Context::headless(200, 120);
    let narrow = measure(&mut ctx, "Hello");
    let wide = measure(&mut ctx, "Hello world");

    assert!(narrow.width > 0.0, "no width: {narrow:?}");
    assert!(narrow.height > 0.0, "no height: {narrow:?}");
    assert!(
        narrow.line_height > 13.0,
        "line height should exceed the size: {narrow:?}"
    );
    assert!(
        wide.width > narrow.width,
        "a longer string should be wider: {wide:?} vs {narrow:?}"
    );

    // Two lines are taller than one.
    let two = measure(&mut ctx, "Hello\nworld");
    assert!(two.height > narrow.height, "two lines: {two:?}");
}

#[test]
fn text_helpers_draw() {
    let mut ctx = Context::headless(300, 220);
    ctx.set_reduced_motion(true);

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(12.0), |ui| {
                ui.label("Name");
                ui.text("A paragraph");
                ui.secondary("A hint");
                ui.code("fn main()");
                ui.kbd("Ctrl K");
                ui.link("Open");
                ui.spacer();
                ui.gap(8.0);
            });
        });
    }

    let (vertices, commands) = ctx.draw_counts();
    assert!(
        vertices > 0 && commands > 0,
        "empty draw data: {vertices} vertices, {commands} commands"
    );
}

#[test]
fn a_missing_font_file_loads_nothing() {
    let mut ctx = Context::headless(200, 120);
    let mut font = Font::NONE;
    ctx.frame(1.0 / 60.0, |ui| {
        font = ui.load_font_file("no-such-font.ttf");
    });
    assert!(font.is_none(), "a missing file should not load");
}
