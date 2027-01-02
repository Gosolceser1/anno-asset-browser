//! What an object can play, for the player bar: its sequences ("Animation") and the states that its
//! .fc has ("State"). The twins of `_sequence_info` and `_viewer_feedback_states` in
//! app/anno_asset_browser.py and of app/sequence_names.py.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::{Range, RangeInclusive};
use std::rc::Rc;
use std::sync::Arc;

use anno_files::cfg::Node;
use anno_files::clip::Clip;
use anno_files::daylight::Hour;
use anno_files::game::{Game, Which};
use anno_files::gate::Gate;
use anno_files::markers::Markers;
use anno_files::mesh_levels::{LEVELS, shipped};
use anno_files::parts::{Kind, Part, Parts};
use anno_files::people::{Night, People, SequenceNames};
use anno_files::ruins;
use anno_files::scene::Stand;
use anno_files::sequence::{Play, Sequence, Sequences};
use anno_sound::library::{Asked, Somebody};

use crate::card_facts::CardFacts;
use crate::cast::Opening;
use crate::clock::Loop;
use crate::figure::Reads;
use crate::signs::Signs;
use crate::titles::Group;
use crate::window::say;

/// What the user picked for the object on show; None: as the game has it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Picks {
    /// Visibility conditions explicitly selected for this preview.
    pub preview: u32,
    pub sequence: Option<i64>,
    /// A number for `People::state_name`.
    pub state: Option<i64>,
    /// Only this one of `Plays::models` ("Show one model").
    pub model: Option<usize>,
    /// The detail level of all its models, 0 the finest; None: as the .cfg names them.
    pub level: Option<u8>,
    /// The asset whose parts stand on the hull that several ships of Anno 117 share.
    pub ship: Option<i64>,
    /// How high the ground under it lies, in tenths of a metre.
    pub ground: i32,
    /// As the ruin that is left of it (`as_ruin`).
    pub is_ruin: bool,
    /// What it played until this sequence was picked: a ship lets its sails out or takes them in
    /// from there. None: nothing else was picked just now.
    pub before: Option<Option<i64>>,
    /// It stands on the ground of its region (`on_ground`).
    pub on_ground: bool,
    /// Of a scene: with the trees that its buildings work on (`areas::in_scene`).
    pub area: bool,
    /// A newly arranged production chain, separate from saved and edited scenes.
    pub chain_ground: bool,
}

impl Picks {
    pub fn height(&self) -> f64 {
        f64::from(self.ground) / 10.0
    }
}

/// How far the ground under an object may be moved: the game's own limits where they are known,
/// else as far as its foundation reaches. app/ground_control.py.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    pub lowest: f64,
    pub highest: f64,
}

impl Reach {
    /// *depth*: how deep what keeps its height reaches below the object. *limits*: how far its
    /// game lets the ground fall away and rise, each None where it has no limit. None: nothing
    /// but the whole object would move.
    pub fn of(depth: f64, limits: [Option<f64>; 2]) -> Option<Self> {
        let [fall, rise] = limits.map(|own| own.unwrap_or(depth));
        ((depth * 10.0).round() > 0.0).then_some(Self { lowest: -fall, highest: rise })
    }

    /// Where the slider stands with the ground at *height*, 0 to 1.
    pub fn share(&self, height: f64) -> f64 {
        ((height - self.lowest) / (self.highest - self.lowest)).clamp(0.0, 1.0)
    }

    /// The height at that place of the slider, in tenths of a metre.
    pub fn tenths(&self, share: f64) -> i32 {
        (10.0 * (self.lowest + share * (self.highest - self.lowest))).round() as i32
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub id: i64,
    /// Its name, and how long it takes.
    pub text: String,
}

/// How the sequence runs that plays, for the hint on the time (`_animation_label` in
/// app/mesh_viewer.py).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timing {
    /// None: what plays is no sequence of the object.
    pub sequence: Option<i64>,
    pub speed: f64,
    /// Of its first clip: so many times as long.
    pub scale: f64,
    pub is_looped: bool,
}

/// Alternatives for inspecting the same object. The viewer does not choose a
/// connector cell or a wheel direction for an object outside a game session.
#[derive(Clone, Debug)]
pub struct PreviewGroup {
    pub name: String,
    pub choices: Vec<(u32, String)>,
}

impl PreviewGroup {
    pub fn select(&self, previous: u32, bit: u32) -> u32 {
        let mask = self.choices.iter().fold(0, |mask, item| mask | item.0);
        let selected = self.choices.iter().find(|item| item.0 == bit);
        (previous & !mask) | selected.map_or(0, |item| item.0)
    }

    /// Only expose conditions which the root actually uses. See the two
    /// Noria writers in ANNO117-OBJECT-CONDITION-BITS.md. Check the rotation
    /// recorded in the model itself, since a mod can change it.
    pub fn noria(
        game: &Game,
        cfg: &str,
        template: Option<&str>,
        root: &Node,
    ) -> Result<Vec<Self>, String> {
        if game.which != Which::Anno117 || template != Some("AqueductProducer") {
            return Ok(Vec::new());
        }
        let markers = Markers::read(cfg, game);
        let has = |name: &str| markers.boxes.iter().any(|marker| marker.name == name);
        if !has("aqueduct_connector") || !has("waterwheel") {
            return Ok(Vec::new());
        }
        let mut wheel = Vec::new();
        for id in ["common07", "common08"] {
            let bit = game.condition_117(id)?;
            let speed = root
                .entries("models", "MODEL")
                .find(|entry| entry.need() == bit)
                .and_then(|entry| entry.child("transformer"))
                .and_then(|steps| {
                    steps.children.iter().find(|step| step.is_type("ANIMATION_TRANSFORM"))
                })
                .and_then(|step| step.number("rotationspeed"));
            if let Some(speed) = speed.filter(|s| s.is_finite() && *s != 0.0) {
                let name = if speed > 0.0 { "Positive rotation" } else { "Negative rotation" };
                wheel.push((bit, name.to_owned()));
            }
        }
        let mut channel = Vec::new();
        for (id, name) in [("common11", "Left"), ("common10", "Middle"), ("common09", "Right")] {
            let bit = game.condition_117(id)?;
            if root.entries("files", "FILE").any(|entry| entry.need() == bit) {
                channel.push((bit, name.to_owned()));
            }
        }
        let mut mask = 0;
        for &(bit, _) in wheel.iter().chain(&channel) {
            if bit & mask != 0 {
                return Err(format!("Ambiguous render conditions for {cfg}"));
            }
            mask |= bit;
        }
        Ok([("Wheel motion", wheel), ("Channel", channel)]
            .into_iter()
            .filter(|(_, choices)| !choices.is_empty())
            .map(|(name, choices)| Self { name: name.into(), choices })
            .collect())
    }
}

