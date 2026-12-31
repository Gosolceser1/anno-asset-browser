//! Which carts of a production chain (`chain_carts`) the film camera goes with, from the first
//! good to the last building, and when these carts set off: each a moment after the one before it
//! has arrived there.
//!
//! OURS: a look of the viewer. In a game a cart sets off when its good is made, and nobody waits
//! for another one. It takes the way with the most steps, and of those the shortest one.
use std::collections::HashMap;

use anno_effects::chain_ride::{Leg, Ride, Stop};

pub const NO_CARTS: &str = "Only a production chain has carts that go from building to building.";
/// The second of the picture's own clock at which it looks at the first building,
const BEGINS: f64 = 10.0;
/// seconds until the cart leaves that,
const FIRST: f64 = 7.0;
/// and any other one, after the good has come there.
const LOOKS: f64 = 5.0;

/// One way of a cart with its load.
#[derive(Clone, Debug)]
pub struct Run {
    /// Which cart it is.
    pub cart: usize,
    /// The buildings, as places in the list of the stops.
    pub from: usize,
    pub to: usize,
    /// Where it is so many seconds after its round has begun.
    pub marks: Vec<(f64, [f64; 2])>,
}

impl Run {
    fn takes(&self) -> f64 {
        self.marks[self.marks.len() - 1].0 - self.marks[0].0
    }
}

/// How one comes to a building: the seconds on the way until there, and the last way.
type Came = (f64, Option<usize>);

/// The numbers of the ways one after the other, from the first building to the last one.
fn chosen(runs: &[Run], stops: usize) -> Vec<usize> {
    let mut all: Vec<HashMap<usize, Came>> =
        vec![driven(runs).map(|own| (own.1.from, (0.0, None))).collect()];
    // A good only goes on, so there are never more steps than buildings.
    while all.len() <= stops {
        let mut next: HashMap<usize, Came> = HashMap::new();
        for (number, run) in driven(runs) {
            let Some(came) = all[all.len() - 1].get(&run.from) else { continue };
            let takes = came.0 + run.takes();
            if next.get(&run.to).is_none_or(|own| takes < own.0) {
                next.insert(run.to, (takes, Some(number)));
            }
        }
        if next.is_empty() {
            break;
        }
        all.push(next);
    }
    // The same one each time.
    let last = all[all.len() - 1]
        .iter()
        .min_by(|one, other| one.1.0.total_cmp(&other.1.0).then(one.0.cmp(other.0)));
    let Some((mut at, _)) = last else { return Vec::new() };
    let mut found = Vec::new();
    for step in all.iter().skip(1).rev() {
        let Some(own) = step.get(at).and_then(|own| own.1) else { break };
        found.push(own);
        at = &runs[own].from;
    }
    found.reverse();
    found
}

/// Those of the *runs* that lead anywhere, with their numbers.
fn driven(runs: &[Run]) -> impl Iterator<Item = (usize, &Run)> {
    runs.iter().enumerate().filter(|own| own.1.marks.len() > 1)
}

/// With which carts the camera goes: the number of each of their ways, and at which second of the
/// picture the round of its cart begins.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tour(pub Vec<(usize, f64)>);

impl Tour {
    /// *runs*: all ways; *stops*: how many buildings there are.
    pub fn of(stops: usize, runs: &[Run]) -> Self {
        let mut leaves = BEGINS + FIRST;
        let goes = chosen(runs, stops).into_iter().map(|number| {
            let own = &runs[number];
            let since = leaves - own.marks[0].0;
            leaves += own.takes() + LOOKS;
            (number, since)
        });
        Self(goes.collect())
    }

    /// The way of the camera. *runs*: the same ones, as they are driven in the end. None: nothing
    /// drives.
    pub fn ride(&self, stops: &[Stop], runs: &[Run]) -> Option<Ride> {
        let mut places = vec![stops[runs[self.0.first()?.0].from]];
        places.extend(self.0.iter().map(|own| stops[runs[own.0].to]));
        let leg = |(number, since): &(usize, f64)| {
            let marks = runs[*number].marks.iter().map(|own| (own.0 + since, own.1));
            Leg { marks: marks.collect() }
        };
        Ride::new(places, self.0.iter().map(leg).collect(), BEGINS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(cart: usize, from: usize, to: usize, takes: f64) -> Run {
        let marks = vec![(20.0, [from as f64, 0.0]), (20.0 + takes, [to as f64, 0.0])];
        Run { cart, from, to, marks }
    }

    #[test]
    fn it_goes_all_the_way_with_carts_that_wait_for_each_other() {
        let stop = |x: usize| Stop { middle: [x as f64, 0.0], size: 4.0, side: 1.0 };
        let stops: Vec<Stop> = (0..5).map(stop).collect();
        // The last one is a shorter way to the end, with fewer steps.
        let runs = [run(0, 0, 2, 30.0), run(1, 1, 2, 12.0), run(2, 2, 3, 40.0), run(3, 4, 3, 1.0)];
        let tour = Tour::of(stops.len(), &runs);
        let ride = tour.ride(&stops, &runs).unwrap();
        assert_eq!((ride.begins(), ride.steps(), ride.waits()), (BEGINS, 2, FIRST));
        // Loaded for 20 s: the first leaves at 17, is there at 29, the next leaves at 34.
        assert_eq!(tour, Tour(vec![(1, -3.0), (2, 14.0)]));
        assert_eq!(ride.at(ride.ends())[1][0], 3.0);
        assert!(ride.ends() > 74.0 && ride.ends() < 90.0);
        assert!(Tour::of(stops.len(), &[]).ride(&stops, &[]).is_none());
    }
}
