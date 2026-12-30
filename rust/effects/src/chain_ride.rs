//! The film camera on its way through a production chain: it looks at a building, goes behind the
//! cart that leaves it to who takes the good, waits there for the next cart, and so on to the last
//! building of the chain.
//!
//! A look of the viewer; which carts go when, the caller says. All places are those of the
//! picture, the ground at 0; one unit is a tile. The seconds are those of the carts.
use crate::shape::Way;
use crate::shell_ride::{View, mix, softly};

const BEHIND: f64 = 3.3; // tiles behind the cart, along its way,
const ABOVE: f64 = 1.6; // so high over the ground,
const LOOKS: f64 = 0.45; // and so high it looks at the cart,
const AHEAD: f64 = 1.0; // so many tiles before it
const EVENS: f64 = 1.8; // tiles along the way: it cuts the corners
const PARTS: i32 = 6; // of that to each side, for the mean
const FOLLOWS: f64 = 7.0; // tiles of its way: then the camera is behind the cart,
const LEAVES: f64 = 6.0; // and so many before the end it goes up to look at the building
const HOUSE: f64 = 4.0; // tiles: no building is looked at as if it were smaller,
const AWAY: f64 = 1.15; // so many of its sizes away,
const HIGH: f64 = 0.7; // so high over the ground for each tile away,
const ASIDE: f64 = 0.7; // so far aside for each tile that it stands before it,
const TURNS: f64 = 0.02; // and so many radians a second it goes round it

/// A building at which it looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    pub middle: [f64; 2],
    /// The diagonal of its ground, tiles.
    pub size: f64,
    /// 1 or -1: at which side of it the carts come in.
    pub side: f64,
}

/// The way of a cart from one to the next: where it is at which second.
#[derive(Clone, Debug, PartialEq)]
pub struct Leg {
    pub marks: Vec<(f64, [f64; 2])>,
}

/// All of it. *stops*: one more than *legs*.
#[derive(Clone, Debug, PartialEq)]
pub struct Ride {
    stops: Vec<Stop>,
    legs: Vec<Leg>,
    begins: f64,
    ends: f64,
}

fn between(one: [f64; 2], other: [f64; 2], share: f64) -> [f64; 2] {
    [0, 1].map(|axis| one[axis] + (other[axis] - one[axis]) * share)
}

impl Leg {
    fn leaves(&self) -> f64 {
        self.marks[0].0
    }

    fn arrives(&self) -> f64 {
        self.marks[self.marks.len() - 1].0
    }

    /// Where the camera and the cart are on the way at that second: tiles from its beginning.
    fn gone(&self, seconds: f64) -> f64 {
        self.along(|before, after, long, gone| {
            let share = ((seconds - before.0) / (after.0 - before.0)).clamp(0.0, 1.0);
            (seconds <= after.0).then_some(gone + long * share)
        })
        .unwrap_or_else(|| self.long())
    }

    /// The first answer of the pieces of the way, each with its ends, its length and what lies before it.
    fn along<T>(
        &self,
        mut asks: impl FnMut((f64, [f64; 2]), (f64, [f64; 2]), f64, f64) -> Option<T>,
    ) -> Option<T> {
        let mut gone = 0.0;
        self.marks.windows(2).find_map(|own| {
            let long = (own[1].1[0] - own[0].1[0]).hypot(own[1].1[1] - own[0].1[1]);
            let found = asks(own[0], own[1], long, gone);
            gone += long;
            found
        })
    }

    fn long(&self) -> f64 {
        let mut all = 0.0;
        self.along(|_, _, long, _| {
            all += long;
            None::<()>
        });
        all
    }

    /// The point so many tiles from the beginning.
    fn point(&self, tiles: f64) -> [f64; 2] {
        let found = self.along(|before, after, long, gone| {
            let is_here = long > 0.0 && tiles <= gone + long;
            is_here.then(|| between(before.1, after.1, ((tiles - gone) / long).clamp(0.0, 1.0)))
        });
        found.unwrap_or(self.marks[self.marks.len() - 1].1)
    }

    /// The mean of the way around there, so that nothing turns at once at a corner.
    fn even(&self, tiles: f64) -> [f64; 2] {
        let all = (-PARTS..=PARTS)
            .map(|own| self.point(tiles + EVENS * f64::from(own) / f64::from(PARTS)));
        let sum = all.fold([0.0; 2], |sum, own| [sum[0] + own[0], sum[1] + own[1]]);
        sum.map(|own| own / f64::from(2 * PARTS + 1))
    }

    fn behind(&self, seconds: f64) -> View {
        let gone = self.gone(seconds);
        let ([x, z], [to_x, to_z]) = (self.even(gone - BEHIND), self.even(gone + AHEAD));
        [[x, ABOVE, z], [to_x, LOOKS, to_z]]
    }
}

impl Ride {
    /// None: nothing goes there. *begins*: the second from which on it looks at the first one.
    pub fn new(stops: Vec<Stop>, legs: Vec<Leg>, begins: f64) -> Option<Self> {
        let is_whole = !legs.is_empty()
            && stops.len() == legs.len() + 1
            && legs.iter().all(|own| own.marks.len() > 1);
        let ends = legs.last()?.arrives() + Self::RESTS;
        is_whole.then_some(Self { stops, legs, begins, ends })
    }

    /// Seconds that it looks at the last building.
    const RESTS: f64 = 9.0;

    pub fn begins(&self) -> f64 {
        self.begins
    }

