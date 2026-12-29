//! Better IconKit helps an agent draw icons. It never draws one itself, and it never uses the network.

mod check;
mod color;
mod export;
mod icon;
mod kit;
mod learn;
mod sheet;
mod style;

use anyhow::{Context, Result, bail};
use check::{Finding, Level, Measures};
use clap::{Parser, Subcommand, ValueEnum};
use color::Color;
use export::Target;
use icon::{Icon, Scene};
use kit::{FOLDER, Kit};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use style::{Kind, Style};

#[derive(Parser)]
#[command(version, about = "Helps coding agents draw icons that look good. The agent draws, this program shows and checks.")]
struct Cli {
    /// Folder with style.json. Found by itself when the icon or this folder is in one
    #[arg(long, global = true, value_name = "FOLDER")]
    kit: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Start a new style
    Init {
        /// Where to put it
        #[arg(default_value = FOLDER)]
        folder: PathBuf,
        /// How icons in this style work
        #[arg(long)]
        kind: Kind,
        /// Background: one colour, or two for top and bottom, such as "#3d4046,#16171a"
        #[arg(long, value_delimiter = ',', required_unless_present = "from")]
        tile: Vec<Color>,
        /// The one colour that catches the eye, written the same way
        #[arg(long, value_delimiter = ',', required_unless_present = "from")]
        accent: Vec<Color>,
        /// Take the background and the accent from a PNG of an existing icon
        #[arg(long, value_name = "PNG", conflicts_with_all = ["tile", "accent"])]
        from: Option<PathBuf>,
        /// Name of the style
        #[arg(long, default_value = "my-style")]
        name: String,
    },
    /// Show the rules of the style and an empty drawing to start from
    Show,
    /// Put sketches on one picture to look at
    Preview {
        /// SVG files. Without any, all sketches
        icons: Vec<PathBuf>,
        /// Where to save the picture
        #[arg(long, value_name = "PNG")]
        out: Option<PathBuf>,
    },
    /// List what is wrong
    Check {
        /// SVG files. Without any, all sketches
        icons: Vec<PathBuf>,
        /// Print JSON with all the numbers
        #[arg(long)]
        json: bool,
    },
    /// Save a sketch the user picked as a finished icon
    Approve {
        sketch: PathBuf,
        /// Name of the finished icon
        #[arg(long = "as", value_name = "NAME")]
        name: String,
        /// Replace the icon with that name
        #[arg(long)]
        replace: bool,
    },
    /// Save one finished picture
    Render {
        icon: PathBuf,
        /// A .png or .svg file
        #[arg(long)]
        out: PathBuf,
        /// Width of a PNG in pixels
        #[arg(long, default_value_t = 1024, value_parser = clap::value_parser!(u32).range(8..=4096))]
        size: u32,
        #[arg(long, value_enum, default_value_t = Look::Default)]
        theme: Look,
    },
    /// Save all the files an app or a website needs
    Export {
        icon: PathBuf,
        /// Folder for the files
        #[arg(long, value_name = "FOLDER")]
        out: PathBuf,
        /// Which files, such as "apple,web". Without it, all of them
        #[arg(long = "for", value_enum, value_delimiter = ',')]
        targets: Vec<Target>,
    },
}

const EVERYWHERE: [Target; 5] = [Target::Apple, Target::Mac, Target::Windows, Target::Web, Target::Android];

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Look {
    Default,
    Dark,
    Tinted,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("Error: {e:#}");
            ExitCode::from(2)
        }
    }
}

