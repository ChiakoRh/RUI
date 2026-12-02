use ryuko::{
    BoxOpts, CompareOpts, Context, CropperOpts, ImageOpts, ImageView, ImageViewerOpts, Rect, Size,
    Texture,
};

/// A dithered gradient in two colors, so the picture has some texture.
fn gradient(width: i32, height: i32, from: [u8; 3], to: [u8; 3]) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let t = (x + y) as f32 / (width + height) as f32;
            let channel = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t) as u8;
            let dither = if (x / 2 + y / 2) % 2 == 0 { 0 } else { 6 };
            let r = channel(from[0], to[0]).saturating_add(dither);
            let g = channel(from[1], to[1]).saturating_add(dither);
            let b = channel(from[2], to[2]).saturating_add(dither);
            pixels.extend_from_slice(&[r, g, b, 255]);
        }
    }
    pixels
}

fn main() {
    let mut ctx = Context::headless(820, 580);
    ctx.set_reduced_motion(true);

    let mut before = Texture::NONE;
    let mut after = Texture::NONE;
    let mut view = ImageView::default();
    let mut crop = Rect::default();
    let mut position = 0.5f32;

    for frame in 0..2 {
        ctx.frame(1.0 / 60.0, |ui| {
            if frame == 0 {
                before = ui.image_create(
                    240,
                    160,
                    &gradient(240, 160, [40, 70, 140], [150, 200, 235]),
                );
                after = ui.image_create(
                    240,
                    160,
                    &gradient(240, 160, [20, 110, 80], [200, 235, 170]),
                );
            }

            ui.column(BoxOpts::new().pad(20.0).gap(14.0), |ui| {
                ui.heading("Media", 2);
                ui.secondary("Textures created from pixels and drawn at any size");

                ui.row(BoxOpts::new().gap(16.0), |ui| {
                    ui.column(BoxOpts::new().gap(8.0), |ui| {
                        ui.image(
                            before,
                            ImageOpts::new()
                                .width(Size::Px(220.0))
                                .height(Size::Px(150.0))
                                .radius(10.0),
                        );
                        ui.secondary("image, radius 10");
                    });
                    ui.column(BoxOpts::new().gap(8.0), |ui| {
                        ui.image_viewer(
                            "viewer",
                            before,
                            240,
                            160,
                            &mut view,
                            ImageViewerOpts::new()
                                .width(Size::Px(260.0))
                                .height(Size::Px(180.0))
                                .checkerboard(true),
                        );
                        ui.secondary("image_viewer: zoom and pan");
                    });
                });

                ui.row(BoxOpts::new().gap(16.0), |ui| {
                    ui.cropper(
                        "crop",
                        before,
                        240,
                        160,
                        &mut crop,
                        CropperOpts::new()
                            .width(Size::Px(240.0))
                            .height(Size::Px(180.0))
                            .aspect(1.0),
                    );
                    ui.image_compare(
                        "compare",
                        before,
                        after,
                        &mut position,
                        CompareOpts::new()
                            .width(Size::Px(300.0))
                            .height(180.0)
                            .aspect(1.5)
                            .before_label("Cold")
                            .after_label("Warm"),
                    );
                });
            });
        });
    }

    let path = "assets/screenshots/ryuko-media.png";
    assert!(ctx.write_png(path), "could not write {path}");
    println!("wrote {path}");
}
