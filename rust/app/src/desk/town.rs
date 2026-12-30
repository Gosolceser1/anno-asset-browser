//! Building on one ground, as the picture holds it: a building of the build menu hangs on the mouse
//! over the tiles of the game, is turned, changes its look and is put down by what stands there.
//! What is read of the games: the tiles that a building takes and the turns that it may have
//! (`anno_files::plot`), and what the player may change of it (`field_looks::Built`).
//!
//! How it is turned when it goes into the hand, and after it was put down: `Starts`, `Town::begins`
//! and `Town::turns_by_tile`.
//!
//! That a building refuses another one on its tiles is PROVEN in both exes, read 2026-12-29: the
//! ground of the one in hand is laid over that of each building near it whose `BlocksBuilding` is
//! set, tile by tile. Anno 1800 0x140b1d410 (0x140b1d4c8 asks the flag, 0x140b1d8d3 the tiles),
//! Anno 117 0x14352ba40 (0x14352bbd8, 0x14352bdd6). Found again by the reader of the tag.
//! NOT asked: under a gate (`HasBuildableTilesBelowArch`) the games let only low buildings stand
//! (`ArchHeight`); here all may. The ground here is flat, dry and empty: which ground, water or
//! slot of the island the game wants is told in words (`Thing::needs`) and holds nobody back.
//! OURS: the frames and their colours until the blueprint of the game is drawn here, that a pulled
//! row lies edge to edge (job 171), Shift+V for the look before, that the last building stays, and
//! the dice.
use std::collections::{BTreeSet, HashMap};
use std::f32::consts::FRAC_PI_4;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anno_files::build_grid::Around;
use anno_files::field_looks::{Built, FieldLooks};
use anno_files::game::{Game, Which};
use anno_files::placement::Placement;
use anno_files::plot::{Piece, Quarter, Why, eighths};
use anno_files::program::Program;
use anno_files::scene::Stand;

use super::plot::{ABOVE, HOUSE, LAID, MAY, MAY_NOT, outline, raised, text};
use crate::dice::Dice;
use crate::ifo_lines::Colored;
use crate::laid_grid;

/// A building that can be held, with all its looks.
pub struct Thing {
    /// 0: a file by itself.
    pub guid: i64,
    pub name: String,
    /// Each with its file. None: that one is not shipped, or names no ground.
    pub looks: Vec<Option<(String, Arc<Piece>)>>,
    /// Where the game lets it stand, in words. "": not said.
    pub needs: String,
    pub built: Built,
    /// The look that the user took from the list.
    pub asked: Option<usize>,
}

/// What the window wants of it.
pub enum Order {
    Holds(Vec<Arc<Thing>>),
    Looks(i32),
    Turns(i32),
}

const LAST: &str = "The last building stays: Done, then Scene > Clear takes it away too";

impl Thing {
    fn first(&self) -> Option<usize> {
        self.looks.iter().position(Option::is_some)
    }

    /// The look that it begins with: that of the data (`BuildModeStartVariation`), else any
    /// (`plot::Kind::starts` names the places in the exes).
    fn starts(&self, which: Which, dice: &Dice) -> usize {
        if let Some(own) =
            self.asked.filter(|own| self.looks.get(*own).is_some_and(Option::is_some))
        {
            return own;
        }
        let first = self.first().unwrap_or(0);
        let own = match self.built.starts.filter(|own| *own < self.looks.len()) {
            Some(own) => own,
            None if which == Which::Anno1800 || self.built.by_player => {
                dice.roll() as usize % self.looks.len().max(1)
            }
            None => first,
        };
        if self.looks.get(own).is_some_and(Option::is_some) { own } else { first }
    }

    /// Whether the player picks the look himself: Anno 1800 `AllowChangeVariation` (0x140b2b089),
    /// Anno 117 `VariationControl` ByPlayer (0x1434fd749).
    pub fn is_picked(&self, which: Which) -> bool {
        match which {
            Which::Anno1800 => self.built.changes,
            Which::Anno117 => self.built.by_player,
        }
    }
}

