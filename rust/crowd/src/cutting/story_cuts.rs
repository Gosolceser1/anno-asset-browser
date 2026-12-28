//! Where the walls of a building can be cut between two stories (app/story_cuts.py, which says
//! why): under a ledge that goes all round, over a floor, where the roof starts, and along long
//! level edges where there are few of these.
use std::collections::BTreeMap;

use super::room::{Ends, area, diagonal, height, summed};
use crate::faces::Faces;

/// Heights that are told apart in a part.
const STEPS: f64 = 200.0;
/// Upward share of the normal of a flat face, and at most this of an upright one.
const LEVEL: f64 = 0.95;
const UPRIGHT: f64 = 0.1;
/// Of the part's width and depth: a ledge that goes all round.
const ROUND: f64 = 0.6;
/// Of the part's ground area: what a ledge or floor has at least.
const LEAST_FLAT: f64 = 0.03;
/// Of the sides of the part's box: what a building has at least.
const LEAST_WALLS: f64 = 0.35;
/// And an open frame, like a winding tower: cut at level edges only.
const LEAST_FRAME: f64 = 0.2;
/// Of the part's ground area: the slopes of a roof.
const LEAST_ROOF: f64 = 0.4;
/// Of the roof's area lies below the height where it starts.
const EAVES: f64 = 0.1;
/// Of the part's height: no story is lower.
const STORY: f64 = 0.15;
const MOST_CUTS: usize = 4;
/// Cuts: with fewer, level edges are looked for.
const WANTED: usize = 3;
/// Of the height above the ground: no story between those is lower, nor lower than the second
/// share of the part's diagonal.
const SEAM_STORY: f64 = 0.1;
const SEAM_FLAT: f64 = 0.05;
/// Steps: what goes through so many has one size, since a tower may stand on a wide base.
const SEAM_BAND: i64 = 10;
/// Of the way round that: how long level edges are at least.
const SEAM: f64 = 0.12;
/// Of its width and depth: how far they reach.
const SEAM_ROUND: f64 = 0.35;
/// Triangles that are looked at for them.
const SEAM_LOOKS: usize = 40_000;
/// Of the height above the ground: a higher story without such edges is cut in its middle, when
/// the part has as many triangles as `PLAIN`.
const HIGH_STORY: f64 = 0.3;
const PLAIN: usize = 100;
/// Of the part's height: so much above its cuts may hide a roof.
const TALL: f64 = 0.5;

/// The lowest and highest corner and the area of a face that slopes.
type Slope = [f64; 3];

/// The heights, lowest first, at which the part made of *faces* inside *whole* can be cut;
/// *lines*: where it comes apart anyway; *ground*: a foundation below it is no story.
pub fn heights(faces: &Faces, whole: &Ends, lines: &[f64], ground: f64) -> Vec<f64> {
    let (low, top, tall, plan) = (whole[1], whole[4], height(whole), area(whole));
    let (wide, deep) = (whole[3] - whole[0], whole[5] - whole[2]);
    let ground = low.max(ground);
    if tall <= 0.0 || plan <= 0.0 {
        return Vec::new();
    }
    let told = faces.shapes(low, tall, STEPS, LEVEL, UPRIGHT);
    let (walls, count) = (told[0], told[1] as usize);
    let (flats, slopes) = told[2..].split_at(7 * count);
    let (flats, slopes): (&[[f64; 7]], &[Slope]) = (flats.as_chunks().0, slopes.as_chunks().0);
    let least = (SEAM_STORY * (top - ground)).max(SEAM_FLAT * diagonal(whole));
    let around = 2.0 * (wide + deep);
    let seams = Seams { faces, ground, top, least };
    if walls < LEAST_WALLS * around * tall {
        let is_frame = walls >= LEAST_FRAME * around * tall;
        return if is_frame { sorted(seams.found(lines, false)) } else { Vec::new() };
    }
    let mut wanted = ledges(flats, plan, [wide, deep], low, tall);
    let roof = eaves(slopes, plan);
    wanted.extend(roof.map(|roof| [f64::INFINITY, roof]));
    wanted.sort_by(|one, two| two[0].total_cmp(&one[0]).then(two[1].total_cmp(&one[1])));
    let mut cuts: Vec<f64> = Vec::new();
    for [_area, cut] in wanted {
        let others = [low, top].into_iter().chain(lines.iter().copied());
        let room = others.chain(cuts.iter().copied()).map(|other| (cut - other).abs());
        if room.fold(f64::INFINITY, f64::min) >= STORY * tall
            && cut > ground + STORY * (top - ground)
            && cuts.len() < MOST_CUTS
        {
            cuts.push(cut);
        }
    }
    let all = |cuts: &[f64]| [lines, cuts].concat();
    if roof.is_some_and(|roof| !cuts.contains(&roof)) && cuts.len() < MOST_CUTS {
        cuts.extend(roof_above(faces, slopes, [ground, top], &all(&cuts)));
    }
    cuts.extend(seams.found(&all(&cuts), true));
    sorted(cuts)
}

