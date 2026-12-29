//! Runs the real program, the way an agent does.
#![allow(clippy::disallowed_types)]

use resvg::tiny_skia::Pixmap;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Run {
    code: i32,
    text: String,
}

fn kit(args: &[&str]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_better-iconkit")).args(args).output().unwrap();
    Run {
        code: out.status.code().unwrap(),
        text: format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)),
    }
}

/// An empty folder with a fresh style in it.
fn fresh(name: &str, kind: &str, tile: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    let made = kit(&["init", folder.to_str().unwrap(), "--kind", kind, "--tile", tile, "--accent", "#ff9f0a"]);
    assert_eq!(made.code, 0, "{}", made.text);
    folder
}

fn sketch(folder: &Path, name: &str, inside: &str) -> String {
    let path = folder.join("sketches").join(format!("{name}.svg"));
    std::fs::write(&path, format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1024 1024\">{inside}</svg>")).unwrap();
    path.to_str().unwrap().to_string()
}

const BOX: &str = "<title>Box</title><rect x=\"300\" y=\"300\" width=\"424\" height=\"424\" rx=\"60\" fill=\"var(--main)\"/>";

#[test]
fn example_icons_look_like_the_approved_picture() {
    let approved = Pixmap::load_png("assets/graphite.png").unwrap();
    for (i, name) in ["better-tabs", "better-stats", "better-files", "awake", "snapped"].into_iter().enumerate() {
        let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("example-{name}.png"));
        let run = kit(&["render", &format!("examples/graphite/icons/{name}.svg"), "--size", "256", "--out", out.to_str().unwrap()]);
        assert_eq!(run.code, 0, "{}", run.text);
        let now = Pixmap::load_png(&out).unwrap();
        let mut different = 0;
        for y in 0..256 {
            for x in 0..256 {
                let (a, b) = (approved.pixel(i as u32 * 256 + x, y).unwrap(), now.pixel(x, y).unwrap());
                let far = [(a.red(), b.red()), (a.green(), b.green()), (a.blue(), b.blue()), (a.alpha(), b.alpha())]
                    .iter()
                    .any(|(p, q)| p.abs_diff(*q) > 12);
                different += i32::from(far);
            }
        }
        assert!(different < 60, "{name}: {different} pixels changed");
    }
}

#[test]
fn approved_icons_pass_the_check() {
    let run = kit(&["check", "--kit", "examples/graphite"]);
    assert_eq!(run.code, 0, "{}", run.text);
    assert_eq!(run.text.matches("no technical faults").count(), 5, "{}", run.text);
}

#[test]
fn bad_drawings_are_caught() {
    let folder = fresh("bad", "object", "#3d4046");
    let cases = [
        ("script", "<script>alert(1)</script>", "unsafe", 1),
        ("handler", "<rect width=\"9\" height=\"9\" onload=\"x()\"/>", "unsafe", 1),
        ("file", "<image href=\"file:///etc/passwd\"/>", "unsafe", 1),
        ("web", "<use href=\"https://example.com/a.svg#b\"/>", "unsafe", 1),
        ("words", "<text x=\"9\" y=\"9\">Hi</text>", "unsafe", 1),
        ("css", "<rect width=\"9\" height=\"9\" style=\"fill:red\"/>", "unsafe", 1),
        ("dangling", "<rect width=\"9\" height=\"9\" fill=\"url(#gone)\"/>", "unsafe", 1),
        ("broken", "<rect", "broken-svg", 1),
        ("colour", "<rect x=\"300\" y=\"300\" width=\"400\" height=\"400\" fill=\"nice blue\"/>", "unknown-colour", 1),
        ("effect", "<rect x=\"300\" y=\"300\" width=\"400\" height=\"400\" filter=\"blur(9px)\"/>", "unknown-effect", 1),
        ("picture", "<filter id=\"f\"><feImage href=\"#a\"/></filter>", "unsafe", 1),
        ("deep", "<g><g id=\"backdrop\"/></g>", "lost-backdrop", 1),
        ("name", "<rect x=\"300\" y=\"300\" width=\"400\" height=\"400\" fill=\"var(--gold)\"/>", "unknown-name", 1),
        ("line", "<path d=\"M200 500H800\" stroke=\"var(--main)\" stroke-width=\"90\"/>", "vanishing-line", 1),
        ("empty", "<title>Nothing</title>", "empty", 1),
        ("outside", "<rect x=\"20\" y=\"300\" width=\"700\" height=\"400\" fill=\"var(--main)\"/>", "cut-off", 1),
        ("dull", "<rect x=\"300\" y=\"300\" width=\"400\" height=\"400\" fill=\"var(--ink)\"/>", "low-contrast", 1),
        ("sparkle", "<title>Magic sparkle</title><circle cx=\"512\" cy=\"512\" r=\"200\" fill=\"var(--main)\"/>", "cliche", 0),
        ("tiny", "<title>Dot</title><circle cx=\"512\" cy=\"512\" r=\"60\" fill=\"var(--main)\"/>", "too-small", 0),
        ("aside", "<title>Dot</title><circle cx=\"400\" cy=\"512\" r=\"170\" fill=\"var(--main)\"/>", "off-centre", 0),
        ("untitled", "<circle cx=\"512\" cy=\"512\" r=\"200\" fill=\"var(--main)\"/>", "no-idea", 0),
    ];
    for (name, inside, code, exit) in cases {
        let run = kit(&["check", &sketch(&folder, name, inside), "--json"]);
        assert!(run.text.contains(&format!("\"code\": \"{code}\"")), "{name} should report {code}: {}", run.text);
        assert_eq!(run.code, exit, "{name}: {}", run.text);
    }
}

