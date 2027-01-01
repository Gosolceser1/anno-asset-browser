//! Which way a pulled street takes, tile by tile, and what the data says of each kind of street.
//!
//! Anno 1800, read in its exe on 2026-12-30 (job 227, letter e; each place read again before this
//! was written). `CBuildModeStreet` lays what this gives; 0x140b3e6b0 asks for it at every refresh
//! while the mouse is pulled:
//! - An `IsPlazza` street (quays) fills the whole box between the two tiles (0x140b3ed09).
//! - Any other goes by the route finder of the island, 0x141c00590, from the first tile to that of
//!   the mouse, inside the box of both and `Smart::margin` tiles around it (0x140b3ee08). A step
//!   costs `Smart::step` and |x - to.x| * a + |z - to.z| * b (0x141c00e4d to 0x141c00eb6), x and z
//!   those of the tile that is left; a and b go by the direction of the step (0x141c007dc to
//!   0x141c0087a): 0 for a step nearer to the end, else 1 for one of them and `Smart::weight` for
//!   the other. Which is which says where the bend lies: by 0x140b3ee90 x has the large one when
//!   the street begins along x. The note of job 227 had these two the other way round.
//! - Where there is no way it is a line with one bend, over all that is there (0x140b3f020); what
//!   may not be laid is left out after that, tile by tile.
//! - It begins along z when the mouse is farther off along z, along x when it is farther off along
//!   x; from `StreetMaxRoadTurnPoint` tiles on that does not change any more (0x140b3d1e8).
//! - `SmartStreetDraw` keeps the way that was pulled so far up to its last bend (0x140b3f1a0), and
//!   goes on from there: `Way::goes`.
//!
//! What may be laid over which street: `StreetFeature/OverbuildableBy` (0x140c83830), by the
//! `OverbuildRule` of both. NOT asked here: crossings with rails and canals, which the game makes by
//! itself, and a street of a better `Quality` over one that the table does not name (0x140b3cde0).
//! Anno 117 has another tool: `street_way_117`. Where neither is readable the street goes where the
//! mouse goes.
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::sync::Arc;

use anno_files::assets::{self, Reading, Wanted};
use anno_files::catalogue::sources;
use anno_files::cfg::Node;
use anno_files::facts::{self, Price};
use anno_files::game::{Game, Which};
use anno_files::program::Program;

use super::street_way_117::Right;
use crate::streets::Streets;

/// On the map, x and z.
pub type Tile = [i32; 2];

/// OURS: a pull to the horizon goes no farther than this, or it would search the whole map.
const FAR: i32 = 150;

/// A kind of street.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kind {
    pub guid: i64,
    pub name: String,
    /// `IsPlazza`: it is pulled as an area.
    pub is_area: bool,
    /// Built by the tool for rails, which knows no line with one bend and keeps no way.
    pub is_rail: bool,
    /// The picture has no piece for it: the game itself draws nothing, like the ground under a
    /// bridge (`quay_1800::streets`), or it is no street, like the walls and hedges of Anno 117.
    pub is_unseen: bool,
    /// `OverbuildRule`.
    rule: String,
}

/// The numbers of the tool.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Smart {
    /// `StreetMaxRoadTurnPoint`.
    turn_point: i32,
    /// `SmartStreetDraw`: `MinimumNewTiles`, `MaximumStreetTileSaved`, `MaxDistToKeepCursor`.
    new_tiles: i32,
    saved: i32,
    keeps: i32,
    /// `EnableSmartStreetDraw`.
    is_on: bool,
    /// Of the exe: so far from the mouse the tile may be that is taken.
    pub reach: f64,
    margin: i32,
    step: u64,
    weight: u64,
}

/// What a game says of all its streets.
#[derive(Debug, Default)]
pub struct Kinds {
    all: HashMap<i64, Arc<Kind>>,
    /// Which rule may be laid over which: the one there, the new one.
    over: HashSet<(String, String)>,
    /// None: not read, or this game has another tool.
    pub smart: Option<Smart>,
    /// The same of Anno 117.
    pub right: Option<Right>,
    /// What one of them costs.
    pub prices: HashMap<i64, Price>,
    /// It is paid by its steps, as in Anno 117, and not by its tiles.
    pub by_steps: bool,
}

