//! When the time of a show slows down or speeds up, as the director of a film would have it: once,
//! for the one large moment, before the blow and not during it. The blow comes at full speed, and
//! for a blink all is slower: app/effect_pace.py. The shows that are not here keep an even beat on
//! purpose: a wave, a machine, a card that opens.
use crate::groups::largest;
use crate::leaving::Leaving;
use crate::leaving::slammed::{LIFTS, RISES};

const HOLDS: f64 = 0.35; // so fast time runs after a blow, for all to feel it: it never stands
const BRAKES: f64 = 0.09; // seconds in which it gets so slow,
const STARTS: f64 = 0.28; // and as fast as before
const LIGHT: f64 = 0.03; // seconds all is slow after a light blow,
const HARDEST: f64 = 0.13; // and the hardest
const HOUSE: f64 = 6.0; // the diagonal of a house, whose time is as it is; a larger one
const LONGEST: f64 = 1.5; // takes longer, but no more than so many times as long
/// Of the first shell: seconds from its hit, and how fast time runs then.
const GOES_IN: [[f64; 2]; 6] =
    [[-1.05, 1.0], [-0.68, 0.2], [-0.17, 0.2], [-0.12, 0.07], [0.09, 0.07], [0.24, 1.0]];
const BALANCE: f64 = 0.16; // radians: a building that falls over has passed its balance

pub const AROUND: &str = "Blown up, bullet time: once around it";
pub const THROUGH: &str = "Blown up, bullet time: flown through";
pub const FIRE: &str = "Blown up, bullet time: under fire";
pub const SHELLED: &str = "Shelled from far away";
pub const BOMBED: &str = "Bombed from an airship";
pub const ERUPTS: &str = "Under an erupting volcano";
pub const BLAST: &str = "Out of an explosion";
pub const BLASTS: &str = "Blast after blast";
pub const SLOWLY: &str = "Blown up in slow motion";

/// (when so many seconds of the show have played, how many times as fast it runs then).
pub type Knot = [f64; 2];

/// What the pace asks of something that comes or goes.
#[derive(Clone, Copy, Debug)]
pub struct Own {
    pub starts: f64,
    pub lasts: f64,
    pub hits: f64,
    pub ends: f64,
    pub weight: f64,
}

/// How many times as long it all takes in a model with that diagonal as in a house, by the square
/// root of its size, as films of small models are slowed down.
pub fn longer(size: f64) -> f64 {
    (size / HOUSE).sqrt().clamp(1.0, LONGEST)
}

/// Whether the camera waits for the slow motion of that show.
pub fn hangs(name: &str) -> bool {
    [SLOWLY, AROUND, THROUGH, FIRE].contains(&name)
}

/// When *at* seconds have played time has braked to *pace*; it *lasts* so for so many real ones,
/// and needs *starts* to run as always.
fn slow(at: f64, pace: f64, lasts: f64, brakes: f64, starts: f64) -> [Knot; 4] {
    let (ends, half) = (at + lasts * pace, 0.5 * (1.0 + pace));
    [[at - brakes * half, 1.0], [at, pace], [ends, pace], [ends + starts * half, 1.0]]
}

const SOFTLY: [f64; 2] = [0.2, 0.14];

/// All is slower after a blow, as long as that was *hard*, 0 to 1: it comes at full speed, then
/// time brakes softly.
fn blow(at: f64, hard: f64) -> [Knot; 4] {
    let lasts = LIGHT + (HARDEST - LIGHT) * hard.min(1.0);
    let half = 0.5 * (1.0 + HOLDS);
    let holds = at + BRAKES * half;
    let ends = holds + lasts * HOLDS;
    [[at, 1.0], [holds, HOLDS], [ends, HOLDS], [ends + STARTS * half, 1.0]]
}

fn begins(flying: &[Own]) -> f64 {
    flying.iter().map(|way| way.starts).fold(f64::INFINITY, f64::min)
}

fn over(flying: &[Own]) -> f64 {
    flying.iter().map(|way| way.ends).fold(f64::NEG_INFINITY, f64::max)
}

/// The one that comes to its place, or goes, as the last; of several the heaviest.
fn last(flying: &[Own]) -> Option<Own> {
    let at = |way: &Own| ((way.starts + way.lasts) * 100.0).round_ties_even();
    let later = |way: &Own, best: &Own| {
        at(way) > at(best) || at(way) == at(best) && way.weight > best.weight
    };
    flying.iter().copied().reduce(|best, way| if later(&way, &best) { way } else { best })
}

/// The first three as always, then faster by *many* where it repeats, and *last*.
fn few_many_last(mut times: Vec<f64>, many: f64, last: f64) -> Vec<Knot> {
    if times.len() < 6 {
        return Vec::new();
    }
    times.sort_by(f64::total_cmp);
    let (third, end) = (times[2], times[times.len() - 1]);
    let way = end - third;
    vec![[third, 1.0], [third + 0.3 * way, many], [third + 0.7 * way, many], [end, last]]
}

