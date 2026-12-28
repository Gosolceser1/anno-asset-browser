//! What stands where in an object, and which assets of the game its .cfg files belong to: the end
//! of the text "Dependencies" (`_preview_cfg_deps` and `_asset_guid_text_lines` of
//! app/anno_asset_browser.py).
use std::collections::{BTreeSet, HashMap};

use anno_files::cfg::{Node, Place, resolved};
use anno_files::game::Game;
use anno_files::material::{Alpha, Material};
use anno_files::parts::{Around, Kind, Part, Wish, whole};
use anno_files::sequence::Play;

use super::list::thousands;
use crate::dice::Dice;
use crate::shelf::Shelf;

fn numbers(own: &[f64]) -> String {
    let all: Vec<String> = own.iter().map(|own| format!("{:.4}", own + 0.0)).collect();
    format!("({})", all.join(", "))
}

/// The entry of a file that names a part, by what the part knows of it.
fn entry_of(root: &Node, kind: Kind, (container, number): (Option<usize>, usize)) -> Option<&Node> {
    let (section, name) = match (kind, container) {
        (Kind::Model, _) => ("models", "MODEL"),
        (Kind::Cloth, _) => ("clothes", "CLOTH"),
        (Kind::Decal, _) => ("decals", "DECAL"),
        (Kind::Prop, None) => ("files", "FILE"),
        (Kind::Prop, Some(at)) => {
            let own = root.entries("propcontainers", "PROPCONTAINER").nth(at)?;
            return own.entries("props", "PROP").nth(number);
        }
    };
    root.entries(section, name).nth(number)
}

/// What an entry says itself about where it stands, in it or in its steps; all else is as usual.
fn written(entry: &Node) -> String {
    let steps = entry.child("transformer").into_iter().flat_map(|own| &own.children);
    let is_place = |own: &&Node| {
        let name = own.name.split('.').next().unwrap_or_default();
        ["position", "rotation", "scale", "nonuniformscale"].contains(&name) && !own.text.is_empty()
    };
    let all = [entry].into_iter().chain(steps).flat_map(|own| &own.children).filter(is_place);
    let all: Vec<_> = all.map(|own| format!("{} = {}", own.name, own.text)).collect();
    if all.is_empty() { "nothing, it stands as usual".into() } else { all.join(", ") }
}

/// What the entry of a part names, and what it says itself. Nothing where the part comes from
/// something else than such an entry: a decal can bring a prop with it.
fn source(own: &Part, root: &Node, game: &Game) -> Vec<String> {
    let Some(entry) = entry_of(root, own.kind, (own.container, own.entry)) else {
        return Vec::new();
    };
    let named = entry.value("filename");
    let is_other =
        own.kind == Kind::Prop && game.pick(&resolved(&own.cfg, named)).as_ref() != Some(&own.prop);
    if is_other {
        return Vec::new();
    }
    let mut lines = Vec::new();
    if !named.is_empty() {
        lines.push(format!("    Requested: {named}"));
    }
    lines.push(format!("    Its entry says: {}", written(entry)));
    lines
}

/// The materials of a prop with all that its .prp sets.
fn materials(all: &[Material]) -> Vec<String> {
    let mut lines = Vec::new();
    for (number, own) in all.iter().enumerate() {
        let alpha = match own.alpha {
            Alpha::Opaque => "opaque".into(),
            Alpha::Mask(least) => format!("mask from {least:.3}"),
            Alpha::Blend => "blended".into(),
            Alpha::Cut => "cuts a hole".into(),
        };
        let sides = if own.is_double_sided { " · double-sided" } else { "" };
        let kind = own.origin.prop.as_ref().map_or(String::new(), |own| format!("{own} · "));
        lines.push(format!("    PRP material {}: {kind}{alpha}{sides}", number + 1));
        let said = own.origin.written.by.as_ref();
        let said = said.into_iter().flat_map(|own| &own.settings);
        lines.extend(said.map(|(name, value)| format!("      PRP {name}: {value}")));
    }
    lines
}

/// Whether all of the object is there: files and textures that the game does not have.
fn state(parts: &[Part], missing: &[String]) -> Vec<String> {
    let looks = parts.iter().flat_map(|own| own.materials.iter());
    let textures: BTreeSet<&str> = looks.flat_map(|own| &own.missing).map(String::as_str).collect();
    let files: BTreeSet<&str> = missing.iter().map(String::as_str).collect();
    let is_whole = textures.is_empty() && files.is_empty();
    let state = if is_whole { "complete" } else { "PARTIAL" };
    let (files_lost, textures_lost) = (thousands(files.len()), thousands(textures.len()));
    let mut lines = vec![
        format!("Package build status: {state}"),
        format!(
            "Package components: {} placed · {files_lost} missing · {textures_lost} textures not \
             in the game (nothing in their place)",
            thousands(parts.len())
        ),
    ];
    lines.extend(files.iter().map(|own| format!("  [missing] {own}")));
    lines.extend(textures.iter().map(|own| format!("  [missing texture] {own}")));
    lines.push(String::new());
    lines
}

