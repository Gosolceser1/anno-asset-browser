//! A model of a game as one GLB file (glTF 2.0) that stands for itself: every part of a .cfg where it stands, its
//! joints, the clip that it plays at first, and its materials with their pictures. The twin of `export_glb` of the
//! browser and of app/package_glb.py, app/glb_materials.py and app/glb_animation.py.
//!
//! CLOSE: glTF has no word for much that the shaders of the games do. Not in the file, and told where it is met:
//! - the ways that people walk (they stand where they are at first and move on the spot), a second clip of a sequence,
//!   what is there only at night (it is the model by day), when what comes and goes is there, effects;
//! - lamps shine as at night, by the rules of glTF (shines.rs);
//! - only for Blender, in the extras (blends.rs): colours of palettes, layers of a ground, edges that fade;
//! - also for Blender: what the corners say of wind and ground (`shapes::SAID`), and the wind (breeze.rs);
//! - counted by kind (unsaid.rs): second layers, wind, ripples, water, what glows at night (named in the extras).
pub mod any;
mod blends;
mod bones;
mod breeze;
mod comes;
mod cuts;
mod depth;
mod glb;
mod ground;
pub mod images;
pub mod jpeg;
mod looks;
pub mod opened;
mod overlaid;
mod owned;
pub mod patched;
mod pictures;
#[cfg(test)]
mod read_back;
mod rounds;
mod shapes;
mod shines;
mod smoke;
mod unsaid;
mod walks;
mod windows;

use std::collections::HashMap;
use std::fs;
use std::ops::RangeInclusive;
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

use anno_files::animation::{self, Animations};
use anno_files::catalogue;
use anno_files::cfg::{Node as Entries, Place};
use anno_files::clip::Clip;
use anno_files::daylight::Hour;
use anno_files::game::{Game, Which};
use anno_files::gate;
use anno_files::ground::Stands;
use anno_files::holes::Cutout;
use anno_files::json::Json;
use anno_files::lamp_light;
use anno_files::level_materials;
use anno_files::material::{Alpha, Dye, Material};
use anno_files::parts::{Around, Hung, Kind, Part, Parts, Person, Wish, whole};
use anno_files::rdm::{self, Model};
use anno_files::sequence::{Play, Sequences};
use anno_files::skeleton::{Layer, Matrix, Rule, Skeleton, joint_of};
use anno_files::tone::Tone;
use anno_files::turning::{Moves, Rules};
use anno_render::matrix::{back, times};

use bones::{Bones, Held, Playing};
use glb::{Glb, Node, object};
use pictures::Pictures;
use smoke::Smoke;

/// The games see their models from the other side: x runs the other way.
#[rustfmt::skip]
const MIRROR: Matrix =
    [-1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

/// What is wanted.
pub struct Order<'a> {
    /// A .cfg, or a lone .rdm, by its name in the archives.
    pub name: &'a str,
    /// The sequence that it plays; None: its own first one.
    pub starts: Option<i64>,
    /// Without one: `Play::preferred`.
    pub preferred: Vec<RangeInclusive<i64>>,
    /// What stands on it beside the entries of its own file, and who is there.
    pub around: Around<'a>,
    /// What makes the parts of the file instead: several objects, or one of its models.
    pub parts: Option<&'a dyn Fn() -> Parts>,
    /// Any number (`parts::Wish::random`).
    pub random: &'a dyn Fn() -> u32,
    /// No side of a picture is longer: the largest shipped size that fits is taken. None: the largest there is.
    pub side: Option<u32>,
    /// What lies on the ground beside the parts.
    pub flats: &'a [Flat],
    /// Meshes that no file has, by the name that the parts call them by.
    pub meshes: &'a [(String, Rc<Model>)],
}

/// Pictures on the ground that belong to no .cfg of an object: all tiles of one street.
pub struct Flat {
    /// The .cfg that has the material.
    pub cfg: String,
    pub material: Material,
    pub mesh: Model,
    /// The size of the *mesh* in metres.
    pub scale: [f64; 3],
}

/// How far it is: so many of all parts are in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub done: usize,
    pub all: usize,
}

#[derive(Debug, Default)]
pub struct Report {
    /// Parts that stand in the file, and how many there are without those that only cut a hole.
    pub placed: usize,
    pub all: usize,
    pub pictures: usize,
    pub materials: usize,
    pub is_animated: bool,
    /// Animations beside the one that the file opens with.
    pub movements: usize,
    /// Of the file.
    pub bytes: usize,
    /// What is not in the file, each once.
    pub left_out: Vec<String>,
}

/// Whether the *part* only cuts a hole into ground or water: nothing of it is seen.
fn is_hole(part: &Part) -> bool {
    !part.materials.is_empty() && part.materials.iter().all(|own| own.alpha == Alpha::Cut)
}

/// The file name that the browser proposes for *name*.
pub fn proposed(name: &str) -> String {
    let own = name.rsplit('/').next().unwrap_or(name);
    let (stem, ending) = own.rsplit_once('.').unwrap_or((own, ""));
    if ending.eq_ignore_ascii_case("cfg") {
        format!("{stem}_complete.glb")
    } else {
        format!("{stem}.glb")
    }
}

/// Write what the *order* wants to the file *to*: all of it or, when it fails or is stopped, nothing.
pub fn write(
    game: &Game,
    order: &Order,
    to: &Path,
    stop: &AtomicBool,
    told: impl FnMut(Progress),
) -> Result<Report, String> {
    let (bytes, report) = made(game, order, stop, told)?;
    let place = |why: std::io::Error| format!("{}: {why}", to.display());
    let mut name = to.file_name().ok_or("no file is named")?.to_owned();
    name.push(format!(".{}.part", std::process::id()));
    let part = to.with_file_name(name);
    let done = fs::write(&part, &bytes).and_then(|()| fs::rename(&part, to));
    done.inspect_err(|_| drop(fs::remove_file(&part))).map_err(place)?;
    Ok(report)
}

