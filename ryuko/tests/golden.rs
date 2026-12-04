//! A fixed screen must render to the same pixels every time.
//!
//! The hash below is the golden value for the screen at 320x200. When a widget
//! or a font changes on purpose, update it; a change you did not intend is a
//! regression the test exists to catch.

use ryuko::{
    BoxOpts, ButtonOpts, ButtonVariant, ChartOpts, CheckOpts, Context, InputOpts, Series, Size,
    TextBuffer, Ui,
};

const W: i32 = 320;
const H: i32 = 200;
const GOLDEN: u64 = 0x4df1_25ef_2973_7ab1;

fn screen(ui: &mut Ui, name: &mut TextBuffer, flag: &mut bool) {
    let series = [4.0, 7.0, 5.0, 9.0, 8.0, 11.0];
    ui.column(
        BoxOpts::new()
            .width(Size::Fill)
            .height(Size::Fill)
            .pad(16.0)
            .gap(8.0),
        |ui| {
            ui.heading("Golden", 1);
            ui.secondary("One frame, every time");
            ui.input("name", name, InputOpts::new().label("Name"));
            ui.checkbox("Enabled", flag, CheckOpts::new());
            ui.button("Save", ButtonOpts::new().variant(ButtonVariant::Primary));
            ui.line_chart(
                "golden-chart",
                &[Series::new(&series)],
                ChartOpts::new().height(70.0),
            );
        },
    );
}

fn render_into(name: &str) -> (u64, Vec<u8>) {
    let mut ctx = Context::headless(W, H);
    ctx.set_reduced_motion(true);
    let mut field = TextBuffer::new("Ada");
    let mut flag = true;
    for _ in 0..3 {
        ctx.frame(1.0 / 60.0, |ui| screen(ui, &mut field, &mut flag));
    }
    let path = std::env::temp_dir().join(name);
    let path = path.to_str().unwrap();
    assert!(ctx.write_png(path), "could not write {path}");
    let bytes = std::fs::read(path).unwrap();
    (fnv1a(&bytes), bytes)
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn png_size(bytes: &[u8]) -> (u32, u32) {
    assert_eq!(&bytes[1..4], b"PNG", "not a PNG");
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    (width, height)
}

#[test]
fn fixed_screen_is_deterministic() {
    let (first, bytes) = render_into("ryuko-golden-a.png");
    let (second, _) = render_into("ryuko-golden-b.png");
    assert_eq!(first, second, "two renders of the same frame differ");
    assert_eq!(png_size(&bytes), (W as u32, H as u32));
    assert!(
        bytes.len() > 1000,
        "the PNG is too small to hold the screen"
    );

    if GOLDEN != 0 {
        assert_eq!(
            first, GOLDEN,
            "the golden hash moved; inspect the screenshot"
        );
    }
}

#[test]
fn golden_hash_is_reported() {
    let (hash, _) = render_into("ryuko-golden-report.png");
    // Printed so a deliberate change can be recorded in `GOLDEN`.
    println!("golden hash: {hash:#018x}");
}
