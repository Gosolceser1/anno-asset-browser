//! In which order the games lay mods over each other: Anno 1800 `0x140172160`, Anno 117
//! `0x140729c70`, each read in its own exe.
//!
//! First those that do not ask to come last (`*`), by the names of their folders, then the others,
//! by their `ModID`. Before each come those that it wants before it, if they are there.
use crate::game::Which;
use crate::json::Json;
use crate::mods::Mod;

const LAST: &str = "*";

/// The mods that *own* wants before it: `LoadAfterIds` in Anno 1800, `Dependencies/LoadAfter` in
/// Anno 117.
fn after(which: Which, own: &Mod) -> Vec<&str> {
    let path: &[&str] = match which {
        Which::Anno1800 => &["LoadAfterIds"],
        Which::Anno117 => &["Dependencies", "LoadAfter"],
    };
    match own.about.as_ref().and_then(|own| own.at(path)) {
        Some(Json::List(own)) => own.iter().filter_map(Json::text).collect(),
        _ => Vec::new(),
    }
}

fn version(own: &Mod) -> Vec<u32> {
    let text = own.version.as_deref().unwrap_or_default();
    text.split('.').take(3).map(|own| own.trim().parse().unwrap_or(0)).collect()
}

/// The *mods* in the order in which the game lays them, and what it leaves out: of two with the
/// same `ModID` the lower version. What has no `ModID` was asked for here and comes on top, in the
/// order in which it was named.
pub(crate) fn ordered(which: Which, mods: Vec<Mod>) -> (Vec<Mod>, Vec<String>) {
    let (named, others): (Vec<Mod>, Vec<Mod>) = mods.into_iter().partition(|own| own.id.is_some());
    let mut problems = Vec::new();
    let mut mods: Vec<Mod> = Vec::with_capacity(named.len());
    for own in named {
        let Some(at) = mods.iter().position(|known| known.id == own.id) else {
            mods.push(own);
            continue;
        };
        let less = if version(&mods[at]) < version(&own) {
            std::mem::replace(&mut mods[at], own)
        } else {
            own
        };
        let version = less.version.as_deref().unwrap_or("without a version");
        problems.push(format!("{} {version}: left out, a newer one is there", less.title()));
    }
    mods.sort_by(|one, other| one.id.cmp(&other.id));
    let is_last: Vec<bool> = mods.iter().map(|own| after(which, own).contains(&LAST)).collect();
    let mut first: Vec<usize> = (0..mods.len()).filter(|own| !is_last[*own]).collect();
    first.sort_by_key(|own| mods[*own].folder.file_name().map(std::ffi::OsStr::to_owned));
    let last = (0..mods.len()).filter(|own| is_last[*own]);
    let mut found = Vec::with_capacity(mods.len());
    for own in first.into_iter().chain(last) {
        comes(which, &mods, &is_last, own, &mut vec![false; mods.len()], &mut found);
    }
    let mut mods: Vec<Option<Mod>> = mods.into_iter().map(Some).collect();
    let mut all: Vec<Mod> = found.into_iter().filter_map(|own| mods[own].take()).collect();
    all.extend(others);
    (all, problems)
}

/// Put *own* behind those that it wants before it. *is_open*: those that wait for this already.
fn comes(
    which: Which,
    mods: &[Mod],
    is_last: &[bool],
    own: usize,
    is_open: &mut Vec<bool>,
    found: &mut Vec<usize>,
) {
    if found.contains(&own) || std::mem::replace(&mut is_open[own], true) {
        return;
    }
    for id in after(which, &mods[own]) {
        let before = mods.iter().position(|own| own.id.as_deref() == Some(id));
        if let Some(before) = before.filter(|before| is_last[*before] == is_last[own]) {
            comes(which, mods, is_last, before, is_open, found);
        }
    }
    found.push(own);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(folder: &str, id: &str, version: &str, after: &str) -> Mod {
        let about = format!(
            "{{\"LoadAfterIds\": [{after}], \"Dependencies\": {{\"LoadAfter\": [{after}]}}}}"
        );
        Mod {
            folder: folder.into(),
            id: (!id.is_empty()).then(|| id.into()),
            version: Some(version.into()),
            about: Json::read(&about),
            ..Mod::default()
        }
    }

    #[test]
    fn mods_come_as_the_games_lay_them() {
        for which in [Which::Anno1800, Which::Anno117] {
            let mods = vec![
                one("mine", "", "1", ""),
                one("[B] b", "z", "1", ""),
                one("c", "a", "1.2", "\"m\", \"not there\""),
                one("a", "y", "1", "\"*\""),
                one("d", "m", "1", "\"a\""),
                one("e", "x", "1", "\"*\", \"y\""),
                one("old", "a", "1.1.9", ""),
            ];
            let (all, problems) = ordered(which, mods);
            let names: Vec<&str> = all.iter().filter_map(|own| own.folder.to_str()).collect();
            assert_eq!(names, ["[B] b", "d", "c", "a", "e", "mine"]);
            assert_eq!(problems.len(), 1);
        }
    }
}
