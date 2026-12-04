use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;

use ryuko::{CanvasOpts, Color, Context, FontRole, Rect, Size};

#[test]
fn canvas_paints_a_rect() {
    let mut ctx = Context::headless(200, 200);
    ctx.set_reduced_motion(true);

    let calls = Rc::new(Cell::new(0));
    let counter = Rc::clone(&calls);

    for _ in 0..2 {
        let counter = Rc::clone(&counter);
        ctx.frame(1.0 / 60.0, |ui| {
            ui.canvas(
                "plot",
                Size::Px(100.0),
                Size::Px(100.0),
                CanvasOpts::new(),
                move |canvas| {
                    counter.set(counter.get() + 1);
                    canvas.fill_rect(
                        Rect {
                            x: 0.0,
                            y: 0.0,
                            w: 50.0,
                            h: 50.0,
                        },
                        0.0,
                        Color::rgb(255, 0, 0),
                    );
                },
            );
        });
    }

    assert!(calls.get() > 0, "the paint closure never ran");

    let pixels = ctx.render_rgba();
    let red = pixels.chunks_exact(4).any(|p| p == [255, 0, 0, 255]);
    assert!(red, "no red pixel in the rendered frame");
}

#[test]
fn canvas_panic_is_re_raised_after_the_frame() {
    let mut ctx = Context::headless(100, 100);

    let result = catch_unwind(AssertUnwindSafe(|| {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.canvas(
                "boom",
                Size::Px(50.0),
                Size::Px(50.0),
                CanvasOpts::new(),
                |_| panic!("paint failed"),
            );
        });
    }));

    assert!(result.is_err(), "the paint panic was swallowed");
}

#[test]
fn canvas_draws_text_in_every_font_role() {
    let mut ctx = Context::headless(240, 240);

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.canvas(
                "roles",
                Size::Px(200.0),
                Size::Px(200.0),
                CanvasOpts::new(),
                |canvas| {
                    let roles = [
                        FontRole::Body,
                        FontRole::Medium,
                        FontRole::Display,
                        FontRole::Mono,
                        FontRole::Icons,
                        FontRole::MonoOpen,
                    ];
                    for (i, role) in roles.iter().enumerate() {
                        let y = 24.0 + i as f32 * 26.0;
                        canvas.text_font("Ryuko 0123", (8.0, y), 16.0, Color::rgb(0, 0, 0), *role);
                    }
                },
            );
        });
    }
}
