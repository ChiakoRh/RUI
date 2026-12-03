use ryuko::{ChatOpts, CommentOpts, ComposerOpts, Context, Model, TextBuffer};

#[test]
fn p7_conversation_widgets_keep_their_state_without_input() {
    let mut ctx = Context::headless(720, 720);
    ctx.set_reduced_motion(true);

    let mut composer = TextBuffer::new("Draft line");
    let mut model = 0;
    let mut likes = 3;
    let mut liked = false;

    for _ in 0..2 {
        ctx.frame(0.016, |ui| {
            let report = ui.chat_message(
                "Hello **there**",
                ChatOpts::new()
                    .author("Ada")
                    .time("09:20")
                    .markdown(true)
                    .last_in_group(true),
            );
            assert!(report.is_some(), "a markdown bubble reports its layout");

            let plain = ui.chat_message(
                "plain reply",
                ChatOpts::new().mine(true).status("Read").grouped(true),
            );
            assert!(plain.is_none(), "a plain bubble has no markdown report");

            ui.chat_divider("Today");
            ui.typing_indicator("Ada");

            let comment = ui.comment(
                "c1",
                "Ada",
                "Looks good to me.",
                Some(&mut likes),
                Some(&mut liked),
                CommentOpts::new().time("2h ago").badge("Author"),
            );
            assert!(!comment.like && !comment.reply, "nothing is clicked");

            let event = ui.chat_composer(
                "composer",
                &mut composer,
                &[
                    Model::new("Fast"),
                    Model::new("Deep").detail("slow but thorough"),
                ],
                &mut model,
                ComposerOpts::new()
                    .placeholder("Message")
                    .attachments(["main.rs"])
                    .mic(true),
                &[],
            );
            assert_eq!(event, Default::default(), "no button was pressed");
        });
    }

    assert_eq!(composer.as_str(), "Draft line", "the draft survives");
    assert_eq!(likes, 3, "CUI must not invent a like");
    assert!(!liked, "the heart stays cold without input");
    assert_eq!(model, 0, "the model index is left alone");
}
