//! A show that puts a building together, from the model to the pose of each piece at each second:
//! app/assembly.py. The building leaves its place, the ground stays, and the pieces come one after
//! another and slam into place. Nothing comes before what carries it is there, after a heavy piece
//! there is a longer pause, and what stands gives way a little under each blow.
use std::sync::Arc;

use crate::air::{Air, Wave};
use crate::clock::Clock;
use crate::coming::{self, Comer, Coming, Kind};
use crate::drawn::{Drawn, Draws};
use crate::falling::Landing;
use crate::gives::SETTLED;
use crate::ground::{Ground, Moves};
use crate::groups::{AsOne, Beat, Group, Model, Order, Site, turns};
use crate::manner::Manner;
use crate::pace::{self, Own};
use crate::rise::Rise;
use crate::scene::smooth;
use crate::shape::{HOME, Pose, Way};
use crate::twister;
use crate::weights::{self, Key};

const FLIGHT: f64 = 1.5; // seconds a heavy piece is on its way
const APART: f64 = 0.13; // seconds between two hits, where all take less than those from the
const SPREAD: f64 = 6.0; // first piece's start to the last one's hit, at most
const WIND: [f64; 2] = [0.5, 0.9]; // seconds in which a whirlwind comes and goes
const ENOUGH: f64 = 0.05; // of all that comes: one notices when so much of it is to be seen,
const TIPS: f64 = 0.1; // of the points of a piece: what is higher than these is only a few tips
const WAITS_FOR: f64 = 0.35; // and for so many seconds one does not wait for that
const LEAVES: f64 = 0.35; // seconds in which the building leaves its place, before all else
const GROUND: f64 = 0.8; // seconds in which the ground comes up, when there is nothing else
const RUMBLES: [f64; 2] = [1.2, 0.5]; // seconds until the ground shakes as hard as it does, and
// before the end from which on it calms down

/// One of the shows; see apart::Style.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub name: &'static str,
    kind: Kind,
    order: Order,
    beat: Beat,
    waits: f64,
    as_one: AsOne,
    cut: bool,
    rumbles: f64,
}

const fn style(name: &'static str, kind: Kind, order: Order) -> Style {
    let beat = Beat { apart: APART, spread: SPREAD, flight: FLIGHT };
    Style { name, kind, order, beat, waits: 0.0, as_one: AsOne::Alone, cut: false, rumbles: 0.0 }
}

impl Style {
    const fn takes(self, flight: f64) -> Self {
        Self { beat: Beat { flight, ..self.beat }, ..self }
    }
    const fn apart(self, apart: f64) -> Self {
        Self { beat: Beat { apart, ..self.beat }, ..self }
    }
    const fn within(self, spread: f64) -> Self {
        Self { beat: Beat { spread, ..self.beat }, ..self }
    }
    const fn waits(self, waits: f64) -> Self {
        Self { waits, ..self }
    }
    const fn as_one(self, as_one: AsOne) -> Self {
        Self { as_one, ..self }
    }
    const fn cut(self) -> Self {
        Self { cut: true, ..self }
    }
    const fn rumbles(self, rumbles: f64) -> Self {
        Self { rumbles, ..self }
    }
}

/// All of them, as the menu has them.
pub const STYLES: [Style; 15] = [
    style("From the middle outwards", Kind::FlyIn, Order::Far),
    style("From the outside in", Kind::FlyIn, Order::NearLast),
    style("Floor by floor from the sky", Kind::Drop, Order::Low).apart(0.42).as_one(AsOne::Floors),
    style("Raining down, tumbling", Kind::Rain, Order::ByChance),
    style("Growing out of the ground", Kind::Grow, Order::LargeFirst)
        .takes(4.4)
        .apart(0.35)
        .as_one(AsOne::Stacks)
        .cut(),
    style("Wave from one end to the other", Kind::Wave, Order::Along).apart(0.1),
    style("Whirlwind", Kind::Whirl, Order::Low).takes(2.6),
    style("Orbit, docking one by one", Kind::Orbit, Order::Low).takes(1.8).waits(1.4),
    style("Magnet, floating pieces snap in", Kind::Magnet, Order::Far).takes(0.9).waits(0.8),
    style("Rebuilt from its ruin", Kind::Rebuild, Order::Low)
        .takes(1.9)
        .apart(0.11)
        .waits(0.6)
        .cut(),
    style("Folding up like a pop-up card", Kind::Fold, Order::Low).takes(1.7).apart(0.16),
    style("Clockwork, screwed out of the ground", Kind::Clockwork, Order::Low)
        .takes(5.0)
        .apart(0.0)
        .as_one(AsOne::Storeys)
        .cut()
        .rumbles(0.35),
    style("Explosion running backwards", Kind::Unblast, Order::Low)
        .takes(2.7)
        .apart(0.06)
        .within(3.4),
    style(pace::BLAST, Kind::Blast, Order::Low)
        .takes(1.2)
        .apart(0.07)
        .within(2.7)
        .waits(coming::FIRST),
    style(pace::BLASTS, Kind::Blasts, Order::Low)
        .takes(1.2)
        .apart(0.09)
        .within(4.4)
        .waits(coming::FIRST),
];