/// Loads how far off the tile may be, for the question at 0x140b3d191 (Anno 1800, `vt33` of the
/// tool, which follows the mouse).
const REACH: (u64, &str) =
    (0x1_40B3_D00C, "f3 0f 10 05 ?? ?? ?? ?? 89 45 af f3 0f 10 7d af f3 0f 11 45");
/// Takes the margin off the smaller x (Anno 1800, the box of the route finder).
const MARGIN: (u64, &str) = (0x1_40B3_EE15, "41 83 c1 ?? 45 8b 5f 04 49 8b cf");
/// Writes the first of the four large weights (Anno 1800, the route finder).
const WEIGHT: (u64, &str) = (0x1_41C0_0800, "c7 45 48 ?? ?? ?? ?? c7 45 4c");
/// Adds what a step costs (the same function).
const STEP: (u64, &str) = (0x1_41C0_0E88, "41 81 c4 ?? ?? ?? ?? 44 03 e1 45 0f af e6");

fn below<'a>(node: &'a Node, path: &[&str]) -> Option<&'a Node> {
    path.iter().try_fold(node, |own, name| own.child(name))
}

/// The elements that the defaults of a game give for *name*: for the asset itself, and for what is
/// put into a new container of it.
fn usual<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    usual_in(node, "defaultvalues", name)
}

fn usual_in<'a>(node: &'a Node, group: &str, name: &str) -> Option<&'a Node> {
    let is_it = |own: &&Node| own.name == group;
    let own = || node.children.iter().filter(is_it).find_map(|own| own.child(name));
    own().or_else(|| node.children.iter().find_map(|own| usual_in(own, group, name)))
}

impl Smart {
    fn read(game: &Game, own: &[&Node]) -> Option<Self> {
        let number = |path: &[&str], name: &str| {
            own.iter().find_map(|own| Some(below(own, path)?.number(name)? as i32))
        };
        let program = Program::open(&game.exe()).ok()?;
        let whole = |(at, code): (u64, &str), place: usize| {
            let own = program.located(at, code)?.1;
            Some(i32::from_le_bytes(own.get(place..place + 4)?.try_into().ok()?))
        };
        let (at, code) = program.located(REACH.0, REACH.1)?;
        let far = i32::from_le_bytes(code.get(4..8)?.try_into().ok()?);
        let reach = program.exactly::<4>((at + 8).checked_add_signed(far.into())?)?;
        let margin = *program.located(MARGIN.0, MARGIN.1)?.1.get(3)? as i8;
        let smart = ["smartstreetdraw"];
        Some(Self {
            turn_point: number(&[], "streetmaxroadturnpoint")?,
            new_tiles: number(&smart, "minimumnewtiles")?,
            saved: number(&smart, "maximumstreettilesaved")?,
            keeps: number(&smart, "maxdisttokeepcursor")?,
            is_on: number(&smart, "enablesmartstreetdraw")? != 0,
            reach: f32::from_le_bytes(reach).into(),
            margin: -i32::from(margin),
            step: whole(STEP, 3)?.try_into().ok()?,
            weight: whole(WEIGHT, 3)?.try_into().ok()?,
        })
    }
}

