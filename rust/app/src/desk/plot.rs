//! The building plot: the user lays the modules of a building himself, on the tiles of the game,
//! and sees the farm whole. What is laid is kept in a file of its own beside the settings; nothing
//! goes into the game. Whether a piece may stand somewhere says `anno_files::plot`, by the files and
//! the numbers of each game. The tiles are the game's own build grid (`laid_grid`). OURS: the
//! frames of what is laid and of the piece at the mouse with their colours (which ones the games
//! give to a refused piece was not read), and in Anno 117 the line around what is near enough, for
//! the grid of that game is as large around every building.
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use anno_files::build_grid::Around;
use anno_files::field_looks_1800::{Built, FieldLooks};
use anno_files::footprints::{Ground, Rules};
use anno_files::game::Which;
use anno_files::layouts::Placed;
use anno_files::modules::{Module, Owner, Owners};
use anno_files::placement::{Placement, Reach};
use anno_files::plot::{Plot as Allowed, Why, eighths};
use anno_files::scene::Stand;

use super::bars::Line as Row;
use super::does::Does;
use super::farms::With;
use super::look::{Font, Letters, Theme};
use super::part::{Kind as Shape, Part, Side};
use super::popup::Line;
use super::{News, State, is};
use crate::dice::Dice;
use crate::ifo_lines::Colored;
use crate::laid_grid;
use crate::model::Model;
use crate::plays::Picks;
use crate::shelf::Shelf;
use crate::system::{KillTimer, Rect, SetTimer};
use crate::wishes::Sees;
use crate::{Told, journal};

pub const PAUSE: usize = 93; // the timer
const PAUSE_MS: u32 = 700; // clicking on: the farm is built once for all of it
const LIFT: f32 = 0.04; // metres over the ground, that the lines are seen on it
const ABOVE: f32 = 0.08; // those of the pieces are over those of the tiles
const HIGH: [f32; 3] = [ABOVE, 0.7, 1.4]; // a frame that has to be seen: over the corn
/// Our own colours: how far one may go, the building, what is laid, and the piece at the mouse.
const RIM: [f32; 3] = [0.45, 0.48, 0.52];
const HOUSE: [f32; 3] = [1.0, 0.85, 0.2];
const LAID: [f32; 3] = [0.35, 0.75, 1.0];
const MAY: [f32; 3] = [0.3, 1.0, 0.4];
const MAY_NOT: [f32; 3] = [1.0, 0.25, 0.2];

/// `BuildModeRandomRotation` of what may lie in any quarter.
const QUARTER: i32 = 90;

const HOW: &str = "Click lays · Shift+drag lays many · Right-click takes away · R turns";
const BORDER: &str = "the game draws its border: it has no tiles";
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
pub enum Plots {
    Shown(Option<Box<Plot>>),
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
    /// Anno 1800: how the game builds it.
    built: Built,
    /// All of a group count together.
    group: usize,
    limit: Option<u32>,
    /// Nothing else may stand where it does.
    blocks: bool,
    /// Why it cannot be laid here.
    why_not: Option<&'static str>,
}

/// A building with all that says how its modules may lie: read once, never on the window's thread.
pub struct Site {
    pub which: Which,
    pub cfg: String,
    ground: Ground,
    kinds: Vec<Kind>,
    allowed: Allowed,
    /// Which look a tile gives to a field. None in Anno 117, or NOT FOUND in the program.
    by_tile: Option<FieldLooks>,
    /// Whether nothing may stand on the building.
    blocks: bool,
}

