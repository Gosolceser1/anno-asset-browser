//! The room that things take: boxes along the axes (Box in app/exploded_layout.py).
pub use crate::boxes::Ends;

type Point = [f64; 3];

/// The length of a way. It is rounded once at the end, as Python's math.dist does: large things
/// that are mirrored have to be equally long, for they are taken in the order of their size.
pub fn length(way: Point) -> f64 {
    let (mut sum, mut lost) = (0.0_f64, 0.0_f64);
    for own in way {
        let square = own * own;
        let next = sum + square;
        let added = next - sum;
        lost += own.mul_add(own, -square) + ((sum - (next - added)) + (square - added));
        sum = next;
    }
    let root = (sum + lost).sqrt();
    if root == 0.0 || !root.is_finite() {
        return root;
    }
    root + (lost - root.mul_add(root, -sum)) / (2.0 * root)
}

/// To a thousandth: what is as good as equally far is told apart by something else.
pub fn rounded(value: f64) -> f64 {
    (value * 1000.0).round_ties_even() / 1000.0
}

/// The sum as Python's `sum` gives it, with what each step loses kept aside.
pub fn summed(values: impl IntoIterator<Item = f64>) -> f64 {
    let (mut sum, mut lost) = (0.0_f64, 0.0_f64);
    for value in values {
        let next = sum + value;
        lost += if sum.abs() >= value.abs() { (sum - next) + value } else { (value - next) + sum };
        sum = next;
    }
    sum + lost
}

/// The first with the lowest key.
pub fn first_least<T, K: PartialOrd>(
    all: impl IntoIterator<Item = T>,
    key: impl Fn(&T) -> K,
) -> Option<T> {
    let mut found: Option<(K, T)> = None;
    for one in all {
        let own = key(&one);
        if found.as_ref().is_none_or(|(least, _)| own < *least) {
            found = Some((own, one));
        }
    }
    found.map(|(_, one)| one)
}

/// The first with the highest number.
pub fn first_most<T>(all: impl IntoIterator<Item = T>, number: impl Fn(&T) -> f64) -> Option<T> {
    first_least(all, |one| -number(one))
}

/// Largest first; those of one size stay in their order.
pub fn sort_by_size<T>(all: &mut [T], size: impl Fn(&T) -> f64) {
    all.sort_by(|one, two| size(two).total_cmp(&size(one)));
}

pub fn middle(own: &Ends) -> Point {
    std::array::from_fn(|axis| (own[axis] + own[axis + 3]) * 0.5)
}

pub fn diagonal(own: &Ends) -> f64 {
    length(std::array::from_fn(|axis| own[axis + 3] - own[axis]))
}

pub fn height(own: &Ends) -> f64 {
    own[4] - own[1]
}

/// Of the ground that it covers.
pub fn area(own: &Ends) -> f64 {
    (own[3] - own[0]) * (own[5] - own[2])
}

/// The box around all of them, None for none.
pub fn around<'a>(all: impl IntoIterator<Item = &'a Ends>) -> Option<Ends> {
    all.into_iter().copied().reduce(|one, two| {
        std::array::from_fn(|axis| {
            if axis < 3 { one[axis].min(two[axis]) } else { one[axis].max(two[axis]) }
        })
    })
}

/// How far a *point* is outside, 0 inside.
pub fn distance(own: &Ends, point: Point) -> f64 {
    length(std::array::from_fn(|axis| {
        (own[axis] - point[axis]).max(point[axis] - own[axis + 3]).max(0.0)
    }))
}

/// The distance of the middles of two boxes.
pub fn between_middles(one: &Ends, two: &Ends) -> f64 {
    let (one, two) = (middle(one), middle(two));
    length(std::array::from_fn(|axis| one[axis] - two[axis]))
}

/// How much room there is between two, 0 where they touch.
pub fn gap(one: &Ends, two: &Ends) -> f64 {
    length(std::array::from_fn(|axis| {
        (two[axis] - one[axis + 3]).max(one[axis] - two[axis + 3]).max(0.0)
    }))
}

/// The share of their common room, 0 to 1; flat ones count as a little thick.
pub fn shared(one: &Ends, two: &Ends) -> f64 {
    let thick = 0.01 * diagonal(one).max(diagonal(two));
    let (mut both, mut own, mut its) = (1.0, 1.0, 1.0);
    for axis in 0..3 {
        let (a, b, c, d) = (one[axis], one[axis + 3], two[axis], two[axis + 3]);
        both *= (b.min(d) - a.max(c) + thick).max(0.0);
        own *= b - a + thick;
        its *= d - c + thick;
    }
    if own + its > both { both / (own + its - both) } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_of_equal_ones_is_taken() {
        assert_eq!(first_least([(1, 2.0), (2, 1.0), (3, 1.0)], |one| one.1), Some((2, 1.0)));
        assert_eq!(first_most([(1, 2.0), (2, 1.0), (3, 2.0)], |one| one.1), Some((1, 2.0)));
        assert_eq!(first_most(Vec::<f64>::new(), |one| *one), None);
    }

    #[test]
    fn a_box_shares_all_of_itself() {
        let own = [0.0, 0.0, 0.0, 2.0, 3.0, 6.0];
        assert_eq!(diagonal(&own), 7.0);
        assert_eq!(shared(&own, &own), 1.0);
        assert_eq!(shared(&own, &[9.0, 9.0, 9.0, 10.0, 10.0, 10.0]), 0.0);
        assert_eq!(gap(&own, &[5.0, 0.0, 10.0, 6.0, 1.0, 11.0]), 5.0);
        assert_eq!(distance(&own, [1.0, 1.0, 1.0]), 0.0);
    }
}
