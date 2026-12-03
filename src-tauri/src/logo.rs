//! Logo struk: unggah → latar putih → perkecil → hitam-putih → simpan PNG.
//! Prosesnya sama dengan `EscPosImageUtil.processAndSaveLogo` di versi Java.

use crate::config::resolve_path;
use base64::Engine;
use image::imageops::FilterType;
use image::{GrayImage, ImageFormat, Luma, RgbaImage};

/// Batas ukuran file gambar yang diunggah.
pub const MAX_UPLOAD_BYTES: usize = 15 * 1024 * 1024;
/// Piksel dengan luminans di bawah ini dicetak hitam.
const THRESHOLD: f32 = 160.0;

/// Lebar logo sekitar 40% lebar kertas, supaya ringkas dan rata tengah.
pub fn max_width(paper: u8) -> u32 {
    if paper == 80 { 200 } else { 150 }
}

/// Latar transparan dijadikan putih, lalu diperkecil (proporsional) kalau lebih lebar dari `max_width`.
pub fn flatten_and_fit(mut img: RgbaImage, max_width: u32) -> RgbaImage {
    for px in img.pixels_mut() {
        let a = px[3] as u32;
        for c in 0..3 {
            px[c] = ((px[c] as u32 * a + 255 * (255 - a)) / 255) as u8;
        }
        px[3] = 255;
    }
    if img.width() > max_width {
        let h = (max_width as f64 / img.width() as f64 * img.height() as f64) as u32;
        img = image::imageops::resize(&img, max_width, h.max(1), FilterType::Triangle);
    }
    img
}

pub fn to_monochrome(img: &RgbaImage) -> GrayImage {
    GrayImage::from_fn(img.width(), img.height(), |x, y| {
        let p = img.get_pixel(x, y);
        let luminance = 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32;
        Luma([if luminance < THRESHOLD { 0 } else { 255 }])
    })
}

/// Ubah file gambar (PNG/JPG/BMP) menjadi logo hitam-putih siap cetak.
pub fn process(bytes: &[u8], paper: u8) -> Result<GrayImage, String> {
    let img = image::load_from_memory(bytes)
        .map_err(|_| "File bukan gambar yang didukung (PNG, JPG, BMP).".to_string())?
        .to_rgba8();
    Ok(to_monochrome(&flatten_and_fit(img, max_width(paper))))
}

pub fn save(img: &GrayImage, logo_path: &str) -> Result<(), String> {
    let path = resolve_path(logo_path);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("Gagal membuat folder logo: {e}"))?;
    }
    img.save_with_format(&path, ImageFormat::Png).map_err(|e| format!("Gagal menyimpan logo: {e}"))
}

/// Logo tersimpan sebagai data URL untuk pratinjau di UI (None kalau belum ada logo).
pub fn data_url(logo_path: &str) -> Option<String> {
    let bytes = std::fs::read(resolve_path(logo_path)).ok()?;
    let mime = match image::guess_format(&bytes).ok()? {
        ImageFormat::Jpeg => "image/jpeg",
        ImageFormat::Bmp => "image/bmp",
        _ => "image/png",
    };
    Some(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

pub fn delete(logo_path: &str) -> Result<(), String> {
    let path = resolve_path(logo_path);
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("Gagal menghapus logo: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn converts_like_java() {
        // 400x100: kiri merah tua (lum ≈ 38 → hitam), kanan kuning muda (lum ≈ 245 → putih),
        // baris bawah transparan (→ putih).
        let img = RgbaImage::from_fn(400, 100, |x, y| match (x < 200, y < 90) {
            (_, false) => Rgba([0, 0, 0, 0]),
            (true, true) => Rgba([128, 0, 0, 255]),
            (false, true) => Rgba([255, 255, 200, 255]),
        });
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut std::io::Cursor::new(&mut png), ImageFormat::Png)
            .unwrap();

        let out = process(&png, 80).unwrap();
        assert_eq!(out.dimensions(), (200, 50));
        assert_eq!(out.get_pixel(10, 10)[0], 0);
        assert_eq!(out.get_pixel(190, 10)[0], 255);
        assert_eq!(out.get_pixel(10, 49)[0], 255);
        assert!(out.pixels().all(|p| p[0] == 0 || p[0] == 255));
        assert_eq!(process(&png, 58).unwrap().width(), 150);
    }

    #[test]
    fn rejects_non_image() {
        assert!(process(b"bukan gambar", 80).is_err());
    }
}
