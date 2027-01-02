//! A .cfg that plays a sequence: a gun, its crew, a person. All its parts are on one set of
//! bones; a part without joints has one for itself, on which it moves with what it hangs on.
//! The twin of `CompositeRig` of app/rdm_skin.py, which names the code of the games.
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use anno_files::animation::{Animation, Animations};
use anno_files::cart_traffic;
use anno_files::cfg::{Joint, Node, Place};
use anno_files::clip::Clip;
use anno_files::daylight::Hour;
use anno_files::game::{Game, Which};
use anno_files::gate::{self, Gate, Running};
use anno_files::level_materials::Covers;
use anno_files::material::{Dye, Material};
use anno_files::model_number;
use anno_files::mounts::Mount;
use anno_files::parts::{Hung, Kind, Part, Parts, Person, Wish, with_mounts};
use anno_files::people::{Night, Reach, Timeline};
use anno_files::rdm;
use anno_files::sequence::{Play, Sequence, Sequences};
use anno_files::skeleton::{Bound, Layer, Rule, Skeleton};
use anno_files::surface_rules::SurfaceRules;
use anno_files::surface_shader::SurfaceShader;
use anno_files::turning::{self, Rules, Turn, View};
use anno_render::looks;
use anno_render::matrix::{Matrix, Point, back, moved, times, unit};
use anno_render::scene::Block;

use self::paced::Paced;
use crate::cloth::Woven;
use crate::cloth::woven::Loom;
use crate::dice::Dice;
use crate::dyes::Dyes;
use crate::fades::{self, Fade};
use crate::fading::{self, Coming};
use crate::flying::Flight;
use crate::grove::Life;
use crate::living::ON_BONES;
use crate::model::{is_mirrored, plain};
use crate::places;
use crate::simpler::{self, Crowd, Finest, Meshes};
use crate::stills;
use crate::together::{self, Beat, Runs, Spans};
use crate::unit_scale::{self, Eye, Size};

pub mod hook;
pub mod orders;
mod paced;

/// Numbers of a corner: place, texture place, normal, joints, weights.
pub const EACH: usize = 16;
/// The fifth to sixteenth bone of a corner: four joints and their weights, three times
/// (app/gl_influences.py). Portraits and the kraken have them.
pub const MORE: usize = 24;
#[rustfmt::skip]
pub const UNMOVED: Matrix =
    [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
#[rustfmt::skip]
const MIRROR: Matrix =
    [-1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
/// The folders of the people in both games: app/people_names.py.
const PEOPLE: &str = "/inhabitants/";
/// The folders of animals, and in Anno 117 those of the animations that its people share.
const ANIMALS: &str = "/wildlife/";
const SHARED_117: [&str; 2] = ["/library/animations/", "/library/animation/"];
/// Nothing of it can be seen.
pub const GONE: Matrix = [0.0; 16];
const PLAIN: [f64; 3] = [0.75, 0.73, 0.70]; // of what has no material

/// A clip that a sequence plays on one model.
struct Clipped {
    clip: Arc<Clip>,
    bound: Bound,
    start: f64,
    end: f64,
    scale: f64,
    loops: u32,
    /// `sequence::Clip::beside`.
    beside: f64,
}

/// How many seconds of the people's time are looked at for when to open, and how many of the most
/// that are seen at once are enough.
const FLOWN: u32 = 24; // moments of a flight of broken pieces that the camera reckons with
const LOOKS: u32 = 16; // at a whole timetable, evenly spread
/// Seconds: who never repeats has a record that goes on far longer, which says no more.
const PLAYED: f64 = 360.0;
const LOOKED_AT: usize = 60;
const MOST: f64 = 0.95;

impl Clipped {
    /// A looped sequence starts it once and never again, also past its end (Anno 1800
    /// 0x141dbc16b, Anno 117 0x14a8c30fa).
    fn is_endless(&self) -> bool {
        self.loops == 0 && self.start == 0.0
    }
}

/// How one model moves.
struct Moves {
    clips: Vec<Clipped>,
    speed: f64,
    is_looped: bool,
    length: f64,
    /// None: they cannot be read, and the clip that began last is there alone.
    spans: Option<Spans>,
}

/// Seconds into a clip that is *long* and plays *loops* times, 0: again and again.
fn within(local: f64, long: f64, loops: u32) -> f64 {
    if long <= 0.0 {
        0.0
    } else if loops == 0 || local / long < f64::from(loops) {
        local.rem_euclid(long)
    } else {
        long
    }
}

/// Whether a clip from *start* to *end*, 0: none, runs *now*. *lasts*: also past its end.
fn runs([start, end]: [f64; 2], lasts: bool, now: f64) -> bool {
    start <= now && (lasts || end <= 0.0 || now < end)
}

impl Moves {
    /// Whether one of its clips runs then: only so long the games draw a model that a sequence
    /// names (its counter: Anno 1800 0x141caa636, Anno 117 0x1424b41db).
    fn is_on(&self, seconds: f64) -> bool {
        let Some((own, _)) = self.at(seconds) else { return false };
        let whole = seconds.max(0.0) * self.speed;
        let now = match (self.length > 0.0, self.is_looped) {
            (false, _) => whole,
            (true, true) => whole % self.length,
            (true, false) => whole.min(self.length),
        };
        let is_last = !self.is_looped && own.end >= self.length;
        runs([own.start, own.end], own.is_endless() || is_last, now)
    }

    /// Whether another sequence that takes its place after so many *seconds* cuts it.
    fn is_cut(&self, seconds: f64) -> bool {
        let counted = self.at(seconds).filter(|own| own.0.loops > 0);
        let counted = counted.map(|(own, _)| [own.start, own.end]);
        fades::is_cut(seconds, (self.length, self.speed, self.is_looped), counted)
    }

    /// All clips that are on it *seconds* after it all began: where in each, and its share.
    fn all(&self, seconds: f64) -> Vec<(&Clipped, f64, f64)> {
        let alone = || self.at(seconds).map(|(own, at)| (own, at, 1.0)).into_iter().collect();
        let is_plain = |own: &Clipped| own.is_endless() && self.is_looped;
        let Some(spans) = self.spans else { return alone() };
        if self.clips.len() == 1 && (spans.falls <= 0.0 || is_plain(&self.clips[0])) {
            return alone();
        }
        let ends = |own: &Clipped| match own.end {
            _ if is_plain(own) => f64::INFINITY,
            end if end > 0.0 => end,
            _ if self.length > 0.0 => self.length,
            _ => f64::INFINITY,
        };
        let runs = |own: &Clipped| Runs { start: own.start, end: ends(own), beside: own.beside };
        let runs: Vec<Runs> = self.clips.iter().map(runs).collect();
        let beat = Beat { length: self.length, speed: self.speed, is_looped: self.is_looped };
        let found = together::all(&runs, beat, spans, seconds);
        if found.is_empty() {
            return alone(); // between two the last one stays
        }
        let placed = |(at, runs, share): (usize, f64, f64)| {
            let own = &self.clips[at];
            let loops = if own.loops == 0 && !self.is_looped { 1 } else { own.loops };
            (own, within(runs / own.scale, own.clip.seconds(), loops), share)
        };
        found.into_iter().map(placed).collect()
    }

    /// The clip that plays *seconds* after it all began, and where in it: `sequence_pose`.
    fn at(&self, seconds: f64) -> Option<(&Clipped, f64)> {
        let whole = seconds.max(0.0) * self.speed;
        let now = match (self.length > 0.0, self.is_looped) {
            (false, _) => whole,
            (true, true) => whole % self.length,
            (true, false) => whole.min(self.length),
        };
        let ends = |own: &Clipped| match own.end {
            _ if self.is_looped && own.is_endless() => f64::INFINITY,
            end if end > 0.0 => end,
            _ if self.length > 0.0 => self.length,
            _ => f64::INFINITY,
        };
        let holds = |own: &Clipped| !self.is_looped && ends(own) >= self.length;
        let begun = || self.clips.iter().filter(|own| own.start <= now);
        // The one that began last wins. Between two the model keeps the last one, and before the
        // first it stands as that begins.
        let live = begun().rfind(|own| now < ends(own) || holds(own)).or(begun().next_back());
        let Some(own) = live else { return Some((self.clips.first()?, 0.0)) };
        let long = own.clip.seconds();
        if self.is_looped && own.is_endless() {
            return Some((own, within(whole / own.scale, long, 0)));
        }
        let loops = if own.loops == 0 && !self.is_looped { 1 } else { own.loops };
        Some((own, within((now - own.start) / own.scale, long, loops)))
    }
}

/// The bones that hold the *corner* with these *four* and their weights, and *more* of all.
pub fn held<'a>(
    four: &'a [f32],
    more: &'a [f32],
    corner: usize,
) -> impl Iterator<Item = (usize, f64)> + 'a {
    let more = more.get(corner * MORE..(corner + 1) * MORE).unwrap_or_default();
    let sets =
        std::iter::once(four).chain(more.as_chunks::<8>().0.iter().map(|own| own.as_slice()));
    let pairs = sets.flat_map(|own| own[..4].iter().zip(&own[4..8]));
    pairs.filter(|own| *own.1 > 0.0).map(|own| (*own.0 as usize, f64::from(*own.1)))
}

/// So many bones are worth a helper of their own, and so many help at the most.
const WORTH: usize = 1500;
const HELPERS: usize = 8;

/// Somebody of a .fc: where they are on their object and what they do.
struct Role {
    timeline: Timeline,
    /// How much further its clips run; None: they do not.
    paced: Option<Paced>,
    /// When they are out; None: always.
    night: Option<Night>,
    /// Where the object stands, and back from where they are put at first.
    owner: Place,
    back: Matrix,
    /// How large they are drawn; None: as their model is.
    size: Option<Size>,
    /// By what their distance is measured.
    measured: Option<Size>,
    /// How much of them the time of the day lets out.
    coming: Coming,
    /// From how far they are seen, and how much of them is.
    reach: Option<Reach>,
    near: Coming,
}

impl Role {
    fn of(own: &Person) -> Option<Self> {
        let mut first = own.owner;
        first.then(own.actor.place);
        let back = back(&first.matrix())?;
        let timeline = own.actor.timeline.clone();
        Some(Self {
            timeline,
            paced: None,
            night: own.night,
            owner: own.owner,
            back,
            size: None,
            measured: None,
            coming: Coming::default(),
            reach: own.reach,
            near: Coming::default(),
        })
    }

    /// Nothing of them is seen, because the camera is so far away.
    fn is_too_far(&self) -> bool {
        self.near.share().is_some_and(|own| own <= 0.0)
    }

    /// What brings them from where they are put at first to where they are.
    /// *eye*: who looks at them; None: they have the size of their model.
    fn way(&self, seconds: f64, eye: Option<&Eye>) -> Matrix {
        let mut now = self.owner;
        now.then(self.timeline.place(seconds));
        let world = now.matrix();
        let way = times(&world, &self.back);
        match (&self.size, eye) {
            (Some(size), Some(eye)) => size.grown(eye, &world, &way),
            _ => way,
        }
    }
}

/// A part that may have simpler meshes, by the way it is drawn (crate::simpler).
struct Far {
    member: usize,
    /// Its materials, those that only its simpler meshes have last (`Covers::more`).
    looks: Range<usize>,
    /// What covers its simpler meshes, until they are read; None: the materials of the finest one.
    covers: Option<Covers>,
    /// Its triangles are turned over.
    turned: bool,
    /// Its finest mesh, and which level that is.
    mesh: (String, usize),
    /// `places::half`.
    around: Option<[f64; 3]>,
}

/// One of its parts.
struct Member {
    /// The same for the same entry of the same file.
    like: u64,
    /// Whose it is, a number in `Figure::roles`, and how it moves in each of their sequences.
    role: Option<usize>,
    by_sequence: Vec<(i64, Moves)>,
    /// The sequences that leave it out though another one of its file names it: it is not drawn.
    /// None: what it plays without a role.
    rests: Vec<Option<i64>>,
    /// The part that this one hangs on in the end, itself when on none; of somebody in a role the
    /// first that they have.
    root: usize,
    /// Its object file or its mesh is in the folders of the people, the mesh of an audience.
    is_person: bool,
    /// Somebody or an animal, on joints.
    is_alive: bool,
    /// Which of the triangles are its own.
    triangles: Range<u32>,
    /// Which of `Figure::places` are its own; empty: it is there once.
    pub copies: Range<u32>,
    /// Its first bone and how many it has.
    first: usize,
    bones: usize,
    /// Where it stands as long as nothing moves it.
    place: Matrix,
    skeleton: Option<Skeleton>,
    /// Its broken pieces fly.
    flight: Option<Flight>,
    /// It is a tree that falls and grows.
    life: Option<Life>,
    rule: Rule,
    moves: Option<Moves>,
    hangs: Option<Hangs>,
    /// What turns it by itself between what it hangs on and its place, and the way back from there.
    turns: Vec<Turn>,
    back: Matrix,
    /// What says when it is seen.
    gates: Vec<Gate>,
    /// How far these have come, and what they let through now; None: not asked yet.
    runs: Vec<Running>,
    shown: Option<gate::Shown>,
    /// It can be half there.
    fades: bool,
    /// Its states give it a colour (Anno 1800).
    is_colored: bool,
}

