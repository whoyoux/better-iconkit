//! One drawing: reading it safely, putting it on the tile, and turning it into pixels.

use crate::check::{Finding, fault};
use crate::color::Color;
use crate::style::{Roles, Style};
use anyhow::{Context, Result, anyhow};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg;
use roxmltree::{Document, Node};
use std::collections::{BTreeSet, HashSet};
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// macOS-like tile outline on a canvas of 1024, 824 wide.
const TILE: &str = "M924 512L924 640.6C924 722.2 924 763 910.1 806.9C892.7 854.9 854.9 892.7 806.9 910.1C763 924 722.2 924 640.6 924L383.4 924C301.8 924 261 924 217.1 910.1C169.1 892.7 131.3 854.9 113.9 806.9C100 763 100 722.2 100 640.6L100 383.4C100 301.8 100 261 113.9 217.1C131.3 169.1 169.1 131.3 217.1 113.9C261 100 301.8 100 383.4 100L640.6 100C722.2 100 763 100 806.9 113.9C854.9 131.3 892.7 169.1 910.1 217.1C924 261 924 301.8 924 383.4Z";
const TILE_WIDTH: f32 = 824.0;

const ELEMENTS: [&str; 18] = [
    "svg",
    "g",
    "defs",
    "title",
    "desc",
    "path",
    "rect",
    "circle",
    "ellipse",
    "line",
    "polyline",
    "polygon",
    "clipPath",
    "mask",
    "use",
    "linearGradient",
    "radialGradient",
    "stop",
];
const COLOR_ATTRIBUTES: [&str; 3] = ["fill", "stroke", "stop-color"];
const NEUTRAL: [&str; 7] = ["none", "#fff", "#ffffff", "white", "#000", "#000000", "black"];

pub struct Icon {
    pub name: String,
    pub title: Option<String>,
    /// Paints the drawing uses, without -fade and -flat.
    pub paints: BTreeSet<String>,
    /// Everything inside the `<svg>` element.
    body: String,
    /// Things that must be fixed before the drawing can be trusted.
    pub faults: Vec<Finding>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Default,
    Dark,
}

/// What to draw.
#[derive(Clone, Copy)]
pub struct Scene {
    pub theme: Theme,
    pub tile: bool,
    pub drawing: bool,
    pub shadow: bool,
}

impl Scene {
    pub const FULL: Scene = Scene { theme: Theme::Default, tile: true, drawing: true, shadow: true };
    pub const DARK: Scene = Scene { theme: Theme::Dark, ..Scene::FULL };
    pub const TILE: Scene = Scene { drawing: false, ..Scene::FULL };
    pub const DRAWING: Scene = Scene { tile: false, shadow: false, ..Scene::FULL };
}

impl Icon {
    pub fn load(path: &Path, style: &Style) -> Result<Icon> {
        let name = path.file_stem().and_then(|s| s.to_str()).context("The file name is not valid text")?;
        let size = std::fs::metadata(path).with_context(|| format!("Cannot read {}", path.display()))?.len();
        if size > 1_000_000 {
            return Err(anyhow!("{} is over 1 MB. An icon drawing is a few kilobytes", path.display()));
        }
        let text = std::fs::read_to_string(path).with_context(|| format!("Cannot read {}", path.display()))?;
        Ok(Icon::parse(name, &text, style))
    }

