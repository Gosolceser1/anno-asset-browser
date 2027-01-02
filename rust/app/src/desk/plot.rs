//! The building plot: the user lays the modules of a building himself, on the tiles of the game,
//! and sees the farm whole. What is laid is kept in a file of its own beside the settings; nothing
//! goes into the game. Whether a piece may stand somewhere says `anno_files::plot`, by the files and
//! the numbers of each game. The tiles are the game's own build grid (`laid_grid`). OURS: the
//! frames of what is laid with their colours, and the frame at the mouse where no model hangs on it
//! (`in_hand::Carried`: in a row, for a field that is drawn, or until the model is there), and in
//! Anno 117 the line around what is near enough, for the grid of that game is as large around every
//! building.
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use anno_files::build_grid::Around;
use anno_files::field_looks::{Built, FieldLooks};
use anno_files::footprints::{Ground, Rules};
use anno_files::game::{Game, Which};
use anno_files::layouts::{Drawn, Layout, Placed};
use anno_files::modules::{Module, Owner, Owners};
use anno_files::placement::{Placement, Reach};
use anno_files::plot::{Plot as Allowed, Why, eighths};
use anno_files::program::Program;
use anno_files::scene::Stand;

use super::bars::Line as Row;
use super::does::Does;
use super::farms::With;
use super::field::{self, Parts};
use super::in_hand::Carried;
pub use super::in_hand::{Plot, Plots};
use super::look::{Font, Letters, Theme};
use super::part::{Kind as Shape, Part, Side};
use super::popup::Line;
use super::{News, State, is};
use crate::dice::Dice;
use crate::fields::Farm;
use crate::ifo_lines::Colored;
use crate::laid_grid;
use crate::model::Model;
use crate::plays::Picks;
use crate::shelf::Shelf;
use crate::system::{KillTimer, Rect, rings};
use crate::wishes::Sees;
use crate::{Told, journal};

pub const PAUSE: usize = 93; // the timer
const PAUSE_MS: u32 = 700; // clicking on: the farm is built once for all of it
const LIFT: f32 = 0.04; // metres over the ground, that the lines are seen on it
pub(super) const ABOVE: f32 = 0.08; // those of the pieces are over those of the tiles
const HIGH: [f32; 3] = [ABOVE, 0.7, 1.4]; // a frame that has to be seen: over the corn
/// Our own colours: how far one may go, the building, what is laid, and the piece at the mouse.
const RIM: [f32; 3] = [0.45, 0.48, 0.52];
pub(super) const HOUSE: [f32; 3] = [1.0, 0.85, 0.2];
pub(super) const LAID: [f32; 3] = [0.35, 0.75, 1.0];
pub(super) const MAY: [f32; 3] = [0.3, 1.0, 0.4];
pub(super) const MAY_NOT: [f32; 3] = [1.0, 0.25, 0.2];

/// `BuildModeRandomRotation` of what may lie in any quarter.
const QUARTER: i32 = 90;

const HOW: &str = "Click lays · Shift+drag lays many · Right-click takes away · R turns";
const DRAWS: &str =
    "Shift+drag draws a field · Click lays one tile · Right-click takes a field away";
const BORDER: &str = "how the game draws it beside others was not read";
const ADDED: &str = "the game adds it itself";
const NEVER: &str = "the game lets it stand neither straight nor slanted";
const UNSHIPPED: &str = "its model is not shipped";
const LOOSE: &str = "touches neither the building nor a module that does; the game would refuse it";

/// What the user does with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// Begin, and end.
    Shown,
    Done,
    /// The modules, and one of them.
    Kinds,
    Hold(usize),
    /// The next look of it, or with -1 the one before.
    Looks(i32),
    Turns,
    Clears,
}

/// The same for the picture.
pub enum Order {
    Holds(usize),
    Looks(i32),
    Turns,
    Clears,
}

/// One of the modules that can be laid.
struct Kind {
    guid: i64,
    name: String,
    /// The first of its looks that is shipped: the place in `Module::looks`.
    look: usize,
    /// Of each of its looks, whether it is shipped.
    looks: Vec<bool>,
    files: Vec<String>,
    /// How the game builds it.
    built: Built,
    /// All of a group count together.
    group: usize,
    limit: Option<u32>,
    /// Nothing else may stand where it does.
    blocks: bool,
    /// Anno 117: the player draws its border (`field`).
    is_drawn: bool,
    /// Why it cannot be laid here.
    why_not: Option<&'static str>,
}

/// A building with all that says how its modules may lie: read once, never on the window's thread.
pub struct Site {
    pub which: Which,
    pub cfg: String,
    /// The number of the building.
    owner: i64,
    ground: Ground,
    kinds: Vec<Kind>,
    allowed: Allowed,
    /// Which look a tile gives to a field. None: NOT FOUND in the program.
    by_tile: Option<FieldLooks>,
    /// Anno 1800: `touches`. None: NOT FOUND, or nothing here joins; then nothing does.
    near: Option<f64>,
    /// Whether nothing may stand on the building.
    blocks: bool,
    /// Tiles on the longest side of a field. None: NOT FOUND, or no field is drawn here.
    most: Option<i64>,
}

pub(super) fn text(why: Why) -> String {
    match why {
        Why::Taken(None) => "The building stands there".into(),
        Why::Taken(Some(_)) => "Something stands there".into(),
        Why::TooTall(_) => "Too high to stand below that gate".into(),
        Why::TooFar => "Too far from the building".into(),
        Why::Loose => "It has to touch the building, or a module that does".into(),
        Why::Full(most) => format!("The game allows {most}"),
        Why::NotOnThisGrid => "The game does not let it stand turned so".into(),
        Why::NoGround => "It names no ground of its own".into(),
        Why::Unknown(what) => format!("Not known whether the game allows it: {what}"),
    }
}

/// Anno 1800, in 0x140d1a110, which is asked for each building around a piece that joins: load the
/// number that the squared distance between the middles of two facing sides has to be less than
/// (0x140d1a281) for the two to go by each other. In square tiles. Read on 2026-12-29.
const TOUCHES: (u64, &str) = (
    0x1_40D1_A234,
    "f3 0f 10 15 ?? ?? ?? ?? f3 0f 11 4c 24 34 f3 0f 11 4c 24 44 f3 0f 11 5c 24 30 \
     f3 0f 11 64 24 38 f3 0f 11 64 24 48 f3 0f 11 44 24 4c",
);
/// Where the distance to that number stands in it, and where the instruction ends that uses it.
const TOUCHES_AT: [usize; 2] = [4, 8];

/// How near two sides are that go by each other, as `TOUCHES` has it. None: NOT FOUND.
fn touches(game: &Game) -> Option<f64> {
    let program = Program::open(&game.exe()).ok()?;
    let (address, code) = program.located(TOUCHES.0, TOUCHES.1)?;
    let away = i32::from_le_bytes(code.get(TOUCHES_AT[0]..TOUCHES_AT[1])?.try_into().ok()?);
    let from = address + TOUCHES_AT[1] as u64;
    let own = f32::from_le_bytes(program.exactly(from.checked_add_signed(away.into())?)?);
    (own.is_finite() && own > 0.0).then_some(own.into())
}

fn ends_of(all: &[[f64; 2]]) -> Option<[[f64; 2]; 2]> {
    let first = *all.first()?;
    let ends = |own: [[f64; 2]; 2], at: &[f64; 2]| {
        [
            [0, 1].map(|axis| own[0][axis].min(at[axis])),
            [0, 1].map(|axis| own[1][axis].max(at[axis])),
        ]
    };
    Some(all.iter().fold([first; 2], ends))
}

/// The middles of the four sides: +X, +Z, -X, -Z.
fn middles([[x0, z0], [x1, z1]]: [[f64; 2]; 2]) -> [[f64; 2]; 4] {
    let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    [[x1, z], [x, z1], [x0, z], [x, z0]]
}

/// The tile that a place lies in.
fn tile([x, z]: [f64; 2]) -> [i64; 2] {
    [x.floor() as i64, z.floor() as i64]
}

impl Site {
    /// Err: why nothing can be laid for it.
    pub fn read(shelf: &Shelf, cfg: &str) -> Result<Self, String> {
        let game = &shelf.game;
        let owner = shelf.modules()?.of(cfg).ok_or("it has no modules")?;
        gives_looks(game, owner, cfg);
        let ground = Ground::read(cfg, game).ok_or("NOT FOUND: the ground that it takes")?;
        let (rules, placement) = (Rules::read(game)?, Placement::read(game)?);
        let allowed = Allowed::new(game, owner, cfg, &rules, &placement)?;
        let mut kinds = Vec::new();
        for (group, (limit, all)) in owner.by_limit().into_iter().enumerate() {
            for own in all {
                kinds.push(Kind::read(shelf, own, (group, limit), (&rules, &allowed)));
            }
        }
        let is_drawn = kinds.iter().any(|own| own.is_drawn);
        let most = if is_drawn { field::many(game).map(|own| own.most) } else { None };
        if most.is_none() {
            let drawn = kinds.iter_mut().filter(|own| own.is_drawn);
            drawn.for_each(|own| own.why_not = Some("NOT FOUND: how large a field may be"));
        }
        let joins = |own: &Kind| !own.built.influenced.is_empty();
        let joins = game.which == Which::Anno1800 && kinds.iter().any(joins);
        let near = if joins { touches(game) } else { None };
        if joins && near.is_none() {
            journal::tells("NOT FOUND: how near two modules join: each keeps its look and turn");
        }
        Ok(Self {
            near,
            most,
            which: game.which,
            cfg: cfg.into(),
            owner: owner.guid,
            ground,
            kinds,
            blocks: rules.of(owner.guid).is_none_or(|own| own.blocks),
            allowed,
            by_tile: FieldLooks::read(game),
        })
    }

    /// What of its looks and turns goes by the tile while many are laid in one go: only what the
    /// game lays by whole areas (`PlazaSize`, 0x140b2b715), and not what is longer than wide and
    /// turned to any quarter (0x140b2b815). Anno 117 asks nothing of that: 0x1435031a1 looks only
    /// whether more than one is laid.
    fn by_tile(&self, own: &Kind) -> Option<&FieldLooks> {
        if self.which == Which::Anno117 {
            return self.by_tile.as_ref().filter(|_| own.built.by_player);
        }
        let by = self.by_tile.as_ref().filter(|_| own.built.plaza > 0)?;
        let border = self.allowed.border(own.piece(), [0.0; 2], 0);
        let long = |axis: usize| {
            let all = border.iter().flatten().map(|own| own[axis]);
            let ends = all
                .fold((f64::INFINITY, f64::NEG_INFINITY), |own, at| (own.0.min(at), own.1.max(at)));
            (ends.1 - ends.0).round()
        };
        (own.built.turns != QUARTER || long(0) == long(1)).then_some(by)
    }

