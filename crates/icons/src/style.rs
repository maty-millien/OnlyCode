use std::{ffi::OsStr, io, path::Path};

use crate::{
    manifest::{self, Manifest, Rule},
    rules::Rules,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Color {
    Inherited,
    Tint(u32),
    Original,
}

pub struct Style {
    pub icon: String,
    pub open: Option<String>,
    pub color: Color,
}

impl Style {
    pub fn new(rule: &Rule, manifest: &Manifest) -> io::Result<Self> {
        Ok(Self {
            icon: rule.icon.clone(),
            open: rule.open.clone(),
            color: load_color(rule, manifest)?,
        })
    }

    pub fn icons(&self) -> impl Iterator<Item = &String> {
        [&self.icon].into_iter().chain(&self.open)
    }
}

pub struct StyleRules {
    pub styles: Vec<Style>,
    rules: Rules,
}

impl StyleRules {
    pub fn new(rules: &[Rule], manifest: &Manifest) -> io::Result<Self> {
        let styles = rules.iter().map(|rule| Style::new(rule, manifest));
        Ok(Self {
            styles: styles.collect::<io::Result<_>>()?,
            rules: Rules::new(rules),
        })
    }

    pub fn find(&self, path: &Path) -> Option<&Style> {
        let parent = lowercase(path.parent().and_then(Path::file_name));
        let index = self.rules.find(&parent, &lowercase(path.file_name()))?;
        Some(&self.styles[index])
    }
}

fn lowercase(name: Option<&OsStr>) -> String {
    name.unwrap_or_default().to_string_lossy().to_lowercase()
}

fn load_color(rule: &Rule, manifest: &Manifest) -> io::Result<Color> {
    match &rule.color {
        Some(color) => manifest::parse_color(color, &manifest.colors).map(Color::Tint),
        None if manifest.full_color => Ok(Color::Original),
        None => Ok(Color::Inherited),
    }
}