/// On which joint of which other part it hangs.
struct Hangs {
    host: usize,
    joint: usize,
    /// How large what is around both is, and the way from there to its own place.
    scale: [f64; 3],
    inner: Matrix,
}

#[derive(Default)]
pub struct Figure {
    pub numbers: Vec<f32>,
    /// MORE of each corner; empty: none hangs on more than four bones.
    pub more: Vec<f32>,
    pub first_like: Vec<u32>,
    /// Triangle ranges in figure space, shifted when joined to a static model.
    pub records: Vec<Range<u32>>,
    pub record_names: Vec<String>,
    pub blocks: Vec<Block>,
    pub looks: Vec<Material>,
    /// Which of them only simpler meshes have, and those of the finest mesh of the same part.
    pub only_simpler: Vec<(usize, Range<usize>)>,
    /// The model file that each is on.
    pub files: Vec<String>,
    /// Which object of a scene each is on.
    pub objects: Vec<usize>,
    pub pictures: HashMap<String, Vec<u8>>,
    /// The colour of who owns it; None: nothing of it wears that, or NOT FOUND (`left_out`).
    pub owner: Option<[f64; 3]>,
    /// How relief is looked for, when something of it has any.
    pub rules: SurfaceRules,
    /// Numbers for a separate Anno 1800 renderer, outside the main model's shader.
    pub surface: Option<Arc<SurfaceShader>>,
    pub bones: usize,
    /// Where those of an audience are that are drawn many times.
    pub places: Vec<places::Place>,
    members: Vec<Member>,
    roles: Vec<Option<Role>>,
    /// How one sequence of somebody goes over into the next; None: at once.
    fade: Option<Fade>,
    /// What time it is; None: an even day.
    pub hour: Option<Hour>,
    /// How parts turn, None: they stand still; and what some of them look at.
    turning: Option<Rules>,
    pub view: View,
    mirrored: bool,
    /// Which parts of the list are in it.
    pub taken: Vec<bool>,
    /// Which member each part of the list is.
    among: Vec<Option<usize>>,
    /// The blocks that each part of the list has here.
    pub blocks_of: Vec<(usize, Range<usize>)>,
    /// What each lamp of the list goes with (`Figure::hook`).
    pub lamps: Vec<Option<hook::Hook>>,
    /// The same of its smoke, steam and fire.
    pub effects: Vec<Option<hook::Hook>>,
    /// What is not in it, and why.
    pub left_out: Vec<String>,
    /// The parts that are cloth, and the first corner of each.
    pub cloths: Vec<(usize, u32)>,
    /// Cloths with the logo of an owner: the first corner, and the place of each on it.
    pub logos: Vec<(u32, Vec<[f32; 2]>)>,
    /// The parts with something that sways or has a colour of its own: the first corner and look.
    pub plants: Vec<(usize, u32, usize)>,
    /// The parts that may follow the ground, and where the corners of each begin.
    pub grounded: Vec<(usize, u32)>,
    /// Who may be drawn simpler, and which of the meshes of the crowd each has.
    far: Vec<Far>,
    far_meshes: Vec<usize>,
    pub crowd: Option<Crowd>,
    /// How large people are drawn, and for whom.
    table: Option<unit_scale::Table>,
    /// How the object that is open grows, without its people; None: it keeps one size.
    whole: Option<Size>,
    /// Each step that sizes a part, and by what; None: it does nothing there.
    steps: Vec<(turning::Size, Option<(Size, Matrix)>)>,
    /// The holes of who is half there; None: NOT FOUND, they are whole or not there.
    pub dither: Option<[f32; 2]>,
    /// `fading::mixes`.
    pub mixes: bool,
    /// --still halfway: all that comes and goes by the hour is half there. For checks.
    pub is_halfway: bool,
    eye: Option<Eye>,
    /// By what the distance to the open object is measured, for its people.
    around: Option<Size>,
    /// Everybody is seen, however far away.
    pub sees_all: bool,
}

/// The files of a game that several figures share.
pub struct Reads<'a> {
    pub game: &'a Game,
    surface: Option<Arc<SurfaceShader>>,
    /// How many numbers a model can get (`model_number`).
    numbers: Option<u32>,
    animations: Animations,
    roots: HashMap<String, Rc<(Node, Sequences)>>,
    clips: HashMap<String, Result<Arc<Clip>, String>>,
    /// The animations of each MODEL of a file: a crowd asks for the same ones for everybody.
    lists: HashMap<(String, usize), Rc<Vec<Option<Animation>>>>,
    /// How the clips of these files move each mesh, by the names of both: what is made of that is
    /// there once for a whole crowd.
    bound: HashMap<String, HashMap<String, Option<Bound>>>,
    dyes: Dyes,
    fades: fading::Known,
    /// How clips of one sequence give way: of a thing, and of a person.
    spans: [Option<Spans>; 2],
    /// Why there are none.
    pub no_spans: Option<String>,
}

impl<'a> Reads<'a> {
    pub fn new(game: &'a Game) -> Result<Self, String> {
        let animations = Animations::open(game)?;
        let numbers = model_number::count(game).ok();
        let (roots, clips, lists, bound) = Default::default();
        let dyes = Dyes::default();
        let read = Fade::read(game).and_then(|own| Ok((own, Spans::read(game, own.floor)?)));
        let no_spans = read.as_ref().err().map(|why| format!("no clips together: {why}"));
        let of_two = |(fade, own): (Fade, Spans)| [own, Spans { rises: fade.span, ..own }];
        let spans = read.map_or([None; 2], |own| of_two(own).map(Some));
        let fades = HashMap::new();
        Ok(Self {
            game,
            surface: None,
            numbers,
            animations,
            roots,
            clips,
            lists,
            bound,
            dyes,
            fades,
            spans,
            no_spans,
        })
    }

    pub fn root(&mut self, cfg: &str) -> Result<Rc<(Node, Sequences)>, String> {
        if let Some(own) = self.roots.get(cfg) {
            return Ok(own.clone());
        }
        // The numbers of its entries are those of the file that the game loads.
        let bytes = self.game.bytes(&self.game.loaded_cfg(cfg))?;
        let root = Node::read(&String::from_utf8_lossy(&bytes));
        let sequences = Sequences::read(&root);
        let own = Rc::new((root, sequences));
        self.roots.insert(cfg.to_owned(), own.clone());
        Ok(own)
    }

    /// The *number*th animation of the MODEL *model* in the file *cfg*, whose text is *root*.
    pub fn clip_of(
        &mut self,
        cfg: &str,
        root: &Node,
        model: usize,
        number: usize,
    ) -> Option<Arc<Clip>> {
        let known = self.list(cfg, root, model);
        let own = known.get(number).cloned().flatten().filter(|own| !own.file.is_empty())?;
        self.clip(&own.file).ok()
    }

    /// The animations of the MODEL *model* in the file *cfg*, whose text is *root*.
    fn list(&mut self, cfg: &str, root: &Node, model: usize) -> Rc<Vec<Option<Animation>>> {
        let read = || Rc::new(self.animations.of(self.game, cfg, root, model));
        self.lists.entry((cfg.to_owned(), model)).or_insert_with(read).clone()
    }

    fn clip(&mut self, file: &str) -> Result<Arc<Clip>, String> {
        let read = || self.animations.clip(self.game, file).map(Arc::new);
        self.clips.entry(file.to_owned()).or_insert_with(read).clone()
    }

    /// Whether that sequence leaves out the model of the *part*, which another one of its file
    /// names. Then no clip starts for it and the games do not draw it: a clip counts only if its
    /// animation can play (Anno 1800 0x141dbc620, Anno 117 0x142477cf0). In Anno 1800 that is only
    /// one that moves a joint of the *mesh*: 0x1423a8ac0 leaves at 0x1423a8b14 without tracks, at
    /// 0x1423a8b1c without joints, and with nothing at its end when no name is in both. Anno 117
    /// asks for no joints there. With a sequence without any clips they draw none of these models
    /// (`Sequences::puts_away`).
    fn rests(&mut self, part: &Part, plays: Option<i64>, mesh: &rdm::Model) -> bool {
        let Ok(own) = self.root(&part.cfg) else { return false };
        let (root, sequences) = &*own;
        let names = |own: &Sequence| own.clips.iter().any(|own| own.model == part.entry);
        let playing = sequences.all.iter().find(|own| Some(own.id) == plays);
        let is_told = |_: &&Sequence| sequences.all.iter().any(names);
        let Some(playing) = playing.filter(is_told) else { return false };
        let known = self.list(&part.cfg, root, part.entry);
        let bones = (self.game.which == Which::Anno1800).then(|| Skeleton::of(mesh));
        let mut can = |own: &Animation| {
            let is_one = own.scale != 0.0 && !own.file.is_empty();
            is_one && bones.as_ref().is_none_or(|bones| self.moves_any(&own.file, bones.as_ref()))
        };
        let mut mine = playing.clips.iter().filter(|own| own.model == part.entry);
        !mine.any(|own| known.get(own.animation).and_then(Option::as_ref).is_some_and(&mut can))
    }

    /// Whether the clip in that *file* moves one of these *bones*. What cannot be read is told
    /// elsewhere, and its model stays.
    fn moves_any(&mut self, file: &str, bones: Option<&Skeleton>) -> bool {
        self.clip(file).map_or(true, |clip| bones.is_some_and(|own| own.bind(&clip).is_some()))
    }

    fn bound(
        &mut self,
        mesh: &str,
        file: &str,
        makes: impl FnOnce() -> Option<Bound>,
    ) -> Option<Bound> {
        if let Some(own) = self.bound.get(mesh).and_then(|own| own.get(file)) {
            return own.clone();
        }
        let own = makes();
        self.bound.entry(mesh.into()).or_default().insert(file.into(), own.clone());
        own
    }

    /// Whether the *part* is somebody or an animal: its mesh, its object file or one of its
    /// animations is in the folders of those. The horses of a chariot have their mesh beside it.
    fn is_alive(&mut self, part: &Part) -> bool {
        let shared: &[&str] = match self.game.which {
            Which::Anno1800 => &[],
            Which::Anno117 => &SHARED_117,
        };
        let is_theirs = |file: &str| {
            let file = file.to_lowercase().replace('\\', "/");
            [PEOPLE, ANIMALS].iter().chain(shared).any(|own| file.contains(own))
        };
        if is_theirs(&part.cfg) || is_theirs(&part.mesh) {
            return true;
        }
        let Ok(own) = self.root(&part.cfg) else { return false };
        let known = self.list(&part.cfg, &own.0, part.entry);
        known.iter().flatten().any(|own| is_theirs(&own.file))
    }

    /// How the *part* with that *skeleton* moves, and what of it cannot be read.
    fn moves(
        &mut self,
        part: &Part,
        plays: Option<i64>,
        skeleton: &Skeleton,
    ) -> (Option<Moves>, Rule, Vec<String>) {
        let Ok(own) = self.root(&part.cfg) else { return (None, Rule::LIVE_117, Vec::new()) };
        let (root, sequences) = &*own;
        let rule = self.animations.rule(root);
        let playing = |own: &&Sequence| Some(own.id) == plays;
        let Some(sequence) = sequences.all.iter().find(playing) else {
            return (None, rule, Vec::new());
        };
        let known = self.list(&part.cfg, root, part.entry);
        let (mut clips, mut problems) = (Vec::new(), Vec::new());
        for own in sequence.clips.iter().filter(|own| own.model == part.entry) {
            let named = known.get(own.animation).cloned().flatten();
            // The games do not play one with the scale 0.
            let named = named.filter(|named| named.scale != 0.0 && !named.file.is_empty());
            let Some(Animation { file, scale, loops }) = named else { continue };
            match self.clip(&file) {
                Ok(clip) => {
                    if let Some(bound) = self.bound(&part.mesh, &file, || skeleton.bind(&clip)) {
                        let (start, end) = (own.start, own.end);
                        let beside = own.beside;
                        clips.push(Clipped { clip, bound, start, end, scale, loops, beside });
                    }
                }
                Err(why) => problems.push(why),
            }
        }
        let first = clips.first().map_or(0.0, |own| own.clip.seconds() * own.scale);
        let length = if sequence.length > 0.0 { sequence.length } else { first };
        let (speed, is_looped) = (sequence.speed, sequence.is_looped);
        let is_person = part.cfg.to_lowercase().contains(PEOPLE);
        let moves = (!clips.is_empty()).then_some(Moves {
            clips,
            speed,
            is_looped,
            length,
            spans: self.spans[usize::from(is_person)],
        });
        (moves, rule, problems)
    }
}

