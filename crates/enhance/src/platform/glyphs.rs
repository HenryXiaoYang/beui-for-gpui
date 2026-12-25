//! Draws glyphs without macOS's font smoothing, which GPUI can't turn off.

use gpui::{Bounds, DevicePixels, Font, FontId, FontStyle, PlatformTextSystem, Point};
use gpui::{RenderGlyphParams, Size};
use objc2_core_foundation::{CFData, CFRetained, CGPoint};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGContext, CGDataProvider, CGFont, CGImageAlphaInfo,
};
use objc2_core_text::{CTFont, CTFontTableOptions};
use parking_lot::RwLock;
use std::{collections::HashMap, ptr::NonNull};

/// The fonts the app has added. For others there is no way from a [`FontId`] to the font.
#[derive(Default)]
pub(super) struct AddedFonts(RwLock<Added>);

#[derive(Default)]
struct Added {
    fonts: Vec<AddedFont>,
    /// The index in `fonts` of the ids handed out for them.
    ids: HashMap<FontId, usize>,
}

struct AddedFont {
    family: String,
    weight: u16,
    font: CFRetained<CGFont>,
}

// SAFETY: A `CGFont` never changes, and Core Graphics allows using one from any thread.
unsafe impl Send for AddedFont {}
unsafe impl Sync for AddedFont {}

impl AddedFonts {
    pub fn add(&self, file: &[u8]) {
        if let Some(font) = AddedFont::read(file) {
            self.0.write().fonts.push(font);
        }
    }

    /// Notes that `id` is what `font` was found as.
    pub fn found(&self, font: &Font, id: FontId) {
        if self.0.read().ids.contains_key(&id) || font.style != FontStyle::Normal {
            return;
        }
        let mut added = self.0.write();
        // For any other weight GPUI picks a neighbour by rules of its own.
        let index = added.fonts.iter().position(|added| {
            added.family == font.family.as_ref() && f32::from(added.weight) == font.weight.0
        });
        if let Some(index) = index {
            added.ids.insert(id, index);
        }
    }

    /// Draws a glyph with the settings GPUI uses, except for smoothing.
    pub fn draw(
        &self,
        params: &RenderGlyphParams,
        bounds: Bounds<DevicePixels>,
    ) -> Option<(Size<DevicePixels>, Vec<u8>)> {
        let added = self.0.read();
        let font = &added.fonts[*added.ids.get(&params.font_id)?].font;
        let size = drawn_size(params, bounds);
        let (width, height) = (size.width.0 as usize, size.height.0 as usize);
        let mut bytes = vec![0u8; width * height];
        // SAFETY: The buffer is as large as the context is told and outlives it, and a context
        // without colors takes no color space.
        let context = unsafe {
            CGBitmapContextCreate(
                bytes.as_mut_ptr().cast(),
                width,
                height,
                8,
                width,
                None,
                CGImageAlphaInfo::Only.0,
            )
        }?;
        let scale = f64::from(params.scale_factor);
        let cx = Some(&*context);
        CGContext::translate_ctm(
            cx,
            -f64::from(bounds.origin.x.0),
            f64::from(bounds.origin.y.0 + bounds.size.height.0),
        );
        CGContext::scale_ctm(cx, scale, scale);
        CGContext::set_should_antialias(cx, true);
        CGContext::set_allows_font_smoothing(cx, false);
        CGContext::set_should_smooth_fonts(cx, false);
        CGContext::set_allows_font_subpixel_positioning(cx, true);
        CGContext::set_should_subpixel_position_fonts(cx, true);
        CGContext::set_allows_font_subpixel_quantization(cx, false);
        CGContext::set_should_subpixel_quantize_fonts(cx, false);
        CGContext::set_gray_fill_color(cx, 0., 1.);
        let part = |part: u8| f64::from(part) / 4. / scale;
        let mut at = CGPoint {
            x: part(params.subpixel_variant.x),
            y: part(params.subpixel_variant.y),
        };
        let mut glyph = params.glyph_id.0 as u16;
        // SAFETY: Both pointers are to one live value, as the count says.
        unsafe {
            CTFont::with_graphics_font(
                font,
                f64::from(f32::from(params.font_size)),
                std::ptr::null(),
                None,
            )
            .draw_glyphs(
                NonNull::from(&mut glyph),
                NonNull::from(&mut at),
                1,
                &context,
            );
        }
        drop(context);
        Some((size, bytes))
    }
}