/// Returns false when an icon has faults.
fn run(cli: Cli) -> Result<bool> {
    let kit = cli.kit.as_deref();
    match cli.command {
        Command::Init { folder, kind, tile, accent, from, name } => {
            if tile.len() > 2 || accent.len() > 2 {
                bail!("Give one or two colours");
            }
            if folder.to_string_lossy().starts_with('#') {
                bail!("\"{}\" looks like a colour. Join two colours with a comma: --tile \"#top,#bottom\"", folder.display());
            }
            let style = match from {
                Some(png) => learn::from_png(&png, &name, kind)?,
                None => Style::start(&name, kind, &tile, &accent),
            };
            Kit::create(&folder, &style)?;
            println!("Made {}. Change anything in it by hand.\n", shown(&folder.join("style.json")));
            show(&Kit { root: folder, style })
        }
        Command::Show => show(&Kit::find(kit, None)?),
        Command::Preview { icons, out } => preview(&Kit::gather(kit, &icons)?, out),
        Command::Check { icons, json } => {
            let groups = Kit::gather(kit, &icons)?;
            report(&groups.iter().map(|(kit, icons)| (kit, icons.iter().collect())).collect::<Vec<_>>(), json)
        }
        Command::Approve { sketch, name, replace } => {
            let kit = Kit::find(kit, Some(&sketch))?;
            let mut icon = kit.load(&sketch)?;
            icon.name.clone_from(&name);
            if !report(&[(&kit, vec![&icon])], false)? {
                bail!("Fix the faults first");
            }
            println!("Saved {}", shown(&kit.approve(&sketch, &name, replace)?));
            Ok(true)
        }
        Command::Render { icon, out, size, theme } => {
            let kit = Kit::find(kit, Some(&icon))?;
            let icon = kit.load(&icon)?;
            render(&kit.style, &icon, &out, size, theme)
        }
        Command::Export { icon, out, targets } => {
            let kit = Kit::find(kit, Some(&icon))?;
            let icon = kit.load(&icon)?;
            if !report(&[(&kit, vec![&icon])], false)? {
                bail!("Fix the faults first");
            }
            let targets = if targets.is_empty() { EVERYWHERE.to_vec() } else { targets };
            for (folder, count) in export::export(&icon, &kit.style, &targets, &out)? {
                println!("Saved {count} {} in {}", if count == 1 { "file" } else { "files" }, shown(&folder));
            }
            if targets.contains(&Target::Web) {
                println!("\nFor the <head> of the page:\n{}", export::HEAD);
            }
            if targets.contains(&Target::Apple) {
                println!(
                    "\nFor Xcode 26 or newer: put AppIcon.icon next to the app's code and write AppIcon as the app icon in the target settings."
                );
            }
            Ok(true)
        }
    }
}

/// A path with the same slashes on every system.
fn shown(path: &Path) -> String {
    let text = path.display().to_string();
    if cfg!(windows) { text.replace('\\', "/") } else { text }
}

fn save(picture: &resvg::tiny_skia::Pixmap, out: &Path) -> Result<()> {
    if !out.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
        bail!("{} must end with .png", out.display());
    }
    picture.save_png(out).with_context(|| format!("Cannot write {}", out.display()))
}

fn render(style: &Style, icon: &Icon, out: &Path, size: u32, theme: Look) -> Result<bool> {
    let scene = if theme == Look::Dark { Scene::DARK } else { Scene::FULL };
    if out.extension().is_some_and(|e| e.eq_ignore_ascii_case("svg")) {
        if theme == Look::Tinted {
            bail!("The tinted theme can only be saved as PNG");
        }
        if !icon.can_render() {
            bail!("Fix the faults first. See them with: better-iconkit check");
        }
        std::fs::write(out, icon.svg(style, scene)).with_context(|| format!("Cannot write {}", out.display()))?;
    } else {
        save(&if theme == Look::Tinted { sheet::tinted(icon, style, size)? } else { icon.render(style, scene, size)? }, out)?;
    }
    println!("Saved {}", shown(out));
    Ok(true)
}

fn show(kit: &Kit) -> Result<bool> {
    let s = &kit.style;
    let c = s.canvas;
    let edge = c * (1.0 - s.tile.size) / 2.0;
    let free = edge + c * s.tile.size * 0.1;
    println!("Style: {} ({})", s.name, if s.kind == Kind::Object { "object" } else { "sign" });
    println!("Look: {}", s.look);
    println!("Light on the tile: glow {}, rim {}. Change it in style.json, from 0 to 1.", s.tile.glow, s.tile.rim);
    println!(
        "Drawing area: {c} x {c}. The tile goes from {edge:.0} to {:.0}. Keep the drawing between {free:.0} and {:.0}.",
        c - edge,
        c - free
    );
    println!("\nThe program adds the tile and the light on it, so do not draw those. A shadow is only where you ask for it.\n\nPaints");
    for (name, colors) in &s.colors {
        let text: Vec<_> = colors.iter().map(Color::to_string).collect();
        println!("  var(--{name})  {}", text.join(" to "));
    }
    if s.colors.get("main").is_some_and(|c| c[0].lab().l < 0.5) && s.colors.contains_key("ink") {
        println!("  The background is light, so main is dark and ink is light. Add your own colour for paper and other pale things.");
    }
    println!("  Add -fade for a paint that fades out downwards, -flat for its first colour without a gradient.");
    println!("  Need another colour? Add a name to \"colors\" in {}, then use var(--that-name).", shown(&kit.root.join("style.json")));
    println!("  Your own colours, gradients, patterns and filters are fine too. In a family, prefer the paints above.");
    if s.shadow.is_some() {
        println!("  filter=\"var(--shadow)\" lifts a shape off the one behind it.");
    }
    println!("  filter=\"var(--bevel)\" makes a shape look thick: light on its upper edge, shade on the lower one.");
    println!("  filter=\"var(--inset)\" makes it look cut into what is below.");
    println!("  <g id=\"backdrop\"> directly inside <svg> holds what covers the background, such as a cloth or a board.");
    println!("  clip-path=\"var(--tile)\" lets a shape run off the edge.");
    if s.kind == Kind::Sign && s.gap > 0.0 {
        println!("  Where one shape covers another, cut a gap of {} with a mask.", s.gap);
    }
    println!(
        "\nEmpty drawing\n<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {c} {c}\">\n  <title>The one thing it shows</title>\n  <path d=\"…\" fill=\"var(--main)\"/>\n</svg>\n"
    );
    println!("Sketches go to {}", shown(&kit.root.join("sketches")));
    let approved = kit.approved()?;
    if !approved.is_empty() {
        let names: Vec<_> = approved.iter().map(|i| i.title.as_ref().map_or(i.name.clone(), |t| format!("{} ({t})", i.name))).collect();
        println!("Approved icons: {}", names.join(", "));
        let drawable: Vec<_> = approved.into_iter().filter(Icon::can_render).collect();
        let out = kit.root.join("approved.png");
        save(&sheet::overview(&drawable.iter().map(|i| (i, s)).collect::<Vec<_>>())?, &out)?;
        println!("Look at them in {}", shown(&out));
    }
    Ok(true)
}

