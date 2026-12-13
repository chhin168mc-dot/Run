//! OpenType Khmer script shaping (`rustybuzz`) and grapheme-cluster
//! boundary helpers for Nokor.
//!
//! Why this exists: Vanilla Minecraft's per-character `ab_glyph` / `unihex`
//! lookup draws Khmer scalars independently, turning `ខ្មែរ` into `ខ្ ែរ`
//! (broken Coeng `U+17D2`, un-reordered pre-base vowel `ែ`, and unanchored
//! subscript/diacritic marks). Routing Khmer runs through `rustybuzz` with
//! `NotoSansKhmer-Regular.ttf` performs full OpenType GSUB/GPOS shaping on
//! Desktop and Android without C/NDK HarfBuzz build dependencies.

use crate::resource_source::ResourceSource;
use ab_glyph::{Font as _, ScaleFont as _};
use rustybuzz::{Direction, Face, Script, UnicodeBuffer};
use std::collections::HashMap;
use std::str::FromStr;
use unicode_segmentation::UnicodeSegmentation;

/// Unicode Khmer block (`U+1780..=U+17FF`) and Khmer Symbols (`U+19E0..=U+19FF`).
#[inline]
pub fn is_khmer_char(c: char) -> bool {
    matches!(c, '\u{1780}'..='\u{17FF}' | '\u{19E0}'..='\u{19FF}')
}

#[inline]
pub fn has_khmer(s: &str) -> bool {
    s.chars().any(is_khmer_char)
}

/// Returns `true` if `c` is a Khmer combining mark or Coeng subscript trigger.
#[inline]
pub fn is_khmer_combining(c: char) -> bool {
    matches!(c, '\u{17B6}'..='\u{17D3}' | '\u{17DD}')
}

/// Returns safe cursor / wrap boundaries in **char indices** (from `0` to `s.chars().count()`).
/// Never splits inside an extended grapheme cluster or across a Khmer Coeng (`U+17D2`)
/// consonant subscript pair so `ខ្មែរ` stays intact for navigation and wrapping.
pub fn cluster_char_boundaries(s: &str) -> Vec<usize> {
    let raw_clusters: Vec<&str> = s.graphemes(true).collect();
    if raw_clusters.is_empty() {
        return vec![0];
    }

    // Defensive pass: if a grapheme segmenter ever left Coeng (U+17D2) at the
    // end of a segment, fuse it with the following consonant cluster.
    let mut merged: Vec<String> = Vec::with_capacity(raw_clusters.len());
    for seg in raw_clusters {
        if let Some(prev) = merged.last_mut()
            && prev.ends_with('\u{17D2}')
        {
            prev.push_str(seg);
            continue;
        }
        merged.push(seg.to_owned());
    }

    let mut boundaries = Vec::with_capacity(merged.len() + 1);
    boundaries.push(0);
    let mut char_pos = 0usize;
    for cluster in &merged {
        char_pos += cluster.chars().count();
        boundaries.push(char_pos);
    }
    boundaries
}

/// Step cursor left by one indivisible Khmer/Unicode grapheme cluster.
pub fn prev_cluster_char(s: &str, cursor_chars: usize) -> usize {
    let boundaries = cluster_char_boundaries(s);
    let mut prev = 0usize;
    for &b in &boundaries {
        if b < cursor_chars {
            prev = b;
        } else {
            break;
        }
    }
    prev
}

/// Step cursor right by one indivisible Khmer/Unicode grapheme cluster.
pub fn next_cluster_char(s: &str, cursor_chars: usize) -> usize {
    let boundaries = cluster_char_boundaries(s);
    let total = *boundaries.last().unwrap_or(&0);
    for &b in &boundaries {
        if b > cursor_chars {
            return b;
        }
    }
    total
}

/// One shaped glyph emitted by `rustybuzz`, scaled into Minecraft GUI pixels.
#[derive(Clone, Copy, Debug)]
pub struct ShapedGlyph {
    pub glyph_id: u16,
    pub x_advance: f32,
    pub x_offset: f32,
    pub y_offset: f32,
    /// Byte offset in the shaped input run where this glyph's cluster starts.
    pub cluster_byte: u32,
}

/// Holds the Khmer fallback TrueType font bytes and rasterizer metadata.
pub struct KhmerShaper {
    bytes: Vec<u8>,
    ab_font: ab_glyph::FontVec,
    units_per_em: f32,
    gui_size: f32,
    oversample: f32,
    run_cache: HashMap<String, Vec<ShapedGlyph>>,
}

const BUNDLED_KHMER_TTF: &[u8] =
    include_bytes!("../../nokor-client/assets/nokor/font/NotoSansKhmer-Regular.ttf");

impl KhmerShaper {
    const FONT_PATHS: [&'static str; 3] = [
        "assets/nokor/font/NotoSansKhmer-Regular.ttf",
        "assets/minecraft/font/NotoSansKhmer-Regular.ttf",
        "assets/nokor/font/khmer.ttf",
    ];