/// The bytes of such a file.
pub fn made(
    game: &Game,
    order: &Order,
    stop: &AtomicBool,
    mut told: impl FnMut(Progress),
) -> Result<(Vec<u8>, Report), String> {
    let mut own = Maker::new(game, order);
    let mut roots = Vec::new();
    if order.name.to_lowercase().ends_with(".cfg") {
        roots = own.parts(order, stop, &mut told)?;
    } else {
        let mesh = own.model(order.name)?;
        own.report.all = 1;
        // It names no materials itself: the same as in the window.
        let dressed = anno_files::lone::dressed(order.name, &mesh, game);
        let materials = dressed.map(|own| own.materials);
        let of = (order.name, "");
        if let Some((node, _)) = own.stand(&mesh, order.name, materials.as_deref(), None, of) {
            roots.push(node);
            own.report.placed = 1;
        }
    }
    if own.report.placed == 0 {
        let why = own.report.left_out.first().map_or("it has no triangles", String::as_str);
        return Err(format!("{}: nothing to write: {why}", order.name));
    }
    let name = own.file_name(order.name);
    // The name by which app/blender_rock_stone.py knows that the sides are changed.
    let extras = vec![("annoRdaMirrorX".to_owned(), true.into())];
    own.glb.nodes.push(Node {
        name,
        matrix: Some(MIRROR),
        children: roots,
        extras,
        ..Node::default()
    });
    let root = own.glb.nodes.len() - 1;
    let mut nights = Vec::new();
    if !own.nights.is_empty() {
        nights.push(own.glb.nodes.len());
        own.glb.nodes.push(Node {
            name: "By night".into(),
            matrix: Some(MIRROR),
            children: std::mem::take(&mut own.nights),
            ..Node::default()
        });
    }

    let Maker { mut glb, mut pictures, mut report, materials, smoke, .. } = own;
    let each: Vec<&Material> = materials.iter().map(|own| &own.0).collect();
    let wind = breeze::told(game, order.name, (&each, smoke.is_some()), &mut pictures, &mut glb);
    let wind = wind.unwrap_or_else(|why| {
        report.left_out.push(format!("nothing moves in the wind: {why}"));
        None
    });
    let night = windows::told(game, order.name, &each).unwrap_or_else(|why| {
        report.left_out.push(format!("no window shines by night: {why}"));
        None
    });
    let relief = depth::told(game, &each).unwrap_or_else(|why| {
        report.left_out.push(format!("no surface has its depth: {why}"));
        None
    });
    let second = overlaid::told(game, &each).unwrap_or_else(|why| {
        report.left_out.push(format!("no second picture over the first: {why}"));
        None
    });
    let changes = overlaid::changes(game, &each).unwrap_or_else(|why| {
        report.left_out.push(format!("pictures that change stay at their first one: {why}"));
        None
    });
    let rooms = overlaid::rooms(game, &each, &mut pictures, &mut glb).unwrap_or_else(|why| {
        report.left_out.push(format!("no rooms behind windows: {why}"));
        None
    });
    report.pictures = pictures.count();
    report.materials = glb.materials.len();
    report.is_animated = glb.is_moved();
    report.left_out.extend(pictures.problems);
    report.left_out.extend(unsaid::told(materials.iter().map(|own| &own.0)));
    let mut known = std::collections::HashSet::new();
    report.left_out.retain(|own| known.insert(own.clone()));
    let which = if game.which == Which::Anno1800 { "Anno 1800" } else { "Anno 117" };
    let mut extras =
        vec![("game".to_owned(), which.into()), ("source".to_owned(), order.name.into())];
    let rules: Vec<_> = [
        ("wind", wind),
        ("night", night),
        ("relief", relief),
        ("second", second),
        ("rooms", rooms),
        ("changes", changes),
        ("smoke", smoke),
    ]
    .into_iter()
    .filter_map(|(name, own)| Some((name.to_owned(), own?)))
    .collect();
    if !rules.is_empty() {
        extras.push(("annoRda".to_owned(), Json::Object(rules)));
    }
    let about = object([
        ("version", "2.0".into()),
        ("generator", "Anno Asset Browser".into()),
        ("extras", Json::Object(extras)),
    ]);
    let bytes = glb.file(&[root], &nights, "sequence", about)?;
    report.bytes = bytes.len();
    Ok((bytes, report))
}

/// A part that is in the file.
struct Standing {
    node: usize,
    held: Option<Held>,
    mesh: Rc<Model>,
    /// Where it stands before anything moves.
    place: Matrix,
    is_of_night: bool,
}

/// A mesh by its name, the numbers of its materials and whether joints hold it.
type MeshKey = (String, Vec<Option<usize>>, bool);

struct Maker<'a> {
    game: &'a Game,
    animations: Option<Animations>,
    /// How parts turn by themselves.
    turning: Option<Rules>,
    models: HashMap<String, Result<Rc<Model>, String>>,
    files: HashMap<String, Option<Rc<(Entries, Sequences)>>>,
    clips: HashMap<String, Option<Rc<Clip>>>,
    glb: Glb,
    bones: Bones,
    pictures: Pictures<'a>,
    /// Each with the number of the colours that it took.
    /// The last: where the logo of a cloth lies (`Pictures::places`).
    materials: Vec<(Material, u32, usize, String)>,
    /// Their corners in the file, by the name, whether joints hold them and the slots that are not drawn.
    corners: HashMap<(String, bool, Vec<usize>), Rc<Vec<shapes::Piece>>>,
    /// What chooses the colours of the part that is written now.
    roll: u32,
    /// Meshes in the file.
    meshes: HashMap<MeshKey, Option<usize>>,
    random: &'a dyn Fn() -> u32,
    /// What the file says of smoke and fire.
    smoke: Option<Json>,
    /// What stands there only by night.
    nights: Vec<usize>,
    /// What is cut out of the ground.
    holes: Vec<Cutout>,
    /// The node that carries each person, and what brings a place on the object into it.
    walkers: HashMap<usize, (usize, Matrix)>,
    report: Report,
}

