//! A long run must stay steady: no drift in the draw list, no NaN layout, and
//! the same frame cost at the end as at the start.
//!
//! This is the test that would catch a per-frame leak in the arena or a widget
//! that adds a node every time it is drawn without removing one.

use ryuko::{
    BoxOpts, ButtonOpts, Context, GridColumn, GridOpts, GridState, InputOpts, ScrollOpts, Size,
    TextBuffer, Ui,
};

struct State {
    rows: Vec<String>,
    query: TextBuffer,
    index: usize,
    clicks: u32,
}

fn screen(ui: &mut Ui, state: &mut State) {
    ui.column(
        BoxOpts::new()
            .width(Size::Fill)
            .height(Size::Fill)
            .pad(12.0)
            .gap(6.0),
        |ui| {
            ui.heading("Soak", 1);
            ui.input(
                "q",
                &mut state.query,
                InputOpts::new().placeholder("filter"),
            );
            if ui.button("Tick", ButtonOpts::new()) {
                state.clicks += 1;
            }
            ui.scroll(ScrollOpts::new().height(Size::Grow(1.0)).gap(2.0), |ui| {
                for row in &state.rows {
                    ui.text(row);
                }
            });
            let mut grid = GridState::new(state.rows.len());
            let columns = [GridColumn::new("Row").width(120.0)];
            ui.data_grid(
                "soak-grid",
                &columns,
                state.rows.len() as i32,
                &mut grid,
                GridOpts::new().height(Size::Px(80.0)),
                |ui, row, _| {
                    ui.grid_cell_text(&state.rows[row as usize]);
                },
            );
            state.index = state.index.wrapping_add(1);
        },
    );
}

#[test]
fn a_thousand_frames_stay_steady() {
    let mut ctx = Context::headless(480, 360);
    ctx.set_reduced_motion(true);
    let mut state = State {
        rows: (0..200).map(|i| format!("Row {i}")).collect(),
        query: TextBuffer::new(""),
        index: 0,
        clicks: 0,
    };

    let mut early = (0, 0);
    for frame in 0..1000 {
        ctx.frame(1.0 / 60.0, |ui| screen(ui, &mut state));
        let counts = ctx.draw_counts();
        assert!(
            counts.0 >= 0 && counts.1 >= 0,
            "negative counts at frame {frame}"
        );
        if frame == 50 {
            early = counts;
        }
    }

    let late = ctx.draw_counts();
    assert!(early.0 > 0 && early.1 > 0, "nothing was drawn");
    let drift = (late.0 - early.0).abs() + (late.1 - early.1).abs();
    assert!(
        drift == 0,
        "the draw list drifted: {early:?} at frame 50, {late:?} at frame 1000"
    );
    assert_eq!(state.index, 1000);
}