impl AddedFont {
    fn read(file: &[u8]) -> Option<Self> {
        let provider = CGDataProvider::with_cf_data(Some(&CFData::from_bytes(file)))?;
        let font = CGFont::with_data_provider(&provider)?;
        // SAFETY: A null matrix stands for none.
        let sized = unsafe { CTFont::with_graphics_font(&font, 16., std::ptr::null(), None) };
        // SAFETY: Reads a table of a live font.
        let table = unsafe { sized.table(u32::from_be_bytes(*b"OS/2"), CTFontTableOptions(0)) }?;
        let table = table.to_vec();
        let number = |at: usize| Some(u16::from_be_bytes([*table.get(at)?, *table.get(at + 1)?]));
        let italic = number(62)? & 1 != 0;
        (!italic).then_some(Self {
            // SAFETY: Reads the name of a live font.
            family: unsafe { sized.family_name() }.to_string(),
            weight: number(4)?,
            font,
        })
    }
}

/// GPUI makes room for the part of a pixel a glyph is moved by.
fn drawn_size(params: &RenderGlyphParams, bounds: Bounds<DevicePixels>) -> Size<DevicePixels> {
    Size {
        width: DevicePixels(bounds.size.width.0 + i32::from(params.subpixel_variant.x > 0)),
        height: DevicePixels(bounds.size.height.0 + i32::from(params.subpixel_variant.y > 0)),
    }
}

/// Nearly the same for any font. Smoothing thickens a glyph by a fixed part of a pixel, so little is
/// left of it in one that is drawn many times as large and averaged down.
pub(super) fn draw_averaged(
    text: &dyn PlatformTextSystem,
    params: &RenderGlyphParams,
    bounds: Bounds<DevicePixels>,
) -> anyhow::Result<(Size<DevicePixels>, Vec<u8>)> {
    /// A multiple of GPUI's four positions within a pixel.
    const TIMES: i32 = 8;
    let large = RenderGlyphParams {
        scale_factor: params.scale_factor * TIMES as f32,
        subpixel_variant: Point::default(),
        dilation: 0,
        ..params.clone()
    };
    let large_bounds = text.glyph_raster_bounds(&large)?;
    let (large_size, large_bytes) = text.rasterize_glyph(&large, large_bounds)?;
    let shift = params
        .subpixel_variant
        .map(|part| i32::from(part) * TIMES / 4);
    let size = drawn_size(params, bounds);
    let left = large_bounds.origin.x.0 + shift.x - bounds.origin.x.0 * TIMES;
    let top = large_bounds.origin.y.0 + shift.y - bounds.origin.y.0 * TIMES;
    let mut sums = vec![0u32; (size.width.0 * size.height.0) as usize];
    let rows = large_bytes.chunks_exact(large_size.width.0.max(1) as usize);
    for (y, row) in (top..).zip(rows) {
        let y = y.div_euclid(TIMES);
        if !(0..size.height.0).contains(&y) {
            continue;
        }
        for (x, coverage) in (left..).zip(row) {
            let x = x.div_euclid(TIMES);
            if (0..size.width.0).contains(&x) {
                sums[(y * size.width.0 + x) as usize] += u32::from(*coverage);
            }
        }
    }
    let area = (TIMES * TIMES) as u32;
    let bytes = sums.into_iter().map(|sum| ((sum + area / 2) / area) as u8);
    Ok((size, bytes.collect()))
}
