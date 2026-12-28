//! Parts that are too small on the screen are left out, as in the games (anno_files::least_size), by the distance of
//! the whole object. All parts are asked, also those that move (Anno 1800: 0x141cbf8d0 to 0x141cbf9e5, which looks at
//! the size alone; Anno 117: 0x1424b614a). What somebody has is asked by how far away they are, for in both games a
//! person is an object of its own (0x141ca6500; Anno 117 keeps the distance of each at +0xb4 too). When the whole
//! object is gone, nothing of it is drawn any more (`Shown::is_gone`).
//!
//! What is drawn larger from afar (`unit_scale`) counts as so much larger: Anno 1800 puts that into the scale of the
//! draw values (0x141ca64cb) before it asks the parts (0x141ca6500), which multiplies by it (0x141cbf872); Anno 117
//! into the copy (0x1424adf33) of which 0x1424ca3e0 takes the largest scale (0x1424ca591 to 0x1424ca5a3).
//!
//! A prop of Anno 1800 is gone beyond a distance too (`prop_distance_1800`, PROVEN there); --still
//! props: it stays. --still small: all are drawn, to compare. --still moving: what moves or
//! somebody has is drawn, as before 2026-12-27. --still holes: the ground stays open.
//! In Anno 1800 what is little larger than the least size fades (0x141cbf93b), and that is seen in
//! its shadow alone: model_footer.fxh makes holes in it, model_pbr.fx does not read this alpha. A
//! part that cuts the ground open closes the hole again in the same pattern, twice as fast
//! (model_cutout.fx:187). Smoke, water and fire go the same way (`Smoke::thins`): they are drawn by
//! the call that is left out (0x141cbf9d7). In Anno 117 parts do not fade (0x1424ca61a), and its
//! models go by another rule (`models_117`). There the whole object fades (`whole_object_117`): its
//! meshes and their shadows get holes, what is mixed gets thinner. In Anno 1800 it fades too
//! (`whole_object_1800`), but by the alpha above: it is seen in shadows and effects, and at the end
//! all is gone at once. --still whole: not. People go one by one before that, each by their own
//! distance (`anno_files::people::reach`). OPEN: the fade of cloth and
//! props is not drawn: they are there at once. Cloth of Anno 117 goes earlier, by the distance of its own place
//! (`cloth_afar_117`), wherever that is now. --still cloth-afar: none goes earlier.
//! The distance is that of the whole object: PROVEN for Anno 1800 (0x141ca6500 hands its +0x68 to
//! 0x141cbf770) and for Anno 117 (0x1424ca520 climbs to it, 0x1424ca545 takes its +0xb4). There a
//! part of a nested file goes by its own size (0x1424ca587), with the scales of all that is around
//! it (0x14ab71482). So it is in Anno 1800: a nested file hands its parts the scale of all that is
//! around them (0x141ca0d50, 0x141cb2e92), and then they are asked one by one (0x141ca0e5d calls
//! 0x141cbf770).
use std::ops::Range;

use anno_files::cfg::Node;
use anno_files::cloth_afar_117::ClothAfar;
use anno_files::game::{Game, Which};
use anno_files::least_size::LeastSize;
use anno_files::part_size::PartSize;
use anno_files::parts::{Kind, Part};
use anno_files::prop_distance_1800::PropDistance;
use anno_files::rdm;
use anno_files::whole_object_117::{self, WholeObject};
use anno_files::whole_object_1800;
use anno_render::matrix::{Matrix, Point};

use crate::fading::{Closing, Known, has_shadow_of_footer};
use crate::in_turn::InTurn;
use crate::models_117::{Look, Models};
use crate::unit_scale::{Size, Table};

/// What a block looks like from there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    pub is_out: bool,
    pub shadow_gone: f32,
    /// How much of its picture is not there; it is mixed.
    pub gone: f32,
}

/// What of a part does not stay as it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goes {
    /// It stands still, or its joints alone move.
    Not,
    /// It is the part with that number of the list, and its place moves.
    Along(usize),
    /// Somebody has it. *is_excused*: their file says that its parts are never too small.
    With { number: usize, is_excused: bool },
}

