//! Finished files for Apple systems, Windows, websites and Android.

use crate::color::Color;
use crate::icon::{Frame, Icon, Part, Scene, Theme};
use crate::sheet;
use crate::style::{Kind, Style};
use anyhow::{Context, Result};
use clap::ValueEnum;
use resvg::tiny_skia::{ColorU8, Pixmap};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug, ValueEnum)]
pub enum Target {
    /// AppIcon.icon for Xcode 26 and newer: iPhone, iPad and Mac, with every theme
    Apple,
    /// .icns for Mac apps made without Xcode
    Mac,
    /// .ico
    Windows,
    /// Favicons and web app icons
    Web,
    /// Adaptive icon with a one-colour layer for themes
    Android,
}

const SQUARE: Scene = Scene { frame: Frame::Square, ..Scene::FULL };
const ROUND: Scene = Scene { frame: Frame::Tile, ..Scene::FULL };

struct Folder {
    root: PathBuf,
    count: usize,
}

impl Folder {
    fn save(&mut self, name: &str, bytes: &[u8]) -> Result<()> {
        let path = self.root.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).with_context(|| format!("Cannot create {}", parent.display()))?;
        }
        std::fs::write(&path, bytes).with_context(|| format!("Cannot write {}", path.display()))?;
        self.count += 1;
        Ok(())
    }

    fn png(&mut self, name: &str, picture: &Pixmap) -> Result<()> {
        self.save(name, &picture.encode_png()?)
    }
}

/// Writes the files. Returns each folder and how many files went into it.
pub fn export(icon: &Icon, style: &Style, targets: &[Target], root: &Path) -> Result<Vec<(PathBuf, usize)>> {
    let mut written = Vec::new();
    for target in targets {
        let name = target.to_possible_value().map(|v| v.get_name().to_string()).unwrap_or_default();
        let mut to = Folder { root: root.join(name), count: 0 };
        match target {
            Target::Apple => apple(icon, style, &mut to)?,
            Target::Mac => to.save(&format!("{}.icns", icon.name), &icns(icon, style)?)?,
            Target::Windows => to.save(&format!("{}.ico", icon.name), &ico(icon, style, &[16, 20, 24, 32, 40, 48, 64, 256])?)?,
            Target::Web => web(icon, style, &mut to)?,
            Target::Android => android(icon, style, &mut to)?,
        }
        written.push((to.root, to.count));
    }
    Ok(written)
}

/// Lines for the `<head>` of a page.
pub const HEAD: &str = r##"<link rel="icon" href="/favicon.ico" sizes="32x32">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<link rel="manifest" href="/site.webmanifest">"##;

fn web(icon: &Icon, style: &Style, to: &mut Folder) -> Result<()> {
    to.save("favicon.svg", icon.svg(style, ROUND).as_bytes())?;
    to.save("favicon.ico", &ico(icon, style, &[16, 32, 48])?)?;
    to.png("apple-touch-icon.png", &icon.render(style, SQUARE, 180)?)?;
    to.png("icon-192.png", &icon.render(style, ROUND, 192)?)?;
    to.png("icon-512.png", &icon.render(style, ROUND, 512)?)?;
    to.png("icon-maskable-512.png", &icon.render(style, SQUARE, 512)?)?;
    let picture = |file: &str, size: u32, purpose: &str| json!({ "src": format!("/{file}"), "sizes": format!("{size}x{size}"), "type": "image/png", "purpose": purpose });
    let manifest = json!({ "icons": [
        picture("icon-192.png", 192, "any"),
        picture("icon-512.png", 512, "any"),
        picture("icon-maskable-512.png", 512, "maskable"),
    ]});
    to.save("site.webmanifest", serde_json::to_string_pretty(&manifest)?.as_bytes())
}

// Apple

fn apple_color(c: Color) -> String {
    let part = |v: u8| f32::from(v) / 255.0;
    format!("srgb:{:.5},{:.5},{:.5},1.00000", part(c.0), part(c.1), part(c.2))
}

fn apple_fill(colors: &[Color]) -> Value {
    match colors {
        [one] => json!({ "solid": apple_color(*one) }),
        _ => json!({ "linear-gradient": [apple_color(colors[0]), apple_color(colors[colors.len() - 1])] }),
    }
}

fn is_empty(picture: &Pixmap) -> bool {
    picture.pixels().iter().all(|p| p.alpha() == 0)
}

