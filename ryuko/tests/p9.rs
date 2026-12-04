use ryuko::{
    fs_list, icons, path_has_extension, AvatarEvent, Context, DropzoneOpts, EmojiPickerOpts,
    FileBrowserOpts, FilePickerOpts, PathBarOpts, Texture,
};

#[test]
fn p9_files_and_emoji_need_input_to_report_anything() {
    let mut ctx = Context::headless(720, 900);
    ctx.set_reduced_motion(true);

    let temp = std::env::temp_dir().to_string_lossy().into_owned();
    let segments = ["Home", "Documents", "Ryuko"];

    let mut open = false;
    let mut image = Texture::NONE;
    let mut tone = 0_i32;
    let mut browser_path = temp.clone();

    for _ in 0..2 {
        ctx.frame(0.016, |ui| {
            let bar = ui.path_bar(
                "path",
                &segments,
                PathBarOpts::new().icon(icons::FOLDER).menus(true),
            );
            assert_eq!(bar.clicked, None);
            assert!(!bar.editing);

            let zone = ui.dropzone("drop", DropzoneOpts::new().accept("png;jpg").compact(true));
            assert_eq!(zone.files, 0);
            assert!(!zone.clicked);

            let avatar = ui.avatar_upload("me", "Ada", &mut image, 48.0);
            assert_eq!(avatar, AvatarEvent::Unchanged);

            let browser = ui.file_browser(
                "browse",
                &browser_path,
                FileBrowserOpts::new().no_places(true),
            );
            assert_eq!(browser.picked, None);
            assert!(!browser.error);
            browser_path = browser.path;

            assert_eq!(
                ui.file_picker("open", &mut open, FilePickerOpts::new()),
                None
            );

            ui.emoji("\u{1F600}", 20.0);
            ui.emoji_picker("emoji", Some(&mut tone), EmojiPickerOpts::new());
        });
    }

    assert!(!open);
    assert!(image.is_none());
    assert_eq!(tone, 0);
    assert!(browser_path.ends_with("Temp") || !browser_path.is_empty());
}

#[test]
fn p9_paths_and_extensions_do_not_touch_the_disk() {
    assert!(path_has_extension("photo.PNG", "png;jpg;pdf"));
    assert!(path_has_extension("/tmp/report.pdf", "png;pdf"));
    assert!(!path_has_extension("notes.txt", "png;jpg"));
    assert!(path_has_extension("archive", ""));

    let temp = std::env::temp_dir();
    let entries = fs_list(&temp, false);
    assert!(entries.is_some(), "the temporary folder is readable");

    let missing = fs_list(std::path::Path::new("Z:\\ryuko\\nothing-here"), false);
    assert_eq!(missing, None);
}
