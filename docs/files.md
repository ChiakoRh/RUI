# Files

File dialogs are hard because a path is state you have to own. Ryuko takes the
path as a `&str`, does the work, and hands the new path back as a `String`. Your
code stays the only place a path is stored.

## A path bar

```rust
use ryuko::{icons, PathBarOpts, Ui};

let segments = ["Home", "Projects", "Ryuko"];
let bar = ui.path_bar(
    "path",
    &segments,
    PathBarOpts::new().icon(icons::FOLDER).menus(true),
);
if let Some(index) = bar.clicked {
    // jump to segments[index]
}
if let Some(path) = bar.submitted {
    // the user typed a path and pressed Enter
}
```

After the bar, `path_bar_menu(id, &mut segment, |ui| ...)` opens the sibling menu
for the segment the user clicked. It returns `false` when no menu is open.

## The browser

```rust
use ryuko::{FileBrowserOpts, Size};

let mut path = String::from("web");
let result = ui.file_browser(
    "browse",
    &path,
    FileBrowserOpts::new().filter("*.rs;*.md;*.json").height(Size::Px(320.0)),
);
if result.navigated {
    path = result.path;
}
if let Some(picked) = result.picked {
    path = picked;
}
```

`result.path` is the folder the browser moved to, and `result.picked` is the file
when one was double-clicked. The filter is a CUI semicolon list.

## Open and save dialogs

```rust
use ryuko::FilePickerOpts;

let mut open = false;
if let Some(chosen) = ui.file_picker(
    "open",
    &mut open,
    FilePickerOpts::new().title("Open a file").filter("*.png;*.jpg").filter_label("Images"),
) {
    // `chosen` is the path; `open` is false again
}
```

`open` is yours: set it to `true` to show the dialog, and the widget clears it
when the user closes. `folders(true)` picks a directory and `save(true)` is the
save form.

## Dropzones and avatars

```rust
use ryuko::{icons, DropzoneOpts};

let zone = ui.dropzone(
    "drop",
    DropzoneOpts::new()
        .title("Drop a screenshot here")
        .accept("png;jpg;webp")
        .icon(icons::UPLOAD),
);
if zone.clicked {
    // open a picker
}
if zone.files > 0 {
    // that many files were dropped
}
```

`avatar_upload(id, name, &mut Texture, size)` returns an `AvatarEvent`:
`AvatarEvent::Changed` when a new image was dropped, `AvatarEvent::Clicked`
when the badge was pressed.

## Listing a folder

`fs_list(path, hidden)` is a free function, not a `Ui` method, because it needs
no frame:

```rust
use ryuko::{fs_list, path_has_extension};

for entry in fs_list("src", false).unwrap_or_default() {
    if entry.dir && path_has_extension(&entry.name, "rs") {
        // a Rust file inside a folder
    }
}
```

`path_has_extension(name, accept)` takes the same semicolon list as the filters,
so `"rs;md"` is a valid second argument.

`FileEntry` carries `name`, `dir`, `size` and `modified`.

## Emoji

`emoji(text, size)` draws one, and `emoji_supported(text)` tells you whether the
font can. `emoji_font_load_file(path)` and `emoji_font_load_system()` load a
font first. `emoji_picker(id, Some(&mut tone), opts)` is the searchable grid and
returns the picked emoji once; `tone` stays in your state, 0 to 5.

Next: [Theming](theming), or back to [Getting started](getting-started).
