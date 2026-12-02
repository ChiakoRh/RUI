use ryuko::{
    BoxOpts, CompareOpts, Context, CropperOpts, ImageOpts, ImageView, ImageViewerOpts, Rect, Size,
    Texture,
};

/// A w x h RGBA checkerboard, so the software renderer has something to sample.
fn checker(width: i32, height: i32) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let light = (x / 4 + y / 4) % 2 == 0;
            let value = if light { 230 } else { 40 };
            pixels.extend_from_slice(&[value, value, value, 255]);
        }
    }
    pixels
}

#[test]
fn media_widgets_render() {
    let mut ctx = Context::headless(760, 760);
    ctx.set_reduced_motion(true);

    let mut texture = Texture::NONE;
    let mut view = ImageView::default();
    let mut crop = Rect::default();
    let mut position = 0.5f32;

    for frame in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            if frame == 0 {
                let pixels = checker(32, 32);
                texture = ui.image_create(32, 32, &pixels);
                assert!(!texture.is_none(), "the renderer refused a texture");
            }

            ui.column(BoxOpts::new().pad(16.0).gap(12.0), |ui| {
                ui.image(
                    texture,
                    ImageOpts::new()
                        .width(Size::Px(160.0))
                        .height(Size::Px(160.0))
                        .radius(12.0),
                );

                ui.image_viewer(
                    "viewer",
                    texture,
                    32,
                    32,
                    &mut view,
                    ImageViewerOpts::new()
                        .width(Size::Px(240.0))
                        .height(Size::Px(200.0)),
                );

                ui.cropper(
                    "crop",
                    texture,
                    32,
                    32,
                    &mut crop,
                    CropperOpts::new()
                        .width(Size::Px(200.0))
                        .height(Size::Px(200.0)),
                );

                ui.image_compare(
                    "compare",
                    texture,
                    texture,
                    &mut position,
                    CompareOpts::new()
                        .width(Size::Px(320.0))
                        .height(160.0)
                        .aspect(1.0),
                );
            });
        });
    }

    let (vertices, commands) = ctx.draw_counts();
    assert!(vertices > 0 && commands > 0, "empty draw data");
    assert_eq!(position, 0.5, "the divider moved without input");
}