/// A part that is asked by its size.
struct Small {
    blocks: Range<usize>,
    size: f64,
    /// Which of the blocks have a shadow that fades.
    fades: Vec<bool>,
    /// Beyond which squared distance of its object it is gone.
    ends: f64,
    kind: Kind,
    /// Anno 117: where it hangs, if it is a cloth, and the most that it counts as it lies there (`PartSize`).
    hangs: Point,
    most: f64,
    /// How far away whoever has it is, squared, and how many times as large they are drawn; None: it belongs to the
    /// object that is open.
    whose: Option<(f64, f64)>,
    /// How much of it is there now, 0: it is left out.
    there: f64,
}

/// Which of them is told how it goes on.
enum Told {
    Small(usize),
    Model(usize),
}

pub struct Tiny {
    rule: LeastSize,
    table: Table,
    object: Size,
    /// How many times as large the object is drawn from there (`Figure::whole_size`).
    pub grown: f64,
    parts: Vec<Small>,
    /// Those that do not stay as they are, by their numbers in the list of parts.
    told: Vec<(usize, Told)>,
    turn: InTurn,
    /// `fading::mixes`: models and decals are mixed while they are half there. UNKNOWN for props and cloth.
    pub mixes: bool,
    props: Option<PropDistance>,
    sizes: PartSize,
    /// The file says that its parts are never too small. All else goes on: what is gone beyond a
    /// distance, and props, which are asked one by one.
    is_excused: bool,
    /// Its `RenderPropertyFlags`.
    pub flags: u32,
    /// Anno 117: how cloth fades.
    cloth: Option<ClothAfar>,
    /// The parts that cut the ground open: their size, their number and how much is open now.
    holes: Vec<(f64, u8, f32)>,
    /// To compare: the holes do not close.
    pub stays_open: bool,
    /// The pattern of the holes; None: NOT FOUND and told.
    pub dither: Option<[f32; 2]>,
    /// How the holes close; None: NOT FOUND and told.
    closing: Option<Closing>,
    /// The effects that were asked for their shadow.
    footers: Known,
    /// The models of Anno 117, which go by another rule.
    models: Option<Models>,
    /// Whether effects fade.
    fades: bool,
    /// How the whole object fades: that of Anno 117, that of Anno 1800, and its alpha now.
    whole: Option<WholeObject>,
    whole_1800: Option<whole_object_1800::WholeObject>,
    alpha: u8,
}

impl Tiny {
    /// Of an object whose file says *root*. None: that was NOT FOUND and told.
    pub fn read(game: &Game, root: &Node, closing: Option<Closing>) -> Option<Self> {
        let told = |why: &String| crate::journal::tells(why);
        let rule = LeastSize::read(game).inspect_err(told).ok()?;
        let sizes = PartSize::read(game).inspect_err(told).ok()?;
        let table = Table::read(game).inspect_err(told).ok()?;
        let object = table.measured(root)?;
        let is_1800 = game.which == Which::Anno1800;
        let dither = crate::fading::pattern(game).inspect_err(told).ok();
        let is_whole = crate::stays("whole");
        let whole = WholeObject::read(game).filter(|_| !is_whole);
        let whole = whole.and_then(|own| own.inspect_err(told).ok());
        let whole_1800 = whole_object_1800::WholeObject::read(game).filter(|_| !is_whole);
        let whole_1800 = whole_1800.and_then(|own| own.inspect_err(told).ok());
        let cloth = ClothAfar::read(game).filter(|_| !crate::stays("cloth-afar"));
        let cloth = cloth.and_then(|own| own.inspect_err(told).ok());
        // What is not found is told by `Stills`.
        let props = PropDistance::read(game).filter(|_| !crate::stays("props"));
        let props = props.and_then(Result::ok);
        Some(Self {
            rule,
            table,
            object,
            grown: 1.0,
            parts: Vec::new(),
            told: Vec::new(),
            turn: InTurn::default(),
            mixes: crate::fading::mixes(game),
            props,
            sizes,
            is_excused: is_excused(&rule, root),
            flags: flags(root),
            cloth,
            holes: Vec::new(),
            stays_open: false,
            dither,
            closing,
            footers: Known::default(),
            fades: is_1800,
            models: Models::read(game, root),
            whole,
            whole_1800,
            alpha: u8::MAX,
        })
    }