/// The matrix, so many times as large about the middle of the space.
pub fn sized(own: &Matrix, size: f64) -> Matrix {
    std::array::from_fn(|at| if at % 4 == 3 { own[at] } else { own[at] * size })
}

/// What a figure goes over from: another sequence of the same file.
pub struct Before<'a> {
    pub figure: &'a Figure,
    /// For each of its parts the same one of that, see `Figure::same_in`.
    pub same: &'a [Option<usize>],
    /// The seconds that it has played, and how much of it there still is.
    pub seconds: f64,
    pub share: f64,
}

impl Before<'_> {
    /// What the same part as that with this *number* does there.
    fn layers(&self, number: usize) -> Vec<Layer<'_>> {
        let own = self.same.get(number).copied().flatten();
        let Some(own) = own.map(|own| &self.figure.members[own]) else { return Vec::new() };
        let mut found = own.layers(&self.figure.plays(own, self.seconds));
        found.iter_mut().for_each(|own| own.share *= self.share);
        found
    }
}

/// What a part does at a second.
struct Played {
    plays: Vec<fades::Layer>,
    scale: f64,
    /// Nothing of it is seen.
    is_shut: bool,
}

impl Member {
    /// The time that its gates go by. The clock of somebody who plays several sequences knows which
    /// one is on, so it wants the *whole* time since the first; any other the time of what plays
    /// now, *local*.
    fn of_gates(&self, whole: f64, local: f64) -> f64 {
        let knows = |own: &Gate| own.clocks.iter().any(|clock| clock.script.is_some());
        if self.gates.iter().any(knows) { whole } else { local }
    }

    /// The clips of what it plays.
    fn layers<'a>(&'a self, plays: &[fades::Layer]) -> Vec<Layer<'a>> {
        let mut found = Vec::new();
        for &(played, seconds, share) in plays {
            let Some(moves) = self.moves_in(played) else { continue };
            let layer = |(own, seconds, part): (&'a Clipped, f64, f64)| Layer {
                clip: &own.clip,
                bound: &own.bound,
                seconds,
                share: share * part,
            };
            found.extend(moves.all(seconds).into_iter().map(layer));
        }
        found
    }

    /// None: it has no joints.
    fn pose(&self, plays: &[fades::Layer]) -> Option<Vec<Matrix>> {
        self.pose_after(plays, Vec::new())
    }

    /// *before*: what it still does of another sequence.
    fn pose_after(&self, plays: &[fades::Layer], before: Vec<Layer>) -> Option<Vec<Matrix>> {
        let mut layers = self.layers(plays);
        if !layers.is_empty() && !before.is_empty() {
            let left: f64 = before.iter().map(|own| own.share).sum();
            layers.iter_mut().for_each(|own| own.share *= 1.0 - left);
            layers.extend(before);
        }
        Some(self.skeleton.as_ref()?.pose(&layers, self.rule))
    }

    /// Whether the game draws it then, by the clip that what it *played* has for it.
    fn is_used(&self, played: Option<i64>, seconds: f64) -> bool {
        let is_known = |own: &(i64, Moves)| Some(own.0) == played;
        if self.rests.contains(&played) {
            return false;
        }
        if played.is_some() && !self.by_sequence.iter().any(is_known) {
            return true; // a sequence that its file does not have
        }
        self.moves_in(played).is_none_or(|own| own.is_on(seconds))
    }

    /// How it moves in the sequence with that number.
    fn moves_in(&self, played: Option<i64>) -> Option<&Moves> {
        let known = self.by_sequence.iter().find(|own| Some(own.0) == played);
        known.map(|own| &own.1).or(self.moves.as_ref())
    }
}

/// How large each side of the matrix is.
fn sizes(own: &Matrix) -> [f64; 3] {
    [0, 4, 8].map(|at| own[at].hypot(own[at + 1]).hypot(own[at + 2]))
}

/// Which joint of the *mesh* that is.
fn joint_of(mesh: &rdm::Model, joint: &Joint) -> Option<usize> {
    if joint.hash == 0 {
        return Some(joint.number as usize).filter(|&number| number < mesh.skeleton.len());
    }
    let hash = |name: &str| rdm::fnv1a(name.trim_end_matches('\0').as_bytes());
    mesh.skeleton.iter().position(|own| own.hash == joint.hash || hash(&own.name) == joint.hash)
}

/// How much lower the ground has a *part* whose joints move it. Anno 1800 lowers each corner after the joints moved it,
/// by the height of its object (model_common.fxh:141 to 148, model_base.fxh:485): on flat ground all of it by the same.
/// No such mesh of the game has a material that follows in another way.
fn sinks(part: &Part, mesh: &rdm::Model, which: Which) -> f64 {
    if which != Which::Anno1800
        || part.kind != Kind::Model
        || !mesh.is_skinned
        || !part.hung.is_empty()
    {
        return 0.0;
    }
    let mut groups = mesh.meshes.iter().flat_map(|own| &own.groups);
    let follows = groups.all(|own| {
        let material = part.materials.get(own.material as usize);
        let follow = material.and_then(|own| own.follow);
        follow.is_some_and(|own| !own.is_absolute && !own.is_weighted)
    });
    if follows { part.above_ground } else { 0.0 }
}

/// Whether something hangs on a joint of that part: the game leaves it where the joint is.
fn carries(found: &Parts, number: usize) -> bool {
    let on_it = |own: &Vec<Hung>| own.last().is_some_and(|own| own.host == Some(number));
    found.all.iter().any(|own| on_it(&own.hung))
        || found.lamps.iter().any(|own| on_it(&own.hung))
        || found.effects.iter().any(|own| on_it(&own.hung))
}

impl Figure {
    /// The *cfg* that plays the *sequence*, None: its own first one, with what is mounted on it.
    pub fn read(
        reads: &mut Reads,
        cfg: &str,
        mounts: &[Mount],
        sequence: Option<i64>,
    ) -> Result<Self, String> {
        Self::read_with(reads, cfg, mounts, sequence, false).map(|own| own.0)
    }

    /// The same with its cloth, for who can move it (`crate::cloth::Cloths`), and with what the game
    /// paints on the ground under it: for a gun, which stands still.
    pub fn with_cloth(
        reads: &mut Reads,
        cfg: &str,
        mounts: &[Mount],
        sequence: i64,
    ) -> Result<(Self, Option<Woven>), String> {
        Self::read_with(reads, cfg, mounts, Some(sequence), true)
    }

    fn read_with(
        reads: &mut Reads,
        cfg: &str,
        mounts: &[Mount],
        sequence: Option<i64>,
        has_cloth: bool,
    ) -> Result<(Self, Option<Woven>), String> {
        let game = reads.game;
        let play = Play { sequence, ..Play::default() };
        let wish = Wish { play, variant: 0, ground: 0.0, random: &|| 0 };
        let found = with_mounts(cfg, mounts, &wish, game);
        let mut meshes: HashMap<String, Option<Rc<rdm::Model>>> = HashMap::new();
        let mut mesh = |name: &str| {
            let read = || rdm::read(&game.bytes(name).ok()?, false).ok().map(Rc::new);
            meshes.entry(name.to_owned()).or_insert_with(read).clone()
        };
        let mut loom = if has_cloth { Loom::new(game, &found, &mut mesh) } else { None };
        let cloth = |name: &str| loom.as_ref()?.mesh(name);
        let mut own = Self::of_parts(reads, cfg, &found, &mut mesh, &cloth, |number, _| {
            found.all[number].kind != Kind::Decal || has_cloth && found.all[number].hung.is_empty()
        });
        own.left_out.extend(found.missing.iter().map(|own| format!("NOT FOUND: {own}")));
        own.left_out.extend(found.not_drawn.iter().map(|own| format!("NOT DRAWN: {own}")));
        let flat = |own: &&Part| matches!(own.kind, Kind::Decal | Kind::Cloth);
        let flat =
            found.all.iter().zip(&own.taken).filter(|own| !own.1).map(|own| own.0).filter(flat);
        own.left_out.extend(flat.map(|own| format!("NOT DRAWN: a {:?} of {}", own.kind, own.cfg)));
        if own.first_like.is_empty() {
            return Err(format!("{cfg}: no triangles"));
        }
        let names = own.looks.iter().flat_map(|own| {
            [&own.diffuse, &own.normal, &own.metallic, &own.night_glow, &own.occlusion]
        });
        let masks = own.looks.iter().filter_map(|own| match &own.dye {
            Dye::None => None,
            Dye::Owner { mask } | Dye::Palette { mask, .. } => mask.as_ref(),
        });
        let logos = own.looks.iter().filter_map(|own| Some(&own.logo.as_ref()?.picture));
        let layers = own.looks.iter().flat_map(|own| own.layers.pictures()).chain(logos);
        if game.which == Which::Anno1800 {
            let surface = reads.surface.get_or_insert_with(|| Arc::new(game.surfaces().2));
            own.left_out.extend(surface.missing.iter().map(|why| format!("NOT FOUND: {why}")));
            own.surface = Some(surface.clone());
        }
        if own.looks.iter().any(|own| own.layers.relief.is_some()) {
            own.rules = SurfaceRules::read(game);
            let told = own.rules.missing.iter().map(|own| format!("NOT FOUND: {own}"));
            own.left_out.extend(told);
        }
        let wanted: HashSet<String> =
            names.flatten().chain(masks).chain(layers).map(|name| name.to_lowercase()).collect();
        if own.looks.iter().any(|own| matches!(own.dye, Dye::Owner { .. })) {
            let told = |why| own.left_out.push(format!("NOT FOUND, no colour of an owner: {why}"));
            own.owner = game.owner_color().map_err(told).ok();
        }
        let read = game.all(|name| wanted.contains(name)).into_iter();
        own.pictures = read.filter_map(|(name, bytes)| Some((name, bytes.ok()?))).collect();
        if let Some(loom) = &mut loom {
            for &(number, first) in &own.cloths {
                loom.hangs(number, &found.all[number], first, &UNMOVED);
            }
        }
        Ok((own, loom.and_then(Loom::ends)))
    }