#[derive(Clone, Debug, Default)]
pub struct Plays {
    pub portrait: bool,
    pub preview: Vec<PreviewGroup>,
    /// Manual scene connectivity, recomputed on the scene reader thread.
    pub rails: Option<String>,
    /// Empty: there is nothing to choose between.
    pub sequences: Vec<Choice>,
    /// The one of them that it plays of itself; None: none.
    pub usual: Option<i64>,
    pub states: Vec<Choice>,
    /// The state that is shown.
    pub state: i64,
    pub picks: Picks,
    /// What of it repeats; None: nothing of it moves on joints.
    pub loops: Option<Loop>,
    /// Seconds of the longest timeline that runs in it or in a file mounted on it; 0: none does.
    pub longest: f64,
    /// How it runs; None: no clip plays.
    pub timing: Option<Timing>,
    /// The .rdm files that the .cfg itself names, each once.
    pub models: Vec<String>,
    /// What each of `models` is, for those that share a mesh.
    pub differ: Vec<String>,
    /// The detail levels that are shipped of any of its models.
    pub levels: Vec<u8>,
    /// The ships and skins that are built on this hull; empty: there is only one.
    pub ships: Vec<Choice>,
    /// They are troops of a soldier (Anno 117), and no ships.
    pub are_troops: bool,
    /// It has a look as a ruin (`anno_files::ruins::is_shown`).
    pub has_ruin: bool,
    /// How far the ground under it can be moved; None: that would show nothing.
    pub ground: Option<Reach>,
    /// What was read, for the Details bar: `_mesh_preview_summary` of the Python window.
    pub summary: String,
    /// A lone .rdm: where its materials come from (`anno_files::lone`); empty: it is none.
    pub from: String,
    /// How many joints there are, and how many of them the clips move.
    pub joints: usize,
    pub tracks: usize,
    /// All parts of the model by their files.
    pub parts: Arc<Vec<Group>>,
    /// What the .ifo beside it says.
    pub markers: Arc<Markers>,
    /// How many of its parts the game does not have.
    pub lost: usize,
    /// What the card says of its files.
    pub about: Arc<CardFacts>,
    /// Its lamps and effects.
    pub signs: Arc<Signs>,
    /// How many of them are there at night and not by day (`night_note` in app/mesh_viewer.py).
    pub at_night: usize,
    /// What its sounds go with, in a scene of each object; empty: it is no .cfg.
    pub sounds: Arc<Vec<Asked>>,
    /// Where it is shown, as the maps of the game name it; None: not known.
    pub region: Option<String>,
    /// The objects of a scene; empty: it is none.
    pub stands: Arc<Vec<Stand>>,
    /// The object was on show already, and something else was picked for it.
    pub is_same: bool,
    /// But something came to it, so all of it has to be in the picture.
    pub is_wider: bool,
}

impl Plays {
    /// What the .cfg with that name can play that has the parts *found*. *moves*: whether one of
    /// them moves on joints.
    pub fn of(
        (cfg, opening): (&str, &Opening),
        found: &Parts,
        moves: &mut impl FnMut(usize) -> bool,
        reads: &mut Reads,
    ) -> Self {
        let picks = Picks { before: None, ..opening.picks }; // the next choice begins anew
        let mut own = Self {
            picks,
            portrait: opening.portrait,
            preview: opening.preview.clone(),
            ..Self::default()
        };
        let (movers, any) = files(cfg, found, moves);
        let timed = with_mounted(movers, found, |_| true);
        let has_people = !found.people.is_empty();
        if any
            || timed[1..].iter().any(|own| reads.root(own).is_ok_and(|own| !own.1.all.is_empty()))
            || has_people
            || !found.effects.is_empty()
            || found.waiting > 0
            || picks.sequence.is_some()
        {
            (own.sequences, own.usual) = sequences(&timed, opening.starts, &opening.names, reads);
            if let Some(when) = opening.people.as_ref().and_then(|own| at_work(own, opening, cfg)) {
                tells_when(&when, &mut own.sequences);
            }
        }
        if let Some(people) = &opening.people {
            let all = files(cfg, found, &mut |_| true).0;
            (own.states, own.state) = states(&all, people, picks.state, reads.game);
        }
        own.longest = longest(&timed, found, reads);
        own.has_ruin = has_ruin(cfg, reads);
        (own.models, own.differ) = models(cfg, found, reads).into_iter().unzip();
        own.signs = Arc::new(Signs::of(found));
        own.at_night = at_night(found);
        own.sounds =
            Arc::new(vec![heard((cfg, opening), found, &timed, (&|_| true, &mut Vec::new()))]);
        own
    }

    /// *moves*, what repeats of its joints, flights and people, or its longest timeline if that
    /// takes longer. None if nothing moves: then it has no time to show, as before.
    pub fn whole(&self, moves: Option<Loop>) -> Option<Loop> {
        let is_longer = |own: &Loop| self.longest > own.length;
        let timeline = Loop { length: self.longest, lead: 0.0 };
        moves.map(|own| if is_longer(&own) { timeline } else { own })
    }
}

/// The sequences that the game has a building play at work and at rest; None: it does not change.
/// Anno 1800: `states_1800`. Anno 117: `People::at_work_117`.
fn at_work(people: &People, opening: &Opening, cfg: &str) -> Option<[Vec<i64>; 2]> {
    if let Some(own) = people.at_work_117(cfg) {
        return Some(own);
    }
    let &[works, rests] = &opening.names.opens[..] else { return None };
    people.changes_at_work(cfg).then(|| [vec![works], vec![rests]])
}

/// Say behind the sequences of a building when the game plays them.
fn tells_when([works, rests]: &[Vec<i64>; 2], all: &mut [Choice]) {
    for own in all {
        if works.contains(&own.id) {
            own.text.push_str(" · at work");
        } else if rests.contains(&own.id) {
            own.text.push_str(" · at rest");
        }
    }
}

fn has_ruin(cfg: &str, reads: &mut Reads) -> bool {
    let Ok(root) = reads.root(cfg) else { return false };
    let tells = |why| say(&format!("NOT FOUND: whether it has a look as a ruin: {why}"));
    ruins::is_shown(cfg, &root.1, reads.game).map_err(tells).unwrap_or(false)
}

fn at_night(found: &Parts) -> usize {
    let effects = found.effects.iter().map(|own| &own.gates);
    effects
        .chain(found.lamps.iter().map(|own| &own.gates))
        .filter(|own| waits_for_night(own))
        .count()
}

fn waits_for_night(gates: &[Gate]) -> bool {
    let is_there = |is_night| {
        let hour = Hour::plain(is_night);
        gates.iter().filter_map(|own| own.slice).all(|own| hour.shows(own.number))
    };
    is_there(true) && !is_there(false)
}