    /// Whether the user picks its look himself, as in the game (`AllowChangeVariation`).
    fn is_picked(&self, own: &Kind) -> bool {
        let has_more = own.looks.iter().filter(|own| **own).count() > 1;
        own.built.changes && (has_more || own.built.instead.len() > 1)
    }

    /// The next piece after *own* in the list of the game that has it; one that cannot be laid here
    /// is gone over. None: it is in no list.
    fn next_of(&self, own: &Kind) -> Option<usize> {
        let all = &own.built.instead;
        let at = all.iter().position(|guid| *guid == own.guid)?;
        let after = all[at + 1..].iter().chain(&all[..at]);
        let place = |guid: &i64| {
            self.kinds.iter().position(|own| own.guid == *guid && own.why_not.is_none())
        };
        after.into_iter().find_map(place)
    }

    fn kind(&self, guid: i64) -> Option<&Kind> {
        self.kinds.iter().find(|own| own.guid == guid)
    }

    /// How many of that group are laid; of drawn fields the parts of tiles.
    fn many(&self, laid: &Laid, group: usize) -> (usize, usize) {
        let is = |guid: i64| self.kind(guid).is_some_and(|own| own.group == group);
        let drawn = laid.drawn.iter().filter(|own| is(own.guid));
        let parts = drawn.map(|own| own.covers.iter().filter(|own| **own).count()).sum();
        (laid.placed.iter().filter(|own| is(own.guid)).count(), parts)
    }

    /// The tiles of the map that the building takes.
    fn house(&self) -> Parts {
        let tiles = self.ground.tiles.iter();
        let on_map =
            |own: &[f64; 2]| tile([0, 1].map(|axis| own[axis] + self.allowed.stands[axis]));
        tiles.flat_map(|own| field::whole(on_map(own))).collect()
    }

    /// The least and the most x and z of what lies there, in tiles. None: it names no ground.
    fn ends(&self, own: &Placed) -> Option<[[f64; 2]; 2]> {
        ends_of(self.tiles(own).as_flattened())
    }

    /// On which sides of *own* something lies that its look and turn go by, in bits: +X, +Z, -X, -Z
    /// of the map; and which of *laid* those are. Two count as beside each other when the middles of
    /// their facing sides are nearer than `touches` says (Anno 1800 0x140d1a110).
    fn sides(&self, laid: &[Placed], at: usize) -> (u8, Vec<usize>) {
        let own = &laid[at];
        let known = (self.kind(own.guid), self.ends(own), self.near);
        let (Some(kind), Some(ends), Some(near)) = known else { return (0, Vec::new()) };
        let house = self.ground.tiles.iter().flat_map(|own| {
            let [x, z] = [0, 1].map(|axis| (own[axis] + self.allowed.stands[axis]).floor());
            [[x, z], [x + 1.0, z + 1.0]]
        });
        let house = ends_of(&house.collect::<Vec<_>>()).map(|own| (None, self.owner, own));
        let others = laid.iter().enumerate().filter(|own| own.0 != at);
        let others = others.filter_map(|(at, own)| Some((Some(at), own.guid, self.ends(own)?)));
        let (mut found, mut beside) = (0, Vec::new());
        for (whose, guid, other) in house.into_iter().chain(others) {
            if !kind.built.influenced.contains(&guid) {
                continue;
            }
            let (own, other) = (middles(ends), middles(other));
            let meets = |side: usize| {
                let ([x, z], [a, b]) = (own[side], other[(side + 2) % 4]);
                (x - a).powi(2) + (z - b).powi(2) < near
            };
            let sides = (0..4).filter(|side| meets(*side)).fold(0, |all, side| all | 1 << side);
            found |= sides;
            beside.extend(whose.filter(|_| sides != 0));
        }
        (found, beside)
    }

    /// What a piece takes that lies there, on the map.
    fn tiles(&self, own: &Placed) -> Vec<[[f64; 2]; 4]> {
        let place = [own.place[0].into(), own.place[2].into()];
        let mut all = self.allowed.tiles((own.guid, own.variation), place, eighths(own.turn));
        for own in all.as_flattened_mut() {
            *own = [0, 1].map(|axis| own[axis] + self.allowed.stands[axis]);
        }
        all
    }

    /// Tiles of the map where nothing can be built. One that a slanted piece takes in part is none:
    /// OURS; what the grid of Anno 117 shows of such a tile was not read.
    fn taken(&self, Laid { placed: laid, drawn }: &Laid) -> BTreeSet<[i64; 2]> {
        let stands = self.allowed.stands;
        let own = |own: &[f64; 2]| tile([own[0] + stands[0], own[1] + stands[1]]);
        let mut taken: BTreeSet<_> =
            self.ground.tiles.iter().filter(|_| self.blocks).map(own).collect();
        let mut quarters = BTreeMap::<[i64; 2], u8>::new();
        for own in laid.iter().filter(|own| self.kind(own.guid).is_some_and(|own| own.blocks)) {
            let is_slanted = eighths(own.turn) % 2 != 0;
            for corners in self.tiles(own) {
                let middle = [0, 1].map(|axis| (corners[0][axis] + corners[2][axis]) / 2.0);
                if !is_slanted {
                    taken.insert(tile(middle));
                    continue;
                }
                // A step of the slanted grid lies half in each of two tiles, over their border.
                let is_beside = (middle[0] - middle[0].round()).abs() < 0.25;
                for by in [-0.25, 0.25] {
                    let [x, z] = middle;
                    let half = if is_beside { [x + by, z] } else { [x, z + by] };
                    *quarters.entry(tile(half)).or_default() += 1;
                }
            }
        }
        for own in drawn {
            let own = field::parts(own, self.allowed.stands);
            taken.extend(field::tiles(&own));
        }
        taken.extend(quarters.into_iter().filter(|own| own.1 >= 4).map(|own| own.0));
        taken
    }

    /// The game's grid around the building, in the picture, whose x is *side* times that of the map.
    fn grid(&self, laid: &Laid, side: f64, slanted: bool) -> laid_grid::Site {
        let end = |axis: usize, pick: fn(f64, f64) -> f64| {
            self.ground.outlines.iter().flatten().map(|own| own[axis]).reduce(pick).unwrap_or(0.0)
        };
        let ends = [0, 1].map(|axis| [end(axis, f64::min), end(axis, f64::max)]);
        let [x, z] = ends.map(|own| (own[0] + own[1]) / 2.0);
        let is_turned = side < 0.0;
        let column = |own: i64| if is_turned { -own - 1 } else { own };
        let taken = self.taken(laid).into_iter().map(|[x, z]| [column(x) as i32, z as i32]);
        let stands = self.allowed.stands;
        laid_grid::Site {
            middle: [side * x, z],
            size: ends.map(|own| own[1] - own[0]),
            start: [-side * stands[0], -stands[1]],
            around: Around::Owner(match self.allowed.reach {
                Reach::Tiles(own) => own as f64,
                Reach::Free | Reach::SameHarbour => 0.0, // as the asset has it
            }),
            taken: taken.collect(),
            slanted,
        }
    }

    /// The line around all tiles that are near enough, where the game's grid does not show it.
    fn rim(&self, side: f64) -> Colored {
        let Reach::Tiles(far) = self.allowed.reach else { return (RIM, Vec::new()) };
        if self.which != Which::Anno117 {
            return (RIM, Vec::new());
        }
        let off = self.allowed.stands;
        let is_in = |[x, z]: [i64; 2]| {
            (x as f64 + 0.5 - off[0]).hypot(z as f64 + 0.5 - off[1]) <= far as f64
        };
        let at = |x: i64, z: i64| {
            [(side * (x as f64 - off[0])) as f32, LIFT, (z as f64 - off[1]) as f32]
        };
        let mut lines = Vec::new();
        for (x, z) in (-far - 2..far + 2).flat_map(|x| (-far - 2..far + 2).map(move |z| (x, z))) {
            if is_in([x, z]) != is_in([x + 1, z]) {
                lines.extend([at(x + 1, z), at(x + 1, z + 1)]);
            }
            if is_in([x, z]) != is_in([x, z + 1]) {
                lines.extend([at(x, z + 1), at(x + 1, z + 1)]);
            }
        }
        (RIM, lines)
    }
}

impl Kind {
    fn piece(&self) -> (i64, usize) {
        (self.guid, self.look)
    }

    /// The look that it begins with when the player picks it (0x140b29d40): the one that the data
    /// says (`BuildModeStartVariation`), else any one, also of what lets nobody pick (0x140b29e4d; Anno
    /// 117 0x14f907d25, protected part).
    /// OURS: the dice.
    fn starts(&self, which: Which, dice: &Dice) -> usize {
        let any = || dice.roll() as usize % self.looks.len().max(1);
        let own = match self.built.starts.filter(|own| *own < self.looks.len()) {
            Some(own) => own,
            None if which == Which::Anno1800 || self.built.by_player => any(),
            // Anno 117 has kinds with a rule of their own (0x14f907ce3, protected part).
            None => self.look,
        };
        if self.looks.get(own) == Some(&true) { own } else { self.look }
    }

