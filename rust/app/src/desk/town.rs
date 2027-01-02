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
//! A pulled row lies edge to edge as the games count it (`Town::steps`). OURS: that every building
//! can be pulled to one, and to one row only. Anno 1800 pulls only homes and what has a `PlazaSize`
//! (0x140b2b5c0), by areas; how wide an area Anno 117 allows (+0xd4 of its tool) was not read.
//! Copying and moving, read in both exes on 2026-12-30: the tool hands the direction and the look of
//! the building that was clicked to the build mode, which begins with them. Anno 1800 0x140281d40
//! (0x140282756 the look from +0x38 of the object, 0x14028275f the direction from +0x4c, 0x1402825f0
//! to 0x140282600 into the build mode). Anno 117 0x142fd5010 for one that is copied (0x142fd579f the
//! look from +0x90, 0x142fd578e the direction from +0xa8 as eighths, 0x142fd5d79) and 0x143518d60
//! for those that are moved (0x143519059, 0x143519087).
//! After a click a copied one goes on as any other; a moved one goes from its old place
//! (Anno 1800 0x140b483d9), the build mode ends and the tool waits for another building: the hand
//! is empty (Anno 1800 0x140b36e8c to 0x140b36ea9, Anno 117 0x14350bf38 to 0x14350bf4b).
//! Anno 1800 takes what is moved out of those that are in the way (0x140b1cacb to 0x140b1cb3e).
//! Anno 117 does so too when it is set down: the set of those that are moved goes into the question
//! (0x14351ba9f), and who gathers the buildings nearby leaves them out (0x143528d60 to 0x143528ead;
//! found by job 223, read again on 2026-12-30). NOT known: whether the colour in hand before the
//! click asks so there. NOT asked there: a building that names another one to be copied in its
//! place (0x142fd576c). Modules are not taken along by one; several at once, with their modules and
//! streets: `group`.
//! Right-click leaves a moved one where it was, as in Anno 1800 (0x140872800); OURS: Escape too, and
//! both in Anno 117.
//! What hangs on the mouse is the building itself (`picture/in_hand.rs`), as soon as it was read.
//! OURS too: the frames around what stands, and the one on the mouse until then; Shift+V
//! for the look before, that the last building stays, and the dice.
use std::collections::{BTreeSet, HashMap, HashSet};
use std::f32::consts::FRAC_PI_4;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anno_files::build_grid::Around;
use anno_files::field_looks::{Built, FieldLooks};
use anno_files::game::{Game, Which};
use anno_files::placement::Placement;
use anno_files::plot::{Piece, Quarter, Why, eighths};
use anno_files::program::Program;
use anno_files::scene::{self, Stand};
use anno_sound::happens::{What, Whose};

use super::acts::{self, Act, Cue};
use super::field::{self, Many, Rect};
use super::group::{self, Group, Member};
use super::homes::{self, Home, Near};
use super::in_hand::Carried;
use super::plot::{ABOVE, HOUSE, LAID, MAY, MAY_NOT, outline, raised, text};
use super::scenes::Floor;
use super::street_way::Tile;
use super::streets::{Hold, Laid, Streets};
use super::trees::{Trees, Woods};
use crate::dice::Dice;
use crate::ifo_lines::Colored;
use crate::laid_grid;

/// A building that can be held, with all its looks.
pub struct Thing {
    /// 0: a file by itself.
    pub guid: i64,
    /// Anno 1800 work grid of each look, in map tiles.
    pub work_radii: Vec<Option<f64>>,
    pub name: String,
    /// Each with its file. None: that one is not shipped, or names no ground.
    pub looks: Vec<Option<(String, Arc<Piece>)>>,
    /// Where the game lets it stand, in words. "": not said.
    pub needs: String,
    pub built: Built,
    /// The look that the user took from the list.
    pub asked: Option<usize>,
    /// A module: the buildings on the ground that it can belong to.
    pub homes: Vec<Arc<Home>>,
}

/// What the window wants of it.
pub enum Order {
    Holds(Vec<Arc<Thing>>),
    Looks(i32),
    Turns(i32),
    /// What stands under the mouse, to copy or to move it.
    Picks {
        moves: bool,
    },
    /// That one was read: it goes into the hand as it stands there.
    Brings {
        things: Vec<Arc<Thing>>,
        stand: Stand,
        moves: bool,
    },
    /// The picture has the pieces of these streets now.
    Drawn(Laid),
    /// That street goes into the hand (`streets`).
    Street(Hold),
    /// One of these trees goes into the hand (`trees`).
    Trees(Woods, usize),
    /// The one that is moved stays where it was; a street is put away.
    Drops,
}

const NONE_THERE: &str = "Nothing stands under the mouse";
const GONE: &str = "It does not stand there any more";
const NO_FRAMES: &str = "How large a frame may be was not found in the game's data";
const EMPTY: &str = "Nothing stands in the frame";
const ONLY_TREES: &str = "Trees are not copied or moved: right-click takes them away";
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
    /// For several at once.
    pub many: Option<Many>,
}

