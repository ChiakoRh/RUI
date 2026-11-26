use rui::{
    BadgeOpts, BoxOpts, ButtonOpts, ButtonVariant, CheckOpts, Context, InputOpts, ProgressOpts,
    SelectOpts, SliderOpts, TextBuffer, Tone,
};

fn main() {
    let mut ctx = Context::headless(640, 600);
    ctx.set_reduced_motion(true);

    let mut name = TextBuffer::new("RUI");
    let mut notes = TextBuffer::new("");
    let mut item = 0;
    let mut volume = 60.0f32;
    let mut checked = true;
    let mut enabled = true;

    ctx.frame(1.0 / 60.0, |ui| {
        ui.column(BoxOpts::new().pad(24.0).gap(10.0), |ui| {
            ui.heading("RUI", 1);
            ui.secondary("Rendered headlessly, no window");
            ui.row(BoxOpts::new().gap(8.0), |ui| {
                ui.badge("Beta", BadgeOpts::new().tone(Tone::Info).dot(true));
                ui.badge("Stable", BadgeOpts::new().tone(Tone::Success).solid(true));
            });
            ui.input("name", &mut name, InputOpts::new().label("Name"));
            ui.textarea(
                "notes",
                &mut notes,
                InputOpts::new().label("Notes").height(56.0),
            );
            ui.select(
                "item",
                &["Alpha", "Beta", "Gamma"],
                &mut item,
                SelectOpts::new().label("Item"),
            );
            ui.slider(
                "Volume",
                &mut volume,
                0.0,
                100.0,
                SliderOpts::new().show_value(true),
            );
            ui.checkbox("Subscribe", &mut checked, CheckOpts::new());
            ui.switch("Enabled", &mut enabled);
            ui.progress(0.35, ProgressOpts::new().label("Loading").show_value(true));
            ui.separator();
            ui.row(BoxOpts::new().gap(8.0), |ui| {
                ui.button("Primary", ButtonOpts::new().variant(ButtonVariant::Primary));
                ui.button("Outline", ButtonOpts::new().variant(ButtonVariant::Outline));
            });
        });
    });

    let path = "assets/screenshots/rui-snapshot.png";
    assert!(ctx.write_png(path), "could not write {path}");
    println!("wrote {path}");
}