impl Kinds {
    /// Err: what of the game was not readable. What only the way needs is told in the log.
    pub fn read(game: &Game) -> Result<Self, String> {
        let from = sources(game.which);
        let raw = game.bytes(from.assets)?;
        let wanted = Wanted::new(b"", b"<Street>\n<GUIConfig>").ok_or("no tags")?;
        let all = assets::entries(&raw, &wanted, Reading::Bytes);
        let all = all.ok_or_else(|| format!("{}: not readable", from.assets))?;
        let node = |own: &assets::Entry| {
            let text = String::from_utf8_lossy(&raw[own.start as usize..own.end as usize]);
            Node::read(&text)
        };
        let is_street = |own: &assets::Entry| {
            let own = own.template_start as usize..own.template_end as usize;
            raw[own] == *b"Street"
        };
        let bases: HashMap<i64, i64> = all.iter().map(|own| (own.guid, own.base)).collect();
        let streets: HashMap<i64, Node> = all
            .iter()
            .filter(|own| own.tags & 1 != 0 || is_street(own))
            .map(|own| (own.guid, node(own)))
            .collect();
        // Which of all inherit from a street, though they say nothing of it themselves.
        let line = |guid: i64| {
            let mut line = vec![guid];
            while let Some(&next) = bases.get(&line[line.len() - 1])
                && next > 0
                && !line.contains(&next)
            {
                line.push(next);
            }
            line
        };
        let told = |why: &String| crate::journal::tells(&format!("NOT FOUND, no street: {why}"));
        let pieces = Streets::read(game).inspect_err(told).ok();
        let has_piece = |guid: i64| {
            let tiles = (0..3).map(|own| ([4 * own + 2, 2], guid)).collect();
            let laid = pieces.as_ref().map(|own| own.lay(&tiles, game));
            laid.is_some_and(|own| !own.flats.is_empty() || !own.stands.is_empty())
        };
        let mut found = Self::default();
        for &guid in bases.keys() {
            let line = line(guid);
            let its: Vec<&Node> = line.iter().filter_map(|own| streets.get(own)).collect();
            if its.is_empty() {
                continue;
            }
            let says = |group: &str, name: &str| {
                let own = its.iter().filter_map(|own| below(own, &["values", group]));
                let mut own = own.map(|own| own.value(name).trim().to_owned());
                own.find(|own| !own.is_empty()).unwrap_or_default()
            };
            let rule = Some(says("street", "overbuildrule")).filter(|own| !own.is_empty());
            let kind = Kind {
                guid,
                name: says("standard", "name"),
                is_area: says("street", "isplazza") == "1",
                is_rail: says("constructable", "constructionmode") == "Railway",
                is_unseen: !has_piece(guid),
                // What the list of the game's own names begins with.
                rule: rule.unwrap_or_else(|| "Default".into()).to_lowercase(),
            };
            found.all.insert(guid, Arc::new(kind));
        }
        found.by_steps = game.which == Which::Anno117;
        let guids: Vec<i64> = found.all.keys().copied().collect();
        found.prices = facts::prices(game, &guids).unwrap_or_else(|why| {
            crate::journal::tells(&format!("NOT FOUND: what a street costs: {why}"));
            HashMap::new()
        });
        let usuals = game.bytes(from.properties)?;
        let usuals = Node::read(&String::from_utf8_lossy(&usuals));
        if game.which == Which::Anno117 {
            let tool = usual(&usuals, "meshgraphstyle").and_then(|own| own.child("connectiontool"));
            let program = Program::open(&game.exe()).ok();
            found.right = program.zip(tool).and_then(|(exe, tool)| Right::read(&exe, tool));
            if found.right.is_none() {
                crate::journal::tells(
                    "NOT FOUND: how a pulled street finds its way (ConnectionTool)",
                );
            }
            return Ok(found);
        }
        let over = usual(&usuals, "streetfeature").and_then(|own| own.child("overbuildableby"));
        for own in over.into_iter().flat_map(|own| &own.children) {
            let may = own.children.iter().filter(|new| new.text.trim() != "0");
            found.over.extend(may.map(|new| (own.name.clone(), new.name.clone())));
        }
        let of_it = all.iter().filter(|own| own.tags & 2 != 0).map(node).collect::<Vec<_>>();
        let own = of_it.iter().filter_map(|own| below(own, &["values", "guiconfig"]));
        let inside = usual_in(&usuals, "defaultcontainervalues", "guiconfig");
        let own: Vec<&Node> = own.chain(usual(&usuals, "guiconfig")).chain(inside).collect();
        found.smart = Smart::read(game, &own);
        if found.smart.is_none() {
            crate::journal::tells("NOT FOUND: how a pulled street finds its way (GUIConfig, exe)");
        }
        Ok(found)
    }

    #[cfg(test)]
    pub fn kinds(&self) -> impl Iterator<Item = &Arc<Kind>> {
        self.all.values()
    }

    pub fn of(&self, guid: i64) -> Option<&Arc<Kind>> {
        self.all.get(&guid)
    }