impl<'a> Maker<'a> {
    fn new(game: &'a Game, order: &Order<'a>) -> Self {
        let mut report = Report::default();
        let animations = Animations::open(game)
            .map_err(|why| {
                report.left_out.push(format!("NOT FOUND: how the game plays animations: {why}"))
            })
            .ok();
        let turning =
            Rules::read(game).map_err(|why| report.left_out.push(format!("NOT FOUND: {why}"))).ok();
        let models = order.meshes.iter().map(|own| (own.0.to_lowercase(), Ok(own.1.clone())));
        Self {
            game,
            animations,
            turning,
            models: models.collect(),
            files: HashMap::new(),
            smoke: None,
            nights: Vec::new(),
            holes: Vec::new(),
            walkers: HashMap::new(),
            clips: HashMap::new(),
            glb: Glb::default(),
            bones: Bones::default(),
            pictures: Pictures::new(game, order.side.unwrap_or(u32::MAX)),
            materials: Vec::new(),
            corners: HashMap::new(),
            roll: (order.random)(),
            meshes: HashMap::new(),
            random: order.random,
            report,
        }
    }

    fn file_name(&self, name: &str) -> String {
        let own = name.rsplit('/').next().unwrap_or(name);
        own.rsplit_once('.').map_or(own, |own| own.0).to_owned()
    }

    fn miss(&mut self, what: String) {
        self.report.left_out.push(what);
    }

    fn model(&mut self, name: &str) -> Result<Rc<Model>, String> {
        let game = self.game;
        let read = || {
            // The second places on the textures come with the pieces.
            let own =
                rdm::read(&game.bytes(name)?, true).map_err(|why| format!("{name}: {why}"))?;
            Ok(Rc::new(own))
        };
        self.models.entry(name.to_lowercase()).or_insert_with(read).clone()
    }

    /// The holes in the ground that stay open.
    fn cut_by(&mut self, all: &[Part]) -> Vec<Cutout> {
        let mut found = Vec::new();
        for part in all.iter().filter(|own| cuts::is_any(own)) {
            if cuts::stays(part) {
                // One that cannot be read is told when its turn comes.
                found.extend(self.model(&part.mesh).iter().flat_map(|own| cuts::of(part, own)));
            } else {
                self.miss(format!("{}: the hole that it cuts at times, or as it moves", part.mesh));
            }
        }
        found
    }

    /// Whether nothing of a picture on the ground is left between the holes.
    fn is_swallowed(&self, part: &Part) -> bool {
        cuts::square(part, &self.holes).is_some_and(|own| own.meshes[0].indices.is_empty())
    }

    fn file(&mut self, cfg: &str) -> Option<Rc<(Entries, Sequences)>> {
        let game = self.game;
        let read = || {
            let root = Entries::read(&String::from_utf8_lossy(&game.bytes(cfg).ok()?));
            let sequences = Sequences::read(&root);
            Some(Rc::new((root, sequences)))
        };
        self.files.entry(cfg.to_lowercase()).or_insert_with(read).clone()
    }

