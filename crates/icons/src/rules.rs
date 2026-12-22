use std::collections::HashMap;

use crate::manifest::Rule;

const SUFFIX_STARTS: [char; 3] = ['.', '-', '_'];

pub struct Rules {
    names: HashMap<String, usize>,
    prefixes: HashMap<String, usize>,
    suffixes: HashMap<String, usize>,
}

impl Rules {
    pub fn new(rules: &[Rule]) -> Self {
        Self {
            names: index(rules, |rule| &rule.names),
            prefixes: index(rules, |rule| &rule.prefixes),
            suffixes: index(rules, |rule| &rule.suffixes),
        }
    }

    pub fn find(&self, parent: &str, name: &str) -> Option<usize> {
        find_key(&self.names, parent, name)
            .or_else(|| self.find_prefix(parent, name))
            .or_else(|| self.find_suffix(parent, name))
    }

    fn find_prefix(&self, parent: &str, name: &str) -> Option<usize> {
        let mut ends = (1..=name.len()).rev();
        ends.find_map(|end| find_key(&self.prefixes, parent, name.get(..end)?))
    }

    fn find_suffix(&self, parent: &str, name: &str) -> Option<usize> {
        let mut starts = name.match_indices(SUFFIX_STARTS);
        starts.find_map(|(start, _)| find_key(&self.suffixes, parent, &name[start..]))
    }
}

fn find_key(keys: &HashMap<String, usize>, parent: &str, key: &str) -> Option<usize> {
    let rule = keys.get(&format!("{parent}/{key}"));
    rule.or_else(|| keys.get(key)).copied()
}

fn index(rules: &[Rule], keys: fn(&Rule) -> &Vec<String>) -> HashMap<String, usize> {
    let rules = rules.iter().enumerate();
    rules
        .flat_map(|(index, rule)| {
            keys(rule)
                .iter()
                .map(move |key| (key.to_lowercase(), index))
        })
        .collect()
}
