//! The two colours of a skin, read from its splash art as OKLCH hues. Only the hue is
//! taken: tokens.css fixes lightness and strength, so any answer stays readable.

/// Weaker colour than this is grey, black or blown out, and says nothing about a hue.
const CHROMA: f32 = 0.05;
/// Below this share of colourful pixels, the picture has no colour of its own.
const COLOURFUL: f32 = 0.02;
/// The second colour stands at least this far from the first.
const APART: usize = 50;

pub fn of_webp(bytes: &[u8]) -> Option<[u16; 2]> {
    let image = webp::Decoder::new(bytes).decode()?;
    let step = if image.is_alpha() { 4 } else { 3 };
    from_rgb(&image, image.width() as usize, step)
}

/// `step` is the bytes in a pixel. The middle of the picture counts most: it is where
/// the champion stands.
fn from_rgb(pixels: &[u8], width: usize, step: usize) -> Option<[u16; 2]> {
    let count = pixels.len() / step;
    if width == 0 || count < width {
        return None;
    }
    let height = count / width;
    let mut hues = [0f32; 360];
    let (mut seen, mut colourful) = (0u32, 0u32);
    // Every third pixel each way is plenty.
    for y in (0..height).step_by(3) {
        for x in (0..width).step_by(3) {
            let p = &pixels[(y * width + x) * step..];
            let [l, a, b] = oklab([p[0], p[1], p[2]]);
            let chroma = a.hypot(b);
            seen += 1;
            if chroma < CHROMA || !(0.3..0.95).contains(&l) {
                continue;
            }
            colourful += 1;
            let off = |at: usize, of: usize| at as f32 / of as f32 - 0.5;
            let centre = 1.0 - off(x, width).hypot(off(y, height));
            let hue = b.atan2(a).to_degrees().rem_euclid(360.0) as usize % 360;
            hues[hue] += chroma * centre * centre;
        }
    }
    if (colourful as f32) < seen as f32 * COLOURFUL {
        return None;
    }
    // A colour is its neighbours too, round the circle.
    let smooth: Vec<f32> = (0..360)
        .map(|h| {
            (0..=30)
                .map(|i| hues[(h + 345 + i) % 360] * (16 - (i as i32 - 15).abs()) as f32)
                .sum()
        })
        .collect();
    let peak = |allowed: &dyn Fn(usize) -> bool| {
        (0..360)
            .filter(|h| allowed(*h))
            .max_by(|a, b| smooth[*a].total_cmp(&smooth[*b]))
    };
    let first = peak(&|_| true)?;
    let apart = |h: usize| (h.abs_diff(first)).min(360 - h.abs_diff(first)) >= APART;
    let second = peak(&apart)
        .filter(|h| smooth[*h] > smooth[first] * 0.08)
        .unwrap_or((first + 40) % 360);
    Some([first as u16, second as u16])
}

fn oklab(rgb: [u8; 3]) -> [f32; 3] {
    let [r, g, b] = rgb.map(|v| {
        let c = f32::from(v) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture in vertical bands of the given colours and widths.
    fn bands(parts: &[([u8; 3], usize)]) -> (Vec<u8>, usize) {
        let width: usize = parts.iter().map(|p| p.1).sum();
        let row: Vec<u8> = parts
            .iter()
            .flat_map(|(rgb, n)| std::iter::repeat_n(*rgb, *n))
            .flatten()
            .collect();
        (row.repeat(40), width)
    }

    fn of(parts: &[([u8; 3], usize)]) -> Option<[u16; 2]> {
        let (rgb, width) = bands(parts);
        from_rgb(&rgb, width, 3)
    }

    fn near(got: u16, want: u16) -> bool {
        let d = got.abs_diff(want);
        d.min(360 - d) <= 6
    }

    // OKLCH hues of the pure colours.
    const RED: ([u8; 3], u16) = ([255, 0, 0], 29);
    const GREEN: ([u8; 3], u16) = ([0, 255, 0], 142);
    const BLUE: ([u8; 3], u16) = ([0, 0, 255], 264);
    const GREY: [u8; 3] = [128, 128, 128];

    #[test]
    fn the_stronger_colour_comes_first() {
        let [a, b] = of(&[(GREEN.0, 30), (BLUE.0, 70)]).unwrap();
        assert!(near(a, BLUE.1) && near(b, GREEN.1), "{a} {b}");
    }

    #[test]
    fn grey_black_and_white_do_not_count() {
        let [a, b] = of(&[
            ([250, 250, 250], 40),
            ([5, 5, 5], 40),
            (RED.0, 10),
            (BLUE.0, 5),
        ])
        .unwrap();
        assert!(near(a, RED.1) && near(b, BLUE.1), "{a} {b}");
    }

    #[test]
    fn a_picture_with_hardly_any_colour_has_none() {
        assert_eq!(of(&[(GREY, 100)]), None);
        assert_eq!(of(&[(GREY, 199), (RED.0, 1)]), None);
    }

    #[test]
    fn one_colour_gets_a_neighbour_for_its_second() {
        let [a, b] = of(&[(BLUE.0, 100)]).unwrap();
        assert!(near(a, BLUE.1) && near(b, BLUE.1 + 40), "{a} {b}");
    }

    #[test]
    fn colours_either_side_of_zero_are_one_colour() {
        // About 355 and 8 degrees, beside a smaller green.
        let [a, b] = of(&[([230, 40, 140], 30), ([230, 40, 110], 30), (GREEN.0, 25)]).unwrap();
        assert!(near(a, 2) && near(b, GREEN.1), "{a} {b}");
    }

    #[test]
    fn what_is_not_a_picture_has_none() {
        assert_eq!(of_webp(b"nothing"), None);
        assert_eq!(from_rgb(&[], 0, 3), None);
    }
}