    /// Whether the file of somebody says that its parts are never too small.
    pub fn is_excused(&self, root: &Node) -> bool {
        is_excused(&self.rule, root)
    }

    /// Whether the shadow of what has that *effect* fades: only in Anno 1800.
    pub fn has_fading_shadow(&mut self, game: &Game, effect: &str) -> bool {
        self.fades && has_shadow_of_footer(effect, game, &mut self.footers)
    }

    /// Those *blocks* are a *part* with that *mesh*, which *goes* so.
    pub fn add(
        &mut self,
        blocks: Range<usize>,
        (game, part): (&Game, &Part),
        mesh: &rdm::Model,
        fades: Vec<bool>,
        goes: Goes,
    ) {
        let is_excused = match goes {
            Goes::With { is_excused, .. } => is_excused,
            _ => self.is_excused,
        };
        let prop = self.props.as_ref().and_then(|own| own.of(game, part));
        let (size, larger) = match prop {
            Some(own) => (self.sizes.once(part, mesh), own.larger),
            None if is_excused => (f64::INFINITY, 1.0),
            None => (self.sizes.once(part, mesh), 1.0),
        };
        let most = self.sizes.as_it_lies(part.kind, &part.place.matrix());
        let size = size * larger;
        let is_somebodys = matches!(goes, Goes::With { .. });
        if let Some(own) = &mut self.models {
            if !is_somebodys {
                own.counts(size.min(most));
            }
            if part.kind == Kind::Model {
                let number = own.add(blocks, part, mesh, goes != Goes::Not);
                self.told.extend(goes.number().zip(number.map(Told::Model)));
                return;
            }
        }
        if blocks.is_empty() || size <= 0.0 {
            return;
        }
        let last = match (&self.whole_1800, part.kind) {
            (Some(own), Kind::Model | Kind::Decal) => own.models,
            _ => f64::INFINITY,
        };
        let place = part.place.matrix();
        // The place counts in Anno 117 alone, and there only that of a cloth and how a decal lies.
        let is_placed = self.models.is_some() && matches!(part.kind, Kind::Cloth | Kind::Decal);
        if is_somebodys || goes != Goes::Not && is_placed {
            self.told.extend(goes.number().map(|own| (own, Told::Small(self.parts.len()))));
        }
        self.parts.push(Small {
            blocks,
            size,
            fades,
            ends: prop.map_or(last, |own| own.ends / own.by),
            kind: part.kind,
            hangs: [place[12], place[13], place[14]],
            most,
            whose: is_somebodys.then_some((0.0, 1.0)), // nobody is far away before they were looked at
            there: 1.0,
        });
    }

    /// How those go on that do not stay as they are, not all in every picture (`InTurn`): *stands* tells where that part
    /// of the list is drawn, *whose* how far away whoever has it is, squared, and how many times as large they are; None:
    /// it is not seen now.
    pub fn follows(
        &mut self,
        second: f64,
        stands: impl Fn(usize) -> Option<Matrix>,
        whose: impl Fn(usize) -> Option<(f64, f64)>,
    ) {
        for at in self.turn.takes(self.told.len(), second) {
            let (number, own) = &self.told[at];
            let own = match own {
                Told::Small(own) => &mut self.parts[*own],
                Told::Model(own) => {
                    if let Some((models, world)) = self.models.as_mut().zip(stands(*number)) {
                        models.stands(*own, &world);
                    }
                    continue;
                }
            };
            if own.whose.is_some() {
                own.whose = whose(*number).or(own.whose);
            }
            let is_placed = self.models.is_some() && matches!(own.kind, Kind::Cloth | Kind::Decal);
            if let Some(world) = is_placed.then(|| stands(*number)).flatten() {
                own.hangs = [world[12], world[13], world[14]];
                own.most = self.sizes.as_it_lies(own.kind, &world);
            }
        }
    }

