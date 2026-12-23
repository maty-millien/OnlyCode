use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
};

use super::FileDiff;

pub fn identify(diff: &FileDiff) -> Vec<u64> {
    let mut seen: HashMap<u64, usize> = HashMap::new();
    let hunks = diff.hunks.iter().map(|hunk| {
        let old = &diff.old[hunk.old.lines.clone()];
        let new = &diff.new[hunk.new.lines.clone()];
        let content = hash(&(old, new));
        let occurrence = seen.entry(content).or_default();
        *occurrence += 1;
        hash(&(content, *occurrence))
    });
    hunks.collect()
}

pub fn hash(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}
