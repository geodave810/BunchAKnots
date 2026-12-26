//! Bead photos: finding the built-in ones, and taking in your own.

use crate::beads::BEADS;
use crate::link;
use knots_core::{Photo, Rgba};
use std::sync::Arc;

/// The most pixels across a picture of your own is kept at.
const MOST: u32 = 120;

/// The picture of a bead photo, by its name or from its own text.
pub fn find(name: &str, data: &str) -> Option<Rgba> {
    let bytes;
    let png: &[u8] = if data.is_empty() {
        BEADS.iter().find(|b| b.0 == name)?.2
    } else {
        bytes = link::from_letters(data)?;
        // Its size is read first, so a bad file can't ask for a huge picture.
        let (w, h) = image::ImageReader::new(std::io::Cursor::new(&bytes))
            .with_guessed_format()
            .ok()?
            .into_dimensions()
            .ok()?;
        if w == 0 || h == 0 || w > 400 || h > 400 {
            return None;
        }
        &bytes
    };
    let im = image::load_from_memory(png).ok()?.to_rgba8();
    Some(Rgba {
        width: im.width(),
        height: im.height(),
        pixels: im.into_raw(),
    })
}

pub fn built_in(name: &str) -> Option<Photo> {
    Some(Photo {
        name: name.into(),
        data: String::new(),
        pixels: find(name, "")?,
    })
}

/// Makes a bead photo of a picture file. A picture with no clear background
/// is cut to an oval.
pub fn own(file: &str, bytes: &[u8]) -> Result<Photo, String> {
    let mut im = image::load_from_memory(bytes)
        .map_err(|_| "That picture couldn't be read. Use a PNG or a JPEG.".to_string())?
        .to_rgba8();
    let (w, h) = im.dimensions();
    if im.pixels().all(|p| p.0[3] > 250) {
        for (x, y, p) in im.enumerate_pixels_mut() {
            let (u, v) = (
                (x as f32 + 0.5) / w as f32 * 2.0 - 1.0,
                (y as f32 + 0.5) / h as f32 * 2.0 - 1.0,
            );
            if u * u + v * v > 1.0 {
                p.0[3] = 0;
            }
        }
    }
    // Trim to the bead itself.
    let solid: Vec<(u32, u32)> = im
        .enumerate_pixels()
        .filter(|p| p.2 .0[3] > 128)
        .map(|p| (p.0, p.1))
        .collect();
    if solid.len() < 20 {
        return Err("There's no bead to see in that picture.".into());
    }
    let (x0, x1) = (
        solid.iter().map(|p| p.0).min().unwrap(),
        solid.iter().map(|p| p.0).max().unwrap(),
    );
    let (y0, y1) = (
        solid.iter().map(|p| p.1).min().unwrap(),
        solid.iter().map(|p| p.1).max().unwrap(),
    );
    let im = image::imageops::crop_imm(&im, x0, y0, x1 - x0 + 1, y1 - y0 + 1).to_image();
    let (w, h) = im.dimensions();
    let k = (MOST as f32 / w.max(h) as f32).min(1.0);
    let (w, h) = (((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1));
    let im = if k < 1.0 {
        image::imageops::resize(&im, w, h, image::imageops::FilterType::Triangle)
    } else {
        im
    };
    let mut png = Vec::new();
    image::ImageEncoder::write_image(
        image::codecs::png::PngEncoder::new(&mut png),
        &im,
        w,
        h,
        image::ExtendedColorType::Rgba8,
    )
    .map_err(|e| e.to_string())?;
    let stem = file.rsplit_once('.').map_or(file, |x| x.0);
    let name: String = stem
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' })
        .take(40)
        .collect();
    Ok(Photo {
        name: if name.is_empty() { "My_bead".into() } else { name },
        data: link::to_letters(&png),
        pixels: Rgba {
            width: w,
            height: h,
            pixels: im.into_raw(),
        },
    })
}

/// About what color a bead is, for lists and links.
pub fn color(p: &Photo) -> [u8; 3] {
    let (mut sum, mut n) = ([0u64; 3], 0u64);
    for q in p.pixels.pixels.chunks_exact(4).filter(|q| q[3] > 128) {
        (0..3).for_each(|k| sum[k] += q[k] as u64);
        n += 1;
    }
    sum.map(|v| (v / n.max(1)) as u8)
}

/// Finds all the pictures a design needs.
pub fn fill(d: &mut knots_core::Design) {
    d.load_photos(find);
}

pub fn shared(p: Photo) -> Option<Arc<Photo>> {
    Some(Arc::new(p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use knots_core::Design;

    #[test]
    fn every_built_in_photo_loads() {
        for b in BEADS {
            assert!(built_in(b.0).is_some_and(|p| p.pixels.width > 20), "{}", b.0);
        }
        // And every bead the samples ask for is there.
        for mut d in Design::samples() {
            let wanted = d.sections.iter().filter(|s| s.photo.is_some()).count();
            fill(&mut d);
            assert_eq!(
                d.sections.iter().filter(|s| s.photo.is_some()).count(),
                wanted,
                "{}",
                d.name
            );
        }
    }

    #[test]
    fn your_own_picture_is_kept_in_the_file_but_not_in_a_link() {
        let mut png = Vec::new();
        let im = image::RgbImage::from_fn(700, 500, |x, y| image::Rgb([200, (x % 256) as u8, (y % 256) as u8]));
        im.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let p = own("My bead (1).png", &png).unwrap();
        assert_eq!((p.pixels.width, p.name.as_str()), (120, "My_bead__1_"));
        let mut d = Design::samples()
            .into_iter()
            .find(|d| d.name.starts_with("Stone"))
            .unwrap();
        d.sections[1].photo = shared(p);
        let (mut back, skipped) = Design::from_text(&d.to_text()).unwrap();
        fill(&mut back);
        assert_eq!((&back, skipped), (&d, 0));
        assert_eq!(back.sections[1].photo.as_ref().unwrap().pixels.width, 120);
        let sent = link::unpack(&link::pack(&d)).unwrap();
        assert!(sent.sections[1].photo.is_none() && sent.sections[3].photo.is_some());
        assert!(own("x.png", b"not a picture").is_err());
    }
}