/// What the sounds of a scene go with. *objects*: where each stands, in their order; one that stands there twice is heard
/// once, and says where the others are (`scene_groups` in app/sequence_sounds.py).
pub fn heard_in_scene(
    objects: &[(&Stand, &Opening)],
    found: &Parts,
    moves: &mut impl FnMut(usize) -> bool,
) -> Vec<Asked> {
    let mut known: Vec<&str> = Vec::new();
    let mut people = Vec::new();
    let mut all = Vec::new();
    for &(stand, opening) in objects {
        let cfg = &stand.cfg[..];
        if let Some(at) = known.iter().position(|own| own.eq_ignore_ascii_case(cfg)) {
            let own: &mut Asked = &mut all[at];
            own.also.push(([stand.x, 0.0, stand.z], stand.turn));
            continue;
        }
        known.push(cfg);
        let is_of = |part: usize| {
            let own = objects.get(found.all[part].object);
            own.is_some_and(|own| own.0.cfg.eq_ignore_ascii_case(cfg))
        };
        let movers = files(cfg, found, &mut |part| is_of(part) && moves(part)).0;
        let is_its = |object: usize| {
            objects.get(object).is_some_and(|own| own.0.cfg.eq_ignore_ascii_case(cfg))
        };
        let movers = with_mounted(movers, found, is_its);
        let is_of_them = |who: &Range<usize>| is_of(who.start);
        let own = heard((cfg, opening), found, &movers, (&is_of_them, &mut people));
        all.push(Asked { place: [stand.x, 0.0, stand.z], turn: stand.turn, ..own });
    }
    all
}

/// Somebody who is heard, and when only by night.
type Heard = (Somebody, Option<Night>);

/// *movers*: the .cfg and the files that are mounted on it. *is_there*: whether somebody with these parts is on it.
/// *known*: who is heard already.
fn heard(
    (cfg, opening): (&str, &Opening),
    found: &Parts,
    movers: &[&str],
    (is_there, known): (&dyn Fn(&Range<usize>) -> bool, &mut Vec<Heard>),
) -> Asked {
    let first = known.len();
    for (who, own) in found.people.iter().enumerate() {
        let Some(cfg) = own.actor.cfg.as_ref().filter(|_| is_there(&own.parts)) else { continue };
        let is_like = |(one, night): &(Somebody, Option<Night>)| {
            one.cfg == *cfg && one.script == own.script && *night == own.night
        };
        // Of several who do the same at the same time one is heard.
        if !known.iter().any(is_like) {
            let own_one = Somebody { cfg: cfg.clone(), script: own.script.clone(), who };
            known.push((own_one, own.night));
        }
    }
    let people = &known[first..];
    // What somebody has too plays with them.
    let is_theirs = |own: &str| people.iter().any(|one| one.0.cfg.eq_ignore_ascii_case(own));
    let files = movers.iter().skip(1).filter(|own| !is_theirs(own));
    let files = files.map(|own| (own.to_string(), plays(found, own))).collect();
    Asked {
        cfg: cfg.into(),
        files,
        play: Play {
            sequence: opening.picks.sequence.or(opening.starts),
            preferred: opening.names.preferred(),
            ..Play::default()
        },
        people: people.iter().map(|own| own.0.clone()).collect(),
        ..Asked::default()
    }
}

pub fn is_own_model(cfg: &str, part: &Part) -> bool {
    part.kind == Kind::Model && is_of(cfg, &part.cfg)
}

/// Anno 117 takes a .cfg of data/ from shared/ where there is one (`Game::loaded_cfg`).
fn is_of(cfg: &str, loaded: &str) -> bool {
    let (cfg, loaded) = (cfg.to_lowercase(), loaded.to_lowercase());
    let rest = |own: &str, home| own.strip_prefix(home).map(String::from);
    cfg == loaded || rest(&cfg, "data/").is_some_and(|own| rest(&loaded, "shared/") == Some(own))
}

/// A name for each model of the .cfg to be shown alone. The first with a mesh goes by its file;
/// one that shares it but looks or moves in another way has its number behind it.
/// Beside each what tells it from the others: its name in the file, its first material, what moves.
fn models(cfg: &str, found: &Parts, reads: &mut Reads) -> Vec<(String, String)> {
    let text = reads.root(cfg).ok();
    let does = |entry: usize| {
        text.as_ref().map_or_else(Default::default, |own| plays_of(&own.0, &own.1, entry))
    };
    let mut seen: Vec<(&Part, Doing)> = Vec::new();
    let mut all = Vec::new();
    for part in found.all.iter().filter(|own| is_own_model(cfg, own)) {
        let mut others = seen.iter().filter(|own| own.0.mesh == part.mesh).peekable();
        let is_first = others.peek().is_none();
        let own = does(part.entry);
        if others.any(|(other, plays)| other.materials == part.materials && *plays == own) {
            continue;
        }
        let numbered = || format!("{}#{}", part.mesh, part.entry);
        let name = if is_first { part.mesh.clone() } else { numbered() };
        let root = text.as_ref().map(|own| &own.0);
        let named = root.and_then(|own| own.entries("models", "MODEL").nth(part.entry));
        let named = named.map_or("", |own| own.value("name"));
        let material = part.materials.first().map_or("", |own| own.name.as_str());
        all.push((name, difference(named, material, own.0.len())));
        seen.push((part, own));
    }
    all
}

/// The animations of a model, and those that each sequence plays: its number, which one, and when.
type Doing = (Vec<[String; 3]>, Vec<(i64, usize, [f64; 2])>);

fn plays_of(root: &Node, all: &Sequences, entry: usize) -> Doing {
    let one =
        |own: &Node| ["filename", "scale", "loopcount"].map(|name| own.value(name).to_lowercase());
    let own: Vec<_> = animations(root, entry).into_iter().map(one).collect();
    let played = all.all.iter().flat_map(|sequence| {
        let its = sequence.clips.iter().filter(move |clip| clip.model == entry);
        its.map(|clip| (sequence.id, clip.animation, [clip.start, clip.end]))
    });
    let played = if own.is_empty() { Vec::new() } else { played.collect() };
    (own, played)
}

/// The file in a name of `models`, and which entry of the .cfg it is; None: the first that has it.
pub fn model_named(name: &str) -> (&str, Option<usize>) {
    let numbered = name.rsplit_once('#').and_then(|(mesh, own)| Some((mesh, own.parse().ok()?)));
    numbered.map_or((name, None), |(mesh, entry)| (mesh, Some(entry)))
}

fn difference(named: &str, material: &str, moves: usize) -> String {
    let moves = match moves {
        0 => String::new(),
        1 => "1 animation".into(),
        own => format!("{own} animations"),
    };
    let all = [named, material, &moves];
    all.into_iter().filter(|own| !own.is_empty()).collect::<Vec<_>>().join(", ")
}

/// How the model *at* is called in a menu: its file, and what it is where others have the same one.
pub fn model_title(models: &[String], differ: &[String], at: usize) -> String {
    let Some(own) = models.get(at) else { return String::new() };
    let base = own.rsplit('/').next().unwrap_or(own);
    let is_shared = models_of(models, model_named(own).0).len() > 1;
    match differ.get(at).filter(|own| is_shared && !own.is_empty()) {
        Some(own) => format!("{base}: {own}"),
        None => base.into(),
    }
}

/// Which of the *models* (of `models`) have that *file*: several when they share it and differ.
pub fn models_of(models: &[String], file: &str) -> Vec<usize> {
    let has_it = |own: &String| model_named(own).0.eq_ignore_ascii_case(file);
    models.iter().enumerate().filter(|own| has_it(own.1)).map(|own| own.0).collect()
}

