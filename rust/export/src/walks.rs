//! Where somebody walks, for Blender: a node carries them along their way, and says when they are where, when they are
//! seen and what they do meanwhile. They begin with a lead that is seen once, and then repeat what is between it and
//! the end (`anno_files::people::Timeline`).
use anno_files::cfg::Place;
use anno_files::json::Json;
use anno_files::people::Timeline;
use anno_files::sequence::Run;

use crate::glb::object;

/// Seconds: a way is asked so often, and kept where it is not straight from one mark to the next.
const EVERY: f64 = 0.01;
/// Seconds: so shortly before a mark lies what a jump leaves.
const BEFORE: f64 = 0.0005;
/// How far a mark that is left out may lie from the straight way, in tiles, and as part of a turn.
const APART: f64 = 1e-4;

const SECOND: f64 = 1000.0;

/// The time; x, y and z; the y and the w of the turn, which is about the upright axis; the size.
type Row = [f64; 7];

fn row(at: f64, own: Place) -> Row {
    let [x, y, z] = own.position;
    [at, x, y, z, own.rotation[1], own.rotation[3], own.scale[0]]
}

/// Whether *own* lies on the straight way between the two others.
fn is_between(first: &Row, own: &Row, last: &Row) -> bool {
    let share = (own[0] - first[0]) / (last[0] - first[0]);
    (1..own.len()).all(|at| (first[at] + (last[at] - first[at]) * share - own[at]).abs() < APART)
}

/// The rows from which nobody can tell that there were more.
fn thinned(all: &[Row]) -> Vec<Row> {
    let mut kept: Vec<Row> = Vec::new();
    let mut first = 0;
    for last in 1..all.len() {
        let is_straight = last == first + 1
            || all[first + 1..last].iter().all(|own| is_between(&all[first], own, &all[last]));
        if !is_straight {
            kept.push(all[first]);
            first = last - 1;
        }
    }
    kept.extend(all.get(first).copied());
    kept.extend(all.last().copied().filter(|_| all.len() > first + 1));
    kept
}

/// Where they are, from the beginning to the end of the *timeline*.
fn way(timeline: &Timeline) -> Vec<Row> {
    let end = timeline.length as f64 / SECOND;
    let marks =
        timeline.motion.iter().map(|own| own.0).chain(timeline.scales.iter().map(|own| own.0));
    let mut marks: Vec<f64> =
        marks.map(|own| own as f64 / SECOND).filter(|&own| own < end).collect();
    marks.extend([0.0, timeline.lead as f64 / SECOND]);
    marks.sort_by(f64::total_cmp);
    marks.dedup();
    let ends: Vec<f64> = marks.iter().skip(1).copied().chain([end]).collect();
    let mut found = Vec::new();
    for (from, until) in marks.into_iter().zip(ends) {
        let last = (until - BEFORE).max(from);
        let steps = ((last - from) / EVERY).floor() as usize;
        let times = (0..=steps).map(|own| from + own as f64 * EVERY).chain([last]);
        let all: Vec<Row> = times.map(|at| row(at, timeline.place(at))).collect();
        found.extend(thinned(&all));
    }
    found.dedup_by(|own, before| own[0] <= before[0]);
    found
}

/// What the file says of them. *name*: what a sequence is called there.
pub fn told(timeline: &Timeline, name: impl Fn(i64) -> String) -> Json {
    let list = |own: &[f64]| own.iter().copied().collect::<Json>();
    let second = |own: i64| own as f64 / SECOND;
    let keys = way(timeline).iter().map(|own| list(own)).collect();
    let seen = timeline.opacity.iter().map(|&(at, share)| list(&[second(at), share])).collect();
    let ends = timeline.clips.iter().skip(1).map(|own| own.at).chain([timeline.length]);
    let mut plays = Vec::new();
    for (own, end) in timeline.clips.iter().zip(ends).filter(|(own, end)| own.at < *end) {
        let Some(sequence) = own.sequence.filter(|&own| own > 0) else { continue };
        plays.push(object([
            ("from", second(own.at).into()),
            ("to", second(end).into()),
            ("since", second(own.since).into()),
            ("plays", Json::Text(name(sequence))),
        ]));
    }
    object([
        ("lead", second(timeline.lead).into()),
        ("length", second(timeline.length).into()),
        ("keys", Json::List(keys)),
        ("seen", Json::List(seen)),
        ("plays", Json::List(plays)),
    ])
}

/// Whether what is there in the *runs* is there all the time that repeats.
pub fn is_always(timeline: &Timeline, runs: &[Run]) -> bool {
    let end = timeline.length as f64 / SECOND;
    let mut until = timeline.lead as f64 / SECOND;
    for own in runs {
        if own.start > until + BEFORE {
            return false;
        }
        until = until.max(own.end);
    }
    until + BEFORE >= end
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::game::Game;
    use anno_files::parts::{Around, Wish, whole};
    use anno_files::people::People;
    use anno_files::sequence::Play;

    #[test]
    fn a_straight_way_needs_two_rows() {
        let row = |at: f64, x: f64| [at, x, 0.0, 0.0, 0.0, 1.0, 1.0];
        let all: Vec<Row> = (0..9).map(|own| row(f64::from(own), f64::from(own.min(4)))).collect();
        assert_eq!(thinned(&all), [row(0.0, 0.0), row(4.0, 4.0), row(8.0, 4.0)]);
        assert_eq!(thinned(&all[..2]), all[..2]);
        assert_eq!(thinned(&all[..1]), all[..1]);
    }

    /// Everybody at five buildings: between the rows they are where the timeline has them.
    #[test]
    #[ignore = "needs both games"]
    fn the_rows_hold_the_whole_way() {
        let names = [
            "data/graphics/buildings/production/heavy_02/heavy_02.cfg",
            "data/graphics/buildings/residence/residence_tier05_01/residence_tier05_01.cfg",
            "data/graphics/buildings/public/market_01/market_01.cfg",
            "data/base/graphics/roman_celtic/infrastructure/marsh_drainage_pump/marsh_drainage_pump.cfg",
            "data/base/graphics/roman/buildings/residences/residence_tier01_01/residence_tier01_01.cfg",
        ];
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let everybody = People::read(&game, 1).unwrap();
            let around = Around { people: Some(&everybody), ..Around::default() };
            let (mut people, mut rows, mut times, mut worst) = (0, 0, 0, 0.0_f64);
            for name in names.iter().filter(|own| game.has(own)) {
                let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
                for own in whole(name, &around, &wish, &game).people {
                    let timeline = &own.actor.timeline;
                    let keys = way(timeline);
                    (people, rows) = (people + 1, rows + keys.len());
                    let end = timeline.length as f64 / SECOND;
                    let many = (end / 0.037) as usize;
                    for at in (0..many).map(|own| own as f64 * 0.037) {
                        let after = keys.partition_point(|own| own[0] <= at);
                        let first = &keys[after - 1];
                        let Some(last) = keys.get(after) else { continue };
                        if last[0] - first[0] < 2.0 * BEFORE {
                            continue; // a jump
                        }
                        let share = (at - first[0]) / (last[0] - first[0]);
                        let real = row(at, timeline.place(at));
                        let off = (1..real.len())
                            .map(|own| first[own] + (last[own] - first[own]) * share - real[own]);
                        worst = off.fold(worst, |most, own| most.max(own.abs()));
                        times += 1;
                    }
                }
            }
            println!(
                "{:?}: {people} people, {rows} rows, {times} moments, off by {worst}",
                game.which
            );
            assert!(people > 0 && worst < 3e-3);
        }
    }
}