fn sorted(mut own: Vec<f64>) -> Vec<f64> {
    own.sort_by(f64::total_cmp);
    own
}

struct Seams<'a> {
    faces: &'a Faces,
    ground: f64,
    top: f64,
    /// No story gets lower.
    least: f64,
}

impl Seams<'_> {
    /// More cuts where there are fewer than `WANTED`, one after the other in the highest story:
    /// where the level edges are long and go round, and rather in its middle than near its ends;
    /// without such edges in the middle of a high one, when *plain* walls may be cut.
    fn found(&self, cuts: &[f64], plain: bool) -> Vec<f64> {
        let &Seams { faces, ground, top, least } = self;
        let inside =
            cuts.iter().copied().filter(|&cut| ground + least <= cut && cut <= top - least);
        let mut levels = sorted(inside.collect());
        levels.insert(0, ground);
        levels.push(top);
        if levels.len() - 2 >= WANTED || top - ground < 2.0 * least {
            return Vec::new();
        }
        let step = (top - ground) / STEPS;
        let lengths = self.lengths(step);
        let mut found = Vec::new();
        let mut whole: Vec<f64> = Vec::new(); // the feet of the stories with nothing to cut
        while levels.len() - 2 < WANTED {
            let stories = levels.windows(2).map(|own| (own[1] - own[0], own[0]));
            let (room, low) = stories
                .filter(|(_, foot)| !whole.contains(foot))
                .reduce(|one, two| if two > one { two } else { one })
                .unwrap_or((0.0, ground));
            if room < 2.0 * least {
                break;
            }
            let mut best: Option<(f64, f64)> = None;
            for &(number, length) in &lengths {
                let cut = ground + number * step;
                let near = (cut - low).min(low + room - cut);
                if near >= least && best.is_none_or(|best| (length * near, cut) > best) {
                    best = Some((length * near, cut));
                }
            }
            let cut = match best {
                Some((_, cut)) => cut,
                None if plain && room > HIGH_STORY * (top - ground) && faces.len() >= PLAIN => {
                    low + 0.5 * room
                }
                None => {
                    whole.push(low);
                    continue;
                }
            };
            found.push(cut);
            levels.push(cut);
            levels = sorted(levels);
        }
        found
    }

    /// The number of each step whose level edges are long and go round, and their length.
    fn lengths(&self, step: f64) -> Vec<(f64, f64)> {
        let count = self.faces.len();
        let every = (count / SEAM_LOOKS).max(1);
        let share = count.div_ceil(every) as f64 / count as f64;
        let Some(sizes) = self.faces.sizes(every, self.ground, step * SEAM_BAND as f64) else {
            return Vec::new(); // no building
        };
        let sizes: BTreeMap<i64, [f64; 2]> = sizes
            .as_chunks()
            .0
            .iter()
            .map(|&[number, low, high, near, far]| (number as i64, [high - low, far - near]))
            .collect();
        let edges = self.faces.level_edges(every, self.ground, step);
        let is_long = |&&[number, length, low, high, near, far]: &&[f64; 6]| {
            sizes.get(&(number as i64).div_euclid(SEAM_BAND)).is_some_and(|&[wide, deep]| {
                length >= SEAM * 2.0 * (wide + deep) * share
                    && high - low >= SEAM_ROUND * wide
                    && far - near >= SEAM_ROUND * deep
            })
        };
        edges.as_chunks().0.iter().filter(is_long).map(|own| (own[0], own[1])).collect()
    }
}

