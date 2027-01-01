//! Several buildings at once: a frame that is pulled over the ground chooses them, and they are
//! copied, moved or taken away together, with the streets in the frame.
//!
//! Both games do it with the tools for one building, read in both exes on 2026-12-31. Anno 1800:
//! the copy tool (0x140281660, at its end 0x140281d40) and the move tool (0x140281890, 0x140282ae0)
//! keep where the mouse was pressed and where it is; 0x140283490 gathers what blocks tiles in that
//! rectangle (0x140cb24b0 to 0x140cb2780). Anno 117: 0x142fd3b90 gathers, 0x142fd5010 copies,
//! 0x142fe12c0 moves. A frame of one tile with one building is the case of one (0x140281f5d,
//! 0x142fd5314).
//! NOT asked here: which buildings a tool leaves alone (0x1402778e0, 0x142fcd650).
//! OURS: the frame is pulled first (Shift and the left button), and then a key says what is done;
//! in the games one takes the tool first.
use std::collections::HashSet;
use std::f64::consts::FRAC_PI_4;
use std::sync::Arc;

use anno_files::game::Which;
use anno_files::placement::Placement;
use anno_files::plot::{Piece, Quarter, Why};
use anno_files::scene::Stand;

use super::field::{self, Many, Rect};
use super::street_way::Tile;

/// The tiles between where the mouse was pressed and where it is.
///
/// Anno 117: `field::pulled`, which limits each side. Anno 1800, 0x140273f20: floor of the less to
/// ceil of the greater on both axes, as long as w * h <= M * M with M = `MaxRectSize`; else the
/// longer side stays (at most M * M) and the other is M * M divided by it, both from the first tile.
pub fn frame(which: Which, from: [f64; 2], to: [f64; 2], most: i64) -> Rect {
    if which == Which::Anno117 {
        return field::pulled(from, to, most);
    }
    let least = [0, 1].map(|axis| from[axis].min(to[axis]).floor() as i64);
    let behind = [0, 1].map(|axis| from[axis].max(to[axis]).ceil() as i64);
    let all = most * most;
    let [wide, high] = [0, 1].map(|axis| (behind[axis] - least[axis]).min(all));
    if wide * high <= all {
        return [least, behind];
    }
    let size = if wide > high { [wide, all / wide] } else { [all / high, high] };
    let first = from.map(|own| own as i64);
    let last = [0, 1].map(|axis| {
        if from[axis] > to[axis] { first[axis] - size[axis] } else { first[axis] + size[axis] }
    });
    let ends = |pick: fn(i64, i64) -> i64| [0, 1].map(|axis| pick(first[axis], last[axis]));
    [ends(i64::min), ends(i64::max)]
}

pub fn is_in([least, behind]: &Rect, tile: [i64; 2]) -> bool {
    (0..2).all(|axis| (least[axis]..behind[axis]).contains(&tile[axis]))
}

/// The parts of tiles that a building takes there with that turn (in eighths), or why it may not.
pub type Asks<'a> = &'a dyn Fn(&Piece, [f64; 2], i32) -> Result<Vec<Quarter>, Why>;

pub fn asks(by: Placement) -> impl Fn(&Piece, [f64; 2], i32) -> Result<Vec<Quarter>, Why> {
    move |piece, place, turn| match piece.may_be(&by, place, turn) {
        true => piece.takes(&by, place, turn),
        false => Err(Why::NotOnThisGrid),
    }
}

/// One of them as it stands: its place on the map, and its turn in eighths.
pub struct Member {
    pub own: Stand,
    pub piece: Option<Arc<Piece>>,
    pub place: [f64; 2],
    pub turn: i32,
}

/// Where one of them would stand.
pub struct Lies {
    pub place: [f64; 2],
    pub turn: i32,
    pub why: Option<Why>,
}

impl Lies {
    /// What is not known does not hold the user back.
    pub fn may(&self) -> bool {
        matches!(self.why, None | Some(Why::Unknown(_)))
    }
}

/// Those that are in the hand.
pub struct Group {
    pub all: Vec<Member>,
    /// Tile by tile, with the street that lies there.
    pub streets: Vec<(Tile, i64)>,
    pub moves: bool,
    /// On whole tiles, in the middle of all (Anno 1800 0x140b44c0b to 0x140b44d53).
    middle: [f64; 2],
    /// By so many eighths they are turned.
    turn: i32,
    /// The tile of the mouse.
    at: Option<[f64; 2]>,
    /// What else stands there.
    taken: HashSet<Quarter>,
    pub lies: Vec<Lies>,
    /// Of `streets`, where each would lie. None: something stands there.
    pub tiles: Vec<Option<Tile>>,
    /// Put down there just now: nothing is said against that place.
    pub is_fresh: bool,
    /// The user was asked whether those that cannot stand there shall go.
    pub is_asked: bool,
}

