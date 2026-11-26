use rui::{BoxOpts, ButtonOpts, ButtonVariant, Context};

fn main() {
    let mut ctx = Context::headless(640, 400);
    ctx.set_reduced_motion(true);

    let mut enabled = true;
    ctx.frame(1.0 / 60.0, |ui| {
        ui.column(BoxOpts::new().pad(24.0).gap(12.0), |ui| {
            ui.heading("RUI", 1);
            ui.secondary("Rendered headlessly, no window");
            ui.text("Text, buttons and containers.");
            ui.button("Primary", ButtonOpts::new().variant(ButtonVariant::Primary));
            ui.button("Outline", ButtonOpts::new().variant(ButtonVariant::Outline));
            ui.switch("Enabled", &mut enabled);
        });
    });

    let path = "rui-snapshot.png";
    assert!(ctx.write_png(path), "could not write {path}");
    println!("wrote {path}");
}
