//! Why a .cfg has nothing to draw, in plain words: the reasons of app/package_debug.py.
use anno_files::cfg::{Node, resolved};
use anno_files::clip::Clip;
use anno_files::game::Game;
use anno_files::material::listed;
use anno_files::mesh_levels;
use anno_files::rdm;
use anno_files::shaders::Class;

use crate::model::is_mirrored;

/// The lists of a .cfg whose entries are seen, and what an entry of them is.
const SEEN: [(&str, &str); 6] = [
    ("models", "MODEL"),
    ("clothes", "CLOTH"),
    ("files", "FILE"),
    ("propcontainers", "PROPCONTAINER"),
    ("decals", "DECAL"),
    ("instancingmodels", "INSTANCINGMODEL"),
];
const UNSEEN: [(&str, &str); 4] = [
    ("sequences", "SEQUENCE"),
    ("lights", "LIGHT"),
    ("particles", "PARTICLE"),
    ("animations", "ANIMATION"),
];

/// How many entries the list has, however deep: a MODEL has its ANIMATIONs in it.
fn count(root: &Node, (section, kind): (&str, &str)) -> usize {
    fn within(node: &Node, kind: &str) -> usize {
        node.children.iter().map(|own| usize::from(own.is_type(kind)) + within(own, kind)).sum()
    }
    root.find(section).map_or(0, |own| within(own, kind))
}

/// Whether something stands in it, and not a single element.
fn is_damaged(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    let is_empty =
        text.trim_matches(|own: char| own.is_whitespace() || own == '\u{feff}').is_empty();
    !is_empty && Node::read(&text).children.is_empty()
}

fn has_parts(root: &Node) -> bool {
    SEEN.iter().any(|&own| count(root, own) > 0)
}

/// The files that it places, props too.
fn placed(root: &Node, cfg: &str) -> Vec<String> {
    let containers = root.entries("propcontainers", "PROPCONTAINER");
    let props = containers.flat_map(|own| own.entries("props", "PROP"));
    let named = root.entries("files", "FILE").chain(props).map(|own| own.value("filename"));
    named.filter(|own| !own.is_empty()).map(|own| resolved(cfg, own)).collect()
}

/// The box that the *cfg* of the game states for itself, as the view shows it.
pub fn own_box(game: &Game, cfg: &str) -> Option<[[f64; 3]; 2]> {
    let root = Node::read(&String::from_utf8_lossy(&game.bytes(cfg).ok()?));
    let own = root.child("config").unwrap_or(&root);
    let three = |name: &str| -> Option<[f64; 3]> {
        let [x, y, z] = ["x", "y", "z"].map(|axis| own.number(&format!("{name}.{axis}")));
        Some([x?, y?, z?])
    };
    let ([x, y, z], extent) = (three("center")?, three("extent")?);
    let center = [if is_mirrored(game.which) { -x } else { x }, y, z];
    let end = |side: f64| std::array::from_fn(|axis| center[axis] + side * extent[axis]);
    (extent.into_iter().fold(0.0, f64::max) > 0.0).then(|| [end(-1.0), end(1.0)])
}

/// Whether the game keeps that file among its effects.
pub fn is_of_effects(name: &str) -> bool {
    name.to_lowercase().contains("/effects/")
}

/// What the files are that have no mesh; None: one of them can have one.
fn effects_only(files: &[String]) -> Option<String> {
    let is_light = |own: &&String| own.contains("/lights/");
    let is_effect = |own: &String| is_of_effects(own) || own.ends_with(".rdp");
    if files.is_empty() || !files.iter().all(|own| is_light(&own) || is_effect(own)) {
        return None;
    }
    let lights = files.iter().filter(is_light).count();
    let own = [(lights, "file(s) of lights"), (files.len() - lights, "file(s) of effects")];
    let own = own.iter().filter(|own| own.0 > 0).map(|(many, what)| format!("{many} {what}"));
    Some(own.collect::<Vec<_>>().join(" and "))
}

/// The reason; None: it should have something, so this is a fault.
pub fn why(game: &Game, cfg: &str) -> Option<String> {
    let read = |name: &str| {
        game.bytes(name).ok().map(|bytes| Node::read(&String::from_utf8_lossy(&bytes)))
    };
    if is_damaged(&game.bytes(cfg).ok()?) {
        return Some("This .cfg is damaged: it is no XML, so nothing in it can be read.".into());
    }
    let root = read(cfg)?;
    if !has_parts(&root) {
        let held = UNSEEN.iter().map(|&own| (count(&root, own), own.0)).filter(|own| own.0 > 0);
        let held: Vec<_> = held.map(|(many, what)| format!("{many} {what}")).collect();
        let held = if held.is_empty() {
            "is empty".into()
        } else {
            format!("only holds {}", held.join(", "))
        };
        return Some(format!(
            "This .cfg has no models, files, props or decals; it {held}. The game \
             uses such files as places for people, animals or effects."
        ));
    }
    let copy = game.loaded_cfg(cfg);
    if copy != cfg && read(&copy).is_some_and(|own| !has_parts(&own)) {
        return Some(
            "The game opens a baked copy of this file, and that copy ships empty. It shows \
             nothing in the game either."
                .into(),
        );
    }
    let files = placed(&root, cfg);
    if let Some(only) = effects_only(&files) {
        return Some(format!(
            "This .cfg holds no 3D models, only {only}. The game uses such files for light or \
             particles alone."
        ));
    }
    let mut entries = root.entries("models", "MODEL").peekable();
    let names_none = |own: &Node| listed(&root, own, Class::Model, cfg, game).is_empty();
    if entries.peek().is_some() && entries.all(names_none) {
        return Some(
            "The models of this .cfg name no material. The game draws no part without one, so it \
             shows nothing in the game either."
                .into(),
        );
    }
    let models = root.entries("models", "MODEL").map(|own| own.value("filename"));
    let models: Vec<String> = models.map(|own| resolved(cfg, own)).collect();
    let is_mesh = |own: &str| mesh_levels::finest(game, own).is_some();
    let is_file = |own: &str| game.pick(own).is_some();
    type IsThere<'a> = &'a dyn Fn(&str) -> bool;
    let all: [(_, _, IsThere); 2] = [
        (&models, "model file(s) of this .cfg", &is_mesh),
        (&files, "part(s) it places", &is_file),
    ];
    for (own, what, is_there) in all {
        let Some(first) = own.first() else { continue };
        if !own.iter().any(|own| is_there(own)) {
            return Some(format!(
                "None of the {} {what} is in the archives of the game (the first is {first}). \
                 The game names files that it does not include.",
                own.len()
            ));
        }
    }
    None
}

