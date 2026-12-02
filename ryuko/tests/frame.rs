use ryuko::{BoxOpts, ButtonOpts, Context, MouseButton, Rect};

fn frame(ctx: &mut Context, clicks: &mut u32) -> Rect {
    let mut rect = Rect::default();
    ctx.frame(1.0 / 60.0, |ui| {
        ui.column(BoxOpts::new().pad(20.0), |ui| {
            if ui.button("Go", ButtonOpts::new()) {
                *clicks += 1;
            }
            rect = ui.last_rect();
        });
    });
    rect
}

#[test]
fn renders_and_clicks() {
    let mut ctx = Context::headless(400, 300);
    ctx.set_reduced_motion(true);

    let mut clicks = 0;
    // `last_rect` reports the previous frame's layout, so the first one is empty.
    frame(&mut ctx, &mut clicks);
    let rect = frame(&mut ctx, &mut clicks);
    assert!(rect.w > 0.0 && rect.h > 0.0, "no button rect: {rect:?}");

    let (vertices, commands) = ctx.draw_counts();
    assert!(
        vertices > 0 && commands > 0,
        "empty draw data: {vertices} vertices, {commands} commands"
    );

    let (x, y) = rect.center();
    ctx.mouse_move(x, y);
    frame(&mut ctx, &mut clicks);
    ctx.mouse_button(MouseButton::Left, true);
    frame(&mut ctx, &mut clicks);
    ctx.mouse_button(MouseButton::Left, false);
    frame(&mut ctx, &mut clicks);

    assert_eq!(clicks, 1, "the button did not fire");
}

#[test]
fn renders_a_png() {
    let mut ctx = Context::headless(200, 120);
    ctx.set_reduced_motion(true);
    let mut clicks = 0;
    frame(&mut ctx, &mut clicks);

    let path = std::env::temp_dir().join("ryuko-test.png");
    let path = path.to_str().unwrap();
    assert!(ctx.write_png(path), "could not write {path}");
    let size = std::fs::metadata(path).unwrap().len();
    assert!(size > 0, "the PNG is empty");
}
