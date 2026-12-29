//! The picture an agent and its user look at: icons at real sizes, enlarged, as an outline and in other themes.

use crate::color::Color;
use crate::icon::{Icon, Scene, render_svg};
use crate::style::Style;
use anyhow::{Context, Result};
use resvg::tiny_skia::{self, Pixmap, PixmapPaint, Transform};
use resvg::usvg::FontdbResolver;
use std::fmt::Write;
use std::sync::LazyLock;

/// The only font the program has. Labels look the same on every computer.
pub static FONT: LazyLock<FontdbResolver> = LazyLock::new(|| {
    FontdbResolver::new(|| {
        let mut fonts = fontdb::Database::new();
        fonts.load_font_data(include_bytes!("../fonts/Inter-subset.ttf").to_vec());
        fonts
    })
});

const PAGE: Color = Color(0xd9, 0xdc, 0xe1);
const NIGHT: Color = Color(0x20, 0x22, 0x27);
const TEXT: Color = Color(0x1f, 0x23, 0x2b);
const QUIET: Color = Color(0x5b, 0x63, 0x70);
const TINT: Color = Color(0x7f, 0xb2, 0xff);

const COLUMN: i32 = 296;
const EDGE: i32 = 20;
const LARGE: i32 = 780;

struct Page {
    pixels: Pixmap,
    labels: String,
}

impl Page {
    fn new(width: i32, height: i32) -> Result<Page> {
        let mut pixels = Pixmap::new(width as u32, height as u32).context("The sheet is too large")?;
        pixels.fill(tiny_skia::Color::from_rgba8(PAGE.0, PAGE.1, PAGE.2, 255));
        Ok(Page { pixels, labels: String::new() })
    }

    fn put(&mut self, picture: &Pixmap, x: i32, y: i32) {
        self.pixels.draw_pixmap(x, y, picture.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    }

    fn band(&mut self, x: i32, y: i32, width: i32, height: i32, color: Color) {
        let _ = write!(self.labels, "<rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" rx=\"10\" fill=\"{color}\"/>");
        self.flush();
    }

    fn text(&mut self, x: i32, y: i32, size: i32, color: Color, text: &str) {
        let safe: String = text
            .chars()
            .flat_map(|c| match c {
                '&' => "&amp;".chars().collect::<Vec<_>>(),
                '<' => "&lt;".chars().collect(),
                '>' => "&gt;".chars().collect(),
                c if c.is_control() => vec![' '],
                c => vec![c],
            })
            .collect();
        let _ = write!(self.labels, "<text x=\"{x}\" y=\"{y}\" font-size=\"{size}\" fill=\"{color}\">{safe}</text>");
    }

    fn flush(&mut self) {
        if self.labels.is_empty() {
            return;
        }
        let (w, h) = (self.pixels.width(), self.pixels.height());
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\">{}</svg>",
            std::mem::take(&mut self.labels)
        );
        if let Ok(layer) = render_svg(&svg, w) {
            self.put(&layer, 0, 0);
        }
    }

    fn done(mut self) -> Pixmap {
        self.flush();
        self.pixels
    }
}

fn recolor(picture: &Pixmap, change: impl Fn(tiny_skia::ColorU8) -> tiny_skia::ColorU8) -> Pixmap {
    let mut out = picture.clone();
    for p in out.pixels_mut() {
        *p = change(p.demultiply()).premultiply();
    }
    out
}

fn enlarge(picture: &Pixmap, times: u32) -> Result<Pixmap> {
    let mut out = Pixmap::new(picture.width() * times, picture.height() * times).context("The sheet is too large")?;
    let (from, width) = (picture.width(), out.width());
    let source = picture.pixels().to_vec();
    for (i, p) in out.pixels_mut().iter_mut().enumerate() {
        let (x, y) = (i as u32 % width / times, i as u32 / width / times);
        *p = source[(y * from + x) as usize];
    }
    Ok(out)
}

fn silhouette(icon: &Icon, style: &Style, size: u32) -> Result<Pixmap> {
    Ok(recolor(&icon.render(style, Scene::DRAWING, size)?, |c| tiny_skia::ColorU8::from_rgba(12, 13, 16, c.alpha())))
}