    /// That *part* with that *mesh* cuts the ground open. The number of its hole; 0: it stays open.
    pub fn adds_hole(&mut self, part: &Part, mesh: &rdm::Model) -> u8 {
        // A hole of Anno 117 has only the rule of the whole object.
        if self.dither.is_none() || self.closing.is_none() || !self.fades && self.whole.is_none() {
            return 0;
        }
        let size = self.sizes.of(part, mesh, self.is_excused);
        let Some(number) = u8::try_from(self.holes.len() + 1).ok().filter(|_| size > 0.0) else {
            crate::journal::tells("NOT CLOSED with the distance: a hole in the ground");
            return 0;
        };
        self.holes.push((size, number, -1.0)); // told in the first picture
        number
    }

    /// How large the hole with that *number* is; one that never closes is larger than all. All are seen from the same distance,
    /// so the larger one is always open as far as the smaller one, or further.
    pub fn hole_size(&self, number: u8) -> f64 {
        self.holes.iter().find(|own| own.1 == number).map_or(f64::INFINITY, |own| own.0)
    }

    /// The same as `looked_at` for the holes: *change* gets the number of each and how much of it is open.
    pub fn holes(
        &mut self,
        (place, angle): (Point, f64),
        all: bool,
        mut change: impl FnMut(u8, f32),
    ) {
        let Some(closing) = self.closing else { return };
        let eye = self.table.eye(place, angle);
        let far = self.object.measured_by(&eye, &crate::figure::UNMOVED);
        for (size, number, was) in &mut self.holes {
            let there = match self.fades {
                _ if all || self.stays_open => 1.0,
                true => {
                    let seen = self.rule.seen(*size * self.grown, far);
                    kept(seen.min(f64::from(self.alpha) / 255.0))
                }
                false => whole_object_117::kept(self.alpha),
            };
            let open = closing.at(there);
            if std::mem::replace(was, open) != open {
                change(*number, open);
            }
        }
    }

    pub fn is_there(&self) -> bool {
        let has_models = self.models.as_ref().is_some_and(Models::is_there);
        has_models || !self.parts.is_empty() || !self.holes.is_empty()
    }

    /// The same as `looked_at` for the models of Anno 117: *change* gets a block and whether it is out.
    pub fn models(
        &mut self,
        (place, angle): (Point, f64),
        look: Look,
        all: bool,
        change: impl FnMut(usize, bool),
    ) {
        let Some(own) = &mut self.models else { return };
        let eye = self.table.eye(place, angle);
        let far = self.object.measured_by(&eye, &crate::figure::UNMOVED);
        let is_whole_seen = match self.whole {
            Some(_) => self.alpha > 0,
            None => self.rule.seen(own.size(), far) > 0.0,
        };
        own.looked_at(&Look { is_whole_seen, ..look }, all, change);
    }

    /// How much of the whole object is seen from there; None: no other share than before. It is asked first, as the
    /// others go by it. *all*: it is seen fully.
    pub fn whole(&mut self, (place, angle): (Point, f64), all: bool) -> Option<f32> {
        let (eye, unmoved) = (self.table.eye(place, angle), &crate::figure::UNMOVED);
        let alpha = match (&self.whole, &self.whole_1800) {
            (None, None) => return None,
            _ if all => u8::MAX,
            (Some(rule), _) => {
                rule.seen(self.models.as_ref()?.size(), self.object.measured_by(&eye, unmoved))
            }
            (_, Some(rule)) => {
                rule.seen(self.object.far(&eye, unmoved), eye.factor(), self.is_excused)
            }
        };
        let was = std::mem::replace(&mut self.alpha, alpha);
        // In Anno 1800 each part takes it for itself (`looked_at`).
        let share = |own: u8| match self.fades {
            true => f32::from(u8::from(own > 0)),
            false => f32::from(own) / 255.0,
        };
        (share(was) != share(alpha)).then(|| share(alpha))
    }

