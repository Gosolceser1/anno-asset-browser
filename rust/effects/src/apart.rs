//! A show that takes a building apart, from the model to the pose of each piece at each second:
//! app/disassembly.py. When all of it has gone or lies in ruins it stays so for a moment; then all
//! of it runs back, quickly. Nothing goes while something still stands on it, unless all of it
//! comes down.
use std::sync::Arc;

use crate::air::{Air, Wave};
use crate::barrage::{Barrage, Cannon};
use crate::clock::{Clock, Times};
use crate::drawn::{Drawn, Draws};
use crate::eruption::{Eruption, Volcano};
use crate::falling::{Landing, landing};
use crate::flight::Flight;
use crate::ground::{self, Ground};
use crate::groups::{AsOne, Beat, Group, Model, Order, Site, largest, turns};
use crate::leaving::{Kind, make};
use crate::manner::Manner;
use crate::pace;
use crate::raid::{Airship, Falling, Raid};
use crate::scene::{Mover, Storey, by_weight, clamped, smooth};
use crate::shape::{HOME, Pose, Turn, UNTURNED, Way, about};
use crate::taking_part;
use crate::targets::on_boxes;
use crate::twister;
use crate::volley::{Shot, Strikes, Volley};
use crate::weights::{self, Key};

const WAITS: f64 = 0.7; // seconds until the first one goes
const SPREAD: f64 = 5.5; // from the first piece's start to the last one's end, at most
const RESTS: f64 = 1.5; // seconds what fell lies there, while the dust settles
const UNDER: f64 = 0.1; // so far under all of it the card cuts nothing yet,
const EMPTY: f64 = 0.15; // seconds the place is empty,
const EMPTY_HOLE: f64 = 0.3; // and while the black hole shuts
const RUNS_BACK: f64 = 0.42; // of the time it took all of it runs back: it is there again,
const BACK: [f64; 2] = [1.8, 5.5]; // but in so many seconds at least and at the most
const SHUTS: f64 = 0.12; // seconds before the end of that it shuts
const BURSTS: f64 = 0.22; // seconds in which the blast goes from the foot to the top
const GIVE_IN: f64 = 0.15; // seconds within which all of them give in
const AT_ONCE: f64 = 0.15; // seconds: what lands sooner after its start does not break by that,
const CRACKS: f64 = 0.12; // and nor does what lands less hard
const CRACKING: f64 = 1.1; // seconds in which cracks run over a piece before it lets go,
const LEAST_CRACKING: f64 = 0.15; // and with fewer nobody would see them
const HOLE_OPENS: f64 = 0.5; // seconds before the first piece goes the black hole opens,
const HOLE_SHUTS: f64 = 0.22; // and so many after the last one it is shut
const HOLE_CLEARS: f64 = 0.6; // so long before the last one is in, the dust hurries after it
const HOLE_WIDE: [f64; 2] = [0.022, 0.06]; // of the model's size: half as wide it is, first and last
const HOLE_BACK: [f64; 3] = [0.1, 0.55, 0.25]; // of the way back: it opens, begins to shut, takes
const HOLE_GLOWS: f64 = 0.3; // of all that it swallows: so much of it makes its disc glow in full
const WIND_COMES: f64 = 0.7; // seconds in which the whirlwind comes, before the first piece goes,
const WIND_GOES: f64 = 0.4; // and the share of the way back in which it goes
const RUMBLES: [f64; 2] = [1.2, 0.5]; // seconds until the ground shakes as hard as it does, and
// before the end from which on it calms down

/// One of the shows: how its pieces go, in which order, how long a heavy one is on its way, how
/// many seconds are between two, how long the first one waits, and how many seconds are at most
/// between the first and the last; what moves in one; whether what has moved is cut off under the
/// ground; how hard the ground shakes all the time, 0 to 1.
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

const fn style(name: &'static str, kind: Kind, order: Order, flight: f64, apart: f64) -> Style {
    let beat = Beat { apart, spread: SPREAD, flight };
    Style { name, kind, order, beat, waits: 0.0, as_one: AsOne::Alone, cut: false, rumbles: 0.0 }
}

impl Style {
    const fn cut(self) -> Self {
        Self { cut: true, ..self }
    }
    const fn within(self, spread: f64) -> Self {
        Self { beat: Beat { spread, ..self.beat }, ..self }
    }
    const fn waits(self, waits: f64) -> Self {
        Self { waits, ..self }
    }
    const fn rumbles(self, rumbles: f64) -> Self {
        Self { rumbles, ..self }
    }
    const fn stacks(self) -> Self {
        Self { as_one: AsOne::Stacks, ..self }
    }

    /// All of it comes down in one go: a lower piece that is gone holds up nothing.
    fn comes_down(&self) -> bool {
        matches!(
            self.kind,
            Kind::Blast | Kind::Collapse | Kind::Felled | Kind::Shaken | Kind::Slammed
        )
    }

    /// How long a piece of that *weight* is on its way.
    fn takes(&self, weight: f64) -> f64 {
        if self.kind == Kind::Felled {
            return self.beat.flight;
        }
        by_weight(self.beat.flight, weight)
    }
}

