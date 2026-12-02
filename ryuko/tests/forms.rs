use ryuko::{
    BadgeOpts, BoxOpts, ButtonOpts, CheckOpts, Context, DialogOpts, HistogramOpts, InputOpts,
    MouseButton, ProgressOpts, Rect, SelectOpts, SliderOpts, TextBuffer, ToastOpts, Tone, Ui,
};

#[derive(Default)]
struct Form {
    checked: bool,
    choice: i32,
    volume: f32,
    low: f32,
    high: f32,
    name: TextBuffer,
    notes: TextBuffer,
    item: i32,
    enabled: bool,
    checkbox_rect: Rect,
    input_rect: Rect,
}

fn build(ui: &mut Ui, form: &mut Form) {
    ui.column(BoxOpts::new().pad(20.0).gap(8.0), |ui| {
        ui.checkbox(
            "Subscribe",
            &mut form.checked,
            CheckOpts::new().description("Weekly digest"),
        );
        form.checkbox_rect = ui.last_rect();

        ui.radio_group("choice", &["One", "Two"], &mut form.choice);
        ui.slider(
            "Volume",
            &mut form.volume,
            0.0,
            100.0,
            SliderOpts::new().show_value(true),
        );
        let bins: [f32; 12] = [1.0, 3.0, 6.0, 9.0, 7.0, 4.0, 2.0, 5.0, 8.0, 6.0, 3.0, 1.0];
        ui.histogram_slider(
            "Range",
            &bins,
            &mut form.low,
            &mut form.high,
            0.0,
            120.0,
            HistogramOpts::new().height(48.0),
        );

        ui.input(
            "name",
            &mut form.name,
            InputOpts::new().label("Name").placeholder("Your name"),
        );
        form.input_rect = ui.last_rect();
        ui.textarea(
            "notes",
            &mut form.notes,
            InputOpts::new().label("Notes").height(60.0),
        );
        ui.select(
            "item",
            &["Alpha", "Beta"],
            &mut form.item,
            SelectOpts::new().label("Item"),
        );

        ui.separator();
        ui.progress(0.5, ProgressOpts::new().label("Loading").show_value(true));
        ui.badge("New", BadgeOpts::new().tone(Tone::Success).dot(true));
        ui.switch("Enabled", &mut form.enabled);
    });
}

fn frame(ctx: &mut Context, form: &mut Form) {
    ctx.frame(1.0 / 60.0, |ui| build(ui, form));
}

fn click(ctx: &mut Context, form: &mut Form, x: f32, y: f32) {
    ctx.mouse_move(x, y);
    frame(ctx, form);
    ctx.mouse_button(MouseButton::Left, true);
    frame(ctx, form);
    ctx.mouse_button(MouseButton::Left, false);
    frame(ctx, form);
}

#[test]
fn forms_render_and_react() {
    let mut ctx = Context::headless(600, 900);
    ctx.set_reduced_motion(true);
    let mut form = Form::default();

    // `last_rect` reports the previous frame's layout.
    frame(&mut ctx, &mut form);
    frame(&mut ctx, &mut form);

    let (vertices, commands) = ctx.draw_counts();
    assert!(
        vertices > 0 && commands > 0,
        "empty draw data: {vertices} vertices, {commands} commands"
    );

    assert!(form.checkbox_rect.w > 0.0, "no checkbox rect");
    let (x, y) = form.checkbox_rect.center();
    click(&mut ctx, &mut form, x, y);
    assert!(form.checked, "the checkbox did not toggle");

    let (x, y) = form.input_rect.center();
    click(&mut ctx, &mut form, x, y);
    ctx.type_text("Rust");
    frame(&mut ctx, &mut form);
    assert_eq!(
        form.name.as_str(),
        "Rust",
        "the input did not take the text"
    );
}

#[test]
fn feedback_renders() {
    let mut ctx = Context::headless(400, 400);
    ctx.set_reduced_motion(true);

    let mut open = true;
    ctx.frame(1.0 / 60.0, |ui| {
        ui.column(BoxOpts::new().pad(16.0).gap(8.0), |ui| {
            ui.badge("Beta", BadgeOpts::new().tone(Tone::Info).solid(true));
            ui.progress(0.0, ProgressOpts::new().indeterminate(true));
            ui.dialog("About", &mut open, DialogOpts::new(), |ui| {
                ui.text("Dialog body");
                ui.dialog_footer(|ui| {
                    ui.button("Close", ButtonOpts::new());
                });
            });
            ui.toast(
                "Saved",
                ToastOpts::new()
                    .tone(Tone::Success)
                    .description("All changes stored"),
            );
        });
    });

    let (vertices, commands) = ctx.draw_counts();
    assert!(
        vertices > 0 && commands > 0,
        "empty draw data: {vertices} vertices, {commands} commands"
    );
}
