use ryuko::{
    BadgeOpts, BoxOpts, ButtonOpts, ButtonVariant, CheckOpts, Context, HistogramOpts, InputOpts,
    ProgressOpts, SelectOpts, SliderOpts, TextBuffer, Tone,
};

fn main() {
    let mut ctx = Context::headless(640, 600);
    ctx.set_reduced_motion(true);

    let mut name = TextBuffer::new("Ryuko");
    let mut notes = TextBuffer::new("");
    let mut item = 0;
    let mut volume = 60.0f32;
    let mut low = 20.0f32;
    let mut high = 80.0f32;
    let bins: [f32; 16] = [
        1.0, 2.0, 4.0, 7.0, 9.0, 8.0, 5.0, 3.0, 4.0, 6.0, 8.0, 6.0, 3.0, 2.0, 1.0, 1.0,
    ];
    let mut checked = true;
    let mut enabled = true;

    ctx.frame(1.0 / 60.0, |ui| {
        ui.column(BoxOpts::new().pad(24.0).gap(10.0), |ui| {
            ui.heading("Ryuko", 1);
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
            ui.histogram_slider(
                "Range",
                &bins,
                &mut low,
                &mut high,
                0.0,
                120.0,
                HistogramOpts::new(),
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

    let path = "assets/screenshots/ryuko-snapshot.png";
    assert!(ctx.write_png(path), "could not write {path}");
    println!("wrote {path}");
}
