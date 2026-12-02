use ryuko::{
    BoxOpts, ButtonOpts, Context, CounterOpts, Key, KeyCombo, Mods, Reaction, ResultCardOpts,
    Texture, TickerItem, TickerOpts,
};

#[test]
fn p1_widgets_render_and_keep_their_state() {
    let mut ctx = Context::headless(600, 400);
    ctx.set_reduced_motion(true);

    let mut reactions = [Reaction::new("heart", 3), Reaction::new("thumbs-up", 1)];
    let ticker = [
        TickerItem::new("BTC").value("64,120").delta(2.4),
        TickerItem::new("LATENCY").value("41 ms").delta(-6.0),
    ];
    let mut label = String::new();
    let mut clicked = false;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.counter("c", 48210.0, CounterOpts::new().group_thousands(true));
            ui.ticker("t", &ticker, TickerOpts::new());
            let changed = ui.reactions("r", &mut reactions);
            assert_eq!(changed, -1, "a headless frame has no input to react to");

            ui.row(BoxOpts::new().gap(8.0), |ui| {
                clicked |= ui.icon_button("plus", ButtonOpts::new().tooltip("Add"));
                ui.button("Menu", ButtonOpts::new());
                ui.flyout_mark();
            });

            clicked |= ui.result_card("res", Texture::NONE, "Render", ResultCardOpts::new());
            label = ui.shortcut_label(KeyCombo::new(Mods::CTRL | Mods::SHIFT, Key::K));
        });
    }

    assert!(!clicked, "nothing is clicked without input");
    assert_eq!(reactions[0].count, 3, "the counts must survive the frame");
    assert!(!reactions[0].active, "no input must not toggle a reaction");
    assert!(label.contains("Ctrl"), "got {label:?}");
    assert!(label.contains("K"), "got {label:?}");
}
