//! The carts of a production chain (`chain_carts`) on their streets together: in Anno 1800 one
//! behind another slows down and still comes in time, by the game's own rule
//! (`anno_files::cart_traffic`), ten times a second as there.
//!
//! OURS: how long this is worked out before it begins again; that a cart which is loaded or
//! unloaded is in nobody's way; that one which has to wait plays what it plays standing.
use anno_files::cart_traffic::{Drives, Paces};
use anno_files::people::{Piece, Step};

use crate::chain_carts::{Round, long};

/// OURS, seconds: each cart drives so long, and to the end of its round, before it begins again.
const LASTS: f64 = 1800.0;
/// Marks of a way that say the same to so many ms of it are one.
const NEAR: f64 = 5.0;

/// One way of a cart in its rounds.
struct Way {
    /// The step of the round with which it begins.
    first: usize,
    pieces: Vec<Piece>,
    /// How many ms lie behind the beginning of each of them.
    gone: Vec<f64>,
    /// How long it takes, in ms, and when it begins after its round.
    takes: f64,
    after: f64,
}

fn flat(own: [f64; 3]) -> [f64; 2] {
    [own[0], own[2]]
}

fn end(own: &([f64; 3], Step)) -> [f64; 3] {
    match own.1 {
        Step::Goes { to, .. } => to,
        Step::Stands { .. } => own.0,
        Step::Moves { piece, .. } => piece.end,
    }
}

impl Way {
    fn all(round: &Round) -> Vec<Self> {
        let (mut found, mut now) = (Vec::<Self>::new(), 0.0);
        let mut goes_on = false;
        for (first, own) in round.iter().enumerate() {
            let takes = long(own) * 1000.0;
            if let Step::Moves { piece, .. } = own.1 {
                if !goes_on {
                    let (pieces, gone) = (Vec::new(), Vec::new());
                    found.push(Self { first, pieces, gone, takes: 0.0, after: now });
                }
                if let Some(way) = found.last_mut() {
                    way.pieces.push(piece);
                    way.gone.push(way.takes);
                    way.takes += takes;
                }
            }
            goes_on = matches!(own.1, Step::Moves { .. });
            now += takes;
        }
        found.retain(|own| own.takes > 0.0);
        found
    }

    fn at(&self, gone: f64) -> Drives {
        let at = self.gone.partition_point(|own| *own <= gone).saturating_sub(1);
        let (place, yaw) = self.pieces[at].at(gone - self.gone[at]);
        Drives { at: flat(place), looks: [yaw.cos(), yaw.sin()] }
    }

    /// Its steps by these *marks*: the ms since it began, and the ms of the way that are over then.
    fn steps(&self, marks: &[(f64, f64)], round: &Round, stands: Option<i64>) -> Round {
        let Step::Moves { sequence, .. } = round[self.first].1 else { return Vec::new() };
        // Whole ms, so that all of them together are as many as before.
        let (mut found, mut now) = (Vec::new(), 0_i64);
        let mut lasts = |until: f64| {
            let until = until.round() as i64;
            let ms = until - now;
            now = until;
            ms
        };
        for own in marks.windows(2) {
            let ((from, low), (to, high)) = (own[0], own[1]);
            if high <= low {
                let (ms, [x, z]) = (lasts(to), self.at(low).at);
                let step = Step::Stands { seconds: ms as f64 / 1000.0, sequence: stands };
                found.push(([x, round[self.first].0[1], z], step));
                continue;
            }
            for (piece, begins) in self.pieces.iter().zip(&self.gone) {
                let [one, other] =
                    [low, high].map(|own| (own - begins).clamp(0.0, piece.ms as f64));
                if other <= one {
                    continue;
                }
                let until = from + (begins + other - low) / (high - low) * (to - from);
                let piece = piece.part([one, other], lasts(until));
                found.push((piece.start, Step::Moves { piece, sequence }));
            }
        }
        found
    }
}

/// The fewest of the *marks* between which all others lie on a straight line, or nearly.
fn fewest(marks: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut found = vec![marks[0]];
    let mut from = 0;
    while from + 1 < marks.len() {
        // By how fast it may go so that each mark until there is near enough.
        let (mut low, mut high) = (f64::NEG_INFINITY, f64::INFINITY);
        let mut to = from + 1;
        for (number, own) in marks.iter().enumerate().skip(from + 1) {
            let time = own.0 - marks[from].0;
            let speed = (own.1 - marks[from].1) / time;
            if number > from + 1 && !(low..=high).contains(&speed) {
                break;
            }
            low = low.max(speed - NEAR / time);
            high = high.min(speed + NEAR / time);
            to = number;
        }
        found.push(marks[to]);
        from = to;
    }
    found
}