/// Anno 1800, in 0x14f401d30, which is asked when a building goes into the hand (from 0x140b29d40)
/// whether its last direction is still known: the time at which that was kept, and the milliseconds
/// that are added to it (0x14f401dd7) before it is compared with now. Read on 2026-12-29.
const LASTS: (u64, &str) = (0x1_4F40_1DD0, "48 8b 41 20 48 8b 39 48 05 ?? ?? ?? ?? 48 39 c3 0f 8e");
const LASTS_AT: usize = 9;

/// What the programs say of the direction with which a building begins. None: NOT FOUND.
#[derive(Clone, Copy, Debug)]
pub struct Starts {
    /// Anno 1800: so long the last direction of a building is known.
    pub lasts: Option<Duration>,
    /// Anno 117: the numbers of a tile (0x143501b08 has the same one as the fields).
    pub by_tile: Option<FieldLooks>,
}

impl Starts {
    pub fn read(game: &Game) -> Self {
        let lasts = || {
            let code = Program::open(&game.exe()).ok()?.located(LASTS.0, LASTS.1)?.1;
            let own = code.get(LASTS_AT..LASTS_AT + 4)?.try_into().ok()?;
            Some(Duration::from_millis(u32::from_le_bytes(own).into()))
        };
        match game.which {
            Which::Anno1800 => Self { lasts: lasts(), by_tile: None },
            Which::Anno117 => Self { lasts: None, by_tile: FieldLooks::read(game) },
        }
    }
}

/// What stands on the ground.
#[derive(Clone)]
struct Standing {
    own: Stand,
    /// None: its file names no ground, so nothing is refused because of it.
    piece: Option<Arc<Piece>>,
}

/// Where the building in hand would stand.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Waits {
    /// On the map.
    place: [f64; 2],
    why: Option<Why>,
}

/// What the window is told.
#[derive(Clone, Debug)]
pub struct Shown {
    pub stands: Vec<Stand>,
    pub says: String,
    pub held: Option<Held>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub name: String,
    pub look: usize,
    pub looks: usize,
    /// The player may take another look.
    pub is_picked: bool,
    /// `Thing::needs`.
    pub needs: String,
}

pub struct Town {
    which: Which,
    placement: Placement,
    /// Where the middle of the picture lies on the map, so that the first building is on its tiles.
    off: [f64; 2],
    all: Vec<Standing>,
    /// The building in hand, and those that the game goes on to after its last look.
    things: Vec<Arc<Thing>>,
    held: usize,
    look: usize,
    /// In eighths.
    turn: i32,
    starts: Starts,
    /// The last direction, and when: Anno 1800 keeps one for each building, Anno 117 one for the
    /// area, which is the whole ground here (under 0).
    turned: HashMap<i64, (i32, Instant)>,
    dice: Dice,
    over: Option<[f64; 2]>,
    waits: Option<Waits>,
    /// Where one was put down just now: until the mouse goes on, nothing is said against it.
    fresh: Option<[f64; 2]>,
    pub is_laying: bool,
    is_new: bool,
    is_grid_new: bool,
    said: String,
    /// Said until the mouse goes on.
    note: Option<&'static str>,
}

/// The map has x the other way round than the picture (`Stand::place`).
fn on_map(own: &Stand, off: [f64; 2]) -> [f64; 2] {
    [off[0] - own.x, off[1] + own.z]
}

fn turn_of(own: &Stand) -> i32 {
    eighths(own.turn.to_radians() as f32)
}

impl Town {
    /// *all*: what stands there, each with what its file says of its ground.
    pub fn new(
        which: Which,
        (placement, starts): (Placement, Starts),
        all: Vec<(Stand, Option<Arc<Piece>>)>,
    ) -> Self {
        let all: Vec<_> = all.into_iter().map(|(own, piece)| Standing { own, piece }).collect();
        let first = all.iter().find_map(|own| {
            Some((on_map(&own.own, [0.0; 2]), own)).filter(|_| own.piece.is_some())
        });
        let off = first.and_then(|(at, own)| {
            let to = own.piece.as_ref()?.snaps(&placement, at, turn_of(&own.own))?;
            Some([0, 1].map(|axis| to[axis] - at[axis]))
        });
        Self {
            which,
            placement,
            off: off.unwrap_or_default(),
            all,
            things: Vec::new(),
            held: 0,
            look: 0,
            turn: 0,
            starts,
            turned: HashMap::new(),
            dice: Dice::of("modules"),
            over: None,
            waits: None,
            fresh: None,
            is_laying: false,
            is_new: true,
            is_grid_new: true,
            said: String::new(),
            note: None,
        }
    }

