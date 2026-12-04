//! Right-to-left and mixed-direction text must measure, wrap and draw.
//!
//! CUI shapes and reorders inside the text engine; Ryuko only has to keep the
//! line inside its box and hand over the whole string. These checks cover the
//! three things that break first: zero-width measurement, overflow, and
//! direction-dependent instability.

use ryuko::{BoxOpts, Context, FontRole, Size, Ui};

const PERSIAN: &str = "سلام دنیا، این یک خط فارسی است که باید درست بچرخد.";
const ARABIC: &str = "مرحبا بالعالم، هذا سطر عربي طويل يجب أن يلتف.";
const MIXED: &str = "Ryuko wraps CUI 1.5.0؛ نگه‌داشتن موتور C دست‌نخورده است.";
const HEBREW: &str = "שלום עולם, זהו קו עברי.";

struct Measurements {
    latin: f32,
    persian: f32,
    arabic: f32,
    hebrew: f32,
    mixed: f32,
    height: f32,
}

fn measure(ui: &mut Ui) -> Measurements {
    let latin = ui.measure_text("Hello world", 14.0, FontRole::Body);
    let persian = ui.measure_text(PERSIAN, 14.0, FontRole::Body);
    let arabic = ui.measure_text(ARABIC, 14.0, FontRole::Body);
    let hebrew = ui.measure_text(HEBREW, 14.0, FontRole::Body);
    let mixed = ui.measure_text(MIXED, 14.0, FontRole::Body);
    Measurements {
        latin: latin.width,
        persian: persian.width,
        arabic: arabic.width,
        hebrew: hebrew.width,
        mixed: mixed.width,
        height: persian.height,
    }
}

#[test]
fn rtl_text_has_width_and_height() {
    let mut ctx = Context::headless(600, 400);
    ctx.set_reduced_motion(true);
    let mut found: Option<Measurements> = None;
    ctx.frame(1.0 / 60.0, |ui| found = Some(measure(ui)));
    let m = found.expect("no frame");

    for (name, width) in [
        ("latin", m.latin),
        ("persian", m.persian),
        ("arabic", m.arabic),
        ("hebrew", m.hebrew),
        ("mixed", m.mixed),
    ] {
        assert!(width > 0.0, "{name} measured zero width");
        assert!(width.is_finite(), "{name} measured a non-finite width");
    }
    assert!(m.height > 0.0, "the line has no height");
    assert!(
        m.persian > m.latin,
        "a full Persian sentence should be wider than two Latin words"
    );
    assert!(
        m.mixed > m.persian * 0.5,
        "the mixed line collapsed: {} against {}",
        m.mixed,
        m.persian
    );
}

#[test]
fn rtl_paragraphs_are_wider_than_the_box_and_wrap() {
    let mut ctx = Context::headless(360, 420);
    ctx.set_reduced_motion(true);
    let mut long = [0.0f32; 3];

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(
                BoxOpts::new().width(Size::Px(300.0)).pad(12.0).gap(8.0),
                |ui| {
                    long = [
                        ui.measure_text(PERSIAN, 14.0, FontRole::Body).width,
                        ui.measure_text(ARABIC, 20.0, FontRole::Display).width,
                        ui.measure_text(MIXED, 14.0, FontRole::Body).width,
                    ];
                    ui.text(PERSIAN);
                    ui.heading(ARABIC, 2);
                    ui.text(MIXED);
                },
            );
        });
    }
    for (index, width) in long.iter().enumerate() {
        assert!(
            *width > 300.0,
            "line {index} measured {width}, so the wrap path was never exercised"
        );
    }
    let (vertices, commands) = ctx.draw_counts();
    assert!(
        vertices > 0 && commands > 0,
        "the wrapped RTL frame drew nothing"
    );
}

#[test]
fn rtl_layout_is_deterministic() {
    let render = |name: &str| {
        let mut ctx = Context::headless(360, 420);
        ctx.set_reduced_motion(true);
        for _ in 0..2 {
            ctx.frame(1.0 / 60.0, |ui| {
                ui.column(BoxOpts::new().pad(12.0).gap(6.0), |ui| {
                    ui.heading(PERSIAN, 2);
                    ui.text(ARABIC);
                    ui.text(HEBREW);
                    ui.text(MIXED);
                });
            });
        }
        let path = std::env::temp_dir().join(name);
        let path = path.to_str().unwrap();
        assert!(ctx.write_png(path), "could not write {path}");
        std::fs::read(path).unwrap()
    };

    let first = render("ryuko-rtl-a.png");
    let second = render("ryuko-rtl-b.png");
    assert_eq!(first, second, "the same RTL frame rendered two ways");
    assert!(first.len() > 500, "the RTL PNG is empty");
}
