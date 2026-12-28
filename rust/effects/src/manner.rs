//! How the buildings of a game break, fall and are put together, which must not be the same for a
//! Roman temple and a brick house: app/manner.py, manner_1800.py, manner_117.py. How the pieces
//! are thrown is measured in a film of each game, the rest is the viewer's choice, by what the
//! houses are built of.
use crate::scene::{PULL, Throw};
use crate::shape::{Turn, Way};
use crate::weights::in_turn;

const RISES: f64 = 0.25; // of the highest rise: what rises less does not say how hard things fall

#[derive(Clone, Debug)]
pub struct Manner {
    /// Those of a blast, the weakest first, none for the viewer's own.
    pub throws: Vec<Throw>,
    /// Seconds after which the next floor gives in, None: all at once.
    pub floor_by_floor: Option<f64>,
    /// Of the viewer's own hop, how far something hops that has hit its place.
    pub hops: f64,
    /// Radians that what is carried swings on its rope.
    pub swings: f64,
    /// Times as long between two pieces.
    pub unhurried: f64,
}

pub const PLAIN: Manner =
    Manner { throws: Vec::new(), floor_by_floor: None, hops: 1.0, swings: 0.0, unhurried: 1.0 };

impl Manner {
    /// Brick, timber and iron: pieces hang from the rope of a crane and hop a little. A tall house
    /// goes *floor_by_floor*, as the game's own files say.
    pub fn of_1800(throws: Vec<Throw>, floor_by_floor: Option<f64>) -> Self {
        Self { throws, floor_by_floor, swings: 0.16, unhurried: 0.9, ..PLAIN }
    }

    /// Large blocks of stone, that are set down slowly and do not hop. The game has no number for
    /// floors.
    pub fn of_117(throws: Vec<Throw>) -> Self {
        Self { throws, hops: 0.0, unhurried: 1.2, ..PLAIN }
    }
}

/// Where a piece of a film is at a second of it.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub at: f64,
    pub place: Way,
    pub turn: Turn,
}

/// The Throws of the pieces of a film, *flights*: the moments of each until it is on the ground or
/// out of sight.
pub fn throws(flights: &[Vec<Moment>]) -> Vec<Throw> {
    let flown = flights.iter().filter(|flight| !flight.is_empty());
    let risen: Vec<(&Vec<Moment>, f64, f64)> = flown
        .map(|flight| {
            let top = flight.iter().rev().max_by(|a, b| a.place[1].total_cmp(&b.place[1]));
            let top = top.unwrap_or(&flight[0]); // of equal ones the first
            (flight, top.place[1] - flight[0].place[1], top.at - flight[0].at)
        })
        .collect();
    let highest = risen.iter().map(|own| own.1).fold(f64::NEG_INFINITY, f64::max);
    let mut pulls: Vec<f64> = risen
        .iter()
        .filter(|&&(_, rise, seconds)| seconds > 0.0 && rise > RISES * highest)
        .map(|&(_, rise, seconds)| 2.0 * rise / (seconds * seconds))
        .collect();
    if pulls.is_empty() {
        return Vec::new();
    }
    pulls.sort_by(f64::total_cmp);
    let half = pulls.len() / 2;
    let pull =
        if pulls.len() % 2 == 1 { pulls[half] } else { 0.5 * (pulls[half - 1] + pulls[half]) };
    let length = pull / PULL; // what counts as one length there
    let mut found: Vec<Throw> = risen
        .iter()
        .map(|&(flight, rise, _)| {
            let (first, last) = (flight[0], flight[flight.len() - 1]);
            let lasts = (last.at - first.at).max(1e-6);
            let far = (last.place[0] - first.place[0]).hypot(last.place[2] - first.place[2]);
            let angle: f64 = flight.windows(2).map(|two| between(two[0].turn, two[1].turn)).sum();
            let up = (2.0 * pull * rise.max(0.0)).sqrt() / length;
            Throw { up, out: far / lasts / length, spin: angle / lasts }
        })
        .collect();
    found.sort_by(|a, b| in_turn(&[a.up, a.out], &[b.up, b.out]).then(a.spin.total_cmp(&b.spin)));
    found
}

/// The angle between two turns.
fn between(one: Turn, two: Turn) -> f64 {
    let long = |turn: Turn| turn.iter().map(|value| value * value).sum::<f64>().sqrt();
    let both = long(one) * long(two);
    let along: f64 = one.iter().zip(two).map(|(a, b)| a * b).sum();
    2.0 * (along.abs() / if both == 0.0 { 1.0 } else { both }).min(1.0).acos()
}
