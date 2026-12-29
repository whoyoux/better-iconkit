//! The folder on disk: `style.json`, `icons/` with approved icons and `sketches/` with the rest.

use crate::check::{Measures, measure};
use crate::icon::{Icon, svg_files};
use crate::style::Style;
use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};

pub const FOLDER: &str = "icon-kit";

pub struct Kit {
    pub root: PathBuf,
    pub style: Style,
}

impl Kit {
    /// Uses the folder it is given, else the one an icon is in, else the one here.
    pub fn find(given: Option<&Path>, icon: Option<&Path>) -> Result<Kit> {
        let here = std::env::current_dir()?;
        let has_style = |p: &Path| p.join("style.json").is_file();
        let root = if let Some(given) = given {
            given.to_path_buf()
        } else {
            let near_icon = icon
                .and_then(|i| std::path::absolute(i).ok())
                .and_then(|i| i.ancestors().skip(1).take(3).find(|p| has_style(p)).map(Path::to_path_buf));
            near_icon
                .or_else(|| [here.clone(), here.join(FOLDER)].into_iter().find(|p| has_style(p)))
                .with_context(|| format!("There is no style yet. Make one with: better-iconkit init --kind object --tile \"#…\" --accent \"#…\" (creates {FOLDER}/)"))?
        };
        let style = Style::load(&root.join("style.json"))?;
        Ok(Kit { root, style })
    }

    pub fn create(root: &Path, style: &Style) -> Result<()> {
        let file = root.join("style.json");
        if file.exists() {
            bail!("{} already exists. Edit it, or pick another folder", file.display());
        }
        for folder in ["icons", "sketches"] {
            std::fs::create_dir_all(root.join(folder)).with_context(|| format!("Cannot create {}", root.display()))?;
        }
        std::fs::write(&file, style.to_json()?).with_context(|| format!("Cannot write {}", file.display()))
    }

    pub fn load(&self, path: &Path) -> Result<Icon> {
        Icon::load(path, &self.style)
    }

    pub fn approved(&self) -> Result<Vec<Icon>> {
        svg_files(&self.root.join("icons")).iter().map(|p| self.load(p)).collect()
    }

    pub fn approved_measures(&self) -> Result<Vec<(String, Measures)>> {
        self.approved()?.into_iter().filter(Icon::can_render).map(|i| Ok((i.name.clone(), measure(&i, &self.style)?))).collect()
    }

    /// Paths as given, or every sketch (or approved icon) when none are given.
    pub fn pick(&self, paths: &[PathBuf]) -> Result<Vec<Icon>> {
        if !paths.is_empty() {
            return paths.iter().map(|p| self.load(p)).collect();
        }
        for folder in ["sketches", "icons"] {
            let files = svg_files(&self.root.join(folder));
            if !files.is_empty() {
                return files.iter().map(|p| self.load(p)).collect();
            }
        }
        bail!("There are no icons in {} yet. Save a sketch in its sketches folder", self.root.display())
    }

    /// Moves a sketch the user picked to the approved icons.
    pub fn approve(&self, sketch: &Path, name: &str, replace: bool) -> Result<PathBuf> {
        if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
            bail!("\"{name}\" cannot be a file name. Use letters, digits and dashes");
        }
        let target = self.root.join("icons").join(format!("{name}.svg"));
        if target.exists() && !replace {
            bail!("{} already exists. Use --replace if the user wants the new one", target.display());
        }
        std::fs::create_dir_all(self.root.join("icons"))?;
        std::fs::copy(sketch, &target).with_context(|| format!("Cannot copy {}", sketch.display()))?;
        Ok(target)
    }
}