    /// All parts of a .cfg: the nodes that hang on no other.
    fn parts(
        &mut self,
        order: &Order,
        stop: &AtomicBool,
        told: &mut dyn FnMut(Progress),
    ) -> Result<Vec<usize>, String> {
        let preferred = order.preferred.clone();
        let play = Play { sequence: order.starts, preferred, ..Play::default() };
        let wish = Wish { play, variant: 0, ground: 0.0, random: order.random };
        let found = match order.parts {
            Some(own) => own(),
            None => whole(order.name, &order.around, &wish, self.game),
        };
        self.report.all = found.all.len();
        found.missing.iter().for_each(|own| self.miss(format!("NOT FOUND: {own}")));
        found.not_drawn.iter().for_each(|own| self.miss(format!("NOT DRAWN: {own}")));
        if found.unread_lamps > 0 {
            self.miss(format!("NOT FOUND: what {} lamps leave out", found.unread_lamps));
        }
        if found.tinted > 0 {
            self.miss(format!("{} figures of a crowd with a colour of their own", found.tinted));
        }
        // What hangs on a joint comes after what has it.
        let mut order_of: Vec<usize> = (0..found.all.len()).collect();
        let deep = |mut at: usize| {
            let mut deep = 0;
            while let Some(host) = found.all[at].hung.last().and_then(|own| own.host) {
                (at, deep) = (host, deep + 1);
                if deep > found.all.len() {
                    break; // they hang on each other
                }
            }
            deep
        };
        order_of.sort_by_cached_key(|&at| deep(at));
        let lowered = ground::lowered(&found.all);
        self.holes = self.cut_by(&found.all);
        let (day, night) = (Hour::plain(false), Hour::plain(true));
        let is_of = |slices: &[i64], hour: &Hour| slices.iter().all(|&own| hour.shows(own));
        let mut standing: HashMap<usize, Standing> = HashMap::new();
        let mut roots = Vec::new();
        for (done, number) in order_of.into_iter().enumerate() {
            if stop.load(Ordering::Relaxed) {
                return Err("stopped".into());
            }
            told(Progress { done, all: found.all.len() });
            let part = &found.all[number];
            // By night alone: a scene of its own, or without size by day if it hangs on something that is there then.
            let is_of_night = !part.time_slices.iter().all(|&own| day.shows(own));
            if is_of_night && !is_of(&part.time_slices, &night) {
                self.miss(format!("{}: it is not there by day", part.cfg));
                continue;
            }
            let is_there = |own: &gate::Shown| f64::from(own.color[3] > 0.0 && own.scale > 0.0);
            let comes = comes::of(&part.gates, &day, is_there);
            if part.comes_and_goes && comes.is_none() {
                self.miss(format!("{}: when it comes and goes", part.mesh));
            }
            let person = found.people.iter().find(|own| own.parts.contains(&number));
            let sequence = person.and_then(|own| own.actor.timeline.clip(0.0).0).or(part.sequence);
            let hosts =
                part.hung.last().and_then(|own| own.host).and_then(|own| standing.get(&own));
            let is_by_day = hosts.is_some_and(|own| !own.is_of_night);
            let host = match part.hung.last() {
                None => None,
                Some(hung) => {
                    let Some(own) = self.hangs(hung, &part.place.matrix(), &standing) else {
                        self.miss(format!(
                            "{}: the joint that it hangs on is not there",
                            part.mesh
                        ));
                        continue;
                    };
                    Some(own)
                }
            };
            let Some((node, held, mesh)) = self.part(part, sequence) else {
                // A hole is told as one and left out on purpose. One whose mesh cannot be read has failed.
                let is_left_out = if part.kind == Kind::Decal {
                    self.is_swallowed(part)
                } else {
                    is_hole(part) && self.model(&part.mesh).is_ok()
                };
                self.report.all -= usize::from(is_left_out);
                continue;
            };
            let (outer, stands) = self.turned(part, node);
            let place = match host {
                Some((host, out, place)) => {
                    let outer = if outer == node {
                        self.glb.nodes[node].matrix = Some(times(&out, &stands));
                        node
                    } else {
                        self.glb.nodes[node].matrix = Some(stands);
                        self.glb.nodes.push(Node {
                            name: format!("{} holds", self.file_name(&part.mesh)),
                            matrix: Some(out),
                            children: vec![outer],
                            ..Node::default()
                        });
                        self.glb.nodes.len() - 1
                    };
                    let holds = if is_of_night && is_by_day { self.hides(outer) } else { outer };
                    self.glb.nodes[host].children.push(holds);
                    place
                }
                None => {
                    let mut stands = stands;
                    stands[13] -= lowered[number];
                    let who = found.people.iter().position(|own| own.parts.contains(&number));
                    if let Some(who) = who {
                        let person = &found.people[who];
                        let known = self.walkers.get(&who).copied();
                        let own = known
                            .unwrap_or_else(|| self.walker(who, person, is_of_night, &mut roots));
                        // Their node stands where they are put at first.
                        stands = times(&own.1, &stands);
                        self.glb.nodes[own.0].children.push(outer);
                    } else {
                        if is_of_night { &mut self.nights } else { &mut roots }.push(outer);
                    }
                    self.glb.nodes[node].matrix = Some(stands);
                    part.place.matrix()
                }
            };
            if let Some(own) = comes {
                self.glb.comes(outer, own.told());
            }
            self.report.placed += 1;
            standing.insert(number, Standing { node, held, mesh, place, is_of_night });
        }
        self.flats(order.flats, lowered.iter().copied().fold(0.0, f64::max), &mut roots);
        self.others(order, &found, &standing);
        self.steps(&found, &standing);
        self.lamps(&found, &standing, &mut roots);
        self.smokes(&found, &standing, &mut roots);
        told(Progress { done: found.all.len(), all: found.all.len() });
        Ok(roots)
    }

    /// Under all pictures that belong to objects, which go down as far as *lowest*.
    fn flats(&mut self, all: &[Flat], lowest: f64, roots: &mut Vec<usize>) {
        for own in all {
            self.report.all += 1;
            let name = format!("street of {}", own.cfg);
            let mesh = Rc::new(own.mesh.clone());
            let materials = std::slice::from_ref(&own.material);
            // Two of the same street are two shapes.
            let pose = format!("street {}", roots.len());
            let of = (own.cfg.as_str(), pose.as_str());
            let Some((node, _)) = self.stand(&mesh, &name, Some(materials), None, of) else {
                continue;
            };
            let place = Place {
                position: [0.0, -ground::below(lowest), 0.0],
                scale: own.scale,
                ..Place::default()
            };
            self.glb.nodes[node].matrix = Some(place.matrix());
            self.report.placed += 1;
            roots.push(node);
        }
    }

    /// The node that carries a *person*, and what brings a place on the object into it.
    fn walker(
        &mut self,
        who: usize,
        person: &Person,
        is_of_night: bool,
        roots: &mut Vec<usize>,
    ) -> (usize, Matrix) {
        let start = person.actor.place.matrix();
        let first = self.glb.nodes.len();
        let said = walks::told(&person.actor.timeline, steps_of);
        self.glb.nodes.push(Node {
            name: format!("person {}", person.actor.dummy),
            matrix: Some(person.owner.matrix()),
            children: vec![first + 1],
            ..Node::default()
        });
        let said = object([("node", (first + 1).into()), ("walks", said)]);
        self.glb.nodes.push(Node {
            name: format!("way of {}", person.actor.dummy),
            matrix: Some(start),
            extras: vec![("annoRda".into(), said)],
            ..Node::default()
        });
        if is_of_night { &mut self.nights } else { roots }.push(first);
        let into = back(&times(&person.owner.matrix(), &start))
            .unwrap_or_else(|| Place::default().matrix());
        self.walkers.insert(who, (first + 1, into));
        (first + 1, into)
    }

