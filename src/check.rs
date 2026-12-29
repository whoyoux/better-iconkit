//! Finds what is wrong with an icon. Faults block it, warnings need a second look.

use crate::color::{Color, Lab};
use crate::icon::{Icon, Scene};
use crate::style::Style;
use anyhow::Result;
use resvg::tiny_skia::Pixmap;
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Fault,
    Warning,
}

#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    pub level: Level,
    pub code: &'static str,
    pub message: String,
    pub fix: String,
}

pub fn fault(code: &'static str, message: impl Into<String>, fix: impl Into<String>) -> Finding {
    Finding { level: Level::Fault, code, message: message.into(), fix: fix.into() }
}

fn warning(code: &'static str, message: impl Into<String>, fix: impl Into<String>) -> Finding {
    Finding { level: Level::Warning, code, message: message.into(), fix: fix.into() }
}

/// Words for ideas that stand for nothing in particular or that AI tools reach for first.
const CLICHES: [&str; 25] = [
    "sparkle",
    "sparkles",
    "orb",
    "swirl",
    "robot",
    "brain",
    "neural",
    "nodes",
    "network",
    "infinity",
    "atom",
    "rocket",
    "lightbulb",
    "bulb",
    "gear",
    "cog",
    "magic",
    "wand",
    "globe",
    "shield",
    "puzzle",
    "hexagon",
    "abstract",
    "blob",
    "aura",
];

const SIZE: u32 = 256;

/// Numbers measured on the pixels of one icon.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Measures {
    /// Share of the tile under the drawing.
    pub cover: f32,
    /// Share of the drawing that stands out from the tile.
    pub visible: f32,
    /// Share of the drawing outside the tile.
    pub outside: f32,
    /// How many main colours the whole icon has.
    pub colors: usize,
    /// How much of the contrast is left at 16 pixels.
    pub small: f32,
    /// How far the drawing is from the middle, as a share of the tile.
    pub off_center: [f32; 2],
    /// Smallest space between the drawing and the edge, as a share of the tile.
    pub margin: f32,
    #[serde(skip)]
    pub shape: Vec<bool>,
    /// The icon at 32 pixels, to compare it with others.
    #[serde(skip)]
    look: Vec<Lab>,
}

fn color_at(p: &Pixmap, i: usize) -> Color {
    let c = p.pixels()[i].demultiply();
    Color(c.red(), c.green(), c.blue())
}

fn alpha(p: &Pixmap, i: usize) -> f32 {
    f32::from(p.pixels()[i].alpha()) / 255.0
}

pub fn measure(icon: &Icon, style: &Style) -> Result<Measures> {
    let full = icon.render(style, Scene::FULL, SIZE)?;
    let tile = icon.render(style, Scene::TILE, SIZE)?;
    let drawing = icon.render(style, Scene::DRAWING, SIZE)?;
    let small = icon.render(style, Scene::FULL, 16)?;
    let n = SIZE as usize;
    let mut m = Measures { margin: 1.0, ..Default::default() };
    let (mut tile_area, mut area, mut solid, mut stands_out, mut outside) = (0.0, 0.0, 0.0_f32, 0.0, 0.0);
    let (mut left, mut right, mut top, mut bottom) = (n, 0, n, 0);
    let mut lights = Vec::new();
    for i in 0..n * n {
        let (inside, ink) = (alpha(&tile, i), alpha(&drawing, i));
        tile_area += inside;
        area += ink;
        // A soft shadow may cross the edge.
        if ink > 0.35 {
            outside += ink * (1.0 - inside);
        }
        if inside > 0.99 {
            lights.push(color_at(&full, i).lab().l);
        }
        if ink > 0.6 {
            solid += 1.0;
            let (x, y) = (i % n, i / n);
            (left, right, top, bottom) = (left.min(x), right.max(x), top.min(y), bottom.max(y));
            // Coral on turquoise is as bright as its background and still stands out.
            let (over, under) = (color_at(&full, i), color_at(&tile, i));
            if inside > 0.99 && (over.contrast(under) >= 2.0 || hue_distance(over.lab(), under.lab()) > 0.15) {
                stands_out += 1.0;
            }
        }
    }
    m.cover = area / tile_area;
    m.outside = if area > 0.0 { outside / area } else { 0.0 };
    m.visible = if solid > 0.0 { stands_out / solid } else { 0.0 };
    if solid > 0.0 {
        let width = n as f32 * style.tile.size;
        let edge = (n as f32 - width) / 2.0;
        let gaps = [left as f32 - edge, edge + width - right as f32 - 1.0, top as f32 - edge, edge + width - bottom as f32 - 1.0]
            .map(|g| g / width);
        m.margin = gaps.iter().copied().fold(1.0, f32::min);
        m.off_center = [(gaps[0] - gaps[1]) / 2.0, (gaps[2] - gaps[3]) / 2.0];
    }
    m.colors = main_colors(&full);
    let small_lights: Vec<f32> = (0..256).filter(|&i| alpha(&small, i) > 0.99).map(|i| color_at(&small, i).lab().l).collect();
    m.small = spread(&small_lights) / spread(&lights).max(0.001);
    m.shape = shape(&drawing);
    let tiny = icon.render(style, Scene::FULL, 32)?;
    m.look = (0..32 * 32).map(|i| color_at(&tiny, i).lab()).collect();
    Ok(m)
}

