use ryuko::{
    BannerOpts, BoxOpts, CheckStep, ChecklistOpts, ConfirmPopoverOpts, Context, CountdownOpts,
    ExpandableCardOpts, ExpandableTextOpts, HoverCardOpts, SkeletonGroupOpts, Status,
    StatusButtonOpts, StatusSpinnerOpts, StatusTagOpts, TagStatus, Tone, VeilOpts,
};

#[test]
fn p3_feedback_and_reveals_render() {
    let mut ctx = Context::headless(720, 900);
    ctx.set_reduced_motion(true);

    let mut banner_open = true;
    let mut steps = [
        CheckStep::new("Create a project").done(true),
        CheckStep::new("Invite a teammate").action("Invite"),
        CheckStep::new("Ship a frame"),
    ];
    let mut card_open = false;
    let mut revealed = false;

    let mut action = false;

    for _ in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            ui.column(BoxOpts::new().pad(16.0).gap(10.0), |ui| {
                action |= ui.banner(
                    "A new version is ready",
                    &mut banner_open,
                    BannerOpts::new()
                        .tone(Tone::Info)
                        .action("Reload")
                        .dismissible(true),
                );
                ui.countdown("launch", 93_784.0, CountdownOpts::new());
                let changed = ui.checklist("start", &mut steps, ChecklistOpts::new());
                assert_eq!(changed, -1, "no input must not complete a step");

                ui.status_button("Deploy", Status::Busy, StatusButtonOpts::new());
                ui.status_spinner("spin", Status::Success, StatusSpinnerOpts::new());
                ui.status_tag("Build", TagStatus::InReview, StatusTagOpts::new());
                ui.skeleton_group(SkeletonGroupOpts::new().gap(8.0), |ui| {
                    ui.skeleton(ryuko::Size::Px(120.0), 12.0);
                    ui.skeleton(ryuko::Size::Fill, 12.0);
                });

                ui.expandable_card(
                    "Advanced",
                    &mut card_open,
                    ExpandableCardOpts::new().description("Rarely needed"),
                    |ui| ui.text("body"),
                );
                assert!(!ui.expandable_text(
                    "bio",
                    "A long paragraph that is clamped while it is collapsed.",
                    ExpandableTextOpts::new().lines(2)
                ));

                ui.button("Delete", ryuko::ButtonOpts::new());
                assert!(!ui.confirm_popover(
                    "confirm",
                    ConfirmPopoverOpts::new()
                        .title("Delete this file?")
                        .danger(true)
                ));
                ui.button("Docs", ryuko::ButtonOpts::new());
                ui.hover_card("card", HoverCardOpts::new().width(220.0), |ui| {
                    ui.text("Hidden until hovered")
                });

                assert!(!ui.veil(
                    "veil",
                    &mut revealed,
                    VeilOpts::new().label("API key").hint("Click to show"),
                    |ui| ui.text("sk_live_123"),
                ));
            });
        });
    }

    assert!(banner_open, "no input must not dismiss the banner");
    assert!(steps[0].done && !steps[1].done, "step state must survive");
    assert!(!card_open, "a closed card stays closed");
    assert!(!revealed, "a veil stays covered without input");
    assert!(!action, "nothing is clicked without input");

    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "nothing was drawn");
}
