//! Renders every compositing operator and every blend mode to `examples/out`.
//!
//! Two overlapping half-transparent squares, one blue and one red, composited with each
//! [`CompositeMode`] and blended with each [`BlendMode`].

#![allow(missing_docs, clippy::cast_possible_truncation)]

extern crate std;
use alpha_blend::{
    BlendMode, CompositeMode, RgbaBlend,
    rgba::{F32x4Rgba, U8x4Rgba},
};
use png::Encoder;
use std::{path::Path, vec::Vec};

const SIZE: usize = 100;
const SQUARE: usize = 75;

fn main() {
    let out_dir = Path::new("examples/out");
    std::fs::create_dir_all(out_dir).unwrap();

    let blue = canvas_with_square(0, SIZE - SQUARE, F32x4Rgba::new(0.0, 0.0, 1.0, 0.5));
    let red = canvas_with_square(SIZE - SQUARE, 0, F32x4Rgba::new(1.0, 0.0, 0.0, 0.5));

    for mode in CompositeMode::ALL {
        write_png(
            out_dir,
            &format!("composite_{mode:?}"),
            &blend(&blue, &red, &mode),
        );
    }
    for mode in BlendMode::ALL {
        write_png(
            out_dir,
            &format!("blend_{mode:?}"),
            &blend(&blue, &red, &mode),
        );
    }
}

/// A `SIZE x SIZE` transparent canvas with one `SQUARE x SQUARE` block of `color` at `(x, y)`.
fn canvas_with_square(x0: usize, y0: usize, color: F32x4Rgba) -> Vec<F32x4Rgba> {
    let mut canvas = vec![F32x4Rgba::zeroed(); SIZE * SIZE];
    for y in y0..y0 + SQUARE {
        for x in x0..x0 + SQUARE {
            canvas[y * SIZE + x] = color;
        }
    }
    canvas
}

fn blend(src: &[F32x4Rgba], dst: &[F32x4Rgba], mode: &impl RgbaBlend<f32>) -> Vec<F32x4Rgba> {
    let mut result = dst.to_vec();
    mode.apply_slice(src, &mut result);
    result
}

fn write_png(dir: &Path, name: &str, pixels: &[F32x4Rgba]) {
    let rgba8888: Vec<U8x4Rgba> = pixels.iter().map(|c| (*c).into()).collect();
    let path = dir.join(format!("{name}.png"));
    let mut encoder = Encoder::new(
        std::fs::File::create(&path).unwrap(),
        SIZE as u32,
        SIZE as u32,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(bytemuck::cast_slice(&rgba8888))
        .unwrap();
    println!("Wrote {}", path.display());
}