    /// How far from the middle it has to be seen: all that stands there, and once more the largest
    /// of it on every side.
    pub fn room(&self) -> f64 {
        let ends = |own: &Standing, place| {
            let border = own.piece.as_ref()?.border(place, turn_of(&own.own));
            border.iter().flatten().flatten().map(|own| own.abs()).reduce(f64::max)
        };
        let most = |place: fn(&Stand) -> [f64; 2]| {
            let all = self.all.iter().filter_map(|own| ends(own, place(&own.own)));
            all.fold(0.0, f64::max)
        };
        most(|own| on_map(own, [0.0; 2])) + 2.0 * most(|_| [0.0; 2])
    }

    pub fn does(&mut self, own: Order) {
        match own {
            Order::Holds(own) => self.holds(own),
            Order::Looks(by) => self.looks(by),
            Order::Turns(by) => {
                self.turns(by);
                // Anno 1800 keeps it at each turn (0x14f4e822a).
                if let Some(guid) = self.thing().map(|own| own.guid).filter(|_| self.is_1800()) {
                    self.turned.insert(guid, (self.turn, Instant::now()));
                }
            }
        }
    }

    fn is_1800(&self) -> bool {
        self.which == Which::Anno1800
    }

    /// The ground was read anew: what was in hand stays there, as it was turned.
    pub fn goes_on(&mut self, before: &Self) {
        if self.which == before.which {
            self.things.clone_from(&before.things);
            self.turned.clone_from(&before.turned);
            (self.held, self.look, self.turn) = (before.held, before.look, before.turn);
        }
    }

    fn thing(&self) -> Option<&Arc<Thing>> {
        self.things.get(self.held)
    }

    fn piece(&self) -> Option<&(String, Arc<Piece>)> {
        self.thing()?.looks.get(self.look)?.as_ref()
    }

    /// Take it in hand. *things*: it first, then what the game goes on to.
    fn holds(&mut self, things: Vec<Arc<Thing>>) {
        let is_same = things.len() == self.things.len()
            && things.iter().zip(&self.things).all(|(own, its)| Arc::ptr_eq(own, its));
        (self.fresh, self.is_new) = (None, true);
        if !is_same {
            (self.things, self.held) = (things, 0);
            self.look = self.thing().map_or(0, |own| own.starts(self.which, &self.dice));
            self.begins();
        }
        self.turns(0);
    }

    /// How it is turned when it goes into the hand; R is its `BuildModeRandomRotation`, r one of 0
    /// to 3 by chance.
    ///
    /// Anno 1800 (0x140b29d40, 0x140b2a087): without a last direction of this building r quarters;
    /// with one that is not older than `Starts::lasts`: that + r * 90 degrees * R / 90, to the
    /// nearest quarter.
    /// Anno 117 (0x1434fd070): without one of the area r quarters, else that + r quarters for an R
    /// of 90, + (r >> 1) halves for 180. Without one the game asks an object of the area first:
    /// which that is, is not known, and it is not asked here.
    fn begins(&mut self) {
        let Some((guid, turns)) = self.thing().map(|own| (own.guid, own.built.turns)) else {
            return;
        };
        let chance = (self.dice.roll() % 4) as i32;
        let key = if self.is_1800() { guid } else { 0 };
        let last = self.turned.get(&key).copied().filter(|(_, at)| {
            !self.is_1800() || self.starts.lasts.is_some_and(|own| at.elapsed() < own)
        });
        self.turn = match last {
            None => 2 * chance,
            Some((last, _)) if self.is_1800() => {
                let more = (f64::from(chance) * turns as f64 / 90.0 + 0.5).floor() as i32;
                (last + 2 * more).rem_euclid(8)
            }
            Some((last, _)) => {
                let more = match turns {
                    90 => chance,
                    180 => (chance >> 1) * 2,
                    _ => 0,
                };
                (last + 2 * more).rem_euclid(8)
            }
        };
        self.is_grid_new = true;
    }