/// A folder with `icon.json` and one picture per layer. The system adds the round corners, the shadows between
/// the groups, the light on the edges, and the clear and tinted looks.
fn apple(icon: &Icon, style: &Style, to: &mut Folder) -> Result<()> {
    let layer = |theme, drawing, behind| Scene { theme, frame: Frame::Square, fill: false, behind, drawing, shadow: false };
    let mut groups = Vec::new();
    // Groups go from front to back.
    for i in (0..icon.depth()).rev() {
        let light = icon.render(style, layer(Theme::Default, Part::Layer(i), false), 1024)?;
        if is_empty(&light) {
            continue;
        }
        let dark = icon.render(style, layer(Theme::Dark, Part::Layer(i), false), 1024)?;
        let name = format!("layer-{}", i + 1);
        to.png(&format!("AppIcon.icon/Assets/{name}.png"), &light)?;
        let mut images = vec![json!({ "value": format!("{name}.png") })];
        if dark != light {
            to.png(&format!("AppIcon.icon/Assets/{name}-dark.png"), &dark)?;
            images.push(json!({ "appearance": "dark", "value": format!("{name}-dark.png") }));
        }
        to.png(&format!("AppIcon.icon/Assets/{name}-mono.png"), &sheet::mono(&dark))?;
        images.push(json!({ "appearance": "tinted", "value": format!("{name}-mono.png") }));
        groups.push(json!({
            "layers": [{ "name": name, "image-name-specializations": images, "glass": style.kind == Kind::Sign }],
            "shadow": { "kind": if style.shadow.is_some() { "neutral" } else { "none" }, "opacity": 0.5 },
            "translucency": { "enabled": false, "value": 0.5 },
        }));
    }
    let behind = icon.render(style, layer(Theme::Default, Part::None, true), 1024)?;
    if !is_empty(&behind) {
        to.png("AppIcon.icon/Assets/background.png", &behind)?;
        let mut back = json!({ "name": "background", "glass": false });
        let dark = icon.render(style, layer(Theme::Dark, Part::None, true), 1024)?;
        let mut hidden = vec![json!({ "value": false }), json!({ "appearance": "tinted", "value": true })];
        if is_empty(&dark) {
            back["image-name"] = json!("background.png");
            hidden.push(json!({ "appearance": "dark", "value": true }));
        } else {
            to.png("AppIcon.icon/Assets/background-dark.png", &dark)?;
            back["image-name-specializations"] =
                json!([{ "value": "background.png" }, { "appearance": "dark", "value": "background-dark.png" }]);
        }
        back["hidden-specializations"] = json!(hidden);
        groups.push(json!({
            "layers": [back],
            "shadow": { "kind": "none", "opacity": 0.5 },
            "translucency": { "enabled": false, "value": 0.5 },
        }));
    }
    let manifest = json!({
        "fill-specializations": [
            { "value": apple_fill(&style.tile.fill) },
            { "appearance": "dark", "value": apple_fill(&style.dark_for(&icon.name).0) },
        ],
        "groups": groups,
        "supported-platforms": { "squares": "shared" },
    });
    to.save("AppIcon.icon/icon.json", serde_json::to_string_pretty(&manifest)?.as_bytes())
}

/// A list of PNG files, each with a four-letter name for its size.
fn icns(icon: &Icon, style: &Style) -> Result<Vec<u8>> {
    let mut body = Vec::new();
    for (kind, size) in [
        (b"icp4", 16),
        (b"ic11", 32),
        (b"icp5", 32),
        (b"ic12", 64),
        (b"ic07", 128),
        (b"ic13", 256),
        (b"ic08", 256),
        (b"ic14", 512),
        (b"ic09", 512),
        (b"ic10", 1024),
    ] {
        let png = icon.render(style, Scene::FULL, size)?.encode_png()?;
        body.extend_from_slice(kind);
        body.extend_from_slice(&(png.len() as u32 + 8).to_be_bytes());
        body.extend_from_slice(&png);
    }
    let mut out = b"icns".to_vec();
    out.extend_from_slice(&(body.len() as u32 + 8).to_be_bytes());
    out.append(&mut body);
    Ok(out)
}

// Windows

