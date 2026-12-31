//! Which movement of the ground and of the people on it belongs to which way of taking a building
//! apart: app/taking_part.py.
use crate::falling::Landing;
use crate::ground::{self, CALMS, Ground, MOST_FELT, Moves};
use crate::groups::largest;
use crate::leaving::floating::CRASH;
use crate::leaving::gone::SLACK;
use crate::leaving::slammed::{LIFTS, RISES, SLAMMED, SLAMS};
use crate::leaving::{GONE, Kind, Leaving};
use crate::scene::{Scene, fall_time, smooth};
use crate::shape::Way;
use crate::sweep::{FELT, Sweep};

const QUAKING: f64 = 0.3; // the second at which people begin to stumble in an earthquake,
const TOPPLES: f64 = 0.45; // and so hard, of the hardest, hits what brings them down,
const WINDY: f64 = 1.0; // and that at which the storm, the whirlwind or the hole takes them
const BLOWN: f64 = 0.42; // sizes: how far a blast throws the nearest, and up how fast;
const SHOVED: [f64; 2] = [0.12, 0.16]; // the same for the wind of something that crashes down
const TREMBLES: f64 = 0.55; // seconds from one jolt of an earthquake to the next,
const TREMBLING: f64 = 0.35; // and how hard they swing the banners
const LOOSENS: f64 = 0.5; // of its weight: how hard a piece swings them that comes loose on its rope
const HIT: f64 = 0.24; // and for a shell, a bomb or a rock,
const HIT_FELT: f64 = 0.4; // which throws nobody who is farther away
const HITS: usize = 12; // so many blows of them the ground feels

/// (the ground, the people) of the show whose pieces go in those *ways* until it *ends*.
pub fn of(kind: Kind, scene: &Scene, ways: &[Box<dyn Leaving>], ends: f64) -> (Ground, Sweep) {
    let strikes: Vec<Landing> =
        ways.iter().flat_map(|way| way.core().strikes.iter().copied()).collect();
    let starts = || ways.iter().map(|way| way.core().starts);
    let begins = starts().reduce(f64::min).unwrap_or(0.0);
    let middle = [scene.whole.middle()[0], scene.whole.middle()[2]];
    let blown = |begins: f64| {
        let far = BLOWN * scene.size;
        Sweep::Throws { begins, far, up: far, middle, felt: FELT }
    };
    let (moves, sweep) = match kind {
        Kind::Blast => (Moves::Nothing, blown(begins)),
        Kind::Struck => (Moves::Nothing, blown(starts().fold(0.0, f64::max))),
        Kind::Shaken => {
            // With the first heavy blow, not with a tile that falls before.
            let hits = || strikes.iter().filter(|own| own.way.is_none());
            let most = hits().map(|own| own.hard).fold(0.0, f64::max);
            let heavy = hits().filter(|own| own.hard >= TOPPLES * most);
            let falls = heavy.map(|own| own.at).fold(ends, f64::min);
            let ends = ends + CALMS;
            (Moves::Quaking(QUAKING), Sweep::Stumbles { begins: QUAKING, falls, ends })
        }
        Kind::Slammed => {
            let (lifts, rises, slams, hammers) = (LIFTS, RISES, SLAMS, SLAMMED);
            let moves = Moves::Hauled { lifts, rises, slams, hammers };
            (moves, Sweep::Slammed { lifts, rises, slams, hammers })
        }
        Kind::Blown => (Moves::Stormy, Sweep::Swept(WINDY)),
        Kind::Whirled => (Moves::Whirled, Sweep::Whirled(WINDY)),
        Kind::Floating => {
            let falls = fall_time(ground::FLOATS);
            let moves = Moves::Weightless { begins, crash: CRASH, falls };
            (moves, Sweep::Lifted { begins, crash: CRASH })
        }
        Kind::Sucked => (Moves::Sucked, Sweep::Sucked(WINDY)),
        Kind::Swallowed => {
            let heaviest = largest(0..ways.len(), |&way| ways[way].core().weight);
            (heaviest.map_or(Moves::Nothing, Moves::Sagging), Sweep::Slides(begins))
        }
        Kind::Lifted => (Moves::Lifted, Sweep::Raised(WINDY)),
        // What crashes down blows the people around it over.
        Kind::Collapse | Kind::Felled => {
            let hit = largest(&strikes, |hit| hit.hard);
            let sweep = hit.map_or(Sweep::Nobody, |hit| {
                let [far, up] = SHOVED.map(|far| far * scene.size);
                let middle = [hit.place[0], hit.place[2]];
                Sweep::Throws { begins: hit.at, far, up, middle, felt: FELT }
            });
            (Moves::Nothing, sweep)
        }
    };
    // What is taken as the last goes right behind the last of the rest, while one still sees that.
    let fades = ways.iter().map(|way| way.core().starts + GONE * way.core().lasts);
    let goes = match moves {
        Moves::Whirled | Moves::Lifted | Moves::Sucked => fades.reduce(f64::max).unwrap_or(ends),
        _ => ends,
    };
    let feels = if matches!(kind, Kind::Struck) { HITS } else { MOST_FELT };
    (Ground::felt(scene, moves, strikes, goes, feels), sweep)
}

/// The jolts of the ground that banners and plants swing by: when, x, z, and how hard. Of an
/// earthquake from one side and then from another; of what is lifted off where it comes loose.
pub fn trembles(kind: Kind, scene: &Scene, ways: &[Box<dyn Leaving>]) -> Vec<[f64; 4]> {
    if matches!(kind, Kind::Lifted) {
        let loose = |way: &dyn Leaving| {
            let (core, [x, _, z]) = (way.core(), way.core().block.middle());
            [core.starts + SLACK * core.lasts, x, z, LOOSENS * core.weight]
        };
        return ways.iter().map(|way| loose(way.as_ref())).collect();
    }
    if !matches!(kind, Kind::Shaken) {
        return Vec::new();
    }
    let ends = ways.iter().map(|way| way.core().ends).fold(0.0, f64::max);
    let [x, _, z] = scene.whole.middle();
    let many = ((ends - QUAKING) / TREMBLES).max(0.0) as u32;
    let one = |number: u32| {
        let (sine, cosine) = (2.4 * f64::from(number)).sin_cos();
        let far = 0.5 * scene.size;
        let hard = TREMBLING * smooth(f64::from(number + 1) / 4.0);
        [QUAKING + TREMBLES * f64::from(number), x + far * cosine, z + far * sine, hard]
    };
    (0..many).map(one).collect()
}

/// What throws those who stand near where something of a gun, an airship or a volcano hits, before
/// all of the building comes down. *missed*: (when, where) one has hit the ground beside it.
pub fn thrown(
    kind: Kind,
    scene: &Scene,
    ways: &[Box<dyn Leaving>],
    missed: &[(f64, Way)],
) -> Vec<Sweep> {
    if !matches!(kind, Kind::Struck) {
        return Vec::new();
    }
    let strikes = ways.iter().flat_map(|way| way.core().strikes.iter());
    // Of what it flies itself it has the way; what only falls down has none.
    let hits = strikes.filter(|own| own.way.is_some()).map(|own| (own.at, own.place));
    let far = HIT * scene.size;
    hits.chain(missed.iter().copied())
        .map(|(begins, [x, _, z])| Sweep::Throws {
            begins,
            far,
            up: far,
            middle: [x, z],
            felt: HIT_FELT,
        })
        .collect()
}