    /// Anno 117, at the end of a click (0x143501afb to 0x143501b80): the next one is turned by the
    /// tile of the one that was built, if its `BuildModeRandomRotation` is not 0, and that is kept
    /// for the area. The formula: `FieldLooks::quarters`, which asks for more than is asked here.
    fn turns_by_tile(&mut self, [x, z]: [f64; 2]) {
        let turns = self.thing().map_or(0, |own| own.built.turns);
        let Some(rule) = self.starts.by_tile.filter(|_| turns != 0) else { return };
        let free = Built { turns, by_player: true, starts: None, ..Built::default() };
        let more = rule.quarters(&free, (x as i32, z as i32));
        let fresh = self.fresh;
        self.turn = (self.turn + 2 * i32::from(more)).rem_euclid(8);
        self.turns(0);
        self.fresh = fresh;
        self.turned.insert(0, (self.turn, Instant::now()));
    }

    /// Whether all on the way of the mouse is laid; a row keeps its direction to its end.
    pub fn lays_on(&mut self, is_on: bool) {
        if let Some(at) = self.fresh.filter(|_| self.is_laying && !is_on) {
            self.turns_by_tile(at);
        }
        self.is_laying = is_on;
    }

    /// By one step of the game: a quarter in Anno 1800 (0x14f4e8160), an eighth in Anno 117, and as
    /// many more as it takes until the game lets it stand so.
    fn turns(&mut self, by: i32) {
        let step = if self.which == Which::Anno1800 { 2 } else { 1 };
        let Some((_, piece)) = self.piece() else { return };
        let may = piece.may_stand();
        let way = if by < 0 { -step } else { step };
        let ways = (0..8).map(|own| (self.turn + step * by + way * own).rem_euclid(8));
        if let Some(turn) = ways.into_iter().find(|own| may[*own as usize % 2]) {
            self.is_grid_new |= (turn - self.turn) % 2 != 0;
            self.turn = turn;
        }
        self.fresh = None;
        self.asks(false);
    }

    /// The next look, or with -1 the one before. Anno 1800 (0x140b2b050) goes on to the next
    /// building of its list past the last look; Anno 117 (0x1434fd710) begins again. One that is not shipped
    /// is gone over: the game would show nothing.
    fn looks(&mut self, by: i32) {
        let Some(own) = self.thing().filter(|own| own.is_picked(self.which)) else { return };
        let many = own.looks.len() as u32;
        let to = (self.look as u32).wrapping_add_signed(by);
        if self.which == Which::Anno1800 && to >= many && self.things.len() > 1 {
            self.held = (self.held + 1) % self.things.len();
            self.look = self.thing().and_then(|own| own.first()).unwrap_or(0);
        } else {
            let start = self.look as i32;
            let ways = (1..=many as i32).map(|own| (start + by * own).rem_euclid(many as i32));
            let own = own.clone();
            if let Some(look) = ways.into_iter().find(|at| own.looks[*at as usize].is_some()) {
                self.look = look as usize;
            }
        }
        (self.fresh, self.is_new) = (None, true);
        self.turns(0);
    }

    /// The scene is another one: it has no grid yet.
    pub fn stands_anew(&mut self) {
        self.is_grid_new = true;
    }

    fn map(&self, own: &Standing) -> [f64; 2] {
        on_map(&own.own, self.off)
    }

    fn tiles_of(&self, own: &Standing) -> Vec<Quarter> {
        let piece = own.piece.as_ref().filter(|own| own.blocks());
        let takes = piece.map(|its| its.takes(&self.placement, self.map(own), turn_of(&own.own)));
        takes.and_then(Result::ok).unwrap_or_default()
    }