/// A cart: what it does without the others, and how many seconds of that are over at first.
pub struct Cart {
    pub round: Round,
    pub from: f64,
}

/// Where one of them is in its rounds.
struct Now {
    ways: Vec<Way>,
    /// The ms of a round, and how many rounds there are.
    all: f64,
    rounds: usize,
    /// The way on which it is, counted through all rounds; when it began, and what is behind it, in
    /// ms of the way.
    way: usize,
    gone: f64,
    share: f64,
    marks: Vec<Vec<(f64, f64)>>,
}

impl Now {
    /// The way on which it is, and when that began.
    fn on(&self, from: f64) -> Option<(&Way, f64)> {
        let round = self.way / self.ways.len().max(1);
        let way = self.ways.get(self.way % self.ways.len().max(1))?;
        (round < self.rounds).then_some((way, round as f64 * self.all + way.after - from))
    }

    fn drives(&self, way: &Way) -> Drives {
        way.at(self.gone)
    }
}

/// Several rounds of each of these *carts* one after the other, in which none drives into
/// another. Each way takes as long as before.
pub fn together(paces: &Paces, carts: &[Cart]) -> Vec<Whole> {
    let begin = |cart: &Cart| {
        let all = cart.round.iter().map(long).sum::<f64>() * 1000.0;
        let rounds = (LASTS * 1000.0 / all.max(1000.0)).ceil().max(1.0) as usize;
        let ways = Way::all(&cart.round);
        Now { ways, all, rounds, way: 0, gone: 0.0, share: 1.0, marks: vec![vec![(0.0, 0.0)]] }
    };
    let mut all: Vec<Now> = carts.iter().map(begin).collect();
    let froms: Vec<f64> = carts.iter().map(|own| own.from * 1000.0).collect();
    let first = froms.iter().copied().fold(0.0, f64::max);
    let mut now = -(first / paces.every).ceil() * paces.every;
    while all.iter().zip(&froms).any(|(own, from)| own.on(*from).is_some()) {
        now += paces.every;
        let drives: Vec<Option<(Drives, f64)>> = all
            .iter()
            .zip(&froms)
            .map(|(own, from)| {
                let (way, began) = own.on(*from)?;
                (now - paces.every >= began).then(|| (own.drives(way), own.share))
            })
            .collect();
        for (number, own) in all.iter_mut().enumerate() {
            let Some((at, _)) = drives[number] else { continue };
            let Some((way, began)) = own.on(froms[number]) else { continue };
            let takes = way.takes;
            let others = drives.iter().enumerate().filter(|other| other.0 != number);
            let share = paces.share(own.share, at, others.filter_map(|own| *own.1));
            let step = paces.step(share, own.gone, takes, began + takes - now);
            (own.share, own.gone) = (share, own.gone + step.max(0.0));
            let since = now - began;
            let marks = own.marks.last_mut();
            if since < takes && own.gone < takes {
                marks.into_iter().for_each(|all| all.push((since, own.gone)));
                continue;
            }
            if since < takes {
                continue; // it is there a moment early
            }
            marks.into_iter().for_each(|all| all.push((takes, takes)));
            (own.way, own.gone, own.share) = (own.way + 1, 0.0, 1.0);
            own.marks.push(vec![(0.0, 0.0)]);
        }
    }
    all.iter().zip(carts).map(|(own, cart)| own.whole(cart)).collect()
}

/// What a cart does in the end.
#[derive(Default)]
pub struct Whole {
    pub round: Round,
    /// Its ways, one after the other through all rounds: where it is so many seconds after that
    /// round began.
    pub ways: Vec<Vec<(f64, [f64; 2])>>,
    /// How many ways and seconds one of its own rounds has.
    pub of_each: usize,
    pub takes: f64,
}