    pub fn ends(&self) -> f64 {
        self.ends
    }

    pub fn steps(&self) -> usize {
        self.legs.len()
    }

    /// Where which cart is at which second.
    pub fn marks(&self) -> impl Iterator<Item = (f64, [f64; 2])> {
        self.legs.iter().flat_map(|own| own.marks.iter().copied())
    }

    /// The longest that it looks at one building before a cart leaves, seconds.
    pub fn waits(&self) -> f64 {
        let came = std::iter::once(self.begins).chain(self.legs.iter().map(Leg::arrives));
        came.zip(&self.legs).map(|own| own.1.leaves() - own.0).fold(0.0, f64::max)
    }

    /// Goods come from the left, so it looks from there: whoever leaves goes away from it.
    fn looks_at(&self, number: usize, seconds: f64) -> View {
        let Stop { middle: [x, z], size, side } = self.stops[number];
        let size = size.max(HOUSE);
        let since = number.checked_sub(1).map_or(self.begins, |own| self.legs[own].arrives());
        let away = AWAY * size;
        let turned = side * ASIDE.atan() + side * TURNS * (seconds - since);
        let (sin, cos) = turned.sin_cos();
        [[x - away * cos, HIGH * away, z + away * sin], [x, 0.12 * size, z]]
    }

    /// Where the camera is at that second, and what it looks at.
    pub fn at(&self, seconds: f64) -> View {
        let seconds = seconds.clamp(self.begins, self.ends);
        // The cart that goes, else the next one that will.
        let number = self.legs.iter().position(|own| seconds < own.arrives());
        let Some(number) = number else { return self.looks_at(self.legs.len(), seconds) };
        let leg = &self.legs[number];
        if seconds <= leg.leaves() {
            return self.looks_at(number, seconds);
        }
        let (gone, long) = (leg.gone(seconds), leg.long());
        // On a short way it is behind the cart for a moment only.
        let share = (long / (FOLLOWS + LEAVES)).min(1.0);
        let comes = (gone / (FOLLOWS * share)).min(1.0);
        let goes = ((long - gone) / (LEAVES * share)).min(1.0);
        let behind = leg.behind(seconds);
        let (from, by, then) = if comes < 1.0 {
            (number, comes, leg.leaves())
        } else {
            (number + 1, goes, leg.arrives())
        };
        if by >= 1.0 {
            return behind;
        }
        let from = self.looks_at(from, then);
        let mixed = |own: usize, share: f64| -> Way { mix(from[own], behind[own], softly(share)) };
        let [mut eye, at] = [mixed(0, by), mixed(1, by)];
        // It comes down when it is over the street already.
        eye[1] = from[0][1] + (behind[0][1] - from[0][1]) * softly(by * by);
        [eye, at]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::{length, minus};

    fn ride() -> Ride {
        let stop = |x: f64, z: f64, side| Stop { middle: [x, z], size: 6.0, side };
        let first = [[2.0, 1.0], [3.5, 1.0], [3.5, 9.0], [12.0, 9.0], [12.0, 10.0]];
        let next = [[15.0, 10.0], [16.5, 10.0], [16.5, 0.0], [19.0, 0.0]];
        let leg = |from: f64, way: &[[f64; 2]]| {
            let mut now = from;
            let mut marks = vec![(from, way[0])];
            marks.extend(way.windows(2).map(|own| {
                now += (own[1][0] - own[0][0]).hypot(own[1][1] - own[0][1]) / 1.2;
                (now, own[1])
            }));
            Leg { marks }
        };
        let stops = vec![stop(0.0, 0.0, 1.0), stop(14.0, 12.0, -1.0), stop(21.0, 0.0, 1.0)];
        Ride::new(stops, vec![leg(110.0, &first), leg(140.0, &next)], 100.0).unwrap()
    }

    #[test]
    fn it_never_leaps() {
        let own = ride();
        let (step, mut last) = (1.0 / 60.0, own.at(own.begins));
        let mut seconds = own.begins;
        while seconds < own.ends {
            seconds += step;
            let now = own.at(seconds);
            let went = length(minus(now[0], last[0])).max(length(minus(now[1], last[1])));
            assert!(went / step < 9.0, "{seconds:.2}: {:.1} tiles a second", went / step);
            assert!(now[0][1] >= ABOVE - 1e-9, "{seconds:.2}: {now:?}");
            last = now;
        }
    }

    #[test]
    fn the_cart_is_before_it_all_the_way() {
        let own = ride();
        for leg in &own.legs {
            let mut seconds = leg.leaves();
            while seconds < leg.arrives() {
                let [x, z] = leg.point(leg.gone(seconds));
                let [eye, at] = own.at(seconds);
                let (sees, is) = (minus(at, eye), minus([x, 0.5, z], eye));
                let cos = (0..3).map(|own| sees[own] * is[own]).sum::<f64>()
                    / (length(sees) * length(is));
                assert!(cos > 0.86, "{seconds:.1}: {:.0} degrees off", cos.acos().to_degrees());
                seconds += 0.1;
            }
        }
    }

    #[test]
    fn it_rests_at_the_last_building() {
        let own = ride();
        assert_eq!(own.at(own.ends + 5.0), own.at(own.ends));
        let [_, [x, _, z]] = own.at(own.ends);
        assert_eq!([x, z], own.stops[2].middle);
        assert!(Ride::new(own.stops.clone(), Vec::new(), 0.0).is_none());
    }
}