const fn blast(name: &'static str) -> Style {
    style(name, Kind::Blast, Order::FromTheBlast, 0.0, 0.01).within(BURSTS).cut()
}

/// All of them, as the menu has them.
pub const STYLES: [Style; 18] = [
    blast("Blown up"),
    blast(pace::SLOWLY),
    style("Shaken down by an earthquake", Kind::Shaken, Order::LowAlone, 0.0, 0.0)
        .cut()
        .rumbles(1.0),
    style("Lifted and slammed by gravity", Kind::Slammed, Order::LowAlone, 0.0, 0.0)
        .cut()
        .rumbles(0.5),
    style("Collapsing into a heap", Kind::Collapse, Order::LowAlone, 0.0, 0.01)
        .within(GIVE_IN)
        .cut(),
    style("Felled like a tree", Kind::Felled, Order::LowAlone, 2.7, 0.0).cut(),
    style("Torn away by a storm", Kind::Blown, Order::LightFirst, 1.8, 0.1).waits(1.2).cut(),
    style("Carried off by a whirlwind", Kind::Whirled, Order::LightFirst, 2.6, 0.1),
    style("Losing its weight, then crashing down", Kind::Floating, Order::LightFirst, 0.0, 0.035)
        .within(1.4)
        .cut(),
    style("Into a black hole", Kind::Sucked, Order::LightFirst, 2.1, 0.09),
    style("Swallowed by the ground", Kind::Swallowed, Order::SmallFirst, 4.0, 0.3).stacks().cut(),
    style("Lifted off piece by piece", Kind::Lifted, Order::HighFirst, 1.9, 0.14),
    blast(pace::AROUND),
    blast(pace::THROUGH),
    blast(pace::FIRE).waits(0.85),
    style(pace::SHELLED, Kind::Struck, Order::FromTheBlast, 0.0, 0.0).cut(),
    style(pace::BOMBED, Kind::Struck, Order::FromTheBlast, 0.0, 0.0).cut(),
    style(pace::ERUPTS, Kind::Struck, Order::FromTheBlast, 0.0, 0.0).cut().rumbles(0.35),
];

/// When a piece comes apart in the air, None for not; when it *lands* and how *hard*, at what
/// height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Break {
    pub opens: Option<f64>,
    pub lands: Option<f64>,
    pub hard: f64,
    pub height: f64,
    /// How it is turned when it lands.
    pub turn: Turn,
}

/// What shoots at the building.
enum Fire {
    None,
    Shots(Volley),
    Shells(Barrage),
    Bombs(Raid),
    Rocks(Eruption),
}

/// The black hole of a show: its middle, half of how wide it is, how bright the disc around it
/// glows, 0 to 1, and how many seconds that has turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hole {
    pub middle: Way,
    pub wide: f64,
    pub fed: f64,
    pub clock: f64,
}

/// What the game has to attack a building with; None: it has none, or it is not there.
#[derive(Clone, Copy, Debug, Default)]
pub struct Weapons {
    pub cannon: Option<Cannon>,
    pub airship: Option<Airship>,
    pub volcano: Option<Volcano>,
}

pub struct Apart {
    pub style: Style,
    pub site: Site,
    /// What moves in one, each with its own way.
    pub groups: Vec<Group>,
    pub flight: Flight,
    pub times: Times,
    pub air: Air,
    fire: Fire,
    under_all: f64,
    /// The second of the show at which the first piece goes.
    pub cut_from: f64,
    /// First release in camera seconds for directed damage shots. Convert only once.
    release: Option<f64>,
    /// When the pieces lie still, and when the dust has settled, in real seconds.
    still: f64,
    pub calm: f64,
    /// The heaviest of the groups, and the blow with which it shuts.
    shuts: Option<(usize, Landing)>,
    hangs: bool,
}

/// What each of the *groups* is, with what it stands in one with; *held*: by whom.
fn movers(site: &Site, groups: &[Group], held: &[Vec<usize>], strikes: &Strikes) -> Vec<Mover> {
    let carried = weights::turned_over(held);
    let mut found: Vec<Option<Mover>> = vec![None; groups.len()];
    for own in weights::stacks(held) {
        let Some(stack) = site.joined(groups, &own) else { continue };
        let together: Vec<Group> = own.iter().map(|&number| groups[number].clone()).collect();
        let storeys = site.storeys(&together);
        for &number in &own {
            let group = &groups[number];
            let within = |(_, storey): &(f64, Group)| storey.pieces.contains(&group.number);
            found[number] = Some(Mover {
                number: group.number as f64,
                weight: group.weight,
                block: group.block,
                reach: group.reach,
                stack: stack.block,
                storey: storeys.iter().position(within).unwrap_or(0),
                storeys: storeys
                    .iter()
                    .map(|(foot, own)| Storey { foot: *foot, number: own.number as f64 })
                    .collect(),
                bare: carried[number].is_empty(),
                struck: strikes.get(&number).map(|own| own.1),
            });
        }
    }
    found.into_iter().flatten().collect()
}

