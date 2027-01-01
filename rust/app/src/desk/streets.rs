//! Streets on the ground of the scene: the one in hand, the way it is pulled, and what lies there.
//! Which way a pulled one takes, and what may lie over what: `street_way`.
//!
//! As in Anno 1800 (0x140b40260): a click begins it, or pressing and pulling does; where the button
//! goes up on another tile it is laid, and one that goes up on the first tile leaves it on the
//! mouse until the next click. Right-click ends a pulled one. Anno 1800 takes the free tile that is
//! nearest to the mouse, as far off as `Smart::reach`, or that under the mouse where none is free
//! (0x140b1f000).
//!
//! A click with Shift sets a point that the way goes through (0x140b3bfe0, read 2026-12-30): the
//! way so far, without its last tile, is one more stretch of those that wait, and the next one
//! begins at the point. A right-click takes the last stretch back, and without one it ends the
//! street; with Shift it ends all at once (0x140b403cb to 0x140b40481). To begin and to set a point
//! sound the same, each right-click has a sound of its own (0x140b42c40: events 26 and 25). NOT
//! here: right-click on nothing, which closes the tool there.
//! OURS: right-click takes one tile away; with Shift held one can pull as well, and letting go then
//! lays it, where the game would set a point; and in Anno 117 all of these clicks.
//!
//! A laid street is drawn by the picture (`crate::streets`); until that was read anew one sees its
//! border (`shape`).
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use super::acts::Act;
use super::field::Rect;
use super::group;
use super::plot::{ABOVE, LAID, MAY, MAY_NOT};
use super::street_price::Length;
use super::street_way::{Ground, Kind, Kinds, Tile, Way};
use crate::ifo_lines::Colored;

/// The middle of each tile in the scene, x and z in quarters of a tile, and which street it has.
/// Not by the tiles of the map: which those are goes by the first building of the scene.
pub type Laid = BTreeMap<[i64; 2], i64>;

const FOLLOWS: &str = "How the game pulls it is not readable: it goes where the mouse goes";
const LEFT_OUT: &str = "Something stands on the way: those tiles are left out";
const NO_TILE: &str = "Something stands there";

/// A street that can be held, with all that the game says of the others.
#[derive(Clone)]
pub struct Hold {
    pub kind: Arc<Kind>,
    pub kinds: Arc<Kinds>,
    /// As the menu calls it.
    pub name: String,
}

#[derive(Clone, Default)]
pub struct Streets {
    pub hand: Option<Hold>,
    all: BTreeMap<Tile, i64>,
    /// Those whose pieces the picture has: they need no lines.
    drawn: BTreeMap<Tile, i64>,
    /// Where the pulled one begins.
    from: Option<Tile>,
    /// The stretches up to there: where each begins, and its tiles without the point it leads to.
    points: Vec<(Tile, Vec<Tile>)>,
    over: Option<Tile>,
    way: Way,
    /// What would be laid, and what of that way is left out.
    waits: Vec<Tile>,
    refused: Vec<Tile>,
}

pub(super) fn middle(own: Tile) -> [f64; 2] {
    own.map(|own| f64::from(own) + 0.5)
}

pub(super) fn tiles(laid: &Laid, off: [f64; 2]) -> BTreeMap<Tile, i64> {
    let at = |own: &[i64; 2]| {
        let [x, z] = own.map(|own| own as f64 / 4.0);
        [off[0] - x, off[1] + z].map(|own| own.floor() as i32)
    };
    laid.iter().map(|(own, guid)| (at(own), *guid)).collect()
}

impl Streets {
    /// *off*: where the middle of the scene lies on the map. The map has x the other way round.
    pub fn new(laid: &Laid, off: [f64; 2]) -> Self {
        let all = tiles(laid, off);
        Self { drawn: all.clone(), all, ..Self::default() }
    }

    /// The picture was read with these.
    pub fn are_drawn(&mut self, laid: &Laid, off: [f64; 2]) {
        self.drawn = tiles(laid, off);
    }

    /// All that lies there, for the scene.
    pub fn laid(&self, off: [f64; 2]) -> Laid {
        let at = |own: Tile| {
            let [x, z] = middle(own);
            [off[0] - x, z - off[1]].map(|own| (4.0 * own).round() as i64)
        };
        self.all.iter().map(|(own, guid)| (at(*own), *guid)).collect()
    }