impl Starts {
    pub fn read(game: &Game) -> Self {
        let lasts = || {
            let code = Program::open(&game.exe()).ok()?.located(LASTS.0, LASTS.1)?.1;
            let own = code.get(LASTS_AT..LASTS_AT + 4)?.try_into().ok()?;
            Some(Duration::from_millis(u32::from_le_bytes(own).into()))
        };
        let many = field::many(game);
        match game.which {
            Which::Anno1800 => Self { lasts: lasts(), by_tile: None, many },
            Which::Anno117 => Self { lasts: None, by_tile: FieldLooks::read(game), many },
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

/// OURS: so many steps has a pulled row at most, or a pull to the horizon would take all memory.
const ROW: i32 = 60;

/// A row while it is pulled.
#[derive(Clone, Copy, Debug)]
struct Row {
    /// Where the mouse was pressed, and where the building in hand stood then.
    from: [f64; 2],
    place: [f64; 2],
    /// How many buildings stood there before.
    before: usize,
    /// How many go on from the first along each of its sides, with the way. None: not laid yet.
    steps: Option<[i32; 2]>,
}

/// While a frame is pulled: where the mouse was pressed, and the tiles.
#[derive(Clone, Copy, Debug)]
struct Pulled {
    from: [f64; 2],
    frame: Rect,
}

/// What the window is told.
#[derive(Clone, Debug)]
pub struct Shown {
    pub(super) which: Which,
    pub(super) generation: u32,
    pub stands: Vec<Stand>,
    /// The streets and the trees.
    pub floor: Floor,
    /// The last of them are a row that the user still pulls.
    pub is_pulled: bool,
    pub says: String,
    pub held: Option<Held>,
    /// The file whose model the picture needs, to show it in hand. None: it has it, or needs none.
    pub wants: Option<String>,
    /// To be read and brought: it is copied, or with true moved.
    pub picks: Option<(Stand, bool)>,
    /// The hand was emptied, and stays so.
    pub is_dropped: bool,
    /// Clicked with nothing in hand: the building there, or none.
    pub clicked: Option<Option<Stand>>,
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
    /// It stands somewhere until it is put down.
    pub is_moved: bool,
    pub is_street: bool,
    pub is_trees: bool,
    pub is_group: bool,
}

pub struct Town {
    which: Which,
    pub(super) generation: u32,
    placement: Placement,
    /// Where the middle of the picture lies on the map, so that the first building is on its tiles.
    off: [f64; 2],
    all: Vec<Standing>,
    /// Those that lie there, and the one in hand; then no building is.
    streets: Streets,
    trees: Trees,
    /// What was done and is to be heard.
    cues: Vec<Cue>,
    /// What the picture sets down next was moved.
    is_put_back: bool,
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
    /// Where the mouse was then.
    clicked: Option<[f64; 2]>,
    /// The mouse, in the picture, and the building that is drawn there.
    pub at: Option<[i32; 2]>,
    pub seen: Option<Stand>,
    pub is_laying: bool,
    row: Option<Row>,
    /// On the mouse in the picture; of a pulled row it is told all when that ends.
    pub carried: Carried,
    /// Where the one in hand stands until it is put down, when it is moved.
    moved: Option<Stand>,
    pulled: Option<Pulled>,
    /// What the last frame had in it: buildings, tiles of streets, trees.
    chosen: (Vec<Stand>, Vec<(Tile, i64)>, Vec<Tile>),
    /// Several in the hand.
    group: Option<Group>,
    /// For `Shown`.
    picks: Option<(Stand, bool)>,
    is_dropped: bool,
    /// For `Shown`.
    asks: Option<Option<Stand>>,
    pub(super) is_new: bool,
    is_grid_new: bool,
    last_work: Option<([f64; 2], f64)>,
    /// Those that the module in hand can belong to, and what stood there when they were looked up.
    near: (Vec<Stand>, Vec<Near>),
    /// What a click with a group in the hand was answered.
    asks_group: String,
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
    /// *all*: what stands there, each with what its file says of its ground. *laid*: the streets
    /// and trees.
    pub fn new(
        which: Which,
        (placement, starts): (Placement, Starts),
        all: Vec<(Stand, Option<Arc<Piece>>)>,
        (laid, trees, joins): &Floor,
    ) -> Self {
        let all: Vec<_> = all.into_iter().map(|(own, piece)| Standing { own, piece }).collect();
        let there: Vec<_> = all.iter().map(|own| (&own.own, own.piece.as_deref())).collect();
        let off = scene::offset(&there, &placement);
        Self {
            which,
            generation: 0,
            placement,
            off,
            all,
            streets: Streets::new(laid, off).with_joins(joins.as_ref(), off),
            trees: Trees::new(trees, off),
            cues: Vec::new(),
            is_put_back: false,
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
            clicked: None,
            at: None,
            seen: None,
            is_laying: false,
            row: None,
            carried: Carried::default(),
            moved: None,
            picks: None,
            is_dropped: false,
            asks: None,
            is_new: true,
            is_grid_new: true,
            last_work: None,
            pulled: None,
            near: Default::default(),
            chosen: Default::default(),
            group: None,
            asks_group: String::new(),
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
            Order::Looks(by) if self.trees.hold().is_some() => {
                self.trees.next(by);
                self.trees.looks(&self.blocked());
                self.is_new = true;
            }
            Order::Looks(by) => self.looks(by),
            Order::Picks { moves } => self.picks(moves),
            Order::Brings { things, stand, moves } => self.takes_up(things, stand, moves),
            Order::Street(own) => {
                self.forgets();
                self.drops();
                self.is_dropped = false;
                self.streets.holds(Some(own));
                self.goes_with_street();
            }
            Order::Trees(all, at) => {
                self.forgets();
                self.drops();
                self.is_dropped = false;
                self.trees.holds(Some((all, at)));
                self.goes_with_trees();
            }
            Order::Drawn(own) => {
                self.streets.are_drawn(&own, self.off);
                self.is_grid_new = true;
            }
            Order::Drops => self.gives_up(),
            Order::Turns(by) => {
                // By a quarter in Anno 1800 and an eighth in Anno 117, as one building.
                let step = if self.is_1800() { 2 * by } else { by };
                if let Some(own) = &mut self.group {
                    own.turns(step, &group::asks(self.placement));
                    self.is_new = true;
                    return;
                }
                self.turns(by);
                self.cues(Act::Turned);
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
            self.streets.goes_on(&before.streets);
            self.trees.goes_on(&before.trees);
            self.things.clone_from(&before.things);
            self.turned.clone_from(&before.turned);
            self.carried.goes_on(&before.carried);
            self.moved = before.moved.clone().filter(|own| self.place_of(own).is_some());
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
        self.forgets();
        let is_same = things.len() == self.things.len()
            && things.iter().zip(&self.things).all(|(own, its)| Arc::ptr_eq(own, its));
        (self.fresh, self.is_new) = (None, true);
        self.streets.holds(None);
        self.trees.holds(None);
        if !is_same {
            (self.things, self.held, self.moved) = (things, 0, None);
            self.look = self.thing().map_or(0, |own| own.starts(self.which, &self.dice));
            self.begins();
        }
        self.turns(0);
    }

    fn place_of(&self, stand: &Stand) -> Option<usize> {
        self.all.iter().position(|own| own.own == *stand)
    }

    /// What the mouse is over.
    fn under(&self) -> Option<usize> {
        if let Some(own) = self.seen.as_ref().and_then(|own| self.place_of(own)) {
            return Some(own);
        }
        let there = quarter(self.over?);
        self.all.iter().rposition(|own| self.tiles_of(own).contains(&there))
    }

    #[cfg(test)]
    pub fn all_stands(&self) -> Vec<Stand> {
        self.all.iter().map(|own| own.own.clone()).collect()
    }

    pub fn is_empty_hand(&self) -> bool {
        let has_ground = self.streets.hand.is_some() || self.trees.hold().is_some();
        self.things.is_empty() && !has_ground && self.group.is_none()
    }

    /// Nothing is chosen by a frame, and no group is in the hand.
    fn forgets(&mut self) {
        (self.pulled, self.group) = (None, None);
        self.chosen = Default::default();
    }

    fn has_chosen(&self) -> bool {
        let (stands, streets, trees) = &self.chosen;
        !stands.is_empty() || !streets.is_empty() || !trees.is_empty()
    }

    /// The frame goes to where the mouse is; whether that is another one.
    fn frames(&mut self) -> bool {
        let known = self.pulled.zip(self.over).zip(self.starts.many);
        let Some(((own, over), many)) = known else { return false };
        let frame = group::frame(self.which, own.from, over, many.most);
        if frame == own.frame && self.has_chosen() {
            return false;
        }
        self.pulled = Some(Pulled { frame, ..own });
        let is_in =
            |own: &&Standing| self.tiles_of(own).iter().any(|own| group::is_in(&frame, own.0));
        let all = self.all.iter().filter(is_in).map(|own| own.own.clone()).collect();
        self.chosen = (all, self.streets.within(&frame), self.trees.within(&frame));
        true
    }

    /// What stands there besides those that are in the hand to be moved.
    fn beside_group(&self, moves: bool, its: &[Stand]) -> HashSet<Quarter> {
        let all = self.all.iter().filter(|own| !moves || !its.contains(&own.own));
        all.flat_map(|own| self.tiles_of(own)).collect()
    }

    /// What the frame had in it goes into the hand.
    fn takes_group(&mut self, moves: bool) {
        let (stands, streets, _) = std::mem::take(&mut self.chosen);
        let taken = self.beside_group(moves, &stands);
        let members = self.all.iter().filter(|own| stands.contains(&own.own)).map(|own| Member {
            own: own.own.clone(),
            piece: own.piece.clone(),
            place: self.map(own),
            turn: turn_of(&own.own).rem_euclid(8),
        });
        let mut group = Group::new(members.collect(), streets, moves, taken);
        group.goes(self.over, &group::asks(self.placement));
        self.group = Some(group);
        (self.note, self.is_new) = (None, true);
        self.cues(if moves { Act::MoveBegun } else { Act::Copied });
    }

    /// The group is put down where the mouse is; whether that was done.
    fn lays_group(&mut self) -> bool {
        let (which, many) = (self.which, self.starts.many);
        let Some((mut own, many)) = self.group.take().zip(many) else { return false };
        self.is_new = true;
        if own.is_fresh {
            own.is_fresh = false; // a second click there says why not
            own.stands_beside(self.beside_group(false, &[]));
            own.turns(0, &group::asks(self.placement));
        }
        let has_room = own.tiles.iter().any(Option::is_some);
        if own.moves && has_room && own.refused() == self.all.len() {
            // Only its streets have room: all buildings would be torn down.
            (self.asks_group, self.group) = (LAST.into(), Some(own));
            return false;
        }
        if let Err(why) = own.clicks(which, many) {
            (self.asks_group, self.group) = (why, Some(own));
            return false;
        }
        self.asks_group.clear();
        let last = self.all.iter().map(|own| own.own.farm).max().unwrap_or(0);
        let mut farms: Vec<u32> = Vec::new();
        let mut downs = Vec::new();
        // By their places in the list, looked up before anything goes: with a building that goes
        // its modules get another farm, and would not be found again.
        let mut gone = Vec::new();
        for (its, lies) in own.all.iter().zip(&own.lies) {
            let turn = f64::from(lies.turn as f32 * FRAC_PI_4).to_degrees().round();
            let [x, z] = lies.place;
            let mut stand =
                Stand { x: self.off[0] - x, z: z - self.off[1], turn, ..its.own.clone() };
            let before = self.all.iter().position(|own| own.own == its.own);
            if own.moves {
                match before.filter(|_| lies.may()) {
                    Some(at) => {
                        downs.push(stand.clone());
                        self.all[at].own = stand;
                    }
                    None => gone.extend(before),
                }
                continue;
            }
            // Copied with its building a module belongs to that copy, else to none.
            if stand.farm > 0 {
                let mut earlier = self.all[..before.unwrap_or(0)].iter();
                let is_house = earlier.all(|own| own.own.farm != stand.farm);
                if is_house && lies.may() {
                    farms.push(stand.farm);
                }
                let at = farms.iter().position(|own| *own == stand.farm);
                stand.farm = at.map_or(0, |at| last + 1 + at as u32);
            }
            if lies.may() {
                downs.push(stand.clone());
                self.all.push(Standing { own: stand, piece: its.piece.clone() });
            }
        }
        // A module that has room moves also when its building is torn down: Anno 1800 destroys
        // the list of those without room one by one (0x140b48061, by 0x140c16b80 with the flags
        // 0x37ff0; it would go through the modules of each only with bit 15, 0x140c16b92).
        gone.sort_unstable();
        gone.into_iter().rev().for_each(|at| self.goes_from(at));
        self.is_put_back = own.moves;
        self.carried.puts(downs); // the picture sets each down, with its weight and its sound
        self.streets.group(&own.streets, &own.tiles, own.moves);
        self.is_grid_new = true;
        if own.moves {
            self.is_dropped = true; // the hand is empty, as after one (`lays`)
        } else {
            own.is_fresh = true;
            self.group = Some(own);
        }
        true
    }

    /// That one is gone. The modules of a building that goes are objects of their own then.
    fn goes_from(&mut self, at: usize) {
        let gone = self.all.remove(at).own;
        if gone.farm > 0 && self.all[..at].iter().all(|own| own.own.farm != gone.farm) {
            let its = self.all.iter_mut().filter(|own| own.own.farm == gone.farm);
            its.for_each(|own| own.own.farm = 0);
        }
    }

    /// All that the frame had in it is taken away; the last building stays.
    fn takes_chosen(&mut self) -> Vec<Stand> {
        let (mut stands, streets, trees) = std::mem::take(&mut self.chosen);
        self.trees.cuts(&trees);
        if !stands.is_empty() && stands.len() == self.all.len() {
            stands.remove(0);
            self.note = Some(LAST);
        }
        for own in &stands {
            self.carried.takes_back(own);
            self.place_of(own).into_iter().for_each(|at| self.goes_from(at));
        }
        self.streets.leaves(streets.iter().map(|own| &own.0));
        self.changed();
        stands
    }

    fn picks(&mut self, moves: bool) {
        if self.moved.is_some() || self.group.as_ref().is_some_and(|own| own.moves) {
            return self.gives_up();
        }
        if self.is_empty_hand() && self.has_chosen() {
            if self.chosen.0.is_empty() && self.chosen.1.is_empty() {
                (self.note, self.is_new) = (Some(ONLY_TREES), true);
                return;
            }
            return self.takes_group(moves);
        }
        self.picks = self.under().map(|own| (self.all[own].own.clone(), moves));
        self.note = self.picks.is_none().then_some(NONE_THERE);
        self.is_new = true;
    }

    fn takes_up(&mut self, things: Vec<Arc<Thing>>, stand: Stand, moves: bool) {
        if moves && self.place_of(&stand).is_none() {
            self.drops();
            self.note = Some(GONE);
            return;
        }
        self.forgets();
        let is_it =
            |own: &Option<(String, Arc<Piece>)>| own.as_ref().is_some_and(|own| own.0 == stand.cfg);
        let look = things.first().and_then(|own| own.looks.iter().position(is_it));
        (self.things, self.held, self.look) = (things, 0, look.unwrap_or(0));
        self.streets.holds(None);
        self.trees.holds(None);
        self.turn = turn_of(&stand).rem_euclid(8);
        self.moved = moves.then_some(stand);
        self.fresh = None;
        self.changed();
        self.cues(if moves { Act::MoveBegun } else { Act::Copied });
    }

    /// What is in the hand is heard doing that, where the mouse is.
    fn cues(&mut self, act: Act) {
        let street = self.streets.hand.as_ref().map(|own| Whose::Asset(own.kind.guid));
        let street = street.or(self.trees.hold().map(|own| Whose::Asset(own.guid)));
        let house = self.piece().map(|own| Whose::File(own.0.replace('\\', "/")));
        let first = self.group.as_ref().and_then(|own| own.all.first());
        let first = first.map(|own| Whose::File(own.own.cfg.replace('\\', "/")));
        let Some((whose, over)) = street.or(house).or(first).zip(self.over) else { return };
        let place = [self.off[0] - over[0], over[1] - self.off[1]];
        self.cues.push(Cue { act, which: self.which, whose, place });
    }

    /// What is heard of the buildings that the picture sets down now.
    pub fn set_down(&mut self) -> What {
        acts::set_down(self.which, std::mem::take(&mut self.is_put_back))
    }

    /// What was done since the last call.
    pub fn heard(&mut self) -> Vec<Cue> {
        std::mem::take(&mut self.cues)
    }

    /// The user puts away what is in the hand.
    fn gives_up(&mut self) {
        if self.moved.is_some() || self.group.as_ref().is_some_and(|own| own.moves) {
            self.cues(Act::GivenBack);
        }
        self.cues(Act::Left);
        self.drops();
    }

    /// The hand is empty.
    fn drops(&mut self) {
        self.things.clear();
        self.forgets();
        self.streets.holds(None);
        self.trees.holds(None);
        (self.held, self.look, self.moved, self.is_dropped) = (0, 0, None, true);
        self.fresh = None;
        self.changed();
    }

    /// What can be in the way: all but the one that is moved.
    fn others(&self) -> impl Iterator<Item = &Standing> {
        self.all.iter().filter(|own| self.moved.as_ref() != Some(&own.own))
    }

    /// The tiles of the buildings: no street goes over them.
    fn taken(&self) -> HashSet<Tile> {
        let all = self.all.iter().flat_map(|own| self.tiles_of(own));
        all.map(|own| own.0.map(|own| own as i32)).collect()
    }

    /// The tiles of the buildings and the streets: no tree stands there.
    fn blocked(&self) -> HashSet<Tile> {
        self.taken().into_iter().chain(self.streets.there()).collect()
    }

    fn goes_with_trees(&mut self) -> bool {
        let blocked = self.blocked();
        self.trees.goes(self.over, &blocked)
    }

    /// The street in hand goes to where the mouse is; whether the picture changes.
    fn goes_with_street(&mut self) -> bool {
        let taken = self.taken();
        self.streets.goes(self.over, &taken)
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

    /// What a click leaves in hand for the next one: another look and another direction by chance.
    /// Anno 1800, 0x140b2caa9 to 0x140b2cc14: a look when the data says none to begin with, and
    /// turn + r * 90 degrees * R / 90 to the nearest quarter, r (0 to 3) from the numbers of the
    /// place of the mouse, which is chance; that direction is kept for the building.
    fn begins_next(&mut self, at: [f64; 2]) {
        if !self.is_1800() {
            return self.turns_by_tile(at);
        }
        let Some((guid, turns, is_any)) =
            self.thing().map(|own| (own.guid, own.built.turns, own.built.starts.is_none()))
        else {
            return;
        };
        let fresh = self.fresh;
        if is_any {
            let look =
                self.dice.roll() as usize % self.thing().map_or(1, |own| own.looks.len().max(1));
            let is_shipped = |own: &Arc<Thing>| own.looks.get(look).is_some_and(Option::is_some);
            if self.thing().is_some_and(is_shipped) {
                (self.look, self.is_new) = (look, true);
            }
        }
        if turns != 0 {
            let chance = (self.dice.roll() % 4) as i32;
            let more = (f64::from(chance) * turns as f64 / 90.0 + 0.5).floor() as i32;
            self.turn = (self.turn + 2 * more).rem_euclid(8);
            self.turned.insert(guid, (self.turn, Instant::now()));
        }
        self.turns(0);
        self.fresh = fresh;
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
        self.is_laying = is_on;
        if !is_on && self.pulled.take().is_some() {
            self.note = (!self.has_chosen()).then_some(EMPTY);
            self.is_new = true;
            return;
        }
        if self.streets.hand.is_some() {
            let taken = self.taken();
            if !is_on && self.streets.lets_go(&taken) {
                self.is_new = true;
                self.cues(Act::Laid);
            }
            return;
        }
        if self.trees.hold().is_some() {
            let act = if is_on { None } else { self.trees.lets_go(&self.blocked()) };
            self.is_new |= act.is_some();
            act.into_iter().for_each(|own| self.cues(own));
            return;
        }
        let was = self.row.take().filter(|own| self.all.len() > own.before);
        if let Some(row) = was.filter(|_| !is_on) {
            self.carried.puts(self.all[row.before..].iter().map(|own| own.own.clone()));
            self.is_new = true; // `is_pulled` ends
            (self.fresh, self.clicked) = (self.waits.map(|own| own.place), self.over);
            self.begins_next(row.place);
        }
    }

    /// How many go on from the first when the mouse was pulled by *way*, and its sides as they lie
    /// on the map. With b = one of the two sides (its direction by its length) and d = the way of
    /// the mouse: the whole part of (b * d) / |b|^2, for each side (Anno 117 0x14f9314a0,
    /// protected part; Anno 1800 0x140b2d5e7 the same along x and z). L is how many rows the
    /// building allows: with s0 > s1 it is n1 = min(s1, L - 1) and
    /// n0 = min(s0, max(30 L, 100) / (n1 + 1)), else the other way round. Here L = 1, and
    /// `ROW` for the last number.
    fn steps(&self, piece: &Piece, place: [f64; 2], way: [f64; 2]) -> ([i32; 2], [[f64; 2]; 2]) {
        let turn = f64::from((self.turn % 2) as f32 * FRAC_PI_4);
        let (sin, cos) = if self.turn % 2 == 0 { (0.0, 1.0) } else { turn.sin_cos() };
        let tiles = piece.tiles(&self.placement, place, self.turn);
        let sides = [[cos, sin], [-sin, cos]].map(|[a, b]| {
            let along = tiles.iter().flatten().map(|[x, z]| a * x + b * z);
            let least = along.clone().reduce(f64::min).unwrap_or(0.0);
            let long = along.reduce(f64::max).unwrap_or(0.0) - least;
            [a * long, b * long]
        });
        let steps = sides.map(|[a, b]| {
            let long = a * a + b * b;
            // A hair more: a pull of exactly one side is one step, also slantwise.
            let own = if long > 0.0 { (a * way[0] + b * way[1]) / long } else { 0.0 };
            (own + own.signum() * 1e-9).trunc() as i32
        });
        let by = |own: i32| own.clamp(-ROW, ROW);
        let own =
            if steps[0].abs() > steps[1].abs() { [by(steps[0]), 0] } else { [0, by(steps[1])] };
        (own, sides)
    }

    /// The row from where the mouse was pressed to where it is; whether that is another one. What
    /// something stands in the way of is left out. In Anno 117 each has the look and the turn of
    /// its tile, if there are several (0x1435031a1).
    fn pulls(&mut self) -> bool {
        let known = self.row.zip(self.over).zip(self.piece().cloned());
        let Some(((row, over), (_, piece))) = known else { return false };
        let way = [0, 1].map(|axis| over[axis] - row.from[axis]);
        let (steps, sides) = self.steps(&piece, row.place, way);
        if row.steps == Some(steps) {
            return false;
        }
        self.row = Some(Row { steps: Some(steps), ..row });
        self.all.truncate(row.before);
        let (many, way) =
            (steps[0].abs() + steps[1].abs(), steps.map(|own| f64::from(own.signum())));
        let held = (self.look, self.turn);
        let thing = self.thing().cloned();
        for at in 0..=many {
            let place = [0, 1].map(|axis| {
                let by = way[0] * sides[0][axis] + way[1] * sides[1][axis];
                row.place[axis] + f64::from(at) * by
            });
            // Each on the grid like the first. Slantwise the middle of one whose ground is not even
            // around it lies between the quarters of a tile; straight it cannot.
            let place = match held.1 % 2 {
                0 => place.map(|own| (4.0 * own).round() / 4.0),
                _ => piece.snaps(&self.placement, place, held.1).unwrap_or(place),
            };
            let rule = self.starts.by_tile.zip(thing.as_ref()).filter(|_| many > 0);
            if let Some((rule, thing)) = rule {
                let tile = (place[0].floor() as i32, place[1].floor() as i32);
                let look = rule.look(&thing.built, tile, thing.looks.len());
                let look = look.filter(|own| thing.looks[*own].is_some());
                self.look = look.unwrap_or(held.0);
                let more = 2 * i32::from(rule.quarters(&thing.built, tile));
                self.turn = (held.1 + more).rem_euclid(8);
            }
            self.puts(place);
        }
        (self.look, self.turn) = held;
        self.changed();
        true
    }

    /// Put one down there, unless something is in the way.
    fn puts(&mut self, place: [f64; 2]) -> bool {
        let Some((cfg, piece)) = self.piece().cloned() else { return false };
        self.looks_for_homes(); // in a row each stands beside the one before
        // What is not known does not hold the user back.
        if !matches!(self.refuses(&piece, place), None | Some(Why::Unknown(_))) {
            return false;
        }
        let turn = f64::from(self.turn as f32 * FRAC_PI_4).to_degrees().round();
        let ([x, z], farm) = (place, self.farm(place));
        self.all.push(Standing {
            own: Stand { cfg, x: self.off[0] - x, z: z - self.off[1], turn, farm },
            piece: Some(piece),
        });
        true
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
        (self.is_new, self.is_grid_new) = (true, true);
        self.carried.stands_anew();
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
        let taken = self.others().position(is_on).map(|own| Why::Taken(Some(own)));
        taken.or_else(|| self.home(place).and_then(Result::err))
    }

    /// The building that the module in hand belongs to there, or why none takes it. None: it is no
    /// module of any that stands there.
    fn home(&self, place: [f64; 2]) -> Option<Result<&Near, Why>> {
        let thing = self.thing().filter(|own| !own.homes.is_empty())?;
        Some(homes::of(&self.near.1, (thing.guid, self.look), (place, self.turn)))
    }

    /// Look up again what the module in hand can belong to, if something else stands there now.
    fn looks_for_homes(&mut self) {
        let Some(thing) = self.thing().filter(|own| !own.homes.is_empty()) else {
            self.near = Default::default();
            return;
        };
        // One that is moved is not in its own way, and does not count.
        if self.near.0.iter().eq(self.others().map(|own| &own.own)) {
            return;
        }
        let lies = |own: &Standing| (self.map(own), turn_of(&own.own));
        let near = self.others().filter_map(|own| {
            let home = thing.homes.iter().find(|home| home.cfg == own.own.cfg)?;
            let farm = own.own.farm;
            let its = self.others().filter(|its| farm > 0 && its.own.farm == farm);
            let its = its.map(|own| (own.own.cfg.as_str(), lies(own)));
            Some(Near::new(home, (&own.own, lies(own)), its))
        });
        let near = near.collect();
        self.near = (self.others().map(|own| own.own.clone()).collect(), near);
    }

    /// The number of the farm that what is put down there belongs to; 0: to none. The building
    /// gets one with its first module.
    fn farm(&mut self, place: [f64; 2]) -> u32 {
        let Some(Ok(near)) = self.home(place) else { return 0 };
        if near.stand.farm > 0 {
            return near.stand.farm;
        }
        let Some(at) = self.place_of(&near.stand) else { return 0 };
        let last = self.all.iter().map(|own| own.own.farm).max().unwrap_or(0);
        self.all[at].own.farm = last + 1;
        last + 1
    }

    /// The nearest free place, when what stands at *place* is in the way there. As the games
    /// search it (read 2026-12-29), R being `SnapRadius` of the building:
    ///
    /// Anno 1800, 0x140b1c020 (0x140b1c366 to 0x140b1c640): every whole step from -R to +R along x
    /// and along z, all of that square, sorted by the distance from the mouse.
    /// Anno 117, 0x143529f00 (0x14352a8c1 to 0x14352ac43): r = 2 * int(R / 2); the steps with
    /// dx^2 + dz^2 <= r^2, whole ones, on a slanted grid the half ones of which dx + dz is whole;
    /// sorted by dx^2 + dz^2 from the place on the tiles, equal ones by the distance from the mouse.
    ///
    /// Both take the first that nothing refuses, and none in a pulled row (R is 0 there: 0x140b2d804
    /// and 0x143502fe2). Other turns, which both try right after the player turned it, are NOT
    /// tried here. Found again from the reader of the tag `SnapRadius`.
    fn beside(&self, place: [f64; 2]) -> Option<[f64; 2]> {
        let (thing, own) = (self.thing()?, self.piece()?);
        let (mouse, far) = (self.over?, thing.built.snap_radius.max(0));
        if self.is_laying || far == 0 {
            return None;
        }
        let taken: HashSet<_> = self.others().flat_map(|own| self.tiles_of(own)).collect();
        let away = |from: [f64; 2], to: [f64; 2]| {
            (0..2).map(|axis| (to[axis] - from[axis]).powi(2)).sum::<f64>()
        };
        let is_1800 = self.which == Which::Anno1800;
        let (far, step) = match (is_1800, self.turn % 2 != 0) {
            (true, _) => (far, 1),
            (false, is_slanted) => (far / 2 * 4, if is_slanted { 1 } else { 2 }),
        };
        let unit = if is_1800 { 1.0 } else { 0.5 };
        let steps = || (-far..=far).step_by(step);
        let all = steps().flat_map(|z| steps().map(move |x| [x, z]));
        let all = all.filter(|[x, z]| is_1800 || (x + z) % 2 == 0 && x * x + z * z <= far * far);
        let mut all: Vec<_> = all
            .map(|by| {
                let to = [0, 1].map(|axis| place[axis] + unit * f64::from(by[axis]));
                let from_mouse = away(mouse, to);
                let first = if is_1800 { from_mouse } else { away(place, to) };
                (first, from_mouse, to)
            })
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let is_free = |to: &[f64; 2]| {
            own.1.may_be(&self.placement, *to, self.turn)
                && own
                    .1
                    .takes(&self.placement, *to, self.turn)
                    .is_ok_and(|its| its.iter().all(|own| !taken.contains(own)))
                && !matches!(self.home(*to), Some(Err(_)))
        };
        all.into_iter().map(|own| own.2).find(is_free)
    }

    /// Look again where it would stand; whether that is another place than before.
    fn asks(&mut self, is_same_else: bool) -> bool {
        let before = self.waits;
        self.looks_for_homes();
        let place = self.piece().zip(self.over);
        let place = place.and_then(|(own, at)| own.1.snaps(&self.placement, at, self.turn));
        let why = |place| self.piece().and_then(|own| self.refuses(&own.1, place));
        self.waits = place.map(|place| match why(place) {
            Some(Why::Taken(_)) if let Some(place) = self.beside(place) => {
                Waits { place, why: None }
            }
            why => Waits { place, why },
        });
        // The next look can go to another place with the mouse still there.
        let is_there = self.over.is_some() && self.over == self.clicked;
        let is_same = |own: &[f64; 2]| self.waits.is_some_and(|now| now.place == *own);
        self.fresh = self.fresh.filter(|own| is_there || is_same(own));
        !is_same_else || before != self.waits
    }

    /// The mouse is over that place of the map; whether the picture changes.
    pub fn goes(&mut self, to: Option<[f64; 2]>) -> bool {
        self.over = to.map(|own| [0, 1].map(|axis| own[axis] + self.off[axis]));
        (self.note, self.seen) = (None, None);
        if let Some(own) = &mut self.group {
            let is_other = own.goes(self.over, &group::asks(self.placement));
            if is_other {
                self.asks_group.clear();
            }
            return is_other;
        }
        if self.pulled.is_some() {
            return self.frames();
        }
        if self.streets.hand.is_some() {
            return self.goes_with_street();
        }
        if self.trees.hold().is_some() {
            return self.goes_with_trees();
        }
        let is_new = self.asks(true);
        self.is_laying && self.pulls() || is_new
    }

    /// Put it down; whether that was done.
    pub fn lays(&mut self) -> bool {
        if self.streets.hand.is_some() {
            let taken = self.taken();
            let act = self.streets.clicks(&taken, self.is_laying);
            let is_laid = act == Some(Act::Laid);
            self.is_new |= is_laid;
            act.into_iter().for_each(|own| self.cues(own));
            return is_laid;
        }
        if self.trees.hold().is_some() {
            self.trees.begins(&self.blocked());
            // Pulled, they are planted where the button goes up (`lays_on`); a click is one tree.
            if !self.is_laying {
                self.lays_on(false);
            }
            return true;
        }
        if self.group.is_some() {
            let is_laid = self.lays_group();
            if !is_laid {
                self.cues(Act::Refused);
            }
            return is_laid;
        }
        if self.thing().is_none() && self.is_laying {
            self.forgets();
            (self.is_new, self.note) = (true, self.starts.many.is_none().then_some(NO_FRAMES));
            let from = self.over.filter(|_| self.starts.many.is_some());
            self.pulled = from.map(|from| Pulled { from, frame: [[0; 2]; 2] });
            return self.frames();
        }
        if self.thing().is_none() {
            self.forgets();
            let own = self.under().map(|own| self.all[own].own.clone());
            if let Some(own) = &own {
                let whose = Whose::File(own.cfg.replace('\\', "/"));
                let (act, place) = (Act::Selected, [own.x, own.z]);
                self.cues.push(Cue { act, which: self.which, whose, place });
            }
            self.asks = Some(own);
            self.is_new = true;
            return false;
        }
        self.fresh = None; // a second click there says why not
        let Some(place) = self.waits.map(|own| own.place) else { return false };
        if self.is_laying && self.moved.is_none() {
            let row =
                self.over.map(|from| Row { from, place, before: self.all.len(), steps: None });
            self.row = self.row.or(row);
            return self.pulls();
        }
        if !self.puts(place) {
            self.cues(Act::Refused);
            return false;
        }
        // It still belongs to its farm; one that is a copy belongs to none. For a module `puts`
        // has said it.
        let is_module = self.thing().is_some_and(|own| !own.homes.is_empty());
        if let (Some(before), Some(own), false) = (&self.moved, self.all.last_mut(), is_module) {
            own.own.farm = before.farm;
        }
        self.is_put_back = self.moved.is_some();
        self.carried.puts(self.all.last().map(|own| own.own.clone()));
        if let Some(before) = self.moved.take() {
            // It takes the place in the list too: the first one gives the scene its region.
            if let Some(at) = self.place_of(&before) {
                self.all.swap_remove(at);
            }
            self.drops();
            return true;
        }
        (self.fresh, self.clicked) = (Some(place), self.over);
        if self.which == Which::Anno117 {
            // The next one has another look (0x143501ae6 asks 0x14f907c80, protected part,
            // again after each).
            self.look = self.thing().map_or(0, |own| own.starts(self.which, &self.dice));
        }
        self.changed();
        self.begins_next(place);
        true
    }

    /// Whether what stands here is what that scene shows.
    pub fn is_built(&self, stands: &[Stand]) -> bool {
        let is_at = |own: &Stand| [own.x, own.z, own.turn];
        self.all.iter().map(|own| is_at(&own.own)).eq(stands.iter().map(is_at))
    }

    /// Edit this viewer's local scene on right-click; this path sends no game demolition command
    /// and applies no refund to player stock. *with_shift*: a street in hand ends at once.
    pub fn takes(&mut self, with_shift: bool) -> Vec<Stand> {
        if self.group.is_some() {
            self.gives_up();
            return Vec::new();
        }
        if self.has_chosen() {
            let own = self.under().map(|own| &self.all[own].own);
            let tile = self.over.map(|own| own.map(|own| own.floor() as i32));
            let is_street = |own: &(Tile, i64)| Some(own.0) == tile;
            let is_on = own.is_some_and(|own| self.chosen.0.contains(own))
                || self.chosen.1.iter().any(is_street)
                || tile.is_some_and(|own| self.chosen.2.contains(&own));
            if is_on {
                return self.takes_chosen();
            }
            self.forgets();
            self.is_new = true;
            return Vec::new();
        }
        self.takes_one(with_shift).into_iter().collect()
    }

    fn takes_one(&mut self, with_shift: bool) -> Option<Stand> {
        if self.moved.is_some() {
            self.gives_up();
            return None;
        }
        if self.streets.is_pulled() {
            let taken = self.taken();
            self.cues(Act::PointGone);
            self.streets.goes_back(&taken, with_shift);
            self.streets.looks(&taken);
            self.is_new = true;
            return None;
        }
        if self.trees.is_pulled() {
            self.trees.ends();
            self.is_new = true;
            return None;
        }
        let is_tree = self.seen.is_none() && self.over.is_some_and(|own| self.trees.takes(own));
        if is_tree {
            self.trees.looks(&self.blocked());
            self.is_new = true;
            return None;
        }
        if self.seen.is_none() && self.over.is_some_and(|own| self.streets.takes(own)) {
            self.is_new = true;
            return None;
        }
        let own = self.under()?;
        if self.all.len() == 1 {
            self.note = Some(LAST);
            return None;
        }
        let gone = self.all[own].own.clone();
        self.goes_from(own);
        self.carried.takes_back(&gone);
        self.fresh = None;
        self.changed();
        Some(gone)
    }

    fn changed(&mut self) {
        (self.is_new, self.is_grid_new) = (true, true);
        self.asks(false);
    }

    fn waiting(&self) -> Option<Waits> {
        self.waits.filter(|_| self.fresh.is_none() && self.row.is_none())
    }

    /// What the window has to know, if that is something else than before.
    pub fn news(&mut self) -> Option<Shown> {
        let why = || self.waiting().and_then(|own| own.why).map_or(String::new(), text);
        let mut says = self.note.map_or_else(why, String::from);
        if says.is_empty() {
            says = self.streets.says();
        }
        if says.is_empty() {
            says = self.trees.says();
        }
        if says.is_empty() {
            says = self.says_group();
        }
        let is_new = std::mem::take(&mut self.is_new) || says != self.said;
        self.said.clone_from(&says);
        let held = self.thing().map(|own| Held {
            name: own.name.clone(),
            look: self.look,
            looks: own.looks.len(),
            is_picked: own.is_picked(self.which) && (own.looks.len() > 1 || self.things.len() > 1),
            needs: own.needs.clone(),
            is_moved: self.moved.is_some(),
            is_street: false,
            is_trees: false,
            is_group: false,
        });
        let street = self.streets.hand.as_ref().map(|own| Held {
            name: own.name.clone(),
            look: 0,
            looks: 1,
            is_picked: false,
            needs: String::new(),
            is_moved: false,
            is_street: true,
            is_trees: false,
            is_group: false,
        });
        let (look, looks) = self.trees.kind();
        let trees = self.trees.hold().map(|own| Held {
            name: own.name.clone(),
            look,
            looks,
            is_picked: looks > 1,
            needs: String::new(),
            is_moved: false,
            is_street: false,
            is_trees: true,
            is_group: false,
        });
        let many = self.group.as_ref().map(|own| Held {
            name: own.name(),
            look: 0,
            looks: 1,
            is_picked: false,
            needs: String::new(),
            is_moved: own.moves,
            is_street: false,
            is_trees: false,
            is_group: true,
        });
        let held = held.or(street).or(trees).or(many);
        let stands = || self.all.iter().map(|own| own.own.clone()).collect();
        let is_pulled = self.row.is_some() || self.pulled.is_some();
        if !is_new {
            return None;
        }
        let (stands, wants) = (stands(), self.carried.wants(self.cfg()));
        let (picks, is_dropped) = (self.picks.take(), std::mem::take(&mut self.is_dropped));
        if !is_pulled && !self.trees.is_empty() {
            self.trees.leaves(&self.blocked());
        }
        let floor = (
            self.streets.laid(self.off),
            self.trees.planted(self.off),
            self.streets.joins(self.off),
        );
        let clicked = self.asks.take();
        let (which, generation) = (self.which, self.generation);
        Some(Shown {
            which,
            generation,
            stands,
            floor,
            is_pulled,
            says,
            held,
            wants,
            picks,
            is_dropped,
            clicked,
        })
    }

    /// What is said of a frame or a group. "": nothing.
    fn says_group(&self) -> String {
        let Some(own) = &self.group else {
            let (all, tiles) = (self.chosen.0.len(), self.chosen.1.len());
            let trees = self.chosen.2.len();
            return match self.has_chosen() {
                true => format!(
                    "Chosen: {all} of the buildings, {tiles} tiles of streets, {trees} trees · \
                     C copies, M moves all but trees, \
                     right-click removes them from the scene"
                ),
                false => String::new(),
            };
        };
        let refused = own.refused();
        match () {
            () if !self.asks_group.is_empty() => self.asks_group.clone(),
            () if refused == 0 || own.is_fresh => String::new(),
            () => format!("{refused} of {} cannot stand there", own.lies.len()),
        }
    }

    /// The file of what is in hand.
    pub fn cfg(&self) -> Option<&String> {
        self.piece().map(|own| &own.0)
    }

    /// Whether the picture has the model for the mouse by now.
    pub fn sees(&mut self, is_there: bool) {
        self.is_grid_new |= self.carried.sees(is_there);
    }

    /// Where the model on the mouse stands, and whether it may stand there. In a row it stays
    /// where that begins. None: there is none, or one was put down there and the mouse still is.
    pub fn hand(&self) -> Option<(Stand, bool)> {
        let cfg = self.carried.cfg()?.clone();
        let there = self.row.map(|own| own.place);
        if there.is_none() && self.fresh.is_some() {
            return None;
        }
        let is_free = |own: &Waits| matches!(own.why, None | Some(Why::Unknown(_)));
        let (place, may) = match there {
            Some(place) => (place, true),
            None => self.waits.map(|own| (own.place, is_free(&own)))?,
        };
        let turn = f64::from(self.turn as f32 * FRAC_PI_4).to_degrees().round();
        let ([x, z], off) = (place, self.off);
        Some((Stand { cfg, x: off[0] - x, z: z - off[1], turn, farm: 0 }, may))
    }

    /// The grid of the game around what is in hand, when it has to be laid anew. *side*: which way
    /// the x of the picture goes on the map.
    pub fn grid(&mut self, side: f64) -> Option<laid_grid::Site> {
        let work = self
            .thing()
            .and_then(|own| *own.work_radii.get(self.look)?)
            .zip(self.waiting())
            .map(|(radius, own)| (own.place, radius));
        if !std::mem::take(&mut self.is_grid_new) && self.last_work == work {
            return None;
        }
        self.last_work = work;
        let whole = |own: Vec<Quarter>| {
            let all: BTreeSet<Quarter> = own.into_iter().collect();
            let is_whole = |tile: [i64; 2]| (0..4).all(|own| all.contains(&(tile, own)));
            all.iter().map(|own| own.0).filter(|own| is_whole(*own)).collect::<BTreeSet<_>>()
        };
        let taken = whole(self.others().flat_map(|own| self.tiles_of(own)).collect());
        let ends = |axis: usize| {
            let least = taken.iter().map(|own| own[axis]).min().unwrap_or(-1);
            let most = taken.iter().map(|own| own[axis] + 1).max().unwrap_or(1);
            [least as f64, most as f64]
        };
        let ends = [ends(0), ends(1)];
        let (middle, around) = match work {
            Some((place, radius)) => (place, Around::Area(radius)),
            None => (ends.map(|[low, high]| (low + high) / 2.0), Around::Building),
        };
        let column = |own: i64| if side < 0.0 { -own - 1 } else { own };
        Some(laid_grid::Site {
            middle: [side * (middle[0] - self.off[0]), middle[1] - self.off[1]],
            size: ends.map(|own| own[1] - own[0]),
            start: [-side * self.off[0], -self.off[1]],
            around,
            taken: taken.iter().map(|&[x, z]| [column(x) as i32, z as i32]).collect(),
            slanted: self.turn % 2 != 0,
        })
    }

    /// The frame, what it chose, and the group in the hand.
    fn lines_of_many(&self, side: f64, all: &mut Vec<Colored>) {
        let off = self.off;
        let here = |border: Vec<Vec<[f64; 2]>>| {
            let at = |own: &[f64; 2]| [own[0] - off[0], own[1] - off[1]];
            let border: Vec<Vec<_>> =
                border.iter().map(|own| own.iter().map(at).collect()).collect();
            raised(&outline(&border, side))
        };
        let tile = |[x, z]: Tile, by: i32| {
            let [x, z, by] = [x, z, by].map(f64::from);
            vec![vec![[x, z], [x + by, z], [x + by, z + by], [x, z + by]]]
        };
        // OURS, where the game's data has no colours for it: that of the building.
        let colors = self.starts.many.and_then(|own| own.colors);
        let (frame, around) = colors.map_or((HOUSE, HOUSE), |own| (own.frame, own.around));
        if let Some(own) = &self.pulled {
            let [least, behind] = own.frame.map(|own| own.map(|own| own as f64));
            let corners = [least, [behind[0], least[1]], behind, [least[0], behind[1]]];
            all.push((frame, here(vec![corners.to_vec()])));
        }
        let mut chosen = Vec::new();
        for own in self.all.iter().filter(|own| self.chosen.0.contains(&own.own)) {
            let border = |piece: &Arc<Piece>| piece.border(self.map(own), turn_of(&own.own));
            chosen.extend(own.piece.as_ref().map_or_else(Vec::new, |own| here(border(own))));
        }
        chosen.extend(self.chosen.1.iter().flat_map(|own| here(tile(own.0, 1))));
        all.push((around, chosen));
        let Some(group) = self.group.as_ref().filter(|own| !own.is_fresh) else { return };
        let (mut may, mut may_not) = (Vec::new(), Vec::new());
        for (own, lies) in group.all.iter().zip(&group.lies) {
            let Some(piece) = &own.piece else { continue };
            let its = if lies.may() { &mut may } else { &mut may_not };
            its.extend(here(piece.border(lies.place, lies.turn)));
        }
        may.extend(group.tiles.iter().flatten().flat_map(|own| here(tile(*own, 1))));
        all.extend([(MAY, may), (MAY_NOT, may_not)]);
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
        // The building itself hangs on the mouse: Anno 1800 colours it by what may be done there; of
        // Anno 117 the red border stays, for how that game tells it is not decoded (job 173).
        let is_free = |own: &Waits| matches!(own.why, None | Some(Why::Unknown(_)));
        let has_hand = self.carried.is_drawn();
        let waits = self.waiting().filter(|own| !has_hand || !self.is_1800() && !is_free(own));
        if let Some((own, waits)) = self.piece().zip(waits) {
            let is_free = is_free(&waits);
            let mut lines = raised(&border(&own.1, waits.place, self.turn));
            // A cross in each tile, as long as its model is read: a thin line alone is hard to see.
            let tiles = own.1.tiles(&self.placement, waits.place, self.turn);
            for corners in tiles.into_iter().filter(|_| !has_hand) {
                let at = |own: usize| {
                    let (own, other) = (corners[own], corners[(own + 2) % 4]);
                    let [x, z] = [0, 1].map(|axis| 0.9 * own[axis] + 0.1 * other[axis]);
                    [(side * (x - off[0])) as f32, ABOVE, (z - off[1]) as f32]
                };
                lines.extend([at(0), at(2), at(1), at(3)]);
            }
            all.push((if is_free { MAY } else { MAY_NOT }, lines));
        }
        self.lines_of_many(side, &mut all);
        all.retain(|own| !own.1.is_empty());
        all.extend(self.streets.lines(side, off));
        all.extend(self.trees.lines(side, off));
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
