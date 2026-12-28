//! Which small things are one: a basket is woven from several (`joined` in app/small_things.py).
use crate::boxes::Ends;

/// The numbers of the rule.
#[repr(C)]
pub struct Alike {
    /// Of the larger one's diagonal: the smaller one has at least this.
    pub size: f64,
    /// Of the smaller one's room: so much of it is in the larger one.
    pub shared: f64,
    /// Of the larger one's diagonal: so thick even flat ones are.
    pub thick: f64,
}

/// Give each of *boxes*, which are in the order of their lowest x, in *groups* the number of one
/// that it is one with, the same for all of these. None when a number is none.
pub fn join(boxes: &[Ends], diagonals: &[f64], rule: &Alike, groups: &mut [u32]) -> Option<()> {
    if boxes.len() != diagonals.len()
        || boxes.len() != groups.len()
        || !boxes.as_flattened().iter().chain(diagonals).all(|value| value.is_finite())
    {
        return None;
    }
    let mut parents: Vec<usize> = (0..boxes.len()).collect();
    let mut open: Vec<usize> = Vec::new();
    for (place, one) in boxes.iter().enumerate() {
        open.retain(|&other| boxes[other][3] >= one[0]);
        for &other in &open {
            if are_one((one, diagonals[place]), (&boxes[other], diagonals[other]), rule) {
                let (from, to) = (root(&mut parents, place), root(&mut parents, other));
                parents[from] = to;
            }
        }
        open.push(place);
    }
    for (place, group) in groups.iter_mut().enumerate() {
        *group = root(&mut parents, place) as u32;
    }
    Some(())
}

fn root(parents: &mut [usize], mut one: usize) -> usize {
    while parents[one] != one {
        parents[one] = parents[parents[one]];
        one = parents[one];
    }
    one
}

fn are_one(one: (&Ends, f64), two: (&Ends, f64), rule: &Alike) -> bool {
    let ((small, size), (large, across)) = if two.1 < one.1 { (two, one) } else { (one, two) };
    if size < rule.size * across {
        return false;
    }
    let thick = rule.thick * across;
    let (mut both, mut own) = (1.0, 1.0);
    for axis in 0..3 {
        let (low, high) = (small[axis], small[axis + 3]);
        both *= (high.min(large[axis + 3]) - low.max(large[axis]) + thick).max(0.0);
        own *= high - low + thick;
    }
    both >= rule.shared * own
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULE: Alike = Alike { size: 0.4, shared: 0.5, thick: 0.01 };

    fn cube(at: f64, size: f64) -> Ends {
        [at, 0.0, 0.0, at + size, size, size]
    }

    #[test]
    fn what_shares_its_room_is_one() {
        let boxes = [cube(0.0, 1.0), cube(0.1, 1.0), cube(0.2, 0.1), cube(5.0, 1.0)];
        let mut groups = [9; 4];
        join(&boxes, &[1.7, 1.7, 0.17, 1.7], &RULE, &mut groups).unwrap();
        assert_eq!(groups[0], groups[1]);
        assert_eq!([groups[2], groups[3]], [2, 3]);
    }

    #[test]
    fn what_does_not_fit_is_refused() {
        assert!(join(&[cube(0.0, 1.0)], &[], &RULE, &mut [0]).is_none());
        assert!(join(&[cube(f64::NAN, 1.0)], &[1.0], &RULE, &mut [0]).is_none());
    }
}