    fn refuses(&self, piece: &Piece, place: [f64; 2]) -> Option<Why> {
        if !piece.may_be(&self.placement, place, self.turn) {
            return Some(Why::NotOnThisGrid);
        }
        let takes: BTreeSet<Quarter> = match piece.takes(&self.placement, place, self.turn) {
            Ok(own) => own.into_iter().collect(),
            Err(why) => return Some(why),
        };
        let is_on = |own: &Standing| self.tiles_of(own).iter().any(|own| takes.contains(own));
        self.all.iter().position(is_on).map(|own| Why::Taken(Some(own)))
    }

    /// Look again where it would stand; whether that is another place than before.
    fn asks(&mut self, is_same_else: bool) -> bool {
        let place = self.piece().zip(self.over);
        let place = place.and_then(|(own, at)| own.1.snaps(&self.placement, at, self.turn));
        if is_same_else && place == self.waits.map(|own| own.place) {
            return false;
        }
        let why = |place| self.piece().and_then(|own| self.refuses(&own.1, place));
        self.waits = place.map(|place| Waits { place, why: why(place) });
        self.fresh = self.fresh.filter(|own| self.waits.is_some_and(|now| now.place == *own));
        true
    }

    /// The mouse is over that place of the map; whether the picture changes.
    pub fn goes(&mut self, to: Option<[f64; 2]>) -> bool {
        self.over = to.map(|own| [0, 1].map(|axis| own[axis] + self.off[axis]));
        self.note = None;
        let is_new = self.asks(true);
        self.is_laying && self.lays() || is_new
    }

    /// Put it down; whether that was done.
    pub fn lays(&mut self) -> bool {
        self.fresh = None; // a second click there says why not
        // What is not known does not hold the user back.
        let is_free = |own: &Waits| matches!(own.why, None | Some(Why::Unknown(_)));
        let own = self.piece().cloned().zip(self.waits.filter(is_free));
        let Some(((cfg, piece), Waits { place: [x, z], .. })) = own else { return false };
        let turn = f64::from(self.turn as f32 * FRAC_PI_4).to_degrees().round();
        self.all.push(Standing {
            own: Stand { cfg, x: self.off[0] - x, z: z - self.off[1], turn },
            piece: Some(piece),
        });
        self.fresh = Some([x, z]);
        if self.which == Which::Anno117 {
            // The next one has another look (0x143501ae6 asks 0x14f907c80 again after each).
            self.look = self.thing().map_or(0, |own| own.starts(self.which, &self.dice));
        }
        self.changed();
        if !self.is_laying {
            self.turns_by_tile([x, z]);
        }
        true
    }

    /// Take away what stands under the mouse.
    pub fn takes(&mut self) {
        let Some(at) = self.over else { return };
        let there = quarter(at);
        if let Some(own) = self.all.iter().rposition(|own| self.tiles_of(own).contains(&there)) {
            if self.all.len() == 1 {
                self.note = Some(LAST);
                return;
            }
            self.all.remove(own);
            self.fresh = None;
            self.changed();
        }
    }

    fn changed(&mut self) {
        (self.is_new, self.is_grid_new) = (true, true);
        self.asks(false);
    }

    fn waiting(&self) -> Option<Waits> {
        self.waits.filter(|_| self.fresh.is_none())
    }

    /// What the window has to know, if that is something else than before.
    pub fn news(&mut self) -> Option<Shown> {
        let why = || self.waiting().and_then(|own| own.why).map_or(String::new(), text);
        let says = self.note.map_or_else(why, String::from);
        let is_new = std::mem::take(&mut self.is_new) || says != self.said;
        self.said.clone_from(&says);
        let held = self.thing().map(|own| Held {
            name: own.name.clone(),
            look: self.look,
            looks: own.looks.len(),
            is_picked: own.is_picked(self.which) && (own.looks.len() > 1 || self.things.len() > 1),
            needs: own.needs.clone(),
        });
        let stands = || self.all.iter().map(|own| own.own.clone()).collect();
        is_new.then(|| Shown { stands: stands(), says, held })
    }

