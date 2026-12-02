use ryuko::{Accent, Color, Context, MouseButton, Rect, ThemeChoice, ThemeMode, Token};

#[test]
fn theme_and_accent_round_trip() {
    let mut ctx = Context::headless(400, 300);
    ctx.set_reduced_motion(true);
    assert_eq!(ctx.theme_mode(), ThemeMode::Light);

    ctx.set_theme(ThemeMode::Dark);
    assert_eq!(ctx.theme_mode(), ThemeMode::Dark);

    ctx.set_accent(Accent::Rose);
    assert_eq!(ctx.accent(), Accent::Rose);
    assert_eq!(Accent::Rose.name(), "rose");
    assert_eq!(Accent::Neutral.name(), "neutral");

    ctx.frame(1.0 / 60.0, |ui| {
        assert_eq!(ui.theme_mode(), ThemeMode::Dark);
        assert_eq!(ui.accent(), Accent::Rose);
    });
}

#[test]
fn tokens_resolve_and_colors_do_rgba_math() {
    let mut ctx = Context::headless(200, 120);
    let mut resolved = Color::TRANSPARENT;
    let mut token = Color::TRANSPARENT;
    ctx.frame(1.0 / 60.0, |ui| {
        token = ui.token_color(Token::Accent);
        resolved = ui.resolve(Color::token(Token::Accent));
    });

    // `token_color` and `resolve` both return the RGBA value the token stands for.
    assert_eq!(token, resolved, "token_color and resolve disagree");
    assert_eq!(resolved.a(), 255, "the accent should be opaque");
    assert_ne!(
        resolved,
        Color::token(Token::Accent),
        "the token signature should be gone"
    );

    let red = Color::rgb(255, 0, 0);
    assert_eq!(red.alpha(0.5), Color::rgba(255, 0, 0, 128));
    assert_eq!(red.mix(Color::rgb(0, 0, 255), 0.0), red);
    assert_eq!(red.mix(Color::rgb(0, 0, 255), 1.0), Color::rgb(0, 0, 255));
    assert_eq!(Color::oklch(0.5, 0.0, 0.0, 1.0).a(), 255);
}

#[test]
fn theme_toggle_flips_on_click() {
    let mut ctx = Context::headless(200, 120);
    ctx.set_reduced_motion(true);

    let mut rect = Rect::default();
    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.theme_toggle();
            rect = ui.last_rect();
        });
    }
    assert!(rect.w > 0.0 && rect.h > 0.0, "no toggle rect: {rect:?}");

    let (x, y) = rect.center();
    ctx.mouse_move(x, y);
    ctx.frame(1.0 / 60.0, |ui| {
        ui.theme_toggle();
    });
    ctx.mouse_button(MouseButton::Left, true);
    ctx.frame(1.0 / 60.0, |ui| {
        ui.theme_toggle();
    });
    ctx.mouse_button(MouseButton::Left, false);
    let mut fired = false;
    ctx.frame(1.0 / 60.0, |ui| {
        fired = ui.theme_toggle();
    });

    assert!(fired, "the toggle did not report the click");
    assert_eq!(ctx.theme_mode(), ThemeMode::Dark);
}

#[test]
fn theme_switcher_reports_its_choice() {
    let mut ctx = Context::headless(240, 120);
    ctx.set_reduced_motion(true);
    let mut choice = ThemeChoice::Light;
    ctx.frame(1.0 / 60.0, |ui| {
        ui.theme_switcher(&mut choice, true);
    });
    // The first frame only lays it out; the choice comes back from CUI either way.
    assert_eq!(choice, ThemeChoice::Light);
}