fn spread(values: &[f32]) -> f32 {
    let n = values.len().max(1) as f32;
    let mean = values.iter().sum::<f32>() / n;
    (values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / n).sqrt()
}

/// Lightness counts less, so the two ends of a soft gradient are one colour.
fn hue_distance(a: Lab, b: Lab) -> f32 {
    (0.35 * (a.l - b.l)).hypot(a.a - b.a).hypot(a.b - b.b)
}

fn main_colors(p: &Pixmap) -> usize {
    let mut groups: Vec<(Lab, usize)> = Vec::new();
    let mut total = 0;
    for i in (0..p.pixels().len()).step_by(3).filter(|&i| alpha(p, i) > 0.99) {
        let lab = color_at(p, i).lab();
        total += 1;
        match groups.iter_mut().find(|g| hue_distance(g.0, lab) < 0.09) {
            Some(group) => group.1 += 1,
            None => groups.push((lab, 1)),
        }
    }
    groups.iter().filter(|g| g.1 as f32 > 0.03 * total as f32).count()
}

/// The drawing as 32 by 32 filled or empty squares, to compare outlines.
fn shape(drawing: &Pixmap) -> Vec<bool> {
    let (n, step) = (SIZE as usize, SIZE as usize / 32);
    (0..32 * 32)
        .map(|cell| {
            let (cx, cy) = (cell % 32 * step, cell / 32 * step);
            let filled: f32 = (0..step * step).map(|k| alpha(drawing, (cy + k / step) * n + cx + k % step)).sum();
            filled > (step * step) as f32 / 2.0
        })
        .collect()
}

/// Whether two icons could be mixed up: nearly the same outline, and nearly the same picture inside it.
pub fn alike(a: &Measures, b: &Measures) -> bool {
    let apart = a.look.iter().zip(&b.look).map(|(p, q)| p.distance(*q)).sum::<f32>() / a.look.len().max(1) as f32;
    // Exactly the same picture is the same icon, such as a sketch and its approved copy.
    outline(a, b) > 0.75 && apart < 0.06 && apart > 0.0
}

/// 1 for the same outline, 0 for outlines with nothing in common.
fn outline(a: &Measures, b: &Measures) -> f32 {
    let both = a.shape.iter().zip(&b.shape).filter(|(x, y)| **x && **y).count();
    let any = a.shape.iter().zip(&b.shape).filter(|(x, y)| **x || **y).count();
    if any == 0 { 0.0 } else { both as f32 / any as f32 }
}

fn percent(v: f32) -> String {
    if v > 0.0 && v < 0.01 { "Less than 1%".into() } else { format!("{:.0}%", v * 100.0) }
}