    /// What people do on their way, each as an animation of its own that all who do it have.
    fn steps(&mut self, found: &Parts, standing: &HashMap<usize, Standing>) {
        let mut all: Vec<(i64, usize)> = Vec::new();
        for person in &found.people {
            let own = person.actor.timeline.sequences();
            all.extend(own.iter().flat_map(|&own| person.parts.clone().map(move |at| (own, at))));
        }
        all.sort_unstable();
        let mut unlike = 0;
        for (sequence, number) in all {
            let Some(own) = standing.get(&number) else { continue };
            let Some(held) = &own.held else { continue };
            let part = &found.all[number];
            let Some(playing) = self.playing(part, &own.mesh, Some(sequence)) else { continue };
            if !Bones::fits(held, &own.mesh, &playing) {
                unlike += 1;
                continue;
            }
            self.glb.begins(&steps_of(sequence));
            self.bones.moves(held, &part.mesh, &playing, &mut self.glb);
        }
        self.glb.ends();
        if unlike > 0 {
            self.miss(format!("{unlike} movements of people that put the joints on others"));
        }
    }

    /// Everything else that the object can do, each as an animation of its own. Who starts a sequence in the games does it
    /// in each file mounted on the object, by its number (`Sequences::handed`). Of several objects in one file only the
    /// first movements are there, and people keep to theirs.
    fn others(&mut self, order: &Order, found: &Parts, standing: &HashMap<usize, Standing>) {
        let Some(own) = self.file(order.name) else { return };
        if found.all.iter().any(|own| own.object > 0) {
            return;
        }
        let is_person = |number: &usize| found.people.iter().any(|own| own.parts.contains(number));
        let held = |own: &Standing| own.held.is_some();
        let mut numbers: Vec<_> = standing
            .iter()
            .filter(|own| held(own.1) && !is_person(own.0))
            .map(|own| *own.0)
            .collect();
        if own.1.all.is_empty() || numbers.is_empty() {
            return;
        }
        numbers.sort_unstable();
        let names = match self.game.which {
            Which::Anno1800 => self
                .game
                .bytes(catalogue::sources(Which::Anno1800).assets)
                .map_or(Vec::new(), |raw| catalogue::sequence_ids(&raw)),
            Which::Anno117 => Vec::new(), // its assets have none
        };
        let mut unlike = 0;
        for sequence in own.1.all.iter().map(|own| own.id) {
            let name = names.iter().find(|own| own.1 == sequence);
            let name = name.map_or(sequence.to_string(), |own| format!("{sequence} {}", own.0));
            self.glb.begins(&name);
            for number in &numbers {
                let (part, own) = (&found.all[*number], &standing[number]);
                if part.sequence == Some(sequence) {
                    continue; // the file opens with it
                }
                let Some(playing) = self.playing(part, &own.mesh, Some(sequence)) else { continue };
                let Some(held) = &own.held else { continue };
                if Bones::fits(held, &own.mesh, &playing) {
                    self.bones.moves(held, &part.mesh, &playing, &mut self.glb);
                } else {
                    unlike += 1;
                }
            }
        }
        self.glb.ends();
        self.report.movements = self.glb.others();
        if unlike > 0 {
            self.miss(format!("{unlike} further movements that put the joints on others"));
        }
    }

    /// What smokes and burns, for Blender: a node for each, at its place or on its joint.
    fn smokes(
        &mut self,
        found: &Parts,
        standing: &HashMap<usize, Standing>,
        roots: &mut Vec<usize>,
    ) {
        if found.effects.is_empty() {
            return;
        }
        let mut smoke = Smoke::new(self.game);
        let mut lost = 0;
        for (number, own) in found.effects.iter().enumerate() {
            // What somebody has with them goes along, if it is not there only at times.
            let mut carrier = None;
            let whose = found.people.iter().enumerate().find_map(|(who, own)| {
                let mut all = own.effects.iter();
                all.find(|own| own.0 == number).map(|runs| (who, own, &runs.1))
            });
            if let Some((who, person, runs)) = whose {
                carrier = self.walkers.get(&who).copied();
                if carrier.is_none() || !walks::is_always(&person.actor.timeline, runs) {
                    lost += 1;
                    continue;
                }
            }
            let place = own.place.matrix();
            let (host, place) = match own.hung.last() {
                None => match carrier {
                    Some((node, into)) => (Some(node), times(&into, &place)),
                    None => (None, place),
                },
                Some(hung) => match self.hangs(hung, &place, standing) {
                    Some((node, out, _)) => (Some(node), times(&out, &place)),
                    None => {
                        self.miss(format!(
                            "{}: the joint that smoke hangs on is not there",
                            own.cfg
                        ));
                        continue;
                    }
                },
            };
            let runs = smoke.of(own, self.game, &mut self.pictures, &mut self.glb);
            if runs.is_empty() {
                continue;
            }
            let node = self.glb.nodes.len();
            let said = object([("node", node.into()), ("smoke", Json::List(runs))]);
            self.glb.nodes.push(Node {
                name: format!("smoke {}", own.file.rsplit('/').next().unwrap_or(&own.file)),
                matrix: Some(place),
                extras: vec![("annoRda".into(), said)],
                ..Node::default()
            });
            host.map_or(&mut *roots, |host| &mut self.glb.nodes[host].children).push(node);
        }
        self.smoke = smoke.told();
        self.report.left_out.append(&mut smoke.problems);
        if lost > 0 {
            self.miss(format!("{lost} effects of particles that people have with them at times"));
        }
    }