    /// Whether *new* may be laid where a street of the kind *there* lies.
    pub fn may_be_over(&self, there: i64, new: &Kind) -> bool {
        there == new.guid
            || self.all.get(&there).is_some_and(|own| {
                self.over.iter().any(|(old, over)| *old == own.rule && *over == new.rule)
            })
    }
}

/// What lies on a tile, for the way of a street.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Free,
    /// A street that it may go along.
    Street,
    Blocked,
}

fn away(a: Tile, b: Tile) -> i32 {
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs()
}

/// All tiles of the box between the two; the game takes them in another order, which nobody sees.
fn area(from: Tile, to: Tile) -> Vec<Tile> {
    let ends = [0, 1].map(|axis| from[axis].min(to[axis])..=from[axis].max(to[axis]));
    let [x, z] = ends;
    z.flat_map(|z| x.clone().map(move |x| [x, z])).collect()
}

/// The line with one bend, along z first or along x.
pub fn bent(from: Tile, to: Tile, is_z_first: bool) -> Vec<Tile> {
    let (mut at, mut all) = (from, vec![from]);
    let order = if is_z_first { [1, 0] } else { [0, 1] };
    while let Some(axis) = order.into_iter().find(|&axis| at[axis] != to[axis]) {
        at[axis] += (to[axis] - at[axis]).signum();
        all.push(at);
    }
    all
}