/// Everything there is to say about one icon. `approved` are the other finished icons in this style.
pub fn check(icon: &Icon, style: &Style, approved: &[(String, Measures)]) -> Result<(Vec<Finding>, Option<Measures>)> {
    let mut found = icon.faults.clone();
    if !icon.can_render() {
        return Ok((found, None));
    }
    let m = measure(icon, style)?;
    if m.cover < 0.005 && icon.fills_the_tile() {
        // A keyboard or a camera front that is the background itself.
        return Ok((found, Some(m)));
    }
    if m.cover < 0.005 {
        found.push(fault("empty", "Nothing is drawn", "Draw the idea with colours of the style."));
        return Ok((found, Some(m)));
    }
    if m.outside > 0.002 {
        found.push(fault(
            "cut-off",
            format!("{} of the drawing is outside the tile", percent(m.outside)),
            "Move or shrink it. If it should run off the edge, put it in <g clip-path=\"var(--tile)\">.",
        ));
    }
    if m.visible < 0.35 {
        let roles = style.roles_for(&icon.name);
        let tile = style.tile.fill[0].mix(style.tile.fill[style.tile.fill.len() - 1], 0.5);
        let too_close =
            |(name, colors): &(&String, &Vec<Color>)| icon.paints.contains(*name) && colors.iter().all(|c| c.contrast(tile) < 2.0);
        let close: Vec<_> = roles.iter().filter(too_close).map(|(name, _)| format!("var(--{name})")).collect();
        let which = if close.is_empty() { String::new() } else { format!(". Too close to the background: {}", close.join(", ")) };
        // A dark phone with a bright edge is fine on a dark tile, so only an almost invisible drawing is a fault.
        let kind = if m.visible < 0.1 { fault } else { |code, message, fix| warning(code, message, fix) };
        found.push(kind(
            "low-contrast",
            format!("{} of the drawing stands out from the tile{which}", percent(m.visible)),
            "Give the big shapes a paint that is clearly lighter or darker than the tile.",
        ));
    }
    match &icon.title {
        None => found.push(warning(
            "no-idea",
            "The file does not say what the icon shows",
            "Add <title> with the one thing it shows, in two or three words.",
        )),
        Some(title) => {
            let words: Vec<String> = title.to_lowercase().split(|c: char| !c.is_alphanumeric()).map(String::from).collect();
            if let Some(word) = CLICHES.iter().find(|c| words.iter().any(|w| w == *c)) {
                found.push(warning(
                    "cliche",
                    format!("\"{word}\" is a worn-out idea that says little about an app"),
                    "Pick a thing people see or hold when they do what the app is for.",
                ));
            }
        }
    }
    if m.cover < 0.12 {
        found.push(warning(
            "too-small",
            format!("The drawing covers {} of the tile", percent(m.cover)),
            "Make it bigger or use solid shapes in place of lines. Aim for 20% to 45%.",
        ));
    }
    if m.colors > 8 {
        found.push(warning(
            "many-colours",
            format!("{} main colours", m.colors),
            "Good icons mostly have two to four hues, each in several shades.",
        ));
    }
    let known: Vec<Lab> = style.roles_for(&icon.name).values().flatten().chain(&style.tile.fill).map(|c| c.lab()).collect();
    let mut strangers: Vec<Color> = Vec::new();
    for &color in &icon.own_colors {
        let lab = color.lab();
        let new = strangers.iter().all(|s| hue_distance(s.lab(), lab) > 0.05);
        if lab.a.hypot(lab.b) > 0.05 && new && known.iter().all(|k| hue_distance(*k, lab) > 0.12) {
            strangers.push(color);
        }
    }
    // One icon alone may use any colours. In a family they set it apart.
    if approved.iter().any(|(name, _)| *name != icon.name) && !strangers.is_empty() {
        let names: Vec<_> = strangers.iter().take(4).map(Color::to_string).collect();
        found.push(warning(
            "new-colours",
            format!("Colours the approved icons do not have: {}", names.join(", ")),
            "Use the paints of the style, or add the colour to style.json if the family needs it.",
        ));
    }
    if m.small < 0.6 {
        found.push(warning(
            "lost-when-small",
            format!("Only {} of the contrast is left at 16 px", percent(m.small)),
            "Remove small parts, make lines thicker and gaps wider.",
        ));
    }
    // Something clipped by the tile runs off the edge on purpose.
    let bleeds = m.margin < if icon.paints.contains("tile") { 0.05 } else { 0.01 };
    if !bleeds && m.margin < 0.05 {
        found.push(warning(
            "near-the-edge",
            "The drawing almost touches the edge",
            "Leave at least 8% of the tile free, or let it clearly run off the edge.",
        ));
    }
    let [x, y] = m.off_center;
    if !bleeds && (x.abs() > 0.05 || y.abs() > 0.05) {
        let mut way = Vec::new();
        if x.abs() > 0.05 {
            way.push(format!("{} to the {}", percent(x.abs()), if x > 0.0 { "right" } else { "left" }));
        }
        if y.abs() > 0.05 {
            way.push(format!("{} too {}", percent(y.abs()), if y > 0.0 { "low" } else { "high" }));
        }
        found.push(warning("off-centre", format!("The drawing is {}", way.join(" and ")), "Centre it, unless it looks right this way."));
    }
    let others: Vec<_> = approved.iter().filter(|(name, _)| *name != icon.name).collect();
    for (name, other) in &others {
        if alike(&m, other) {
            found.push(warning(
                "looks-like",
                format!("It looks almost the same as {name}"),
                "Change the shape, so the two are not mixed up.",
            ));
        }
    }
    if others.len() >= 3 {
        let mut covers: Vec<f32> = others.iter().map(|o| o.1.cover).collect();
        covers.sort_by(f32::total_cmp);
        let usual = covers[covers.len() / 2];
        if m.cover < usual * 0.5 || m.cover > usual * 2.0 {
            found.push(warning(
                "stands-out",
                format!("It covers {} of the tile, the approved icons usually {}", percent(m.cover), percent(usual)),
                "Match the size and weight of the others.",
            ));
        }
    }
    Ok((found, Some(m)))
}