/// Small sizes as plain pixels, because some programs cannot read PNG there. 256 as PNG.
fn ico(icon: &Icon, style: &Style, sizes: &[u32]) -> Result<Vec<u8>> {
    let pictures = sizes
        .iter()
        .map(|&size| {
            let picture = icon.render(style, ROUND, size)?;
            Ok(if size >= 256 { picture.encode_png()? } else { bitmap(&picture) })
        })
        .collect::<Result<Vec<_>>>()?;
    let mut out = vec![0, 0, 1, 0];
    out.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut start = 6 + 16 * sizes.len();
    for (&size, picture) in sizes.iter().zip(&pictures) {
        // 0 stands for 256.
        out.extend_from_slice(&[size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        out.extend_from_slice(&(picture.len() as u32).to_le_bytes());
        out.extend_from_slice(&(start as u32).to_le_bytes());
        start += picture.len();
    }
    out.extend(pictures.into_iter().flatten());
    Ok(out)
}

fn bitmap(picture: &Pixmap) -> Vec<u8> {
    let size = picture.width();
    let mut out = Vec::new();
    // The height counts the picture and its mask.
    for v in [40, size, size * 2] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(&[1, 0, 32, 0]);
    out.extend_from_slice(&[0; 24]);
    let rows = || (0..size).rev();
    for y in rows() {
        for x in 0..size {
            let c = picture.pixel(x, y).map_or(ColorU8::from_rgba(0, 0, 0, 0), |p| p.demultiply());
            out.extend_from_slice(&[c.blue(), c.green(), c.red(), c.alpha()]);
        }
    }
    let row_bytes = size.div_ceil(32) as usize * 4;
    for y in rows() {
        let mut row = vec![0u8; row_bytes];
        for x in 0..size {
            if picture.pixel(x, y).is_none_or(|p| p.alpha() == 0) {
                row[x as usize / 8] |= 0x80 >> (x % 8);
            }
        }
        out.extend(row);
    }
    out
}

// Android

const ADAPTIVE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@mipmap/ic_launcher_background" />
    <foreground android:drawable="@mipmap/ic_launcher_foreground" />
    <monochrome android:drawable="@mipmap/ic_launcher_monochrome" />
</adaptive-icon>
"#;

fn android(icon: &Icon, style: &Style, to: &mut Folder) -> Result<()> {
    let back = Scene { frame: Frame::Adaptive, ..Scene::TILE };
    let front = Scene { frame: Frame::Adaptive, fill: false, behind: false, ..Scene::FULL };
    let bare = Scene { theme: Theme::Dark, shadow: false, ..front };
    // How much of the layer the canvas covers. Beyond it the backdrop has nothing drawn.
    let covered = 1.0 / (style.tile.size * 1.5);
    for (density, unit) in [("mdpi", 1.0), ("hdpi", 1.5), ("xhdpi", 2.0), ("xxhdpi", 3.0), ("xxxhdpi", 4.0)] {
        let size = |dp: f32| (dp * unit) as u32;
        let folder = format!("res/mipmap-{density}");
        to.png(&format!("{folder}/ic_launcher.png"), &icon.render(style, ROUND, size(48.0))?)?;
        to.png(&format!("{folder}/ic_launcher_background.png"), &stretch(&icon.render(style, back, size(108.0))?, covered))?;
        to.png(&format!("{folder}/ic_launcher_foreground.png"), &icon.render(style, front, size(108.0))?)?;
        to.png(&format!("{folder}/ic_launcher_monochrome.png"), &sheet::stencil(&icon.render(style, bare, size(108.0))?))?;
    }
    to.save("res/mipmap-anydpi-v26/ic_launcher.xml", ADAPTIVE.as_bytes())?;
    to.png("play-store-512.png", &icon.render(style, SQUARE, 512)?)
}

/// Repeats the outermost pixels of the covered middle up to the edge.
fn stretch(picture: &Pixmap, covered: f32) -> Pixmap {
    let n = picture.width();
    let free = ((1.0 - covered).max(0.0) / 2.0 * n as f32).ceil() as u32;
    let source = picture.pixels().to_vec();
    let mut out = picture.clone();
    let inside = |v: u32| if free == 0 { v } else { v.clamp(free + 1, n - free - 2) };
    for (i, p) in out.pixels_mut().iter_mut().enumerate() {
        let (x, y) = (i as u32 % n, i as u32 / n);
        *p = source[(inside(y) * n + inside(x)) as usize];
    }
    out
}