    fn read(
        shelf: &Shelf,
        own: &Module,
        (group, limit): (usize, Option<u32>),
        (rules, allowed): (&Rules, &Allowed),
    ) -> Self {
        let looks: Vec<_> = own.looks.iter().map(|look| own.files.contains(look)).collect();
        let look = looks.iter().position(|own| *own);
        let piece = (own.guid, look.unwrap_or(0));
        let rule = rules.of(own.guid);
        // All fields of one building are drawn, and none sets a radius (the test looks).
        let is_drawn = own.folder.is_some();
        let why_not = if own.is_added {
            Some(ADDED)
        } else if is_drawn {
            let is_known = shelf.which() == Which::Anno117 && allowed.reach == Reach::Free;
            match (is_known, own.files.is_empty()) {
                (true, false) => None,
                (true, true) => Some(UNSHIPPED),
                _ => Some(BORDER),
            }
        } else if look.is_none() {
            Some(UNSHIPPED)
        } else if allowed.border(piece, [0.0; 2], 0).is_empty() {
            Some("its file names no ground")
        } else {
            (allowed.may_stand(piece) == [false; 2]).then_some(NEVER)
        };
        // What the list calls it; else what assets.xml does.
        let thing = shelf.catalogue.things.iter().find(|one| one.guids.contains(&own.guid));
        let name = thing.map_or(&own.name, |own| &own.name).clone();
        let blocks = rule.is_none_or(|own| own.blocks);
        let (look, built) = (piece.1, own.built.clone());
        let (guid, files) = (own.guid, own.looks.clone());
        Self { guid, name, look, looks, files, built, group, limit, blocks, is_drawn, why_not }
    }
}

/// What the user laid for a building.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Laid {
    pub placed: Vec<Placed>,
    /// Anno 117: the fields that he drew.
    pub drawn: Vec<Drawn>,
}

impl Laid {
    pub fn is_empty(&self) -> bool {
        self.placed.is_empty() && self.drawn.is_empty()
    }
}

/// What the window is told.
#[derive(Clone, Debug)]
pub struct Shown {
    pub laid: Laid,
    pub says: String,
    /// The piece in the hand, and its look.
    pub held: (usize, usize),
    /// The file whose model the picture needs, to show it in hand. None: it has it, or needs none.
    pub wants: Option<String>,
}

/// The piece at the mouse, as it would lie.
#[derive(Clone, Copy, Debug)]
struct Piece {
    place: [f64; 2],
    look: usize,
    /// In eighths.
    turn: i32,
    /// Why it may not.
    why: Option<Why>,
}

/// A field as it would become, if the mouse were let go now.
#[derive(Clone, Debug, Default)]
struct Pulled {
    /// Where the mouse was pressed, on the map. None: it is not pressed.
    from: Option<[f64; 2]>,
    /// The tile that the mouse is over.
    to: Option<[i64; 2]>,
    parts: Parts,
    /// Why it is none.
    why: Option<Why>,
}

/// What is laid, and the piece at the mouse: lives with the picture.
pub struct Fields {
    site: Arc<Site>,
    laid: Vec<Placed>,
    drawn: Vec<Drawn>,
    pulled: Pulled,
    /// Of those the game would not keep: they hang on nothing.
    loose: Vec<usize>,
    /// The same of the drawn ones.
    adrift: Vec<usize>,
    held: usize,
    /// The look of what is held, where the tile does not say it.
    look: usize,
    dice: Dice,
    /// In eighths.
    turn: i32,
    over: Option<[f64; 2]>,
    /// Kept: to ask takes a moment.
    piece: Option<Piece>,
    /// Where a piece was laid just now: until the mouse goes on, nothing is said against that place.
    fresh: Option<[f64; 2]>,
    /// Shift and the left button are down: all on the way is laid.
    is_laying: bool,
    /// The first one that was laid in this go.
    row: Option<usize>,
    /// On the mouse in the picture.
    pub carried: Carried,
    pub(super) is_new: bool,
    /// The grid of the game has to be laid anew.
    is_grid_new: bool,
    said: String,
}

impl Fields {
    pub fn new(site: Arc<Site>, laid: Laid, held: usize) -> Self {
        let dice = Dice::of("modules");
        let mut own = Self {
            look: site.kinds.get(held).map_or(0, |own| own.starts(site.which, &dice)),
            dice,
            site,
            laid: laid.placed,
            drawn: laid.drawn,
            pulled: Pulled::default(),
            loose: Vec::new(),
            adrift: Vec::new(),
            held,
            turn: 0,
            over: None,
            piece: None,
            fresh: None,
            is_laying: false,
            row: None,
            carried: Carried::default(),
            is_new: true,
            is_grid_new: true,
            said: String::new(),
        };
        own.changed();
        own.turns(0);
        own
    }

    /// How far from the building a piece of the largest kind reaches that is laid beside it: so
    /// much has to be in the picture.
    pub fn room(&self) -> f64 {
        let far = |own: &[Vec<[f64; 2]>]| {
            let all = own.iter().flatten().flatten();
            all.fold(0.0_f64, |most, own| most.max(own.abs()))
        };
        let kinds = self.site.kinds.iter().filter(|own| own.why_not.is_none());
        let kinds = kinds.map(|own| far(&self.site.allowed.border(own.piece(), [0.0; 2], 0)));
        let drawn = self.site.kinds.iter().filter(|own| own.is_drawn && own.why_not.is_none());
        // OURS: as if all that may be drawn were a square beside it.
        let drawn =
            drawn.filter_map(|own| own.limit).max().map_or(0.0, |own| f64::from(own).sqrt());
        far(&self.site.ground.outlines) + drawn.max(2.0 * kinds.fold(0.0, f64::max))
    }

    /// All that is laid.
    fn all(&self) -> Laid {
        Laid { placed: self.laid.clone(), drawn: self.drawn.clone() }
    }

    fn is_drawing(&self) -> bool {
        self.held().is_some_and(|own| own.is_drawn && own.why_not.is_none())
    }

    fn drawn_parts(&self) -> Parts {
        self.drawn.iter().flat_map(|own| field::parts(own, self.site.allowed.stands)).collect()
    }

    /// Look again what the field at the mouse would be; whether that is another one than before.
    fn pulls(&mut self, is_same_else: bool) -> bool {
        let on_map = |own: [f64; 2]| [0, 1].map(|axis| own[axis] + self.site.allowed.stands[axis]);
        let over = self.over.filter(|_| self.is_drawing()).map(on_map);
        let to = over.map(tile);
        if is_same_else && to == self.pulled.to {
            return false;
        }
        let from = self.pulled.from;
        let shape = over.zip(self.site.most).map(|(over, most)| {
            let from = from.unwrap_or(over);
            self.shape(field::pulled(from, over, most), from)
        });
        let (parts, why) = match shape {
            Some(Ok(own)) => (own, None),
            Some(Err(why)) => (Parts::new(), Some(why)),
            None => Default::default(),
        };
        self.pulled = Pulled { from, to, parts, why };
        true
    }

    /// What the game would keep of such a field. Err: nothing.
    fn shape(&self, rect: field::Rect, from: [f64; 2]) -> Result<Parts, Why> {
        let kind = self.held().ok_or(Why::NoGround)?;
        let laid = self.site.many(&self.all(), kind.group).1;
        let left = match kind.limit {
            // As `plot` in files has it for 0; to name none is no more known here.
            None | Some(0) => {
                return Err(Why::Unknown("whether a limit of 0 lets any number stand"));
            }
            Some(most) => {
                let left = (4 * most as usize).saturating_sub(laid);
                Some(left).filter(|own| *own > 0).ok_or(Why::Full(most))?
            }
        };
        let (house, others) = (self.site.house(), self.drawn_parts());
        let taken = if self.site.blocks { &house } else { &Parts::new() };
        let own = field::drawn(rect, from, [taken, &others, &house], Some(left));
        if !own.is_empty() {
            return Ok(own);
        }
        let tile = field::whole(tile(from));
        Err(if tile.iter().any(|own| taken.contains(own)) {
            Why::Taken(None)
        } else if tile.iter().any(|own| others.contains(own)) {
            Why::Taken(Some(0))
        } else {
            Why::Loose
        })
    }

    pub fn is_laying(&self) -> bool {
        self.is_laying
    }

    /// Shift and the left button go down, or up again: then a field is done.
    pub fn lays_on(&mut self, is_on: bool) {
        self.is_laying = is_on;
        if !is_on && self.pulled.from.is_some() {
            self.draws();
        }
    }

    /// The field at the mouse becomes one; whether it is any.
    fn draws(&mut self) -> bool {
        let Some(guid) = self.held().map(|own| own.guid) else { return false };
        let parts = std::mem::take(&mut self.pulled.parts);
        let was_pulled = self.pulled.from.take().is_some();
        let own = field::made(guid, &parts, self.site.allowed.stands);
        let is_any = own.is_some();
        self.drawn.extend(own);
        if is_any {
            self.changed();
            self.pulled.why = None; // until the mouse goes on
        } else if was_pulled {
            self.pulls(false);
        }
        is_any
    }

    fn held(&self) -> Option<&Kind> {
        self.site.kinds.get(self.held)
    }

    /// Look again what the piece at the mouse is; whether that is another place than before.
    fn looks(&mut self, is_same_else: bool) -> bool {
        let is_pulled = self.pulls(is_same_else);
        let site = &self.site;
        let own = self.held().zip(self.over);
        let own = own.and_then(|(kind, over)| Some((kind.guid, self.lies(kind, over)?)));
        if is_same_else && own.map(|own| own.1.place) == self.piece.map(|own| own.place) {
            return is_pulled;
        }
        self.piece = own.map(|(guid, own)| {
            let why = site.allowed.refuses(&self.laid, (guid, own.look), own.place, own.turn);
            Piece { why, ..own }
        });
        self.fresh = self.fresh.filter(|own| self.piece.is_some_and(|now| now.place == *own));
        true
    }

    /// How a piece of that *kind* would lie that is held at *over*. One alone is as the player
    /// holds it; of several that are laid in one go each has the look and the turn of its tile
    /// (0x140b2d790 to 0x140b2d7a5: only where the area is more than one).
    fn lies(&self, kind: &Kind, over: [f64; 2]) -> Option<Piece> {
        let site = &self.site;
        let snaps = |look, turn| site.allowed.snaps((kind.guid, look), over, turn);
        let own = Piece {
            place: snaps(self.look, self.turn)?,
            look: self.look,
            turn: self.turn,
            why: None,
        };
        let by = site.by_tile(kind).filter(|_| self.row.is_some());
        let Some(by) = by else { return Some(own) };
        let [x, z] = [0, 1].map(|at| (own.place[at] + site.allowed.stands[at]).floor() as i32);
        let look = by.look(&kind.built, (x, z), kind.looks.len());
        let look = look.filter(|own| kind.looks[*own]).unwrap_or(self.look);
        let turn = (self.turn + 2 * i32::from(by.quarters(&kind.built, (x, z)))).rem_euclid(8);
        Some(Piece { place: snaps(look, turn)?, look, turn, why: None })
    }