/// The detail levels that are shipped of a *mesh*, each with its file. Those with the level inside
/// of their name, like `hotel_01_lod2_cutout.rdm`, the game does not take for levels; they go along
/// with the others when somebody wants to see one (`_lod_variant` in app/anno_asset_browser.py).
pub fn levels(mesh: &str, has: impl Fn(&str) -> bool) -> Vec<(u8, String)> {
    let all: Vec<_> = shipped(mesh, &has).into_iter().map(|own| (own.0 as u8, own.1)).collect();
    let low = mesh.to_ascii_lowercase();
    let is_inside =
        |at: usize| matches!(low.as_bytes()[at + "_lod".len()..], [b'0'..=b'4', b'_', ..]);
    let name = low.rfind('/').unwrap_or(0);
    let inside = low.match_indices("_lod").map(|own| own.0).find(|&at| at > name && is_inside(at));
    let Some(at) = inside.filter(|_| all.len() < 2) else { return all };
    let named = |own: u8| (own, format!("{}_lod{own}{}", &low[..at], &low[at + "_lod0".len()..]));
    (0..=LEVELS as u8).map(named).filter(|own| has(&own.1)).collect()
}

/// Which of the *levels* is nearest to the *wanted* one, of two the finer.
fn nearest(levels: &[(u8, String)], wanted: u8) -> Option<&(u8, String)> {
    levels.iter().min_by_key(|own| (own.0.abs_diff(wanted), own.0))
}

/// Take all models of *found* at that level, with the materials that it has; the levels that there
/// are.
pub fn takes_level(level: Option<u8>, found: &mut Parts, game: &Game) -> Vec<u8> {
    let mut all = Vec::new();
    // Many parts have the same materials: they keep that. The first ones stay, so that their places
    // are not used again.
    let mut known = HashMap::new();
    for part in found.all.iter_mut().filter(|own| !own.mesh.is_empty()) {
        let levels = levels(&part.mesh, |own| game.has(own));
        all.extend(levels.iter().map(|own| own.0));
        let Some((taken, mesh)) = level.and_then(|level| nearest(&levels, level)) else { continue };
        let is_other = !part.mesh.eq_ignore_ascii_case(mesh);
        let taken = usize::from(*taken);
        if let Some(covers) = part.covers.clone() {
            if is_other && covers.knows(taken) {
                let first = part.materials.clone();
                let own = || (first.clone(), Rc::new(covers.at(taken, &first)));
                let own = known.entry((Rc::as_ptr(&first), taken)).or_insert_with(own);
                part.materials = own.1.clone();
            }
            part.covers = Some(Rc::default());
        }
        part.mesh.clone_from(mesh);
        part.level = None; // the wanted one, also from afar
    }
    all.sort_unstable();
    all.dedup();
    all
}

/// Leave only the model of the .cfg with that name (`Plays::models`) in it, once.
pub fn only(name: &str, cfg: &str, found: &mut Parts) {
    let (mesh, entry) = model_named(name);
    let is_it = |own: &Part| {
        is_own_model(cfg, own) && own.mesh == mesh && entry.is_none_or(|entry| own.entry == entry)
    };
    if found.all.iter().any(is_it) {
        found.all.retain(is_it);
        found.all.truncate(1);
        found.people.clear();
        found.effects.clear();
        found.lamps.clear();
    }
}

/// How the game names its sequences. Anno 1800: the list in its assets. Anno 117: by their parts.
#[derive(Default)]
pub struct Names {
    listed: Vec<(String, i64)>,
    /// What the object opens with, the best first (`Catalogue::opens`).
    opens: Vec<i64>,
    own_117: SequenceNames,
}

impl Names {
    /// *listed*: names in lower case and numbers, in the order of the game.
    pub fn read(game: &Game, listed: &[(String, i64)], opens: &[i64]) -> Self {
        let own_117 = match game.which {
            Which::Anno1800 => SequenceNames::default(),
            Which::Anno117 => SequenceNames::read(game).unwrap_or_else(|problem| {
                eprintln!("the names of the sequences: {problem}");
                SequenceNames::default()
            }),
        };
        Self { listed: listed.to_vec(), opens: opens.to_vec(), own_117 }
    }

    /// The sequences that an object plays of itself, the best first: at work, else at rest. That a
    /// building is shown at work is the viewer's rule; which ones they are is the game's.
    pub fn preferred(&self) -> Vec<RangeInclusive<i64>> {
        self.opens.iter().map(|own| *own..=*own).collect()
    }

    /// *clip*: what it plays, for one that has no name.
    pub fn of(&self, id: i64, clip: &str) -> String {
        if let Some((action, info, variant)) = self.own_117.of(id) {
            // The old ones say their action twice: "Legacy", "LegacyIdle".
            return format!("{action} {} {variant}", info.strip_prefix(action).unwrap_or(info));
        }
        // 0 is called "default" there, which would read as that of the asset.
        let named = self.listed.iter().find(|own| own.1 == id && id != 0);
        match named {
            Some((name, _)) => format!("{} · {id}", spaced(name)),
            None if clip.is_empty() => format!("Sequence {id}"),
            None => format!("Sequence {id} · {clip}"),
        }
    }
}

/// "idle01" as "Idle 1".
fn spaced(name: &str) -> String {
    let word = name.trim_end_matches(|own: char| own.is_ascii_digit());
    let number = name[word.len()..].trim_start_matches('0');
    let mut letters = word.chars();
    let first = letters.next().map(|own| own.to_uppercase().to_string()).unwrap_or_default();
    format!("{first}{} {number}", letters.as_str()).trim_end().to_owned()
}

/// The files that the animations of the MODEL *number* name, without folder and ending.
fn clips(root: &Node, number: usize) -> Vec<String> {
    let leaf = |one: &Node| {
        let name = one.value("filename").replace('\\', "/").to_lowercase();
        let name = name.rsplit('/').next().unwrap_or_default();
        name.rsplit_once('.').map_or(name, |own| own.0).to_owned()
    };
    animations(root, number).into_iter().map(leaf).collect()
}

/// The ANIMATION entries of the MODEL *number*.
fn animations(root: &Node, number: usize) -> Vec<&Node> {
    let own: Vec<_> = root.entries("models", "MODEL").map(|one| one.child("animations")).collect();
    // The old files have one list for all of their models.
    let shared = if own.iter().any(Option::is_some) { None } else { root.find("animations") };
    let Some(list) = own.get(number).copied().flatten().or(shared) else { return Vec::new() };
    let entries = list
        .children
        .iter()
        .filter(|one| one.value("configtype").eq_ignore_ascii_case("ANIMATION"));
    entries.collect()
}

/// Whether a joint turns or goes away from its first key; both limits are those of
/// `clip_moves` in app/rdm_animation.py, and only choose the words "no motion".
fn moves(clip: &Clip) -> bool {
    const TURN: f64 = 0.01; // degrees
    const WAY: f64 = 1e-5; // metres
    clip.tracks.iter().any(|track| {
        let Some(first) = track.keys.first() else { return false };
        track.keys.iter().any(|key| {
            let dot: f64 = first.turn.iter().zip(key.turn).map(|(a, b)| a * b).sum();
            let turned = (2.0 * dot.abs().min(1.0).acos()).to_degrees();
            let way: f64 = first.place.iter().zip(key.place).map(|(a, b)| (a - b).powi(2)).sum();
            turned > TURN || way.sqrt() > WAY
        })
    })
}