    /// How much of the whole object `whole` found, for what is only asked with it. *all*: it is seen fully.
    pub fn of_whole(&self, all: bool) -> f64 {
        if all { 1.0 } else { f64::from(self.alpha) / 255.0 }
    }

    /// How much is seen from there of an effect as large as that. Its alpha is that share in eight bits (0x141cbf96f), and
    /// the particles take it (0x141cb59d0). In Anno 117 they are there at once: 0x142326ea0 works
    /// out a share too, but into a place that nobody reads (0x1424ca600), and draws with the old values (0x1424ca61a).
    pub fn of_effects(&self, (place, angle): (Point, f64), all: bool) -> impl Fn(f64) -> f64 {
        let eye = self.table.eye(place, angle);
        let far = self.object.measured_by(&eye, &crate::figure::UNMOVED);
        let (rule, fades, whole) = (self.rule, self.fades, f64::from(self.alpha) / 255.0);
        let (is_excused, grown) = (self.is_excused, self.grown);
        move |size| match if is_excused { 1.0 } else { rule.seen(size * grown, far) } {
            _ if all => 1.0,
            // 0x1424c5504 of Anno 117 takes the alpha of the whole object.
            there if !fades && there > 0.0 => whole,
            there if fades => ((there * 255.0).floor() / 255.0).min(whole),
            there => f64::from(u8::from(there > 0.0)),
        }
    }

    /// The camera stands at that *place* in the space of the game, with that angle from top to bottom: *change* gets
    /// each block that looks another way than before. *all*: whether every part is wanted now.
    pub fn looked_at(
        &mut self,
        (place, angle): (Point, f64),
        all: bool,
        mut change: impl FnMut(usize, Seen),
    ) {
        let eye = self.table.eye(place, angle);
        let far = self.object.measured_by(&eye, &crate::figure::UNMOVED);
        // UNKNOWN how a half gone cloth looks: here it is there until it is gone.
        let is_gone = |own: &Small| {
            let Some(rule) = self.cloth.as_ref().filter(|_| own.kind == Kind::Cloth) else {
                return false;
            };
            let (far, angle) = eye.away(own.hangs);
            rule.share(far, angle) == 0.0
        };
        for own in &mut self.parts {
            // Who walks is an object of its own, and does not fade with this one.
            let ((far, grown), alpha) = match own.whose {
                Some(whose) => (whose, u8::MAX),
                None => ((far, self.grown), self.alpha),
            };
            let seen = self.rule.seen((own.size * grown).min(own.most), far);
            let there = match all {
                true => 1.0,
                false if alpha == 0 || far >= own.ends || is_gone(own) => 0.0,
                false if self.fades => seen.min(f64::from(alpha) / 255.0),
                false => seen,
            };
            if std::mem::replace(&mut own.there, there) == there {
                continue;
            }
            let is_mixed = self.mixes && matches!(own.kind, Kind::Model | Kind::Decal);
            let gone = if is_mixed && there > 0.0 { 1.0 - kept(there) } else { 0.0 };
            for (block, fades) in own.blocks.clone().zip(&own.fades) {
                let shadow_gone = match *fades && self.fades && self.dither.is_some() && there > 0.0
                {
                    true => 1.0 - kept(there),
                    false => 0.0,
                };
                change(block, Seen { is_out: there == 0.0, shadow_gone, gone });
            }
        }
    }
}

impl Goes {
    /// Its number in the list of parts, if somebody has to tell how it goes on.
    fn number(self) -> Option<usize> {
        match self {
            Self::Not => None,
            Self::Along(number) | Self::With { number, .. } => Some(number),
        }
    }
}

/// Whether the file *root* says that its parts are never too small.
fn is_excused(rule: &LeastSize, root: &Node) -> bool {
    !rule.holds(flags(root))
}

