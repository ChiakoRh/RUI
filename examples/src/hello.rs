use ryuko::{App, AppDesc, BoxOpts, ButtonOpts, ButtonVariant};

fn main() {
    let mut app = App::new(AppDesc::new("Ryuko").size(560, 380));
    let mut clicks = 0u32;
    let mut enabled = true;

    while app.frame(|ui| {
        ui.column(BoxOpts::new().pad(24.0).gap(12.0), |ui| {
            ui.heading("Ryuko", 1);
            ui.secondary("A safe Rust API over CUI");
            ui.text(&format!("Clicks: {clicks}"));
            if ui.button(
                "Click me",
                ButtonOpts::new().variant(ButtonVariant::Primary),
            ) {
                clicks += 1;
            }
            ui.switch("Enabled", &mut enabled);
        });
    }) {}
}
