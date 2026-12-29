//! Our readers and the cloth, tried with everything that a game ships: every .rdm is read, every ShaderID looked up, every
//! cloth stepped. What tools/audits/audit_rdm_categories.py and tools/dev/audit_{shader_coverage,mesh_coverage,cloth_1800}.py
//! did with the Python program.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;
use std::path::Path;
use std::rc::Rc;

use anno_cloth::mesh::Sheet;
use anno_cloth::moving::{Moving, carry};
use anno_files::cfg::{Node, resolved};
use anno_files::clip::Clip;
use anno_files::cloth::Rules;
use anno_files::game::Game;
use anno_files::parts::{Kind, Wish, parts};
use anno_files::rdm;
use anno_files::rdp::{Material, Rdp};
use anno_files::sequence::Play;
use anno_files::shaders::Class;

/// This test's own: pictures of a thirtieth of a second for two seconds, a wind along x, and how far a corner that is
/// held may go in metres.
const PICTURE: f64 = 1.0 / 30.0;
const PICTURES: usize = 60;
const WIND: [f64; 2] = [1.0, 0.0];
const HELD: f64 = 1e-3;

#[derive(Default)]
struct Found {
    /// A kind of trouble, the file, and what is wrong there.
    rows: Vec<(&'static str, String, String)>,
    counts: BTreeMap<String, usize>,
}

impl Found {
    fn wrong(&mut self, kind: &'static str, file: &str, what: String) {
        self.rows.push((kind, file.into(), what));
    }

