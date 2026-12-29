//! Starts a style from a picture of an existing icon.

use crate::color::{Color, Lab};
use crate::style::{Kind, Style};
use anyhow::{Context, Result, bail};
use resvg::tiny_skia::Pixmap;
use std::path::Path;

/// Reads the tile, its size and the most vivid colour. The rest is worked out from those.
pub fn from_png(path: &Path, name: &str, kind: Kind) -> Result<Style> {
    if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
        bail!("Give a PNG picture of the icon");
    }
    let picture = Pixmap::load_png(path).with_context(|| format!("Cannot read {} as PNG", path.display()))?;
    let (w, h) = (picture.width() as usize, picture.height() as usize);
    if w != h || w < 64 {
        bail!("The picture must be square and at least 64 pixels wide");
    }
    let solid = |x: usize, y: usize| picture.pixels()[y * w + x].alpha() > 250;
    let at = |x: usize, y: usize| {
        let c = picture.pixels()[y * w + x].demultiply();
        Color(c.red(), c.green(), c.blue())
    };
    let middle = w / 2;
    let (Some(left), Some(right)) = ((0..w).find(|&x| solid(x, middle)), (0..w).rfind(|&x| solid(x, middle))) else {
        bail!("The middle of the picture is empty")
    };
    let (Some(top), Some(bottom)) = ((0..h).find(|&y| solid(middle, y)), (0..h).rfind(|&y| solid(middle, y))) else {
        bail!("The middle of the picture is empty")
    };
    let size = (right - left + 1) as f32 / w as f32;
    if size < 0.3 {
        bail!("The picture has no tile to learn from");
    }
    // A little inside the edge, where the tile is not yet covered by the drawing.
    let inset = (bottom - top) / 40 + 1;
    let tile = [at(middle, top + inset), at(middle, bottom - inset)];
    let is_tile = |lab: Lab| tile.iter().any(|t| t.lab().distance(lab) < 0.12);
    let mut groups: Vec<(Lab, f32)> = Vec::new();
    for y in (top..=bottom).step_by(w.div_ceil(128)) {
        for x in (left..=right).step_by(w.div_ceil(128)).filter(|&x| solid(x, y)) {
            let lab = at(x, y).lab();
            if is_tile(lab) {
                continue;
            }
            match groups.iter_mut().find(|g| g.0.distance(lab) < 0.1) {
                Some(g) => g.1 += 1.0,
                None => groups.push((lab, 1.0)),
            }
        }
    }
    let all: f32 = groups.iter().map(|g| g.1).sum();
    let vivid =
        groups.iter().filter(|g| g.1 > 0.02 * all).max_by(|a, b| (a.0.chroma() * a.1.sqrt()).total_cmp(&(b.0.chroma() * b.1.sqrt())));
    let accent = vivid.map_or(tile[0], |g| g.0.color());
    let flat = tile[0].lab().distance(tile[1].lab()) < 0.02;
    let mut style = Style::start(name, kind, if flat { &tile[..1] } else { &tile }, &[accent]);
    style.tile.size = (size * 1000.0).round() / 1000.0;
    if flat {
        style.tile.fill = vec![tile[0]];
    }
    Ok(style)
}