    /// Those of the parts that *found* lists and *keeps* wants, without their pictures. *name*: the .cfg that is open; *mesh*: reads the .rdm with that name; *cloth*: as it is woven, None: left out.
    pub fn of_parts(
        reads: &mut Reads,
        name: &str,
        found: &Parts,
        mesh: &mut dyn FnMut(&str) -> Option<Rc<rdm::Model>>,
        cloth: &dyn Fn(&str) -> Option<Rc<rdm::Model>>,
        keeps: impl Fn(usize, &rdm::Model) -> bool,
    ) -> Self {
        let mut own = Self {
            mirrored: is_mirrored(reads.game.which),
            turning: reads.game.turning().ok().copied(),
            taken: vec![false; found.all.len()],
            roles: found.people.iter().map(Role::of).collect(),
            ..Self::default()
        };
        own.gets_sizes(reads, name, found);
        own.gets_paces(reads, found);
        own.left_out.extend(reads.no_spans.clone());
        if !found.people.is_empty() {
            let fade = Fade::read(reads.game);
            own.fade = fade.map_err(|why| own.left_out.push(format!("no fading: {why}"))).ok();
        }
        if !found.people.is_empty() || found.all.iter().any(|own| !own.gates.is_empty()) {
            let dither = fading::pattern(reads.game);
            own.dither = dither.map_err(|why| own.left_out.push(why)).ok();
            own.mixes = fading::mixes(reads.game);
            own.is_halfway = crate::stays("halfway");
        }
        // Whose each part is; a crowd has thousands of both.
        let mut whose = vec![None; found.all.len()];
        for (at, person) in found.people.iter().enumerate().rev() {
            person.parts.clone().for_each(|number| whose[number] = Some(at));
        }
        // Where each part of the list is among the members.
        let mut among = vec![None; found.all.len()];
        let square = Rc::new(crate::model::flat_square());
        for (number, part) in found.all.iter().enumerate() {
            let is_cloth = part.kind == Kind::Cloth;
            let woven = if is_cloth { cloth(&part.mesh) } else { None };
            if is_cloth && woven.is_none() {
                continue;
            }
            let read = || match part.kind {
                Kind::Decal => Some(square.clone()),
                _ => mesh(&part.mesh),
            };
            let Some(mesh) = woven.or_else(read) else {
                own.left_out.push(format!("NOT DRAWN: {}", part.mesh));
                continue;
            };
            if !keeps(number, &mesh) {
                continue;
            }
            own.taken[number] = true;
            among[number] = Some(own.members.len());
            let role = whose[number];
            if is_cloth {
                own.cloths.push((number, (own.numbers.len() / EACH) as u32));
            }
            if part.materials.iter().any(|own| own.sway.is_some() || !own.colors.is_empty()) {
                own.plants.push((number, (own.numbers.len() / EACH) as u32, own.looks.len()));
            }
            let begins = (own.numbers.len() / EACH) as u32;
            let first_block = own.blocks.len();
            let sinks = sinks(part, &mesh, reads.game.which);
            if sinks == 0.0 {
                own.add(part, role, &mesh, reads);
            } else if role.is_some() || carries(found, number) {
                own.left_out.push(format!(
                    "NOT ON THE GROUND, {sinks:.3} m off, because it is a person or carries something: {}",
                    part.mesh
                ));
                own.add(part, role, &mesh, reads);
            } else {
                let mut lower = part.clone();
                lower.place.position[1] -= sinks;
                own.add(&lower, role, &mesh, reads);
            }
            own.blocks_of.push((number, first_block..own.blocks.len()));
            if part.materials.iter().any(|own| own.logo.is_some()) {
                let mut at = begins;
                for own_mesh in &mesh.meshes {
                    own.logos.push((at, own_mesh.second_uvs.clone()));
                    at += own_mesh.positions.len() as u32;
                }
            }
            let flies = own.members.last().is_some_and(|own| own.flight.is_some());
            let is_rigid = !mesh.is_skinned && !flies && !is_cloth && part.places.is_empty();
            if is_rigid && role.is_none() && part.hung.is_empty() {
                own.grounded.push((number, begins));
            }
        }
        own.gets_simpler(reads, mesh);
        for (number, part) in found.all.iter().enumerate() {
            let (Some(hung), Some(member)) = (part.hung.last(), among[number]) else { continue };
            let host = hung.host.filter(|&host| among[host].is_some());
            let joint = host.and_then(|host| joint_of(&*mesh(&found.all[host].mesh)?, &hung.joint));
            let parent = hung.parent.matrix();
            let (Some(host), Some(joint), Some(out)) = (host, joint, back(&parent)) else {
                own.left_out.push(format!("NOT DRAWN: {} hangs on nothing", part.mesh));
                own.members[member].place = GONE;
                continue;
            };
            let inner = times(&out, &own.members[member].place);
            let host = among[host].unwrap_or_default();
            let hangs = Hangs { host, joint, scale: sizes(&parent), inner };
            own.members[member].hangs = Some(hangs);
        }
        let roots: Vec<usize> = (0..own.members.len()).map(|at| own.find_root(at)).collect();
        own.members.iter_mut().zip(roots).for_each(|(own, root)| own.root = root);
        own.among = among;
        let lamps = found.lamps.iter().enumerate().map(|(number, lamp)| {
            let has = |own: &Person| own.lamps.iter().any(|own| own.0 == number);
            own.hook(
                found,
                (&lamp.hung, &lamp.place, &lamp.turns),
                found.people.iter().position(has),
                mesh,
            )
        });
        own.lamps = lamps.collect();
        let effects = found.effects.iter().enumerate().map(|(number, effect)| {
            let has = |own: &Person| own.effects.iter().any(|own| own.0 == number);
            let whose = found.people.iter().position(has);
            own.hook(found, (&effect.hung, &effect.place, &effect.turns), whose, mesh)
        });
        own.effects = effects.collect();
        own
    }

    /// Which of the *parts* are trees that fall and grow.
    pub fn live(
        &mut self,
        parts: &[Part],
        reads: &mut Reads,
        life: impl Fn(&Part) -> Option<Life>,
    ) {
        for (member, part) in self.among.iter().zip(parts) {
            let Some(life) = life(part) else { continue };
            let Some(member) = member.filter(|own| self.members[*own].bones == 1) else { continue };
            self.members[member].life = Some(life);
            self.members[member].fades |=
                fading::can(&part.materials, reads.game, &mut reads.fades);
        }
    }

    /// How much of somebody is to be seen, 0 to 1.
    fn is_there(&self, role: &Role, seconds: f64) -> f64 {
        let day = self.hour.unwrap_or(Hour::plain(false)).day();
        let out = |own: Night| f64::from(u8::from(own.is_out(day)));
        let share = role.coming.share().or_else(|| role.night.map(out)).unwrap_or(1.0);
        share * role.near.share().unwrap_or(1.0) * role.timeline.opacity(seconds)
    }

    /// Those who come out or go home are on their way: it is the second *now* of the clock.
    /// So do the parts that wait for a state. *seconds*: the time of the part with that number.
    /// Whether others than before are too far away now to be seen.
    pub fn comes(&mut self, now: f64, seconds: impl Fn(usize) -> f64) -> bool {
        let hour = self.hour.unwrap_or(Hour::plain(false));
        let day = hour.day();
        for number in 0..self.members.len() {
            if self.members[number].gates.is_empty() {
                continue;
            }
            let is_day_part = |own| hour.shows(own);
            let own = &self.members[number];
            let seconds = seconds(own.root);
            let seconds = own.of_gates(seconds, self.plays(own, seconds)[0].1);
            let own = &mut self.members[number];
            let shown = gate::through(&own.gates, &mut own.runs, seconds, now, is_day_part);
            own.shown = Some(shown);
        }
        // All at one building are as far away as it is.
        let around = self.around.as_ref().zip(self.eye.as_ref()).filter(|_| !self.sees_all);
        let far = around.map(|(own, eye)| own.to_box(eye, &UNMOVED));
        let mut has_changed = false;
        for own in self.roles.iter_mut().flatten() {
            if let Some(night) = own.night {
                own.coming.step(now, night.is_out(day), night.seconds);
            }
            if let Some(reach) = own.reach {
                let was_gone = own.is_too_far();
                own.near.step(now, far.is_none_or(|far| reach.is_seen(far)), reach.seconds);
                has_changed |= own.is_too_far() != was_gone;
            }
        }
        has_changed
    }

    /// The bones of those who are half there, and how much of them is not. *seconds*: the time of
    /// the part with that number.
    pub fn faded(&self, seconds: impl Fn(usize) -> f64) -> Vec<(Range<usize>, f32)> {
        if self.dither.is_none() {
            return Vec::new();
        }
        let one = |own: &Member| {
            let there = self.half(own, &seconds)?;
            Some((own.first..own.first + own.bones, (1.0 - there) as f32))
        };
        self.members.iter().filter_map(one).collect()
    }

    /// Which member that *part* of the object is; None: it is not in it.
    pub fn member_of(&self, part: usize) -> Option<usize> {
        *self.among.get(part)?
    }

    /// Where the part with that *number* is drawn at that second, in the game's space. None: it is not seen.
    pub fn drawn_at(&self, number: usize, seconds: f64) -> Option<Matrix> {
        let place = self.placed(number, seconds).or_else(|| self.hung_at(number, seconds))?;
        let is_somebodys = self.members[number].role.is_some();
        Some(if is_somebodys { place } else { sized(&place, self.whole_size()) })
    }

    /// How much of that member is there. None: all or nothing.
    fn half(&self, own: &Member, seconds: impl Fn(usize) -> f64) -> Option<f64> {
        if self.is_halfway && own.fades {
            return Some(0.5);
        }
        let role = own.role.and_then(|role| self.roles[role].as_ref());
        let there = role.map_or(1.0, |role| self.is_there(role, seconds(own.root)));
        let part = own.shown.filter(|_| own.fades).map_or(1.0, |own| own.color[3]);
        let life = own.life.filter(|_| own.fades);
        let life = life.map_or(1.0, |life| life.is_there(seconds(own.root)));
        Some(there * part * life).filter(|&own| own > 0.0 && own < 1.0)
    }

    /// The triangles of those of `faded`, where the game mixes them; in the order of the mesh.
    pub fn mixed(&self, seconds: impl Fn(usize) -> f64) -> Vec<Range<u32>> {
        if !self.mixes {
            return Vec::new();
        }
        let is_half =
            |own: &&Member| !own.triangles.is_empty() && self.half(own, &seconds).is_some();
        let own = self.members.iter().filter(is_half).map(|own| own.triangles.clone());
        let mut found: Vec<_> = own.collect();
        found.sort_unstable_by_key(|own| own.start);
        found
    }

    /// How much of that *part* of the object its states show now, 0 to 1. None: it waits for none, or was not asked yet.
    pub fn shown_of(&self, part: usize) -> Option<f64> {
        let own = &self.members[self.member_of(part)?];
        let shown = own.shown?;
        let is_shut = shown.color[3] <= 0.0 || shown.scale <= 0.0;
        Some(if is_shut {
            0.0
        } else if own.fades {
            shown.color[3]
        } else {
            1.0
        })
    }

    /// The bones of the parts that their states have coloured, and the colour as `tone::packed`
    /// has it.
    pub fn colored(&self) -> Vec<(Range<usize>, [f32; 2])> {
        let one = |own: &Member| {
            let color = own.shown.filter(|_| own.is_colored)?.color;
            let packed = anno_files::tone::packed([color[0], color[1], color[2]]);
            (packed != [0.0; 2]).then_some((own.first..own.first + own.bones, packed))
        };
        self.members.iter().filter_map(one).collect()
    }

    /// Those who go about on a way that no .fc says: carts, hunters, people of the fields.
    fn gets_paces(&mut self, reads: &mut Reads, found: &Parts) {
        let is_on_its_own = |own: &Person| own.actor.guid == 0;
        // Anno 117 asks for no speed over the ground.
        if reads.game.which == Which::Anno117 || !found.people.iter().any(is_on_its_own) {
            return;
        }
        let Some(ends) = cart_traffic::way_ends(reads.game) else {
            let why = "NOT FOUND in the exe: where on their way feet and wheels follow the speed";
            self.left_out.push(why.into());
            return;
        };
        for (role, person) in self.roles.iter_mut().zip(&found.people) {
            let (Some(role), Some(cfg)) = (role, &person.actor.cfg) else { continue };
            if !is_on_its_own(person) {
                continue;
            }
            let Ok(all) = reads.root(cfg) else { continue };
            let speed = |id| Some(all.1.all.iter().find(|own| own.id == id)?.speed);
            role.paced = Paced::of(&role.timeline, ends, speed);
        }
    }

    /// Find how large the game draws the object *name* itself, the people and the parts that have a
    /// size of their own.
    fn gets_sizes(&mut self, reads: &mut Reads, name: &str, found: &Parts) {
        let turns = found.all.iter().map(|own| &own.turns);
        let turns = turns.chain(found.lamps.iter().map(|own| &own.turns));
        let turns = turns.chain(found.effects.iter().map(|own| &own.turns)).flatten();
        let steps: Vec<&turning::Size> = turns
            .filter_map(
                |own| if let turning::Moves::Size(own) = &own.moves { Some(own) } else { None },
            )
            .collect();
        let table = match unit_scale::Table::read(reads.game) {
            Ok(own) => own,
            Err(why) => {
                return self.left_out.push(format!("people and parts keep one size: {why}"));
            }
        };
        self.around = reads.root(name).ok().and_then(|own| table.measured(&own.0));
        self.whole = reads.root(name).ok().and_then(|own| table.size(name, &own.0));
        for (role, person) in self.roles.iter_mut().zip(&found.people) {
            let (Some(role), Some(cfg)) = (role, &person.actor.cfg) else { continue };
            let Ok(own) = reads.root(cfg) else { continue };
            (role.size, role.measured) = (table.size(cfg, &own.0), table.measured(&own.0));
        }
        for step in steps {
            if self.steps.iter().any(|own| own.0 == *step) {
                continue;
            }
            let (cfg, place) = &step.whole.measured;
            let size = reads.root(cfg).ok().and_then(|own| table.part(step, &own.0));
            self.steps.push((step.clone(), size.map(|own| (own, place.matrix()))));
        }
        self.table = Some(table);
    }

