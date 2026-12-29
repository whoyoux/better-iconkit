//! Colours as `#rrggbb` text, and the OKLab maths used to compare and derive them.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Color(pub u8, pub u8, pub u8);

impl FromStr for Color {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let hex = text.trim().strip_prefix('#').unwrap_or("");
        let long = match hex.len() {
            3 => hex.chars().flat_map(|c| [c, c]).collect(),
            _ => hex.to_string(),
        };
        if long.len() != 6 || !long.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("\"{text}\" is not a colour like #1a2b3c"));
        }
        let part = |i: usize| u8::from_str_radix(&long[i..i + 2], 16).unwrap_or(0);
        Ok(Color(part(0), part(2), part(4)))
    }
}

impl TryFrom<String> for Color {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        text.parse()
    }
}

impl From<Color> for String {
    fn from(color: Color) -> String {
        color.to_string()
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

fn to_linear(channel: u8) -> f32 {
    let v = f32::from(channel) / 255.0;
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn from_linear(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let v = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (v * 255.0).round() as u8
}

/// A colour in OKLab, where equal distances look about equally different.
#[derive(Clone, Copy, Debug)]
pub struct Lab {
    pub l: f32,
    pub a: f32,
    pub b: f32,
}

impl Lab {
    pub fn distance(self, other: Lab) -> f32 {
        ((self.l - other.l).powi(2) + (self.a - other.a).powi(2) + (self.b - other.b).powi(2)).sqrt()
    }

    pub fn chroma(self) -> f32 {
        self.a.hypot(self.b)
    }

    pub fn color(self) -> Color {
        let l = (self.l + 0.396_337_78 * self.a + 0.215_803_76 * self.b).powi(3);
        let m = (self.l - 0.105_561_346 * self.a - 0.063_854_17 * self.b).powi(3);
        let s = (self.l - 0.089_484_18 * self.a - 1.291_485_5 * self.b).powi(3);
        Color(
            from_linear(4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s),
            from_linear(-1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s),
            from_linear(-0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s),
        )
    }
}

impl Color {
    pub fn lab(self) -> Lab {
        let (r, g, b) = (to_linear(self.0), to_linear(self.1), to_linear(self.2));
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        Lab {
            l: 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            a: 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            b: 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
        }
    }

    /// The same colour, lighter (positive) or darker (negative).
    pub fn lighter(self, by: f32) -> Color {
        let lab = self.lab();
        Lab { l: (lab.l + by).clamp(0.0, 1.0), ..lab }.color()
    }

    pub fn mix(self, other: Color, share: f32) -> Color {
        let (x, y) = (self.lab(), other.lab());
        let at = |p: f32, q: f32| p + (q - p) * share;
        Lab { l: at(x.l, y.l), a: at(x.a, y.a), b: at(x.b, y.b) }.color()
    }

    /// Contrast from 1 (the same) to 21 (black on white).
    pub fn contrast(self, other: Color) -> f32 {
        let light = |c: Color| 0.2126 * to_linear(c.0) + 0.7152 * to_linear(c.1) + 0.0722 * to_linear(c.2);
        let (a, b) = (light(self), light(other));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_writes_colours() {
        assert_eq!("#fa0".parse::<Color>().unwrap(), Color(255, 170, 0));
        assert_eq!(Color(1, 171, 255).to_string(), "#01abff");
        assert!("red\"/>".parse::<Color>().is_err());
    }

    #[test]
    fn lab_round_trip_keeps_the_colour() {
        for c in [Color(0, 0, 0), Color(255, 255, 255), Color(242, 133, 0), Color(20, 184, 166)] {
            let d = c.lab().color();
            assert!(c.0.abs_diff(d.0) <= 1 && c.1.abs_diff(d.1) <= 1 && c.2.abs_diff(d.2) <= 1, "{c} became {d}");
        }
    }
}