    /// The ground was read anew: the one in hand stays there.
    pub fn goes_on(&mut self, before: &Self) {
        self.hand.clone_from(&before.hand);
    }

    /// The tiles that have one.
    pub fn there(&self) -> impl Iterator<Item = Tile> {
        self.all.keys().copied()
    }

    pub fn is_pulled(&self) -> bool {
        self.from.is_some()
    }

    /// Whether nothing of it can lie there.
    pub fn is_refused(&self) -> bool {
        self.waits.is_empty() && !self.refused.is_empty()
    }

    pub fn holds(&mut self, own: Option<Hold>) {
        self.hand = own;
        self.ends();
    }

    /// The pulled one is not laid.
    pub fn ends(&mut self) {
        self.from = None;
        self.points.clear();
        self.way.begins();
        self.waits.clear();
        self.refused.clear();
    }

    fn ground(&self, taken: &HashSet<Tile>, own: Tile) -> Ground {
        match (taken.contains(&own), self.all.contains_key(&own)) {
            (true, _) => Ground::Blocked,
            (_, true) => Ground::Street,
            _ => Ground::Free,
        }
    }

    /// The tile that is meant by that place of the map.
    fn tile(&self, [x, z]: [f64; 2], taken: &HashSet<Tile>) -> Tile {
        let own = [x, z].map(|own| own.floor() as i32);
        let reach = self.hand.as_ref().and_then(|own| Some(own.kinds.smart?.reach));
        let Some(reach) = reach.filter(|_| taken.contains(&own)) else { return own };
        let whole = reach.floor() as i32;
        let steps = || -whole..=whole;
        let all = steps().flat_map(|a| steps().map(move |b| [own[0] + a, own[1] + b]));
        let far = |own: &Tile| {
            let at = middle(*own);
            (at[0] - x).powi(2) + (at[1] - z).powi(2)
        };
        let free = all.filter(|own| !taken.contains(own));
        free.min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(own)
    }

    /// The mouse is there; whether the picture changes. *taken*: the tiles of the buildings.
    pub fn goes(&mut self, to: Option<[f64; 2]>, taken: &HashSet<Tile>) -> bool {
        let over = to.map(|own| self.tile(own, taken));
        let right = self.hand.as_ref().and_then(|own| own.kinds.right);
        let from = self.from.zip(to);
        let turns = from.is_some_and(|(from, to)| self.way.points(right.as_ref(), from, to));
        if over == self.over
            && !turns
            && (over.is_none() || !self.waits.is_empty() || !self.refused.is_empty())
        {
            return false;
        }
        self.over = over;
        self.looks(taken);
        true
    }

    /// Look again which way it takes.
    pub fn looks(&mut self, taken: &HashSet<Tile>) {
        self.waits.clear();
        self.refused.clear();
        let (Some(hold), Some(to)) = (self.hand.clone(), self.over) else { return };
        let from = self.from.unwrap_or(to);
        let mut way = std::mem::take(&mut self.way);
        let ground = |own| self.ground(taken, own);
        let on = way.runs(&hold.kinds, &hold.kind, (from, to), ground);
        self.way = way;
        let mut all: Vec<Tile> =
            self.points.iter().flat_map(|own| &own.1).copied().chain(on).collect();
        let mut seen = HashSet::new();
        all.retain(|own| seen.insert(*own));
        let may = |own: &Tile| {
            let there = self.all.get(own);
            !taken.contains(own)
                && there.is_none_or(|there| hold.kinds.may_be_over(*there, &hold.kind))
        };
        (self.waits, self.refused) = all.into_iter().partition(may);
    }

    /// Begin it there, or lay what was pulled; with Shift set a point there. What was done.
    pub fn clicks(&mut self, taken: &HashSet<Tile>, with_shift: bool) -> Option<Act> {
        let to = self.over?;
        let Some(from) = self.from else {
            self.begins(to, taken);
            return Some(Act::Point);
        };
        if !with_shift {
            let is_refused = self.is_refused();
            let is_laid = self.lays(taken);
            return if is_laid { Some(Act::Laid) } else { is_refused.then_some(Act::Refused) };
        }
        if from == to {
            return None;
        }
        let (hold, mut way) = (self.hand.clone()?, std::mem::take(&mut self.way));
        let ground = |own| self.ground(taken, own);
        let mut own = way.runs(&hold.kinds, &hold.kind, (from, to), ground);
        own.retain(|own| *own != to);
        self.points.push((from, own));
        self.begins(to, taken);
        Some(Act::Point)
    }

