//! What answers to the blows of each show, by numbers: who stands around the model, the air that
//! blows at flags and dust, the plants, the banners. A show that hits hard and moves nobody has
//! spectators.
use anno_effects::coming::Coming;
use anno_effects::pushed::Pushes;
use anno_effects::shape::{length, shorter};

use super::*;
use crate::swaying::Blower;

const EVERY: f64 = 0.05; // seconds between two looks
const RINGS: [f64; 3] = [0.35, 0.5, 0.7]; // sizes of the model from its middle
const SIDES: usize = 12;
const LEANS: f64 = 0.02; // radians: less than that is not seen
const STEPS: f64 = 0.004; // sizes: nor is a way as short as that

/// Points on the ground around the model.
fn around(whole: &Block) -> Vec<Way> {
    let [x, _, z] = whole.middle();
    let on = |far: f64| {
        (0..SIDES).map(move |side| {
            let angle = std::f64::consts::TAU * side as f64 / SIDES as f64;
            let out = far * whole.diagonal();
            [x + out * angle.cos(), whole.low[1].max(0.0), z + out * angle.sin()]
        })
    };
    RINGS.into_iter().flat_map(on).collect()
}

/// One line of the table: the hardest blow and how many there are; how many of those around are
/// moved and how far the first leans; the strongest air, shaking and flapping; the wind.
fn row(show: &Show, name: &str, whole: &Block) -> String {
    let (feet, size) = (around(whole), whole.diagonal());
    let mut moved = vec![false; feet.len()];
    let [mut leans, mut air, mut sways, mut flaps] = [0.0_f64; 4];
    for step in 0..(show.seconds() / EVERY) as usize {
        let at = step as f64 * EVERY;
        for (own, &feet) in moved.iter_mut().zip(&feet) {
            let pose = match &show.plan {
                Plan::Together(own) => own.plays(at).and_then(|then| own.rise.push(then, feet)),
                Plan::Apart(own) => own
                    .times
                    .at(at)
                    .filter(|_| at > 0.0)
                    .and_then(|(then, gone)| Pushes::push(&own.flight, then, gone, feet, feet)),
            };
            if let Some(pose) = pose {
                let far = length(pose.way);
                *own |= pose.angle.abs() > LEANS || far > STEPS * size;
                leans = leans.max(pose.angle.abs());
            }
        }
        let blows = show.air(at).1;
        for [x, _, z] in &feet {
            let [a, b] = blows([*x, *z]);
            air = air.max(a.hypot(b));
        }
        sways = show.sways(at).iter().fold(sways, |most, own| most.max(own[3]));
        flaps = show.flaps(at).iter().fold(flaps, |most, own| most.max(own[3]));
    }
    let groups = 0..show.groups().len();
    let hits: Vec<f64> = groups
        .flat_map(|own| show.landings(own, 0.0, show.seconds()))
        .map(|own| own.hard)
        .collect();
    let hardest = hits.iter().copied().fold(0.0, f64::max);
    let many = moved.iter().filter(|own| **own).count();
    let of = feet.len();
    let wind = if Blower::of(name).is_some() { "wind" } else { "-" };
    format!(
        "{hardest:.2} | {} | {many} of {of} | {:.0} | {air:.1} | {sways:.1} | {flaps:.2} | {wind}",
        hits.len(),
        leans.to_degrees()
    )
}

/// ANNO_GAMES: both. FILES: these objects, with ; between.
#[test]
#[ignore = "reads the installed games of ANNO_GAMES"]
fn who_answers_to_each_show() {
    let told = |name: &str| std::env::var(name).unwrap_or_default();
    let (games, files) = (told("ANNO_GAMES"), told("FILES"));
    let (old, new) = games.split_once(';').unwrap();
    for (folder, which) in [(old, Which::Anno1800), (new, Which::Anno117)] {
        let stage = Stage::read(folder.as_ref(), which);
        for file in files.split(';').filter(|own| stage.shelf.game.has(own)) {
            let mut model = stage.shelf.model(file, Picks::default()).unwrap();
            let pieces = Pieces::new(&mut model).unwrap();
            for name in names_of(Some(which)) {
                let side = side_of(name, FRONT).unwrap();
                let toward = [side.sin(), side.cos()];
                let (manner, stone) = (&stage.manner, &stage.stone);
                let show = Show::new(name, &pieces, toward, manner, stone, stage.weapons);
                let row = show.map(|own| row(&own, name, &pieces.whole()));
                let row = row.unwrap_or_else(|| "does not begin".to_owned());
                println!("REACTS {which:?} | {file} | {name} | {row}");
            }
        }
    }
}

/// How far a piece moves in the seconds *from* to *until*, in sizes of the model a second.
fn speed(way: &dyn Coming, block: &Block, [from, until]: [f64; 2]) -> f64 {
    let size = way.core().site.scene.size;
    let (one, two) = (way.at(from), way.at(until));
    let turned = 0.5 * block.diagonal() * shorter(two.angle - one.angle).abs();
    (length(minus(two.way, one.way)) + turned) / size / (until - from)
}

/// ANNO_GAMES: both. FILES: these objects, with ; between. What builds an object up: how fast its
/// heaviest and its lightest piece are in the first and the last tenth of a second of their way,
/// at the fastest, and in the tenth after they hit.
#[test]
#[ignore = "reads the installed games of ANNO_GAMES"]
fn what_is_heavy_starts_slowly_and_stops_hard() {
    let told = |name: &str| std::env::var(name).unwrap_or_default();
    let (games, files) = (told("ANNO_GAMES"), told("FILES"));
    let (old, new) = games.split_once(';').unwrap();
    for (folder, which) in [(old, Which::Anno1800), (new, Which::Anno117)] {
        let stage = Stage::read(folder.as_ref(), which);
        for file in files.split(';').filter(|own| stage.shelf.game.has(own)) {
            let mut model = stage.shelf.model(file, Picks::default()).unwrap();
            let pieces = Pieces::new(&mut model).unwrap();
            for name in names_of(Some(which)) {
                let side = side_of(name, FRONT).unwrap();
                let toward = [side.sin(), side.cos()];
                let (manner, stone) = (&stage.manner, &stage.stone);
                let show = Show::new(name, &pieces, toward, manner, stone, stage.weapons);
                let Some(Plan::Together(own)) = show.map(|own| own.plan) else { continue };
                let comes = own.rise.ways.iter().filter(|own| own.core().lasts > 0.0);
                let mut ways: Vec<_> = comes.collect();
                ways.sort_by(|a, b| a.core().weight.total_cmp(&b.core().weight));
                for (kind, way) in [("heaviest", ways.last()), ("lightest", ways.first())] {
                    let Some(way) = way else { continue };
                    let core = way.core();
                    let (from, hits) = (core.starts, core.hits);
                    let speed = |from: f64| speed(way.as_ref(), &core.block, [from, from + 0.1]);
                    let steps = (core.lasts / 0.05) as usize;
                    let fastest = (0..steps).map(|own| speed(from + 0.05 * own as f64));
                    println!(
                        "HEAVY {which:?} | {file} | {name} | {kind} {:.2} | {:.2} s \
                         | {:.2} | {:.2} | {:.2} | {:.2}",
                        core.weight,
                        core.lasts,
                        speed(from),
                        fastest.fold(0.0, f64::max),
                        speed(hits - 0.1),
                        speed(hits)
                    );
                }
            }
        }
    }
}