impl Group {
    pub fn new(
        all: Vec<Member>,
        streets: Vec<(Tile, i64)>,
        moves: bool,
        taken: HashSet<Quarter>,
    ) -> Self {
        let tiles = || streets.iter().map(|own| own.0.map(|own| f64::from(own) + 0.5));
        let middle = [0, 1].map(|axis| {
            let each = || all.iter().map(|own| own.place[axis]).chain(tiles().map(|own| own[axis]));
            let least = each().fold(f64::MAX, f64::min);
            (0.5 * (least + each().fold(f64::MIN, f64::max))).floor() + 0.5
        });
        Self {
            all,
            streets,
            moves,
            middle,
            turn: 0,
            at: None,
            taken,
            lies: Vec::new(),
            tiles: Vec::new(),
            is_fresh: false,
            is_asked: false,
        }
    }

    pub fn name(&self) -> String {
        let of = |many: usize, one: &str| match many {
            0 => None,
            1 => Some(format!("1 {one}")),
            many => Some(format!("{many} {one}s")),
        };
        let all = [of(self.all.len(), "building"), of(self.streets.len(), "street tile")];
        all.into_iter().flatten().collect::<Vec<_>>().join(" and ")
    }

    /// Something else stands there now.
    pub fn stands_beside(&mut self, taken: HashSet<Quarter>) {
        self.taken = taken;
    }

    pub fn turns(&mut self, by: i32, asks: Asks) {
        self.turn = (self.turn + by).rem_euclid(8);
        self.lays_out(asks);
    }

    /// The mouse is there on the map; whether they go to another place.
    pub fn goes(&mut self, to: Option<[f64; 2]>, asks: Asks) -> bool {
        let at = to.map(|own| own.map(|own| own.floor() + 0.5));
        if at == self.at {
            return false;
        }
        self.at = at;
        self.lays_out(asks);
        true
    }

    /// Where each would stand. With d = the turn of all, (x, z) = its place from the middle of all
    /// and b = the tile of the mouse: x' = x cos d - z sin d + b.x, z' = z cos d + x sin d + b.z,
    /// and its turn is its own + d. Anno 1800 0x140b45b0d to 0x140b45bc1 (d in quarters), Anno 117
    /// 0x14351bc45 to 0x14351bdca (in eighths).
    fn lays_out(&mut self, asks: Asks) {
        (self.is_fresh, self.is_asked) = (false, false);
        self.lies.clear();
        self.tiles.clear();
        let Some(at) = self.at else { return };
        let (sin, cos) = match self.turn {
            0 => (0.0, 1.0),
            2 => (1.0, 0.0),
            4 => (0.0, -1.0),
            6 => (-1.0, 0.0),
            own => (f64::from(own) * FRAC_PI_4).sin_cos(),
        };
        let middle = self.middle;
        let there = |place: [f64; 2]| {
            let [x, z] = [place[0] - middle[0], place[1] - middle[1]];
            [x * cos - z * sin + at[0], z * cos + x * sin + at[1]]
        };
        let mut stood = HashSet::new();
        for own in &self.all {
            let (place, turn) = (there(own.place), (own.turn + self.turn).rem_euclid(8));
            let why = own.piece.as_ref().and_then(|piece| match asks(piece, place, turn) {
                Ok(its) if its.iter().any(|own| self.taken.contains(own)) => {
                    Some(Why::Taken(Some(0)))
                }
                Ok(its) => {
                    stood.extend(its);
                    None
                }
                Err(why) => Some(why),
            });
            self.lies.push(Lies { place, turn, why });
        }
        let is_free = |tile: [i64; 2]| {
            (0..4).all(|own| ![&self.taken, &stood].iter().any(|all| all.contains(&(tile, own))))
        };
        self.tiles.extend(self.streets.iter().map(|(own, _)| {
            let tile = there(own.map(|own| f64::from(own) + 0.5)).map(f64::floor);
            // Slantwise a street has no tiles of its own here.
            (self.turn % 2 == 0 && is_free(tile.map(|own| own as i64)))
                .then_some(tile.map(|own| own as i32))
        }));
    }