/// The lines about the *number*-th part.
fn part(number: usize, own: &Part, archive: &str) -> [String; 6] {
    let kind = match own.kind {
        Kind::Model => "model",
        Kind::Cloth => "cloth",
        Kind::Decal => "decal",
        Kind::Prop => "prop",
    };
    let Place { position, rotation, scale } = own.place;
    let mesh = if own.mesh.is_empty() { "(a flat picture)" } else { &own.mesh };
    let source = if own.prop.is_empty() { String::new() } else { format!("  ·  {}", own.prop) };
    [
        format!("#{number:03}  {kind}"),
        format!("    File: {mesh}{source}"),
        format!("    Archive: {}", if archive.is_empty() { "-" } else { archive }),
        format!("    Owner CFG: {}, entry {}", own.cfg, own.entry),
        format!("    Position: {}", numbers(&position)),
        format!("    Rotation XYZW: {}  ·  Scale: {}", numbers(&rotation), numbers(&scale)),
    ]
}

/// The parts of the .cfg *file* as the game places them, then the assets of its .cfg files.
pub fn lines(shelf: &Shelf, file: &str) -> Vec<String> {
    let dice = Dice::of(file);
    let random = &|| dice.roll();
    let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random };
    let game = &shelf.game;
    let all = whole(file, &Around::default(), &wish, game);
    let mut lines = state(&all.all, &all.missing);
    let found = all.all;
    let many = thousands(found.len());
    lines.push(format!("Placed parts ({many}), where they stand in the world:"));
    let read = |cfg: &str| {
        let bytes = game.bytes(cfg).unwrap_or_default();
        Node::read(&String::from_utf8_lossy(&bytes))
    };
    // The same prop can stand there a thousand times: its settings are told at the first.
    let (mut roots, mut props) = (HashMap::new(), HashMap::new());
    for (at, own) in found.iter().enumerate() {
        let archive = game.archive_of(&own.mesh).unwrap_or_default();
        lines.extend(part(at + 1, own, archive));
        let root = roots.entry(own.cfg.as_str()).or_insert_with(|| read(&own.cfg));
        lines.extend(source(own, root, game));
        let guids: Vec<_> =
            shelf.catalogue.assets_of(&own.cfg).iter().map(|own| own.to_string()).collect();
        if !guids.is_empty() {
            lines.push(format!("    GUID: {}", guids.join(", ")));
        }
        if !own.prop.is_empty() {
            let first = *props.entry((own.prop.as_str(), own.mesh.as_str())).or_insert(at);
            if first == at {
                lines.extend(materials(&own.materials));
            } else {
                lines.push(format!("    PRP materials: as at #{:03}", first + 1));
            }
        }
        lines.push(String::new());
    }
    let cfgs: BTreeSet<&str> = found.iter().map(|own| &*own.cfg).chain([file]).collect();
    lines.push("Assets of the game that show these .cfg files:".into());
    for cfg in cfgs {
        let all = shelf.catalogue.assets_of(cfg);
        if all.is_empty() {
            lines.push(format!("  [no asset names it] {cfg}"));
        }
        for guid in all {
            let thing = shelf.catalogue.things.iter().find(|own| own.guids.contains(guid));
            let name = thing.map_or(String::new(), |own| {
                format!(" · Name={} · Group={}", own.name, own.group.replace('_', " "))
            });
            lines.push(format!("  [asset] {cfg} · GUID={guid}{name}"));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(name: &str, text: &str, children: Vec<Node>) -> Node {
        Node { name: name.into(), text: text.into(), children }
    }

    #[test]
    fn a_prop_in_a_container_is_found_by_both_of_its_numbers() {
        let config = |kind: &str, mut own: Vec<Node>| {
            own.insert(0, node("configtype", kind, Vec::new()));
            node("config", "", own)
        };
        let prop = |name: &str| config("PROP", vec![node("filename", name, Vec::new())]);
        let props = vec![node("props", "", vec![prop("a.prp"), prop("b.prp")])];
        let containers = vec![config("PROPCONTAINER", props)];
        let root = node("config", "", vec![node("propcontainers", "", containers)]);
        let own = entry_of(&root, Kind::Prop, (Some(0), 1)).unwrap();
        assert_eq!(own.value("filename"), "b.prp");
        assert!(entry_of(&root, Kind::Prop, (None, 1)).is_none());
    }

    #[test]
    fn what_an_entry_does_not_say_is_told_as_usual() {
        let step = node("config", "", vec![node("position.x", "1.5", Vec::new())]);
        let steps = node("transformer", "", vec![step]);
        let own = node("config", "", vec![node("scale", "2", Vec::new()), steps]);
        assert_eq!(written(&own), "scale = 2, position.x = 1.5");
        assert_eq!(written(&Node::default()), "nothing, it stands as usual");
    }

    #[test]
    fn a_lost_file_makes_it_partial() {
        assert_eq!(state(&[], &[])[0], "Package build status: complete");
        let lost = state(&[], &["a.rdm".into(), "a.rdm".into()]);
        assert_eq!(lost[0], "Package build status: PARTIAL");
        assert_eq!(lost[2..], ["  [missing] a.rdm", ""]);
    }

    #[test]
    fn no_zero_has_a_sign() {
        assert_eq!(numbers(&[-0.0, 1.25]), "(0.0000, 1.2500)");
    }
}