    fn counts(&mut self, what: impl Into<String>) {
        *self.counts.entry(what.into()).or_default() += 1;
    }
}

fn shipped(game: &Game, ending: &str) -> Vec<String> {
    let is_there = |own: &&str| own.starts_with("data/") || own.starts_with("shared/");
    let all = game.names().filter(is_there).filter(|own| own.ends_with(ending));
    let mut all: Vec<String> = all.map(String::from).collect();
    all.sort_unstable();
    all
}

/// What is wrong with a mesh that could be read.
fn faults(own: &rdm::Mesh) -> Option<String> {
    let many = own.positions.len();
    if own.indices.iter().any(|&at| at as usize >= many) {
        return Some(format!("{}: a corner beyond its {many} points", own.name));
    }
    if own.positions.iter().flatten().any(|own| !own.is_finite()) {
        return Some(format!("{}: a point that is no number", own.name));
    }
    let beyond = |group: &rdm::Group| {
        u64::from(group.first) + u64::from(group.count) > own.indices.len() as u64
    };
    own.groups.iter().any(beyond).then(|| format!("{}: a group beyond its corners", own.name))
}

fn meshes(game: &Game) -> Found {
    let mut found = Found::default();
    for file in shipped(game, ".rdm") {
        found.counts(".rdm");
        let bytes = match game.bytes(&file) {
            Ok(own) => own,
            Err(why) => {
                found.wrong("cannot be unpacked", &file, why);
                continue;
            }
        };
        let model = rdm::read(&bytes, false);
        let has_mesh = model.as_ref().is_ok_and(|own| !own.meshes.is_empty());
        if has_mesh {
            found.counts(".rdm with a mesh");
            let own = model.iter().flat_map(|own| &own.meshes).find_map(faults);
            own.into_iter().for_each(|why| found.wrong("mesh with a fault", &file, why));
        } else if Clip::read(&bytes, None).is_ok() {
            found.counts(".rdm with an animation");
        } else {
            let why =
                model.err().map_or("no mesh and no animation".into(), |own| format!("{own:?}"));
            found.wrong("cannot be read", &file, why);
        }
    }
    found
}

/// The entries of a .cfg that name a mesh: the kinds that `parts` draws, and the clips.
const DRAWN: [&str; 3] = ["MODEL", "CLOTH", "ANIMATION"];

fn entries(node: &Node, file: &str, found: &mut Found) {
    for own in &node.children {
        let kind = own.value("configtype").to_uppercase();
        let name = own.value("filename").to_lowercase();
        if name.ends_with(".rdm") || name.ends_with(".fbx") {
            found.counts(format!("{kind} that names a mesh"));
            if !DRAWN.contains(&&kind[..]) {
                found.wrong("names a mesh and is not drawn", file, format!("{kind}: {name}"));
            }
        }
        entries(own, file, found);
    }
}

fn materials(game: &Game) -> Found {
    let mut found = Found::default();
    let classes = [("models", Class::Model), ("clothes", Class::Cloth), ("decals", Class::Decal)];
    for file in shipped(game, ".cfg") {
        found.counts(".cfg");
        let Ok(bytes) = game.bytes(&file) else {
            found.wrong("cannot be unpacked", &file, String::new());
            continue;
        };
        let root = Node::read(&String::from_utf8_lossy(&bytes));
        entries(&root, &file, &mut found);
        for (section, class) in classes {
            let mut all = Vec::new();
            root.find(section).into_iter().for_each(|own| numbers(own, &mut all));
            for text in all {
                let shader = text.parse::<u32>().ok();
                let effect = game.shaders().effect(class, shader);
                let effect = effect.rsplit('/').next().unwrap_or_default();
                found.counts(format!("{class:?} ShaderID {text}: {effect}"));
                if effect.is_empty() {
                    found.wrong("ShaderID without an effect", &file, format!("{class:?} {text}"));
                }
            }
        }
    }
    found
}

/// What of the shipped effects goes into the water or bends the picture, and which .cfg shows it.
fn effects(game: &Game) -> Result<Found, String> {
    let mut found = Found::default();
    let mut special: HashMap<String, Vec<&'static str>> = HashMap::new();
    for file in shipped(game, ".rdp") {
        found.counts(".rdp");
        let read = game.bytes(&file).and_then(|own| Rdp::read(&own, game.effect_units()?));
        let own = match read {
            Ok(own) => own,
            Err(why) => {
                found.wrong("effect cannot be read", &file, why);
                continue;
            }
        };
        for (number, material) in own.materials.iter().enumerate() {
            let kind = match material {
                _ if material.wave_particle => "waves for the water",
                _ if material.churn_particle => "foam for the water",
                _ if material.bends_scene() => "bends the picture",
                _ => "colour",
            };
            found.counts(format!("materials: {kind}"));
            let many = own.particles.iter().filter(|own| own.material == number).count();
            if kind != "colour" {
                let what =
                    format!("material {number}, {many} particles: {}", material.movie_tex_path);
                found.wrong(kind, &file, what);
                special.entry(file.clone()).or_default().push(kind);
            }
        }
        let is_water = |own: &Material| own.wave_particle || own.churn_particle;
        if own.materials.iter().any(is_water) {
            let all = own.materials.iter().all(is_water);
            found.counts(if all {
                "effects: only for the water"
            } else {
                "effects: partly for the water"
            });
        }
    }
    for file in shipped(game, ".cfg") {
        let Ok(bytes) = game.bytes(&file) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        if !text.contains(".rdp") {
            continue;
        }
        let mut names = Vec::new();
        named(&Node::read(&text), &mut names);
        let mut kinds: Vec<(&str, String)> = Vec::new();
        for name in names {
            let own = special.get(&resolved(&file, &name)).into_iter().flatten();
            kinds.extend(own.map(|own| (*own, name.clone())));
        }
        kinds.sort();
        kinds.dedup();
        for (kind, name) in &kinds {
            found.rows.push((
                CFG_OF[usize::from(*kind == "bends the picture")],
                file.clone(),
                name.clone(),
            ));
        }
    }
    Ok(found)
}

const CFG_OF: [&str; 2] = [".cfg with it for the water", ".cfg that bends the picture"];

fn named(node: &Node, into: &mut Vec<String>) {
    let own = node.value("filename");
    if own.to_lowercase().ends_with(".rdp") {
        into.push(own.into());
    }
    node.children.iter().for_each(|own| named(own, into));
}

fn numbers<'a>(node: &'a Node, into: &mut Vec<&'a str>) {
    into.extend([node.value("shaderid")].into_iter().filter(|own| !own.is_empty()));
    node.children.iter().for_each(|own| numbers(own, into));
}

/// The sheets of a .rdm on the finest level.
fn sheets(game: &Game, file: &str, rules: &Rules) -> Result<Vec<Sheet>, String> {
    let model = rdm::read(&game.bytes(file)?, false).map_err(|why| format!("{why:?}"))?;
    let marks = (&rules.marks, rules.tears.most);
    let of = |own: &rdm::Mesh| {
        let points: Vec<_> = own.positions.iter().map(|own| own.map(f64::from)).collect();
        Sheet::of(&points, own.indices.as_chunks().0, &own.colors, &rules.limits(), marks)
    };
    let has_colors = |own: &&rdm::Mesh| own.colors.len() >= own.positions.len();
    let all = model.meshes.iter().filter(has_colors).map(of);
    Ok(all.filter(|own| own.pinned.len() < own.rest.len()).collect())
}

