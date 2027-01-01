//! Trees on the ground of the scene: the one in hand, the frame that is pulled with it, and what is
//! planted. Which tiles of a frame get one: `brush`.
//!
//! As in Anno 1800 (0x140b40ad0): the button goes down and begins the frame, and where it goes up
//! the trees are planted. A tile is free there where no building, street or tree stands. All trees
//! of a frame are paid at once: whole = (Amount * trees, up to a whole number + ItemsPerCost - 1)
//! / ItemsPerCost (0x140b41378).
//! OURS: right-click takes one tree away; and all of it in Anno 117, whose own tool plants nothing.
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use anno_files::brush::{self as games, Rule};
use anno_files::facts::{self, Price};
use anno_files::game::Game;

use super::acts::Act;
use super::brush;
use super::field::Rect;
use super::group;
use super::plot::{ABOVE, LAID, MAY, MAY_NOT};
use super::street_way::Tile;
use super::streets::{middle, tiles};
use crate::ifo_lines::Colored;
use crate::journal;

/// The middle of each tile in the scene, x and z in quarters of a tile, and which tree it has.
pub type Planted = BTreeMap<[i64; 2], i64>;

/// OURS: that of a session, which a scene has not. The game draws one for each new game.
const SEED: u32 = 1800;
const NO_TILE: &str = "No tree fits there";
const ALL: f64 = 100.0;

/// A kind of tree that can be held.
#[derive(Clone)]
pub struct Hold {
    pub guid: i64,
    pub name: String,
    /// Its files, any of which the game takes.
    pub looks: Vec<String>,
    pub rule: Arc<Rule>,
    /// So many tiles of a hundred get one (`PlantPercent`).
    pub percent: f64,
    /// None: the game has none for it.
    pub price: Option<Price>,
}

/// All kinds of a game.
pub type Woods = Arc<Vec<Hold>>;

/// Those that the tool of the game paints. One is left out, and the log says so, whose region
/// does not tell how dense it stands.
pub fn read(game: &Game) -> Result<Woods, String> {
    let (rule, all) = (Arc::new(Rule::read(game)?), games::trees(game)?);
    let guids: Vec<_> = all.iter().map(|own| own.guid).collect();
    let fails = |why: &String| journal::tells(&format!("NOT FOUND: the prices of trees: {why}"));
    let prices = facts::prices(game, &guids).inspect_err(fails).unwrap_or_default();
    let hold = |own: games::Tree| {
        let games::Tree { guid, name, region, looks, percent, .. } = own;
        let Some(percent) = percent else {
            journal::tells(&format!("NOT PLANTED: {name}: no PlantPercent in {region}"));
            return None;
        };
        let (name, price) = (format!("{name} ({region})"), prices.get(&guid).cloned());
        Some(Hold { guid, name, looks, rule: rule.clone(), percent, price })
    };
    let all: Vec<_> = all.into_iter().filter_map(hold).collect();
    if all.is_empty() {
        return Err("no tree with a density in the game's data".into());
    }
    Ok(Arc::new(all))
}

#[derive(Clone, Default)]
pub struct Trees {
    /// What can be in the hand, and which of them is.
    hand: Option<(Woods, usize)>,
    all: BTreeMap<Tile, i64>,
    /// Where the frame begins.
    from: Option<Tile>,
    over: Option<Tile>,
    waits: Vec<Tile>,
    refused: Vec<Tile>,
}

impl Trees {
    /// *off*: where the middle of the scene lies on the map (`Streets::new`).
    pub fn new(all: &Planted, off: [f64; 2]) -> Self {
        Self { all: tiles(all, off), ..Self::default() }
    }

    /// All that stand there, for the scene.
    pub fn planted(&self, off: [f64; 2]) -> Planted {
        let at = |own: Tile| {
            let [x, z] = middle(own);
            [off[0] - x, z - off[1]].map(|own| (4.0 * own).round() as i64)
        };
        self.all.iter().map(|(own, guid)| (at(*own), *guid)).collect()
    }

    pub fn hold(&self) -> Option<&Hold> {
        self.hand.as_ref().and_then(|(all, at)| all.get(*at))
    }

    /// Which of how many kinds is in the hand.
    pub fn kind(&self) -> (usize, usize) {
        self.hand.as_ref().map_or((0, 0), |(all, at)| (*at, all.len()))
    }

    /// The next kind goes into the hand, or with -1 the one before.
    pub fn next(&mut self, by: i32) {
        if let Some((all, at)) = &mut self.hand {
            *at = (*at as i64 + i64::from(by)).rem_euclid(all.len().max(1) as i64) as usize;
        }
        self.ends();
    }