    /// The player takes the next look of what he holds, or with -1 the one before
    /// (0x140b2b050). The number has no sign: before the first one it is past the last too. Past
    /// the last comes the first look of the next piece in the list of the game (0x140873aa0), else
    /// the number is wrapped.
    fn takes_look(&mut self, by: i32) {
        let site = self.site.clone();
        let Some(kind) = site.kinds.get(self.held).filter(|own| site.is_picked(own)) else {
            return;
        };
        let many = kind.looks.len() as u32;
        let to = (self.look as u32).wrapping_add_signed(by);
        if to >= many
            && let Some(own) = site.next_of(kind)
        {
            self.held = own;
            self.look = site.kinds[own].look;
            self.turns(0);
        } else {
            // One that is not shipped is gone over; the game would show nothing.
            let goes = (0..many).scan(to, |to, _| {
                let own = *to % many;
                *to = own.wrapping_add_signed(by);
                Some(own as usize)
            });
            self.look = goes.into_iter().find(|own| kind.looks[*own]).unwrap_or(kind.look);
            self.looks(false);
        }
        (self.fresh, self.is_new) = (None, true);
    }

    /// The piece at the mouse, unless it is the one that was laid just now.
    fn waiting(&self) -> Option<Piece> {
        self.piece.filter(|_| self.fresh.is_none())
    }

    /// Something was laid or taken away.
    fn changed(&mut self) {
        let hang = self.site.allowed.hanging(&self.laid);
        let loose = hang.iter().enumerate().filter(|own| *own.1 == Some(false));
        self.loose = loose.map(|own| own.0).collect();
        let hang = field::hanging(&self.drawn_parts(), &Parts::new(), &self.site.house());
        let stands = self.site.allowed.stands;
        let is_adrift = |own: &Drawn| !field::parts(own, stands).is_subset(&hang);
        let adrift = self.drawn.iter().enumerate().filter(|own| is_adrift(own.1));
        self.adrift = adrift.map(|own| own.0).collect();
        (self.is_new, self.is_grid_new) = (true, true);
        self.looks(false);
    }

    /// By that many eighths, or as many more as it takes until the game lets the piece stand so.
    fn turns(&mut self, by: i32) {
        let Some(kind) = self.held() else { return };
        let may = self.site.allowed.may_stand(kind.piece());
        let ways = (by..by + 8).map(|own| (self.turn + own).rem_euclid(8));
        if let Some(turn) = ways.into_iter().find(|own| may[*own as usize % 2]) {
            self.is_grid_new |= (turn - self.turn) % 2 != 0;
            self.turn = turn;
        }
        self.fresh = None;
        self.looks(false);
    }

    /// The mouse is over that place, seen from the building; whether the picture changes.
    pub fn goes(&mut self, to: Option<[f64; 2]>) -> bool {
        self.over = to;
        self.row = self.row.filter(|_| self.is_laying);
        let is_new = self.looks(true);
        self.is_laying && self.lays() || is_new
    }

    /// Lay the piece where the mouse is; whether the game would.
    pub fn lays(&mut self) -> bool {
        if self.is_drawing() {
            if !self.is_laying {
                return self.draws();
            }
            let on_map = |own: [f64; 2]| [0, 1].map(|at| own[at] + self.site.allowed.stands[at]);
            self.pulled.from = self.pulled.from.or(self.over.map(on_map));
            return false;
        }
        self.fresh = None; // a second click there says why not
        let Some((kind, piece)) = self.held().zip(self.piece.filter(|own| own.why.is_none()))
        else {
            return false;
        };
        let [x, z] = piece.place;
        let own = Placed {
            guid: kind.guid,
            variation: piece.look,
            place: [x as f32, 0.0, z as f32],
            turn: piece.turn as f32 * FRAC_PI_4,
        };
        self.laid.push(own);
        self.fresh = Some([x, z]);
        if self.is_laying {
            self.goes_on();
        }
        self.joins(self.laid.len() - 1, true);
        // Those of a row come with the next scene: each has the look of its tile.
        let last = self.laid.last().filter(|_| !self.is_laying);
        let down = last.and_then(|own| self.stand(own));
        // Beside others it can have got another look (`joins`).
        let is_it = |own: &Stand| self.cfg() == Some(&own.cfg);
        let down = down.filter(is_it);
        self.carried.puts(down);
        if self.site.which == Which::Anno117 {
            // The next one has another look (0x143501ae6 asks 0x14f907c80, protected part,
            // again after each).
            self.look = self.held().map_or(0, |own| own.starts(self.site.which, &self.dice));
        }
        self.changed();
        true
    }

    /// The piece at that place takes the look and the turn of those beside it, and then each of
    /// these once by its own table; those beside them are not asked (Anno 1800 0x140d198e0,
    /// 0x140d19f31). *goes_on*: these too.
    fn joins(&mut self, at: usize, goes_on: bool) {
        let site = self.site.clone();
        if site.near.is_none() {
            return; // an end or a corner could be wrong: all stay as they are
        }
        let Some(kind) =
            site.kind(self.laid[at].guid).filter(|own| !own.built.influenced.is_empty())
        else {
            return;
        };
        let (sides, beside) = site.sides(&self.laid, at);
        let own = &self.laid[at];
        // In whole tiles, as the game asks it (0x140d19fb9).
        let is_square = site.ends(own).is_some_and(|[least, most]| {
            let [wide, deep] = [0, 1].map(|axis| (most[axis] - least[axis]).round());
            wide == deep
        });
        let quarters = (eighths(own.turn) / 2) as u8;
        let draw = |many: u32| self.dice.roll() % many.max(1);
        let to = kind.built.joins(sides, own.variation, quarters, is_square, draw);
        if let Some((look, quarters)) = to.filter(|own| kind.looks.get(own.0) == Some(&true)) {
            let own = &mut self.laid[at];
            own.variation = look;
            if i32::from(quarters) * 2 != eighths(own.turn) {
                own.turn = f32::from(quarters) * FRAC_PI_2;
            }
        }
        for own in beside.into_iter().filter(|_| goes_on) {
            self.joins(own, false);
        }
    }

    /// Another one was laid in this go: now the first one is of its tile too.
    fn goes_on(&mut self) {
        let Some(first) = self.row else {
            self.row = Some(self.laid.len() - 1);
            return;
        };
        let Some(own) = self.laid.get(first) else { return };
        let place = [own.place[0].into(), own.place[2].into()];
        let lies = self.held().filter(|kind| kind.guid == own.guid);
        let lies = lies.and_then(|kind| self.lies(kind, place)).filter(|own| own.place == place);
        if let Some(lies) = lies {
            let own = &mut self.laid[first];
            (own.variation, own.turn) = (lies.look, lies.turn as f32 * FRAC_PI_4);
            self.joins(first, false); // it lies beside the second one
        }
    }

    /// Take away what lies under the mouse.
    pub fn takes(&mut self) {
        let own = self.over.and_then(|own| self.site.allowed.at(&self.laid, own));
        if let Some(own) = own {
            let gone = self.laid.remove(own);
            if let Some(gone) = self.stand(&gone) {
                self.carried.takes_back(&gone);
            }
            self.fresh = None;
            self.changed();
            return;
        }
        let stands = self.site.allowed.stands;
        let Some(over) = self.over else { return };
        let tile = tile([0, 1].map(|axis| over[axis] + stands[axis]));
        let is_there = |own: &Drawn| field::tiles(&field::parts(own, stands)).contains(&tile);
        // OURS: a whole one, as it was drawn in one go.
        if let Some(own) = self.drawn.iter().rposition(is_there) {
            self.drawn.remove(own);
            self.changed();
        }
    }

    pub fn does(&mut self, own: Order) {
        match own {
            Order::Holds(own) => {
                self.held = own;
                self.pulled = Pulled::default();
                self.look = self.held().map_or(0, |own| own.starts(self.site.which, &self.dice));
                (self.fresh, self.is_new) = (None, true);
                self.turns(0);
            }
            Order::Looks(by) => self.takes_look(by),
            Order::Turns => self.turns(1),
            Order::Clears => {
                if !self.all().is_empty() {
                    self.laid.clear();
                    self.drawn.clear();
                    self.fresh = None;
                    self.changed();
                }
            }
        }
    }

    /// The scene is another one: it has no grid yet.
    pub fn stands_anew(&mut self) {
        (self.is_new, self.is_grid_new) = (true, true);
        self.carried.stands_anew();
    }

    /// The file of what is in hand. None: the user draws it, so there is no model yet.
    pub fn cfg(&self) -> Option<&String> {
        let kind = self.held().filter(|own| own.why_not.is_none() && !own.is_drawn)?;
        kind.files.get(self.look).filter(|_| kind.looks.get(self.look) == Some(&true))
    }

    /// How it stands in the scene, as `stands` has it.
    fn stand(&self, own: &Placed) -> Option<Stand> {
        let cfg = self.site.kind(own.guid)?.files.get(own.variation)?.clone();
        let [x, z] = [own.place[0], own.place[2]].map(f64::from);
        Some(Stand { cfg, x: -x, z, turn: f64::from(own.turn).to_degrees(), farm: 0 })
    }

    /// Where the model on the mouse stands, and whether it may stand there. None: there is none, a
    /// row is laid, or one was laid there and the mouse still is.
    pub fn hand(&self) -> Option<(Stand, bool)> {
        let own = self.waiting().filter(|_| !self.is_laying)?;
        let [x, z] = own.place.map(|own| own as f32);
        let (guid, turn) = (self.held()?.guid, own.turn as f32 * FRAC_PI_4);
        let placed = Placed { guid, variation: own.look, place: [x, 0.0, z], turn };
        let stand = self.stand(&placed).filter(|own| self.carried.cfg() == Some(&own.cfg))?;
        Some((stand, own.why.is_none()))
    }

    /// The grid of the game, when it has to be laid anew.
    pub fn grid(&mut self, side: f64) -> Option<laid_grid::Site> {
        let is_new = std::mem::take(&mut self.is_grid_new);
        is_new.then(|| self.site.grid(&self.all(), side, self.turn % 2 != 0))
    }