pub struct Together {
    pub style: Style,
    pub site: Site,
    /// What comes in one, each with its own way, in the order they come; the ground is the last.
    pub groups: Vec<Group>,
    pub rise: Rise,
    pub clock: Clock,
    pub air: Air,
    /// The explosions that throw it up; most have none.
    pub blasts: Vec<coming::Blast>,
    /// Whether the last of the groups is the ground, and the second until which it is not there.
    grounded: bool,
    rises: f64,
    /// The real second from which on the pieces lie still, and that at which it is over.
    pub calm: f64,
    seconds: f64,
}

/// What comes to the site, all but the ground, in the order it comes, and who carries each.
struct Arrival {
    groups: Vec<Group>,
    ways: Vec<Box<dyn Coming>>,
    held: Vec<Vec<usize>>,
    /// As they were found, for what asks for the last one of several alike.
    own: Vec<Own>,
}

fn comes(
    style: &Style,
    beat: Beat,
    (site, scene): (&Site, &Arc<coming::Site>),
    found: Vec<Group>,
    points: &[Vec<Way>],
) -> Option<Arrival> {
    let blocks: Vec<_> = found.iter().map(|own| own.block).collect();
    let held = weights::carriers(&blocks);
    let keys: Vec<Key> = found.iter().map(|own| style.order.key(own, site)).collect();
    let order = weights::in_order(&held, &keys);
    let turns = turns(&found, &order, beat);
    let takes = |own: &Group| style.kind.takes(beat.flight, own.weight);
    let lasts: Vec<f64> = found.iter().map(takes).collect();
    // Turns are those of the hits: a heavy piece sets off sooner for its longer way.
    let late = (0..found.len()).map(|own| style.waits + lasts[own] - turns[own]);
    let late = late.reduce(f64::max).unwrap_or(0.0);
    let come = |late: f64| -> Option<Vec<Box<dyn Coming>>> {
        let one = |(number, group): (usize, &Group)| {
            let lifts = found[number..].iter().map(|own| own.weight.powi(2)).sum::<f64>().sqrt();
            let comer = comer(group, number, lifts.min(1.0));
            let starts = late + turns[number] - lasts[number];
            coming::make(style.kind, &comer, scene, starts, lasts[number])
        };
        found.iter().enumerate().map(one).collect()
    };
    let mut ways = come(late)?;
    let below = style.kind.from_below();
    if below || style.kind.from_above() {
        // The first of it is seen at once, not after a way in the ground or in the sky, and what
        // one notices comes soon after that: of a field a few stalks are out long before the rest.
        let mut out: Vec<([f64; 2], f64)> = ways
            .iter()
            .zip(&found)
            .map(|(way, own)| {
                let reach = [own.reach.low[1], own.reach.high[1]];
                (way.comes_out(reach, below, bulk(own, points)), own.block.diagonal().powi(2))
            })
            .collect();
        out.sort_by(|one, other| one.0[1].total_cmp(&other.0[1]));
        let enough = ENOUGH * out.iter().map(|own| own.1).sum::<f64>();
        let mut seen = 0.0;
        let noticed = out.iter().find(|own| {
            seen += own.1;
            seen >= enough
        });
        let first = out.iter().map(|own| own.0[0]).fold(f64::INFINITY, f64::min);
        let begins = noticed.map_or(first, |own| first.max(own.0[1] - WAITS_FOR));
        let hidden = if begins.is_finite() { begins - style.waits } else { 0.0 };
        ways = come(late - hidden)?;
    }
    let mut ways: Vec<Option<Box<dyn Coming>>> = ways.into_iter().map(Some).collect();
    let own = ways.iter().flatten().map(|way| {
        let core = way.core();
        // What has set off before that is not seen yet.
        let (starts, hits) = (core.starts.max(0.0), core.hits);
        let lasts = core.starts + core.lasts - starts;
        Own { starts, lasts, hits, ends: way.ends(), weight: core.weight }
    });
    let own = own.collect();
    let mut place = vec![0; found.len()];
    for (at, &number) in order.iter().enumerate() {
        place[number] = at;
    }
    let placed = |number: &usize| held[*number].iter().map(|&other| place[other]).collect();
    Some(Arrival {
        groups: order.iter().map(|&number| found[number].clone()).collect(),
        ways: order.iter().filter_map(|&number| ways[number].take()).collect(),
        held: order.iter().map(placed).collect(),
        own,
    })
}