    /// Attempts to load `NotoSansKhmer-Regular.ttf` from the active `ResourceSource`,
    /// falling back to the bundled font compiled into `nokor-client-render`.
    pub fn load(source: &ResourceSource) -> Option<Self> {
        for path in Self::FONT_PATHS {
            if let Ok(bytes) = source.read(path)
                && let Some(shaper) = Self::from_bytes(bytes)
            {
                return Some(shaper);
            }
        }
        Self::from_bytes(BUNDLED_KHMER_TTF.to_vec())
    }

    pub fn from_bytes(bytes: Vec<u8>) -> Option<Self> {
        let face = Face::from_slice(&bytes, 0)?;
        let units_per_em = face.units_per_em().max(1) as f32;
        let ab_font = ab_glyph::FontVec::try_from_vec(bytes.clone()).ok()?;
        Some(Self {
            bytes,
            ab_font,
            units_per_em,
            gui_size: 9.0,
            oversample: 4.0,
            run_cache: HashMap::new(),
        })
    }

    pub fn clear_cache(&mut self) {
        self.run_cache.clear();
    }

    /// Shapes a contiguous Khmer (or mixed Khmer + punctuation) run into
    /// OpenType GSUB/GPOS positioned glyph IDs in GUI pixel units.
    pub fn shape_run(&mut self, text: &str) -> &[ShapedGlyph] {
        if !self.run_cache.contains_key(text) {
            let shaped = self.compute_shaped_run(text);
            self.run_cache.insert(text.to_owned(), shaped);
        }
        self.run_cache.get(text).map(Vec::as_slice).unwrap_or(&[])
    }

    fn compute_shaped_run(&self, text: &str) -> Vec<ShapedGlyph> {
        let Some(face) = Face::from_slice(&self.bytes, 0) else {
            return Vec::new();
        };

        let mut buffer = UnicodeBuffer::new();
        buffer.push_str(text);
        buffer.set_direction(Direction::LeftToRight);
        if let Ok(script) = Script::from_str("Khmr") {
            buffer.set_script(script);
        }
        if let Ok(lang) = rustybuzz::Language::from_str("km") {
            buffer.set_language(lang);
        }

        let output = rustybuzz::shape(&face, &[], buffer);
        let infos = output.glyph_infos();
        let positions = output.glyph_positions();
        let scale = self.gui_size / self.units_per_em;

        infos
            .iter()
            .zip(positions.iter())
            .map(|(info, pos)| ShapedGlyph {
                glyph_id: info.glyph_id as u16,
                x_advance: (pos.x_advance as f32) * scale,
                x_offset: (pos.x_offset as f32) * scale,
                y_offset: (pos.y_offset as f32) * scale,
                cluster_byte: info.cluster,
            })
            .collect()
    }

    /// Rasterizes a shaped `GlyphId` into an RGBA8888 bitmap for the shared HUD atlas.
    pub fn rasterize_glyph(
        &self,
        glyph_id: u16,
    ) -> Option<(crate::font::Glyph, Option<(u32, u32, Vec<u8>)>)> {
        let gid = ab_glyph::GlyphId(glyph_id);
        let px_scale = ab_glyph::PxScale::from(self.gui_size * self.oversample);
        let scaled = self.ab_font.as_scaled(px_scale);
        let advance = scaled.h_advance(gid) / self.oversample;

        let glyph = gid.with_scale_and_position(px_scale, ab_glyph::point(0.0, scaled.ascent()));
        let Some(outlined) = self.ab_font.outline_glyph(glyph) else {
            return Some((
                crate::font::Glyph {
                    rect: None,
                    left: 0.0,
                    top: 0.0,
                    right: 0.0,
                    bottom: 0.0,
                    advance,
                    offset: 1.0,
                },
                None,
            ));
        };

        let bounds = outlined.px_bounds();
        let w = (bounds.width().ceil() as u32).max(1);
        let h = (bounds.height().ceil() as u32).max(1);
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        outlined.draw(|x, y, cov| {
            let idx = ((y * w + x) * 4) as usize;
            if idx + 3 < rgba.len() {
                rgba[idx] = 255;
                rgba[idx + 1] = 255;
                rgba[idx + 2] = 255;
                rgba[idx + 3] = (cov.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        });

        let baseline_y = 7.0;
        let left = bounds.min.x / self.oversample;
        let top = baseline_y + (bounds.min.y - scaled.ascent()) / self.oversample;
        let right = left + (w as f32) / self.oversample;
        let bottom = top + (h as f32) / self.oversample;

        Some((
            crate::font::Glyph {
                rect: None,
                left,
                top,
                right,
                bottom,
                advance,
                offset: 1.0,
            },
            Some((w, h, rgba)),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn khmer_syllable_clusters_stay_indivisible() {
        let word = "ខ្មែរ";
        let bounds = cluster_char_boundaries(word);
        assert_eq!(bounds, vec![0, 4, 5]);
        assert_eq!(prev_cluster_char(word, 5), 4);
        assert_eq!(prev_cluster_char(word, 4), 0);
        assert_eq!(next_cluster_char(word, 0), 4);
        assert_eq!(next_cluster_char(word, 4), 5);
    }
}