#[test]
fn the_tile_light_is_only_in_the_normal_theme() {
    let folder = fresh("glow", "object", "#12b886");
    let path = sketch(&folder, "dot", "<title>Dot</title><circle cx=\"512\" cy=\"512\" r=\"250\" fill=\"var(--main)\"/>");
    for (theme, lit) in [("default", true), ("dark", false)] {
        let out = folder.join(format!("{theme}.svg"));
        let run = kit(&["render", &path, "--theme", theme, "--out", out.to_str().unwrap()]);
        assert_eq!(run.code, 0, "{}", run.text);
        let svg = std::fs::read_to_string(&out).unwrap();
        assert_eq!(svg.contains("kit.glow"), lit, "{theme}");
    }
}

#[test]
fn icons_from_two_folders_keep_their_own_styles() {
    let (one, two) = (fresh("two-a", "object", "#3b82f6"), fresh("two-b", "object", "#12b886"));
    let style = std::fs::read_to_string(two.join("style.json")).unwrap();
    std::fs::write(two.join("style.json"), style.replace("\"ink\"", "\"mane\": [\"#332200\"], \"ink\"")).unwrap();
    let a = sketch(&one, "a", BOX);
    let b = sketch(&two, "b", &BOX.replace("--main", "--mane"));
    let run = kit(&["check", &a, &b]);
    assert_eq!(run.text.matches("no technical faults").count(), 2, "{}", run.text);
    let out = one.join("both.png");
    let run = kit(&["preview", &a, &b, "--out", out.to_str().unwrap()]);
    assert_eq!(run.code, 0, "{}", run.text);
    let picture = Pixmap::load_png(&out).unwrap();
    let has = |r, g, b| picture.pixels().iter().any(|p| (p.red(), p.green(), p.blue()) == (r, g, b));
    assert!(has(0x33, 0x22, 0x00), "the second icon lost its own colour");
}

#[test]
fn a_drawing_may_bring_its_own_colours_effects_and_backdrop() {
    let folder = fresh("own", "object", "#3d4046");
    let inside = r##"<title>Plate on a cloth</title>
        <defs><radialGradient id="p"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#c8d4e0"/></radialGradient>
        <filter id="f" filterUnits="userSpaceOnUse" x="0" y="0" width="1024" height="1024"><feDropShadow dy="9" stdDeviation="12" flood-color="#401000"/></filter></defs>
        <g id="backdrop"><rect width="1024" height="1024" fill="#aa2211"/></g>
        <g filter="url(#f)"><circle cx="512" cy="512" r="280" fill="url(#p)" filter="var(--bevel)"/></g>
        <circle cx="512" cy="512" r="170" fill="#e0e8f0" filter="var(--inset)"/>"##;
    let path = sketch(&folder, "plate", inside);
    let run = kit(&["check", &path]);
    assert!(run.text.contains("no technical faults"), "{}", run.text);
    let color_at = |theme: &str, x: u32, y: u32| {
        let out = folder.join(format!("{theme}.png"));
        let run = kit(&["render", &path, "--theme", theme, "--size", "256", "--out", out.to_str().unwrap()]);
        assert_eq!(run.code, 0, "{}", run.text);
        let p = Pixmap::load_png(&out).unwrap().pixel(x, y).unwrap();
        (p.red(), p.green(), p.blue(), p.alpha())
    };
    let cloth = color_at("default", 40, 200);
    assert!(cloth.0 > 150 && cloth.2 < 60, "the backdrop is missing: {cloth:?}");
    assert_eq!(color_at("default", 4, 4).3, 0, "the backdrop leaves the tile");
    assert!(color_at("dark", 40, 200).0 < 90, "the backdrop stays bright in the dark theme");
    assert!(color_at("default", 128, 128).0 > 200);
}