    fn begins(&mut self, at: Tile, taken: &HashSet<Tile>) {
        self.from = Some(at);
        self.way.begins();
        self.looks(taken);
    }

    /// Right-click on a pulled one. *with_shift*: it ends, whatever points it has.
    pub fn goes_back(&mut self, taken: &HashSet<Tile>, with_shift: bool) {
        let last = self.points.pop().map(|own| own.0);
        match last.filter(|_| !with_shift) {
            Some(at) => self.begins(at, taken),
            None => self.ends(),
        }
    }

    /// The button went up: on another tile it is laid.
    pub fn lets_go(&mut self, taken: &HashSet<Tile>) -> bool {
        self.from.is_some() && self.from != self.over && self.lays(taken)
    }

    fn lays(&mut self, taken: &HashSet<Tile>) -> bool {
        let Some(guid) = self.hand.as_ref().map(|own| own.kind.guid) else { return false };
        let waits = std::mem::take(&mut self.waits);
        let is_new = |own: &Tile| self.all.get(own) != Some(&guid);
        let is_laid = waits.iter().any(is_new);
        self.all.extend(waits.into_iter().map(|own| (own, guid)));
        self.ends();
        self.looks(taken);
        is_laid
    }

    /// Take the tile under the mouse away; whether one lay there.
    pub fn takes(&mut self, at: [f64; 2]) -> bool {
        self.all.remove(&at.map(|own| own.floor() as i32)).is_some()
    }

    /// What lies in that frame, tile by tile.
    pub fn within(&self, frame: &Rect) -> Vec<(Tile, i64)> {
        let is_in = |own: &Tile| group::is_in(frame, own.map(i64::from));
        self.all.iter().filter(|own| is_in(own.0)).map(|(own, guid)| (*own, *guid)).collect()
    }

    /// Those tiles are free again.
    pub fn leaves<'a>(&mut self, all: impl IntoIterator<Item = &'a Tile>) {
        for own in all {
            self.all.remove(own);
        }
    }

    /// Copied or moved there; what lies there already stays.
    pub fn puts(&mut self, tile: Tile, guid: i64) {
        self.all.entry(tile).or_insert(guid);
    }

    /// What is told of the one in hand; "": nothing.
    pub fn says(&self) -> String {
        [self.notes().into(), self.costs()]
            .into_iter()
            .filter(|own: &String| !own.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
    }

    /// What the pulled one costs.
    fn costs(&self) -> String {
        let Some(hold) = self.hand.as_ref().filter(|_| self.is_pulled()) else {
            return String::new();
        };
        let (guid, by_steps) = (hold.kind.guid, hold.kinds.by_steps);
        let Some(price) = hold.kinds.prices.get(&guid) else { return String::new() };
        let there = |own: &Tile| self.all.get(own).copied();
        let long = match by_steps {
            true => Length::of_steps(&self.waits, guid, there),
            false => Length::of_tiles(&self.waits, guid, there),
        };
        long.says(price, by_steps)
    }

    fn notes(&self) -> &'static str {
        let Some(hold) = &self.hand else { return "" };
        match self.refused.is_empty() {
            _ if self.is_refused() => NO_TILE,
            false => LEFT_OUT,
            _ if hold.kinds.smart.is_none() && hold.kinds.right.is_none() => FOLLOWS,
            _ => "",
        }
    }

    /// Lines over the ground. *side*: which way the x of the picture goes on the map.
    pub fn lines(&self, side: f64, off: [f64; 2]) -> Vec<Colored> {
        let at = |[x, z]: [f64; 2]| [(side * (x - off[0])) as f32, ABOVE, (z - off[1]) as f32];
        let sides = |all: &HashSet<Tile>| shape(all).into_iter().flatten().map(at).collect();
        let cross = |own: &Tile| {
            let [x, z] = own.map(f64::from);
            let (a, b) = (0.2, 0.8);
            [[x + a, z + a], [x + b, z + b], [x + a, z + b], [x + b, z + a]].map(at)
        };
        let mut found = Vec::new();
        let hand = self.hand.as_ref();
        let is_unseen = |own| hand.and_then(|all| all.kinds.of(own)).is_some_and(|x| x.is_unseen);
        let is_drawn =
            |own: &(&Tile, &i64)| self.drawn.get(own.0) == Some(own.1) && !is_unseen(*own.1);
        let waits = || self.all.iter().filter(|own| !is_drawn(own));
        let kinds: HashSet<i64> = waits().map(|own| *own.1).collect();
        for kind in kinds {
            let own = waits().filter(|own| *own.1 == kind).map(|own| *own.0);
            found.push((LAID, sides(&own.collect())));
        }
        for (color, own) in [(MAY, &self.waits), (MAY_NOT, &self.refused)] {
            let mut lines: Vec<[f32; 3]> = sides(&own.iter().copied().collect());
            lines.extend(own.iter().flat_map(cross));
            found.push((color, lines));
        }
        found.retain(|own| !own.1.is_empty());
        found
    }
}