/// Steps along +x, -x, +z and -z, as 0x1451e3230 has them.
pub const STEPS: [Tile; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

/// The way of the route finder from the one to the other, both with it. None: there is none.
fn route(
    smart: &Smart,
    (from, to): (Tile, Tile),
    is_z_first: bool,
    ground: &impl Fn(Tile) -> Ground,
) -> Option<Vec<Tile>> {
    // As the game has it, the last row and column of the larger side do not belong to it.
    let least = [0, 1].map(|axis| from[axis].min(to[axis]) - smart.margin);
    let size = [0, 1].map(|axis| (from[axis] - to[axis]).abs() + 2 * smart.margin);
    let place = |own: Tile| {
        let [x, z] = [0, 1].map(|axis| own[axis] - least[axis]);
        let is_in = (0..size[0]).contains(&x) && (0..size[1]).contains(&z);
        is_in.then(|| (z * size[0] + x) as usize)
    };
    let (of_x, of_z) = if is_z_first { (1, smart.weight) } else { (smart.weight, 1) };
    let is_nearer = |step: Tile| (0..2).any(|axis| step[axis] * (to[axis] - from[axis]) > 0);
    let weights = STEPS.map(|step| match (step[0] != 0, is_nearer(step)) {
        (true, true) => [0, of_z],
        (true, false) => [of_x, of_z],
        (false, true) => [of_x, 0],
        (false, false) => [of_x, of_z],
    });
    let mut costs: Vec<Option<(u64, Tile)>> = vec![None; (size[0] * size[1]) as usize];
    costs[place(from)?] = Some((0, from));
    let ahead = |own: Tile| away(own, to) as u64 * smart.step;
    let mut open = BinaryHeap::from([Reverse((ahead(from), 0_u64, 0_u32, from))]);
    let mut many = 0;
    while let Some(Reverse((_, cost, _, at))) = open.pop() {
        if at == to {
            let (mut all, mut at) = (vec![to], to);
            while at != from {
                at = costs[place(at)?]?.1;
                all.push(at);
            }
            all.reverse();
            return Some(all);
        }
        if costs[place(at)?].is_some_and(|own| own.0 < cost) {
            continue; // a cheaper way to it was found since
        }
        let far = [0, 1].map(|axis| u64::from(at[axis].abs_diff(to[axis])));
        for (step, weight) in STEPS.into_iter().zip(weights) {
            let next = [at[0] + step[0], at[1] + step[1]];
            let Some(own) = place(next).filter(|_| ground(next) != Ground::Blocked) else {
                continue;
            };
            let cost = cost + smart.step + far[0] * weight[0] + far[1] * weight[1];
            if costs[own].is_none_or(|own| cost < own.0) {
                costs[own] = Some((cost, at));
                many += 1;
                open.push(Reverse((cost + ahead(next), cost, many, next)));
            }
        }
    }
    None
}

/// The way of a street that is being pulled.
#[derive(Clone, Debug, Default)]
pub struct Way {
    /// What stays of it when the mouse goes on: up to before its last bend.
    kept: Vec<Tile>,
    /// Where the mouse was before.
    last: Option<Tile>,
    is_z_first: bool,
}

impl Way {
    /// Another one begins.
    pub fn begins(&mut self) {
        *self = Self::default();
    }

    /// The mouse is at that place of the map; whether the street begins another way for that.
    pub fn points(&mut self, right: Option<&Right>, from: Tile, to: [f64; 2]) -> bool {
        let Some(own) = right.and_then(|own| own.begins_along_z(from, to)) else { return false };
        std::mem::replace(&mut self.is_z_first, own) != own
    }

    /// The same as `goes`, by the rule of the game that was read.
    pub fn runs(
        &mut self,
        kinds: &Kinds,
        kind: &Kind,
        (from, to): (Tile, Tile),
        ground: impl Fn(Tile) -> Ground,
    ) -> Vec<Tile> {
        let Some(right) = &kinds.right else {
            return self.goes(kinds.smart.as_ref(), kind, (from, to), ground);
        };
        let to = [0, 1].map(|axis| to[axis].clamp(from[axis] - FAR, from[axis] + FAR));
        right.goes((from, to), self.is_z_first, ground)
    }

    /// The tiles from the one to the other. *smart*: None, where the game's way is not known: it
    /// goes where the mouse went.
    pub fn goes(
        &mut self,
        smart: Option<&Smart>,
        kind: &Kind,
        (from, to): (Tile, Tile),
        ground: impl Fn(Tile) -> Ground,
    ) -> Vec<Tile> {
        let to = [0, 1].map(|axis| to[axis].clamp(from[axis] - FAR, from[axis] + FAR));
        let Some(smart) = smart else { return self.follows(from, to) };
        let far = [0, 1].map(|axis| (from[axis] - to[axis]).abs());
        if far[0].max(far[1]) < smart.turn_point && far[0] != far[1] {
            self.is_z_first = far[0] < far[1];
        }
        if kind.is_area {
            return area(from, to);
        }
        let between = |from: Tile, to: Tile| {
            let own = (from != to).then(|| route(smart, (from, to), self.is_z_first, &ground));
            own.flatten()
        };
        if kind.is_rail {
            return between(from, to).unwrap_or_else(|| vec![from]);
        }
        let or_bent =
            |from, to| between(from, to).unwrap_or_else(|| bent(from, to, self.is_z_first));
        let fresh = or_bent(from, to);
        let is_far = self.last.is_none_or(|own| away(own, to) >= smart.keeps);
        if self.kept.first().is_some_and(|own| *own != from) || is_far || fresh.len() < 4 {
            self.kept.clear();
        }
        let mut own = fresh;
        if smart.is_on && self.kept.len() > 2 {
            let old = self.goes_on(to, or_bent);
            let count = |all: &[Tile]| {
                all.iter().filter(|own| ground(**own) != Ground::Street).count() as i32
            };
            let (new, before) = (count(&own), count(&old));
            // So the exe has it (0x140b3eab8 to 0x140b3eb0f), read twice.
            if before > smart.saved.max(before / 3) + new || new < smart.new_tiles {
                own = old;
            }
        }
        self.last = Some(to);
        self.keeps(&own, &ground);
        own
    }

    /// What was kept, and from its end to the mouse (0x140b3e847 to 0x140b3e99b).
    fn goes_on(&self, to: Tile, between: impl Fn(Tile, Tile) -> Vec<Tile>) -> Vec<Tile> {
        let ends = self.kept.iter().position(|own| *own == to).map_or(self.kept.len(), |at| at + 1);
        let mut all = self.kept[..ends].to_vec();
        let last = self.kept[self.kept.len() - 1];
        if last != to {
            for own in between(last, to) {
                if all.len() > 1 && all[all.len() - 2] == own {
                    all.pop();
                    break;
                }
                all.push(own);
            }
        }
        all
    }

    /// Of that way what lies before its last bend, as far as it is one line without a gap
    /// (0x140b3f1a0).
    fn keeps(&mut self, all: &[Tile], ground: &impl Fn(Tile) -> Ground) {
        self.kept.clear();
        let step = |at: usize| [0, 1].map(|axis| all[at + 1][axis] - all[at][axis]);
        let is_straight = |own: Tile| (own[0] == 0) != (own[1] == 0);
        let turned = |own: Tile| own.map(i32::signum);
        let many = all.len();
        if many < 4 || !is_straight(step(many - 2)) {
            return;
        }
        let last = turned(step(many - 2));
        let mut before = (1..=many - 3).rev().take_while(|&at| {
            let own = step(at);
            own[0] == 0 || own[1] == 0
        });
        let Some(at) = before.find(|&at| turned(step(at)) != last) else { return };
        for &own in &all[..=at] {
            let is_next = self.kept.last().is_none_or(|before| away(*before, own) <= 2);
            if self.kept.contains(&own) || ground(own) == Ground::Blocked || !is_next {
                break;
            }
            self.kept.push(own);
        }
    }

    /// Where the mouse goes, each tile once; back over the last one takes it away again.
    fn follows(&mut self, from: Tile, to: Tile) -> Vec<Tile> {
        if self.kept.first() != Some(&from) {
            self.kept = vec![from];
        }
        let last = self.kept[self.kept.len() - 1];
        for own in bent(last, to, false).into_iter().skip(1) {
            match self.kept.iter().position(|one| *one == own) {
                Some(at) => self.kept.truncate(at + 1),
                None => self.kept.push(own),
            }
        }
        self.kept.clone()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// As Anno 1800 v18 has them.
    pub const SMART: Smart = Smart {
        turn_point: 3,
        new_tiles: 21,
        saved: 6,
        keeps: 4,
        is_on: true,
        reach: 2.0,
        margin: 16,
        step: 0x10000,
        weight: 256,
    };

    pub fn kind(guid: i64, rule: &str) -> Arc<Kind> {
        Arc::new(Kind { guid, rule: rule.into(), ..Kind::default() })
    }

    pub fn kinds(smart: Option<Smart>) -> Kinds {
        let all = [(1, kind(1, "badstreet")), (2, kind(2, "goodstreet"))].into();
        let over = [("badstreet".into(), "goodstreet".into())].into();
        Kinds { all, over, smart, ..Kinds::default() }
    }

    fn is_whole(all: &[Tile]) -> bool {
        all.windows(2).all(|own| away(own[0], own[1]) == 1)
    }

    #[test]
    fn a_street_bends_once_and_begins_where_the_mouse_went_first() {
        let free = |_| Ground::Free;
        let road = kind(1, "");
        for (first, corner) in [([2, 0], [9, 0]), ([0, 2], [0, 6])] {
            let mut way = Way::default();
            way.goes(Some(&SMART), &road, ([0, 0], first), free);
            let own = way.goes(Some(&SMART), &road, ([0, 0], [9, 6]), free);
            assert_eq!(own, bent([0, 0], [9, 6], first[1] > 0), "{first:?}");
            assert!(own.contains(&corner) && own.len() == 16);
        }
    }

    #[test]
    fn it_goes_around_a_building_and_over_it_only_where_there_is_no_way() {
        let wall = |own: Tile| {
            if own[0] == 4 && (-3..=3).contains(&own[1]) { Ground::Blocked } else { Ground::Free }
        };
        let own = route(&SMART, ([0, 0], [8, 0]), false, &wall).unwrap();
        assert!(is_whole(&own) && own.iter().all(|own| wall(*own) == Ground::Free));
        assert_eq!(own.len(), 9 + 8, "the shortest way around it");
        let shut = |own: Tile| if own == [8, 0] { Ground::Blocked } else { Ground::Free };
        assert_eq!(route(&SMART, ([0, 0], [8, 0]), false, &shut), None);
        let own = Way::default().goes(Some(&SMART), &kind(1, ""), ([0, 0], [8, 0]), shut);
        assert_eq!(own, bent([0, 0], [8, 0], false));
        let rail = Kind { is_rail: true, ..Kind::default() };
        let own = Way::default().goes(Some(&SMART), &rail, ([0, 0], [8, 0]), shut);
        assert_eq!(own, [[0, 0]], "rails have no line over what stands there");
    }

    #[test]
    fn a_pulled_street_keeps_its_bends() {
        let free = |_| Ground::Free;
        let (mut way, road) = (Way::default(), kind(1, ""));
        let pulls = |way: &mut Way, all: &mut dyn Iterator<Item = Tile>| {
            all.map(|to| way.goes(Some(&SMART), &road, ([0, 0], to), free)).last().unwrap()
        };
        pulls(&mut way, &mut (1..=5).map(|x| [x, 0]));
        let one = pulls(&mut way, &mut (1..=5).map(|z| [5, z]));
        assert_eq!(way.kept, [[0, 0], [1, 0], [2, 0], [3, 0], [4, 0]]);
        // Both halves have the tile where they join (`Streets::looks` lays it once).
        let mut one = one;
        one.dedup();
        assert_eq!(one, bent([0, 0], [5, 5], false));
        let two = pulls(&mut way, &mut (6..=9).map(|x| [x, 5]));
        assert!(two.contains(&[5, 0]) && two.contains(&[9, 5]), "{two:?}");
        // A jump of the mouse forgets it.
        let far = pulls(&mut way, &mut [[0, 9]].into_iter());
        assert_eq!(far, bent([0, 0], [0, 9], true));
    }

    #[test]
    fn an_area_is_filled_and_without_a_rule_it_follows_the_mouse() {
        let free = |_| Ground::Free;
        let quay = Kind { is_area: true, ..Kind::default() };
        let own = Way::default().goes(Some(&SMART), &quay, ([2, 1], [0, 3]), free);
        assert_eq!(own.iter().collect::<HashSet<_>>().len(), 9);
        let (mut way, road) = (Way::default(), kind(1, ""));
        for to in [[2, 0], [2, 2], [1, 2]] {
            way.goes(None, &road, ([0, 0], to), free);
        }
        let own = way.goes(None, &road, ([0, 0], [2, 2]), free);
        assert_eq!(own, [[0, 0], [1, 0], [2, 0], [2, 1], [2, 2]], "back over the last one");
    }

    #[test]
    fn the_better_street_goes_over_the_other_and_not_back() {
        let all = kinds(None);
        let [one, two] = [1, 2].map(|own| all.of(own).unwrap().clone());
        assert!(all.may_be_over(1, &two) && all.may_be_over(1, &one));
        assert!(!all.may_be_over(2, &one) && !all.may_be_over(9, &one));
    }

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn each_game_tells_of_its_streets() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let clock = std::time::Instant::now();
            let own = Kinds::read(&game).unwrap();
            let is_1800 = game.which == Which::Anno1800;
            println!(
                "{:?}: {} in {:.1?}, {:?}",
                game.which,
                own.all.len(),
                clock.elapsed(),
                own.smart
            );
            println!("  over: {:?}", own.over);
            assert_eq!(own.smart, is_1800.then_some(SMART));
            let right = super::super::street_way_117::tests::RIGHT;
            assert_eq!(own.right, (!is_1800).then_some(right));
            let many = |is: fn(&Kind) -> bool| own.all.values().filter(|own| is(own)).count();
            println!("  {} areas, {} rails", many(|own| own.is_area), many(|own| own.is_rail));
            assert!(own.all.len() > 20 && own.over.is_empty() != is_1800);
            let menu = anno_files::build_menu::Menu::read(&game).unwrap();
            let rows = menu.regions.iter().flat_map(super::super::build_menu::rows);
            let is_row = |own: &super::super::build_menu::Branch| {
                own.is == super::super::build_menu::What::Building
            };
            let rows = rows.filter(is_row).map(|own| (own.guid, own.name, own.file));
            let mut rows: Vec<_> = rows.collect();
            rows.sort();
            rows.dedup();
            let (streets, others): (Vec<_>, Vec<_>) =
                rows.into_iter().partition(|row| own.of(row.0).is_some());
            let others: Vec<_> = others.iter().filter(|own| own.2.is_none()).collect();
            println!("  {} streets of the menu: {streets:?}", streets.len());
            println!("  without a file, no street: {others:?}");
            assert!(!streets.is_empty());
        }
    }
}
