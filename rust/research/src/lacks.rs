//! What the files of a game name and the game does not have: animations of sequences, the meshes and joints that these
//! move, particle effects and their pictures (the useful half of tools/audits/audit_effects.py and audit_sequences.py).
//! All of it is as shipped: nothing here is mended by the viewer.
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use std::path::Path;

use anno_files::animation::named;
use anno_files::cfg::{Node, resolved};
use anno_files::clip::Clip;
use anno_files::effect_pictures::pictures;
use anno_files::game::Game;
use anno_files::rdm;
use anno_files::rdp::Rdp;
use anno_files::skeleton::Skeleton;

/// A kind of trouble, the file, and what is wrong there.
type Row = (&'static str, String, String);

#[derive(Default)]
struct Found {
    rows: Vec<Row>,
    counts: BTreeMap<&'static str, usize>,
}

impl Found {
    fn lacks(&mut self, kind: &'static str, file: &str, what: String) {
        self.rows.push((kind, file.into(), what));
    }

    fn counts(&mut self, what: &'static str) {
        *self.counts.entry(what).or_default() += 1;
    }
}

/// The files that several .cfg name, each read once.
struct Files<'a> {
    game: &'a Game,
    clips: HashMap<String, Result<Clip, String>>,
    skeletons: HashMap<String, Result<Option<Skeleton>, String>>,
}

impl Files<'_> {
    /// The shipped .rdm for a name in a .cfg; the artists' .fbx is one.
    fn shipped(&self, cfg: &str, named: &str) -> Option<String> {
        let own = resolved(cfg, named);
        let own = own.strip_suffix(".fbx").map_or(own.clone(), |stem| format!("{stem}.rdm"));
        self.game.pick(&own)
    }

    fn clip(&mut self, file: &str) -> &Result<Clip, String> {
        self.clips.entry(file.into()).or_insert_with(|| {
            Clip::read(&self.game.bytes(file)?, None).map_err(|why| format!("{why:?}"))
        })
    }

    fn skeleton(&mut self, file: &str) -> &Result<Option<Skeleton>, String> {
        self.skeletons.entry(file.into()).or_insert_with(|| {
            let own =
                rdm::read(&self.game.bytes(file)?, false).map_err(|why| format!("{why:?}"))?;
            Ok(Skeleton::of(&own))
        })
    }
}

fn elements<'a>(node: &'a Node, into: &mut Vec<&'a Node>) {
    for own in &node.children {
        if own.name == "trackelement" { into.push(own) } else { elements(own, into) }
    }
}

fn number(own: &Node, name: &str) -> Option<usize> {
    own.value(name).parse().ok()
}

/// Every element of every sequence: the animation it plays on a model, or the effect it starts.
fn sequences(cfg: &str, root: &Node, files: &mut Files, found: &mut Found) {
    let models: Vec<&Node> = root.entries("models", "MODEL").collect();
    let effects = root.entries("particles", "PARTICLE").count();
    for sequence in root.entries("sequences", "SEQUENCE") {
        found.counts("sequences");
        let id = sequence.value("sequenceid");
        let mut all = Vec::new();
        elements(sequence, &mut all);
        for own in all {
            match own.value("type") {
                "" | "0" => {
                    found.counts("animations in sequences");
                    plays((cfg, id), own, (root, &models), files, found);
                }
                "1" => {
                    let effect = number(own, "particleid").unwrap_or(0);
                    if effect >= effects {
                        let what = format!("sequence {id} ParticleID {effect}; {effects} effects");
                        found.lacks("ParticleID out of range", cfg, what);
                    }
                }
                _ => {}
            }
        }
    }
}

