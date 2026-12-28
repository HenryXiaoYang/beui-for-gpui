//! Draws a word in memory, as large as fits.

use super::{FIT, ink::Ink};
use beui_enhance::{GlyphMask, emoji_image, glyph_mask};
use gpui::{Font, FontId, GlyphId, LineLayout, Pixels, SharedString, TextRun, Window, px};
use std::sync::Arc;

/// Glyphs are drawn this much larger. Chromium places them to a quarter of a pixel too.
const SCALE: i32 = 4;
/// Chromium draws larger glyphs from their outlines, which leaves out what macOS does to them.
const LARGEST_GLYPH: f32 = 256.;

pub(super) fn draw(
    word: &SharedString,
    font: &Font,
    [width, height]: [f32; 2],
    ink: &mut Ink,
    window: &Window,
) {
    let line = |size: f32| layout(word, font, px(size), window);
    let wide = f32::from(line(100.).width).max(1.);
    let size = (height * FIT).min(width * FIT / wide * 100.);
    let scale = SCALE as f32;
    // Each glyph and how far from the start of the line it is, in the larger pixels.
    let glyphs: Vec<(f32, GlyphMask)> = line(size)
        .runs
        .iter()
        .flat_map(|run| run.glyphs.iter().map(move |glyph| (run.font_id, glyph)))
        .filter_map(|(font, glyph)| {
            let mask = if glyph.is_emoji {
                emoji_mask(font, glyph.id, px(size * scale))?
            } else {
                glyph_mask(font, glyph.id, px(size), scale)?
            };
            Some((f32::from(glyph.position.x) * scale, mask))
        })
        .collect();
    let Some([left, top, right, bottom]) = extent(&glyphs) else {
        return;
    };
    // Centred on the ink itself, so that words with and without tails both sit in the middle.
    let x = (width * scale - left - right) / 2.;
    let y = (height * scale - top - bottom) / 2.;
    let mut y = if size <= LARGEST_GLYPH {
        // Chromium puts these on a whole pixel.
        (y / scale).round() as i32 * SCALE
    } else {
        y.round() as i32
    };
    // How much macOS thickens text on every side, as measured in Chromium. It then moves it up, so
    // that it still stands on its line.
    let thicker = if cfg!(target_os = "macos") && size <= LARGEST_GLYPH {
        (size * 0.005).min(0.28) * scale
    } else {
        0.
    };
    y -= thicker.round() as i32;
    let share = 1. / (255 * SCALE * SCALE) as f32;
    for (along, mask) in glyphs {
        let mask = thicken(mask, thicker);
        let left = (x + along).round() as i32 + mask.origin[0];
        let top = y + mask.origin[1];
        let at = |at: i32| at.div_euclid(SCALE) as isize;
        for (row, line) in mask.coverage.chunks(mask.size[0].max(1)).enumerate() {
            // Split where a new pixel of the ink begins.
            let first = ((-left).rem_euclid(SCALE) as usize).min(line.len());
            let (first, rest) = line.split_at(first);
            let mut column = left;
            for part in std::iter::once(first).chain(rest.chunks(SCALE as usize)) {
                let cover: u32 = part.iter().copied().map(u32::from).sum();
                if cover > 0 {
                    ink.add(at(column), at(top + row as i32), cover as f32 * share);
                }
                column += part.len() as i32;
            }
        }
    }
}

/// An emoji's outline, `size` pixels high.
fn emoji_mask(font: FontId, glyph: GlyphId, size: Pixels) -> Option<GlyphMask> {
    let (origin, image) = emoji_image(font, glyph, size)?;
    let (pixels, _) = image.as_bytes(0)?.as_chunks::<4>();
    let size = image.size(0);
    Some(GlyphMask {
        origin,
        size: [size.width.0, size.height.0].map(|side| side.max(0) as usize),
        coverage: pixels.iter().map(|pixel| pixel[3]).collect(),
    })
}