/// The points on the walls of each of the *groups*, out of those of each piece.
fn points_of(groups: &[Group], points: Option<&[Vec<Way>]>) -> Vec<Vec<Way>> {
    let Some(points) = points else {
        return on_boxes(&groups.iter().map(|own| own.block).collect::<Vec<_>>());
    };
    let own = |group: &Group| {
        group.pieces.iter().filter_map(|&piece| points.get(piece)).flatten().copied().collect()
    };
    groups.iter().map(own).collect()
}

fn blows(size: f64, kind: Kind, flight: &Flight) -> Air {
    let own = flight.ways.iter().flat_map(|way| way.core().strikes.iter().copied());
    Air::of(size, own.collect()).trembling(taking_part::trembles(kind, &flight.scene, &flight.ways))
}

impl Apart {
    /// The show with that *name* of the *model*; *weapons*: the game's own, *points*: on the walls
    /// of each piece (targets.rs). None for a show that there is not: without an airship no bombs.
    pub fn new(
        name: &str,
        model: &Model,
        manner: &Manner,
        weapons: Weapons,
        points: Option<&[Vec<Way>]>,
    ) -> Option<Self> {
        let cannon = weapons.cannon;
        let style = *STYLES.iter().find(|own| own.name == name)?;
        let site = Site::new(model, manner);
        let groups = site.in_one(site.groups(model), style.as_one);
        let blocks: Vec<_> = groups.iter().map(|own| own.block).collect();
        // What stands on each other is one already in some, and nothing is left that carries another.
        let held = match style.as_one {
            AsOne::Stacks => vec![Vec::new(); blocks.len()],
            _ => weights::carriers(&blocks),
        };
        let first = WAITS.max(style.waits);
        let fire = if groups.is_empty() {
            Fire::None
        } else if name == pace::SHELLED {
            let points = points_of(&groups, points);
            Fire::Shells(Barrage::new(&groups, &held, &site.scene, &points, cannon))
        } else if name == pace::BOMBED {
            let points = points_of(&groups, points);
            Fire::Bombs(Raid::new(&groups, &held, &site.scene, &points, &weapons.airship?))
        } else if name == pace::ERUPTS {
            let points = points_of(&groups, points);
            let volcano = weapons.volcano?;
            Fire::Rocks(Eruption::new(&groups, &held, &site.scene, &points, &volcano))
        } else if name == pace::FIRE {
            let points = points_of(&groups, points);
            Fire::Shots(Volley::new(&site.scene, &points, first, cannon.map(|own| own.angle)))
        } else {
            Fire::None
        };
        let none = Strikes::new();
        let strikes = match &fire {
            Fire::None => &none,
            Fire::Shots(volley) => &volley.strikes,
            Fire::Shells(barrage) => &barrage.strikes,
            Fire::Bombs(raid) => &raid.strikes,
            Fire::Rocks(eruption) => &eruption.strikes,
        };
        let movers = movers(&site, &groups, &held, strikes);
        let starts = starts(&style, &site, &groups, &held, manner, &movers);
        let scene = Arc::new(site.scene.clone());
        let mut ways: Vec<_> = movers
            .iter()
            .zip(starts)
            .enumerate()
            .map(|(number, (mover, starts))| {
                let starts = strikes.get(&number).map_or(starts, |own| own.0);
                make(style.kind, mover, &scene, starts, style.takes(mover.weight))
            })
            .collect::<Option<_>>()?;
        if style.kind == Kind::Swallowed {
            let points = points_of(&groups, points);
            ways.iter_mut().zip(points).for_each(|(way, points)| way.shows(&points));
        }
        let pieces = site.pieces(model, &groups);
        let still = Ground::still(&scene);
        let mut flight = Flight::new(scene.clone(), ways, pieces, still);
        let ends = flight.ways.iter().map(|way| way.core().ends).reduce(f64::max).unwrap_or(WAITS);
        let begins = flight.ways.iter().map(|way| way.core().starts).reduce(f64::min);
        (flight.ground, flight.sweep) = taking_part::of(style.kind, &scene, &flight.ways, ends);
        let missed: Vec<(f64, Way)> = match &fire {
            Fire::Rocks(own) => own
                .rocks
                .iter()
                .filter(|rock| rock.misses)
                .map(|rock| (rock.hits, rock.end))
                .collect(),
            _ => Vec::new(),
        };
        flight.throws = taking_part::thrown(style.kind, &scene, &flight.ways, &missed);
        flight.shakes();
        let ends = if site.uncut.is_empty() { ends } else { ends.max(flight.ground.is_gone()) };
        let empty = if style.kind == Kind::Sucked { EMPTY_HOLE } else { EMPTY };
        // The rest at the end is not shown again when it runs back.
        let falls = flight.ways.iter().any(|way| way.core().stays);
        let last = ends + if falls { ground::CALMS } else { empty };
        let whole = site.scene.whole;
        let hits: Vec<f64> = match &fire {
            Fire::Shells(barrage) => barrage.shells.iter().map(|shell| shell.hits).collect(),
            Fire::Bombs(raid) => raid.bombs.iter().map(|bomb| bomb.hits).collect(),
            Fire::Rocks(eruption) => {
                let all = eruption.rocks.iter().filter(|rock| !rock.misses);
                all.map(|rock| rock.hits).collect()
            }
            _ => Vec::new(),
        };
        let clock =
            Clock::new(&pace::apart(name, &flight.ways, &hits), pace::longer(whole.diagonal()));
        let still = clock.shown(ends);
        let release = match style.name {
            "Blown up" | "Collapsing into a heap" => begins.map(|at| clock.shown(at)),
            _ => None,
        };
        let calm = still + if falls { RESTS } else { 0.0 };
        let returns = still + if falls { RESTS } else { empty };
        let back = (RUNS_BACK * returns).clamp(BACK[0], BACK[1]);
        let heaviest = largest(0..groups.len(), |&own| groups[own].weight);
        let shuts = heaviest.map(|own| {
            let at = returns + back - SHUTS;
            let (block, weight) = (&groups[own].block, groups[own].weight);
            (own, landing(block, at, weight, scene.ground, 1.0))
        });
        Some(Self {
            style,
            air: blows(whole.diagonal(), style.kind, &flight),
            times: Times::new(clock, last, returns, back),
            fire,
            under_all: whole.low[1] - UNDER * scene.size,
            cut_from: begins.unwrap_or(0.0),
            release,
            still,
            calm,
            shuts,
            hangs: pace::hangs(name),
            site,
            groups,
            flight,
        })
    }

