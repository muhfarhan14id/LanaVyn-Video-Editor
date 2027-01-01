//! Membuat assets/logo.png, assets/lanavyn.ico, dan ikon Android dari assets/logo-asli.png.
//! Jalankan: cargo run --example ikon
use image::{Rgba, RgbaImage, imageops};

fn centered(src: &RgbaImage, canvas: u32, inner: u32) -> RgbaImage {
    let mut out = RgbaImage::from_pixel(canvas, canvas, Rgba([0, 0, 0, 0]));
    let resized = imageops::resize(src, inner, inner, imageops::FilterType::Lanczos3);
    let off = ((canvas - inner) / 2) as i64;
    imageops::overlay(&mut out, &resized, off, off);
    out
}

fn main() {
    let src = image::open("assets/logo-asli.png").expect("assets/logo-asli.png tidak ditemukan").into_rgba8();
    centered(&src, 256, 248).save("assets/logo.png").unwrap();
    centered(&src, 432, 276).save("android/res/drawable-xxxhdpi/ikon_depan.png").unwrap();

    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 256];
    let mut images = vec![];
    for n in sizes {
        let rgba = centered(&src, n, n).into_raw();
        let mut b = vec![];
        if n == 256 {
            RgbaImage::from_raw(n, n, rgba).unwrap().write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png).unwrap();
        } else {
            // Bitmap 32-bit, baris dari bawah, disusul topeng 1-bit.
            for v in [40u32, n, n * 2] {
                b.extend(v.to_le_bytes());
            }
            b.extend(1u16.to_le_bytes());
            b.extend(32u16.to_le_bytes());
            b.extend([0u8; 24]);
            for y in (0..n).rev() {
                for x in 0..n {
                    let i = ((y * n + x) * 4) as usize;
                    b.extend([rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
                }
            }
            b.extend(vec![0u8; (n.div_ceil(32) * 4 * n) as usize]);
        }
        images.push(b);
    }
    let mut f = vec![0u8, 0, 1, 0, sizes.len() as u8, 0];
    let mut at = 6 + 16 * sizes.len() as u32;
    for (n, b) in sizes.iter().zip(&images) {
        f.extend([*n as u8, *n as u8, 0, 0, 1, 0, 32, 0]);
        f.extend((b.len() as u32).to_le_bytes());
        f.extend(at.to_le_bytes());
        at += b.len() as u32;
    }
    f.extend(images.concat());
    std::fs::write("assets/lanavyn.ico", f).unwrap();
}
