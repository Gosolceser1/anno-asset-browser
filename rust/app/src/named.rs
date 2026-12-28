//! The numbers of the sequences of a .cfg by the names that the game gives them. Anno 1800 has a
//! list in its assets, Anno 117 packs an action, an info and a number into one and names them in
//! its datasets.
use std::collections::HashMap;

use anno_files::cfg::Node;
use anno_files::game::Game;
use anno_files::people::SequenceNames;
use anno_files::sequence::Sequences;

/// `<SequenceIDs>` in the *assets* of Anno 1800: names in lower case.
pub fn of_1800(assets: &[u8]) -> HashMap<String, i64> {
    let (from, until) = (b"<SequenceIDs>", b"</SequenceIDs>");
    let find = |own: &[u8], what: &[u8]| own.windows(what.len()).position(|part| part == what);
    let Some(first) = find(assets, from) else { return HashMap::new() };
    let Some(long) = find(&assets[first..], until) else { return HashMap::new() };
    let text = String::from_utf8_lossy(&assets[first..first + long + until.len()]);
    let root = Node::read(&text);
    let Some(list) = root.find("sequenceids") else { return HashMap::new() };
    list.children
        .iter()
        .filter_map(|own| Some((own.name.clone(), own.text.parse().ok()?)))
        .collect()
}

/// The names of the sequences of Anno 117.
pub struct Names(SequenceNames);

impl Names {
    pub fn of_117(game: &Game) -> Result<Self, String> {
        SequenceNames::read(game).map(Self)
    }

    /// "Ranged Attack", without its number.
    fn name(&self, id: i64) -> Option<String> {
        self.0.of(id).map(|(action, info, _)| format!("{action} {info}"))
    }

    /// The first of the *sequences* with that *name*.
    pub fn first(&self, sequences: &Sequences, name: &str) -> Option<i64> {
        let own = sequences.all.iter().map(|own| own.id);
        own.filter(|&id| self.name(id).as_deref() == Some(name)).min()
    }
}