    /// How many real seconds all of it takes, with the way back.
    pub fn seconds(&self) -> f64 {
        self.times.ends()
    }

    /// Write down where each piece is after so many real *seconds*.
    pub fn at(&self, seconds: f64, found: &mut Vec<Pose>) {
        match self.times.at(seconds).filter(|_| seconds > 0.0) {
            Some((then, gone)) => self.flight.at(then, gone, found),
            None => {
                found.clear();
                found.resize(self.flight.pieces.len(), HOME);
            }
        }
    }

    /// The height under which nothing of what has moved is drawn, None for no such height. What
    /// stands in the ground stays there for the card (moves.rs): from the first piece on that is
    /// cut off from what goes. Until then the height is under all of it.
    pub fn cut_at(&self, seconds: f64) -> Option<f64> {
        if !self.style.cut || seconds >= self.seconds() {
            return None;
        }
        let goes = self.times.moment(seconds).0 >= self.cut_from;
        Some(if goes { self.site.scene.ground } else { self.under_all })
    }

    /// Where somebody with their *feet* there is, None when they are not moved.
    pub fn push(&self, seconds: f64, feet: Way) -> Option<Pose> {
        let (then, gone) = self.times.at(seconds)?;
        self.flight.push(then, gone, feet, feet)
    }

    /// The waves of the air that are on their way; when it runs back all is still.
    pub fn waves(&self, seconds: f64) -> Vec<Wave> {
        if seconds > self.times.returns {
            return Vec::new();
        }
        self.air.waves(self.times.clock.played(seconds))
    }

    /// The seconds in which cracks run over that *piece*, until it lets go. None: what strikes it
    /// or blows it up does that at once, and nothing cracks before the first of these.
    pub fn cracks(&self, piece: usize) -> Option<[f64; 2]> {
        let cores = || self.flight.ways.iter().map(|way| way.core());
        let shot = cores().flat_map(|own| &own.strikes).filter(|own| own.way.is_some());
        let blown = cores().filter(|own| own.shatters).map(|own| own.starts);
        let first = shot.map(|own| own.at).chain(blown).reduce(f64::min).unwrap_or(0.0);
        let core = self.flight.ways[self.flight.pieces.get(piece)?.way?].core();
        // What only sinks into itself, like the lowest storey, breaks as it is crushed.
        let crushed = || self.breaks(piece)?.lands;
        let goes = core.lets_go.or(core.shatters.then_some(core.starts)).or_else(crushed)?;
        let begins = (goes - CRACKING).max(first);
        (goes - begins >= LEAST_CRACKING).then_some([begins, goes])
    }

    /// How that *piece* breaks, None when it stays whole.
    pub fn breaks(&self, piece: usize) -> Option<Break> {
        let way = &self.flight.ways[self.flight.pieces.get(piece)?.way?];
        let core = way.core();
        let breaks = |hit: &&Landing| {
            hit.way.is_none() && hit.at > core.starts + AT_ONCE && hit.hard > CRACKS
        };
        let opens = core.shatters.then_some(core.starts);
        match core.strikes.iter().find(breaks).filter(|_| core.stays) {
            Some(hit) => {
                let (lands, hard, height) = (Some(hit.at), hit.hard, hit.place[1]);
                let pose = way.at(hit.at);
                let spin = pose.spin.or(core.spin).filter(|_| pose.angle != 0.0);
                let turn = spin.map_or(UNTURNED, |spin| about(spin.axis, pose.angle));
                Some(Break { opens, lands, hard, height, turn })
            }
            None => {
                opens.map(|_| Break { opens, lands: None, hard: 0.0, height: 0.0, turn: UNTURNED })
            }
        }
    }

    /// Do not run back before that second of the show: what fell has to come to rest.
    pub fn lies_until(&mut self, second: f64) {
        let shown = self.times.lies_until(second);
        self.still += shown;
        self.calm += shown;
        if let Some((_, hit)) = &mut self.shuts {
            hit.at += shown;
        }
    }