/// How high all of the *group* is but for a few tips, by the *points* of its pieces. None: it has none.
fn bulk(group: &Group, points: &[Vec<Way>]) -> Option<f64> {
    let own = group.pieces.iter().filter_map(|own| points.get(*own)).flatten();
    let mut heights: Vec<f64> = own.map(|own| own[1]).collect();
    heights.sort_by(|one, other| other.total_cmp(one));
    heights.get((TIPS * heights.len() as f64) as usize).copied()
}

fn comer(group: &Group, storey: usize, lifts: f64) -> Comer {
    let (block, reach) = (group.block, group.reach);
    Comer { number: group.number as f64, weight: group.weight, block, reach, storey, lifts }
}

fn strikes<'a>(ways: impl IntoIterator<Item = &'a Box<dyn Coming>>) -> Vec<Landing> {
    ways.into_iter().flat_map(|way| way.strikes()).collect()
}

impl Together {
    /// Whether it is an explosion that runs backwards.
    pub fn is_backwards(&self) -> bool {
        matches!(self.style.kind, Kind::Unblast)
    }

    /// The show with that *name* of the *model*, None for one that there is not.
    pub fn new(name: &str, model: &Model, manner: &Manner) -> Option<Self> {
        let style = *STYLES.iter().find(|own| own.name == name)?;
        let slower = manner.unhurried;
        let beat = Beat {
            apart: style.beat.apart * slower,
            spread: style.beat.spread * slower,
            ..style.beat
        };
        let site = Site::new(model, manner);
        let alone = site.groups(model);
        let (feet, top) = if style.as_one == AsOne::Storeys {
            let storeys = site.storeys(&alone);
            let tops = storeys.iter().map(|own| own.1.reach.high[1]);
            (storeys.iter().map(|own| own.0).collect(), tops.fold(f64::NEG_INFINITY, f64::max))
        } else {
            (Vec::new(), 0.0)
        };
        let found = site.in_one(alone, style.as_one);
        let (hops, swings) = (manner.hops, manner.swings);
        let scene = Arc::new(coming::Site { scene: site.scene.clone(), hops, swings, feet, top });
        let grounds =
            model.together.iter().filter(|own| own.iter().all(|a| site.uncut.contains(a)));
        let grounds = site.group(model, grounds.flatten().copied().collect());
        let Arrival { mut groups, mut ways, held, own } =
            comes(&style, beat, (&site, &scene), found, model.points)?;
        let hits = strikes(&ways);
        let (grounded, mut rises) = (grounds.is_some(), 0.0);
        if let Some(group) = grounds {
            let comer = comer(&group, 0, 0.0);
            if groups.is_empty() {
                rises = GROUND;
                ways.push(coming::make(Kind::GroundRises, &comer, &scene, 0.0, rises)?);
            } else {
                ways.push(coming::stays(&comer, &scene));
            }
            groups.push(group);
        }
        let ends = ways.iter().map(|way| way.ends().max(way.core().hits + SETTLED));
        let still = ends.reduce(f64::max).unwrap_or(0.0);
        let ground = Ground::new(&scene.scene, Moves::Nothing, hits, still);
        let ends = if site.uncut.is_empty() { still } else { still.max(ground.over()) };
        let size = site.scene.whole.diagonal();
        let clock = Clock::new(&pace::together(name, &own), pace::longer(size)).waits(LEAVES);
        let air = Air::of(size, strikes(&ways));
        let blasts = coming::blasts(style.kind, &scene.scene);
        let pieces = site.pieces(model, &groups);
        let (calm, seconds) = (clock.shown(still), clock.shown(ends));
        let mut rise = Rise::new(scene, ways, &held, pieces, ground);
        if matches!(style.kind, Kind::Whirl) {
            rise.whirls(still);
        }
        let own =
            Self { style, site, groups, rise, clock, air, blasts, grounded, rises, calm, seconds };
        Some(own)
    }

