use ryuko::{BoxOpts, CanvasOpts, Color, Context, Rect, Size, Token};

/// Values in percent, one per hour.
const VALUES: [f32; 12] = [
    42.0, 55.0, 38.0, 61.0, 74.0, 66.0, 80.0, 92.0, 71.0, 63.0, 58.0, 77.0,
];

fn main() {
    let mut ctx = Context::headless(640, 420);
    ctx.set_reduced_motion(true);

    // Two frames: the first one lays the canvas out, the second paints at its real rect.
    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(24.0).gap(10.0), |ui| {
                ui.heading("Canvas", 2);
                ui.secondary("A chart painted by a Rust closure, in theme colors");

                ui.canvas(
                    "chart",
                    Size::Fill,
                    Size::Px(240.0),
                    CanvasOpts::new(),
                    |canvas| {
                        let area = canvas.rect();
                        canvas.fill_rect(area, 10.0, Color::token(Token::SurfaceMuted));

                        let pad = 16.0;
                        let plot = Rect {
                            x: area.x + pad,
                            y: area.y + pad,
                            w: area.w - pad * 2.0,
                            h: area.h - pad * 2.0,
                        };

                        for step in 0..=4 {
                            let y = plot.y + plot.h * (step as f32 / 4.0);
                            let color = Color::token(Token::BorderSubtle);
                            canvas.line((plot.x, y), (plot.x + plot.w, y), 1.0, color);
                        }

                        let point = |index: usize| {
                            let x = plot.x + plot.w * (index as f32 / (VALUES.len() - 1) as f32);
                            let y = plot.y + plot.h * (1.0 - VALUES[index] / 100.0);
                            (x, y)
                        };

                        let line = Color::token(Token::Accent);
                        for index in 1..VALUES.len() {
                            canvas.line(point(index - 1), point(index), 2.0, line);
                        }
                        for index in 0..VALUES.len() {
                            canvas.circle(point(index), 3.5, line);
                        }

                        let label = Color::token(Token::TextMuted);
                        canvas.text("Requests per hour", (plot.x, plot.y + 10.0), 12.0, label);
                    },
                );
            });
        });
    }

    let path = "assets/screenshots/ryuko-canvas.png";
    assert!(ctx.write_png(path), "could not write {path}");
    println!("wrote {path}");
}