fn cloth(game: &Game) -> Result<Found, String> {
    let rules = Rules::read(game).ok_or("NOT FOUND: the numbers of cloth in the exe")?;
    let mut found = Found::default();
    let mut known: HashMap<String, Result<Rc<Vec<Sheet>>, String>> = HashMap::new();
    let random = &|| 0;
    let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random };
    for file in shipped(game, ".cfg") {
        let Ok(bytes) = game.bytes(&file) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        if !text.contains("<Clothes>") || Node::read(&text).entries("clothes", "CLOTH").count() == 0
        {
            continue;
        }
        found.counts(".cfg with cloth");
        // Its copies in other files are the same cloth again.
        let mut seen = HashSet::new();
        for part in parts(&file, &wish, game).all {
            let is_own = part.kind == Kind::Cloth && part.cfg == file && seen.insert(part.entry);
            let Some(says) = part.sheet.filter(|_| is_own) else { continue };
            found.counts("cloths");
            let own = known.entry(part.mesh.clone());
            let own = own.or_insert_with(|| sheets(game, &part.mesh, &rules).map(Rc::new));
            let own = match own {
                Ok(own) => Rc::clone(own),
                Err(why) => {
                    found.wrong("mesh cannot be read", &file, format!("{}: {why}", part.mesh));
                    continue;
                }
            };
            if own.is_empty() {
                found.counts("cloths that hang still: no colours, or nothing is free");
            }
            for sheet in &*own {
                let stands = carry(&part.place);
                let Some(mut moving) = Moving::of(sheet, &says, &stands, &rules, false) else {
                    found.wrong("cannot move", &file, part.mesh.clone());
                    continue;
                };
                found.counts("meshes stepped");
                let before = moving.particles().to_vec();
                (0..PICTURES).for_each(|_| moving.step(PICTURE, WIND, None));
                let away = |at: usize| {
                    let own = [0, 1, 2].map(|axis| moving.particles()[at][axis] - before[at][axis]);
                    own.iter().map(|own| own * own).sum::<f64>().sqrt()
                };
                let held = sheet.pinned.iter().map(|&at| away(at as usize)).fold(0.0, f64::max);
                if (0..before.len()).any(|at| !away(at).is_finite()) {
                    found.wrong("goes beyond all numbers", &file, part.mesh.clone());
                } else if held > HELD && !says.shapes.is_empty() {
                    // The masts come after the pins in a step of the engine, and push what is held as well.
                    found.counts("meshes whose held corners a mast pushes");
                } else if held > HELD {
                    let what = format!("{}: by {held:.4} m", part.mesh);
                    found.wrong("what is held moves", &file, what);
                }
                if moving.resets > 0 {
                    let what = format!("{}: {} times", part.mesh, moving.resets);
                    found.wrong("began anew", &file, what);
                }
                if (0..before.len()).any(|at| away(at) > HELD) {
                    found.counts("meshes that the wind moves");
                }
            }
        }
    }
    Ok(found)
}

/// Try *what* with the game in that *folder*, and write a line for each trouble into the file *out*.
pub fn write(what: &str, folder: &Path, out: &Path) -> Result<String, String> {
    let game = Game::open(folder)?;
    let mut found = match what {
        "meshes" => meshes(&game),
        "materials" => materials(&game),
        "cloth" => cloth(&game)?,
        "effects" => effects(&game)?,
        _ => return Err(format!("{what}: there are meshes, materials, cloth and effects")),
    };
    found.rows.sort();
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
    let _ = writeln!(told, "what is wrong: {}", found.rows.len());
    for (what, many) in &kinds {
        let _ = writeln!(told, "{many:7} {what}");
    }
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mesh_with_a_corner_too_far_is_told() {
        let mut own = rdm::Mesh {
            positions: vec![[0.0; 3]; 3],
            indices: vec![0, 1, 2],
            ..Default::default()
        };
        assert_eq!(faults(&own), None);
        own.indices[2] = 3;
        assert!(faults(&own).is_some());
    }

    #[test]
    fn an_entry_that_nobody_draws_is_told() {
        let text = "<Config><A><Config><ConfigType>OTHER</ConfigType><FileName>a.rdm</FileName></Config>\
                    <Config><ConfigType>MODEL</ConfigType><FileName>b.rdm</FileName></Config></A></Config>";
        let mut found = Found::default();
        entries(&Node::read(text), "x.cfg", &mut found);
        assert_eq!(found.rows.len(), 1);
    }
}