    /// What the window has to know, if that is something else than before.
    pub fn news(&mut self) -> Option<Shown> {
        let pulled = &self.pulled;
        let says = match self.waiting().and_then(|own| own.why).or(pulled.why) {
            Some(why) => text(why),
            None if pulled.from.is_some() => format!("{} tiles", pulled.parts.len().div_ceil(4)),
            None if !self.loose.is_empty() || !self.adrift.is_empty() => format!("Red: {LOOSE}"),
            None => String::new(),
        };
        let is_new = std::mem::take(&mut self.is_new) || says != self.said;
        self.said.clone_from(&says);
        let held = (self.held, self.look);
        let wants = || self.carried.wants(self.cfg());
        is_new.then(|| Shown { laid: self.all(), says, held, wants: wants() })
    }

    /// The borders of all that lies there and of the piece at the mouse, on ground so high.
    pub fn lines(&self, side: f64, level: f64) -> Vec<Colored> {
        let site = &self.site;
        let mut frames = [Vec::new(), Vec::new()];
        for (at, own) in self.laid.iter().enumerate() {
            let place = [own.place[0].into(), own.place[2].into()];
            let border = site.allowed.border((own.guid, own.variation), place, eighths(own.turn));
            frames[usize::from(self.loose.contains(&at))].extend(outline(&border, side));
        }
        let stands = site.allowed.stands;
        for (at, own) in self.drawn.iter().enumerate() {
            let border = field::border(&field::parts(own, stands), stands, side, ABOVE);
            frames[usize::from(self.adrift.contains(&at))].extend(border);
        }
        let [laid, loose] = frames;
        let house = outline(&site.ground.outlines, side);
        let mut all = vec![site.rim(side), (HOUSE, house), (LAID, laid), (MAY_NOT, raised(&loose))];
        // The module itself hangs on the mouse then: Anno 1800 colours it by what may be done there;
        // of Anno 117 the red border stays, as for a building (`town`).
        let has_hand = self.carried.is_drawn() && !self.is_laying;
        let is_shown = |own: &Piece| !has_hand || site.which == Which::Anno117 && own.why.is_some();
        if let Some((kind, own)) = self.held().zip(self.waiting().filter(is_shown)) {
            let (Piece { place, turn, why, .. }, piece) = (own, (kind.guid, own.look));
            let color = if why.is_none() { MAY } else { MAY_NOT };
            let flat = outline(&site.allowed.border(piece, place, turn), side);
            let mut lines = raised(&flat);
            // A cross in each tile: a thin line alone is hard to see on the ground.
            for corners in site.allowed.tiles(piece, place, turn).into_iter().filter(|_| !has_hand)
            {
                let at = |own: usize| {
                    let (own, other) = (corners[own], corners[(own + 2) % 4]);
                    let [x, z] = [0, 1].map(|axis| 0.9 * own[axis] + 0.1 * other[axis]);
                    [(side * x) as f32, ABOVE, z as f32]
                };
                lines.extend([at(0), at(2), at(1), at(3)]);
            }
            all.push((color, lines));
        }
        if let Some(to) = self.pulled.to {
            let nothing = Parts::from(field::whole(to));
            let (parts, color) = match self.pulled.why {
                Some(_) => (&nothing, MAY_NOT),
                None => (&self.pulled.parts, MAY),
            };
            let mut lines = raised(&field::border(parts, stands, side, ABOVE));
            lines.extend(field::crosses(parts, stands, side, ABOVE));
            all.push((color, lines));
        }
        all.retain(|own| !own.1.is_empty());
        all.iter_mut().flat_map(|own| &mut own.1).for_each(|own| own[1] += level as f32);
        all
    }
}

/// That border as a frame that stands out of the corn, with a post at each corner.
pub(super) fn raised(flat: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let at = |high| flat.iter().map(move |&[x, _, z]| [x, high, z]);
    let mut lines: Vec<_> = HIGH.into_iter().flat_map(at).collect();
    for &[x, _, z] in flat.iter().step_by(2) {
        lines.extend([[x, HIGH[0], z], [x, HIGH[2], z]]);
    }
    lines
}

/// The sides of a border as lines over the ground.
pub(super) fn outline(border: &[Vec<[f64; 2]>], side: f64) -> Vec<[f32; 3]> {
    let at = |own: &[f64; 2]| [(side * own[0]) as f32, ABOVE, own[1] as f32];
    let one = |own: &Vec<[f64; 2]>| {
        let next = own.iter().cycle().skip(1);
        own.iter().zip(next).flat_map(|(a, b)| [at(a), at(b)]).collect::<Vec<_>>()
    };
    border.iter().flat_map(one).collect()
}

/// What the user laid, by game and building.
type Farms = BTreeMap<(String, String), Laid>;
/// Those of them that were laid while each piece had the first of its looks (up to v0.0.17).
type Plain = BTreeSet<(String, String)>;
/// The line under the name of a farm that is none of those. An older version leaves it out.
const LOOKS: &str = "looks";

fn file() -> Option<PathBuf> {
    let folder = PathBuf::from(std::env::var_os("APPDATA")?).join("anno-rda-extract");
    Some(folder.join("layouts.txt"))
}