    /// Something was built on these tiles: its trees are gone. Anno 1800 does so under a street
    /// (0x140c68790 calls 0x140294090, RemoveTreesPermanent, for each tile that is laid); under a
    /// building, and in Anno 117, it is INFERRED.
    pub fn leaves(&mut self, taken: &HashSet<Tile>) {
        self.all.retain(|own, _| !taken.contains(own));
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    pub fn cuts(&mut self, own: &[Tile]) {
        own.iter().for_each(|own| {
            self.all.remove(own);
        });
    }

    /// The ground was read anew: the one in hand stays there.
    pub fn goes_on(&mut self, before: &Self) {
        self.hand.clone_from(&before.hand);
    }

    pub fn holds(&mut self, own: Option<(Woods, usize)>) {
        self.hand = own;
        self.ends();
    }

    /// The frame is not planted.
    pub fn ends(&mut self) {
        self.from = None;
        self.waits.clear();
        self.refused.clear();
    }

    pub fn is_pulled(&self) -> bool {
        self.from.is_some()
    }

    /// The mouse is there; whether the picture changes. *taken*: the tiles of buildings and streets.
    pub fn goes(&mut self, to: Option<[f64; 2]>, taken: &HashSet<Tile>) -> bool {
        let over = to.map(|own| own.map(|own| own.floor() as i32));
        if over == self.over && (over.is_none() || !self.waits.is_empty() || self.is_refused()) {
            return false;
        }
        self.over = over;
        self.looks(taken);
        true
    }

    fn is_refused(&self) -> bool {
        self.waits.is_empty() && !self.refused.is_empty()
    }

    /// Look again which tiles get one.
    pub fn looks(&mut self, taken: &HashSet<Tile>) {
        self.waits.clear();
        self.refused.clear();
        let (Some(hold), Some(to)) = (self.hold(), self.over) else { return };
        let chance =
            |own: Tile| hold.percent >= ALL || hold.rule.is_painted(own, hold.percent, SEED);
        let all = brush::takes(self.from.unwrap_or(to), to, chance);
        // Where one stands already it is not refused: it may be the one just planted.
        let all = all.into_iter().filter(|own| !self.all.contains_key(own));
        let (waits, refused) = all.partition(|own| !taken.contains(own));
        (self.waits, self.refused) = (waits, refused);
    }

    /// The button went down: the frame begins.
    pub fn begins(&mut self, taken: &HashSet<Tile>) {
        self.from = self.over;
        self.looks(taken);
    }

    /// The button went up. None: there was no frame.
    pub fn lets_go(&mut self, taken: &HashSet<Tile>) -> Option<Act> {
        self.from?;
        let guid = self.hold()?.guid;
        let waits = std::mem::take(&mut self.waits);
        let act = if waits.is_empty() { Act::Refused } else { Act::Laid };
        self.all.extend(waits.into_iter().map(|own| (own, guid)));
        self.ends();
        self.looks(taken);
        Some(act)
    }

    /// Take the tree under the mouse away; whether one stood there.
    pub fn takes(&mut self, at: [f64; 2]) -> bool {
        self.all.remove(&at.map(|own| own.floor() as i32)).is_some()
    }

    pub fn within(&self, frame: &Rect) -> Vec<Tile> {
        let is_in = |own: &&Tile| group::is_in(frame, own.map(i64::from));
        self.all.keys().filter(is_in).copied().collect()
    }

    /// What is told of the frame: how many trees, and their price.
    pub fn says(&self) -> String {
        let Some(hold) = self.hold() else { return String::new() };
        let many = self.waits.len() as i64;
        if self.is_refused() {
            return NO_TILE.into();
        }
        if many == 0 {
            return String::new();
        }
        let trees = if many == 1 { "1 tree".into() } else { format!("{many} trees") };
        let price = hold.price.as_ref().filter(|own| own.per > 0);
        let goods = price.into_iter().flat_map(|own| own.goods.iter().map(move |one| (own, one)));
        let paid: Vec<String> = goods
            .filter(|(_, one)| one.2 > 0)
            .map(|(own, one)| format!("{} {}", (one.2 * many + own.per - 1) / own.per, one.1))
            .collect();
        if paid.is_empty() { trees } else { format!("{trees} · {}", paid.join(", ")) }
    }

    /// Lines over the ground. *side*: which way the x of the picture goes on the map.
    pub fn lines(&self, side: f64, off: [f64; 2]) -> Vec<Colored> {
        let at = |[x, z]: [f64; 2]| [(side * (x - off[0])) as f32, ABOVE, (z - off[1]) as f32];
        let mark = |own: &Tile| {
            let [x, z] = own.map(f64::from);
            let ends =
                [[0.5, 0.2], [0.8, 0.5], [0.5, 0.8], [0.2, 0.5]].map(|[a, b]| [x + a, z + b]);
            [0, 1, 1, 2, 2, 3, 3, 0].map(|own| at(ends[own]))
        };
        let new: Vec<_> = self.all.keys().flat_map(mark).collect();
        let of = |all: &[Tile]| all.iter().flat_map(mark).collect();
        let mut found = vec![(LAID, new), (MAY, of(&self.waits)), (MAY_NOT, of(&self.refused))];
        found.retain(|own| !own.1.is_empty());
        found
    }
}