    /// The group *number* hits others on its way: its *strikes* from when on it falls.
    pub fn meets(&mut self, number: usize, strikes: &[Landing]) {
        if let Some(way) = self.flight.ways.get_mut(number) {
            let core = way.core_mut();
            let free = core.lets_go.unwrap_or(f64::INFINITY);
            core.strikes.retain(|hit| hit.at <= free);
            core.strikes.extend_from_slice(strikes);
        }
        self.air = blows(self.site.scene.whole.diagonal(), self.style.kind, &self.flight);
        self.flight.shakes();
    }

    /// What the group *number* hits after the real second *before* and up to *now*. When it has
    /// run back, all of it shuts with a blow.
    pub fn landings(&self, number: usize, before: f64, now: f64) -> Vec<Landing> {
        let [from, until] =
            [before, now].map(|at| self.times.clock.played(at.min(self.times.returns)));
        let own = self.flight.ways.get(number).map(|way| way.core().strikes.as_slice());
        let hits = own.unwrap_or_default().iter().filter(|hit| from < hit.at && hit.at <= until);
        let shuts = self.shuts.filter(|(own, _)| *own == number).map(|own| own.1);
        let shuts = shuts.filter(|hit| before < hit.at && hit.at <= now);
        hits.copied().chain(shuts).collect()
    }

    /// The shots in the air, None for a show without them.
    pub fn shots(&self, seconds: f64) -> Option<Vec<Shot>> {
        let then = self.times.moment(seconds).0;
        let flies = seconds <= self.times.returns;
        match &self.fire {
            Fire::None | Fire::Bombs(_) | Fire::Rocks(_) => None,
            Fire::Shots(volley) => Some(if flies { volley.at(then) } else { Vec::new() }),
            Fire::Shells(barrage) => Some(if flies { barrage.at(then) } else { Vec::new() }),
        }
    }

    /// The shots that come all together.
    pub fn volley(&self) -> Option<&Volley> {
        if let Fire::Shots(volley) = &self.fire { Some(volley) } else { None }
    }

    /// The black hole: it opens before the first piece goes, grows with what it swallows and shuts
    /// behind the last one. Then it lets all out again.
    pub fn hole(&self, seconds: f64) -> Option<Hole> {
        if !matches!(self.style.kind, Kind::Sucked) || seconds >= self.seconds() {
            return None;
        }
        let (then, gone) = self.times.moment(seconds);
        let ends = self.swallowed()?;
        let open = if seconds > self.times.returns {
            smooth(gone / HOLE_BACK[0]) * (1.0 - smooth((gone - HOLE_BACK[1]) / HOLE_BACK[2]))
        } else {
            let opens = smooth((then - self.cut_from + HOLE_OPENS) / HOLE_OPENS);
            opens * (1.0 - smooth((then - ends) / HOLE_SHUTS))
        };
        let fed = clamped((then - self.cut_from) / (ends - self.cut_from).max(1e-6));
        let wide = (HOLE_WIDE[0] + (HOLE_WIDE[1] - HOLE_WIDE[0]) * fed) * self.site.scene.size;
        (open > 0.0).then(|| Hole {
            middle: self.site.scene.whole.middle(),
            wide: wide * open,
            fed: smooth(fed / HOLE_GLOWS),
            clock: self.times.goes_on(seconds),
        })
    }

    /// The second at which the black hole has the last piece; the ground goes after the building.
    fn swallowed(&self) -> Option<f64> {
        let last = self.flight.ways.iter().map(|way| way.core().ends).reduce(f64::max)?;
        let is_whole = self.site.uncut.is_empty();
        Some(if is_whole { last } else { last.max(self.flight.ground.is_gone()) })
    }

    /// How far the hole has shut then, 0 to 1: the dust that is still outside goes in with it. On
    /// the way back it draws nothing.
    pub fn closes(&self, seconds: f64) -> f64 {
        let is_away = matches!(self.style.kind, Kind::Sucked) && seconds <= self.times.returns;
        let Some(ends) = self.swallowed().filter(|_| is_away) else { return 0.0 };
        let then = self.times.moment(seconds).0;
        smooth((then - ends + HOLE_CLEARS) / (HOLE_CLEARS + HOLE_SHUTS))
    }

    /// What draws the dust along that this show raises.
    pub fn draws(&self) -> Option<Drawn> {
        let by = match self.style.kind {
            Kind::Sucked => Draws::Hole,
            Kind::Whirled => Draws::Whirlwind(1.0),
            _ => return None,
        };
        let scene = &self.site.scene;
        Some(Drawn { by, middle: scene.whole.middle(), size: scene.size, closes: 0.0 })
    }

    /// The clouds of the whirlwind: it comes before the first piece goes and blows itself out while
    /// all comes home.
    pub fn twister(&self, seconds: f64) -> Vec<twister::Cloud> {
        if !matches!(self.style.kind, Kind::Whirled) || seconds >= self.seconds() {
            return Vec::new();
        }
        let (then, gone) = self.times.moment(seconds);
        let shown = smooth((then - self.cut_from + WIND_COMES) / WIND_COMES);
        let clock = self.times.goes_on(seconds);
        twister::clouds(&self.site.scene, clock, shown * (1.0 - smooth(gone / WIND_GOES)), false)
    }