/// One of the files whose sequences are offered.
struct File<'a> {
    cfg: &'a str,
    root: &'a Node,
    /// What the animations of each model are called.
    clips: Vec<Vec<String>>,
}

impl File<'_> {
    /// Whether picking the *number*th sequence can change anything: it moves a model, or runs an
    /// effect, a sound or a state.
    fn is_worth(&self, number: usize, own: &Sequence) -> bool {
        let moved = |model: usize| self.clips.get(model).is_some_and(|own| !own.is_empty());
        own.clips.iter().any(|clip| moved(clip.model))
            || !own.effects.is_empty()
            || own.raised.iter().any(|own| own.bits != 0)
            || self.root.entries("sequences", "SEQUENCE").nth(number).is_some_and(sounds)
    }

    fn name(&self, own: &Sequence) -> &str {
        let name =
            |clip: &anno_files::sequence::Clip| self.clips.get(clip.model)?.get(clip.animation);
        own.clips.iter().find_map(name).map_or("", String::as_str)
    }

    /// All of its clips can be read, and none moves a joint.
    fn is_still(&self, own: &Sequence, reads: &mut Reads) -> bool {
        !own.clips.is_empty()
            && own.clips.iter().all(|clip| {
                let read = reads.clip_of(self.cfg, self.root, clip.model, clip.animation);
                read.is_some_and(|clip| !moves(&clip))
            })
    }
}

/// The states that a sequence raises at any time.
fn raises(own: &Sequence) -> i64 {
    own.raised.iter().fold(0, |all, own| all | i64::from(own.bits))
}

fn sounds(node: &Node) -> bool {
    node.children.iter().any(|one| {
        let is_sound = one.name == "trackelement" && one.value("type") == "3";
        is_sound && one.value("guid").parse::<i64>().is_ok() || sounds(one)
    })
}

/// The sequences of the files *cfgs*, the first of which is the object, and the one that this
/// plays of itself. *starts*: what it is told to play; None: what its file has. Each with how long
/// one waits until all files have been through it (`longest`).
fn sequences(
    cfgs: &[&str],
    starts: Option<i64>,
    names: &Names,
    reads: &mut Reads,
) -> (Vec<Choice>, Option<i64>) {
    let mut found = BTreeMap::new();
    let (mut usual, mut raised) = (None, 0);
    let mut lasts = HashMap::<i64, f64>::new();
    for (number, &cfg) in cfgs.iter().enumerate() {
        let Ok(own) = reads.root(cfg) else { continue };
        let (root, all) = &*own;
        let many = root.entries("models", "MODEL").count().max(1);
        let file = File { cfg, root, clips: (0..many).map(|model| clips(root, model)).collect() };
        if number == 0 {
            let play = Play { preferred: names.preferred(), ..Play::default() };
            usual = starts.or_else(|| all.playing(&play)?.sequence);
            raised = all.all.iter().find(|own| Some(own.id) == usual).map_or(0, raises);
        }
        for own in &all.all {
            let lasts = lasts.entry(own.id).or_default();
            *lasts = lasts.max(own.length / own.speed);
        }
        for (at, own) in all.all.iter().enumerate() {
            let is_usual = number == 0 && usual == Some(own.id);
            // At rest a bakery moves nothing, but what waits for its work goes out.
            let ends_it = number == 0 && raises(own) != raised;
            if found.contains_key(&own.id) || !(is_usual || ends_it || file.is_worth(at, own)) {
                continue;
            }
            let once = if own.is_looped { "" } else { ", once" };
            let (name, is_still) = (names.of(own.id, file.name(own)), file.is_still(own, reads));
            found.insert(own.id, (name, is_still, once));
        }
    }
    // One alone is a choice when nothing plays without it.
    if found.len() < 2 && (found.is_empty() || usual.is_some()) {
        return (Vec::new(), usual);
    }
    let choice = |(id, (name, is_still, once)): (i64, (String, bool, &str))| {
        let marks = match (usual == Some(id), is_still) {
            (true, true) => " (default, no motion)",
            (true, false) => " (default)",
            (false, true) => " (no motion)",
            (false, false) => "",
        };
        Choice { id, text: format!("{name}{marks} · {:.1} s{once}", lasts[&id]) }
    };
    (found.into_iter().map(choice).collect(), usual)
}

/// The states that the .fc files of *cfgs* have, and the one that is shown. None to choose
/// between: empty.
fn states(cfgs: &[&str], people: &People, picked: Option<i64>, game: &Game) -> (Vec<Choice>, i64) {
    let found: Vec<_> = cfgs.iter().filter_map(|cfg| people.states(cfg, picked, game)).collect();
    let mut all: Vec<i64> = found.iter().flat_map(|own| own.1.iter().copied()).collect();
    all.sort_unstable();
    all.dedup();
    let shown = found.first().map_or(0, |own| own.0);
    // The object plays the loops of the first state, Default, for one that it has none for.
    let shown = if all.contains(&shown) { shown } else { 0 };
    if all.len() < 2 {
        return (Vec::new(), shown);
    }
    (all.into_iter().map(|id| Choice { id, text: people.state_name(id) }).collect(), shown)
}

/// The files of the object *cfg* whose sequences and people count: itself, and those of its moving
/// parts that belong to nobody; and whether there is such a part.
fn files<'a>(
    cfg: &'a str,
    found: &'a Parts,
    moves: &mut impl FnMut(usize) -> bool,
) -> (Vec<&'a str>, bool) {
    let (mut own, mut any) = (vec![cfg], false);
    let mut is_theirs = vec![false; found.all.len()];
    for person in &found.people {
        is_theirs[person.parts.clone()].fill(true);
    }
    let mut known = HashSet::from([cfg.to_lowercase()]);
    for (number, part) in found.all.iter().enumerate() {
        if is_theirs[number] || !moves(number) {
            continue;
        }
        any = true;
        // Many parts one after the other are of the same file.
        if own.last() != Some(&part.cfg.as_str()) && known.insert(part.cfg.to_lowercase()) {
            own.push(&part.cfg);
        }
    }
    (own, any)
}

/// How long the longest sequence takes that runs in one of *cfgs*, in seconds.
///
/// Who starts a sequence starts the one of the same number in every file mounted on the object, and
/// each repeats by itself after its own length: the largest `EndTime` of its tracks, run through at
/// `Speed`. Anno 1800: 0x141cc1370, 0x141cc9922, 0x141dbb960; found again by the tag
/// `RestartEffects`, whose reader 0x141cc8330 stands beside them. Anno 117: 0x1424ce3e0,
/// 0x1424d8879, 0x142476c10; the same tag, read by 0x14abb9400. The games know no length of the
/// whole object; that the line in the bar shows the longest is ours.
fn longest(cfgs: &[&str], found: &Parts, reads: &mut Reads) -> f64 {
    let lasts = |cfg: &&str| {
        let plays = plays(found, cfg)?;
        let own = reads.root(cfg).ok()?;
        let own = own.1.all.iter().find(|own| own.id == plays)?;
        Some(own.length / own.speed)
    };
    cfgs.iter().filter_map(lasts).filter(|own| own.is_finite()).fold(0.0, f64::max)
}