fn middle_of(mut times: Vec<f64>) -> f64 {
    times.sort_by(f64::total_cmp);
    times.get(times.len() / 2).copied().unwrap_or(0.0)
}

/// The knots of a show that takes a building apart; *hits*: when shells go into it.
pub fn apart(name: &str, ways: &[Box<dyn Leaving>], hits: &[f64]) -> Vec<Knot> {
    found(name, ways, hits).unwrap_or_default()
}

fn found(name: &str, ways: &[Box<dyn Leaving>], hits: &[f64]) -> Option<Vec<Knot>> {
    let flying: Vec<Own> = ways
        .iter()
        .map(|way| {
            let core = way.core();
            let (starts, lasts, ends) = (core.starts, core.lasts, core.ends);
            Own { starts, lasts, hits: ends, ends, weight: core.weight }
        })
        .collect();
    let heaviest = largest(ways, |way| way.core().weight)?;
    let (first, core) = (begins(&flying), heaviest.core());
    // Where most are thrown up the highest.
    let tops = || middle_of(ways.iter().filter_map(|way| way.core().top).collect());
    let hanging = |pace, lasts| slow((first + 0.3).max(tops()), pace, lasts, 0.3, 0.4);
    let [brakes, starts] = SOFTLY;
    Some(match name {
        "Blown up" => blow(core.starts + 0.05, 0.6).to_vec(),
        // The bang as always, and it stands where the pieces are thrown up the highest.
        SLOWLY => hanging(0.09, 2.0).to_vec(),
        // The same, but it stands nearly still for so long: the camera goes a long way then.
        AROUND | THROUGH => hanging(0.015, 16.0).to_vec(),
        // Time nearly stands while the shots come in, and once more, shortly, when all flies.
        FIRE => [slow(first - 0.14, 0.0135, 9.0, 0.3, starts), hanging(0.12, 0.9)].concat(),
        SHELLED | BOMBED => shelled(hits)?,
        ERUPTS => erupted(hits)?,
        // The ground floor gives in, and the whole house drops.
        "Shaken down by an earthquake" => {
            let fails = ways.iter().filter_map(|way| way.fails()).reduce(f64::min)?;
            let strikes = || {
                let all = ways.iter().flat_map(|way| &way.core().strikes);
                all.filter(|hit| hit.at > fails + 0.1)
            };
            let hard = 0.5 * strikes().map(|hit| hit.hard).reduce(f64::max)?;
            let hits = strikes().filter(|hit| hit.hard >= hard).map(|hit| hit.at);
            let hits = hits.reduce(f64::min)?;
            let drops = slow(fails + 0.25 * (hits - fails), 0.35, 0.6, brakes, starts);
            [drops, blow(hits, 2.0 * hard)].concat()
        }
        // The second time: all hangs there in pieces.
        "Lifted and slammed by gravity" => {
            let second = core.strikes.iter().nth_back(1)?.at;
            [slow(LIFTS[1] + RISES - 0.1, 0.2, 0.8, 0.25, starts), blow(second, 1.0)].concat()
        }
        "Felled like a tree" => {
            let hit = core.strikes.first()?;
            let tipped = |&at: &f64| at >= hit.at || heaviest.at(at).angle > BALANCE;
            let mut times = (0..500).map(|number| core.starts + 0.02 * f64::from(number));
            let passed = times.find(tipped).unwrap_or(hit.at);
            if passed >= hit.at - 0.3 {
                return None; // too low to tip over: it collapses
            }
            [slow(passed, 0.35, 0.7, brakes, starts), blow(hit.at, hit.hard)].concat()
        }
        // The largest piece of the roof is torn off.
        "Torn away by a storm" => {
            let high = ways.iter().map(|way| way.core().high()).fold(0.0, f64::max);
            let roof = ways.iter().filter(|way| way.core().high() > 0.7 * high);
            let torn = largest(roof, |way| way.core().weight)?.core().starts;
            slow(torn + 0.25, 0.3, 0.6, brakes, starts).to_vec()
        }
        "Carried off by a whirlwind" => {
            let ends = over(&flying);
            vec![[first, 0.8], [first + 0.8 * (ends - first), 1.25], [ends + 0.3, 1.0]]
        }
        "Losing its weight, then crashing down" => {
            let crash = slow(crate::leaving::floating::CRASH - 0.1, 0.15, 0.6, 0.25, starts);
            [crash, blow(core.strikes.last()?.at, 1.0)].concat()
        }
        // Faster and faster; the last one hangs at its edge.
        "Into a black hole" => {
            let last = last(&flying)?;
            let edge = last.starts + 0.72 * last.lasts;
            let near = first.max(edge - 0.5);
            vec![[first, 1.0], [near, 1.8], [edge, 0.25], [edge + 0.15, 0.25], [edge + 0.3, 1.0]]
        }
        // Slow while the roof goes; the last tip of it is pulled down fast.
        "Swallowed by the ground" => {
            let over = over(&flying);
            [&slow(over - 1.6, 0.4, 0.6, brakes, starts)[..], &[[over, 2.2]]].concat()
        }
        "Lifted off piece by piece" => {
            let last = last(&flying)?;
            let mut knots = few_many_last(flying.iter().map(|way| way.starts).collect(), 1.8, 0.6);
            knots.extend([[last.starts + 0.6 * last.lasts, 0.6], [last.ends, 1.6]]);
            knots
        }
        _ => return None,
    })
}

