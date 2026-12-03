//! SVG pictures (`image/svg+xml`): parsed by `craft-svg` (usvg, with its size, depth and entity
//! limits) and drawn by resvg into a bitmap, so they go through the same crop, tile and recolour
//! path as any other picture. Text and raster images inside an SVG are not drawn (the resvg text
//! and raster features are off).

use craft_svg::tree::{Limits, draw, usvg};

/// Largest side drawn.
const MAX_SIDE: u32 = 8192;
/// Memory the drawing may need at its peak, in bytes.
const BUDGET: u64 = 512 << 20;

/// Is `bytes` an SVG or SVGZ file?
pub fn is_svg(bytes: &[u8]) -> bool {
    craft_svg::sniff::is_svg(bytes)
}

fn parse(bytes: &[u8]) -> Option<usvg::Tree> {
    craft_svg::tree::parse(bytes, &Limits::default(), &usvg::Options::default()).ok()
}

/// The SVG's own size in CSS pixels (96 per inch), `None` when it has no usable size.
pub fn natural_size(bytes: &[u8]) -> Option<(f64, f64)> {
    let size = parse(bytes)?.size();
    let (w, h) = (f64::from(size.width()), f64::from(size.height()));
    (w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0).then_some((w, h))
}

/// Draw the SVG into straight RGBA with its longer side `side` px (transparent where it draws
/// nothing). `None` when it doesn't parse, has no size, or is refused by the drawing limits.
pub fn rasterize(bytes: &[u8], side: u32) -> Option<image::RgbaImage> {
    let tree = parse(bytes)?;
    let (w, h) = (f64::from(tree.size().width()), f64::from(tree.size().height()));
    if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) {
        return None;
    }
    let side = side.clamp(1, MAX_SIDE);
    let scale = f64::from(side) / w.max(h);
    let pw = ((w * scale).ceil() as u32).clamp(1, MAX_SIDE);
    let ph = ((h * scale).ceil() as u32).clamp(1, MAX_SIDE);
    let ts = usvg::Transform::from_scale((f64::from(pw) / w) as f32, (f64::from(ph) / h) as f32);
    let pixmap = draw::render(&tree, ts, pw, ph, 0, BUDGET).ok()?;
    // tiny-skia holds premultiplied RGBA; the picture path wants straight alpha.
    let mut data = pixmap.take();
    for px in data.as_chunks_mut::<4>().0 {
        let a = u32::from(px[3]);
        if a != 0 && a != 255 {
            for c in &mut px[..3] {
                *c = ((u32::from(*c) * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    image::RgbaImage::from_raw(pw, ph, data)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED_SQUARE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20" viewBox="0 0 40 20"><rect x="0" y="0" width="20" height="20" fill="#ff0000"/></svg>"##;

    #[test]
    fn an_svg_is_sniffed_and_sized() {
        assert!(is_svg(RED_SQUARE));
        assert!(!is_svg(b"not an svg"));
        assert_eq!(natural_size(RED_SQUARE), Some((40.0, 20.0)));
    }

    #[test]
    fn an_svg_draws_its_shapes_at_the_asked_size() {
        let img = rasterize(RED_SQUARE, 80).expect("draws");
        assert_eq!((img.width(), img.height()), (80, 40));
        assert_eq!(img.get_pixel(10, 20).0, [255, 0, 0, 255], "inside the red square");
        assert_eq!(img.get_pixel(70, 20).0[3], 0, "outside it stays transparent");
    }

    #[test]
    fn garbage_and_empty_documents_are_refused() {
        assert!(rasterize(b"<svg", 64).is_none());
        assert!(rasterize(b"", 64).is_none());
    }
}
