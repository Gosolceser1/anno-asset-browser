//! What the assets of a game put on an object from outside of its .cfg, for the "Debug report":
//! guns, soldiers, parts of ships, crowds. The Python report has only their number.
use std::collections::BTreeMap;

use anno_files::mounts::{Mount, Mounted, Until};

/// So many of them are named.
const NAMED: usize = 20;

/// Of the places of one file so many are named.
const PLACES: usize = 6;

/// Each file once, with where it stands: "gun.cfg ×2: turret on turret_1, turret_2". What stands
/// there goes before each place only where it is another one.
fn rows<'a>(all: impl IntoIterator<Item = &'a Mount>) -> Vec<String> {
    let mut places: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for own in all {
        places.entry(own.cfg.as_str()).or_default().push(own.label.as_str());
    }
    let row = |(cfg, labels): (&str, Vec<&str>)| {
        let many = labels.len();
        let count = if many > 1 { format!(" ×{many}") } else { String::new() };
        let mut before = None;
        let named = labels.iter().take(PLACES).map(|&label| {
            let (what, place) = label.rsplit_once(" on ").unwrap_or(("", label));
            if before.replace(what) == Some(what) { place } else { label }
        });
        let named = named.collect::<Vec<_>>().join(", ");
        let rest = match many.saturating_sub(PLACES) {
            0 => String::new(),
            rest => format!(" and {rest} more"),
        };
        format!("{cfg}{count}: {named}{rest}")
    };
    places.into_iter().map(row).collect()
}

/// Those that the game hides *until* there is war or a fight.
fn hidden(own: &Mounted, until: Until) -> Vec<&Mount> {
    own.hidden_in_peace().filter(|own| own.1 == until).map(|own| own.0).collect()
}

/// The lines about it; none for an object that carries nothing of the kind.
pub fn lines(own: &Mounted) -> Vec<String> {
    let mut lines = Vec::new();
    let (war, fight) = (hidden(own, Until::War), hidden(own, Until::Fight));
    let lists = [
        ("Put on it by the game", "its own .cfg does not name them", rows(&own.all)),
        ("Shown here, in the game only in war", "", rows(war.iter().copied())),
        ("Shown here, by the game's data hidden out of a fight", "", rows(fight.iter().copied())),
        ("To know about them", "", own.told.clone()),
        ("Not put on it", "", own.notes.clone()),
    ];
    for (title, about, rows) in lists.into_iter().filter(|own| !own.2.is_empty()) {
        // Parts are counted, and a file can be there several times.
        let many = match title {
            _ if title.starts_with("Put") => own.all.len(),
            _ if title.ends_with("war") => war.len(),
            _ if title.ends_with("fight") => fight.len(),
            _ => rows.len(),
        };
        lines.extend([String::new(), format!("{title}: {many}")]);
        if !about.is_empty() {
            lines.push(format!("  ({about})"));
        }
        lines.extend(rows.iter().take(NAMED).map(|own| format!("  {own}")));
        if rows.len() > NAMED {
            lines.push(format!("  … {} more files", rows.len() - NAMED));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_file_is_named_once_with_its_places() {
        let one = |cfg: &str, label: &str| Mount {
            cfg: cfg.into(),
            place: Default::default(),
            joint: None,
            label: label.into(),
        };
        let own = Mounted {
            all: vec![
                one("gun.cfg", "gun on a"),
                one("mast.cfg", "mast"),
                one("gun.cfg", "gun on b"),
            ],
            notes: vec!["3 turrets, places for 2".into()],
            told: vec!["a skin".into()],
            ..Mounted::default()
        };
        let lines = lines(&own);
        assert_eq!(lines[1], "Put on it by the game: 3");
        assert_eq!(lines[3..5], ["  gun.cfg ×2: gun on a, b", "  mast.cfg: mast"]);
        assert_eq!(lines[6..8], ["To know about them: 1", "  a skin"]);
        assert_eq!(lines[9..], ["Not put on it: 1", "  3 turrets, places for 2"]);
        let mut own = Mounted { all: own.all, ..Mounted::default() };
        own.hidden = vec![(0, Until::Fight), (2, Until::Fight), (1, Until::War)];
        let lines = super::lines(&own);
        assert_eq!(lines[6..8], ["Shown here, in the game only in war: 1", "  mast.cfg: mast"]);
        assert_eq!(lines[9], "Shown here, by the game's data hidden out of a fight: 2");
        assert_eq!(lines[10..], ["  gun.cfg ×2: gun on a, b"]);
        assert!(super::lines(&Mounted::default()).is_empty());
        let many: Vec<Mount> = (1..=9).map(|at| one("gun.cfg", &format!("gun on {at}"))).collect();
        assert_eq!(rows(&many), ["gun.cfg ×9: gun on 1, 2, 3, 4, 5, 6 and 3 more"]);
    }
}
