//! The modules of a building in words, for the card and the "Debug report": the fields of a farm,
//! the wings of the Palace, the enclosures of a zoo (`anno_files::modules`).
use anno_files::modules::{Module, Owner, Owners};

use crate::naming::clicked::Fact;
use crate::shelf::Shelf;

const LABEL: &str = "Owns";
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

/// The line of the card for the object *cfg*. None: it has no modules, or the report says why that
/// is not known.
pub fn fact(shelf: &Shelf, cfg: &str) -> Option<Fact> {
    let owners = shelf.modules().ok()?;
    let own = owners.of(cfg)?;
    let copies = all(shelf, owners, own).join("\n");
    Some(Fact { label: LABEL, text: short(shelf, own), copies })
}

fn all(shelf: &Shelf, owners: &Owners, own: &Owner) -> Vec<String> {
    let mut lines = Vec::new();
    for (limit, modules) in own.by_limit() {
        lines.push(format!("  {}:", many(limit)));
        for own in modules {
            lines.push(format!("    {}  (GUID {})", name(shelf, own), own.guid));
            let of_folder = own.folder.iter().map(|folder| {
                format!("      {} pieces in {folder}", own.files.len())
            });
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
    let radius = own.radius.map(|own| format!("  ModuleBuildRadius {own}"));
    let about = format!("{title}: {} kind(s)", own.modules.len());
    [String::new(), about].into_iter().chain(radius).chain(all(shelf, owners, own)).collect()
}