/// A line "[game] building", and under it one for each piece: number, look, x, z and quarters of
/// a turn; a slanted one has half a quarter. A drawn field has a line of its own (`field::read`),
/// which an older version goes over.
fn parsed(text: &str) -> (Farms, Plain) {
    let (mut all, mut plain, mut whose) = (Farms::new(), Plain::new(), None);
    for line in text.lines().map(str::trim) {
        if let Some((game, cfg)) = line.strip_prefix('[').and_then(|own| own.split_once("] ")) {
            let own = (game.to_owned(), cfg.to_owned());
            plain.insert(own.clone());
            whose = Some(own);
            continue;
        }
        if let Some(whose) = whose.as_ref().filter(|_| line == LOOKS) {
            plain.remove(whose);
        }
        if let Some((whose, own)) = whose.as_ref().zip(field::read(line)) {
            all.entry(whose.clone()).or_default().drawn.push(own);
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let (Some(whose), [guid, look, x, z, turn]) = (&whose, &words[..]) else { continue };
        let number = |own: &str| own.parse::<f32>().ok().filter(|own| own.is_finite());
        let (Ok(guid), Ok(variation), Some(x), Some(z), Some(turn)) =
            (guid.parse(), look.parse(), number(x), number(z), number(turn))
        else {
            continue;
        };
        let turn = eighths(turn * FRAC_PI_2) as f32 * FRAC_PI_4;
        let own = Placed { guid, variation, place: [x, 0.0, z], turn };
        all.entry(whose.clone()).or_default().placed.push(own);
    }
    plain.retain(|own| all.contains_key(own));
    (all, plain)
}

fn written(all: &Farms, plain: &Plain) -> String {
    let mut text = String::new();
    for (whose, laid) in all {
        let (game, cfg) = whose;
        text += &format!("[{game}] {cfg}\n");
        if !plain.contains(whose) {
            text += &format!("{LOOKS}\n");
        }
        for own in &laid.placed {
            let ([x, _, z], turn) = (own.place, f64::from(eighths(own.turn)) / 2.0);
            text += &format!("{} {} {x} {z} {turn}\n", own.guid, own.variation);
        }
        laid.drawn.iter().for_each(|own| text += &field::written(own));
    }
    text
}

/// All that was laid. *why*: the file is there and could not be read; then it is not written anew,
/// or all that stands in it would be lost.
#[derive(Default)]
struct Kept {
    farms: Farms,
    plain: Plain,
    why: Option<String>,
}

/// Nothing where there is no file yet. Err: there is one, and it cannot be read.
fn read(file: Option<&Path>) -> Result<(Farms, Plain), String> {
    match file.map(fs::read_to_string) {
        Some(Ok(text)) => Ok(parsed(&text)),
        Some(Err(why)) if why.kind() != std::io::ErrorKind::NotFound => Err(why.to_string()),
        _ => Ok(Default::default()),
    }
}

/// Do that with all that was laid; read from the file once.
fn with_kept<T>(does: impl FnOnce(&mut Kept) -> T) -> T {
    static KNOWN: Mutex<Option<Kept>> = Mutex::new(None);
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    does(known.get_or_insert_with(|| match read(file().as_deref()) {
        Ok((farms, plain)) => Kept { farms, plain, why: None },
        Err(why) => {
            journal::tells(&format!("NOT READ: what was laid (layouts.txt): {why}"));
            Kept { why: Some(why), ..Kept::default() }
        }
    }))
}

fn whose(which: Which, cfg: &str) -> (String, String) {
    (is(which).into(), cfg.to_lowercase())
}

/// What the user laid for that building.
pub fn laid(which: Which, cfg: &str) -> Laid {
    with_kept(|own| own.farms.get(&whose(which, cfg)).cloned().unwrap_or_default())
}

/// A farm that was laid while every piece had its first look gets those that the game gives to a
/// row of pieces, each by its tile, as if it were laid today. It is turned as the user left it.
fn gives_looks(game: &Game, owner: &Owner, cfg: &str) {
    let whose = whose(game.which, cfg);
    with_kept(|own| {
        if !own.plain.contains(&whose) {
            return;
        }
        let Some(by) = FieldLooks::read(game) else { return };
        if let Some(laid) = own.farms.get_mut(&whose) {
            let many = varied(&by, owner, &mut laid.placed);
            journal::tells(&format!("{cfg}: {many} modules laid before have a look by their tile"));
        }
        own.plain.remove(&whose);
    });
}

/// How many of the *laid* got another look than the first. What goes by its
/// neighbours, or by a rule that is not known, stays as it is, and so does what has several looks of
/// which one was taken. What the game gives any look (`Kind::starts`) gets that of its tile: OURS, as
/// nobody knows any more which one it would have been.
fn varied(by: &FieldLooks, owner: &Owner, laid: &mut [Placed]) -> usize {
    let taken: BTreeSet<i64> =
        laid.iter().filter(|own| own.variation > 0).map(|own| own.guid).collect();
    let mut many = 0;
    for own in laid.iter_mut().filter(|own| !taken.contains(&own.guid)) {
        let Some(module) = owner.modules.iter().find(|one| one.guid == own.guid) else { continue };
        let [x, _, z] = own.place.map(|own| own.floor() as i32);
        let look = by.look(&module.built, (x, z), module.looks.len());
        let is_shipped = |own: &usize| module.files.contains(&module.looks[*own]);
        if let Some(look) = look.filter(is_shipped) {
            own.variation = look;
            many += usize::from(look > 0);
        }
    }
    many
}

fn keeps(which: Which, cfg: &str, laid: &Laid) {
    let whose = whose(which, cfg);
    with_kept(|own| {
        own.plain.remove(&whose);
        if laid.is_empty() {
            own.farms.remove(&whose);
        } else {
            own.farms.insert(whose, laid.clone());
        }
    });
}

/// The file is written beside the old one and then takes its place.
fn writes() -> Result<(), String> {
    file().map_or(Ok(()), |file| with_kept(|own| writes_to(&file, own)))
}

fn writes_to(file: &Path, own: &mut Kept) -> Result<(), String> {
    if own.why.is_some() {
        // Perhaps it can be read by now. What was laid meanwhile goes over what stood there.
        let (mut all, mut plain) = read(Some(file))
            .map_err(|why| format!("Not kept: layouts.txt is there but cannot be read: {why}"))?;
        plain.retain(|whose| !own.farms.contains_key(whose));
        plain.append(&mut own.plain);
        all.append(&mut own.farms);
        (own.farms, own.plain, own.why) = (all, plain, None);
    }
    let fresh = file.with_extension("tmp");
    let done = file.parent().map_or(Ok(()), fs::create_dir_all);
    let done = done.and_then(|()| fs::write(&fresh, written(&own.farms, &own.plain)));
    let done = done.and_then(|()| fs::rename(&fresh, file));
    done.map_err(|why| format!("What was laid cannot be kept: {why}"))
}

/// The building with what the user laid for it; alone where that is nothing.
pub fn opened(shelf: &Shelf, cfg: &str, picks: Picks) -> Result<Model, String> {
    let stands = laid_for(shelf, shelf.modules()?, cfg);
    if stands.len() < 2 { shelf.model(cfg, picks) } else { shelf.scene(&stands, picks) }
}

/// The building, and after it what the user laid.
pub fn laid_for(shelf: &Shelf, owners: &Owners, cfg: &str) -> Vec<Stand> {
    let owner = owners.of(cfg);
    if let Some(owner) = owner {
        gives_looks(&shelf.game, owner, cfg);
    }
    let laid = laid(shelf.which(), cfg);
    let mut all = stands(owner, cfg, &laid.placed);
    if let Some(owner) = owner.filter(|_| !laid.drawn.is_empty()) {
        let from = Ground::read(cfg, &shelf.game).map(|own| own.is_on_line);
        let stands = from.unwrap_or_default().map(|own| if own { 0.0 } else { 0.5 });
        let own = Layout {
            owner: owner.guid,
            stands: [stands[0], 0.0, stands[1]],
            drawn: laid.drawn,
            ..Layout::default()
        };
        let farm = Farm::of_drawn(&shelf.game, owners, &own, cfg);
        farm.lacks.iter().for_each(|own| journal::tells(&format!("NOT DRAWN: {own}")));
        all.extend(farm.stands.into_iter().skip(1)); // the first is the building
    }
    all
}

fn stands(owner: Option<&Owner>, cfg: &str, laid: &[Placed]) -> Vec<Stand> {
    let files: HashMap<i64, &Module> =
        owner.into_iter().flat_map(|own| &own.modules).map(|own| (own.guid, own)).collect();
    let mut all = vec![Stand { cfg: cfg.into(), ..Stand::default() }];
    for own in laid {
        // An update of the game can take one away.
        let file = files.get(&own.guid).and_then(|its| its.looks.get(own.variation));
        let Some(file) = file else {
            journal::tells(&format!("NOT DRAWN: the game has no module {} any more", own.guid));
            continue;
        };
        all.push(Stand {
            cfg: file.clone(),
            x: -f64::from(own.place[0]), // the picture is mirrored (`Stand::place`)
            z: own.place[2].into(),
            turn: f64::from(own.turn).to_degrees(),
            farm: 0,
        });
    }
    all
}

/// What the window knows of it.
#[derive(Default)]
pub struct Laying {
    site: RefCell<Option<Arc<Site>>>,
    laid: RefCell<Laid>,
    says: RefCell<String>,
    held: Cell<usize>,
    look: Cell<usize>,
}

impl Laying {
    pub fn is_on(&self) -> bool {
        self.site.borrow().is_some()
    }

    fn line(&self, site: &Site, at: usize) -> String {
        let own = &site.kinds[at];
        let (many, parts) = site.many(&self.laid.borrow(), own.group);
        let many = many + parts.div_ceil(4);
        match own.limit {
            Some(most) => format!("{} · {many} of {most}", own.name),
            None => format!("{} · {many}", own.name),
        }
    }

    /// Its row over the bar of the player; where that begins.
    pub fn lay(
        &self,
        parts: &mut Vec<Part>,
        (letters, theme): (&Letters, &Theme),
        (wide, bottom): (i32, i32),
    ) -> i32 {
        let site = self.site.borrow();
        let Some(site) = site.as_ref() else { return bottom };
        let top = bottom - letters.high - 9;
        let place = Rect { left: 0, top, right: wide, bottom };
        parts.push(Part::new(place, Shape::Fill(theme.bar), "", None));
        let edge = Rect { bottom: top + 1, ..place };
        parts.push(Part::new(edge, Shape::Fill(theme.line), "", None));
        let mut line = Row { parts, letters, left: 8, right: wide - 8, top: top + 5 };
        let does = |own| Some(Does::Plot(own));
        line.end(Shape::Button, "Done", does(Act::Done));
        line.end(Shape::Button, "Take all away", does(Act::Clears));
        let is_drawn = site.kinds.get(self.held.get()).is_some_and(|own| own.is_drawn);
        if !is_drawn {
            line.end(Shape::Button, "Turn (R)", does(Act::Turns));
        }
        if let Some(own) = site.kinds.get(self.held.get()).filter(|own| site.is_picked(own)) {
            let text = match own.looks.len() {
                1 => "Next piece (V)".into(), // the one after it in the list of the game
                many => format!("Look {} of {many} (V)", self.look.get() + 1),
            };
            line.end(Shape::Button, &text, does(Act::Looks(1)));
        }
        let text = self.line(site, self.held.get());
        let choice = letters.wide(&text, Font::Usual) + 40;
        line.put_wide(Shape::Choice, &text, does(Act::Kinds), choice);
        line.left += 8;
        let says = self.says.borrow();
        let harbour = "The game asks for its harbour too, which is not here";
        let (text, color) = match (says.as_str(), site.allowed.reach) {
            ("", Reach::SameHarbour) => (harbour, theme.soft),
            ("", _) => (if is_drawn { DRAWS } else { HOW }, theme.soft),
            (own, _) => (own, theme.text),
        };
        let room = line.right - line.left - 8;
        line.put_wide(Shape::Label(Font::Usual, color, Side::Left), text, None, room);
        top
    }
}

impl State {
    pub(super) fn does_plot(&self, own: Act) {
        let laying = &self.laying;
        match own {
            Act::Shown if !laying.is_on() => {
                self.ends_building();
                self.begins_plot();
            }
            Act::Shown | Act::Done => self.ends_plot(),
            Act::Kinds => {
                let site = laying.site.borrow().clone();
                let Some(site) = site else { return };
                let line = |(at, own): (usize, &Kind)| match own.why_not {
                    Some(why) => Line::new(own.name.as_str(), why, Does::NotNow),
                    None => {
                        let text = laying.line(&site, at);
                        Line::choice(text, laying.held.get() == at, Does::Plot(Act::Hold(at)))
                    }
                };
                let lines: Vec<_> = site.kinds.iter().enumerate().map(line).collect();
                self.asks(Does::Plot(Act::Kinds), &lines);
            }
            Act::Hold(own) => {
                self.retry_hand();
                laying.held.set(own);
                self.tells_plot(Plots::Modules(Order::Holds(own)));
                self.lay_out();
            }
            Act::Looks(by) => {
                self.retry_hand();
                self.tells_plot(Plots::Modules(Order::Looks(by)));
            }
            Act::Turns => self.tells_plot(Plots::Modules(Order::Turns)),
            Act::Clears => self.tells_plot(Plots::Modules(Order::Clears)),
        }
    }

    fn tells_plot(&self, own: Plots) {
        let _ = self.tell.send(Told::Plots(own)); // the picture is gone only when all closes
    }

    /// The rules are read in a thread; `hears_site` goes on.
    fn begins_plot(&self) {
        let own = self.object.borrow().clone().filter(|own| own.is_shown);
        let Some((own, shelf)) = own.and_then(|own| Some((own.clone(), self.shelf_of(own.which)?)))
        else {
            return;
        };
        self.say("Reading the rules of the game…".into());
        let reporter = self.reporter.clone();
        std::thread::spawn(move || {
            let read = Site::read(&shelf, &own.file).map(Arc::new);
            reporter.tell(News::Site(own.file, read));
        });
    }

    pub(super) fn hears_site(&self, file: &str, read: Result<Arc<Site>, String>) {
        let is_open = self.object.borrow().as_ref().is_some_and(|own| own.file == file);
        if !is_open {
            return;
        }
        let site = match read {
            Ok(own) => own,
            Err(why) => return self.say(format!("Nothing can be laid here: {why}")),
        };
        let Some(held) = site.kinds.iter().position(|own| own.why_not.is_none()) else {
            let why = site.kinds.first().and_then(|own| own.why_not).unwrap_or("it has none");
            return self.say(format!("None of its modules can be laid here: {why}"));
        };
        self.say(String::new());
        let laid = laid(site.which, &site.cfg);
        let plot = Plot::Modules(Box::new(Fields::new(site.clone(), laid.clone(), held)));
        self.laying.laid.replace(laid);
        self.laying.says.take();
        self.laying.held.set(held);
        self.laying.site.replace(Some(site));
        if With::of(&self.now.get().wishes) != With::Laid {
            self.does(Does::Sees(Sees::Laid(true)));
        }
        self.tells_plot(Plots::Shown(Some(Box::new(plot))));
        // Only in the picture: the user's own choice would lie across the grid of the game.
        let _ = self.tell.send(Told::Sees(Sees::Grid(None)));
        self.lay_out();
    }

    /// The tiles go; what was laid stays to be seen.
    pub(super) fn ends_plot(&self) {
        if self.laying.is_on() {
            self.pauses_plot(true);
            self.forget_hand();
            self.laying.site.take();
            self.tells_plot(Plots::Shown(None));
            self.shows_grid_again();
            self.lay_out();
        }
    }

    /// Another object is there: the picture has let go of the tiles itself.
    pub(super) fn leaves_plot(&self) {
        if self.laying.is_on() {
            self.pauses_plot(false);
            self.forget_hand();
            self.laying.site.take();
            self.shows_grid_again();
        }
    }

    fn shows_grid_again(&self) {
        let _ = self.tell.send(Told::Sees(Sees::Grid(self.now.get().wishes.grid)));
    }

    pub(super) fn hears_plot(&self, own: Shown) {
        let site = self.laying.site.borrow().clone();
        let Some(site) = site else { return };
        let is_new = *self.laying.laid.borrow() != own.laid;
        self.laying.says.replace(own.says);
        self.laying.held.set(own.held.0);
        self.laying.look.set(own.held.1);
        own.wants.into_iter().for_each(|own| self.reads_hand(own));
        if is_new {
            keeps(site.which, &site.cfg, &own.laid);
            self.laying.laid.replace(own.laid);
            rings(self.window.get(), PAUSE, PAUSE_MS);
        }
        self.lay_out();
    }

    /// The clicks paused, or it ends: write it down, and build the farm anew.
    pub(super) fn pauses_plot(&self, is_shown: bool) {
        // Not zero: that timer ran.
        if KillTimer(self.window.get(), PAUSE) == 0 {
            return;
        }
        if let Err(why) = writes() {
            self.say(why);
        }
        if is_shown && With::of(&self.now.get().wishes) == With::Laid {
            self.stands_anew();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_cannot_be_read_is_not_written_over() {
        let folder = std::env::temp_dir().join(format!("anno_layouts_{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("layouts.txt");
        assert_eq!(read(Some(&file)), Ok(Default::default())); // none yet
        let strange = [b"[Anno 1800] a.cfg\n1 0 2 3 1\n".as_slice(), &[0xFF, 0xFE]].concat();
        fs::write(&file, &strange).unwrap();
        let why = read(Some(&file)).unwrap_err();
        let one = |guid| Laid { placed: vec![Placed { guid, ..Placed::default() }], drawn: vec![] };
        let farms = Farms::from([(("Anno 1800".into(), "b.cfg".into()), one(7))]);
        let mut own = Kept { farms, why: Some(why), ..Kept::default() };
        assert!(writes_to(&file, &mut own).is_err());
        assert_eq!(fs::read(&file).unwrap(), strange);
        // It can be read again: what stood there and what was laid meanwhile are both kept.
        fs::write(&file, &strange[..strange.len() - 2]).unwrap();
        writes_to(&file, &mut own).unwrap();
        let (farms, plain) = read(Some(&file)).unwrap();
        assert_eq!((farms.len(), plain.len()), (2, 1)); // what stood there is an old one
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_file_gives_back_what_was_laid() {
        let turn = 5.0 * FRAC_PI_4;
        let own = |guid, x| Placed { guid, variation: 2, place: [x, 0.0, -4.0], turn };
        let mut all = Farms::new();
        let of = |placed, drawn| Laid { placed, drawn };
        let farm = of(vec![own(7, 1.5), own(8, -3.0)], Vec::new());
        all.insert(whose(Which::Anno1800, "Data/A farm.cfg"), farm);
        let tiles = [[-2, 3], [-1, 3], [-1, 4]].into_iter().flat_map(field::whole);
        let drawn = field::made(5, &tiles.collect(), [0.5, 0.0]).unwrap();
        all.insert(whose(Which::Anno117, "data/b.cfg"), of(vec![own(9, 0.0)], vec![drawn]));
        let old = Plain::from([whose(Which::Anno117, "data/b.cfg")]);
        for plain in [Plain::new(), old] {
            assert_eq!(parsed(&written(&all, &plain)), (all.clone(), plain));
        }
        assert_eq!(parsed("7 0 1 1 0\n[x] y\n7 0 a 1 0\nrubbish"), Default::default());
        // As v0.0.17 wrote it: no line says that its pieces have looks.
        assert_eq!(parsed("[x] y\n7 0 1 1 0\n").1, Plain::from([("x".into(), "y".into())]));
    }

    /// Five pieces of each kind that has several looks, laid in a row by an older version.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn a_farm_laid_before_gets_the_looks_of_its_tiles() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let by = FieldLooks::read(&game).unwrap();
            let owners = Owners::read(&game).unwrap();
            let (mut varies, mut stays) = (BTreeSet::new(), BTreeSet::new());
            for owner in &owners.all {
                for own in owner.modules.iter().filter(|own| own.looks.len() > 1) {
                    let one = |at: i32| Placed {
                        guid: own.guid,
                        place: [(4 * at) as f32, 0.0, 5.0],
                        ..Placed::default()
                    };
                    let mut laid: Vec<_> = (0..5).map(one).collect();
                    let many = varied(&by, owner, &mut laid);
                    let looks: BTreeSet<_> = laid.iter().map(|own| own.variation).collect();
                    let other = own.built.starts.is_some() || !own.built.influenced.is_empty();
                    let other = other || (game.which == Which::Anno117 && !own.built.by_player);
                    assert_eq!(other, many == 0, "{} {looks:?}", own.name);
                    assert_eq!(looks.len() > 1, !other, "{} {looks:?}", own.name);
                    if other { &mut stays } else { &mut varies }.insert(own.name.clone());
                    // What the user chose himself stays.
                    laid[0].variation = 1;
                    let before = laid.clone();
                    varied(&by, owner, &mut laid);
                    assert_eq!(laid, before);
                }
            }
            println!("OLD {:?}: {} vary, {stays:?} stay", game.which, varies.len());
            assert!(varies.len() > 5);
        }
    }

    /// What was laid has the looks of its tiles, or the one in the hand; and the looks go round.
    fn looks_as_in_the_game(site: &Arc<Site>, plot: &Fields, which: Which) {
        let kind = &site.kinds[plot.held];
        let looks: BTreeSet<_> = plot.laid.iter().map(|own| own.variation).collect();
        assert!(looks.iter().all(|own| kind.looks[*own]), "{}: not shipped", kind.name);
        let by = site.by_tile(kind);
        assert!(which == Which::Anno1800 || !site.is_picked(kind));
        // One alone is as it is held, and as the user turned it.
        let mut one = Fields::new(site.clone(), Laid::default(), plot.held);
        let first = plot.laid[0].place;
        one.turn = plot.turn;
        one.goes(Some([first[0].into(), first[2].into()]));
        let look = one.look;
        if one.lays() && kind.built.influenced.is_empty() {
            assert_eq!((one.laid[0].variation, eighths(one.laid[0].turn)), (look, one.turn));
        }
        let of = |at: (i32, i32)| by?.look(&kind.built, at, kind.looks.len());
        if of((0, 0)).is_some() {
            for own in &plot.laid {
                let [x, z] = [0, 1].map(|at| {
                    (f64::from(own.place[2 * at]) + site.allowed.stands[at]).floor() as i32
                });
                let look = of((x, z)).filter(|own| kind.looks[*own]).unwrap_or(plot.look);
                assert_eq!(own.variation, look, "{} on {x}, {z}", kind.name);
            }
            let is_mixed = looks.len() > 1 || plot.laid.len() < 8 || kind.looks.len() == 1;
            assert!(is_mixed, "{}: all look the same", kind.name);
        } else if kind.built.influenced.is_empty() {
            assert_eq!(looks, BTreeSet::from([plot.look]), "{}", kind.name);
        }
        let mut hand = Fields::new(site.clone(), Laid::default(), plot.held);
        (hand.look, hand.is_new) = (0, false);
        hand.takes_look(1);
        if !site.is_picked(kind) {
            assert_eq!((hand.held, hand.look, hand.is_new), (plot.held, 0, false));
            return;
        }
        // As many steps as all pieces of the list have looks lead back to the first.
        let mut seen = vec![(plot.held, 0)];
        while !seen.contains(&(hand.held, hand.look)) {
            seen.push((hand.held, hand.look));
            hand.takes_look(1);
        }
        println!("  LOOKS of {}: {looks:?} laid, by hand {seen:?}", kind.name);
        assert_eq!(seen[0], (hand.held, hand.look), "{}", kind.name);
        hand.takes_look(-1);
        println!("  one back: {:?}", (hand.held, hand.look));
        let is_next = kind.built.instead.len() > 1 && site.next_of(kind).is_some();
        assert_eq!(hand.held != plot.held, is_next, "{}", kind.name);
    }

    /// Pathways of a hacienda (25224) laid as a cross: the one in the middle becomes a crossing and
    /// the others ends, each turned by its side; the table says so in assets.xml. Then a pier of
    /// the docklands at the wharf, and one at its side.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn pieces_of_anno_1800_join_those_beside_them() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            if shelf.which() != Which::Anno1800 {
                continue;
            }
            let owners = shelf.modules().unwrap();
            let plot = |guid: i64| {
                let has = |own: &&Owner| own.modules.iter().any(|own| own.guid == guid);
                let owner = owners.all.iter().find(has).unwrap();
                let site = Site::read(&shelf, owner.files.first().unwrap()).unwrap();
                let held = site.kinds.iter().position(|own| own.guid == guid).unwrap();
                assert_eq!(site.kinds[held].why_not, None);
                Fields::new(Arc::new(site), Laid::default(), held)
            };
            let told = |own: &Fields| {
                let one = |own: &Placed| {
                    ([own.place[0], own.place[2]], own.variation, eighths(own.turn) / 2)
                };
                own.laid.iter().map(one).collect::<Vec<_>>()
            };
            // The first has to touch the house, so the cross is tried around it.
            let cross = [[0.0, 0.0], [-1.0, 0.0], [0.0, -1.0], [1.0, 0.0], [0.0, 1.0]];
            let laid = (0..41 * 41).find_map(|at| {
                let middle = [at % 41 - 20, at / 41 - 20].map(|own| f64::from(own) + 0.25);
                let (mut own, mut left) = (plot(25224), cross.to_vec());
                while !left.is_empty() {
                    let next = left.iter().position(|[a, b]| {
                        own.goes(Some([middle[0] + a, middle[1] + b]));
                        own.lays()
                    });
                    left.remove(next?);
                }
                Some((own, middle))
            });
            let (own, middle) = laid.expect("no room for a cross");
            let found = told(&own);
            println!("PATHWAY around {middle:?}: {found:?}");
            let look = |[a, b]: [f64; 2]| {
                let near = |own: &&([f32; 2], usize, i32)| {
                    let [x, z] = own.0.map(f64::from);
                    (x - middle[0] - a).abs() < 0.5 && (z - middle[1] - b).abs() < 0.5
                };
                found.iter().find(near).map(|own| (own.1, own.2)).unwrap()
            };
            let found = cross.map(look);
            assert_eq!(found, [(3, 0), (4, 2), (4, 3), (4, 0), (4, 1)]);

            // Pulled in one go, away from the house: an end, straight ones, an end.
            let first = [0, 2].map(|axis| f64::from(own.laid[0].place[axis]) + 0.25);
            let rows = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]].map(|[x, z]| {
                let mut own = plot(25224);
                own.is_laying = true;
                for at in 0..5 {
                    own.goes(Some([first[0] + x * f64::from(at), first[1] + z * f64::from(at)]));
                }
                told(&own).into_iter().map(|own| own.1).collect::<Vec<_>>()
            });
            println!("ROWS {rows:?}");
            let whole: Vec<_> = rows.iter().filter(|own| own.len() == 5).collect();
            assert!(!whole.is_empty() && whole.iter().all(|own| **own == [4, 0, 0, 0, 4]));

            let mut own = plot(601460);
            let kind = &own.site.kinds[own.held];
            println!("WHARF {:?} {:?}", own.site.ground.tiles.len(), kind.built);
            // One, then one at its side +X and one at its side -Z: the first becomes a corner.
            let [x, z] = [-14.75, -14.75];
            own.goes(Some([x, z]));
            assert!(own.lays(), "{:?}", own.piece);
            let [least, most] = own.site.ends(&own.laid[0]).unwrap();
            for to in [[x + most[0] - least[0], z], [x, z - (most[1] - least[1])]] {
                own.goes(Some(to));
                assert!(own.lays(), "{:?}", own.piece);
            }
            println!("PIERS {:?} NEAR {:?}", told(&own), own.site.near);
            let looks: Vec<_> = own.laid.iter().map(|own| own.variation).collect();
            assert_eq!(looks, [1, 0, 0]);
        }
    }

    /// A field pulled from beside the building over all its limit, one tile more, and all away.
    fn draws_as_in_the_game(site: &Arc<Site>) {
        assert!(site.which == Which::Anno117 && site.allowed.reach == Reach::Free, "{}", site.cfg);
        for (at, kind) in site.kinds.iter().enumerate() {
            assert!(kind.is_drawn || kind.why_not.is_some(), "{}: {} too", site.cfg, kind.name);
            if kind.why_not.is_some() {
                println!("  FIELD {}: {:?}", kind.name, kind.why_not);
                continue;
            }
            let mut plot = Fields::new(site.clone(), Laid::default(), at);
            let house: BTreeSet<_> = field::tiles(&site.house());
            let most = house.iter().map(|own| own[0]).max().unwrap();
            let row = house.iter().find(|own| own[0] == most).unwrap()[1];
            let stands = site.allowed.stands;
            let place =
                |x: i64, z: i64| Some([x as f64 + 0.5 - stands[0], z as f64 + 0.5 - stands[1]]);
            plot.goes(place(most, row));
            assert!(!plot.lays() && plot.pulled.why.is_some(), "{}", site.cfg);
            let Some(limit) = kind.limit.filter(|own| *own > 0).map(|own| own as usize) else {
                plot.goes(place(most + 1, row));
                assert!(matches!(plot.pulled.why, Some(Why::Unknown(_))) && !plot.lays());
                println!("  FIELD {}: its limit {:?} is not known", kind.name, kind.limit);
                continue;
            };
            plot.goes(place(most + 40, row));
            assert!(!plot.lays() && plot.pulled.why == Some(Why::Loose), "{}", site.cfg);
            let pulls = |plot: &mut Fields| {
                plot.goes(place(most + 1, row));
                plot.lays_on(true);
                plot.lays();
                plot.goes(place(most + 20, row + 20));
                plot.lays_on(false);
            };
            pulls(&mut plot);
            let tiles = |plot: &Fields| site.many(&plot.all(), kind.group).1 / 4;
            assert_eq!((tiles(&plot), plot.drawn.len()), (limit.min(400), 1), "{}", site.cfg);
            assert!(plot.adrift.is_empty() && plot.laid.is_empty());
            assert_eq!(site.taken(&plot.all()).len(), house.len() + limit.min(400));
            plot.goes(place(most, row - 1));
            plot.goes(place(most + 1, row));
            assert!(!plot.lays());
            let why = if limit <= 400 { Why::Full(limit as u32) } else { Why::Taken(Some(0)) };
            assert_eq!(plot.pulled.why, Some(why), "{}", site.cfg);
            println!("  FIELD {}: {} of {limit}, sides {:?}", kind.name, tiles(&plot), site.most);
            plot.takes();
            assert!(plot.all().is_empty());
        }
    }

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn each_game_lays_and_refuses_by_its_own_rules() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let owners = shelf.modules().unwrap();
            let (mut can, mut cannot) = (0, BTreeMap::<String, usize>::new());
            for owner in &owners.all {
                let Some(cfg) = owner.files.first() else { continue };
                let begun = std::time::Instant::now();
                let site = match Site::read(&shelf, cfg) {
                    Ok(own) => Arc::new(own),
                    Err(why) => {
                        *cannot.entry(why).or_default() += 1;
                        continue;
                    }
                };
                let took = begun.elapsed().as_secs_f64();
                if site.kinds.iter().any(|own| own.is_drawn) {
                    draws_as_in_the_game(&site);
                    can += 1;
                    continue;
                }
                for own in &site.kinds {
                    let looks = owner.modules.iter().find(|one| one.guid == own.guid);
                    let looks = looks.map_or(0, |own| own.looks.len());
                    let (name, limit) = (&own.name, own.limit);
                    let mut plot = Fields::new(site.clone(), Laid::default(), 0);
                    plot.held = site.kinds.iter().position(|one| one.guid == own.guid).unwrap();
                    plot.turns(0);
                    for at in 0..if own.why_not.is_none() { 1681 } else { 0 } {
                        let [x, z] = [at % 41 - 20, at / 41 - 20].map(|own| f64::from(own) + 0.25);
                        plot.goes(Some([x, z]));
                        plot.lays();
                    }
                    let laid = plot.laid.len();
                    let why = own.why_not.unwrap_or("can");
                    println!(
                        "  KIND {} {name}: {limit:?}, {looks} looks, {laid} laid, {why}",
                        own.guid
                    );
                }
                let Some(held) = site.kinds.iter().position(|own| own.why_not.is_none()) else {
                    let why = site.kinds.first().and_then(|own| own.why_not).unwrap_or("none");
                    *cannot.entry(why.into()).or_default() += 1;
                    continue;
                };
                can += 1;
                let mut plot = Fields::new(site.clone(), Laid::default(), held);
                // On the building itself nothing may stand; a thousand tiles away nothing at all.
                plot.goes(Some([0.1, 0.1]));
                if site.blocks {
                    assert_eq!(plot.piece.unwrap().why, Some(Why::Taken(None)), "{cfg}");
                }
                plot.goes(Some([1000.2, 0.3]));
                let why = plot.piece.unwrap().why;
                let is_known = match site.allowed.reach {
                    Reach::Tiles(_) => why == Some(Why::TooFar),
                    Reach::Free => matches!(why, Some(Why::Loose | Why::Unknown(_))),
                    Reach::SameHarbour => why.is_none(),
                };
                assert!(is_known, "{cfg}: {why:?}");
                // As many as go, in rows from one corner to the other; none lies on another.
                let far = 24;
                let clock = std::time::Instant::now();
                let goes = |plot: &mut Fields| {
                    for at in 0..(2 * far + 1) * (2 * far + 1) {
                        let [x, z] = [at % (2 * far + 1) - far, at / (2 * far + 1) - far];
                        plot.goes(Some([f64::from(x) + 0.25, f64::from(z) + 0.25]));
                        plot.lays();
                    }
                };
                plot.is_laying = true;
                goes(&mut plot);
                let each = clock.elapsed().as_secs_f64() * 1e3 / 2401.0;
                assert!(plot.loose.is_empty(), "{cfg}");
                let taken = site.taken(&plot.all()).len();
                let house = if site.blocks { site.ground.tiles.len() } else { 0 };
                let many: usize = plot.laid.iter().map(|own| site.tiles(own).len()).sum();
                let is_straight = plot.turn % 2 == 0;
                assert!(!is_straight || !site.kinds[held].blocks || taken == house + many, "{cfg}");
                // The other way, where the game has it.
                let mut other = Fields::new(site.clone(), Laid::default(), held);
                other.turns(1);
                goes(&mut other);
                println!("  turned by {}: {}", other.turn, other.laid.len());
                let is_other = other.turn % 2 != plot.turn % 2;
                assert_eq!(is_other, site.allowed.may_stand(site.kinds[held].piece()) == [true; 2]);
                let kind = &site.kinds[held];
                assert!(!plot.laid.is_empty(), "{cfg}: none can be laid");
                looks_as_in_the_game(&site, &plot, shelf.which());
                // What was laid just now is nothing to complain about, until one clicks again.
                let first = plot.laid[0].place;
                let mut own = Fields::new(site.clone(), Laid::default(), held);
                own.turn = plot.turn;
                own.goes(Some([first[0].into(), first[2].into()]));
                if own.lays() {
                    let is_quiet = own.news().unwrap().says.is_empty();
                    assert!(is_quiet || !own.loose.is_empty(), "{cfg}");
                    assert!(!own.lays() || !kind.blocks, "{cfg}: twice on one place");
                    assert!(own.fresh.is_none() || !kind.blocks, "{cfg}");
                }
                assert!(kind.limit.is_none_or(|most| plot.laid.len() <= most as usize));
                println!(
                    "{cfg}: {} {} of {:?}, {:?}, read in {took:.2} s, {each:.3} ms each",
                    kind.name,
                    plot.laid.len(),
                    kind.limit,
                    site.allowed.reach
                );
            }
            println!("{}: {can} can, not: {cannot:?}", is(shelf.which()));
        }
    }
}