/// Shortly before the first hit time is slow, while the camera swings to the side of the shell,
/// and nearly stands while that goes into the wall; the last one stands in the air shortly before
/// it is there, when it is in the picture already.
fn shelled(hits: &[f64]) -> Option<Vec<Knot>> {
    let first = hits.iter().copied().reduce(f64::min)?;
    let last = hits.iter().copied().reduce(f64::max)?;
    let mut knots = GOES_IN.map(|[at, pace]| [first + at, pace]).to_vec();
    if first != last {
        knots.extend(slow(last - 0.13, 0.07, 1.0, 0.35, 0.1));
        knots.extend(blow(last, 2.0));
    }
    Some(knots)
}

/// The first rock that breaks something is felt; the last and largest one stands in the air over
/// the roof before it goes through that.
pub(crate) fn erupted(hits: &[f64]) -> Option<Vec<Knot>> {
    let first = hits.iter().copied().reduce(f64::min)?;
    let last = hits.iter().copied().reduce(f64::max)?;
    let mut knots = if first < last { blow(first, 0.6).to_vec() } else { Vec::new() };
    knots.extend(slow(last - 0.3, 0.08, 1.6, 0.45, 0.25));
    knots.extend(blow(last, 2.0));
    Some(knots)
}

/// The knots of a show that puts a building together, of all that comes but the ground.
pub fn together(name: &str, flying: &[Own]) -> Vec<Knot> {
    let Some(last) = last(flying) else { return Vec::new() };
    let (first, hits) = (begins(flying), || flying.iter().map(|way| way.hits).collect());
    let shuts = blow(last.hits, last.weight);
    let [brakes, starts] = SOFTLY;
    // Faster where it repeats; the last piece hangs, and shuts as always.
    let one_by_one = || {
        let mut knots = few_many_last(hits(), 1.6, 1.0);
        knots.retain(|knot| knot[0] < last.hits - 0.75);
        knots.extend(slow(last.hits - 0.45, 0.35, 0.4, brakes, starts));
        knots.extend(shuts);
        knots
    };
    match name {
        "From the middle outwards" | "From the outside in" => one_by_one(),
        // The roof hangs in the sky before it falls.
        "Floor by floor from the sky" => {
            [slow(last.starts + 0.35, 0.25, 0.6, brakes, starts), shuts].concat()
        }
        // In the middle of it the rain stands still, and one goes around it.
        "Raining down, tumbling" => slow(middle_of(hits()) - 0.3, 0.1, 1.2, 0.25, 0.25).to_vec(),
        "Growing out of the ground" => {
            let way = last.hits - first;
            vec![
                [first, 1.0],
                [first + 0.2 * way, 1.4],
                [first + 0.65 * way, 1.4],
                [last.hits - 0.1, 0.6],
                [last.hits, 1.0],
            ]
        }
        "Whirlwind" => {
            let ends = last.hits;
            vec![[first, 1.1], [first + 0.4 * (ends - first), 1.1], [ends - 0.2, 0.7], [ends, 1.0]]
        }
        "Orbit, docking one by one" | "Magnet, floating pieces snap in" => {
            [slow(last.hits - 0.45, 0.5, 0.5, brakes, starts), shuts].concat()
        }
        // The first stones tremble and find each other slowly.
        "Rebuilt from its ruin" => {
            let mut knots = vec![[first, 0.6], [first + 0.5, 1.0]];
            knots.extend(one_by_one());
            knots
        }
        // All stands still for a blink when it goes off, and the last piece slams shut.
        BLAST | BLASTS => [blow(first + 0.06, 1.0), shuts].concat(),
        // It hangs in the air, all apart, and then all of it goes into one bang.
        "Explosion running backwards" => {
            let Some(heaviest) = largest(flying, |way| way.weight) else { return Vec::new() };
            let (hits, hangs) = (heaviest.hits, slow(first + 0.5, 0.1, 1.0, brakes, starts));
            let way = hits - hangs[3][0];
            let mut knots = hangs.to_vec();
            knots.extend([[hits - 0.6 * way, 1.5], [hits - 0.25 * way, 1.0]]);
            knots.extend(blow(hits, 1.0));
            knots
        }
        _ => Vec::new(),
    }
}