    /// The *lamps*, each at its place or on its joint.
    fn lamps(
        &mut self,
        found: &Parts,
        standing: &HashMap<usize, Standing>,
        roots: &mut Vec<usize>,
    ) {
        if found.lamps.is_empty() {
            return;
        }
        let rules = match lamp_light::Rules::read(self.game) {
            Ok(rules) => rules,
            Err(why) => return self.miss(format!("NOT FOUND, no lamp is there: {why}")),
        };
        for (number, lamp) in found.lamps.iter().enumerate() {
            let own = lamp.place.matrix();
            let has = |own: &Person| own.lamps.iter().any(|own| own.0 == number);
            let who = found.people.iter().position(has);
            let (host, out, place) = match lamp.hung.last() {
                None => match who.and_then(|own| self.walkers.get(&own)) {
                    Some((node, into)) => (Some(*node), times(into, &own), own),
                    None => (None, own, own),
                },
                Some(hung) => {
                    let Some((node, out, place)) = self.hangs(hung, &own, standing) else {
                        self.miss(format!(
                            "{}: the joint that a lamp hangs on is not there",
                            lamp.cfg
                        ));
                        continue;
                    };
                    (Some(node), times(&out, &own), place)
                }
            };
            let scale = sizes(&place).into_iter().fold(0.0, f64::max);
            match shines::lamp(lamp, scale, &rules, self.game) {
                Err(why) => self.miss(format!("{}: {why}", lamp.cfg)),
                Ok(None) => {
                    self.miss(format!("{}: a lamp that lights nothing around it", lamp.cfg))
                }
                Ok(Some((json, comes))) => {
                    let number = self.glb.lamp(json);
                    self.glb.nodes.push(Node {
                        name: format!("lamp {}", lamp.name),
                        matrix: Some(shines::stands(&out)),
                        lamp: Some(number),
                        ..Node::default()
                    });
                    let node = self.glb.nodes.len() - 1;
                    if let Some(own) = comes {
                        self.glb.comes(node, own.told());
                    }
                    host.map_or(&mut *roots, |host| &mut self.glb.nodes[host].children).push(node);
                }
            }
        }
    }

    /// On what something hangs that stands at *place*: the node of the joint, what stands between it and that node, and
    /// where it is before anything moves. None: the joint is not there.
    fn hangs(
        &self,
        hung: &Hung,
        place: &Matrix,
        standing: &HashMap<usize, Standing>,
    ) -> Option<(usize, Matrix, Matrix)> {
        let host = standing.get(&hung.host?)?;
        let joint = joint_of(&host.mesh, &hung.joint)?;
        let parent = hung.parent.matrix();
        let out = back(&parent)?;
        let there = times(&host.place, &bones::bind(&host.mesh, joint));
        // It takes the place and the turn of the joint, not how large its model is.
        let (wanted, is) = (sizes(&parent), sizes(&there));
        let mut size = [0.0; 16];
        (0..3).for_each(|axis| size[5 * axis] = wanted[axis] / is[axis].max(f64::MIN_POSITIVE));
        size[15] = 1.0;
        let out = times(&size, &out);
        let own = times(&out, place);
        let node = host.held.as_ref().map_or(host.node, |held| held.joints[joint]);
        Some((node, out, times(&there, &own)))
    }

    /// What turns the *part* by itself around its *node*: the outermost node, and where the part stands in the
    /// innermost. What turns only what holds it goes with that.
    fn turned(&mut self, part: &Part, node: usize) -> (usize, Matrix) {
        let stands = part.place.matrix();
        let stands = if part.kind == Kind::Decal { ground::with_a_height(stands) } else { stands };
        let own: Vec<_> = part.turns.iter().filter(|own| own.joints == part.hung.len()).collect();
        let Some(rules) = self.turning.filter(|_| !own.is_empty()) else { return (node, stands) };
        let (goes, others): (Vec<_>, Vec<_>) =
            own.into_iter().partition(|own| rounds::is_steady(own, &rules));
        for own in others {
            let why = match own.moves {
                Moves::Size(_) => "how it grows with the distance",
                Moves::Cases(_) => "where it stands at other times",
                Moves::Motion(_) => "how it turns at times, or to wind, sun or camera",
            };
            self.miss(format!("{}: {why}", part.mesh));
        }
        let name = self.file_name(&part.mesh);
        match rounds::add(&goes, &rules, &name, &mut self.glb) {
            None => (node, stands),
            Some(own) => {
                self.glb.nodes[own.innermost].children.push(node);
                (own.outermost, own.within(&stands))
            }
        }
    }

    /// What holds the *node* and has no size, as it is there only by night. Blender gives it its size again, in the
    /// collection of the night; a second scene of the file cannot hold what hangs on something of the first.
    fn hides(&mut self, node: usize) -> usize {
        let own = self.glb.nodes.len();
        let name = format!("{} by night", self.glb.nodes[node].name);
        let said = object([("node", own.into()), ("byNight", true.into())]);
        let extras = vec![("annoRda".to_owned(), said)];
        let children = vec![node];
        self.glb.nodes.push(Node { name, children, is_hidden: true, extras, ..Node::default() });
        own
    }