fn plays(
    (cfg, id): (&str, &str),
    own: &Node,
    (root, models): (&Node, &[&Node]),
    files: &mut Files,
    found: &mut Found,
) {
    let (Some(model), Some(at)) = (number(own, "modelid"), number(own, "animationid")) else {
        found.lacks("animation without a number", cfg, format!("sequence {id}"));
        return;
    };
    let place = format!("sequence {id} ModelID {model} AnimationID {at}");
    let Some(mesh) = models.get(model).map(|own| own.value("filename")) else {
        found.lacks("ModelID out of range", cfg, format!("{place}; {} models", models.len()));
        return;
    };
    let clips = named(root, model);
    let Some(&name) = clips.get(at) else {
        found.lacks(
            "AnimationID out of range",
            cfg,
            format!("{place}; {} animations", clips.len()),
        );
        return;
    };
    let Some(file) = files.shipped(cfg, name) else {
        found.lacks("animation not shipped", cfg, format!("{place}: {name}"));
        return;
    };
    let clip = match files.clip(&file) {
        Ok(clip) => clip.clone(),
        Err(why) => {
            let what = format!("{place}: {file}: {why}");
            found.lacks("animation cannot be read", cfg, what);
            return;
        }
    };
    // In Anno 117 a model can be another .cfg: that one has its own mesh and sequences.
    if !mesh.to_lowercase().ends_with(".rdm") {
        found.counts("animations of a model that is no .rdm: joints not looked at");
        return;
    }
    let Some(mesh) = files.shipped(cfg, mesh) else {
        found.lacks("mesh not shipped", cfg, format!("{place}: {mesh}"));
        return;
    };
    match files.skeleton(&mesh) {
        Err(why) => {
            let what = format!("{place}: {mesh}: {why}");
            found.lacks("mesh cannot be read", cfg, what);
        }
        Ok(None) => found.lacks("mesh without joints", cfg, format!("{place}: {mesh}")),
        Ok(Some(own)) if own.bind(&clip).is_none() => {
            found.lacks("animation moves no joint", cfg, format!("{place}: {file} on {mesh}"));
        }
        Ok(_) => found.counts("animations that move their mesh"),
    }
}

fn effects(cfg: &str, root: &Node, files: &Files, found: &mut Found) {
    for (at, own) in root.entries("particles", "PARTICLE").enumerate() {
        found.counts("effects in .cfg");
        let name = own.value("filename");
        if name.is_empty() {
            found.lacks("effect without a name", cfg, format!("effect {at}"));
        } else if files.game.pick(&resolved(cfg, name)).is_none() {
            found.lacks("effect not shipped", cfg, format!("effect {at}: {name}"));
        }
    }
}

fn look(game: &Game) -> Found {
    let mut found = Found::default();
    let mut files = Files { game, clips: HashMap::new(), skeletons: HashMap::new() };
    let is_there = |own: &str| own.starts_with("data/") || own.starts_with("shared/");
    for (file, bytes) in game.all(|own| is_there(own) && own.ends_with(".rdp")) {
        found.counts(".rdp");
        match bytes.and_then(|own| Rdp::read(&own, game.effect_units()?)) {
            Err(why) => found.lacks("effect cannot be read", &file, why),
            Ok(own) => {
                for name in pictures(&own, game).missing {
                    found.lacks("picture of an effect not shipped", &file, name);
                }
            }
        }
    }
    for (file, bytes) in game.all(|own| is_there(own) && own.ends_with(".cfg")) {
        found.counts(".cfg");
        match bytes {
            Err(why) => found.lacks(".cfg cannot be read", &file, why),
            Ok(own) => {
                let root = Node::read(&String::from_utf8_lossy(&own));
                sequences(&file, &root, &mut files, &mut found);
                effects(&file, &root, &files, &mut found);
            }
        }
    }
    found.rows.sort();
    found
}

/// Looks at the game in that *folder*, and writes a line for each trouble into the file *out*.
pub fn write(folder: &Path, out: &Path) -> Result<String, String> {
    let game = Game::open(folder)?;
    let found = look(&game);
    let mut text = String::from("kind\tfile\twhat\n");
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for (kind, file, what) in &found.rows {
        let _ = writeln!(text, "{kind}\t{file}\t{}", what.replace(['\t', '\n', '\r'], " "));
        *kinds.entry(kind).or_default() += 1;
    }
    std::fs::write(out, text).map_err(|why| format!("{}: {why}", out.display()))?;
    let mut told = String::new();
    for (what, many) in &found.counts {
        let _ = writeln!(told, "{many:7} {what}");
    }
    told.push_str("what is wrong:\n");
    for (what, many) in &kinds {
        let _ = writeln!(told, "{many:7} {what}");
    }
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elements_are_found_in_their_tracks() {
        let text = "<Config><Track><TrackElement><ParticleID>3</ParticleID></TrackElement></Track>\
                    <Track><TrackElement/></Track></Config>";
        let (root, mut all) = (Node::read(text), Vec::new());
        elements(&root, &mut all);
        assert_eq!(all.len(), 2);
        assert_eq!([number(all[0], "particleid"), number(all[1], "particleid")], [Some(3), None]);
    }
}