#[test]
fn a_new_colour_is_noticed_only_in_a_family() {
    let folder = fresh("family-colour", "object", "#3d4046");
    let green = sketch(&folder, "green", &BOX.replace("var(--main)", "#22cc66"));
    assert!(!kit(&["check", &green]).text.contains("#22cc66"));
    let first = sketch(&folder, "first", BOX);
    assert_eq!(kit(&["approve", &first, "--as", "first"]).code, 0);
    assert!(kit(&["check", &green]).text.contains("#22cc66"));
}

#[test]
fn an_icon_is_not_compared_with_itself() {
    let folder = fresh("alone", "object", "#3d4046");
    let green = sketch(&folder, "green", &BOX.replace("var(--main)", "#22cc66"));
    assert_eq!(kit(&["approve", &green, "--as", "green"]).code, 0);
    assert!(!kit(&["check", folder.join("icons/green.svg").to_str().unwrap()]).text.contains("#22cc66"));
}

#[test]
fn equally_bright_colours_and_full_backgrounds_are_fine() {
    let folder = fresh("bright", "object", "#1fb5c4");
    let coral = sketch(&folder, "coral", &BOX.replace("var(--main)", "#f0705a"));
    assert!(!kit(&["check", &coral]).text.contains("stands out"));
    let keys = sketch(&folder, "keys", "<title>Keys</title><g id=\"backdrop\"><rect width=\"1024\" height=\"1024\" fill=\"#fff\"/></g>");
    let run = kit(&["check", &keys]);
    assert_eq!(run.code, 0, "{}", run.text);
}

#[test]
fn effects_are_not_cut_off_in_moved_groups() {
    let folder = fresh("moved", "object", "#3d4046");
    // The square is at -600 in its own group and in the middle of the tile on the picture.
    let square = |effect: &str| {
        format!(
            "<title>Square</title><filter id=\"own\" filterUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" width=\"1024\" height=\"1024\"><feDropShadow dy=\"9\" stdDeviation=\"9\"/></filter>
             <g transform=\"translate(1000 1000)\"><g filter=\"{effect}\"><rect x=\"-600\" y=\"-600\" width=\"230\" height=\"230\" fill=\"#fff\"/></g></g>"
        )
    };
    for (name, effect) in [("own", "url(#own)"), ("shadow", "var(--shadow)"), ("bevel", "var(--bevel)"), ("inset", "var(--inset)")] {
        let path = sketch(&folder, name, &square(effect));
        let out = folder.join(format!("{name}.png"));
        let run = kit(&["render", &path, "--size", "256", "--out", out.to_str().unwrap()]);
        assert_eq!(run.code, 0, "{}", run.text);
        assert!(Pixmap::load_png(&out).unwrap().pixel(128, 128).unwrap().red() > 200, "{name} cut the square off");
    }
}

fn exported(icon: &str, name: &str) -> PathBuf {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("export-{name}"));
    let _ = std::fs::remove_dir_all(&out);
    let run = kit(&["export", icon, "--out", out.to_str().unwrap()]);
    assert_eq!(run.code, 0, "{}", run.text);
    out
}

fn corner(path: PathBuf) -> u8 {
    Pixmap::load_png(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())).pixel(0, 0).unwrap().alpha()
}

#[test]
fn the_apple_file_names_exactly_the_pictures_it_has() {
    for (icon, name) in [("examples/graphite/icons/better-tabs.svg", "tabs"), ("examples/stars/icons/stars.svg", "stars")] {
        let folder = exported(icon, name).join("apple/AppIcon.icon");
        let text = std::fs::read_to_string(folder.join("icon.json")).unwrap();
        let mut named: Vec<_> = text.split('"').filter(|t| t.ends_with(".png")).map(String::from).collect();
        let mut there: Vec<_> =
            std::fs::read_dir(folder.join("Assets")).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        named.sort();
        there.sort();
        assert_eq!(named, there);
        assert!(text.matches("\"layers\"").count() <= 4, "Apple allows four groups");
        for file in &there {
            let p = Pixmap::load_png(folder.join("Assets").join(file)).unwrap();
            assert_eq!((p.width(), p.height()), (1024, 1024), "{file}");
        }
    }
}