/// The sequence that the file *cfg* of an object plays.
fn plays(found: &Parts, cfg: &str) -> Option<i64> {
    found.timed.iter().find(|own| is_of(cfg, &own.cfg))?.plays
}

/// *files*, and behind them all others that are mounted on the objects that *is_its* names: a
/// firework has particles alone, and its timeline has the sounds. What each plays: `plays`.
fn with_mounted<'a>(
    mut files: Vec<&'a str>,
    found: &'a Parts,
    is_its: impl Fn(usize) -> bool,
) -> Vec<&'a str> {
    let mut known: HashSet<String> = files.iter().map(|own| own.to_lowercase()).collect();
    for own in found.timed.iter().filter(|own| is_its(own.object)) {
        let cfg = &own.cfg;
        // The object itself can have been loaded from shared/ (Anno 117).
        if !is_of(files[0], cfg) && known.insert(cfg.to_lowercase()) {
            files.push(cfg);
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use anno_files::gate::Slice;
    use anno_files::parts::Timed;

    use super::*;

    #[test]
    fn noria_preview_changes_only_one_group() {
        let channel = PreviewGroup {
            name: "Channel".into(),
            choices: vec![(1, "Left".into()), (2, "Middle".into()), (4, "Right".into())],
        };
        assert_eq!(channel.select(8, 1), 9);
        assert_eq!(channel.select(9, 2), 10);
        assert_eq!(channel.select(10, 0), 8);
        assert_eq!(channel.select(10, 3), 8);
        assert_eq!(channel.select(10, 16), 8);
    }

    #[test]
    #[ignore = "installed games in ANNO_GAMES, optionally an Azure ZIP in ANNO_NORIA_MOD"]
    fn noria_preview_uses_only_the_selected_objects_authored_groups() {
        use anno_files::catalogue::Catalogue;
        use anno_files::parts::{Around, Wish, preview_117};

        let base = concat!(
            "data/dlc03/graphics/roman_egypt/infrastructure/aqueducts/",
            "water_source/water_source.cfg"
        );
        let mut checked = false;
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            if game.which == Which::Anno1800 {
                let none =
                    PreviewGroup::noria(&game, base, Some("AqueductProducer"), &Node::default());
                assert!(none.unwrap().is_empty());
                assert!(game.condition_117("common07").is_err());
                continue;
            }
            let check = |game: &Game, cfg: &str| {
                let catalogue = Catalogue::read(game).unwrap();
                let read = |preview| {
                    crate::cast::picked(
                        cfg,
                        game,
                        &catalogue,
                        Picks { preview, ..Picks::default() },
                    )
                };
                let usual = read(0);
                let [wheel, channel] = &usual.preview[..] else {
                    panic!("{} {:?}", cfg, usual.preview)
                };
                assert_eq!((wheel.choices.len(), channel.choices.len()), (2, 3));
                let load = |bits| {
                    let opening = read(bits);
                    let play = Play { sequence: opening.starts, ..Play::default() };
                    let wish = Wish { play, variant: 0, ground: 0.0, random: &|| 0 };
                    preview_117(cfg, &Around::default(), &wish, game, opening.picks.preview)
                };
                let original = load(0);
                let bytes = game.bytes(&game.loaded_cfg(cfg)).unwrap();
                let root = Node::read(&String::from_utf8_lossy(&bytes));
                let child = |bit| {
                    let file =
                        root.entries("files", "FILE").find(|item| item.need() == bit).unwrap();
                    game.loaded_cfg(file.value("filename"))
                };
                for &(second, _) in &channel.choices {
                    let parts = load(second);
                    let expected = child(second);
                    assert!(parts.all.iter().any(|part| part.cfg == expected));
                    assert_eq!(parts.hidden, 4);
                }
                for &(first, _) in &wheel.choices {
                    let alone = load(first);
                    assert_eq!(alone.hidden, 4);
                    assert!(alone.all.iter().any(|part| !part.turns.is_empty()));
                    for &(second, _) in &channel.choices {
                        let parts = load(first | second);
                        let expected = child(second);
                        assert!(parts.all.iter().any(|part| part.cfg == expected));
                        assert!(parts.missing.is_empty());
                        assert_eq!(parts.hidden, 3);
                        assert!(parts.all.iter().any(|part| !part.turns.is_empty()));
                    }
                }
                assert_eq!(load(0).hidden, original.hidden);
                assert_eq!(read(u32::MAX).picks.preview, 0);
                eprintln!("{cfg} {:?}, {} hidden at reset", usual.preview, original.hidden);
            };
            check(&game, base);
            if let Some(path) = std::env::var_os("ANNO_NORIA_MOD") {
                let game = Game::open_with(folder.as_ref(), &[path.into()]).unwrap();
                check(&game, "data/azure_ornaments/modgraphics/v1135/noria_floodplain_1cell.cfg");
            }
            checked = true;
        }
        assert!(checked);
    }

    #[test]
    fn models_that_share_a_mesh_say_what_they_are() {
        let models = ["a/wall.rdm", "a/roof.rdm", "a/wall.rdm#4"].map(String::from);
        let differ = ["Wall, stone", "Roof, tiles", "Gate, wood, 1 animation"].map(String::from);
        let title = |at| model_title(&models, &differ, at);
        assert_eq!([title(0), title(1)], ["wall.rdm: Wall, stone", "roof.rdm"]);
        assert_eq!(title(2), "wall.rdm#4: Gate, wood, 1 animation");
        assert_eq!(model_title(&models, &[], 0), "wall.rdm");
    }

    #[test]
    fn the_ground_goes_as_far_as_the_foundation_or_the_game() {
        assert_eq!(Reach::of(0.04, [None; 2]), None);
        let free = Reach::of(0.55, [None; 2]).unwrap();
        assert_eq!((free.lowest, free.highest, free.share(0.0)), (-0.55, 0.55, 0.5));
        let own = Reach::of(0.55, [Some(5.0), Some(0.0)]).unwrap();
        assert_eq!((own.tenths(0.0), own.tenths(1.0), own.share(-2.5)), (-50, 0, 0.5));
    }

    #[test]
    fn all_that_hold_a_lamp_have_to_let_it_through() {
        let waits = |slices: &[i64]| {
            let gate = |&number: &i64| Gate {
                slice: Some(Slice { number, seconds: 0.0 }),
                ..Gate::default()
            };
            waits_for_night(&slices.iter().map(gate).collect::<Vec<_>>())
        };
        // 0 to 2 are the night, 3 to 5 the day.
        assert_eq!([waits(&[0]), waits(&[1, 2])], [true; 2]);
        assert_eq!([waits(&[]), waits(&[3]), waits(&[0, 4])], [false; 3]);
    }

    #[test]
    fn the_nearest_level_is_taken() {
        let all = [
            "a/x_lod0.rdm",
            "a/x_lod2.rdm",
            "a/wall.rdm",
            "a/wall_lod1.rdm",
            "a/b_lod0_cutout.rdm",
            "a/b_lod1_cutout.rdm",
        ];
        let of = |mesh: &str| levels(mesh, |own| all.contains(&own));
        let numbers = |mesh: &str| of(mesh).iter().map(|own| own.0).collect::<Vec<_>>();
        assert_eq!(
            ["a/X_lod0.rdm", "a/wall.rdm", "a/b_lod0_cutout.rdm"].map(numbers),
            [[0, 2], [0, 1], [0, 1]]
        );
        assert_eq!(numbers("a/lode.rdm"), []);
        let at = |level| nearest(&of("a/X_lod0.rdm"), level).unwrap().1.clone();
        assert_eq!(at(1), "a/x_lod0.rdm"); // as near as 2, and finer
        assert_eq!(at(4), "a/x_lod2.rdm");
        assert_eq!(nearest(&of("a/b_lod0_cutout.rdm"), 3).unwrap().1, "a/b_lod1_cutout.rdm");
    }

    #[test]
    fn a_model_that_shares_its_mesh_has_a_number() {
        assert_eq!(model_named("a/guard.rdm"), ("a/guard.rdm", None));
        assert_eq!(model_named("a/guard.rdm#3"), ("a/guard.rdm", Some(3)));
        assert_eq!(model_named("a/no#1/guard.rdm"), ("a/no#1/guard.rdm", None));
        let all = ["a/guard.rdm", "a/wall.rdm", "a/guard.rdm#3"].map(String::from);
        assert_eq!(models_of(&all, "A/guard.rdm"), [0, 2]);
        assert_eq!(models_of(&all, "a/wall.rdm"), [1]);
        assert!(models_of(&all, "a/roof.rdm").is_empty());
    }

    #[test]
    fn what_a_model_does_is_its_own() {
        let one = |name: &str| {
            format!(
                "<Config><ConfigType>MODEL</ConfigType><Animations><Config><ConfigType>ANIMATION\
                 </ConfigType><FileName>a/{name}.rdm</FileName></Config></Animations></Config>"
            )
        };
        let models = ["x", "x", "y"].map(one).concat();
        let root = Node::read(&format!("<Config><Models>{models}</Models></Config>"));
        let all = Sequences::read(&root);
        let own = [0, 1, 2].map(|entry| plays_of(&root, &all, entry));
        assert_eq!(own[0].0, [["a/x.rdm", "", ""].map(String::from)]);
        assert!(own[0] == own[1] && own[1] != own[2]);
    }

    #[test]
    fn what_is_mounted_is_asked_after_what_moves_and_once() {
        let timed =
            [(0, "shared/a.cfg"), (0, "data/flag.cfg"), (0, "data/fire.cfg"), (1, "data/b.cfg")];
        let timed = timed.map(|own| Timed { object: own.0, cfg: own.1.into(), plays: None });
        let timed = timed.to_vec();
        let found = Parts { timed, ..Parts::default() };
        let own = with_mounted(vec!["data/a.cfg", "data/Flag.cfg"], &found, |own| own == 0);
        assert_eq!(own, ["data/a.cfg", "data/Flag.cfg", "data/fire.cfg"]);
    }

    /// F32: for every object that has something mounted with a timeline, whose sounds and which
    /// sequences are new when all mounted files are asked. ANNO_OBJECT: its cues, one by one.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn mounted_files_are_heard_at_their_moments() {
        use anno_files::parts::{Wish, parts};
        use anno_files::rdm;
        use anno_sound::around::Around;
        use anno_sound::library::Library;

        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let library = Arc::new(Library::open(folder.as_ref()).unwrap());
            let mut reads = Reads::new(&game).unwrap();
            let mut skins: HashMap<String, bool> = HashMap::new();
            let mut all: Vec<_> = game.names().filter(|own| own.ends_with(".cfg")).collect();
            all.sort_unstable();
            let (mut objects, mut heard_anew, mut listed_anew, mut changed) = (0, 0, 0, 0);
            let (mut longer, mut without) = (0, 0);
            for cfg in all {
                let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
                let found = parts(cfg, &wish, &game);
                let is_timed = |own: &&Timed| !is_of(cfg, &own.cfg);
                let mut mounted = found.timed.iter().filter(is_timed);
                if !mounted.any(|own| reads.root(&own.cfg).is_ok_and(|own| !own.1.all.is_empty())) {
                    continue;
                }
                objects += 1;
                let mut moves = |at: usize| {
                    let part = &found.all[at];
                    let mut skinned = || {
                        *skins.entry(part.mesh.clone()).or_insert_with(|| {
                            let bytes = game.bytes(&part.mesh).unwrap_or_default();
                            rdm::read(&bytes, false).is_ok_and(|own| own.is_skinned)
                        })
                    };
                    !(part.hung.is_empty() && part.places.is_empty() && part.turns.is_empty())
                        || skinned()
                };
                let before = files(cfg, &found, &mut moves).0;
                let now = with_mounted(before.clone(), &found, |_| true);
                let names = Names::default();
                let lengths = [&before, &now].map(|own| longest(own, &found, &mut reads));
                longer += usize::from(lengths[0] < lengths[1]);
                if std::env::var("ANNO_OBJECT").is_ok_and(|own| own == cfg) {
                    println!("LASTS {:.3} s, of moving parts {:.3} s", lengths[1], lengths[0]);
                }
                // F36b: a mounted file that does not have the sequence which the object plays.
                let main = reads.root(cfg).ok().and_then(|own| own.1.playing(&Play::default()));
                if let Some(main) = main.and_then(|own| own.sequence) {
                    let lacks = |own: &&&str| {
                        let own = reads.root(own).map(|own| own.1.all.clone()).unwrap_or_default();
                        !own.is_empty() && own.iter().all(|own| own.id != main)
                    };
                    let lack: Vec<_> = now[1..].iter().filter(lacks).collect();
                    without += usize::from(!lack.is_empty());
                    if !lack.is_empty() {
                        println!("LACKS|{:?}|{cfg}|{main}|{lack:?}", game.which);
                    }
                }
                let rows = [&before, &now].map(|own| sequences(own, None, &names, &mut reads).0);
                listed_anew += usize::from(rows[0].len() < rows[1].len());
                let is_there = |own: &Choice| rows[1].iter().any(|one| one.text == own.text);
                changed += usize::from(!rows[0].iter().all(is_there));
                let cues = [&before, &now].map(|own| {
                    let files = own[1..].iter().map(|own| (own.to_string(), plays(&found, own)));
                    let files = files.collect();
                    let asked = Asked { cfg: cfg.into(), files, ..Asked::default() };
                    library.set(&asked, &Around::default()).cues
                });
                assert!(cues[0].len() <= cues[1].len(), "{cfg}");
                if cues[0].len() < cues[1].len() {
                    heard_anew += 1;
                    println!("HEARD|{:?}|{cfg}|{}|{}", game.which, cues[0].len(), cues[1].len());
                }
                if std::env::var("ANNO_OBJECT").is_ok_and(|own| own == cfg) {
                    rows[1].iter().for_each(|own| println!("ROW {}", own.text));
                    for (cue, _) in &cues[1] {
                        println!("CUE {} at {:.0} ms, {}", cue.guid, cue.start * 1000.0, cue.cfg);
                    }
                }
            }
            println!(
                "SUM|{:?}: {objects} objects with a timeline mounted; {heard_anew} heard anew, \
                 {listed_anew} with more to pick, {changed} lost a row, {longer} last longer, \
                 {without} with a file that lacks the sequence",
                game.which
            );
        }
    }

    /// The time beside a sequence is how long one waits: a slow one takes longer than its timeline,
    /// and a mounted file can take longer than the object.
    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn a_sequence_says_how_long_it_takes() {
        for game in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(game.as_ref()).unwrap();
            let mut reads = Reads::new(&game).unwrap();
            let (mut slow, mut fast) = (None, None);
            let mut files: Vec<_> = game.names().filter(|own| own.ends_with(".cfg")).collect();
            files.sort_unstable();
            let mut count = 0;
            for cfg in files {
                let Ok(own) = reads.root(cfg) else { continue };
                let all = own.1.all.clone();
                count += usize::from(all.iter().any(|own| own.speed != 1.0));
                let mut ids: Vec<_> = all.iter().map(|own| own.id).collect();
                ids.sort_unstable();
                ids.dedup();
                if ids.len() < all.len() {
                    continue; // two of one number: which of them plays is asked elsewhere
                }
                let rows = sequences(&[cfg], None, &Names::default(), &mut reads).0;
                for row in rows {
                    let own = all.iter().find(|own| own.id == row.id).unwrap();
                    let takes = own.length / own.speed;
                    assert!(row.text.contains(&format!(" · {takes:.1} s")), "{cfg}: {}", row.text);
                    let told = || (cfg.to_owned(), row.id, takes, own.speed);
                    if own.speed < 1.0 && slow.is_none() {
                        slow = Some(told());
                    } else if own.speed > 1.0 && fast.is_none() {
                        fast = Some(told());
                    }
                }
            }
            println!("{:?}: {count} files at another speed; {slow:?} {fast:?}", game.which);
            // Two files with one number: the longer counts, whichever comes first.
            let (one, id, takes, _) = slow.unwrap();
            let shorter = |own: &Sequence| own.id == id && own.length / own.speed < takes;
            let mut names: Vec<_> = game.names().filter(|own| own.ends_with(".cfg")).collect();
            names.sort_unstable();
            let has = |own: &&&str| reads.root(own).is_ok_and(|own| own.1.all.iter().any(shorter));
            let other = names.iter().find(has).copied().unwrap();
            for files in [[one.as_str(), other], [other, one.as_str()]] {
                let rows = sequences(&files, None, &Names::default(), &mut reads).0;
                let row = rows.iter().find(|own| own.id == id).unwrap();
                assert!(row.text.contains(&format!(" · {takes:.1} s")), "{files:?}: {}", row.text);
            }
        }
    }

    /// What every object of an asset shows, a line for each: two of these files side by side say
    /// what a change of the rules does. ANNO_OUT: the folder for them.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn what_every_object_shows() {
        use std::fmt::Write;

        use anno_files::parts::{Around, Wish, whole};

        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = crate::shelf::Shelf::read(folder.as_ref()).unwrap();
            let game = &shelf.game;
            let mut all: Vec<_> = game.names().filter(|own| own.ends_with(".cfg")).collect();
            all.retain(|own| !shelf.catalogue.assets_of(own).is_empty());
            all.sort_unstable();
            let mut told = String::new();
            for cfg in game.names().filter(|own| own.ends_with(".cfg")) {
                let bytes = game.bytes(cfg).unwrap_or_default();
                let own = Sequences::read(&Node::read(&String::from_utf8_lossy(&bytes))).all;
                let mut ids: Vec<_> = own.iter().map(|own| own.id).collect();
                ids.sort_unstable();
                ids.windows(2).filter(|own| own[0] == own[1]).for_each(|id| {
                    let twice: Vec<_> = own.iter().filter(|own| own.id == id[0]).collect();
                    let differ = format!("{:?}", twice[0]) != format!("{:?}", twice[1]);
                    println!("TWICE|{:?}|{cfg}|{}|{differ}", game.which, id[0]);
                });
            }
            for cfg in all {
                let own = crate::cast::opening(cfg, game, &shelf.catalogue);
                let play = Play {
                    sequence: own.starts,
                    preferred: own.names.preferred(),
                    ..Play::default()
                };
                let wish = Wish { play, variant: 0, ground: 0.0, random: &|| 0 };
                let around = Around { mounts: &own.mounts, ..Around::default() };
                let found = whole(cfg, &around, &wish, game);
                let main = found.timed.first().and_then(|own| own.plays);
                writeln!(told, "CFG {cfg} {main:?}").unwrap();
                for own in &found.timed {
                    writeln!(told, " file {} {:?}", own.cfg, own.plays).unwrap();
                }
                for own in &found.all {
                    writeln!(told, " part {} {} {:?}", own.cfg, own.mesh, own.sequence).unwrap();
                }
                for own in &found.effects {
                    writeln!(told, " effect {} {} {:?}", own.cfg, own.file, own.run).unwrap();
                }
                for own in &found.lamps {
                    writeln!(told, " lamp {} {}", own.cfg, own.entry).unwrap();
                }
            }
            let to = std::env::var("ANNO_OUT").unwrap();
            std::fs::write(format!("{to}/{:?}.txt", game.which), told).unwrap();
        }
    }

    #[test]
    fn the_longest_timeline_is_the_whole() {
        let of = |longest| Plays { longest, ..Plays::default() };
        let flag = Some(Loop { length: 0.7, lead: 0.0 });
        assert_eq!(of(24.111).whole(flag), Some(Loop { length: 24.111, lead: 0.0 }));
        assert_eq!([of(0.0).whole(flag), of(0.5).whole(flag)], [flag; 2]);
        assert_eq!(of(24.111).whole(None), None);
    }

    #[test]
    fn sequences_have_the_names_of_their_game() {
        let listed = vec![("idle01".into(), 1000)];
        let own = Names { listed, opens: vec![1000], ..Names::default() };
        assert_eq!(own.preferred(), vec![1000..=1000]);
        let choice = |id| Choice { id, text: "x".into() };
        let mut all = [3000, 1000, 7].map(choice);
        tells_when(&[vec![3000], vec![1000]], &mut all);
        assert_eq!(all.map(|own| own.text), ["x · at work", "x · at rest", "x"]);
        assert_eq!(own.of(1000, "x"), "Idle 1 · 1000");
        assert_eq!(own.of(7, "work_saw_01"), "Sequence 7 · work_saw_01");
        assert_eq!(own.of(0, ""), "Sequence 0");
        assert_eq!((spaced("work10"), spaced("idle00")), ("Work 10".into(), "Idle".into()));
    }
}