    /// The camera stands there in the picture, with that angle from top to bottom.
    pub fn looked_at(&mut self, [x, y, z]: Point, angle: f64) {
        let x = if self.mirrored { -x } else { x };
        self.eye = self.table.as_ref().map(|own| own.eye([x, y, z], angle));
    }

    /// Find the simpler meshes of all who can have them.
    fn gets_simpler(
        &mut self,
        reads: &mut Reads,
        mesh: &mut dyn FnMut(&str) -> Option<Rc<rdm::Model>>,
    ) {
        let game = reads.game;
        let rules = if self.far.is_empty() { None } else { simpler::Rules::read(game) };
        let Some(rules) = rules else { return self.far.clear() };
        let (mut known, mut meshes) = (HashMap::<_, Option<usize>>::new(), Vec::new());
        for mut own in std::mem::take(&mut self.far) {
            let covers = own.covers.take();
            let key = (own.mesh.clone(), covers.as_ref().map(|own| own.parts.clone()));
            let number = *known.entry(key).or_insert_with(|| {
                let (name, first) = (&own.mesh.0, own.mesh.1);
                let finest = mesh(name)?;
                meshes.push(Meshes::read(game, (name, first, &finest), covers.as_ref(), &rules)?);
                Some(meshes.len() - 1)
            });
            if let Some(number) = number {
                self.far.push(own);
                self.far_meshes.push(number);
            }
        }
        self.crowd = (!meshes.is_empty()).then(|| Crowd::new(rules, meshes));
    }

    /// Whoever can be drawn simpler, with the blocks of each: their numbers here and those of
    /// their materials in the file.
    pub fn far(&self) -> impl Iterator<Item = Finest<'static>> + '_ {
        self.far.iter().zip(&self.far_meshes).map(|(own, &mesh)| {
            let member = &self.members[own.member];
            let blocks = self.blocks.iter().enumerate();
            let blocks = blocks.filter(|(_, block)| own.looks.contains(&block.material));
            let blocks = blocks.map(|(at, block)| (at, (block.material - own.looks.start) as u32));
            Finest {
                member: own.member,
                mesh,
                around: own.around,
                bone: member.first,
                turned: own.turned,
                blocks: blocks.collect(),
                more: Vec::new(),
            }
        })
    }

    /// Where the part with that *number* stands at its own second, in the game's space. None: it
    /// is not seen, or it hangs on something.
    pub fn placed(&self, number: usize, seconds: f64) -> Option<Matrix> {
        let own = self.members.get(number).filter(|own| own.hangs.is_none())?;
        let role = own.role.and_then(|role| self.roles[role].as_ref());
        if role.is_some_and(|role| role.timeline.opacity(seconds) <= 0.0) {
            return None;
        }
        let way = role.map(|role| role.way(seconds, self.eye.as_ref()));
        let place = self.turned(own, seconds, way.as_ref()).unwrap_or(own.place);
        Some(way.map_or(place, |way| times(&way, &place)))
    }

    /// The same for one that hangs on something. None: it is not seen, or it hangs on nothing.
    pub fn hung_at(&self, number: usize, seconds: f64) -> Option<Matrix> {
        let host = |at: &usize| Some(self.members[*at].hangs.as_ref()?.host);
        host(&number)?;
        let all = std::iter::successors(Some(number), host).take(self.members.len());
        let all: Vec<usize> = all.collect();
        let around = |own: &[usize]| Some((*own.iter().min()?, *own.iter().max()?));
        let (low, high) = around(&all)?;
        let bones = self.members[low..=high].iter().map(|own| own.bones).sum();
        let mut found = vec![GONE; bones];
        let stands = self.pose_some(low..high + 1, Some(&all), None, |_| seconds, true, &mut found);
        stands[number - low].filter(|own| own[15] != 0.0)
    }

    /// How far the camera is from whoever has the part with that *number*, squared, as the game
    /// measures it. None: nobody has it.
    pub fn far_away(&self, number: usize, seconds: f64) -> Option<f64> {
        let (role, world) = self.owner_of(number, seconds)?;
        Some(role.measured.as_ref()?.measured_by(self.eye.as_ref()?, &world))
    }

    /// How many times larger than their model whoever has the part with that *number* is drawn. None: nobody has it.
    pub fn grown(&self, number: usize, seconds: f64) -> Option<f64> {
        let (role, world) = self.owner_of(number, seconds)?;
        let size = role.size.as_ref().zip(self.eye.as_ref());
        Some(size.map_or(1.0, |(own, eye)| own.scale(eye, &world)))
    }

    /// Whoever has the part with that *number*, and where they are.
    fn owner_of(&self, number: usize, seconds: f64) -> Option<(&Role, Matrix)> {
        let role = self.roles[self.members.get(number)?.role?].as_ref()?;
        let mut world = role.owner;
        world.then(role.timeline.place(seconds));
        Some((role, world.matrix()))
    }

    /// The part that the one with that *number* hangs on in the end, itself when on none.
    fn find_root(&self, number: usize) -> usize {
        let role = self.members[number].role;
        let is_first = |own: &Member| own.role == role && !own.triangles.is_empty();
        if let Some(first) = role.and_then(|_| self.members.iter().position(is_first)) {
            return first;
        }
        let up = |&at: &usize| self.members[at].hangs.as_ref().map(|own| own.host);
        let chain = std::iter::successors(Some(number), up).take(self.members.len());
        chain.last().unwrap_or(number)
    }