#[test]
fn a_small_backdrop_leaves_the_dark_tile_alone() {
    let folder = fresh("small-backdrop", "object", "#f08a00");
    let ground = "<g id=\"backdrop\"><rect x=\"400\" y=\"800\" width=\"224\" height=\"30\" fill=\"#fff\"/></g>";
    let [plain, with] = [("plain", String::new()), ("with", ground.to_string())].map(|(name, ground)| {
        let out = folder.join(format!("{name}.png"));
        let run = kit(&[
            "render",
            &sketch(&folder, name, &format!("{BOX}{ground}")),
            "--theme",
            "dark",
            "--size",
            "256",
            "--out",
            out.to_str().unwrap(),
        ]);
        assert_eq!(run.code, 0, "{}", run.text);
        Pixmap::load_png(&out).unwrap()
    });
    assert_eq!(plain.pixel(50, 128), with.pixel(50, 128));
    let line = with.pixel(128, 204).unwrap();
    assert!((60..130).contains(&line.red()), "The backdrop itself must get darker, it is {}", line.red());
}

#[test]
fn layers_stay_different_without_colour() {
    let assets = exported("examples/graphite/icons/better-tabs.svg", "without-colour").join("apple/AppIcon.icon/Assets");
    let [behind, front] = ["layer-1-mono.png", "layer-2-mono.png"].map(|file| {
        let picture = Pixmap::load_png(assets.join(file)).unwrap();
        picture.pixels().iter().filter(|p| p.alpha() == 255).map(|p| p.red()).max().unwrap()
    });
    assert!(front > 240 && behind < 200, "The window behind is {behind}, the one in front {front}");
}

#[test]
fn exported_files_are_whole() {
    let out = exported("examples/stars/icons/stars.svg", "whole");
    let bytes = std::fs::read(out.join("mac/stars.icns")).unwrap();
    assert_eq!(&bytes[..4], b"icns");
    assert_eq!(u32::from_be_bytes(bytes[4..8].try_into().unwrap()) as usize, bytes.len());

    let bytes = std::fs::read(out.join("windows/stars.ico")).unwrap();
    let number = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let count = usize::from(bytes[4]);
    let last = 6 + 16 * (count - 1);
    assert_eq!((count, number(last + 8) + number(last + 12)), (8, bytes.len()));

    // Systems that cut the corners themselves need them filled.
    assert_eq!(corner(out.join("web/apple-touch-icon.png")), 255);
    assert_eq!(corner(out.join("web/icon-maskable-512.png")), 255);
    assert_eq!(corner(out.join("web/icon-512.png")), 0);
    assert_eq!(corner(out.join("android/res/mipmap-xxxhdpi/ic_launcher_background.png")), 255);
    assert_eq!(corner(out.join("android/res/mipmap-xxxhdpi/ic_launcher_foreground.png")), 0);
    assert_eq!(Pixmap::load_png(out.join("android/res/mipmap-xxxhdpi/ic_launcher_monochrome.png")).unwrap().width(), 432);
    assert!(std::fs::read_to_string(out.join("web/favicon.svg")).unwrap().contains("viewBox=\"99"));
}

#[test]
fn only_the_wanted_files_are_exported() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("export-some");
    let _ = std::fs::remove_dir_all(&out);
    let run = kit(&["export", "examples/bus/icons/bus.svg", "--for", "windows,web", "--out", out.to_str().unwrap()]);
    assert_eq!(run.code, 0, "{}", run.text);
    let mut folders: Vec<_> = std::fs::read_dir(&out).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
    folders.sort();
    assert_eq!(folders, ["web", "windows"]);
}

#[test]
fn entities_are_refused() {
    let folder = fresh("entities", "sign", "#ffffff");
    let path = folder.join("sketches/bomb.svg");
    std::fs::write(&path, "<!DOCTYPE svg [<!ENTITY a \"aaaa\"><!ENTITY b \"&a;&a;\">]><svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1024 1024\"><title>&b;</title></svg>").unwrap();
    let run = kit(&["check", path.to_str().unwrap(), "--json"]);
    assert_eq!(run.code, 1);
    assert!(run.text.contains("broken-svg"), "{}", run.text);
}