/// The reason where all there is are the *cut* triangles of a hole.
pub fn only_cuts(cut: usize) -> Option<String> {
    (cut > 0).then(|| {
        format!(
            "This object only cuts a hole in the terrain or the water ({cut} cut-out triangles). \
             It has no surface of its own, in the game either."
        )
    })
}

const ANIMATION: &str = "This .rdm is an animation, no model.";
/// What a file with movements and no mesh is called.
pub const ONLY_MOVES: &str = "it holds an animation, no model";
const NAMED: usize = 8; // meshes beside it

/// Whether *why* says that it is an animation.
pub fn is_animation(why: &str) -> bool {
    why.starts_with(ANIMATION)
}

/// Why the .rdm *name* cannot be shown, in plain words where it is only movements, with the meshes
/// that lie beside it (`_animation_only_message` of app/anno_asset_browser.py).
pub fn of_mesh(game: &Game, name: &str, why: String) -> String {
    if !why.ends_with(ONLY_MOVES) {
        return why;
    }
    let facts = game.bytes(name).ok().and_then(|own| Clip::read(&own, None).ok());
    plays_on(game, name) + &facts.map(|own| facts_of(&own)).unwrap_or_default()
}

/// How long a clip plays and what it moves.
fn facts_of(clip: &Clip) -> String {
    let (length, tracks, rate) = (clip.length, clip.tracks.len(), clip.rate);
    let mut text = format!(" Duration {length:.2} s · {tracks} joint tracks · {rate} samples/s");
    if !clip.name.is_empty() {
        text += &format!(" · record '{}'", clip.name);
    }
    text
}

fn plays_on(game: &Game, name: &str) -> String {
    let folder = name.rsplit_once('/').map_or("", |own| own.0);
    if folder.contains("/shared_animation") {
        return "This .rdm is an animation, no model. It is shared: it plays on the models of \
                other objects."
            .into();
    }
    // Its models are in the folder of the object, beside the one of the animations.
    let home = folder.rsplit_once('/').map_or(folder, |own| own.0);
    let beside = game.names().filter(|own| own.ends_with(".rdm") && own.starts_with(home));
    let beside = beside.filter(|own| own[home.len()..].starts_with('/') && *own != name);
    let beside: std::collections::BTreeSet<&str> = beside.collect();
    let is_model = |own: &&str| game.bytes(own).is_ok_and(|own| rdm::read(&own, false).is_ok());
    let found: Vec<_> = beside
        .into_iter()
        .filter(is_model)
        .take(NAMED)
        .map(|own| own.rsplit('/').next().unwrap_or(own))
        .collect();
    if found.is_empty() {
        return "This .rdm is an animation, no model. There is no model in the folder of its \
                object: it probably plays on the models of others."
            .into();
    }
    format!(
        "This .rdm is an animation, no model. Models of the same object: {}. Open one of them, or \
         the .cfg of the object for all of it.",
        found.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_for_people_have_no_parts() {
        let entry = |list: &str, kind: &str| {
            Node::read(&format!(
                "<Config><ConfigType>MAIN</ConfigType><{list}><Config><ConfigType>{kind}\
                 </ConfigType></Config></{list}></Config>"
            ))
        };
        assert!(!has_parts(&entry("Sequences", "SEQUENCE")));
        assert_eq!(count(&entry("Sequences", "SEQUENCE"), UNSEEN[0]), 1);
        assert!(has_parts(&entry("Decals", "DECAL")));
    }

    #[test]
    fn a_damaged_cfg_is_not_an_empty_one() {
        assert!(is_damaged(b"only some words") && is_damaged(b"\0\x01\x02"));
        assert!(!is_damaged(b"") && !is_damaged(b" \r\n") && !is_damaged(b"<Config></Config>"));
    }

    #[test]
    fn lights_and_effects_are_no_parts() {
        let own = ["a/lights/x.cfg", "a/effects/y.cfg", "b.rdp"].map(str::to_owned);
        assert_eq!(effects_only(&own).unwrap(), "1 file(s) of lights and 2 file(s) of effects");
        assert_eq!(effects_only(&["a/b.cfg".to_owned()]), None);
        assert_eq!(effects_only(&[]), None);
    }
}