fn lightness(c: tiny_skia::ColorU8) -> f32 {
    Color(c.red(), c.green(), c.blue()).lab().l
}

/// How light a colour is within a whole drawing, with its lightest part as 1. The clear looks of iOS draw everything
/// between the grey of the tile and white, so a drawing that is mostly bright gets more contrast. A dark one keeps
/// its light.
pub fn relative_light(whole: &Pixmap) -> impl Fn(tiny_skia::ColorU8) -> f32 + use<> {
    let solid: Vec<f32> = whole.pixels().iter().filter(|p| p.alpha() > 200).map(|p| lightness(p.demultiply())).collect();
    let brightest = solid.iter().copied().fold(0.2, f32::max);
    let average = solid.iter().sum::<f32>() / solid.len().max(1) as f32 / brightest;
    let contrast = (0.7f32.ln() / average.clamp(0.01, 0.99).ln()).clamp(1.0, 1.6);
    move |c| (lightness(c) / brightest).min(1.0).powf(contrast)
}

/// Only light and dark, for looks where the system picks the colour. `light` comes from the whole drawing, so that
/// its layers stay as different as they were.
pub fn mono(layer: &Pixmap, light: impl Fn(tiny_skia::ColorU8) -> f32) -> Pixmap {
    recolor(layer, |c| {
        let v = (255.0 * light(c)) as u8;
        tiny_skia::ColorU8::from_rgba(v, v, v, c.alpha())
    })
}

/// White that is thinner where the drawing is darker, for systems that only look at how solid a pixel is.
pub fn stencil(drawing: &Pixmap) -> Pixmap {
    let light = relative_light(drawing);
    recolor(drawing, |c| tiny_skia::ColorU8::from_rgba(255, 255, 255, (f32::from(c.alpha()) * light(c)) as u8))
}