/// The border of these tiles, on the map: of a street that is pulled, or whose pieces the picture
/// does not have yet.
pub fn shape(all: &HashSet<Tile>) -> Vec<[[f64; 2]; 2]> {
    let mut found = Vec::new();
    for &[x, z] in all {
        let [a, b] = [x, z].map(f64::from);
        let sides = [
            ([x, z - 1], [[a, b], [a + 1.0, b]]),
            ([x, z + 1], [[a, b + 1.0], [a + 1.0, b + 1.0]]),
            ([x - 1, z], [[a, b], [a, b + 1.0]]),
            ([x + 1, z], [[a + 1.0, b], [a + 1.0, b + 1.0]]),
        ];
        found.extend(sides.into_iter().filter(|own| !all.contains(&own.0)).map(|own| own.1));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::super::street_way::tests::{SMART, kinds};
    use super::*;

    fn held(guid: i64) -> Option<Hold> {
        let kinds = Arc::new(kinds(Some(SMART)));
        Some(Hold { kind: kinds.of(guid).unwrap().clone(), kinds, name: "Road".into() })
    }

    #[test]
    fn a_laid_one_has_lines_until_the_picture_has_its_pieces() {
        let (off, laid) = ([0.5, 0.5], Laid::from([([0, 0], 1), ([-4, 0], 1)]));
        let mut own = Streets::new(&laid, off);
        assert!(own.lines(-1.0, off).is_empty(), "a scene that was read with them");
        own.all.insert([5, 5], 1);
        assert_eq!(own.lines(-1.0, off)[0].1.len(), 8, "the four sides of the new one");
        own.are_drawn(&own.laid(off), off);
        assert!(own.lines(-1.0, off).is_empty());
        own.all.insert([5, 5], 2);
        assert_eq!(own.lines(-1.0, off).len(), 1, "another street lies there now");
    }

    #[test]
    fn a_click_begins_it_and_the_next_one_lays_it() {
        let (mut own, none) = (Streets::default(), HashSet::new());
        own.holds(held(1));
        assert!(own.goes(Some([0.4, 0.4]), &none) && !own.goes(Some([0.6, 0.6]), &none));
        assert_eq!(own.waits, [[0, 0]]);
        assert_eq!(own.clicks(&none, false), Some(Act::Point));
        assert!(!own.lets_go(&none), "it stays on the mouse");
        own.goes(Some([4.5, 0.5]), &none);
        assert!(own.all.is_empty() && own.waits.len() == 5);
        assert!(own.clicks(&none, false) == Some(Act::Laid) && !own.is_pulled());
        assert_eq!(own.all.len(), 5);
        // Pulled with the button down, and right-click ends one.
        own.goes(Some([0.5, 0.5]), &none);
        own.clicks(&none, false);
        own.goes(Some([0.5, 3.5]), &none);
        assert!(own.lets_go(&none));
        assert_eq!(own.all.len(), 8);
        own.clicks(&none, false);
        own.goes(Some([9.5, 3.5]), &none);
        own.ends();
        assert!(own.waits.is_empty() && own.all.len() == 8);
        assert!(own.takes([0.5, 3.5]) && !own.takes([0.5, 3.5]));
    }

    #[test]
    fn it_leaves_out_what_is_taken_and_goes_over_a_lesser_street() {
        let mut own = Streets::default();
        let none = HashSet::new();
        for (guid, laid) in [(1, true), (2, true), (1, false)] {
            own.holds(held(guid));
            own.goes(Some([0.5, 0.5]), &none);
            own.clicks(&none, false);
            own.goes(Some([3.5, 0.5]), &none);
            let act = if laid { Act::Laid } else { Act::Refused };
            assert_eq!(own.clicks(&none, false), Some(act), "{guid}");
            own.goes(None, &none);
        }
        assert!(own.all.len() == 4 && own.all.values().all(|own| *own == 2));
        // The nearest free tile beside a building, as far as the game looks.
        let taken: HashSet<Tile> = (0..9).flat_map(|x| (5..14).map(move |z| [x, z])).collect();
        assert_eq!(own.tile([4.5, 5.2], &taken), [4, 4]);
        assert_eq!(own.tile([4.5, 9.5], &taken), [4, 9]);
        own.goes(Some([4.5, 9.5]), &taken);
        assert_eq!((own.waits.len(), own.says().as_str()), (0, NO_TILE));
    }

    #[test]
    fn it_goes_through_the_points_that_shift_sets() {
        let (mut own, none) = (Streets::default(), HashSet::new());
        own.holds(held(1));
        for (to, many) in [([0.5, 0.5], 1), ([4.5, 0.5], 5), ([4.5, 6.5], 11)] {
            own.goes(Some(to), &none);
            assert_eq!(own.clicks(&none, true), Some(Act::Point));
            assert_eq!(own.waits.len(), many);
        }
        assert_eq!(own.clicks(&none, true), None, "twice at one place");
        // Back to where it is nearer without them, and it still goes through them.
        own.goes(Some([0.5, 6.5]), &none);
        assert!(own.waits.len() == 15 && own.waits.contains(&[4, 0]));
        own.goes_back(&none, false);
        assert!(own.from == Some([4, 0]) && own.points.len() == 1);
        let mut again = own.clone();
        again.goes_back(&none, true);
        assert!(!again.is_pulled() && again.waits.is_empty());
        own.goes_back(&none, false);
        assert_eq!((own.from, own.points.len()), (Some([0, 0]), 0));
        own.goes_back(&none, false);
        assert!(!own.is_pulled() && own.all.is_empty());
    }

    #[test]
    fn a_point_loses_no_tile_of_a_quay_and_no_start_of_a_rail() {
        let none = HashSet::new();
        let [mut quay, mut rail] = [Kind::default(), Kind::default()];
        (quay.is_area, rail.is_rail) = (true, true);
        // The rail has no way: its end is taken.
        let wall: HashSet<Tile> = (-4..5).flat_map(|x| (-4..5).map(move |z| [x, z])).collect();
        for (kind, taken, many) in [(quay, &none, 36), (rail, &wall, 1)] {
            let mut own = Streets::default();
            own.holds(Some(Hold { kind: Arc::new(kind), ..held(1).unwrap() }));
            own.goes(Some([5.5, 5.5]), taken);
            own.clicks(taken, true);
            own.goes(Some([0.5, 0.5]), taken);
            own.clicks(taken, true);
            assert!(own.waits.contains(&[5, 5]) && own.waits.len() == many, "{:?}", own.waits);
            own.goes_back(taken, false);
            assert_eq!((own.from, own.points.len()), (Some([5, 5]), 0));
        }
    }

    #[test]
    fn a_scene_keeps_them_where_they_lie() {
        let mut own = Streets { all: [([3, -2], 1), ([-7, 5], 2)].into(), ..Streets::default() };
        for off in [[0.0, 0.0], [0.5, 1.5], [0.25, 0.75]] {
            let laid = own.laid(off);
            assert_eq!(Streets::new(&laid, off).all, own.all);
        }
        own.all = [([0, 0], 1), ([1, 0], 1)].into();
        assert_eq!(shape(&own.all.keys().copied().collect()).len(), 6);
        assert_eq!(own.lines(-1.0, [0.0; 2]).len(), 1);
    }
}