    /// Write the *part* while it plays the *sequence*: its node, which stands nowhere yet. None: it is told why.
    fn part(
        &mut self,
        part: &Part,
        sequence: Option<i64>,
    ) -> Option<(usize, Option<Held>, Rc<Model>)> {
        let cut = cuts::square(part, &self.holes);
        if self.is_swallowed(part) {
            let what = "a picture on the ground that lies whole in a hole";
            self.report.left_out.push(format!("{}: {what}", part.cfg));
            return None;
        }
        // Each lies elsewhere, so what is left of it is a shape of its own.
        let is_cut = cut.is_some();
        let (mesh, name) = match part.kind {
            Kind::Decal => {
                let whole = || Rc::new(shapes::flat_square());
                (cut.unwrap_or_else(whole), format!("decal of {}", part.cfg))
            }
            _ => match self.model(&part.mesh) {
                Ok(mesh) => (mesh, part.mesh.clone()),
                Err(why) => {
                    self.miss(why);
                    return None;
                }
            },
        };
        self.roll = (self.random)();
        let tone = Tone::of(part, self.game).unwrap_or_else(|why| {
            self.report.left_out.push(format!("NOT FOUND: {why}"));
            Tone::default()
        });
        let mut materials: Vec<Material> = part
            .materials
            .iter()
            .cloned()
            .map(|mut own| {
                let lies = anno_render::looks::is_decal(&own);
                tone.on(&mut own, lies);
                if own.logo.is_some() {
                    let what = "from behind, the logo of its owner is the wrong way round";
                    self.report.left_out.push(format!("{}: {what}", part.mesh));
                }
                // The colours of a dye are in its picture, and there the object's own has no place.
                if matches!(own.dye, Dye::Palette { .. })
                    && own.shade.take().is_some()
                    && tone.color != [1.0; 3]
                {
                    let what = "where no dye covers it, it has a colour of its own";
                    self.report.left_out.push(format!("{}: {what}", part.mesh));
                }
                own
            })
            .collect();
        if part.covers.is_some() {
            // The games leave out the part of a MODEL that has no material.
            let parts = mesh.meshes.iter().flat_map(|own| &own.groups).map(|own| own.material + 1);
            let parts = parts.max().unwrap_or(0) as usize;
            materials.resize_with(parts.max(materials.len()), level_materials::none);
        }
        let playing = if mesh.is_skinned { self.playing(part, &mesh, sequence) } else { None };
        if !part.places.is_empty() {
            return self
                .crowd((part, &materials), &mesh, &name, playing.as_ref())
                .map(|node| (node, None, mesh));
        }
        // As in the window: what joints hold or hangs on one keeps its height.
        let place = part.place.matrix();
        let stood = (!mesh.is_skinned && part.hung.is_empty())
            .then(|| {
                let stands = Stands::of(part, self.game);
                shapes::stood(&mesh, &part.materials, &place, stands, self.game.which)
            })
            .flatten();
        let pose = if stood.is_some() || is_cut {
            format!("{:?} {}", place.map(f64::to_bits), part.above_ground.to_bits())
        } else {
            String::new()
        };
        let mesh = stood.map_or(mesh, Rc::new);
        let of = (part.cfg.as_str(), pose.as_str());
        let (node, held) = self.stand(&mesh, &name, Some(&materials), playing.as_ref(), of)?;
        Some((node, held, mesh))
    }

    /// Write the *mesh* and its joints. *materials*: None for a lone mesh for which none is known. *from*: the .cfg, and
    /// what makes it another shape than its file has.
    fn stand(
        &mut self,
        mesh: &Rc<Model>,
        name: &str,
        materials: Option<&[Material]>,
        playing: Option<&Playing>,
        (from, pose): (&str, &str),
    ) -> Option<(usize, Option<Held>)> {
        let is_held = mesh.is_skinned && !mesh.skeleton.is_empty();
        let shape = self.shape(mesh, name, materials, is_held, pose)?;
        let extras =
            vec![("anno".to_owned(), object([("mesh", name.into()), ("cfg", from.into())]))];
        let label = self.file_name(name);
        if !is_held {
            self.glb.nodes.push(Node { name: label, mesh: Some(shape), extras, ..Node::default() });
            return Some((self.glb.nodes.len() - 1, None));
        }
        let held = self.bones.add(mesh, name, playing, &mut self.glb);
        let skin = Node {
            name: format!("{label} mesh"),
            mesh: Some(shape),
            skin: Some(held.skin),
            ..Node::default()
        };
        self.glb.nodes.push(skin);
        let mut children = held.roots.clone();
        children.push(self.glb.nodes.len() - 1);
        self.glb.nodes.push(Node { name: label, children, extras, ..Node::default() });
        Some((self.glb.nodes.len() - 1, Some(held)))
    }

    /// Anno 117: a figure that is drawn at many places. It stands there as its clip begins.
    fn crowd(
        &mut self,
        (part, materials): (&Part, &[Material]),
        mesh: &Model,
        name: &str,
        playing: Option<&Playing>,
    ) -> Option<usize> {
        let posed = playing.zip(Skeleton::of(mesh)).map(|(own, skeleton)| {
            let layer = Layer { clip: &own.clip, bound: &own.bound, seconds: 0.0, share: 1.0 };
            shapes::posed(mesh, &skeleton.pose(&[layer], own.rule))
        });
        let pose = playing.map_or("", |own| own.file.as_str());
        let label = self.file_name(name);
        let (first, number) = (self.glb.nodes.len(), self.roll);
        for (copy, row) in part.places.iter().enumerate() {
            // Each wears the colours of its own number (model_common.fxh, see app/src/dyes.rs).
            self.roll = number.wrapping_add(copy as u32);
            let mesh = posed.as_ref().unwrap_or(mesh);
            let shape = self.shape(mesh, name, Some(materials), false, pose)?;
            // Three rows of a matrix; here its columns are wanted.
            let own = std::array::from_fn(|at| {
                if at % 4 == 3 { 0.0 } else { f64::from(row[at % 4 * 4 + at / 4]) }
            });
            let mut own: Matrix = own;
            own[15] = 1.0;
            let node = Node {
                name: label.clone(),
                matrix: Some(own),
                mesh: Some(shape),
                ..Node::default()
            };
            self.glb.nodes.push(node);
        }
        self.miss(format!("{name}: the movement of the {} in the crowd", part.places.len()));
        let children = (first..self.glb.nodes.len()).collect();
        self.glb.nodes.push(Node { name: format!("{label} crowd"), children, ..Node::default() });
        Some(self.glb.nodes.len() - 1)
    }