fn text(why: Why) -> String {
    match why {
        Why::Taken(None) => "The building stands there".into(),
        Why::Taken(Some(_)) => "Something stands there".into(),
        Why::TooFar => "Too far from the building".into(),
        Why::Loose => "It has to touch the building, or a module that does".into(),
        Why::Full(most) => format!("The game allows {most}"),
        Why::NotOnThisGrid => "The game does not let it stand turned so".into(),
        Why::NoGround => "It names no ground of its own".into(),
        Why::Unknown(what) => format!("Not known whether the game allows it: {what}"),
    }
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
        let ground = Ground::read(cfg, game).ok_or("NOT FOUND: the ground that it takes")?;
        let (rules, placement) = (Rules::read(game)?, Placement::read(game)?);
        let allowed = Allowed::new(game, owner, cfg, &rules, &placement)?;
        let mut kinds = Vec::new();
        for (group, (limit, all)) in owner.by_limit().into_iter().enumerate() {
            for own in all {
                kinds.push(Kind::read(shelf, own, (group, limit), (&rules, &allowed)));
            }
        }
        Ok(Self {
            which: game.which,
            cfg: cfg.into(),
            ground,
            kinds,
            blocks: rules.of(owner.guid).is_none_or(|own| own.blocks),
            allowed,
            by_tile: FieldLooks::read(game),
        })
    }

    /// What of its looks and turns goes by the tile while many are laid in one go: only what the
    /// game lays by whole areas (`PlazaSize`, 0x140b2b715), and not what is longer than wide and
    /// turned to any quarter (0x140b2b815).
    fn by_tile(&self, own: &Kind) -> Option<&FieldLooks> {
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

    /// How many of that group are laid.
    fn many(&self, laid: &[Placed], group: usize) -> usize {
        let is = |own: &&Placed| self.kind(own.guid).is_some_and(|own| own.group == group);
        laid.iter().filter(is).count()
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
    fn taken(&self, laid: &[Placed]) -> BTreeSet<[i64; 2]> {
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
        taken.extend(quarters.into_iter().filter(|own| own.1 >= 4).map(|own| own.0));
        taken
    }

    /// The game's grid around the building, in the picture, whose x is *side* times that of the map.
    fn grid(&self, laid: &[Placed], side: f64, slanted: bool) -> laid_grid::Site {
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
    /// says (`BuildModeStartVariation`), else any one, also of what lets nobody pick (0x140b29e4d).
    /// OURS: the dice.
    fn starts(&self, which: Which, dice: &Dice) -> usize {
        let any = || dice.roll() as usize % self.looks.len().max(1);
        let own = match self.built.starts.filter(|own| *own < self.looks.len()) {
            Some(own) => own,
            None if which == Which::Anno1800 => any(),
            None => self.look, // the rule of Anno 117 is not built yet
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
        let why_not = if own.is_added {
            Some(ADDED)
        } else if own.folder.is_some() {
            Some(BORDER)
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
        Self { guid: own.guid, name, look, looks, built, group, limit, blocks, why_not }
    }
}

/// What the window is told.
#[derive(Clone, Debug)]
pub struct Shown {
    pub laid: Vec<Placed>,
    pub says: String,
    /// The piece in the hand, and its look.
    pub held: (usize, usize),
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

/// What is laid, and the piece at the mouse: lives with the picture.
pub struct Plot {
    site: Arc<Site>,
    laid: Vec<Placed>,
    /// Of those the game would not keep: they hang on nothing.
    loose: Vec<usize>,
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
    pub is_laying: bool,
    /// The first one that was laid in this go.
    row: Option<usize>,
    is_new: bool,
    /// The grid of the game has to be laid anew.
    is_grid_new: bool,
    said: String,
}

impl Plot {
    pub fn new(site: Arc<Site>, laid: Vec<Placed>, held: usize) -> Self {
        let dice = Dice::of("modules");
        let mut own = Self {
            look: site.kinds.get(held).map_or(0, |own| own.starts(site.which, &dice)),
            dice,
            site,
            laid,
            loose: Vec::new(),
            held,
            turn: 0,
            over: None,
            piece: None,
            fresh: None,
            is_laying: false,
            row: None,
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
        far(&self.site.ground.outlines) + 2.0 * kinds.fold(0.0, f64::max)
    }

    fn held(&self) -> Option<&Kind> {
        self.site.kinds.get(self.held)
    }

    /// Look again what the piece at the mouse is; whether that is another place than before.
    fn looks(&mut self, is_same_else: bool) -> bool {
        let site = &self.site;
        let own = self.held().zip(self.over);
        let own = own.and_then(|(kind, over)| Some((kind.guid, self.lies(kind, over)?)));
        if is_same_else && own.map(|own| own.1.place) == self.piece.map(|own| own.place) {
            return false;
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
        self.changed();
        true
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
        }
    }

    /// Take away what lies under the mouse.
    pub fn takes(&mut self) {
        let own = self.over.and_then(|own| self.site.allowed.at(&self.laid, own));
        if let Some(own) = own {
            self.laid.remove(own);
            self.fresh = None;
            self.changed();
        }
    }

    pub fn does(&mut self, own: Plots) {
        match own {
            Plots::Shown(_) => {}
            Plots::Holds(own) => {
                self.held = own;
                self.look = self.held().map_or(0, |own| own.starts(self.site.which, &self.dice));
                (self.fresh, self.is_new) = (None, true);
                self.turns(0);
            }
            Plots::Looks(by) => self.takes_look(by),
            Plots::Turns => self.turns(1),
            Plots::Clears => {
                if !self.laid.is_empty() {
                    self.laid.clear();
                    self.fresh = None;
                    self.changed();
                }
            }
        }
    }

    /// The scene is another one: it has no grid yet.
    pub fn stands_anew(&mut self) {
        self.is_grid_new = true;
    }

    /// The grid of the game, when it has to be laid anew.
    pub fn grid(&mut self, side: f64) -> Option<laid_grid::Site> {
        let is_new = std::mem::take(&mut self.is_grid_new);
        is_new.then(|| self.site.grid(&self.laid, side, self.turn % 2 != 0))
    }

    /// What the window has to know, if that is something else than before.
    pub fn news(&mut self) -> Option<Shown> {
        let says = match self.waiting().and_then(|own| own.why) {
            Some(why) => text(why),
            None if !self.loose.is_empty() => format!("Red: {LOOSE}"),
            None => String::new(),
        };
        let is_new = std::mem::take(&mut self.is_new) || says != self.said;
        self.said.clone_from(&says);
        let held = (self.held, self.look);
        is_new.then(|| Shown { laid: self.laid.clone(), says, held })
    }

    pub fn lines(&self, side: f64) -> Vec<Colored> {
        let site = &self.site;
        let mut frames = [Vec::new(), Vec::new()];
        for (at, own) in self.laid.iter().enumerate() {
            let place = [own.place[0].into(), own.place[2].into()];
            let border = site.allowed.border((own.guid, own.variation), place, eighths(own.turn));
            frames[usize::from(self.loose.contains(&at))].extend(outline(&border, side));
        }
        let [laid, loose] = frames;
        let house = outline(&site.ground.outlines, side);
        let mut all = vec![site.rim(side), (HOUSE, house), (LAID, laid), (MAY_NOT, raised(&loose))];
        if let Some((kind, own)) = self.held().zip(self.waiting()) {
            let (Piece { place, turn, why, .. }, piece) = (own, (kind.guid, own.look));
            let color = if why.is_none() { MAY } else { MAY_NOT };
            let flat = outline(&site.allowed.border(piece, place, turn), side);
            let mut lines = raised(&flat);
            // A cross in each tile: a thin line alone is hard to see on the ground.
            for corners in site.allowed.tiles(piece, place, turn) {
                let at = |own: usize| {
                    let (own, other) = (corners[own], corners[(own + 2) % 4]);
                    let [x, z] = [0, 1].map(|axis| 0.9 * own[axis] + 0.1 * other[axis]);
                    [(side * x) as f32, ABOVE, z as f32]
                };
                lines.extend([at(0), at(2), at(1), at(3)]);
            }
            all.push((color, lines));
        }
        all.retain(|own| !own.1.is_empty());
        all
    }
}

/// That border as a frame that stands out of the corn, with a post at each corner.
fn raised(flat: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let at = |high| flat.iter().map(move |&[x, _, z]| [x, high, z]);
    let mut lines: Vec<_> = HIGH.into_iter().flat_map(at).collect();
    for &[x, _, z] in flat.iter().step_by(2) {
        lines.extend([[x, HIGH[0], z], [x, HIGH[2], z]]);
    }
    lines
}

/// The sides of a border as lines over the ground.
fn outline(border: &[Vec<[f64; 2]>], side: f64) -> Vec<[f32; 3]> {
    let at = |own: &[f64; 2]| [(side * own[0]) as f32, ABOVE, own[1] as f32];
    let one = |own: &Vec<[f64; 2]>| {
        let next = own.iter().cycle().skip(1);
        own.iter().zip(next).flat_map(|(a, b)| [at(a), at(b)]).collect::<Vec<_>>()
    };
    border.iter().flat_map(one).collect()
}

/// What the user laid, by game and building.
type Farms = BTreeMap<(String, String), Vec<Placed>>;

fn file() -> Option<PathBuf> {
    let folder = PathBuf::from(std::env::var_os("APPDATA")?).join("anno-rda-extract");
    Some(folder.join("layouts.txt"))
}

/// A line "[game] building", and under it one for each piece: number, look, x, z and quarters of
/// a turn; a slanted one has half a quarter.
fn parsed(text: &str) -> Farms {
    let (mut all, mut whose) = (Farms::new(), None);
    for line in text.lines().map(str::trim) {
        if let Some((game, cfg)) = line.strip_prefix('[').and_then(|own| own.split_once("] ")) {
            whose = Some((game.to_owned(), cfg.to_owned()));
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
        all.entry(whose.clone()).or_default().push(own);
    }
    all
}

fn written(all: &Farms) -> String {
    let mut text = String::new();
    for ((game, cfg), laid) in all {
        text += &format!("[{game}] {cfg}\n");
        for own in laid {
            let ([x, _, z], turn) = (own.place, f64::from(eighths(own.turn)) / 2.0);
            text += &format!("{} {} {x} {z} {turn}\n", own.guid, own.variation);
        }
    }
    text
}

/// All that was laid. *why*: the file is there and could not be read; then it is not written anew,
/// or all that stands in it would be lost.
#[derive(Default)]
struct Kept {
    farms: Farms,
    why: Option<String>,
}

/// Nothing where there is no file yet. Err: there is one, and it cannot be read.
fn read(file: Option<&Path>) -> Result<Farms, String> {
    match file.map(fs::read_to_string) {
        Some(Ok(text)) => Ok(parsed(&text)),
        Some(Err(why)) if why.kind() != std::io::ErrorKind::NotFound => Err(why.to_string()),
        _ => Ok(Farms::new()),
    }
}

/// Do that with all that was laid; read from the file once.
fn with_kept<T>(does: impl FnOnce(&mut Kept) -> T) -> T {
    static KNOWN: Mutex<Option<Kept>> = Mutex::new(None);
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    does(known.get_or_insert_with(|| match read(file().as_deref()) {
        Ok(farms) => Kept { farms, why: None },
        Err(why) => {
            journal::tells(&format!("NOT READ: what was laid (layouts.txt): {why}"));
            Kept { why: Some(why), ..Kept::default() }
        }
    }))
}

fn with_farms<T>(does: impl FnOnce(&mut Farms) -> T) -> T {
    with_kept(|own| does(&mut own.farms))
}

fn whose(which: Which, cfg: &str) -> (String, String) {
    (is(which).into(), cfg.to_lowercase())
}

/// What the user laid for that building.
pub fn laid(which: Which, cfg: &str) -> Vec<Placed> {
    with_farms(|all| all.get(&whose(which, cfg)).cloned().unwrap_or_default())
}

fn keeps(which: Which, cfg: &str, laid: &[Placed]) {
    with_farms(|all| match laid {
        [] => drop(all.remove(&whose(which, cfg))),
        _ => drop(all.insert(whose(which, cfg), laid.to_vec())),
    });
}

/// The file is written beside the old one and then takes its place.
fn writes() -> Result<(), String> {
    file().map_or(Ok(()), |file| with_kept(|own| writes_to(&file, own)))
}

fn writes_to(file: &Path, own: &mut Kept) -> Result<(), String> {
    if own.why.is_some() {
        // Perhaps it can be read by now. What was laid meanwhile goes over what stood there.
        let mut all = read(Some(file))
            .map_err(|why| format!("Not kept: layouts.txt is there but cannot be read: {why}"))?;
        all.append(&mut own.farms);
        (own.farms, own.why) = (all, None);
    }
    let fresh = file.with_extension("tmp");
    let done = file.parent().map_or(Ok(()), fs::create_dir_all);
    let done = done.and_then(|()| fs::write(&fresh, written(&own.farms)));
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
    stands(owners.of(cfg), cfg, &laid(shelf.which(), cfg))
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
        });
    }
    all
}

/// What the window knows of it.
#[derive(Default)]
pub struct Laying {
    site: RefCell<Option<Arc<Site>>>,
    laid: RefCell<Vec<Placed>>,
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
        let many = site.many(&self.laid.borrow(), own.group);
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
        line.end(Shape::Button, "Turn (R)", does(Act::Turns));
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
            ("", _) => (HOW, theme.soft),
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
            Act::Shown if !laying.is_on() => self.begins_plot(),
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
                laying.held.set(own);
                self.tells_plot(Plots::Holds(own));
                self.lay_out();
            }
            Act::Looks(by) => self.tells_plot(Plots::Looks(by)),
            Act::Turns => self.tells_plot(Plots::Turns),
            Act::Clears => self.tells_plot(Plots::Clears),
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
        let plot = Plot::new(site.clone(), laid.clone(), held);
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
        if is_new {
            keeps(site.which, &site.cfg, &own.laid);
            self.laying.laid.replace(own.laid);
            unsafe { SetTimer(self.window.get(), PAUSE, PAUSE_MS, std::ptr::null()) };
        }
        self.lay_out();
    }

    /// The clicks paused, or it ends: write it down, and build the farm anew.
    pub(super) fn pauses_plot(&self, is_shown: bool) {
        // Not zero: that timer ran.
        if unsafe { KillTimer(self.window.get(), PAUSE) } == 0 {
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
        assert_eq!(read(Some(&file)), Ok(Farms::new())); // none yet
        let strange = [b"[Anno 1800] a.cfg\n1 0 2 3 1\n".as_slice(), &[0xFF, 0xFE]].concat();
        fs::write(&file, &strange).unwrap();
        let why = read(Some(&file)).unwrap_err();
        let one = |guid| vec![Placed { guid, variation: 0, place: [0.0; 3], turn: 0.0 }];
        let farms = Farms::from([(("Anno 1800".into(), "b.cfg".into()), one(7))]);
        let mut own = Kept { farms, why: Some(why) };
        assert!(writes_to(&file, &mut own).is_err());
        assert_eq!(fs::read(&file).unwrap(), strange);
        // It can be read again: what stood there and what was laid meanwhile are both kept.
        fs::write(&file, &strange[..strange.len() - 2]).unwrap();
        writes_to(&file, &mut own).unwrap();
        assert_eq!(read(Some(&file)).unwrap().len(), 2);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_file_gives_back_what_was_laid() {
        let turn = 5.0 * FRAC_PI_4;
        let own = |guid, x| Placed { guid, variation: 2, place: [x, 0.0, -4.0], turn };
        let mut all = Farms::new();
        all.insert(whose(Which::Anno1800, "Data/A farm.cfg"), vec![own(7, 1.5), own(8, -3.0)]);
        all.insert(whose(Which::Anno117, "data/b.cfg"), vec![own(9, 0.0)]);
        assert_eq!(parsed(&written(&all)), all);
        assert_eq!(parsed("7 0 1 1 0\n[x] y\n7 0 a 1 0\nrubbish"), Farms::new());
    }

    /// What was laid has the looks of its tiles, or the one in the hand; and the looks go round.
    fn looks_as_in_the_game(site: &Arc<Site>, plot: &Plot, which: Which) {
        let kind = &site.kinds[plot.held];
        let looks: BTreeSet<_> = plot.laid.iter().map(|own| own.variation).collect();
        assert!(looks.iter().all(|own| kind.looks[*own]), "{}: not shipped", kind.name);
        let by = site.by_tile(kind);
        assert!(which == Which::Anno1800 || (by.is_none() && !site.is_picked(kind)));
        // One alone is as it is held, and as the user turned it.
        let mut one = Plot::new(site.clone(), Vec::new(), plot.held);
        let first = plot.laid[0].place;
        one.turn = plot.turn;
        one.goes(Some([first[0].into(), first[2].into()]));
        if one.lays() {
            assert_eq!((one.laid[0].variation, eighths(one.laid[0].turn)), (one.look, one.turn));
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
        } else {
            assert_eq!(looks, BTreeSet::from([plot.look]), "{}", kind.name);
        }
        let mut hand = Plot::new(site.clone(), Vec::new(), plot.held);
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
                for own in &site.kinds {
                    let looks = owner.modules.iter().find(|one| one.guid == own.guid);
                    let looks = looks.map_or(0, |own| own.looks.len());
                    let (name, limit) = (&own.name, own.limit);
                    let mut plot = Plot::new(site.clone(), Vec::new(), 0);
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
                let mut plot = Plot::new(site.clone(), Vec::new(), held);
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
                let goes = |plot: &mut Plot| {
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
                let taken = site.taken(&plot.laid).len();
                let house = if site.blocks { site.ground.tiles.len() } else { 0 };
                let many: usize = plot.laid.iter().map(|own| site.tiles(own).len()).sum();
                let is_straight = plot.turn % 2 == 0;
                assert!(!is_straight || !site.kinds[held].blocks || taken == house + many, "{cfg}");
                // The other way, where the game has it.
                let mut other = Plot::new(site.clone(), Vec::new(), held);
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
                let mut own = Plot::new(site.clone(), Vec::new(), held);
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