fn preview(groups: &[(Kit, Vec<Icon>)], out: Option<PathBuf>) -> Result<bool> {
    let picked = |fine: bool| -> Vec<(&Kit, Vec<&Icon>)> {
        groups.iter().map(|(kit, icons)| (kit, icons.iter().filter(|i| i.can_render() == fine).collect())).collect()
    };
    let bad = picked(false);
    let clean = bad.iter().all(|(_, icons)| icons.is_empty());
    if !clean {
        report(&bad, false)?;
    }
    let good: Vec<sheet::Item> = picked(true).into_iter().flat_map(|(kit, icons)| icons.into_iter().map(|i| (i, &kit.style))).collect();
    if good.is_empty() {
        return Ok(false);
    }
    let first = &groups[0].0;
    let out = out.unwrap_or_else(|| first.root.join("preview.png"));
    if good.len() > 4 {
        save(&sheet::overview(&good)?, &out)?;
        println!("Look at {}", shown(&out));
        return Ok(clean);
    }
    // Icons from one folder are compared with what is approved there.
    let mut approved = if groups.len() == 1 { first.approved()? } else { Vec::new() };
    approved.retain(|a| a.can_render() && !good.iter().any(|(g, _)| g.name == a.name));
    approved.truncate(20);
    save(&sheet::detailed(&good, &approved.iter().map(|a| (a, &first.style)).collect::<Vec<_>>())?, &out)?;
    println!("Look at {}", shown(&out));
    let shapes = good.iter().map(|(icon, style)| check::measure(icon, style)).collect::<Result<Vec<_>>>()?;
    for (i, a) in shapes.iter().enumerate() {
        for (j, b) in shapes.iter().enumerate().skip(i + 1) {
            if check::alike(a, b) {
                println!(
                    "{} and {} look almost the same. If these are choices for the user, draw a different idea.",
                    sheet::letter(i),
                    sheet::letter(j)
                );
            }
        }
    }
    Ok(clean)
}

#[derive(serde::Serialize)]
struct Entry {
    icon: String,
    findings: Vec<Finding>,
    measures: Option<Measures>,
}

fn report(groups: &[(&Kit, Vec<&Icon>)], json: bool) -> Result<bool> {
    let mut entries = Vec::new();
    for (kit, icons) in groups {
        let approved = kit.approved_measures()?;
        for icon in icons {
            let (findings, measures) = check::check(icon, &kit.style, &approved)?;
            entries.push(Entry { icon: icon.name.clone(), findings, measures });
        }
    }
    let clean = !entries.iter().flat_map(|e| &e.findings).any(|f| f.level == Level::Fault);
    if json {
        println!("{}", serde_json::to_string_pretty(&entries)?);
        return Ok(clean);
    }
    for entry in &entries {
        let count = |level| entry.findings.iter().filter(|f| f.level == level).count();
        println!(
            "{}: {}",
            entry.icon,
            match (count(Level::Fault), count(Level::Warning)) {
                (0, 0) => "no technical faults. Now judge the look yourself".to_string(),
                (f, w) => format!("{f} to fix, {w} to think about"),
            }
        );
        for f in &entry.findings {
            println!("  {}  {}\n         {}", if f.level == Level::Fault { "FIX  " } else { "THINK" }, f.message, f.fix);
        }
    }
    Ok(clean)
}