    /// So many of the buildings cannot stand there.
    pub fn refused(&self) -> usize {
        self.lies.iter().filter(|own| !own.may()).count()
    }

    /// Whether a click puts something down, and else what is said. As Anno 1800 (0x140b47a30, "4":
    /// ask first, "3": nothing of it can stand there): a copy leaves out what cannot stand; what
    /// is moved and cannot stand is torn down (`DestroyInvalidMoves`), but only after a question.
    /// Of Anno 117 that rule was not read, so there all must have a place.
    pub fn clicks(&mut self, which: Which, many: Many) -> Result<(), String> {
        let (all, refused) = (self.lies.len(), self.refused());
        let is_one = self.tiles.iter().any(Option::is_some) || refused < all;
        if !is_one || self.at.is_none() {
            return Err("There is no room for any of it".into());
        }
        if !self.moves || refused == 0 {
            return Ok(());
        }
        let said = format!("{refused} of {all} cannot stand there");
        if which == Which::Anno117 || !many.destroys {
            return Err(said);
        }
        if !std::mem::replace(&mut self.is_asked, true) {
            return Err(format!("{said}: click again and they are torn down"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_goes_over_whole_tiles_and_has_a_limit() {
        let own = |to| frame(Which::Anno1800, [2.5, 3.5], to, 10);
        assert_eq!(own([4.2, 1.1]), [[2, 1], [5, 4]]);
        assert_eq!(own([2.5, 3.5]), [[2, 3], [3, 4]]);
        // The longer side stays and leaves 100 divided by it to the other; 10 by 10 is still whole.
        assert_eq!(own([22.0, 40.0]), [[2, 3], [4, 40]]);
        assert_eq!(own([-17.5, 12.0]), [[-19, 3], [2, 7]]);
        assert_eq!(own([12.0, 13.0]), [[2, 3], [12, 13]]);
        // In Anno 117 each side has it.
        assert_eq!(frame(Which::Anno117, [2.5, 3.5], [22.0, 4.0], 10), [[2, 3], [12, 4]]);
        assert!(is_in(&[[2, 1], [5, 4]], [4, 3]) && !is_in(&[[2, 1], [5, 4]], [5, 3]));
    }

    fn none(_: &Piece, _: [f64; 2], _: i32) -> Result<Vec<Quarter>, Why> {
        Ok(Vec::new())
    }

    fn group(moves: bool) -> Group {
        let at = |x: f64, turn| Member {
            own: Stand { cfg: "a.cfg".into(), ..Stand::default() },
            piece: None,
            place: [x, 0.5],
            turn,
        };
        Group::new(vec![at(0.5, 0), at(4.5, 6)], vec![([2, 0], 7)], moves, HashSet::new())
    }

    #[test]
    fn all_turn_about_their_middle() {
        let mut own = group(false);
        assert_eq!(own.name(), "2 buildings and 1 street tile");
        assert!(own.goes(Some([20.9, 30.1]), &none));
        assert!(!own.goes(Some([20.1, 30.8]), &none), "the same tile");
        let places = |own: &Group| own.lies.iter().map(|own| (own.place, own.turn)).collect();
        let all: Vec<_> = places(&own);
        assert_eq!(all, [([18.5, 30.5], 0), ([22.5, 30.5], 6)]);
        own.turns(2, &none);
        let all: Vec<_> = places(&own);
        assert_eq!(all, [([20.5, 28.5], 2), ([20.5, 32.5], 0)]);
        assert_eq!(own.tiles, [Some([20, 30])]);
        own.stands_beside(HashSet::from([([20, 30], 1)]));
        own.turns(4, &none);
        assert_eq!(own.tiles, [None]);
    }

    #[test]
    fn those_that_are_moved_go_only_after_a_question() {
        let many = Many { most: 10, destroys: true, colors: None };
        for (moves, which) in
            [(false, Which::Anno1800), (true, Which::Anno1800), (true, Which::Anno117)]
        {
            let mut own = group(moves);
            assert!(own.clicks(which, many).is_err(), "nowhere");
            own.goes(Some([0.5, 0.5]), &none);
            assert_eq!(own.clicks(which, many), Ok(()));
            own.lies[0].why = Some(Why::NotOnThisGrid);
            let first = own.clicks(which, many);
            assert_eq!(first.is_ok(), !moves);
            assert_eq!(own.clicks(which, many).is_ok(), which == Which::Anno1800);
            own.lies[1].why = Some(Why::NotOnThisGrid);
            own.tiles[0] = None;
            assert!(own.clicks(which, many).is_err(), "no room");
        }
    }
}