    /// The number of the *mesh* with these *materials*. *pose*: what makes it another shape than the file has.
    fn shape(
        &mut self,
        mesh: &Model,
        name: &str,
        materials: Option<&[Material]>,
        is_held: bool,
        pose: &str,
    ) -> Option<usize> {
        let materials = materials.unwrap_or_default();
        let is_seen = |slot: usize| materials.get(slot).is_none_or(|own| own.alpha != Alpha::Cut);
        let numbers: Vec<Option<usize>> = (0..materials.len())
            .map(|slot| {
                is_seen(slot).then(|| {
                    let own = &materials[slot];
                    let places = own
                        .logo
                        .as_ref()
                        .map_or(String::new(), |_| format!("{name}, material {slot}"));
                    if !places.is_empty() && !self.pictures.places.contains_key(&places) {
                        let all = owned::triangles(&mesh.meshes, slot);
                        self.pictures.places.insert(places.clone(), all);
                    }
                    self.material(own, &places)
                })
            })
            .collect();
        let key = (format!("{}|{pose}", name.to_lowercase()), numbers.clone(), is_held);
        if let Some(&own) = self.meshes.get(&key) {
            return own;
        }
        let hidden: Vec<usize> = (0..materials.len()).filter(|&slot| !is_seen(slot)).collect();
        let is_hole = !hidden.is_empty();
        if hidden.iter().any(|&slot| !materials[slot].cuts_ground) {
            self.report.left_out.push(format!("{name}: the hole that it cuts into water"));
        }
        let glb = &mut self.glb;
        let corners = self
            .corners
            .entry((key.0.clone(), is_held, hidden))
            .or_insert_with(|| Rc::new(shapes::pieces(mesh, is_held, is_seen, glb)))
            .clone();
        let number = |slot: usize| numbers.get(slot).copied().flatten();
        let label = self.file_name(name);
        let own = shapes::add(&corners, &label, number, &mut self.glb);
        if own.is_none() && !is_hole {
            self.miss(format!("{name}: nothing of it is drawn"));
        }
        self.meshes.insert(key, own);
        own
    }

    fn material(&mut self, own: &Material, places: &str) -> usize {
        let count = match &own.dye {
            Dye::Palette { palette: Some(palette), .. } => self.pictures.variations(palette),
            _ => (!own.colors.is_empty()).then_some(own.colors.len()),
        };
        let roll = self.roll % count.unwrap_or(1).max(1) as u32;
        let known = self
            .materials
            .iter()
            .find(|known| known.1 == roll && known.3 == places && known.0 == *own);
        if let Some((_, _, number, _)) = known {
            return *number;
        }
        own.missing.iter().for_each(|texture| {
            self.miss(format!("NOT FOUND: {texture}, a texture of {}", own.name))
        });
        let number = looks::add(own, roll, places, &mut self.pictures, &mut self.glb);
        self.materials.push((own.clone(), roll, number, places.into()));
        number
    }

    /// The clip that the *part* plays first in the *sequence*.
    fn playing(&mut self, part: &Part, mesh: &Model, sequence: Option<i64>) -> Option<Playing> {
        let file = self.file(&part.cfg)?;
        let (root, sequences) = &*file;
        let sequence = sequences.all.iter().find(|own| Some(own.id) == sequence)?;
        let skeleton = Skeleton::of(mesh)?;
        let animations = self.animations.as_ref()?;
        let rule: Rule = animations.rule(root);
        let known = animations.of(self.game, &part.cfg, root, part.entry);
        let names = animation::named(root, part.entry);
        for own in sequence.clips.iter().filter(|own| own.model == part.entry) {
            let is_shipped = known
                .get(own.animation)
                .is_none_or(|own| own.as_ref().is_none_or(|own| !own.file.is_empty()));
            let name = names.get(own.animation).copied().unwrap_or_default();
            // The files of the game leave some names empty: such a clip is none.
            if !is_shipped && !name.is_empty() {
                let what = format!("NOT FOUND: {name}, a movement of {}", part.mesh);
                self.report.left_out.push(what);
            }
        }
        let mut clips: Vec<_> = sequence
            .clips
            .iter()
            .filter(|own| own.model == part.entry)
            .filter_map(|own| Some((own.start, known.get(own.animation)?.clone()?)))
            // The games do not play one with the scale 0.
            .filter(|(_, own)| own.scale != 0.0 && !own.file.is_empty())
            .collect();
        clips.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Of those that begin together the last one wins.
        let first = clips.first()?.0;
        let count = clips.len();
        let (start, own) = clips.into_iter().rfind(|own| own.0 == first)?;
        if count > 1 {
            self.miss(format!("{}: {} more clips of its sequence", part.mesh, count - 1));
        }
        let clip = self.clip(&own.file)?;
        let bound = Rc::new(skeleton.bind(&clip)?);
        let (start, scale) = (start / sequence.speed, own.scale / sequence.speed);
        Some(Playing { file: own.file, clip, bound, rule, start, scale })
    }

    fn clip(&mut self, file: &str) -> Option<Rc<Clip>> {
        if let Some(own) = self.clips.get(file) {
            return own.clone();
        }
        let read = self.animations.as_ref()?.clip(self.game, file);
        let own = read.map_err(|why| self.report.left_out.push(why)).ok().map(Rc::new);
        self.clips.insert(file.to_owned(), own.clone());
        own
    }
}

/// What the animation is called in which people play that *sequence*.
fn steps_of(sequence: i64) -> String {
    format!("people {sequence}")
}

/// How large each side of the matrix is.
fn sizes(own: &Matrix) -> [f64; 3] {
    [0, 4, 8].map(|at| own[at].hypot(own[at + 1]).hypot(own[at + 2]))
}
