//! A settings window: tabs, switches, a theme picker and a few fields.

use ryuko::{
    Accent, App, AppDesc, BoxOpts, ButtonOpts, ButtonVariant, InputOpts, SegmentedOpts, SelectOpts,
    Size, SliderOpts, TextBuffer, ThemeChoice, Token,
};

fn main() {
    let mut app = App::new(AppDesc::new("Ryuko Settings").size(760, 620));

    let mut tab = 0i32;
    let mut name = TextBuffer::new("Ada Lovelace");
    let mut email = TextBuffer::new("ada@example.com");
    let mut autosave = true;
    let mut telemetry = false;
    let mut scale = 100.0f32;
    let mut density = 0i32;
    let mut accent = 0i32;
    let mut theme = ThemeChoice::Light;
    let accents = [
        "Neutral", "Violet", "Blue", "Green", "Amber", "Orange", "Coral", "Rose",
    ];

    while app.frame(|ui| {
        let edge = ui.token_color(Token::Border);
        ui.column(
            BoxOpts::new()
                .width(Size::Fill)
                .height(Size::Fill)
                .pad(28.0)
                .gap(16.0),
            |ui| {
                ui.heading("Settings", 1);
                ui.tabs(
                    "tabs",
                    &["General", "Appearance", "Advanced"],
                    &mut tab,
                    Default::default(),
                );
                ui.gap(4.0);

                match tab {
                    0 => {
                        ui.input("name", &mut name, InputOpts::new().label("Display name"));
                        ui.input("email", &mut email, InputOpts::new().label("Email"));
                        ui.gap(4.0);
                        ui.switch("Save automatically", &mut autosave);
                        ui.switch("Send anonymous usage data", &mut telemetry);
                    }
                    1 => {
                        ui.row(BoxOpts::new().width(Size::Fill).gap(16.0), |ui| {
                            ui.column(BoxOpts::new().width(Size::Grow(1.0)).gap(10.0), |ui| {
                                ui.secondary("Accent");
                                ui.segmented("accent", &accents, &mut accent, SegmentedOpts::new());
                                if let Some(picked) = Accent::ALL.get(accent as usize) {
                                    ui.set_accent(*picked);
                                }
                            });
                            ui.column(BoxOpts::new().width(Size::Grow(1.0)).gap(10.0), |ui| {
                                ui.secondary("Theme");
                                ui.theme_switcher(&mut theme, true);
                            });
                        });
                        ui.gap(6.0);
                        ui.slider(
                            "Interface scale",
                            &mut scale,
                            80.0,
                            150.0,
                            SliderOpts::new().show_value(true),
                        );
                    }
                    _ => {
                        ui.select(
                            "density",
                            &["Comfortable", "Compact", "Spacious"],
                            &mut density,
                            SelectOpts::new().label("Row density"),
                        );
                        ui.gap(8.0);
                        ui.muted("Advanced changes apply to the next frame.");
                        ui.switch("Enable experimental previews", &mut telemetry);
                    }
                }

                ui.spacer();
                ui.boxed(
                    BoxOpts::new()
                        .width(Size::Fill)
                        .pad(14.0)
                        .radius(10.0)
                        .border(1.0, edge),
                    |ui| {
                        ui.row(BoxOpts::new().width(Size::Fill).gap(8.0), |ui| {
                            ui.muted("Changes are stored in the app state for now.");
                            ui.spacer();
                            ui.button("Reset", ButtonOpts::new().variant(ButtonVariant::Ghost));
                            ui.button("Save", ButtonOpts::new().variant(ButtonVariant::Primary));
                        });
                    },
                );
            },
        );
    }) {}
}
