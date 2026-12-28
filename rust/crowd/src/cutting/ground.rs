//! What of a model is ground: ground_of and is_flat in app/exploded_layers.py, ground_in in
//! app/exploded_shows.py.
use super::room::{Ends, around, diagonal, height};

/// Of the model's diagonal: a smaller part stays with a larger one.
pub const MAIN_SHARE: f64 = 0.3;
/// Of the model's diagonal: a lower part is ground and stays.
const FLAT_SHARE: f64 = 0.05;
/// Of the building's height: what starts below stands on the ground.
pub const STANDS_SHARE: f64 = 0.15;
/// Of the model's diagonal over the ground: what starts higher is a floor.
const RAISED: f64 = 0.01;

/// How high it stands: from the ground, where its foundation reaches below that (both games
/// build on the height 0).
pub fn rise(own: &Ends) -> f64 {
    own[4] - if own[4] > 0.0 { own[1].max(0.0) } else { own[1] }
}

/// Whether a part is only ground in the model in *whole*: low, and not up in the air like a line
/// of flags.
pub fn is_flat(own: &Ends, whole: &Ends) -> bool {
    let thin = FLAT_SHARE * diagonal(whole);
    height(own) < thin && own[1] < whole[4] - rise(whole) + thin
}

/// Which of *boxes* are the ground of the others: flat, wide and at the bottom.
pub fn ground_of(boxes: &[Ends]) -> Vec<bool> {
    let Some(whole) = around(boxes) else { return Vec::new() };
    // From the ground, not from the foot of a deep foundation.
    let lowest = whole[4] - (1.0 - STANDS_SHARE) * rise(&whole);
    let least = MAIN_SHARE * diagonal(&whole);
    let grounds = |own: &Ends| diagonal(own) >= least && is_flat(own, &whole) && own[1] < lowest;
    boxes.iter().map(grounds).collect()
}

/// Which pieces, in *boxes*, are ground; *parts*: the numbers of the pieces of each part.
pub fn ground_in(boxes: &[Ends], parts: &[Vec<usize>]) -> Vec<bool> {
    let whole_parts: Vec<Ends> =
        parts.iter().filter_map(|own| around(own.iter().map(|&piece| &boxes[piece]))).collect();
    let mut found = ground_of(boxes); // a ruin is one part with the rubble it stands on
    for (own, is_ground) in parts.iter().zip(ground_of(&whole_parts)) {
        if is_ground {
            own.iter().for_each(|&piece| found[piece] = true);
        }
    }
    let Some(whole) = around(boxes) else { return found };
    // The lowest floor of a house is as flat and wide, and all its walls are on it: it is over
    // the ground, not in it.
    let step = RAISED * diagonal(&whole);
    let tops = boxes.iter().zip(&found).filter(|(own, is)| **is && own[4] >= -step);
    let level = tops.map(|(own, _)| own[4]).fold(f64::INFINITY, f64::min);
    found.iter_mut().zip(boxes).for_each(|(is, own)| *is &= own[1] <= level + step);
    found
}