    /// How many real seconds all of it takes.
    pub fn seconds(&self) -> f64 {
        self.seconds
    }

    /// The second of the show at which the last piece is at its place.
    pub fn stands_at(&self) -> f64 {
        self.rise.ways.iter().map(|way| way.core().hits).fold(0.0, f64::max)
    }

    /// Whether all of it is at its place, going from there at the most.
    pub fn is_home(&self, seconds: f64) -> bool {
        !(LEAVES..self.seconds).contains(&seconds)
    }

    /// Write down where each piece is after so many real *seconds*.
    pub fn at(&self, seconds: f64, found: &mut Vec<Pose>) {
        if !self.is_home(seconds) {
            self.rise.at(self.clock.played(seconds), found);
        } else if seconds < LEAVES {
            self.rise.leaves(smooth(seconds / LEAVES), found);
        } else {
            found.clear();
            found.resize(self.rise.pieces.len(), HOME);
        }
    }

    /// The second of the show then; None: all of it is at its place.
    pub fn plays(&self, seconds: f64) -> Option<f64> {
        (!self.is_home(seconds)).then(|| self.clock.played(seconds))
    }

    /// The height under which nothing is drawn that has moved, None for no such.
    pub fn cut_at(&self, seconds: f64) -> Option<f64> {
        let is_cut = self.style.cut && self.clock.played(seconds) > self.rises;
        is_cut.then_some(self.site.scene.ground)
    }

    /// The waves of the air that are on their way: what comes down hard pushes it away.
    pub fn waves(&self, seconds: f64) -> Vec<Wave> {
        self.air.waves(self.clock.played(seconds))
    }

    /// The second of the show at which that *piece* closes up, None when it comes in one.
    pub fn closes(&self, piece: usize) -> Option<f64> {
        let way = self.rise.pieces.get(piece)?.way?;
        let grounds = self.grounded && way + 1 == self.groups.len();
        (!grounds && self.style.kind.in_chunks()).then(|| self.rise.ways[way].core().hits)
    }

    /// What the group *number* hits after the real second *before* and up to *now*.
    pub fn landings(&self, number: usize, before: f64, now: f64) -> Vec<Landing> {
        let [from, until] = [before, now].map(|at| self.clock.played(at));
        let mut hits = strikes(self.rise.ways.get(number));
        hits.retain(|hit| from < hit.at && hit.at <= until);
        hits
    }

    /// How hard the ground shakes all the time, 0 to 1.
    pub fn rumbles(&self, seconds: f64) -> f64 {
        let [up, down] = RUMBLES;
        self.style.rumbles * smooth(seconds / up).min(smooth((self.calm - seconds) / down))
    }

    /// What draws the dust along that this show raises.
    pub fn draws(&self) -> Option<Drawn> {
        let scene = &self.site.scene;
        let is_whirl = matches!(self.style.kind, Kind::Whirl);
        let (by, middle) = (Draws::Whirlwind(-1.0), scene.whole.middle());
        is_whirl.then_some(Drawn { by, middle, size: scene.size, closes: 0.0 })
    }

    /// The clouds of the whirlwind that brings the pieces; it is over soon after the last of them.
    pub fn twister(&self, seconds: f64) -> Vec<twister::Cloud> {
        if !matches!(self.style.kind, Kind::Whirl) || seconds >= self.seconds {
            return Vec::new();
        }
        let goes = smooth((seconds - self.calm + WIND[1]) / WIND[1]);
        let shown = smooth((seconds - LEAVES) / WIND[0]) * (1.0 - goes);
        twister::clouds(&self.site.scene, self.clock.played(seconds), shown, true)
    }

