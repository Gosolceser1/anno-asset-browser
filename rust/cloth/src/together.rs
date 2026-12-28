//! All cloths of a picture at once, on several cores: none knows of another one.
use std::num::NonZero;
use std::thread;

use crate::solver::{Cloth, Step};

/// At most so many cores: the picture needs the others.
const CORES: usize = 4;
/// Particles that are worth a core of their own: fewer are done before it has begun.
const WORTH: usize = 700;

/// Advance each of *cloths* by its step.
pub fn step_all(cloths: Vec<(&mut Cloth, &Step)>) {
    let many: usize = cloths.iter().map(|(cloth, _)| cloth.now.len()).sum();
    let free = thread::available_parallelism().map_or(1, NonZero::get).div_ceil(2);
    let cores = (many / WORTH).min(CORES).min(free).min(cloths.len());
    if cores < 2 {
        step_each(cloths);
        return;
    }
    let mut parts = shared_out(cloths, cores).into_iter();
    let own = parts.next();
    thread::scope(|scope| {
        for part in parts {
            scope.spawn(|| step_each(part));
        }
        step_each(own.unwrap_or_default());
    });
}

fn step_each(cloths: Vec<(&mut Cloth, &Step)>) {
    for (cloth, step) in cloths {
        cloth.step(step);
    }
}

/// *cloths* in *count* parts that take about as long: the largest first, each to the part that
/// has the least so far.
fn shared_out<'a>(
    mut cloths: Vec<(&'a mut Cloth, &'a Step)>,
    count: usize,
) -> Vec<Vec<(&'a mut Cloth, &'a Step)>> {
    cloths.sort_by_key(|(cloth, _)| std::cmp::Reverse(cloth.now.len()));
    let mut parts: Vec<(usize, Vec<_>)> = (0..count).map(|_| (0, Vec::new())).collect();
    for own in cloths {
        if let Some((much, part)) = parts.iter_mut().min_by_key(|(much, _)| *much) {
            *much += own.0.now.len();
            part.push(own);
        }
    }
    parts.into_iter().map(|(_, part)| part).collect()
}