/// Close to what iOS does with a tint: only light and dark are left, in one colour on a dark tile.
pub fn tinted(icon: &Icon, style: &Style, size: u32) -> Result<Pixmap> {
    let tile = icon.render(style, Scene::TILE, size)?;
    let drawing = icon.render(style, Scene { theme: Scene::DARK.theme, ..Scene::DRAWING }, size)?;
    let mut out = recolor(&tile, |c| tiny_skia::ColorU8::from_rgba(20, 21, 24, c.alpha()));
    let light = relative_light(&drawing);
    let layer = recolor(&drawing, |c| {
        let part = |v: u8| (f32::from(v) * light(c)) as u8;
        tiny_skia::ColorU8::from_rgba(part(TINT.0), part(TINT.1), part(TINT.2), c.alpha())
    });
    out.draw_pixmap(0, 0, layer.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    Ok(out)
}

/// An icon and the style it belongs to.
pub type Item<'a> = (&'a Icon, &'a Style);

/// A, B, … Z, then plain numbers.
pub fn letter(i: usize) -> String {
    if i < 26 { char::from(b'A' + i as u8).to_string() } else { (i + 1).to_string() }
}

/// A few icons in full detail, with the approved ones below for comparison.
pub fn detailed(icons: &[Item], approved: &[Item]) -> Result<Pixmap> {
    let columns = icons.len().max(1) as i32;
    let per_row = if icons.len() == 1 { 10 } else { ((columns * COLUMN) / 104) as usize };
    let approved_rows = approved.len().div_ceil(per_row) as i32;
    let height = 846 + if approved.is_empty() { 0 } else { 50 + approved_rows * 124 };
    let mut page = Page::new((columns * COLUMN + EDGE).max(if icons.len() == 1 { 2 * EDGE + COLUMN + LARGE } else { 0 }), height)?;
    // One icon alone also gets a large picture, to see how the parts meet.
    if let [(icon, style)] = icons {
        page.put(&icon.render(style, Scene::FULL, LARGE as u32)?, EDGE + COLUMN, 20);
    }
    for (i, (icon, style)) in icons.iter().enumerate() {
        let x = EDGE + i as i32 * COLUMN;
        page.text(x, 36, 20, TEXT, &format!("{}  {}", letter(i), icon.name));
        for (line, text) in wrap(icon.title.as_deref().unwrap_or("(no idea written down)"), 40).iter().enumerate() {
            page.text(x, 58 + 16 * line as i32, 13, QUIET, text);
        }
        page.put(&icon.render(style, Scene::FULL, 256)?, x + 4, 84);

        page.text(x, 366, 13, QUIET, "Real sizes: 64, 32, 16 px");
        for (dark, y) in [(false, 376), (true, 460)] {
            page.band(x, y, 264, 76, if dark { NIGHT } else { Color(255, 255, 255) });
            let mut at = x + 16;
            for size in [64, 32, 16] {
                page.put(&icon.render(style, Scene::FULL, size)?, at, y + 38 - size as i32 / 2);
                at += size as i32 + 28;
            }
        }
        page.text(x, 564, 13, QUIET, "Enlarged: 32 px and 16 px");
        page.put(&enlarge(&icon.render(style, Scene::FULL, 32)?, 4)?, x, 574);
        page.put(&enlarge(&icon.render(style, Scene::FULL, 16)?, 8)?, x + 136, 574);

        page.text(x, 732, 13, QUIET, "Outline");
        page.text(x + 92, 732, 13, QUIET, "Dark");
        page.text(x + 184, 732, 13, QUIET, "Tinted");
        page.put(&silhouette(icon, style, 84)?, x, 742);
        page.put(&icon.render(style, Scene::DARK, 84)?, x + 92, 742);
        page.put(&tinted(icon, style, 84)?, x + 184, 742);
    }
    if !approved.is_empty() {
        page.text(EDGE, 866, 13, QUIET, "Already approved, for comparison");
        for (i, (icon, style)) in approved.iter().enumerate() {
            let (x, y) = (EDGE + (i % per_row) as i32 * 104, 876 + (i / per_row) as i32 * 124);
            page.put(&icon.render(style, Scene::FULL, 96)?, x, y);
            page.text(x + 4, y + 110, 11, QUIET, &clip(&icon.name, 15));
        }
    }
    Ok(page.done())
}

/// Many icons at once, to spot the ones that do not belong. The more there are, the smaller they get.
pub fn overview(icons: &[Item]) -> Result<Pixmap> {
    let (columns, size) = match icons.len() {
        0..=12 => (4, 288),
        13..=24 => (6, 160),
        _ => (10, 96),
    };
    let columns = columns.min(icons.len()).max(1);
    let rows = icons.len().div_ceil(columns);
    let (wide, high) = (size + 52, size + 54);
    let mut page = Page::new(EDGE + columns as i32 * wide, EDGE + rows as i32 * high)?;
    for (i, (icon, style)) in icons.iter().enumerate() {
        let (x, y) = (EDGE + (i % columns) as i32 * wide, EDGE + (i / columns) as i32 * high);
        page.put(&icon.render(style, Scene::FULL, size as u32)?, x, y);
        page.put(&icon.render(style, Scene::FULL, 32)?, x + size + 2, y + size - 36);
        page.text(x + 4, y + size + 18, 12, TEXT, &format!("{} {}", letter(i), clip(&icon.name, 17)));
    }
    Ok(page.done())
}

/// Up to two lines, broken between words.
fn wrap(text: &str, length: usize) -> Vec<String> {
    let mut first = String::new();
    let mut words = text.split_whitespace().peekable();
    while let Some(word) = words.next_if(|w| first.is_empty() || first.chars().count() + 1 + w.chars().count() <= length) {
        if !first.is_empty() {
            first.push(' ');
        }
        first.push_str(word);
    }
    let rest = words.collect::<Vec<_>>().join(" ");
    let mut lines = vec![clip(&first, length)];
    if !rest.is_empty() {
        lines.push(clip(&rest, length));
    }
    lines
}

fn clip(text: &str, length: usize) -> String {
    if text.chars().count() > length { text.chars().take(length - 1).chain(['…']).collect() } else { text.into() }
}
