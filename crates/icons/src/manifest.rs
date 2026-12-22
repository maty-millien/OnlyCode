use std::{collections::HashMap, io};

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    #[serde(default)]
    pub full_color: bool,
    pub default: Rule,
    pub default_folder: Option<Rule>,
    #[serde(default)]
    pub colors: HashMap<String, String>,
    #[serde(default)]
    pub files: Vec<Rule>,
    #[serde(default)]
    pub folders: Vec<Rule>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub icon: String,
    pub open: Option<String>,
    pub color: Option<String>,
    #[serde(default)]
    pub names: Vec<String>,
    #[serde(default)]
    pub prefixes: Vec<String>,
    #[serde(default)]
    pub suffixes: Vec<String>,
}

impl Manifest {
    pub fn parse(json: &[u8]) -> io::Result<Self> {
        Ok(serde_json::from_slice(json)?)
    }
}

pub fn parse_color(color: &str, colors: &HashMap<String, String>) -> io::Result<u32> {
    let value = colors.get(color).map_or(color, String::as_str);
    value
        .strip_prefix('#')
        .filter(|hex| hex.len() == 6)
        .and_then(|hex| u32::from_str_radix(hex, 16).ok())
        .ok_or_else(|| io::Error::other(format!("Unknown icon color {color}")))
}