    pub fn parse(name: &str, text: &str, style: &Style) -> Icon {
        let mut icon = Icon { name: name.into(), title: None, paints: BTreeSet::new(), body: String::new(), faults: Vec::new() };
        // Document types are refused by default, so entities cannot blow up or read files.
        let doc = match Document::parse(text) {
            Ok(doc) => doc,
            Err(e) => {
                icon.faults.push(fault("broken-svg", format!("The file is not valid SVG: {e}"), "Fix the markup."));
                return icon;
            }
        };
        let root = doc.root_element();
        if root.tag_name().name() != "svg" || root.tag_name().namespace() != Some("http://www.w3.org/2000/svg") {
            icon.faults.push(fault(
                "broken-svg",
                "The file does not start with an <svg> element",
                "Start with <svg xmlns=\"http://www.w3.org/2000/svg\" …>.",
            ));
            return icon;
        }
        let expected = format!("0 0 {0} {0}", style.canvas);
        if root.attribute("viewBox").map(|v| v.split_whitespace().collect::<Vec<_>>().join(" ")) != Some(expected.clone()) {
            icon.faults.push(fault("wrong-canvas", "The drawing area does not match the style", format!("Use viewBox=\"{expected}\".")));
        }
        icon.title = root
            .children()
            .find(|n| n.has_tag_name(("http://www.w3.org/2000/svg", "title")))
            .and_then(|n| n.text())
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty());
        inspect(&doc, style, &style.roles_for(name), &mut icon.faults);
        if let (Some(first), Some(last)) = (root.first_child(), root.last_child()) {
            icon.body = text[first.range().start..last.range().end].to_string();
            icon.paints = icon
                .body
                .split("var(--")
                .skip(1)
                .filter_map(|t| t.split(')').next())
                .map(|n| n.trim().trim_end_matches("-fade").trim_end_matches("-flat").to_string())
                .collect();
        }
        icon
    }

    /// The finished icon as one SVG document that needs nothing else.
    pub fn svg(&self, style: &Style, scene: Scene) -> String {
        let (tile, roles) = match scene.theme {
            Theme::Default => (style.tile.fill.clone(), style.roles_for(&self.name)),
            Theme::Dark => style.dark_for(&self.name),
        };
        let c = style.canvas;
        let mut out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" viewBox=\"0 0 {c} {c}\"><defs>"
        );
        let scale = c * style.tile.size / TILE_WIDTH;
        let shift = c / 2.0 - 512.0 * scale;
        let outline = format!("<path d=\"{TILE}\" transform=\"translate({shift} {shift}) scale({scale})\"");
        let _ = write!(out, "<clipPath id=\"kit.tile\">{outline}/></clipPath>");
        gradient(&mut out, "kit.tile-fill", &tile, [1.0, 1.0]);
        for (name, colors) in &roles {
            gradient(&mut out, &format!("kit-{name}"), colors, [1.0, 1.0]);
            gradient(&mut out, &format!("kit-{name}-fade"), colors, [0.5, 0.04]);
        }
        if let Some(s) = style.shadow {
            let _ = write!(
                out,
                "<filter id=\"kit.shadow\" filterUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" width=\"{c}\" height=\"{c}\"><feDropShadow dx=\"0\" dy=\"{}\" stdDeviation=\"{}\" flood-color=\"#000\" flood-opacity=\"{}\"/></filter>",
                s.y, s.blur, s.opacity
            );
        }
        out.push_str("</defs>");
        if scene.tile {
            let _ = write!(out, "{outline} fill=\"{}\"/>", paint("kit.tile-fill", &tile));
            if style.tile.glow > 0.0 && scene.theme == Theme::Default {
                let _ = write!(
                    out,
                    "<radialGradient id=\"kit.glow\" cx=\"0.42\" cy=\"0.05\" r=\"0.85\"><stop offset=\"0\" stop-color=\"#fff\" stop-opacity=\"{}\"/><stop offset=\"1\" stop-color=\"#fff\" stop-opacity=\"0\"/></radialGradient>{outline} fill=\"url(#kit.glow)\"/>",
                    style.tile.glow
                );
            }
        }
        if scene.drawing {
            let shadow = scene.shadow && style.shadow.is_some();
            let _ = replace_vars(&self.body, |name| Ok(resolve(name, &roles, shadow).unwrap_or_else(|| "none".into())))
                .map(|body| out.push_str(&body));
        }
        if scene.tile && style.tile.rim > 0.0 {
            // Light on the top edge, half of the line hidden by the clip.
            let _ = write!(
                out,
                "<linearGradient id=\"kit.rim\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"#fff\" stop-opacity=\"{}\"/><stop offset=\"1\" stop-color=\"#fff\" stop-opacity=\"0\"/></linearGradient><g clip-path=\"url(#kit.tile)\">{outline} fill=\"none\" stroke=\"url(#kit.rim)\" stroke-width=\"10\"/></g>",
                style.tile.rim
            );
        }
        out.push_str("</svg>\n");
        out
    }

    pub fn render(&self, style: &Style, scene: Scene, width: u32) -> Result<Pixmap> {
        if !self.can_render() {
            return Err(anyhow!("{} has faults that must be fixed before it can be drawn", self.name));
        }
        render_svg(&self.svg(style, scene), width).with_context(|| format!("Cannot draw {}", self.name))
    }

    pub fn can_render(&self) -> bool {
        !self.faults.iter().any(|f| matches!(f.code, "broken-svg" | "unsafe"))
    }
}