    /// Its triangles part by part: which they are, the number of the part and its `root`.
    pub fn runs(&self) -> impl Iterator<Item = (Range<u32>, usize, usize)> + '_ {
        let own = self.members.iter().enumerate();
        own.map(|(number, own)| (own.triangles.clone(), number, own.root))
    }

    /// Whether the part with that *number* is the body of somebody or of an animal: it never comes
    /// apart.
    pub fn is_body(&self, number: usize) -> bool {
        let own = &self.members[number];
        own.is_alive || own.is_person && own.skeleton.is_some()
    }

    /// How far the part with that *number* has gone between two moments, if it is somebody who
    /// has a place on an object. In the viewer's space.
    pub fn gone(&self, number: usize, [from, to]: [f64; 2]) -> Option<[f64; 3]> {
        let role = self.roles[self.members[number].role?].as_ref()?;
        let [from, to] = [from, to].map(|seconds| {
            let mut own = role.owner;
            own.then(role.timeline.place(seconds));
            own.position
        });
        let side = if self.mirrored { -1.0 } else { 1.0 };
        Some([side * (to[0] - from[0]), to[1] - from[1], to[2] - from[2]])
    }

    /// How far from its place at the second *from* somebody will stand who is not seen then, in the
    /// middle of the time that they are: a parade does not come for minutes, and until then all of
    /// it is in the middle of the model (app/timetables.py). None: they are seen, or never are.
    pub fn stands_later(&self, number: usize, from: f64) -> Option<[f64; 3]> {
        let timeline = &self.roles[self.members[number].role?].as_ref()?.timeline;
        if timeline.opacity(from) > 0.0 {
            return None;
        }
        let whole = (timeline.length as f64 / 1e3).min(PLAYED);
        let looks = (0..LOOKS).map(|look| whole * f64::from(look) / f64::from(LOOKS));
        let seen: Vec<f64> = looks
            .filter(|&at| timeline.opacity(at) > 0.0 && timeline.place(at).position != [0.0; 3])
            .collect();
        self.gone(number, [from, *seen.get(seen.len() / 2)?])
    }

    /// The numbers of those who are at home now, in the order of `Parts::people`.
    pub fn homes(&self) -> HashSet<usize> {
        let day = self.hour.unwrap_or(Hour::plain(false)).day();
        let is_home = |own: &Role| own.night.is_some_and(|own| !own.is_out(day));
        let all = self.roles.iter().enumerate();
        all.filter(|own| own.1.as_ref().is_some_and(is_home)).map(|own| own.0).collect()
    }

    /// The numbers of those who are too far away to be seen.
    pub fn unseen(&self) -> HashSet<usize> {
        let all = self.roles.iter().enumerate();
        all.filter(|own| own.1.as_ref().is_some_and(Role::is_too_far)).map(|own| own.0).collect()
    }

    /// The first whole second at which most of the people are seen, and still are a second later
    /// (app/crowd_start.py): every one fades in at a moment of their own after the building was
    /// placed. Opening after that is this program's choice, the people and their times the games'.
    pub fn opens_at(&self) -> f64 {
        let is_seen = |at: usize| {
            let seen = |own: &&Role| own.timeline.opacity(at as f64) >= 1.0;
            self.roles.iter().flatten().filter(seen).count()
        };
        let seen: Vec<usize> = (0..=LOOKED_AT).map(is_seen).collect();
        let stay = seen.windows(2).map(|own| own[0].min(own[1]));
        let enough = stay.clone().max().unwrap_or(0) as f64 * MOST;
        stay.clone().position(|own| own as f64 >= enough).unwrap_or(0) as f64
    }

    /// What to tell the user about those who are at home now; None while nobody is.
    pub fn at_home(&self) -> Option<String> {
        let day = self.hour?.day();
        let nights = self.roles.iter().flatten().map(|own| own.night);
        let is_out: Vec<bool> = nights.map(|own| own.is_none_or(|own| own.is_out(day))).collect();
        let out = is_out.iter().filter(|&&own| own).count();
        let who = match out {
            own if own == is_out.len() => return None,
            0 => "all",
            own if own * 2 < is_out.len() => "most",
            _ => "some",
        };
        Some(format!("At night {who} people and animals stay home, as in the game"))
    }

    /// The places of the part with that *number*; empty: it is there once.
    pub fn copies(&self, number: usize) -> Range<u32> {
        self.members[number].copies.clone()
    }

    /// Whether its pieces fly (flying.rs).
    pub fn has_flight(&self, number: usize) -> bool {
        self.members[number].flight.is_some()
    }

    /// Whether the part with that *number* is somebody or an animal.
    pub fn is_person(&self, number: usize) -> bool {
        let own = &self.members[number];
        own.is_person || own.is_alive || own.role.is_some()
    }

    fn add(&mut self, part: &Part, role: Option<usize>, mesh: &rdm::Model, reads: &mut Reads) {
        let flies = Flight::of(reads.game, part).unwrap_or_else(|why| {
            self.left_out.push(format!("pieces stay still: {why}"));
            None
        });
        let (flight, again) = flies.unzip();
        let mesh = again.as_ref().unwrap_or(mesh);
        let skeleton = Skeleton::of(mesh).filter(|_| mesh.is_skinned && flight.is_none());
        let is_alive = skeleton.is_some() && reads.is_alive(part);
        let (moves, rule, problems) = match &skeleton {
            Some(own) => reads.moves(part, part.sequence, own),
            None => (None, Rule::LIVE_117, Vec::new()),
        };
        self.left_out.extend(problems);
        let role = role.filter(|&own| self.roles[own].is_some());
        let played = role.and_then(|own| self.roles[own].as_ref());
        let played = played.map_or(Vec::new(), |own| own.timeline.sequences());
        let by_sequence = skeleton.iter().flat_map(|own| {
            let moves = |&id: &i64| Some((id, reads.moves(part, Some(id), own).0?));
            played.iter().filter_map(moves).collect::<Vec<_>>()
        });
        let by_sequence = by_sequence.collect();
        // The numbers of clips are those of models.
        let all = std::iter::once((None, part.sequence));
        let all = all.chain(played.iter().map(|&own| (Some(own), Some(own))));
        let rests = all.filter(|own| part.kind == Kind::Model && reads.rests(part, own.1, mesh));
        let rests = rests.map(|own| own.0).collect();
        let joints = if skeleton.is_some() { mesh.skeleton.len() } else { 1 };
        let bones = flight.as_ref().map_or(joints, Flight::bones);
        let mut place = part.place.matrix();
        if flight.as_ref().is_some_and(|own| own.flips_z) {
            place[8..12].iter_mut().for_each(|own| *own = -*own);
        }
        let turned = {
            let [a, b, c] = [0, 4, 8].map(|at| [place[at], place[at + 1], place[at + 2]]);
            anno_render::matrix::dot(a, anno_render::matrix::cross(b, c)) < 0.0
        };
        // Those of the files around what it hangs on are in that already.
        let back = back(&place);
        let turns = part.turns.iter().filter(|own| own.joints == part.hung.len() && back.is_some());
        let turns = turns.cloned().collect();
        let back = back.unwrap_or(UNMOVED);
        let begins = self.first_like.len() as u32 / 3;
        let world = self.stands_at(&place);
        let copies = self.places.len() as u32;
        match places::places(&part.places, &world) {
            Some(own) => self.places.extend(own),
            None => self.left_out.push(format!("{}: its places, it is flat", part.mesh)),
        }
        let copies = copies..self.places.len() as u32;
        let (looks, blocks) = (self.looks.len(), self.blocks.len());
        let numbers = self.numbers.len();
        self.add_corners(part, mesh, skeleton.is_some(), turned != self.mirrored);
        if let Some(flight) = &flight {
            let bones = flight.corners.iter().flatten();
            for (corner, bone) in
                self.numbers[numbers..].as_chunks_mut::<EACH>().0.iter_mut().zip(bones)
            {
                corner[ON_BONES] = (self.bones + bone) as f32;
            }
        }
        // The simpler meshes have the texture places of the file.
        let covers = stills::covers(part);
        let more = covers.map_or(&[][..], |own| &own.more[..]);
        let is_mapped = |own: &Material| own.surface.mapping.is_some();
        let is_mapped = part.materials.iter().chain(more).any(is_mapped);
        let is_somebody = role.is_some() || !copies.is_empty();
        let is_there = self.first_like.len() as u32 / 3 > begins;
        let level =
            part.level.filter(|_| is_there && is_somebody && skeleton.is_some() && !is_mapped);
        if let Some(level) = level {
            // What only a simpler mesh is covered with is a block without a corner in the finest
            // one.
            for own in more {
                let material = self.looks.len();
                self.looks.push(own.clone());
                self.only_simpler.push((material, looks..looks + part.materials.len()));
                if looks::is_seen(own) {
                    let corners = 3 * begins..3 * begins;
                    self.blocks.push(Block { material, corners, copies: None, middle: [0.0; 3] });
                }
            }
            self.files.resize(self.looks.len(), part.mesh.clone());
            self.objects.resize(self.looks.len(), part.object);
            self.far.push(Far {
                member: self.members.len(),
                looks: looks..self.looks.len(),
                covers: covers.cloned(),
                turned: turned != self.mirrored,
                mesh: (part.mesh.clone(), level),
                around: places::half(part, mesh),
            });
        }
        let number = Dice::of(&format!("{} {}", part.mesh, self.members.len())).roll();
        let windows = reads.numbers.map(|all| model_number::windows(number, all));
        let tone = crate::model::tone_of(part, reads.game);
        for own in &mut self.looks[looks..] {
            own.night_group = windows;
            tone.on(own, anno_render::looks::is_decal(own));
        }
        if let Some(all) = reads.numbers {
            reads.dyes.wear(&mut self.looks[looks..], number % all.max(1), reads.game);
        }
        if !copies.is_empty() {
            let own = self.blocks[blocks..].iter_mut();
            own.for_each(|own| own.copies = Some(copies.clone()));
        }
        let first = self.bones;
        self.bones += bones;
        let triangles = begins..self.first_like.len() as u32 / 3;
        let is_person =
            [&part.cfg, &part.mesh].iter().any(|own| own.to_lowercase().contains(PEOPLE));
        let mut like = DefaultHasher::new();
        (&part.cfg, part.entry, &part.mesh).hash(&mut like);
        self.members.push(Member {
            like: like.finish(),
            role,
            by_sequence,
            rests,
            root: self.members.len(),
            is_person,
            is_alive,
            triangles,
            copies,
            first,
            bones,
            place,
            skeleton,
            flight,
            life: None,
            rule,
            moves,
            hangs: None,
            turns,
            back,
            gates: part.gates.clone(),
            runs: Vec::new(),
            shown: None,
            fades: !part.gates.is_empty()
                && fading::can(&part.materials, reads.game, &mut reads.fades),
            is_colored: part.gates.iter().any(|own| !own.colors.is_empty()),
        });
    }

    /// *turns*: the corners of a triangle follow each other the other way round.
    fn add_corners(&mut self, part: &Part, own: &rdm::Model, skinned: bool, turns: bool) {
        let first = self.looks.len();
        let used = own.meshes.iter().flat_map(|mesh| &mesh.groups).map(|own| own.material + 1);
        self.looks.extend(part.materials.iter().cloned());
        if part.covers.is_none() {
            let slots = (used.max().unwrap_or(1) as usize).max(part.materials.len());
            self.looks.resize_with(first + slots, || plain(PLAIN));
        }
        self.files.resize(self.looks.len(), part.mesh.clone());
        self.objects.resize(self.looks.len(), part.object);
        let bone = |joint: u8| (self.bones + usize::from(joint)) as f32;
        for mesh in &own.meshes {
            let before = (self.numbers.len() / EACH) as u32;
            let held = mesh.influences.first().filter(|_| skinned);
            let others = if skinned { mesh.influences.get(1..).unwrap_or_default() } else { &[] };
            if !others.is_empty() {
                self.more.resize(before as usize * MORE, 0.0);
            }
            for (at, &place) in mesh.positions.iter().enumerate() {
                self.numbers.extend(place);
                self.numbers.extend(mesh.uvs.get(at).copied().unwrap_or([0.0; 2]));
                self.numbers.extend(mesh.normals.get(at).copied().unwrap_or([0.0, 1.0, 0.0]));
                let held = held.and_then(|own| Some((own.joints.get(at)?, own.weights.get(at)?)));
                let (joints, weights) =
                    held.map_or(([0; 4], [255, 0, 0, 0]), |own| (*own.0, *own.1));
                let others = others.iter().take(MORE / 8).filter_map(|own| {
                    Some((*own.joints.get(at)?, *own.weights.get(at)?)) // the sets after the first
                });
                let all = others.clone().flat_map(|own| own.1).chain(weights);
                let sum = all.map(f32::from).sum::<f32>().max(1.0);
                for (joints, weights) in others {
                    self.more.extend(joints.map(bone));
                    self.more.extend(weights.map(|own| f32::from(own) / sum));
                }
                if !self.more.is_empty() {
                    let corners = self.numbers.len() / EACH + 1; // this one is not whole yet
                    self.more.resize(corners * MORE, 0.0);
                }
                self.numbers.extend(joints.map(bone));
                self.numbers.extend(weights.map(|own| f32::from(own) / sum));
            }
            let of =
                |group: &rdm::Group| part.materials.get(group.material as usize)?.surface.mapping;
            let maps: Vec<_> = mesh.groups.iter().map(of).collect();
            if maps.iter().any(Option::is_some) {
                crate::model::mapped(mesh, &maps, |corner, [u, v]| {
                    let own = (before + corner) as usize * EACH + 3;
                    self.numbers[own..own + 2].copy_from_slice(&[u, v]);
                });
            }
            let start = self.first_like.len() as u32 / 3;
            for group in &mesh.groups {
                let slot = group.material as usize;
                // The games leave out the part of a MODEL that has no material.
                let is_drawn =
                    part.materials.get(slot).map_or(part.covers.is_none(), looks::is_seen);
                if !is_drawn {
                    continue;
                }
                let begins = self.first_like.len();
                let own = mesh.indices.iter().skip(group.first as usize);
                self.first_like.extend(own.take(group.count as usize).map(|own| before + own));
                if turns {
                    self.first_like[begins..]
                        .as_chunks_mut::<3>()
                        .0
                        .iter_mut()
                        .for_each(|own| own.swap(1, 2));
                }
                self.blocks.push(Block {
                    material: first + slot,
                    corners: begins as u32..self.first_like.len() as u32,
                    copies: None,
                    middle: [0.0; 3],
                });
            }
            let end = self.first_like.len() as u32 / 3;
            if start < end {
                self.records.push(start..end);
                self.record_names.push(mesh.name.clone());
            }
        }
    }

    /// How long the pieces fly that are shown again and again; 0: there are none.
    pub fn flies(&self) -> f64 {
        let all = self.members.iter().filter_map(|own| own.flight.as_ref());
        all.filter(|own| own.repeats()).map(|own| own.seconds()).fold(0.0, f64::max)
    }

    /// The first bone and the flight of all that breaks.
    fn flights(&self) -> impl Iterator<Item = (usize, &Flight)> {
        self.members.iter().filter_map(|own| Some((own.first, own.flight.as_ref()?)))
    }

    /// Its broken pieces fly once, and fall on where their file puts them away.
    pub fn falls_on(&mut self) {
        for own in self.members.iter_mut().filter_map(|own| own.flight.as_mut()) {
            (own.falls_on, own.again) = (true, f64::INFINITY);
        }
    }

    /// The bone of each of its broken pieces, the middle of that piece before it flies and half of
    /// how large it is.
    pub fn pieces(&self) -> Vec<(usize, [f64; 3], f64)> {
        let pieces = self.flights().flat_map(|(first, own)| {
            (1..own.bones()).map(move |bone| (first + bone, own.middle(bone), own.half(bone)))
        });
        pieces.collect()
    }

    /// The seconds until the last of them lies still or is put away.
    pub fn flies_for(&self) -> f64 {
        self.flights().map(|own| own.1.seconds()).fold(0.0, f64::max)
    }

    /// Where its broken pieces are in the viewer's space at some moments of their flight.
    pub fn flown(&self) -> Vec<[f64; 3]> {
        let (flights, takes) = (|| self.flights(), self.flies_for());
        let mut found = Vec::new();
        for look in (0..FLOWN).filter(|_| takes > 0.0) {
            let mut bones = Vec::new();
            self.pose(takes * f64::from(look) / f64::from(FLOWN), &mut bones);
            for (first, flight) in flights() {
                for bone in 1..flight.bones() {
                    let stands = self.stands_at(&bones[first + bone]);
                    let [x, y, z] = flight.middle(bone);
                    found.push([0, 1, 2].map(|axis| {
                        stands[axis] * x
                            + stands[4 + axis] * y
                            + stands[8 + axis] * z
                            + stands[12 + axis]
                    }));
                }
            }
        }
        found.retain(|own: &[f64; 3]| own.iter().all(|at| at.is_finite()));
        found
    }

    /// They begin again after so many *seconds*.
    pub fn flies_again(&mut self, seconds: f64) {
        for own in self.members.iter_mut().filter_map(|own| own.flight.as_mut()) {
            own.again = seconds;
        }
    }

    /// How long the longest of all that moves takes until it repeats: the PackageAnimation of
    /// app/rdm_skin.py. None: nothing moves.
    pub fn loops(&self) -> Option<crate::clock::Loop> {
        use crate::clock::Loop;
        let moves = self.members.iter().filter_map(|own| own.moves.as_ref());
        let moves = moves.map(|own| Loop { length: own.length / own.speed.max(1e-3), lead: 0.0 });
        let flights = self.members.iter().filter_map(|own| own.flight.as_ref());
        let flights = flights.map(|own| Loop { length: own.again.max(own.seconds()), lead: 0.0 });
        let roles = self.roles.iter().flatten().map(|own| {
            let [lead, length] = [own.timeline.lead, own.timeline.length].map(|ms| ms as f64 / 1e3);
            Loop { length: length.min(PLAYED.max(lead)), lead }
        });
        // No longer than a minute, as app/mesh_viewer.py has it.
        let turns = self.members.iter().flat_map(|own| &own.turns);
        let turns = turns.filter_map(|own| own.period(self.turning.as_ref()?));
        let turns = turns.map(|own| Loop { length: own.min(60.0), lead: 0.0 });
        let longest = roles
            .chain(turns)
            .chain(moves)
            .chain(flights)
            .reduce(|one, own| if own.length > one.length { own } else { one });
        longest.filter(|own| own.length > 0.0)
    }

    /// Put the matrix of each bone behind *found*, *seconds* after it began to play. The game's
    /// own space; `stands` brings it to the viewer's.
    pub fn pose(&self, seconds: f64, found: &mut Vec<Matrix>) {
        self.pose_each(|_| seconds, true, found);
    }

    /// The same while there is still something of what it did *before*.
    pub fn pose_after(&self, before: Option<&Before>, seconds: f64, found: &mut Vec<Matrix>) {
        self.pose_all(before, |_| seconds, true, found);
    }

    /// For each of its parts the same one of *old*, another sequence of the same file.
    pub fn same_in(&self, old: &Self) -> Vec<Option<usize>> {
        let mut left: HashMap<u64, VecDeque<usize>> = HashMap::new();
        for (number, own) in old.members.iter().enumerate() {
            left.entry(own.like).or_default().push_back(number);
        }
        let mut same = |own: &Member| {
            let number = left.get_mut(&own.like)?.pop_front()?;
            (old.members[number].bones == own.bones).then_some(number)
        };
        self.members.iter().map(&mut same).collect()
    }

    /// The seconds after which what it plays is over, None: that goes on and on.
    pub fn ends(&self) -> Option<f64> {
        let moves = || self.members.iter().filter_map(|own| own.moves.as_ref());
        if moves().any(|own| own.is_looped || own.speed <= 0.0) {
            return None;
        }
        moves().map(|own| own.length / own.speed).reduce(f64::max).filter(|ends| *ends > 0.0)
    }

    /// The corners of its parts, each with that of the *same* one of *old*.
    #[cfg(test)]
    pub fn both(&self, same: &[Option<usize>], old: &Self) -> Vec<[usize; 2]> {
        let mut found = Vec::new();
        for (own, same) in self.members.iter().zip(same) {
            let Some(there) = same.map(|same| &old.members[same]) else { continue };
            let [first, other] = [own, there].map(|own| 3 * own.triangles.start as usize);
            found.extend((0..3 * own.triangles.len()).map(|at| [first + at, other + at]));
        }
        found
    }

    /// The same when each has its own *seconds*, by the number of the part that it hangs on in
    /// the end.
    /// *hides*: who is out of sight is not drawn.
    pub fn pose_each(
        &self,
        seconds: impl Fn(usize) -> f64 + Sync,
        hides: bool,
        found: &mut Vec<Matrix>,
    ) {
        self.pose_all(None, seconds, hides, found);
    }

    fn pose_all(
        &self,
        before: Option<&Before>,
        seconds: impl Fn(usize) -> f64 + Sync,
        hides: bool,
        found: &mut Vec<Matrix>,
    ) {
        let first = found.len();
        found.resize(first + self.bones, GONE);
        let seconds = &seconds;
        std::thread::scope(|scope| {
            let mut rest = &mut found[first..];
            let mut shares = self.shares().into_iter().peekable();
            while let Some(share) = shares.next() {
                let bones = self.members[share.clone()].iter().map(|own| own.bones).sum();
                let (own, others) = std::mem::take(&mut rest).split_at_mut(bones);
                rest = others;
                if shares.peek().is_some() {
                    scope.spawn(move || {
                        self.pose_some(share, None, before, seconds, hides, own);
                    });
                } else {
                    self.pose_some(share, None, before, seconds, hides, own); // the last one here
                }
            }
        });
    }

    /// The members in shares of about as many bones, one for each processor that may help. Those
    /// that hang on each other are in one.
    fn shares(&self) -> Vec<Range<usize>> {
        let helpers = std::thread::available_parallelism().map_or(1, |own| own.get() / 2);
        let many = (self.bones / WORTH).clamp(1, helpers.clamp(1, HELPERS));
        // Up to where something hangs together with what is before it.
        let mut upto = vec![0; self.members.len()];
        for (number, own) in self.members.iter().enumerate() {
            if let Some(hangs) = &own.hangs {
                let first = number.min(hangs.host);
                upto[first] = upto[first].max(number.max(hangs.host));
            }
        }
        let (mut found, mut begins, mut bones, mut held) = (Vec::new(), 0, 0, 0);
        for (number, own) in self.members.iter().enumerate() {
            bones += own.bones;
            held = held.max(upto[number]);
            if held <= number && bones * many >= self.bones * (found.len() + 1) {
                found.push(begins..number + 1);
                begins = number + 1;
            }
        }
        if begins < self.members.len() {
            found.push(begins..self.members.len());
        }
        found
    }

    /// The same for some *members*, whose bones are *found*. Tells where each stands. *only*: those of them; what lies
    /// between them may hang on something that is not in *members*.
    fn pose_some(
        &self,
        members: Range<usize>,
        only: Option<&[usize]>,
        before: Option<&Before>,
        seconds: impl Fn(usize) -> f64,
        hides: bool,
        found: &mut [Matrix],
    ) -> Vec<Option<Matrix>> {
        let begin = members.start;
        let is_wanted = |number: usize| only.is_none_or(|own| own.contains(&(begin + number)));
        let members = &self.members[members];
        let first = members.first().map_or(0, |own| own.first);
        let mut poses: Vec<Option<Vec<Matrix>>> = Vec::with_capacity(members.len());
        let begins = self.begins(members, &seconds, hides);
        let mut is_shut = vec![false; members.len()];
        let mut scales = Vec::with_capacity(members.len());
        for (number, (own, is_shut)) in members.iter().zip(&mut is_shut).enumerate() {
            if !is_wanted(number) {
                poses.push(None);
                scales.push(1.0);
                continue;
            }
            let now = seconds(own.root);
            let played = self.played(own, now, hides);
            scales.push(played.scale);
            *is_shut = played.is_shut;
            let flight = own.flight.as_ref().map(|flight| flight.pose(played.plays[0].1));
            let left = before.map_or_else(Vec::new, |before| before.layers(begin + number));
            let life = || Some(vec![own.life?.stands(played.plays[0].1)]);
            poses.push(own.pose_after(&played.plays, left).or(flight).or_else(life));
        }
        let nows: Vec<f64> = members.iter().map(|own| seconds(own.root)).collect();
        let mut stands = vec![None; members.len()];
        let whole = self.whole_size();
        for (number, own) in members.iter().enumerate() {
            if !is_wanted(number) {
                continue;
            }
            let place = self.stand(begin, number, &poses, (&begins, &nows), &mut stands, 0);
            if is_shut[number] {
                continue; // its bones are GONE already
            }
            let bones = &mut found[own.first - first..][..own.bones];
            for (bone, into) in bones.iter_mut().enumerate() {
                let mut moved = poses[number].as_ref().map_or(UNMOVED, |pose| pose[bone]);
                if hides && scales[number] != 1.0 {
                    moved = sized(&moved, scales[number]);
                }
                *into = times(&place, &moved);
                if own.role.is_none() && whole != 1.0 {
                    *into = sized(into, whole);
                }
            }
        }
        stands
    }

    /// The way of each that has a role, GONE when it is not there.
    fn begins(
        &self,
        members: &[Member],
        seconds: impl Fn(usize) -> f64,
        hides: bool,
    ) -> Vec<Option<Matrix>> {
        let one = |own: &Member| {
            let role = own.role.and_then(|role| self.roles[role].as_ref())?;
            let seconds = seconds(own.root);
            let is_gone = hides && self.is_there(role, seconds) <= 0.0;
            Some(if is_gone { GONE } else { role.way(seconds, self.eye.as_ref()) })
        };
        members.iter().map(one).collect()
    }

    /// What it does at that second.
    fn played(&self, own: &Member, seconds: f64, hides: bool) -> Played {
        let plays = self.plays(own, seconds);
        let (seconds, of_gates) = (plays[0].1, own.of_gates(seconds, plays[0].1));
        let hour = self.hour.unwrap_or(Hour::plain(false));
        let is_day_part = |own| hour.shows(own);
        let shown = own.shown.unwrap_or_else(|| {
            gate::through(&own.gates, &mut Vec::new(), of_gates, 0.0, is_day_part)
        });
        let is_used = own.is_used(plays[0].0, seconds);
        let is_shut = hides && (!is_used || shown.color[3] <= 0.0 || shown.scale <= 0.0);
        Played { plays, scale: shown.scale, is_shut }
    }

    /// What it plays at that second, how far into it, and how much of each.
    fn plays(&self, own: &Member, seconds: f64) -> Vec<fades::Layer> {
        let is_cut = |played, lasted| own.moves_in(played).is_some_and(|own| own.is_cut(lasted));
        match own.role.and_then(|role| self.roles[role].as_ref()) {
            Some(role) => {
                let mut found = fades::layers(&role.timeline, seconds, self.fade, is_cut);
                if let Some(paced) = &role.paced {
                    found.iter_mut().for_each(|own| own.1 = paced.run(seconds, own.1));
                }
                found
            }
            None => vec![(None, seconds, 1.0)],
        }
    }

    /// Its place at that second if it turns by itself. *way*: that of whoever has it.
    fn turned(&self, own: &Member, seconds: f64, way: Option<&Matrix>) -> Option<Matrix> {
        (!own.turns.is_empty()).then(|| self.with_turns(&own.turns, seconds, &own.place, way))
    }

    /// Whether the object that is open changes its size with the distance.
    pub fn changes_size(&self) -> bool {
        self.whole.is_some()
    }

    /// How many times larger than its model the object that is open is, about its own place.
    pub fn whole_size(&self) -> f64 {
        let own = self.whole.as_ref().zip(self.eye.as_ref());
        own.map_or(1.0, |(own, eye)| own.about(eye, &UNMOVED, [0.0; 3])[0])
    }

    /// What makes a part larger about a *point*, both where its owner is put at first. It is
    /// measured where they are now, by their *way*.
    fn grows(&self, step: &turning::Size, point: Point, way: Option<&Matrix>) -> Matrix {
        let known = self.steps.iter().find(|own| own.0 == *step).and_then(|own| own.1.as_ref());
        match (known, &self.eye) {
            (Some((size, world)), Some(eye)) => {
                let world = way.map_or(*world, |way| times(way, world));
                size.about(eye, &world, point)
            }
            _ => UNMOVED,
        }
    }

    /// Where the *turns* bring what stands at *place*, at that second.
    fn with_turns(
        &self,
        turns: &[Turn],
        seconds: f64,
        place: &Matrix,
        way: Option<&Matrix>,
    ) -> Matrix {
        let Some(rules) = &self.turning else { return *place };
        let turns = turns.iter().map(|own| match &own.moves {
            turning::Moves::Size(step) => self.grows(step, own.place.position, way),
            _ => own.delta(seconds, rules, &self.view),
        });
        turns.reduce(|all, own| times(&all, &own)).map_or(*place, |own| times(&own, place))
    }

    /// Where the member with that *number* after the one at which its share *begin*s is now, with
    /// all that it hangs on.
    fn stand(
        &self,
        begin: usize,
        number: usize,
        poses: &[Option<Vec<Matrix>>],
        (begins, nows): (&[Option<Matrix>], &[f64]),
        known: &mut [Option<Matrix>],
        deep: usize,
    ) -> Matrix {
        if let Some(own) = known[number] {
            return own;
        }
        let own = &self.members[begin + number];
        let turned = self.turned(own, nows[number], begins[number].as_ref());
        let place = match &own.hangs {
            None => {
                let place = turned.unwrap_or(own.place);
                begins[number].map_or(place, |way| times(&way, &place))
            }
            Some(_) if deep > self.members.len() => GONE, // they hang on each other
            Some(hangs) => {
                let host =
                    self.stand(begin, hangs.host - begin, poses, (begins, nows), known, deep + 1);
                if host == GONE {
                    return GONE;
                }
                let (pose, skeleton) =
                    (&poses[hangs.host - begin], &self.members[hangs.host].skeleton);
                let joint = pose.as_ref().zip(skeleton.as_ref());
                let joint = joint.and_then(|(pose, own)| own.stand(pose, hangs.joint));
                joint.map_or(GONE, |joint| {
                    // It takes the place and the turn of the joint, not how large its model is.
                    let mut from = times(&host, &joint);
                    for (at, scale) in [0, 4, 8].into_iter().zip(hangs.scale) {
                        let way = unit([from[at], from[at + 1], from[at + 2]]);
                        from[at..at + 3].copy_from_slice(&way.map(|part| scale * part));
                    }
                    match turned {
                        Some(own_place) => {
                            times(&from, &times(&times(&hangs.inner, &own.back), &own_place))
                        }
                        None => times(&from, &hangs.inner),
                    }
                })
            }
        };
        known[number] = Some(place);
        place
    }

    /// How many joints its models have.
    pub fn joints(&self) -> usize {
        self.members.iter().filter_map(|own| Some(own.skeleton.as_ref()?.joints())).sum()
    }

    /// Speed, scale and whether it is looped, of the first of its models that a clip moves.
    pub fn timing(&self) -> Option<(f64, f64, bool)> {
        let own = self.members.iter().find_map(|own| own.moves.as_ref())?;
        Some((own.speed, own.clips.first()?.scale, own.is_looped))
    }

    /// How many of them the clips move that play now.
    pub fn tracks(&self) -> usize {
        let most = |own: &Moves| own.clips.iter().map(|own| own.clip.tracks.len()).max();
        self.members.iter().filter_map(|own| most(own.moves.as_ref()?)).sum()
    }

    /// From each joint to the one it hangs on, with these *bones*: two ends for each. Who is out
    /// of sight has none.
    pub fn lines(&self, bones: &[Matrix]) -> Vec<[f32; 3]> {
        let mut found = Vec::new();
        for own in &self.members {
            let Some(skeleton) = &own.skeleton else { continue };
            let bones = &bones[own.first..][..own.bones];
            for pair in skeleton.pairs().filter(|pair| pair.iter().all(|&at| bones[at][15] != 0.0))
            {
                found.extend(pair.map(|at| {
                    let [x, y, z, _] = moved(&bones[at], skeleton.rest(at));
                    [x, y, z].map(|part| part as f32)
                }));
            }
        }
        found
    }

    /// The *matrix* of the viewer's space for what is in the game's.
    pub fn stands(&self, matrix: &Matrix) -> Matrix {
        if self.mirrored { times(matrix, &MIRROR) } else { *matrix }
    }

    /// The matrix of a *bone* in the viewer's space.
    pub fn stands_at(&self, bone: &Matrix) -> Matrix {
        let mut own = *bone;
        if self.mirrored {
            [0, 4, 8, 12].iter().for_each(|&across| own[across] = -own[across]);
        }
        own
    }

    /// The bones that hold a corner, and how much.
    fn held(&self, corner: usize) -> impl Iterator<Item = (usize, f64)> + '_ {
        held(&self.numbers[corner * EACH..][8..EACH], &self.more, corner)
    }

    /// Where all its corners are with these *bones*, each with the number of its triangle's first.
    pub fn corners<'a>(&'a self, bones: &'a [Matrix]) -> impl Iterator<Item = [f64; 3]> + 'a {
        self.first_like.iter().map(move |&number| {
            let own = &self.numbers[number as usize * EACH..][..EACH];
            let place = [0, 1, 2].map(|axis| f64::from(own[axis]));
            let mut sum = [0.0; 3];
            for (joint, weight) in self.held(number as usize) {
                let at = moved(&bones[joint], place);
                (0..3).for_each(|axis| sum[axis] += at[axis] * weight);
            }
            sum
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THEATRE: &str = "data/base/graphics/roman/buildings/public/theatre/theatre_01.cfg";

    #[test]
    #[ignore = "reads both installed games from ANNO_GAMES"]
    fn show_figures_carry_their_1800_surface_numbers() {
        let games = std::env::var("ANNO_GAMES").unwrap();
        let mut checked = Vec::new();
        for folder in games.split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let mut reads = Reads::new(&game).unwrap();
            let read = |reads: &mut Reads, cfg| Figure::read(reads, cfg, &[], None).unwrap();
            match game.which {
                Which::Anno117 => assert!(read(&mut reads, THEATRE).surface.is_none()),
                Which::Anno1800 => {
                    let ship = read(&mut reads, crate::airship::SHIP);
                    let bomb = read(&mut reads, crate::airship::BOMB);
                    let surface = ship.surface.unwrap();
                    assert!(Arc::ptr_eq(&surface, &bomb.surface.unwrap()));
                    assert_eq!(*surface, SurfaceShader::read(&game));
                    assert!(surface.missing.is_empty());
                    for field in ["PLAIN_R", "PLAIN_G", "PLAIN_B", "STORED", "FACING_LEAST"] {
                        let value = surface.number(field).unwrap();
                        eprintln!("{field} = {value}");
                        assert!(value > 0.0);
                    }
                }
            }
            checked.push(game.which);
        }
        assert!(checked.contains(&Which::Anno117) && checked.contains(&Which::Anno1800));
    }

    fn member(number: usize, host: Option<usize>) -> Member {
        let hangs = |host| Hangs { host, joint: 0, scale: [1.0; 3], inner: UNMOVED };
        Member {
            like: 0,
            role: None,
            by_sequence: Vec::new(),
            rests: Vec::new(),
            root: 0,
            is_person: false,
            is_alive: false,
            triangles: 0..0,
            copies: 0..0,
            first: number,
            bones: 1,
            place: UNMOVED,
            skeleton: None,
            flight: None,
            life: None,
            rule: Rule::LIVE_117,
            moves: None,
            hangs: host.map(hangs),
            turns: Vec::new(),
            back: UNMOVED,
            gates: Vec::new(),
            runs: Vec::new(),
            shown: None,
            fades: false,
            is_colored: false,
        }
    }

    /// The Hippodrome: between a rider and the horse is somebody who hangs on what comes before both.
    #[test]
    fn a_tool_is_drawn_only_while_a_clip_of_it_plays() {
        let used = [0.5, 1.0, 2.9, 3.0].map(|at| runs([1.0, 3.0], false, at));
        assert_eq!(used, [false, true, true, false]);
        assert!(runs([0.0, 3.0], true, 9.0) && runs([0.0, 0.0], false, 9.0));
        let mut own = member(0, None);
        own.rests = vec![Some(8)];
        assert!(!own.is_used(Some(8), 1.0), "a sequence without a clip for it");
        assert!(own.is_used(Some(9), 1.0) && own.is_used(None, 1.0), "nothing is known of these");
    }

    #[test]
    fn a_part_grows_by_where_its_owner_is_now() {
        let step = turning::Size {
            scale_start: 2.0,
            scale_end: 1.0,
            distance_start: 10.0,
            distance_end: 1.0,
            whole: Default::default(),
        };
        let eye = Eye::plain([0.0; 3]);
        let steps = vec![(step.clone(), Some((Size::doubles(), UNMOVED)))];
        let figure = Figure { steps, eye: Some(eye), ..Figure::default() };
        let mut way = UNMOVED;
        let size = |way: Option<&Matrix>| figure.grows(&step, [0.0; 3], way)[0];
        assert_eq!((size(None), size(Some(&way))), (1.0, 1.0));
        way[12] = 20.0;
        assert_eq!(size(Some(&way)), 2.0);
    }

    #[test]
    fn a_rider_is_found_with_a_stranger_in_between() {
        let hosts = [None, None, Some(0), Some(1)];
        let own = hosts.into_iter().enumerate().map(|(at, host)| member(at, host));
        let figure = Figure { members: own.collect(), bones: hosts.len(), ..Figure::default() };
        // The horse has no joints here, so the rider has no place; but it comes to an end.
        assert!(figure.hung_at(3, 1.0).is_none());
        assert!(figure.hung_at(0, 1.0).is_none());
    }

    /// What lies on a cart is there soon after it sets off with a load, and gone soon after it
    /// sets off without one: 2 s in the files of both carts.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn a_load_comes_and_goes_with_the_sequence() {
        use anno_files::cfg::Place;
        use anno_files::parts::walkers;
        use anno_files::people::{Actor, Step, Timeline};
        let games = std::env::var("ANNO_GAMES").expect("ANNO_GAMES");
        let carts = [
            "data/graphics/vehicle/economy_market_horse_carriage_01/\
             economy_market_horse_carriage_01.cfg",
            "data/base/graphics/roman/units/vehicles/roman_economy_market_cart_01/\
             economy_market_cart_02.cfg",
        ];
        for (game, cfg) in games.split(';').zip(carts) {
            let game = Game::open(std::path::Path::new(game)).unwrap();
            let cfg = cfg.to_owned();
            let carts = anno_files::whole_chain::Chains::read(&game).unwrap().carts;
            let [empty, returns, full, brings] = carts.sequences().unwrap();
            let goes = |to, sequence| Step::Goes { to, speed: 1.0, sequence: Some(sequence) };
            let stands = |sequence| Step::Stands { seconds: 10.0, sequence: Some(sequence) };
            let there = [20.0, 0.0, 0.0];
            let steps = [stands(empty), goes(there, brings), stands(full), goes([0.0; 3], returns)];
            let way = Timeline::of_steps([0.0; 3], 0.0, &steps).unwrap();
            let all = [(Actor::going(cfg.clone(), way), Place::default())];
            let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
            let found = walkers(&all, &wish, &game);
            let mut reads = Reads::new(&game).unwrap();
            let mut mesh = |name: &str| rdm::read(&game.bytes(name).ok()?, false).ok().map(Rc::new);
            let mut own =
                Figure::of_parts(&mut reads, &cfg, &found, &mut mesh, &|_| None, |_, _| true);
            let waits: Vec<usize> =
                (0..own.members.len()).filter(|at| !own.members[*at].gates.is_empty()).collect();
            assert!(!waits.is_empty(), "{cfg}: nothing waits for a load");
            // Which parts are there, empty and with a load: an empty cart can be one of them.
            let mut looks: [Option<Vec<f64>>; 2] = [None, None];
            // Twice round: 10 s empty, 20 s with a load, 10 s standing with it, 20 s empty.
            for tick in 0..1200 {
                let now = f64::from(tick) * 0.1;
                own.comes(now, |_| now);
                let at = now % 60.0;
                let is_loaded = (10.0..40.0).contains(&at);
                // While it changes it may be half there.
                if [10.0, 40.0].iter().any(|own| (0.0..2.2).contains(&(at - own))) {
                    continue;
                }
                let alpha = |at: &usize| own.members[*at].shown.unwrap().color[3];
                let there: Vec<f64> = waits.iter().map(alpha).collect();
                assert!(there.iter().all(|own| [0.0, 1.0].contains(own)), "{cfg}: {there:?}");
                let first = looks[usize::from(is_loaded)].get_or_insert(there.clone());
                assert_eq!(there, *first, "{cfg} at {now:.1} s");
            }
            println!("{cfg}: empty {:?}, with a load {:?}", looks[0], looks[1]);
            let comes = |own: &(&f64, &f64)| own.1 > own.0;
            let [empty, full] = looks.map(Option::unwrap);
            assert!(empty.iter().zip(&full).any(|own| comes(&own)), "{cfg}: no load");
        }
    }

    /// The people of the theatre of Anno 117 do not all go at once, but each at a distance of
    /// their own; the farthest of them stands about 30 m from its middle.
    #[test]
    #[ignore = "reads the game"]
    fn a_crowd_goes_one_by_one() {
        let games = std::env::var("ANNO_GAMES").expect("ANNO_GAMES");
        let game = Game::open(std::path::Path::new(games.split(';').nth(1).unwrap())).unwrap();
        let mut reads = Reads::new(&game).unwrap();
        let people = anno_files::people::People::read(&game, 1).unwrap();
        let lots = std::cell::Cell::new(0);
        let random = || lots.replace(lots.get() + 7);
        let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &random };
        let around = anno_files::parts::Around { people: Some(&people), ..Default::default() };
        let found = anno_files::parts::whole(THEATRE, &around, &wish, &game);
        let mut mesh = |name: &str| rdm::read(&game.bytes(name).ok()?, false).ok().map(Rc::new);
        let mut own =
            Figure::of_parts(&mut reads, THEATRE, &found, &mut mesh, &|_| None, |_, _| true);
        let mut unseen = Vec::new();
        for (step, far) in [20.0, 60.0, 96.0, 103.0, 160.0].into_iter().enumerate() {
            own.looked_at([far, 0.0, 0.0], crate::camera::FIELD);
            for tick in 0..100 {
                own.comes(step as f64 * 100.0 + f64::from(tick) * 0.1, |_| 5.0);
            }
            unseen.push(own.unseen().len());
        }
        let all = own.roles.iter().flatten().count();
        println!("of {all} people unseen at 20, 60, 96, 103 and 160 m: {unseen:?}");
        assert!(all > 0 && unseen[..2] == [0, 0]);
        assert!(unseen.is_sorted() && unseen[4] == all);
    }

    /// Of 29,022 clips that sequences of Anno 1800 give to models these move none of their joints;
    /// in Anno 117 each of 28,066 moves one.
    #[test]
    #[ignore = "reads the game"]
    fn a_clip_of_1800_that_moves_no_joint_does_not_count() {
        let games = std::env::var("ANNO_GAMES").expect("ANNO_GAMES");
        let game = Game::open(std::path::Path::new(games.split(';').next().unwrap())).unwrap();
        let mut reads = Reads::new(&game).unwrap();
        let handler = "data/dlc06/graphics/vehicle/animal_handler/animal_handler_colony_02_01_var_";
        for (file, sequence, rests) in [
            (format!("{handler}2_back_running.cfg"), 1000, true),
            (format!("{handler}2_back.cfg"), 1000, false),
        ] {
            let own = Figure::read(&mut reads, &file, &[], Some(sequence)).unwrap();
            let found = own.members.iter().any(|own| own.rests.contains(&None));
            assert_eq!(found, rests, "{file}");
        }
    }
}
