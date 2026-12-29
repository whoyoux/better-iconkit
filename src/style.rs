//! `style.json`: everything icons in one style share.

use crate::color::Color;
use anyhow::{Context, Result, bail};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub type Roles = BTreeMap<String, Vec<Color>>;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A familiar thing made special by material, light and detail
    Object,
    /// Flat and simple, with an unusual shape that belongs to this app only
    Sign,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Style {
    pub name: String,
    pub kind: Kind,
    /// Direction for the agent, in plain words.
    #[serde(default)]
    pub look: String,
    /// The drawing area is a square of this size.
    #[serde(default = "canvas")]
    pub canvas: f32,
    pub tile: Tile,
    /// One colour is flat. Two make a gradient from top to bottom.
    pub colors: Roles,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadow: Option<Shadow>,
    /// Space to leave where one layer covers another.
    #[serde(default)]
    pub gap: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dark: Option<Dark>,
    /// Other colours for one icon: `{"icon-name": {"accent": ["#ff0000"]}}`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub overrides: BTreeMap<String, Roles>,
}

fn canvas() -> f32 {
    1024.0
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tile {
    /// Share of the canvas, up to 1.
    pub size: f32,
    pub fill: Vec<Color>,
    /// Strength of the light on the top edge, from 0 to 1.
    #[serde(default)]
    pub rim: f32,
    /// Strength of the soft light falling on the tile from above, from 0 to 1.
    #[serde(default)]
    pub glow: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shadow {
    pub y: f32,
    pub blur: f32,
    pub opacity: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dark {
    pub tile: Vec<Color>,
    #[serde(default)]
    pub colors: Roles,
}

/// Names with a meaning of their own in `var(--name)`.
const RESERVED: [&str; 4] = ["shadow", "tile", "bevel", "inset"];

impl Style {
    pub fn load(path: &Path) -> Result<Style> {
        let text = std::fs::read_to_string(path).with_context(|| format!("Cannot read {}", path.display()))?;
        let style: Style = serde_json::from_str(&text).with_context(|| format!("{} has a mistake", path.display()))?;
        style.validate().with_context(|| format!("{} has a mistake", path.display()))?;
        Ok(style)
    }

    pub fn to_json(&self) -> Result<String> {
        let text = serde_json::to_string_pretty(self)?;
        // Keep colour pairs on one line, so the file is easy to edit by hand.
        let mut out = String::new();
        let mut in_list = false;
        for line in text.lines() {
            let item = line.trim();
            in_list = in_list && !item.starts_with(']') || line.ends_with('[');
            if line.ends_with('[') {
                out.push_str(line);
            } else if in_list {
                out.push_str(item);
                if item.ends_with(',') {
                    out.push(' ');
                }
            } else {
                out.push_str(if item.starts_with(']') { item } else { line });
                out.push('\n');
            }
        }
        Ok(out)
    }

    fn validate(&self) -> Result<()> {
        let pair = |what: &str, colors: &[Color]| {
            if colors.is_empty() || colors.len() > 2 { bail!("{what} needs one or two colours") } else { Ok(()) }
        };
        let share = |what: &str, v: f32| if (0.0..=1.0).contains(&v) { Ok(()) } else { bail!("{what} must be from 0 to 1") };
        let roles = |roles: &Roles| -> Result<()> {
            for (name, colors) in roles {
                let plain = !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
                if !plain || RESERVED.contains(&name.as_str()) || name.ends_with("-fade") || name.ends_with("-flat") {
                    bail!("\"{name}\" cannot be a colour name");
                }
                pair(name, colors)?;
            }
            Ok(())
        };
        if !(16.0..=4096.0).contains(&self.canvas) {
            bail!("canvas must be from 16 to 4096");
        }
        share("tile.size", self.tile.size)?;
        share("tile.rim", self.tile.rim)?;
        share("tile.glow", self.tile.glow)?;
        if self.tile.size < 0.3 {
            bail!("tile.size must be at least 0.3");
        }
        pair("tile.fill", &self.tile.fill)?;
        roles(&self.colors)?;
        for own in self.overrides.values() {
            roles(own)?;
        }
        if let Some(dark) = &self.dark {
            pair("dark.tile", &dark.tile)?;
            roles(&dark.colors)?;
        }
        if let Some(s) = self.shadow {
            share("shadow.opacity", s.opacity)?;
            if !s.y.is_finite() || !(0.0..=self.canvas).contains(&s.blur) {
                bail!("shadow.y or shadow.blur is out of range");
            }
        }
        Ok(())
    }

    /// A complete style from the two choices that set an app apart.
    pub fn start(name: &str, kind: Kind, tile: &[Color], accent: &[Color]) -> Style {
        let first = tile[0];
        let light_tile = first.lab().l > 0.8;
        let (white, black) = (Color(255, 255, 255), Color(0x1d, 0x1f, 0x24));
        let spread = |c: &[Color], up: f32, down: f32| match (kind, c) {
            (Kind::Object, [one]) => vec![one.lighter(up), one.lighter(-down)],
            _ => c.to_vec(),
        };
        let fill = spread(tile, if light_tile { 0.02 } else { 0.05 }, if light_tile { 0.05 } else { 0.1 });
        // Something behind the main shape: between the tile and the main colour.
        let behind = first.mix(if light_tile { black } else { white }, if light_tile { 0.3 } else { 0.5 });
        let mut colors = Roles::new();
        match kind {
            Kind::Object if light_tile => {
                colors.insert("main".into(), vec![Color(0x3c, 0x40, 0x49), black]);
                colors.insert("back".into(), vec![behind.lighter(0.03), behind.lighter(-0.06)]);
                colors.insert("ink".into(), vec![white]);
            }
            Kind::Object => {
                colors.insert("main".into(), vec![white, Color(0xdd, 0xe1, 0xe7)]);
                colors.insert("back".into(), vec![behind.lighter(0.05), behind.lighter(-0.12)]);
                colors.insert("ink".into(), vec![Color(0x2b, 0x2d, 0x32), Color(0x1b, 0x1c, 0x1f)]);
            }
            Kind::Sign => {
                let main = if first.contrast(white) >= 2.5 { white } else { Color(0x0c, 0x0d, 0x10) };
                colors.insert("main".into(), vec![main]);
            }
        }
        colors.insert("accent".into(), spread(accent, 0.05, 0.06));
        // The same light looks stronger on a dark tile.
        let glow = match (kind, light_tile) {
            (Kind::Object, false) => {
                if first.lab().l < 0.5 {
                    0.12
                } else {
                    0.2
                }
            }
            _ => 0.0,
        };
        let look = match kind {
            Kind::Object => "One familiar thing with light, thickness and a few true details. Light comes from above, slightly left.",
            Kind::Sign => "One flat sign with an unusual shape that would not fit another app. No shadows, no small details.",
        };
        Style {
            name: name.into(),
            kind,
            look: look.into(),
            canvas: canvas(),
            tile: Tile { size: 0.805, fill, rim: if kind == Kind::Object && !light_tile { 0.22 } else { 0.0 }, glow },
            colors,
            shadow: (kind == Kind::Object).then_some(Shadow { y: 14.0, blur: 16.0, opacity: if light_tile { 0.25 } else { 0.45 } }),
            gap: 30.0,
            dark: None,
            overrides: BTreeMap::new(),
        }
    }

    /// Colours of one icon, with its own ones in place of the shared ones.
    pub fn roles_for(&self, icon: &str) -> Roles {
        let mut roles = self.colors.clone();
        if let Some(own) = self.overrides.get(icon) {
            roles.extend(own.clone());
        }
        roles
    }

    /// Tile and colours for the dark theme: the ones in the file, or a sensible guess.
    pub fn dark_for(&self, icon: &str) -> (Vec<Color>, Roles) {
        let mut roles = self.roles_for(icon);
        if let Some(dark) = &self.dark {
            roles.extend(dark.colors.clone());
            return (dark.tile.clone(), roles);
        }
        let top = self.tile.fill[0].lab();
        if top.l > 0.8 {
            // A light tile turns dark, so dark shapes have to turn light.
            for color in roles.values_mut().flatten() {
                let lab = color.lab();
                if lab.l < 0.45 && lab.chroma() < 0.06 {
                    let mirrored = (1.25 - lab.l).min(0.98);
                    *color = color.lighter(mirrored - lab.l);
                }
            }
            return (vec![Color(0x2c, 0x2c, 0x30), Color(0x12, 0x12, 0x14)], roles);
        }
        // A tile with a colour keeps it, but as dark as the night. A dark grey one is fine as it is.
        let night = if top.chroma() > 0.06 || top.l > 0.45 { (0.3 / top.l).min(1.0) } else { 1.0 };
        (self.tile.fill.iter().map(|c| c.mix(Color(0, 0, 0), 1.0 - night)).collect(), roles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn color(text: &str) -> Color {
        text.parse().unwrap()
    }

    #[test]
    fn a_new_style_survives_saving() {
        for kind in [Kind::Object, Kind::Sign] {
            for tile in ["#3d4046", "#ffffff", "#0a7d5a"] {
                let style = Style::start("test", kind, &[color(tile)], &[color("#ff9f0a")]);
                style.validate().unwrap();
                let again: Style = serde_json::from_str(&style.to_json().unwrap()).unwrap();
                assert_eq!(again.colors, style.colors);
            }
        }
    }

    #[test]
    fn the_dark_guess_is_dark_and_keeps_the_hue() {
        for (tile, colorful) in [("#2f6bff", true), ("#3a37a8", true), ("#0a7d5a", true), ("#ffffff", false), ("#ffc21a", false)] {
            let style = Style::start("test", Kind::Object, &[color(tile)], &[color("#ff9f0a")]);
            let (light, dark) = (style.tile.fill[0].lab(), style.dark_for("any").0[0].lab());
            assert!(dark.l < 0.32, "{tile} stays light: {dark:?}");
            let turned = (light.b.atan2(light.a) - dark.b.atan2(dark.a)).abs();
            assert!(!colorful || turned < 0.15, "{tile} changes its hue: {light:?} {dark:?}");
        }
        let graphite = Style::start("test", Kind::Object, &[color("#3d4046"), color("#17181b")], &[color("#ff9f0a")]);
        assert_eq!(graphite.dark_for("any").0, graphite.tile.fill);
    }

    #[test]
    fn rejects_names_that_would_break_the_svg() {
        let mut style = Style::start("test", Kind::Sign, &[color("#fff")], &[color("#f00")]);
        style.colors.insert("a\"/><script>".into(), vec![color("#fff")]);
        assert!(style.validate().is_err());
    }
}