fn flags(root: &Node) -> u32 {
    let own = root.find("renderpropertyflags").and_then(|own| own.text.trim().parse().ok());
    own.unwrap_or(0_i64) as u32
}

/// That share as the draw values keep it: eight bits, cut off (0x141cbf96f), of which the copies have the upper four
/// (0x141caad82).
fn kept(share: f64) -> f32 {
    f32::from((share.clamp(0.0, 1.0) * 255.0) as u8 >> 4) / 15.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All parts of this ship move, and it counts all the same (0x14255c680).
    #[test]
    #[ignore = "needs the games"]
    fn a_ship_that_moves_as_a_whole_is_there() {
        let folder = "C:/Program Files (x86)/Steam/steamapps/common/Anno 117 - Pax Romana";
        let game = Game::open(folder.as_ref()).unwrap();
        let cfg = "data/base/graphics/roman/units/ships/flagship_01/flagship_01.cfg";
        let root = Node::read(&String::from_utf8_lossy(&game.bytes(cfg).unwrap()));
        let mut own = Tiny::read(&game, &root, None).unwrap();
        let at = |far: f64| ([0.0, 0.0, far], 0.7);
        let play = anno_files::sequence::Play::default();
        let wish = anno_files::parts::Wish { play, variant: 0, ground: 0.0, random: &|| 0 };
        let around = anno_files::parts::Around::default();
        let all = anno_files::parts::whole(cfg, &around, &wish, &game).all;
        for (number, part) in all.iter().enumerate().filter(|own| own.1.kind == Kind::Model) {
            let mesh = rdm::read(&game.bytes(&part.mesh).unwrap(), false).ok().unwrap();
            own.add(number..number + 1, (&game, part), &mesh, vec![false], Goes::Along(number));
        }
        assert_eq!([20.0, 100.0, 200.0].map(|far| own.whole(at(far), false)), [None; 3]);
        assert_eq!(own.whole(at(100_000.0), false), Some(0.0));
        assert_eq!(own.whole(at(20.0), false), Some(1.0));
    }

    #[test]
    fn the_share_has_sixteen_steps() {
        assert_eq!([0.0, 0.05, 0.5, 0.95, 1.0].map(kept), [0.0, 0.0, 7.0 / 15.0, 1.0, 1.0]);
    }

    /// By the numbers of each game: two things of half a metre, one of the object, the other of somebody.
    #[test]
    #[ignore = "needs the games"]
    fn what_somebody_has_goes_by_how_far_away_they_are() {
        const THEIRS: usize = 5; // its number in the list of parts
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let mut tiny = Tiny::read(&game, &Node::read("<Config></Config>"), None).unwrap();
            for whose in [None, Some((0.0, 1.0))] {
                let block = tiny.parts.len();
                tiny.parts.push(Small {
                    blocks: block..block + 1,
                    size: 0.5,
                    fades: vec![false],
                    ends: f64::INFINITY,
                    kind: Kind::Prop,
                    hangs: [0.0; 3],
                    most: f64::INFINITY,
                    whose,
                    there: 1.0,
                });
            }
            tiny.told.push((THEIRS, Told::Small(1)));
            let mut gone = |[object, somebody]: [f64; 2], grown: f64| {
                tiny.grown = grown;
                let whose = |own| (own == THEIRS).then_some((somebody * somebody, grown));
                tiny.follows(0.0, |_| None, whose);
                let mut found = Vec::new();
                let from = ([0.0, 0.0, object], 0.6);
                tiny.looked_at(from, false, |block, own| found.push((block, own.is_out)));
                found
            };
            assert_eq!(gone([10.0, 10.0], 1.0), [], "{:?}", game.which);
            assert_eq!(gone([10.0, 1000.0], 1.0), [(1, true)], "{:?}", game.which);
            assert_eq!(gone([1000.0, 10.0], 1.0), [(0, true), (1, false)], "{:?}", game.which);
            // Drawn much larger from there, both are seen.
            assert_eq!(gone([1000.0, 1000.0], 200.0), [(0, false)], "{:?}", game.which);
        }
    }
}
