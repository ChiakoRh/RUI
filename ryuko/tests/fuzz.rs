//! Random frames must never panic, and must stay inside a sane draw budget.
//!
//! The driver is seeded, so a failure can be replayed exactly. It exercises the
//! calls whose arguments are easy to get wrong: empty slices, reversed ranges,
//! zero sizes, long strings and out-of-range indices.

use ryuko::{
    BoxOpts, ButtonOpts, ButtonVariant, CheckOpts, Context, GridColumn, GridOpts, GridState,
    InputOpts, SegmentedOpts, SelectOpts, Size, SliderOpts, TextBuffer, Ui,
};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn frame(ui: &mut Ui, rng: &mut Rng, field: &mut TextBuffer, flag: &mut bool, choice: &mut i32) {
    let depth = 1 + rng.below(3);
    let mut render = |ui: &mut Ui, rng: &mut Rng| {
        for _ in 0..depth {
            match rng.below(9) {
                0 => {
                    let text = "x".repeat(rng.below(64));
                    ui.text(&text);
                }
                1 => {
                    ui.button("Go", ButtonOpts::new().variant(ButtonVariant::Ghost));
                }
                2 => {
                    let mut value = rng.below(1000) as f32 / 10.0;
                    ui.slider("s", &mut value, -1.0, 100.0, SliderOpts::new());
                }
                3 => {
                    ui.input("f", field, InputOpts::new().placeholder("type"));
                }
                4 => {
                    ui.checkbox("c", flag, CheckOpts::new());
                }
                5 => {
                    let items = ["a", "b", "c"];
                    let count = rng.below(items.len() + 1);
                    ui.select("sel", &items[..count], choice, SelectOpts::new());
                    *choice = (*choice).clamp(-1, items.len() as i32 - 1);
                }
                6 => {
                    ui.segmented("seg", &["one", "two"], choice, SegmentedOpts::new());
                }
                7 => {
                    let mut state = GridState::new(rng.below(4));
                    let columns = [GridColumn::new("c").width(40.0)];
                    let rows = rng.below(5) as i32;
                    ui.data_grid(
                        "grid",
                        &columns,
                        rows,
                        &mut state,
                        GridOpts::new().height(Size::Px(40.0)),
                        |ui, row, _| {
                            ui.grid_cell_text(&format!("r{row}"));
                        },
                    );
                }
                _ => {
                    ui.boxed(
                        BoxOpts::new()
                            .width(Size::Px(rng.below(80) as f32))
                            .pad(rng.below(12) as f32)
                            .radius(rng.below(8) as f32),
                        |ui| ui.text("box"),
                    );
                }
            }
        }
    };
    ui.column(BoxOpts::new().pad(8.0).gap(4.0), |ui| render(ui, rng));
}

#[test]
fn random_frames_do_not_panic() {
    let mut ctx = Context::headless(480, 360);
    ctx.set_reduced_motion(true);
    let mut rng = Rng(0x1234_5678_9abc_def0);
    let mut field = TextBuffer::new("");
    let mut flag = false;
    let mut choice = 0;

    for frame_index in 0..150 {
        ctx.frame(1.0 / 60.0, |ui| {
            frame(ui, &mut rng, &mut field, &mut flag, &mut choice)
        });
        let (vertices, commands) = ctx.draw_counts();
        assert!(
            vertices >= 0 && commands >= 0,
            "negative counts at frame {frame_index}"
        );
        assert!(
            vertices < 200_000 && commands < 20_000,
            "draw budget blown at frame {frame_index}: {vertices} vertices, {commands} commands"
        );
    }
}