    /// The grid of the game around what is in hand, when it has to be laid anew. *side*: which way
    /// the x of the picture goes on the map.
    pub fn grid(&mut self, side: f64) -> Option<laid_grid::Site> {
        if !std::mem::take(&mut self.is_grid_new) {
            return None;
        }
        let whole = |own: Vec<Quarter>| {
            let all: BTreeSet<Quarter> = own.into_iter().collect();
            let is_whole = |tile: [i64; 2]| (0..4).all(|own| all.contains(&(tile, own)));
            all.iter().map(|own| own.0).filter(|own| is_whole(*own)).collect::<BTreeSet<_>>()
        };
        let taken = whole(self.all.iter().flat_map(|own| self.tiles_of(own)).collect());
        let ends = |axis: usize| {
            let least = taken.iter().map(|own| own[axis]).min().unwrap_or(-1);
            let most = taken.iter().map(|own| own[axis] + 1).max().unwrap_or(1);
            [least as f64, most as f64]
        };
        let ends = [ends(0), ends(1)];
        let column = |own: i64| if side < 0.0 { -own - 1 } else { own };
        Some(laid_grid::Site {
            middle: [
                side * ((ends[0][0] + ends[0][1]) / 2.0 - self.off[0]),
                (ends[1][0] + ends[1][1]) / 2.0 - self.off[1],
            ],
            size: ends.map(|own| own[1] - own[0]),
            start: [-side * self.off[0], -self.off[1]],
            around: Around::Building,
            taken: taken.iter().map(|&[x, z]| [column(x) as i32, z as i32]).collect(),
            slanted: self.turn % 2 != 0,
        })
    }

    /// The borders of all that stands there and of what is in hand, on ground so high.
    pub fn lines(&self, side: f64, level: f64) -> Vec<Colored> {
        let off = self.off;
        let border = |piece: &Piece, [x, z]: [f64; 2], turn| {
            outline(&piece.border([x - off[0], z - off[1]], turn), side)
        };
        let of = |own: &Standing| {
            let piece = own.piece.as_ref()?;
            Some(border(piece, self.map(own), turn_of(&own.own)))
        };
        let mut each = self.all.iter().filter_map(of);
        let first = each.next().unwrap_or_default();
        let mut all = vec![(HOUSE, first), (LAID, each.flatten().collect())];
        if let Some((own, waits)) = self.piece().zip(self.waiting()) {
            let is_free = matches!(waits.why, None | Some(Why::Unknown(_)));
            let mut lines = raised(&border(&own.1, waits.place, self.turn));
            // A cross in each tile: a thin line alone is hard to see on the ground.
            for corners in own.1.tiles(&self.placement, waits.place, self.turn) {
                let at = |own: usize| {
                    let (own, other) = (corners[own], corners[(own + 2) % 4]);
                    let [x, z] = [0, 1].map(|axis| 0.9 * own[axis] + 0.1 * other[axis]);
                    [(side * (x - off[0])) as f32, ABOVE, (z - off[1]) as f32]
                };
                lines.extend([at(0), at(2), at(1), at(3)]);
            }
            all.push((if is_free { MAY } else { MAY_NOT }, lines));
        }
        all.retain(|own| !own.1.is_empty());
        all.iter_mut().flat_map(|own| &mut own.1).for_each(|own| own[1] += level as f32);
        all
    }
}

/// The quarter of a tile in which a place of the map lies: 0 at +x, 1 at +z, 2 at -x, 3 at -z.
fn quarter([x, z]: [f64; 2]) -> Quarter {
    let tile = [x.floor(), z.floor()];
    let (x, z) = (x - tile[0] - 0.5, z - tile[1] - 0.5);
    let own = match (x.abs() > z.abs(), x > 0.0, z > 0.0) {
        (true, true, _) => 0,
        (true, false, _) => 2,
        (false, _, true) => 1,
        (false, _, false) => 3,
    };
    (tile.map(|own| own as i64), own)
}