/// Renders an SVG that this program put together. Nothing outside the text is ever read.
pub fn render_svg(svg: &str, width: u32) -> Result<Pixmap> {
    let resolvers = usvg::Resolvers {
        image_href: usvg::ImageHrefResolver { resolve_data: Box::new(|_, _, _, _| None), resolve_string: Box::new(|_, _, _| None) },
        font: &*crate::sheet::FONT,
    };
    let options = usvg::Options { font_family: "Inter".into(), max_depth: 100, ..Default::default() };
    let tree = usvg::Tree::from_str(svg, &options, &resolvers)?;
    let scale = width as f32 / tree.size().width();
    let height = (tree.size().height() * scale).round() as u32;
    let mut pixels = Pixmap::new(width, height).context("The picture is too large")?;
    resvg::render(&tree, Transform::from_scale(scale, scale), &mut pixels.as_mut());
    Ok(pixels)
}

fn gradient(out: &mut String, id: &str, colors: &[Color], opacity: [f32; 2]) {
    let (top, bottom) = (colors[0], colors[colors.len() - 1]);
    let _ = write!(
        out,
        "<linearGradient id=\"{id}\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"{top}\" stop-opacity=\"{}\"/><stop offset=\"1\" stop-color=\"{bottom}\" stop-opacity=\"{}\"/></linearGradient>",
        opacity[0], opacity[1]
    );
}

fn paint(id: &str, colors: &[Color]) -> String {
    if colors.len() == 1 { colors[0].to_string() } else { format!("url(#{id})") }
}

/// The value behind `var(--name)`, or nothing if the style has no such name.
fn resolve(name: &str, roles: &Roles, shadow: bool) -> Option<String> {
    match name {
        "shadow" => return Some(if shadow { "url(#kit.shadow)" } else { "none" }.into()),
        "tile" => return Some("url(#kit.tile)".into()),
        _ => {}
    }
    if let Some(role) = name.strip_suffix("-fade") {
        return roles.contains_key(role).then(|| format!("url(#kit-{name})"));
    }
    if let Some(role) = name.strip_suffix("-flat") {
        return roles.get(role).map(|c| c[0].to_string());
    }
    roles.get(name).map(|c| paint(&format!("kit-{name}"), c))
}

fn replace_vars(text: &str, mut value: impl FnMut(&str) -> Result<String>) -> Result<String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("var(--") {
        let after = &rest[start + 6..];
        let end = after.find(')').context("var(-- is never closed")?;
        out.push_str(&rest[..start]);
        out.push_str(&value(after[..end].trim())?);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// `var(--name)` or `url(#name)` and nothing else around it.
fn reference<'a>(value: &'a str, open: &str) -> Option<&'a str> {
    value.trim().strip_prefix(open)?.strip_suffix(')')
}

