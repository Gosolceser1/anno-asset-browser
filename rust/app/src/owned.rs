//! The modules of a building in words, for the card and the "Debug report": the fields of a farm,
//! the wings of the Palace, the enclosures of a zoo (`anno_files::modules`).
use anno_files::facts::{Facts, Line};
use anno_files::modules::{Module, Owner, Owners};

use crate::shelf::Shelf;

/// The line of the card that `anno_files::facts` has for them.
const LABEL: &str = "Modules";
/// So many different modules are named on the card; a click copies them all.
const NAMED: usize = 2;

/// What the list calls the module; else what assets.xml does.
fn name<'a>(shelf: &'a Shelf, own: &'a Module) -> &'a str {
    let thing = shelf.catalogue.things.iter().find(|one| one.guids.contains(&own.guid));
    thing.map_or(&own.name, |own| &own.name)
}

fn many(limit: Option<u32>) -> String {
    match limit {
        None => "any of (no limit in the data)".into(),
        Some(1) => "1".into(),
        Some(own) => format!("up to {own}"),
    }
}

/// "up to 144 Grain Field, 1 Tractor".
fn short(shelf: &Shelf, own: &Owner) -> String {
    let group = |(limit, all): (Option<u32>, Vec<&Module>)| {
        let names: Vec<&str> = all.iter().take(NAMED).map(|own| name(shelf, own)).collect();
        let more = all.len().saturating_sub(NAMED);
        let more = if more > 0 { format!(" and {more} other kinds") } else { String::new() };
        format!("{} {}{more}", many(limit), names.join(" or "))
    };
    own.by_limit().into_iter().map(group).collect::<Vec<_>>().join(", ")
}

/// Tells the modules of the object *cfg* in full in its *facts*, in the line that names them. It
/// stays as it is for an object without modules of its own, or if nobody can say what they are;
/// then the report says why.
pub fn told_in(shelf: &Shelf, cfg: &str, facts: &mut Facts) {
    let Ok(owners) = shelf.modules() else { return };
    let Some(own) = owners.of(cfg) else { return };
    let copies = Some(all(shelf, owners, own).join("\n"));
    says(&mut facts.lines, Line { label: LABEL, text: short(shelf, own), copies });
}

/// *own* instead of the line with that label, or behind all if there is none.
fn says(lines: &mut Vec<Line>, own: Line) {
    match lines.iter_mut().find(|one| one.label == own.label) {
        Some(one) => *one = own,
        None => lines.push(own),
    }
}

fn all(shelf: &Shelf, owners: &Owners, own: &Owner) -> Vec<String> {
    let mut lines = Vec::new();
    for (limit, modules) in own.by_limit() {
        lines.push(format!("  {}:", many(limit)));
        for own in modules {
            lines.push(format!("    {}  (GUID {})", name(shelf, own), own.guid));
            let of_folder = own
                .folder
                .iter()
                .map(|folder| format!("      {} pieces in {folder}", own.files.len()));
            lines.extend(of_folder);
            if own.folder.is_none() {
                lines.extend(own.files.iter().map(|own| format!("      {own}")));
            }
            lines.extend(own.lost.iter().map(|own| format!("      not shipped: {own}")));
            if !own.becomes.is_empty() {
                lines.push(format!("      items make one of {} others of it:", own.becomes.len()));
            }
            let filled = own.becomes.iter().filter_map(|own| owners.filled.get(own));
            lines.extend(filled.map(|own| {
                let file = own.files.first().map_or("no file", String::as_str);
                format!("        {}  {file}", name(shelf, own))
            }));
        }
    }
    lines
}

/// The lines of the "Debug report"; none for an object without modules. That they cannot be read is
/// said, too.
pub fn lines(shelf: &Shelf, cfg: &str) -> Vec<String> {
    let owners = match shelf.modules() {
        Ok(own) => own,
        Err(why) => return vec![format!("NOT FOUND: which modules it owns: {why}")],
    };
    let Some(own) = owners.of(cfg) else { return Vec::new() };
    let title = "Owns, by the data of the game (built beside it, not drawn here)";
    let radius = own.radius.map(|own| format!("  ModuleBuildRadius {own} tiles"));
    let about = format!("{title}: {} kind(s)", own.modules.len());
    [String::new(), about].into_iter().chain(radius).chain(all(shelf, owners, own)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_modules_are_told_once() {
        let line = |label, text: &str| Line { label, text: text.into(), copies: None };
        let mut lines = vec![line(LABEL, "up to 72: Potato Field"), line("Reach", "3")];
        says(&mut lines, line(LABEL, "up to 72 Potato Field"));
        assert_eq!(lines, [line(LABEL, "up to 72 Potato Field"), line("Reach", "3")]);
        lines.remove(0);
        says(&mut lines, line(LABEL, "1 Tractor"));
        assert_eq!(lines, [line("Reach", "3"), line(LABEL, "1 Tractor")]);
    }

    /// Every object with modules says them once, with what a click copies; the others as before.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn each_game_tells_its_modules_once() {
        use anno_files::facts::{Book, Hosts};

        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let book = Book::read(&shelf.game).unwrap();
            let owners = shelf.modules().unwrap();
            let (mut many, mut anew, mut shown) = (0, 0, None);
            for cfg in owners.all.iter().filter_map(|own| own.files.first()) {
                let facts = book.of(cfg, &shelf.catalogue, Hosts::default);
                let Some(mut facts) = facts else { continue };
                let is_one = |own: &&Line| own.label == LABEL;
                anew += usize::from(!facts.lines.iter().any(|own| is_one(&own)));
                told_in(&shelf, cfg, &mut facts);
                let own: Vec<_> = facts.lines.iter().filter(is_one).collect();
                assert_eq!(own.len(), 1, "{cfg}");
                assert!(own[0].copies.as_ref().is_some_and(|own| own.contains("GUID")), "{cfg}");
                many += 1;
                shown.get_or_insert_with(|| format!("{cfg}: {}", own[0].text));
            }
            let none = "data/no_such_object.cfg";
            let mut facts = Facts::default();
            told_in(&shelf, none, &mut facts);
            assert!(facts.lines.is_empty());
            println!("MODULES {:?}: {many} objects, {anew} had no line; {shown:?}", shelf.which());
            assert!(many > 0);
        }
    }
}
