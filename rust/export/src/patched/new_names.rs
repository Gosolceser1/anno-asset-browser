//! A part of the settings that went where another came, in asset after asset: most likely the same with a new name.
use std::collections::HashMap;

use anno_files::inspect::settings::{Change, Changed};

/// So many assets, or more, and three quarters of all where either of the two changed (OURS). In the others the value
/// can come from the template now.
const RENAMED: usize = 3;

/// A part that went and one that came at the same place of the same assets.
pub(super) struct Renamed<'a> {
    pub old: String,
    pub new: String,
    /// In how many assets the old one went, and in how many of them the new one came.
    pub counts: [usize; 2],
    /// Which value became which, and in how many assets.
    pub values: Vec<(&'a str, &'a str, usize)>,
}

impl Renamed<'_> {
    pub fn head(&self) -> String {
        let name = self.new.rsplit('/').next().unwrap_or(&self.new);
        let (old, [went, came]) = (&self.old, self.counts);
        format!(
            "{old} went in {went} assets and {name} came in {came} of them: it looks like a new name"
        )
    }
}

/// A path without the numbers of the entries of lists.
pub(super) fn place(path: &str) -> String {
    let mut is_number = false;
    let mut is_kept = |letter: &char| {
        is_number |= *letter == '[';
        let own = !is_number;
        is_number &= *letter != ']';
        own
    };
    path.chars().filter(|own| is_kept(own)).collect()
}

/// Whether the two begin or end with the same letters, half of the shorter name or more (OURS).
fn are_alike(one: &str, other: &str) -> bool {
    let begin = one.chars().zip(other.chars()).take_while(|own| own.0 == own.1).count();
    let back = one.chars().rev().zip(other.chars().rev());
    let end = back.take_while(|own| own.0 == own.1).count();
    begin.max(end) * 2 >= one.chars().count().min(other.chars().count())
}

fn parts(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

/// The places where something went, or came, each one time and with the value there.
fn once(own: &[Change], is: fn(&Change) -> [&Option<String>; 2]) -> HashMap<String, &str> {
    let only = own.iter().filter_map(|own| match is(own) {
        [Some(value), None] => Some((place(&own.path), value.as_str())),
        _ => None,
    });
    only.collect()
}

/// Each part that went while another with a like name came at the same place, in nearly all of its assets and hardly
/// anywhere else. That it is a new name, and that the game reads only the new one, tells only its program.
pub(super) fn renamed(own: &[Changed]) -> Vec<Renamed<'_>> {
    let mut went: HashMap<String, usize> = HashMap::new();
    let mut came: HashMap<String, usize> = HashMap::new();
    let mut pairs: HashMap<(String, String), Vec<(&str, &str)>> = HashMap::new();
    for own in own {
        let gone = once(&own.changes, |own| [&own.old, &own.new]);
        let new = once(&own.changes, |own| [&own.new, &own.old]);
        for (old, was) in &gone {
            *went.entry(old.clone()).or_default() += 1;
            for (new, is) in &new {
                let (one, other) = (parts(old), parts(new));
                if one.0 == other.0 && one.1 != other.1 && are_alike(one.1, other.1) {
                    pairs.entry((old.clone(), new.clone())).or_default().push((was, is));
                }
            }
        }
        new.into_keys().for_each(|own| *came.entry(own).or_default() += 1);
    }
    let mut all: Vec<Renamed> = pairs
        .into_iter()
        .filter(|((old, new), all)| {
            let most = went[old].max(came[new]);
            all.len() >= RENAMED && all.len() * 4 >= most * 3
        })
        .map(|((old, new), values)| {
            let mut counts: HashMap<(&str, &str), usize> = HashMap::new();
            values.iter().for_each(|own| *counts.entry(*own).or_default() += 1);
            let mut all: Vec<_> = counts.into_iter().map(|own| (own.0.0, own.0.1, own.1)).collect();
            all.sort_unstable_by(|one, other| other.2.cmp(&one.2).then_with(|| one.cmp(other)));
            Renamed { counts: [went[&old], values.len()], old, new, values: all }
        })
        .collect();
    all.sort_unstable_by(|one, other| {
        other.counts[1].cmp(&one.counts[1]).then_with(|| one.old.cmp(&other.old))
    });
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_that_went_where_another_came_is_said_once() {
        let of = |went: &str, came: &[&str]| {
            let path = |own: &str| format!("/Values/Building/{own}");
            let gone = Change { path: path(went), old: Some("Water".into()), new: None };
            let new = |own: &&str| {
                let is = Some("Water;Coast".to_string());
                Change { path: path(own), old: None, new: is }
            };
            let changes = [gone].into_iter().chain(came.iter().map(new)).collect();
            Changed { changes, ..Changed::default() }
        };
        // "Ground" went in four; "GroundKind" came in two of them only, and "Lost" is no like name of "A".
        let all = [
            of("Ground", &["Ground2", "GroundKind"]),
            of("Ground", &["Ground2", "GroundKind"]),
            of("Ground", &["Ground2"]),
            of("Ground", &[]),
            of("Lost", &["A"]),
            of("Lost", &["A"]),
            of("Lost", &["A"]),
            of("Item[1]", &["Item[2]"]),
            of("Item[1]", &["Item[2]"]),
            of("Item[1]", &["Item[2]"]),
        ];
        let found = renamed(&all);
        assert_eq!(found.len(), 1);
        assert_eq!((&*found[0].new, found[0].counts), ("/Values/Building/Ground2", [4, 3]));
        assert_eq!(found[0].values, [("Water", "Water;Coast", 3)]);
    }

    #[test]
    fn names_are_alike_by_how_they_begin_or_end() {
        assert!(are_alike("TerrainType", "TerrainType2"));
        assert!(are_alike("Attackable", "Predator_IsAttackable"));
        assert!(!are_alike("QuestCategory", "ArchivedState"));
        assert_eq!(place("/A/Item[12]/B[1]/C"), "/A/Item/B/C");
    }
}