/// The cut under a roof that slopes near the ground hid, like the seats of a theatre or the
/// sheds before a hall: looked for only where most of the part is still whole above *cuts*. It
/// has much roof above it and much wall below.
fn roof_above(faces: &Faces, slopes: &[Slope], ends: [f64; 2], cuts: &[f64]) -> Option<f64> {
    let [ground, top] = ends;
    let story = STORY * (top - ground);
    let below = cuts.iter().copied().filter(|&cut| ground < cut && cut <= top - story);
    let under = below.reduce(f64::max).unwrap_or(ground);
    if top - under <= TALL * (top - ground) {
        return None;
    }
    let hall = faces.above(under)?; // alone, without what lies before it
    let mut roof: Vec<Slope> =
        slopes.iter().filter(|slope| slope[0] >= under + story).copied().collect();
    roof.sort_by(|one, two| one.partial_cmp(two).unwrap_or(std::cmp::Ordering::Equal));
    let mut left = summed(roof.iter().map(|slope| slope[2]));
    if left < LEAST_ROOF * (hall[3] - hall[0]) * (hall[5] - hall[2]) {
        return None;
    }
    let step = (top - ground) / STEPS;
    let mut steps: BTreeMap<i64, Vec<Slope>> = BTreeMap::new();
    for slope in roof {
        steps.entry(((slope[0] - ground) / step) as i64).or_default().push(slope);
    }
    let mut best = (0.0, None);
    let mut crossed: Vec<Slope> = Vec::new(); // what starts further down
    for own in steps.values() {
        let cut = own[0][0];
        crossed.retain(|slope| slope[1] > cut + step);
        if top - cut >= story {
            let over = left - summed(crossed.iter().map(|slope| slope[2]));
            let worth = (over * (cut - under), Some(cut));
            if worth.0 > 0.0 && worth > best {
                best = worth;
            }
        }
        left -= summed(own.iter().map(|slope| slope[2]));
        crossed.extend(own);
    }
    best.1
}

/// The flat area and the cut of the heights where flat faces go all round. *flats*: a step, the
/// area that looks down and up, the lowest and highest x and z.
fn ledges(flats: &[[f64; 7]], plan: f64, across: [f64; 2], low: f64, tall: f64) -> Vec<[f64; 2]> {
    let steps: BTreeMap<i64, &[f64; 7]> = flats.iter().map(|own| (own[0] as i64, own)).collect();
    let mut found = Vec::new();
    for &step in steps.keys() {
        let near: Vec<_> = steps.range(step..step + 3).map(|(_, own)| *own).collect();
        let [down, up] = [1, 2].map(|side| summed(near.iter().map(|own| own[side])));
        let goes_round = [0, 1].into_iter().all(|axis| {
            let least = near.iter().map(|own| own[3 + axis]).fold(f64::INFINITY, f64::min);
            let most = near.iter().map(|own| own[5 + axis]).fold(f64::NEG_INFINITY, f64::max);
            most - least >= ROUND * across[axis]
        });
        if down + up >= LEAST_FLAT * plan && goes_round {
            // Under what looks down, over what is stood on.
            let edge = if down >= 0.5 * up { step } else { step + 3 };
            found.push([down + up, low + edge as f64 / STEPS * tall]);
        }
    }
    found
}

/// The height at which the roof starts, None without a roof.
fn eaves(slopes: &[Slope], plan: f64) -> Option<f64> {
    let total = summed(slopes.iter().map(|slope| slope[2]));
    if total < LEAST_ROOF * plan {
        return None;
    }
    let mut slopes = slopes.to_vec();
    slopes.sort_by(|one, two| one.partial_cmp(two).unwrap_or(std::cmp::Ordering::Equal));
    let mut left = EAVES * total;
    slopes.iter().find_map(|slope| {
        left -= slope[2];
        (left <= 0.0).then_some(slope[0])
    })
}