impl Now {
    fn whole(&self, cart: &Cart) -> Whole {
        let (mut found, mut ways) = (Vec::new(), Vec::new());
        for round in 0..self.rounds {
            let mut step = 0;
            for (number, way) in self.ways.iter().enumerate() {
                found.extend_from_slice(&cart.round[step..way.first]);
                step = way.first + way.pieces.len();
                // There with a load, back without one: the places in `chain_carts::Plays`.
                let stands = Some(if number % 2 == 0 { 2 } else { 0 });
                let marks = &self.marks[round * self.ways.len() + number];
                let steps = way.steps(&fewest(marks), &cart.round, stands);
                let mut now = way.after / 1000.0;
                let mut went: Vec<_> =
                    steps.first().map(|own| (now, flat(own.0))).into_iter().collect();
                for own in &steps {
                    now += long(own);
                    went.push((now, flat(end(own))));
                }
                ways.push(went);
                found.extend(steps);
            }
            found.extend_from_slice(&cart.round[step..]);
        }
        Whole { round: found, ways, of_each: self.ways.len(), takes: self.all / 1000.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain_carts::far;

    /// 1800's own numbers, by the installed game.
    fn paces() -> Option<Paces> {
        let folders = std::env::var("ANNO_GAMES").unwrap();
        let open = |own: &str| anno_files::game::Game::open(own.as_ref()).unwrap();
        folders.split(';').find_map(|own| Paces::read(&open(own)).unwrap())
    }

    fn way(from: f64, to: f64, seconds: f64) -> Round {
        let [there, back] = [[from, 0.0, 0.0], [to, 0.0, 0.0]];
        let ms = (seconds * 1000.0) as i64;
        let yaw = if to > from { 0.0 } else { std::f64::consts::PI };
        let goes = |start: [f64; 3], end, yaw| {
            let piece = Piece { end, ..Piece::still(ms, start, yaw) };
            Step::Moves { piece, sequence: Some(3) }
        };
        let stands = |own| Step::Stands { seconds: 5.0, sequence: Some(own) };
        let again = yaw + std::f64::consts::PI;
        vec![
            (there, stands(0)),
            (there, goes(there, back, yaw)),
            (back, stands(2)),
            (back, goes(back, there, again)),
        ]
    }

    /// Where it is after so many seconds of its rounds.
    fn at(round: &Round, mut seconds: f64) -> Option<f64> {
        for own in round {
            let takes = long(own);
            if seconds <= takes {
                let share = if takes > 0.0 { seconds / takes } else { 0.0 };
                return Some(own.0[0] + (end(own)[0] - own.0[0]) * share);
            }
            seconds -= takes;
        }
        None
    }

    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn who_is_too_near_waits_and_comes_in_time() {
        let paces = paces().unwrap();
        // The one behind begins at the same moment, nearer than the game lets them drive.
        let carts = [way(0.3, 20.3, 40.0), way(0.0, 20.0, 40.0)];
        let carts = carts.map(|round| Cart { round, from: 0.0 });
        let found = together(&paces, &carts);
        let gap = |now: f64| {
            let [first, other] = [0, 1].map(|own| at(&found[own].round, now).unwrap());
            first - other
        };
        // On the first half of the way the timetable leaves them time for it.
        let near = (120..200).map(|own| gap(f64::from(own) / 10.0)).fold(f64::INFINITY, f64::min);
        assert!(near > 0.4 && near < 0.9, "{near}");
        for (own, cart) in found.iter().zip(&carts) {
            let all: f64 = own.round.iter().map(long).sum();
            let one: f64 = cart.round.iter().map(long).sum();
            assert!(all >= LASTS && (all / one - (all / one).round()).abs() < 1e-6);
            // Nobody jumps: each step begins where the one before it ended.
            for two in own.round.windows(2) {
                let (from, to) = (flat(end(&two[0])), flat(two[1].0));
                assert!(far(from, to) < 1e-6, "{two:?}");
            }
            // Every way ends when it did.
            let ends = own.ways[0].last().unwrap();
            assert!((ends.0 - (5.0 + long(&cart.round[1]))).abs() < 1e-6);
        }
    }

    #[test]
    fn few_marks_say_the_same() {
        let marks: Vec<(f64, f64)> = (0..=100)
            .map(|own| 100.0 * f64::from(own)) // the steps of the game, in ms
            .map(|own| (own, own.min(5000.0)))
            .collect();
        assert_eq!(fewest(&marks), [(0.0, 0.0), (5000.0, 5000.0), (10_000.0, 5000.0)]);
    }
}