/// The glyph with `by` pixels more on every side.
fn thicken(mask: GlyphMask, by: f32) -> GlyphMask {
    if by <= 0. {
        return mask;
    }
    let most = by.ceil() as usize;
    let [width, height] = mask.size.map(|side| side + most * 2);
    let mut coverage = vec![0; width * height];
    let lines = coverage.chunks_mut(width).skip(most);
    for (to, from) in lines.zip(mask.coverage.chunks(mask.size[0].max(1))) {
        to[most..most + from.len()].copy_from_slice(from);
    }
    let spread = |reach| widened(&widened(&coverage, 1, reach), width, reach);
    let mut thick = spread(by as usize);
    let part = by.fract();
    if part > 0. {
        for (cover, around) in thick.iter_mut().zip(spread(most)) {
            *cover = (*cover).max((f32::from(around) * part) as u8);
        }
    }
    GlyphMask {
        origin: mask.origin.map(|at| at - most as i32),
        size: [width, height],
        coverage: thick,
    }
}

/// The most ink within `reach` places both ways, which are `step` apart.
fn widened(cover: &[u8], step: usize, reach: usize) -> Vec<u8> {
    let mut wide = cover.to_vec();
    for by in (1..=reach).map(|nth| nth * step) {
        for (most, near) in wide.iter_mut().skip(by).zip(cover) {
            *most = (*most).max(*near);
        }
        for (most, near) in wide.iter_mut().zip(cover.iter().skip(by)) {
            *most = (*most).max(*near);
        }
    }
    wide
}

fn layout(word: &SharedString, font: &Font, size: Pixels, window: &Window) -> Arc<LineLayout> {
    let run = TextRun {
        len: word.len(),
        font: font.clone(),
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let text = window.text_system();
    text.layout_line(word.clone(), size, &[run], None)
}

/// The box around everything that has ink: left, top, right and bottom. Pixels at its edges count
/// as far as they are covered.
fn extent(glyphs: &[(f32, GlyphMask)]) -> Option<[f32; 4]> {
    let mut extent: Option<[f32; 4]> = None;
    for (along, mask) in glyphs {
        for (row, line) in mask.coverage.chunks(mask.size[0].max(1)).enumerate() {
            let inked = |cover: &u8| *cover > 0;
            let (Some(first), Some(last)) =
                (line.iter().position(inked), line.iter().rposition(inked))
            else {
                continue;
            };
            let part = |cover: u8| f32::from(cover) / 255.;
            let most = part(line.iter().copied().max().unwrap_or(0));
            let x = along + mask.origin[0] as f32;
            let y = (mask.origin[1] + row as i32) as f32;
            let [l, t, r, b] = extent.unwrap_or([f32::MAX, f32::MAX, f32::MIN, f32::MIN]);
            extent = Some([
                l.min(x + first as f32 + 1. - part(line[first])),
                t.min(y + 1. - most),
                r.max(x + last as f32 + part(line[last])),
                b.max(y + most),
            ]);
        }
    }
    extent
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_extent_is_of_the_ink_not_of_the_pictures() {
        let mask = |origin, coverage: &[u8]| GlyphMask {
            origin,
            size: [3, 2],
            coverage: coverage.to_vec(),
        };
        let glyphs = [
            (8., mask([2, -5], &[0, 255, 0, 0, 0, 0])),
            (20., mask([0, 0], &[0, 0, 0, 51, 0, 0])),
            (90., mask([0, 90], &[0; 6])),
        ];
        assert_eq!(extent(&glyphs), Some([11., -5., 20.2, 1.2]));
        assert_eq!(extent(&glyphs[2..]), None);
    }

    #[test]
    fn thickens_by_parts_of_a_pixel() {
        let dot = GlyphMask {
            origin: [0, 0],
            size: [1, 1],
            coverage: vec![200],
        };
        let thick = thicken(dot, 1.5);
        assert_eq!((thick.origin, thick.size), ([-2, -2], [5, 5]));
        assert_eq!(thick.coverage[10..15], [100, 200, 200, 200, 100]);
        let same = thicken(thick, 0.);
        assert_eq!((same.origin, same.size), ([-2, -2], [5, 5]));
        let wide = GlyphMask {
            origin: [0, 0],
            size: [2, 1],
            coverage: vec![200, 0],
        };
        assert_eq!(thicken(wide, 1.).coverage, [200, 200, 200, 0].repeat(3));
    }
}
