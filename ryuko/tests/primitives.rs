use ryuko::{
    tree_move, tree_sort, BoxOpts, ButtonOpts, Context, CounterOpts, DropWhere, InputEvent,
    InputEventKind, Key, KeyCombo, Mods, Reaction, ResultCardOpts, Texture, TickerItem, TickerOpts,
    TreeNode,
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

#[test]
fn p1_tree_sort_and_move_relink_the_nodes() {
    let labels = ["C", "A", "B"];
    let mut nodes = [TreeNode::new(); 3];
    nodes[0].next_sibling = 1;
    nodes[1].next_sibling = 2;

    let root = tree_sort(&mut nodes, 0, |a, b| {
        labels[a as usize].cmp(labels[b as usize])
    });
    assert_eq!(root, 1, "A comes first");
    assert_eq!(nodes[1].next_sibling, 2);
    assert_eq!(nodes[2].next_sibling, 0);
    assert_eq!(nodes[0].next_sibling, -1, "the last node ends the level");

    let root = tree_move(&mut nodes, root, &[1], 2, DropWhere::Inside);
    assert_eq!(root, 2, "the target is left as the only top level node");
    assert_eq!(nodes[1].parent, 2);
    assert_eq!(nodes[2].first_child, 1);
    assert_eq!(nodes[1].next_sibling, -1, "the moved node was unlinked");

    let root = tree_move(&mut nodes, root, &[1], 2, DropWhere::Before);
    assert_eq!(root, 1);
    assert_eq!(nodes[1].next_sibling, 2);
    assert_eq!(nodes[2].parent, -1, "the target is top level again");
}
#[test]
fn p1_dispatch_input_routes_keys_text_and_focus() {
    let mut ctx = Context::headless(600, 400);
    let mut repeats = Vec::new();

    for _ in 0..2 {
        // What the route saw this frame: kind, key, mods, text, focused.
        let mut seen: Vec<(InputEventKind, Key, Mods, String, bool)> = Vec::new();
        let mut repeated = false;

        ctx.frame(0.016, |ui| {
            ui.dispatch_input(InputEvent::key(Key::K, true, Mods::CTRL), |route, ev| {
                seen.push((ev.kind, ev.key, ev.mods, ev.text.clone(), ev.focused));
                repeated = route.repeated();
                // Only a query, never a claim on held state.
                let _ = route.key_action_down(Key::K);
                true
            });
            ui.dispatch_input(InputEvent::text("hi"), |_route, ev| {
                seen.push((ev.kind, ev.key, ev.mods, ev.text.clone(), ev.focused));
                false
            });
            ui.dispatch_input(InputEvent::focus(true), |_route, ev| {
                seen.push((ev.kind, ev.key, ev.mods, ev.text.clone(), ev.focused));
                false
            });
            ui.button("ok", ButtonOpts::new());
        });

        assert_eq!(seen.len(), 3, "every routed event must reach the closure");
        assert_eq!(seen[0].0, InputEventKind::Key);
        assert_eq!(seen[0].1, Key::K);
        assert_eq!(seen[0].2, Mods::CTRL);
        assert_eq!(seen[1].0, InputEventKind::Text);
        assert_eq!(seen[1].3, "hi", "committed text arrives whole");
        assert_eq!(seen[2].0, InputEventKind::Focus);
        assert!(seen[2].4, "the focus flag must come through");
        repeats.push(repeated);
    }

    assert!(!repeats[0], "a fresh key is not a repeat");
    assert!(repeats[1], "the same key held down again is a repeat");
}