    /// Whether weapons bring it down.
    pub fn is_shot(&self) -> bool {
        !matches!(self.fire, Fire::None)
    }

    /// The second at which the ground begins to swallow it. None: it does not.
    pub fn sinks(&self) -> Option<f64> {
        (self.style.kind == Kind::Swallowed).then_some(self.cut_from)
    }

    /// The second at which it blows up by itself. None: it does not.
    pub fn explodes(&self) -> Option<f64> {
        (self.style.kind == Kind::Blast && !self.is_shot()).then_some(self.cut_from)
    }

    /// The guns that fire at it, with the seconds of the show.
    pub fn barrage(&self) -> Option<&Barrage> {
        if let Fire::Shells(barrage) = &self.fire { Some(barrage) } else { None }
    }

    /// The airship over it, with the seconds of the show.
    pub fn raid(&self) -> Option<&Raid> {
        if let Fire::Bombs(raid) = &self.fire { Some(raid) } else { None }
    }

    /// The volcano behind it, with the seconds of the show.
    pub fn eruption(&self) -> Option<&Eruption> {
        if let Fire::Rocks(eruption) = &self.fire { Some(eruption) } else { None }
    }

    /// Where burning rocks have hit the ground beside the building after the real second *before*
    /// and up to *now*, and half of how thick each is.
    pub fn burnt(&self, before: f64, now: f64) -> Vec<(Way, f64)> {
        let [from, until] =
            [before, now].map(|at| self.times.clock.played(at.min(self.times.returns)));
        let rocks = self.eruption().map_or(&[][..], |own| &own.rocks);
        let hits = rocks.iter().filter(|own| own.misses && from < own.hits && own.hits <= until);
        hits.map(|own| (own.end, own.thick)).collect()
    }

    /// The bombs in the air.
    pub fn bombs(&self, seconds: f64) -> Vec<Falling> {
        let own = self.raid().filter(|_| seconds <= self.times.returns);
        own.map_or(Vec::new(), |own| own.at(self.times.moment(seconds).0))
    }

    /// How hard the ground shakes, 0 to 1.
    pub fn rumbles(&self, seconds: f64) -> f64 {
        let [up, down] = RUMBLES;
        self.style.rumbles * smooth(seconds / up).min(smooth((self.still - seconds) / down))
    }

    /// The share of the show that is over, for a camera that goes along with it.
    pub fn told(&self, seconds: f64) -> f64 {
        if let Some(release) = self.release {
            if seconds <= release {
                return 0.0;
            }
            // Follow the settling dust and hold on the damage for the last third of the rest.
            let end = self.calm - (self.calm - self.still) / 3.0;
            if seconds >= end {
                return 1.0;
            }
            let share = (seconds - release) / (end - release);
            // Open up faster for the blast. Track a collapse through its full descent.
            return if self.style.kind == Kind::Blast {
                share + 0.5 * share * (1.0 - share).powi(2)
            } else {
                share
            };
        }
        self.times.clock.told(seconds, self.still, self.hangs)
    }
}