#[test]
fn preview_draws_a_sheet_and_notices_repeated_ideas() {
    for (kind, tile) in [("object", "#0a7d5a"), ("object", "#f4f5f7"), ("sign", "#ffffff"), ("sign", "#e0222c,#a80f1c")] {
        let folder = fresh(&format!("preview-{kind}-{}", &tile[1..4]), kind, tile);
        sketch(&folder, "a", BOX);
        sketch(&folder, "b", &BOX.replace("424", "430"));
        let run = kit(&["preview", "--kit", folder.to_str().unwrap()]);
        assert_eq!(run.code, 0, "{}", run.text);
        assert!(run.text.contains("look almost the same"), "{}", run.text);
        assert!(Pixmap::load_png(folder.join("preview.png")).unwrap().width() > 500);
        let check = kit(&["check", "--kit", folder.to_str().unwrap()]);
        assert_eq!(check.code, 0, "{kind} on {tile}: {}", check.text);
    }
}

#[test]
fn approve_keeps_what_is_already_there() {
    let folder = fresh("approve", "object", "#3d4046");
    let good = sketch(&folder, "box-a", BOX);
    let bad = sketch(&folder, "box-b", "<rect width=\"9\" height=\"9\" fill=\"red\"/>");
    assert_eq!(kit(&["approve", &bad, "--as", "box"]).code, 2);
    assert_eq!(kit(&["approve", &good, "--as", "../box"]).code, 2);
    assert_eq!(kit(&["approve", &good, "--as", "box"]).code, 0);
    assert_eq!(kit(&["approve", &good, "--as", "box"]).code, 2, "must not replace without being told");
    assert_eq!(kit(&["approve", &good, "--as", "box", "--replace"]).code, 0);
    let show = kit(&["show", "--kit", folder.to_str().unwrap()]);
    assert!(show.text.contains("box (Box)"), "{}", show.text);
    let again = kit(&["init", folder.to_str().unwrap(), "--kind", "sign", "--tile", "#fff", "--accent", "#f00"]);
    assert_eq!(again.code, 2, "must not replace a style");
}

#[test]
fn a_style_can_start_from_a_picture() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("from");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let png = folder.join("tabs.png");
    kit(&["render", "examples/graphite/icons/better-tabs.svg", "--size", "512", "--out", png.to_str().unwrap()]);
    let run = kit(&["init", folder.join("kit").to_str().unwrap(), "--kind", "object", "--from", png.to_str().unwrap()]);
    assert_eq!(run.code, 0, "{}", run.text);
    let style = std::fs::read_to_string(folder.join("kit/style.json")).unwrap();
    assert!(style.contains("\"size\": 0.80"), "{style}");
}

#[test]
fn a_second_colour_is_not_taken_for_a_folder() {
    let run = kit(&["init", "--kind", "object", "--tile", "#8a4a24", "#5a2c14", "--accent", "#ffd166"]);
    assert_eq!(run.code, 2);
    assert!(run.text.contains("comma"), "{}", run.text);
    assert!(!Path::new("#5a2c14").exists());
}

#[test]
fn any_colour_name_works_next_to_the_built_in_parts() {
    let folder = fresh("names", "object", "#0f5b4a");
    let file = folder.join("style.json");
    let own = "\"colors\": {\n    \"rim\": [\"#ff0000\", \"#aa0000\"],\n    \"tile-fill\": [\"#ff0000\", \"#aa0000\"],";
    let style = std::fs::read_to_string(&file).unwrap().replace("\"colors\": {", own);
    std::fs::write(&file, style).unwrap();
    let icon = sketch(&folder, "box", BOX);
    let out = folder.join("box.svg");
    assert_eq!(kit(&["render", &icon, "--out", out.to_str().unwrap()]).code, 0);
    let svg = std::fs::read_to_string(&out).unwrap();
    let mut ids: Vec<_> = svg.split(" id=\"").skip(1).map(|t| t.split('"').next().unwrap()).collect();
    let all = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all, "an id is used twice: {svg}");
}

#[test]
fn one_bad_sketch_does_not_hide_the_others() {
    let folder = fresh("mixed", "object", "#0f5b4a");
    sketch(&folder, "good", BOX);
    sketch(&folder, "colour", "<title>Box</title><rect x=\"300\" y=\"300\" width=\"400\" height=\"400\" fill=\"#123456\"/>");
    sketch(&folder, "unsafe", "<image href=\"a.png\"/>");
    let run = kit(&["preview", "--kit", folder.to_str().unwrap()]);
    assert!(run.text.contains("<image> is not allowed"), "{}", run.text);
    assert!(folder.join("preview.png").exists());
}