    /// The share of the show that is over, for a camera that goes along with it.
    pub fn told(&self, seconds: f64) -> f64 {
        self.clock.told(seconds, self.calm, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manner::PLAIN;
    use crate::shape::Block;
    use std::collections::BTreeSet;

    /// The ground, two storeys and a roof.
    fn blocks() -> Vec<Block> {
        let block = |low: f64, high: f64, wide: f64| Block {
            low: [-wide, low, -wide],
            high: [wide, high, wide],
        };
        vec![
            block(-0.5, 0.0, 9.0),
            block(0.0, 3.0, 4.0),
            block(3.0, 6.0, 3.9),
            block(6.0, 8.0, 4.2),
        ]
    }

    fn all(ask: impl Fn(&Model)) {
        let (blocks, together) = (blocks(), [0, 1, 2, 3].map(|own| vec![own]));
        let (ground, people) = (BTreeSet::from([0]), BTreeSet::new());
        let whole = Block { low: blocks[0].low, high: [9.0, 8.0, 9.0] };
        ask(&Model {
            blocks: &blocks,
            reaches: &blocks,
            whole,
            together: &together,
            ground: &ground,
            people: &people,
            size: None,
            toward: [0.0, 1.0],
            points: &[],
        });
    }

    /// Nothing is there before the blast, all of it flies up then, and nothing goes into the ground.
    #[test]
    fn an_explosion_throws_all_up() {
        all(|model| {
            for name in [pace::BLAST, pace::BLASTS] {
                let show = Together::new(name, model, &PLAIN).unwrap();
                let (first, many) = (show.blasts[0].at, show.groups.len() - 1);
                assert!(show.blasts.is_sorted_by(|a, b| a.at < b.at), "{name}");
                for (own, way) in show.groups[..many].iter().zip(&show.rise.ways) {
                    let core = way.core();
                    assert!(way.at(first - 0.01).faded == 1.0 && core.lasts >= 0.99, "{name}");
                    assert!(show.blasts.iter().any(|blast| blast.at == core.starts), "{name}");
                    let high = |share: f64| way.at(core.starts + share * core.lasts).way[1];
                    assert!(high(0.5) > high(0.05) && high(0.5) > high(0.95), "{name}");
                    let low = |share| own.block.low[1] + high(share) + 1e-9;
                    assert!((1..20).all(|at| low(f64::from(at) / 20.0) >= 0.0), "{name}");
                }
            }
        });
    }

    /// Nothing that grows out of the ground lets one wait, and nothing is drawn while all of it that
    /// moves in one is still in the ground.
    #[test]
    fn the_first_of_it_comes_out_at_once() {
        all(|model| {
            for style in STYLES.iter().filter(|own| own.kind.from_below()) {
                let show = Together::new(style.name, model, &PLAIN).unwrap();
                let mut poses = Vec::new();
                let mut highest = |seconds: f64| {
                    show.at(seconds, &mut poses);
                    let tops = show.groups.iter().filter(|own| own.number != 0).map(|own| {
                        let (pose, top) = (&poses[own.number], own.reach.high[1]);
                        let top = top + pose.way[1];
                        let is_out = top > 0.0;
                        assert_eq!(pose.faded < 1.0, is_out, "{} {seconds} {top}", style.name);
                        top
                    });
                    tops.fold(f64::NEG_INFINITY, f64::max)
                };
                // A tenth of the first piece, 3 high, is out soon, and not much more at once.
                assert!(highest(LEAVES) < 0.8, "{}", style.name);
                assert!(highest(LEAVES + 0.1) > 0.0, "{}", style.name);
                assert!(highest(LEAVES + 0.45) > 0.25, "{}", style.name);
                assert_eq!(highest(show.seconds() - 1e-6), 8.0, "{}", style.name);
            }
        });
    }

    /// A field lies flat: what falls on it began over the edge of the picture, which was empty for
    /// up to 1.7 s.
    #[test]
    fn what_falls_on_a_flat_thing_is_in_the_picture_at_once() {
        let block = |low: f64, high: f64, at: f64| Block {
            low: [at - 2.0, low, -4.0],
            high: [at + 2.0, high, 4.0],
        };
        let ground = Block { low: [-9.0, -0.5, -9.0], high: [9.0, 0.0, 9.0] };
        let blocks = [ground, block(0.0, 0.4, -5.0), block(0.0, 0.3, 0.0), block(0.0, 0.4, 5.0)];
        let model = Model {
            blocks: &blocks,
            reaches: &blocks,
            whole: Block { high: [9.0, 0.4, 9.0], ..ground },
            together: &[0, 1, 2, 3].map(|own| vec![own]),
            ground: &BTreeSet::from([0]),
            people: &BTreeSet::new(),
            size: None,
            toward: [0.0, 1.0],
            points: &[],
        };
        for style in STYLES.iter().filter(|own| own.kind.from_above()) {
            let show = Together::new(style.name, &model, &PLAIN).unwrap();
            let mut poses = Vec::new();
            let mut lowest = |seconds: f64| {
                show.at(seconds, &mut poses);
                let seen = poses[1..].iter().filter(|own| own.faded < 0.5);
                seen.map(|own| own.way[1]).fold(f64::INFINITY, f64::min)
            };
            let edge = 0.5 * show.site.scene.size;
            assert!(lowest(LEAVES + 0.25) < edge, "{}", style.name);
        }
        // One stalk in the middle, which is out long before the rest: one does not wait for that.
        let stalk = Block { low: [-0.1, 0.0, -0.1], high: [0.1, 2.0, 0.1] };
        let blocks = [blocks[0], blocks[1], stalk, blocks[3]];
        let whole = Block { high: [9.0, 2.0, 9.0], ..ground };
        let model = Model { blocks: &blocks, reaches: &blocks, whole, ..model };
        for style in STYLES.iter().filter(|own| own.kind.from_below()) {
            let show = Together::new(style.name, &model, &PLAIN).unwrap();
            let mut poses = Vec::new();
            show.at(LEAVES + WAITS_FOR + 0.1, &mut poses);
            assert!([1, 3].iter().any(|own| poses[*own].faded < 0.5), "{}", style.name);
        }
    }

    /// Stalks of a field are high in one place only: what one notices is the rest.
    #[test]
    fn a_few_tips_are_not_the_bulk() {
        let piece =
            |high: f64| (0..20).map(move |own| [0.0, if own == 0 { high } else { 0.2 }, 0.0]);
        let points = [Vec::new(), piece(2.0).collect(), piece(0.2).collect()];
        let block = Block { low: [0.0; 3], high: [1.0, 2.0, 1.0] };
        let group = |pieces: &[usize]| Group {
            pieces: pieces.to_vec(),
            number: pieces[0],
            weight: 1.0,
            block,
            reach: block,
        };
        assert_eq!(bulk(&group(&[1]), &points), Some(0.2));
        assert_eq!(bulk(&group(&[1, 2]), &points), Some(0.2));
        assert_eq!(bulk(&group(&[0]), &points), None);
        assert_eq!(bulk(&group(&[1]), &[]), None);
    }

    #[test]
    fn every_show_ends_with_all_in_place() {
        all(|model| {
            for style in STYLES {
                let show = Together::new(style.name, model, &PLAIN).unwrap();
                let (mut poses, name) = (Vec::new(), style.name);
                show.at(0.0, &mut poses);
                assert!(poses.iter().all(|pose| *pose == HOME), "{name}");
                // The ground stays, and the building goes softly.
                show.at(0.5 * LEAVES, &mut poses);
                let faded: Vec<_> = poses.iter().map(|pose| pose.faded).collect();
                assert_eq!(faded, [0.0, 0.5, 0.5, 0.5], "{name}");
                show.at(LEAVES, &mut poses);
                assert!(poses[1..].iter().all(|pose| *pose != HOME), "{name}");
                assert_eq!(poses[0], HOME, "{name}");
                show.at(show.seconds() - 1e-6, &mut poses);
                let near = |pose: &Pose| pose.way.iter().all(|way| way.abs() < 0.01);
                assert!(poses.iter().all(near), "{name}");
                assert_eq!(show.closes(0), None, "{name}");
            }
            assert!(Together::new("Melted", model, &PLAIN).is_none());
        });
    }
}