/// The second at which each of the *groups* goes.
fn starts(
    style: &Style,
    site: &Site,
    groups: &[Group],
    held: &[Vec<usize>],
    manner: &Manner,
    movers: &[Mover],
) -> Vec<f64> {
    let first = WAITS.max(style.waits);
    if let (Some(each), Kind::Collapse) = (manner.floor_by_floor, style.kind) {
        // From the top down.
        let over = |own: &Mover| own.storeys.len().saturating_sub(own.storey + 1) as f64;
        return movers.iter().map(|own| first + each * over(own)).collect();
    }
    let keys: Vec<Key> = groups.iter().map(|own| style.order.key(own, site)).collect();
    let order = if style.comes_down() {
        let mut order: Vec<usize> = (0..groups.len()).collect();
        order.sort_by(|&a, &b| weights::in_turn(&keys[a], &keys[b]));
        order
    } else {
        let blocks: Vec<_> = groups.iter().map(|own| own.block).collect();
        let held = weights::needed(held, &blocks, site.scene.ground);
        weights::in_order(&weights::turned_over(&held), &keys)
    };
    turns(groups, &order, style.beat).into_iter().map(|turn| first + turn).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manner::PLAIN;
    use crate::pushed::{Floors, Stander, push};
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

    #[test]
    fn the_damage_shots_begin_on_the_first_piece_and_hold_until_reversal() {
        all(|model| {
            for name in ["Blown up", "Collapsing into a heap", pace::SLOWLY, pace::AROUND] {
                let mut show = Apart::new(name, model, &PLAIN, Weapons::default(), None).unwrap();
                let first =
                    show.flight.ways.iter().map(|way| way.core().starts).reduce(f64::min).unwrap();
                let at = show.times.clock.shown(first);
                assert!(at > 0.0 && at < show.still);
                if matches!(name, pace::SLOWLY | pace::AROUND) {
                    for time in [0.0, at, show.still] {
                        assert_eq!(
                            show.told(time),
                            show.times.clock.told(time, show.still, show.hangs)
                        );
                    }
                    continue;
                }
                for _ in 0..2 {
                    assert_eq!(show.told(at / 2.0), 0.0);
                    assert_eq!(show.told(at), 0.0);
                    let held = show.calm - (show.calm - show.still) / 3.0;
                    let midway = show.told((at + held) / 2.0);
                    let expected = if name == "Blown up" { 0.5625 } else { 0.5 };
                    assert!((midway - expected).abs() < 1e-9);
                    assert_eq!(show.told(held), 1.0);
                    assert_eq!(show.told(show.times.returns), 1.0);
                    show.lies_until(show.times.returns + 2.0);
                }
            }
        });
    }

    #[test]
    fn every_show_takes_all_away_and_brings_it_home() {
        let of = |wide, high| Block { low: [-wide, -high, -wide], high: [wide, high, wide] };
        let airship = Some(Airship { ship: of(6.0, 3.0), bomb: of(0.1, 0.3) });
        let weapons =
            Weapons { airship, cannon: None, volcano: Some(crate::eruption::tests::VOLCANO) };
        all(|model| {
            let bombed = Apart::new(pace::BOMBED, model, &PLAIN, Weapons::default(), None);
            assert!(bombed.is_none(), "no airship, no bombs");
            for style in STYLES {
                let show = Apart::new(style.name, model, &PLAIN, weapons, None).unwrap();
                let (mut poses, name) = (Vec::new(), style.name);
                show.at(0.0, &mut poses);
                assert!(poses.iter().all(|pose| *pose == HOME), "{name}");
                show.at(show.calm, &mut poses);
                assert!(poses[1..].iter().all(|pose| *pose != HOME), "{name}");
                show.at(show.seconds(), &mut poses);
                assert!(poses.iter().all(|pose| *pose == HOME), "{name}");
            }
            assert!(Apart::new("Melted", model, &PLAIN, Weapons::default(), None).is_none());
        });
    }

    /// The small things go first, and the last jerk pulls the last of the building under the ground.
    #[test]
    fn what_the_ground_swallows_is_seen_until_the_end() {
        all(|model| {
            let show = "Swallowed by the ground";
            let show = Apart::new(show, model, &PLAIN, Weapons::default(), None).unwrap();
            let points = on_boxes(&show.groups.iter().map(|own| own.block).collect::<Vec<_>>());
            let ways = || show.flight.ways.iter().zip(&points);
            let ends = ways().map(|own| own.0.core().ends).fold(0.0, f64::max);
            let highest = |seconds: f64| {
                let high = ways().flat_map(|(way, points)| {
                    let (pose, spin) = (way.at(seconds), way.core().spin.unwrap());
                    points
                        .iter()
                        .map(move |own| own[1] + pose.way[1] + spin.shift(pose.angle, *own)[1])
                });
                high.fold(f64::NEG_INFINITY, f64::max)
            };
            assert!(highest(ends) < 0.0 && highest(ends - 0.25) > 0.0);
            let sizes = show.groups.iter().zip(&show.flight.ways);
            let largest = sizes.max_by(|a, b| a.0.weight.total_cmp(&b.0.weight)).unwrap();
            assert_eq!(largest.1.core().ends, ends);
        });
    }

    /// Bushes under the eaves carry no house: they go before its last piece, and right behind that
    /// the ground does. There is always something of it to be seen until then.
    #[test]
    fn small_things_go_before_the_last_piece_and_the_ground_follows_that_at_once() {
        let bush = |x: f64| Block { low: [x - 0.4, 0.0, -0.4], high: [x + 0.4, 0.7, 0.4] };
        let mut blocks = blocks();
        blocks.extend([-4.1, 3.9, 6.5].map(bush));
        let together: Vec<_> = (0..blocks.len()).map(|own| vec![own]).collect();
        let model = Model {
            blocks: &blocks,
            reaches: &blocks,
            whole: Block { low: blocks[0].low, high: [9.0, 8.0, 9.0] },
            together: &together,
            ground: &BTreeSet::from([0]),
            people: &BTreeSet::new(),
            size: None,
            toward: [0.0, 1.0],
            points: &[],
        };
        let all = [
            "Carried off by a whirlwind",
            "Into a black hole",
            "Lifted off piece by piece",
            "Swallowed by the ground",
        ];
        for name in all {
            let show = Apart::new(name, &model, &PLAIN, Weapons::default(), None).unwrap();
            let opens =
                (0..100).any(|at| show.hole(0.01 * f64::from(at) * show.seconds()).is_some());
            assert_eq!(opens, name == "Into a black hole", "{name}");
            let last = |all: std::ops::Range<usize>| {
                let ends = |piece: usize| {
                    show.flight.ways[show.flight.pieces[piece].way.unwrap()].core().ends
                };
                all.map(ends).fold(0.0, f64::max)
            };
            // The ground swallows those under the eaves together with the house.
            assert!(last(4..7) <= last(1..4), "{name}: a bush is the last");
            if name != "Swallowed by the ground" {
                let core =
                    |piece: usize| show.flight.ways[show.flight.pieces[piece].way.unwrap()].core();
                let fades = (1..7).map(|own| core(own).starts + 0.65 * core(own).lasts);
                let fades = fades.fold(0.0, f64::max);
                assert!((show.flight.ground.ends - fades).abs() < 1e-9, "{name}");
                assert!((1..7).all(|own| core(own).starts < fades), "{name}");
            }
        }
    }

    /// A building falls whether somebody is in it or not, and who stands in it on the ground is
    /// thrown over like the one outside.
    #[test]
    fn a_heap_buries_nobody_who_still_stands() {
        let person = |x: f64| Block { low: [x - 0.3, 0.1, -0.3], high: [x + 0.3, 1.9, 0.3] };
        for many in [0, 2] {
            let mut blocks = blocks();
            blocks.extend([person(0.0), person(6.0)].into_iter().take(many));
            let together: Vec<_> = (0..blocks.len()).map(|own| vec![own]).collect();
            let people: BTreeSet<usize> = (4..blocks.len()).collect();
            let model = Model {
                blocks: &blocks,
                reaches: &blocks,
                whole: Block { low: blocks[0].low, high: [9.0, 8.0, 9.0] },
                together: &together,
                ground: &BTreeSet::from([0]),
                people: &people,
                size: None,
                toward: [0.0, 1.0],
                points: &[],
            };
            let show =
                Apart::new("Collapsing into a heap", &model, &PLAIN, Weapons::default(), None)
                    .unwrap();
            let mut poses = Vec::new();
            show.at(2.4, &mut poses);
            assert!(poses[1..4].iter().all(|pose| *pose != HOME), "{many} people");
            let (then, gone) = show.times.at(2.4).unwrap();
            let calm = show.times.clock.played(show.times.returns);
            let stander = |number: usize| Stander {
                number,
                host: None,
                block: blocks[number],
                gone: [0.0; 3],
                stage: None,
                is_solid: false,
            };
            let all: Vec<_> = people.iter().map(|&own| stander(own)).collect();
            push(
                &show.flight,
                &all,
                &mut Floors::default(),
                [then, gone, calm],
                &mut poses,
                &mut Vec::new(),
            );
            assert!(poses[4..].iter().all(|pose| pose.angle != 0.0), "{:?}", &poses[4..]);
        }
    }

    /// Bushes at the edge of the ground tip over beside their place, they do not fly over it.
    #[test]
    fn an_earthquake_throws_no_bush_away() {
        let bush = |x: f64| Block { low: [x - 0.4, 0.0, -0.4], high: [x + 0.4, 0.7, 0.4] };
        let mut blocks = blocks();
        let first = blocks.len();
        blocks.extend([-8.0, 7.0, 8.5].map(bush));
        let together: Vec<_> = (0..blocks.len()).map(|own| vec![own]).collect();
        let model = Model {
            blocks: &blocks,
            reaches: &blocks,
            whole: Block { low: [-9.0, blocks[0].low[1], -9.0], high: [9.0, 8.0, 9.0] },
            together: &together,
            ground: &BTreeSet::from([0]),
            people: &BTreeSet::new(),
            size: None,
            toward: [0.0, 1.0],
            points: &[],
        };
        let show =
            Apart::new("Shaken down by an earthquake", &model, &PLAIN, Weapons::default(), None)
                .unwrap();
        let mut poses = Vec::new();
        show.at(show.times.returns - 0.1, &mut poses);
        for pose in &poses[first..] {
            let far = pose.way[0].hypot(pose.way[2]);
            assert!(*pose != HOME && far < 2.0, "{pose:?}");
        }
    }

    #[test]
    fn the_black_hole_is_there_from_the_first_piece_to_the_last_and_shuts_twice() {
        let box_at = |x: f64| Block { low: [x, 0.0, 0.0], high: [x + 1.0, 2.0, 1.0] };
        let blocks: Vec<_> = (0..5).map(|own| box_at(f64::from(own) * 1.5)).collect();
        let together: Vec<_> = (0..5).map(|own| vec![own]).collect();
        let model = Model {
            blocks: &blocks,
            reaches: &blocks,
            whole: Block { low: [0.0; 3], high: [7.0, 2.0, 1.0] },
            together: &together,
            ground: &BTreeSet::new(),
            people: &BTreeSet::new(),
            size: None,
            toward: [0.0, 1.0],
            points: &[],
        };
        let of = |name| Apart::new(name, &model, &PLAIN, Weapons::default(), None).unwrap();
        let show = of("Into a black hole");
        let wide = |at: f64| show.hole(at).map_or(0.0, |own| own.wide);
        let ends = show.seconds();
        let is_first = |at: &f64| show.times.moment(*at).0 >= show.cut_from;
        let moments: Vec<f64> = (0..=1000).map(|at| ends * f64::from(at) / 1000.0).collect();
        let first = moments.iter().copied().find(is_first).unwrap();
        assert!(wide(first) > 0.0 && wide(show.still) > wide(first));
        assert!(wide(show.times.returns) < 0.2 * wide(show.still));
        assert!(wide(show.times.returns + 0.3 * (ends - show.times.returns)) > 0.0);
        assert_eq!((wide(ends - 1e-3), wide(ends)), (0.0, 0.0));
        let wind = of("Carried off by a whirlwind");
        assert_eq!(wind.hole(first), None);
        assert!(!wind.twister(wind.still).is_empty() && show.twister(show.still).is_empty());
        assert!(wind.twister(wind.seconds() - 1e-3).is_empty());
    }
}
