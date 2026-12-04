//! A benchmark, not a regression test. Run it with:
//!
//!     cargo test -p ryuko --release --test bench -- --ignored --nocapture
//!
//! It prints the cost of a realistic frame so a before/after comparison has a
//! number. The assertion is deliberately loose: this machine is a 2-core laptop,
//! and CI machines vary.

use std::time::Instant;

use ryuko::{
    BoxOpts, ButtonOpts, ChartOpts, Context, GridColumn, GridOpts, GridState, InputOpts,
    ScrollOpts, Series, Size, TextBuffer, Ui,
};

fn screen(ui: &mut Ui, rows: &[String], query: &mut TextBuffer, grid: &mut GridState) {
    let series = [3.0, 6.0, 5.0, 9.0, 8.0, 12.0, 10.0, 13.0];
    ui.column(
        BoxOpts::new()
            .width(Size::Fill)
            .height(Size::Fill)
            .pad(16.0)
            .gap(8.0),
        |ui| {
            ui.heading("Benchmark", 1);
            ui.input("q", query, InputOpts::new());
            ui.line_chart(
                "bench-chart",
                &[Series::new(&series)],
                ChartOpts::new().height(120.0),
            );
            ui.row(BoxOpts::new().width(Size::Fill).gap(8.0), |ui| {
                for _ in 0..4 {
                    ui.button("Action", ButtonOpts::new());
                }
            });
            ui.scroll(ScrollOpts::new().height(Size::Grow(1.0)), |ui| {
                for row in rows.iter().take(80) {
                    ui.text(row);
                }
            });
            let columns = [GridColumn::new("Row").width(160.0)];
            ui.data_grid(
                "bench-grid",
                &columns,
                rows.len() as i32,
                grid,
                GridOpts::new().height(Size::Px(120.0)),
                |ui, row, _| {
                    ui.grid_cell_text(&rows[row as usize]);
                },
            );
        },
    );
}

#[test]
#[ignore]
fn frame_cost() {
    let mut ctx = Context::headless(960, 640);
    ctx.set_reduced_motion(true);
    let rows: Vec<String> = (0..300).map(|i| format!("Row {i}")).collect();
    let mut query = TextBuffer::new("");
    let mut grid = GridState::new(rows.len());

    // Warm up: fonts, shapes and the first layout.
    for _ in 0..30 {
        ctx.frame(1.0 / 60.0, |ui| screen(ui, &rows, &mut query, &mut grid));
    }

    let frames = 300;
    let start = Instant::now();
    for _ in 0..frames {
        ctx.frame(1.0 / 60.0, |ui| screen(ui, &rows, &mut query, &mut grid));
    }
    let elapsed = start.elapsed();
    let per_frame = elapsed / frames;
    let (vertices, commands) = ctx.draw_counts();
    println!(
        "{frames} frames in {elapsed:?}: {per_frame:?} per frame, {vertices} vertices, {commands} commands"
    );
    assert!(
        per_frame.as_millis() < 100,
        "a frame took {per_frame:?}, which is too slow for this screen"
    );
}
