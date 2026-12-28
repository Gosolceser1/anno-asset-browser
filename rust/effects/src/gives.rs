//! How what stands gives way when something heavy hits it: piece_weights.GivesWay.
use std::f64::consts::TAU;

use crate::coming::Coming;
use crate::shape::Way;

const GIVES: f64 = 0.014; // of the size: how far the whole building would give way
const SINKS: f64 = 0.05; // seconds until that is furthest,
pub const SETTLED: f64 = 0.45; // and until all is back
const BESIDE: f64 = 0.35; // of it moves what is not under the blow
const RATTLES: f64 = 0.005; // of that size: how far the lightest pieces rattle meanwhile,
const RATTLING: f64 = 14.0; // and how often a second
const MOST_FELT: usize = 6; // so many blows are felt at once, the hardest,
const LEAST_FELT: f64 = 0.0002; // and of that size: what moves nothing further than this is not

/// The way *number* hits: when, how hard, the unit way it came, how high up, and which ways are
/// under it, a bit for each.
struct Blow {
    way: usize,
    at: f64,
    hard: f64,
    along: Way,
    height: f64,
    under: Vec<u64>,
}

pub struct GivesWay {
    blows: Vec<Blow>,
    ground: f64,
    size: f64,
}

/// A Blow that is felt now, how far, and how far that makes the lightest rattle.
pub struct Felt<'a>(&'a Blow, f64, f64);

impl GivesWay {
    /// *held*: of each of the *ways* those that carry it, which come before it.
    pub fn new(ways: &[Box<dyn Coming>], held: &[Vec<usize>], ground: f64, size: f64) -> Self {
        let mut all: Vec<Vec<u64>> = Vec::with_capacity(held.len());
        for own in held {
            let mut under = vec![0_u64; held.len().div_ceil(64)];
            for &other in own {
                under[other / 64] |= 1 << (other % 64);
                for (bits, more) in under.iter_mut().zip(&all[other]) {
                    *bits |= more;
                }
            }
            all.push(under);
        }
        let mut blows: Vec<Blow> = all
            .into_iter()
            .zip(ways)
            .enumerate()
            .map(|(way, (under, own))| {
                let core = own.core();
                let (along, height) = (core.along, core.block.low[1]);
                Blow { way, at: core.hits, hard: core.weight, along, height, under }
            })
            .collect();
        blows.sort_by(|a, b| {
            let key = |one: &Blow| [one.at, one.hard, one.along[0], one.along[1], one.along[2]];
            key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal)
        });
        Self { blows, ground, size }
    }

    /// Those that are felt now, for `moved`.
    pub fn now(&self, seconds: f64) -> Vec<Felt<'_>> {
        let first = self.blows.partition_point(|blow| seconds - blow.at >= SETTLED);
        let mut found = Vec::new();
        for blow in &self.blows[first..] {
            let gone = seconds - blow.at;
            if gone <= 0.0 {
                break;
            }
            let (left, hard) = (1.0 - gone / SETTLED, self.size * blow.hard);
            let felt = gone / SINKS * (1.0 - gone / SINKS).exp() * left;
            if GIVES * hard * felt > LEAST_FELT * self.size {
                let rattles = RATTLES * hard * left * left * (TAU * RATTLING * gone).sin();
                found.push(Felt(blow, GIVES * hard * felt, rattles));
            }
        }
        found.sort_by(|a, b| b.1.total_cmp(&a.1));
        found.truncate(MOST_FELT);
        found
    }

    /// The way of the *piece* with that *way*, whose middle is so high and which is so *light*.
    pub fn moved(&self, piece: usize, way: usize, middle: f64, light: f64, now: &[Felt]) -> Way {
        let mut found = [0.0; 3];
        let rattling = [(piece as f64).cos(), 0.5, (piece as f64).sin()];
        for Felt(blow, far, rattles) in now {
            let mut far = *far;
            if way != blow.way {
                let over = blow.height - self.ground;
                far *=
                    if over > 0.0 { ((middle - self.ground) / over).clamp(0.0, 1.0) } else { 0.0 };
                let under =
                    blow.under.get(way / 64).is_some_and(|bits| bits >> (way % 64) & 1 == 1);
                far *= if under { 1.0 } else { BESIDE };
                for (at, share) in found.iter_mut().zip(rattling) {
                    *at += rattles * light * share;
                }
            }
            for (at, share) in found.iter_mut().zip(blow.along) {
                *at += share * far;
            }
        }
        found
    }
}