fn inspect(doc: &Document, style: &Style, roles: &Roles, faults: &mut Vec<Finding>) {
    let ids: HashSet<&str> = doc.descendants().filter_map(|n| n.attribute("id")).collect();
    let names = || {
        let mut all: Vec<_> = roles.keys().map(|k| format!("var(--{k})")).collect();
        all.push("var(--shadow)".into());
        all.push("var(--tile)".into());
        all.join(", ")
    };
    let mut seen = HashSet::new();
    let mut report = |f: Finding| {
        if seen.insert(f.message.clone()) {
            faults.push(f);
        }
    };
    for node in doc.descendants().filter(Node::is_element) {
        let tag = node.tag_name().name();
        if !ELEMENTS.contains(&tag) {
            let fix = match tag {
                "text" | "tspan" => "Draw the letter as a path, or better, drop it.",
                "filter" => "Use filter=\"var(--shadow)\". Other effects do not belong to the style.",
                "style" => "Write colours as attributes, such as fill=\"var(--main)\".",
                "image" => "Draw it as shapes.",
                _ => "Remove it.",
            };
            report(fault("unsafe", format!("<{tag}> is not allowed"), fix));
            continue;
        }
        if node.parent_element().is_some() && tag == "svg" {
            report(fault("unsafe", "<svg> inside another <svg> is not allowed", "Use <g>."));
        }
        for attribute in node.attributes() {
            let (key, value) = (attribute.name(), attribute.value().trim());
            if key.starts_with("on") {
                report(fault("unsafe", format!("The {key} attribute can run a script"), "Remove it."));
            } else if key == "href" && !value.starts_with('#') {
                report(fault("unsafe", format!("A link to something outside the file: {}", short(value)), "Draw everything in this file."));
            } else if key == "style" || key == "class" {
                report(fault(
                    "unsafe",
                    format!("The {key} attribute hides colours from the check"),
                    "Write each property as an attribute.",
                ));
            } else if key == "id" && (value.starts_with("kit-") || value.starts_with("kit.")) {
                report(fault("reserved-name", format!("The id \"{}\" is taken", short(value)), "Pick one that does not start with kit."));
            } else if tag == "svg" && !matches!(key, "viewBox" | "width" | "height" | "version") {
                report(fault("lost-attribute", format!("{key} on <svg> would be lost"), "Move it to a <g> inside."));
            }
            if value.contains("url(") && reference(value, "url(#").is_none_or(|id| !ids.contains(id)) {
                report(fault(
                    "unsafe",
                    format!("{key}=\"{}\" points to nothing in this file", short(value)),
                    "Point to an id in this file.",
                ));
            }
            if value.contains("var(") {
                let name = reference(value, "var(--");
                let fits = match name {
                    Some("shadow") => key == "filter",
                    Some("tile") => key == "clip-path",
                    Some(name) => {
                        COLOR_ATTRIBUTES.contains(&key)
                            && resolve(name, roles, true).is_some()
                            && (key != "stop-color" || name.ends_with("-flat"))
                    }
                    None => false,
                };
                if !fits {
                    report(fault(
                        "unknown-name",
                        format!("{key}=\"{}\" is not in the style", short(value)),
                        format!(
                            "The style has {}. Add -fade for a fading colour or -flat for one without a gradient (needed in stop-color).",
                            names()
                        ),
                    ));
                }
            } else if COLOR_ATTRIBUTES.contains(&key)
                && !value.starts_with("url(")
                && !NEUTRAL.contains(&value.to_ascii_lowercase().as_str())
            {
                report(fault(
                    "own-colour",
                    format!("{key}=\"{}\" is not a colour of the style", short(value)),
                    format!("Use {}. Black and white are allowed for light and shade.", names()),
                ));
            } else if key == "filter" && value != "none" {
                report(fault(
                    "own-effect",
                    format!("filter=\"{}\" is not part of the style", short(value)),
                    "Use filter=\"var(--shadow)\" or no filter.",
                ));
            }
        }
        if let Some(name) = vanishing_line(node, roles) {
            report(fault(
                "vanishing-line",
                format!("A straight line with the gradient var(--{name}) is not drawn at all"),
                format!("Use var(--{name}-flat), or draw the line as a <rect> with round corners."),
            ));
        }
    }
    let _ = style;
}

fn short(value: &str) -> String {
    if value.chars().count() > 40 { value.chars().take(40).chain(['…']).collect() } else { value.into() }
}

/// SVG gradients follow the box around a shape, and a perfectly straight line has no box.
fn vanishing_line<'a>(node: Node<'a, '_>, roles: &Roles) -> Option<&'a str> {
    let points: Vec<(f64, f64)> = match node.tag_name().name() {
        "line" => {
            let at = |key| node.attribute(key).and_then(|v: &str| v.trim().parse().ok()).unwrap_or(0.0);
            vec![(at("x1"), at("y1")), (at("x2"), at("y2"))]
        }
        "path" => svgtypes::SimplifyingPathParser::from(node.attribute("d")?)
            .map_while(Result::ok)
            .flat_map(|s| match s {
                svgtypes::SimplePathSegment::MoveTo { x, y } | svgtypes::SimplePathSegment::LineTo { x, y } => vec![(x, y)],
                svgtypes::SimplePathSegment::CurveTo { x1, y1, x2, y2, x, y } => vec![(x1, y1), (x2, y2), (x, y)],
                svgtypes::SimplePathSegment::Quadratic { x1, y1, x, y } => vec![(x1, y1), (x, y)],
                svgtypes::SimplePathSegment::ClosePath => vec![],
            })
            .collect(),
        _ => return None,
    };
    let (x, y) = *points.first()?;
    if !points.iter().all(|p| (p.0 - x).abs() < 0.01) && !points.iter().all(|p| (p.1 - y).abs() < 0.01) {
        return None;
    }
    let stroke = node.ancestors().find_map(|n| n.attribute("stroke"))?;
    let name = reference(stroke, "var(--")?;
    let base = name.strip_suffix("-fade").unwrap_or(name);
    (name.ends_with("-fade") || roles.get(base)?.len() == 2).then_some(name)
}

/// Icon files in a folder, in order of their names.
pub fn svg_files(folder: &Path) -> Vec<PathBuf> {
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg")))
        .collect();
    files.sort();
    files
}
