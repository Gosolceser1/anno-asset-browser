//! How evenly those walk and drive who go about on their own (S33): measured, not looked at. Only a
//! test: it prints the numbers for both games, before and after a change.
use std::collections::BTreeMap;

use anno_files::animation::Animations;
use anno_files::cfg::{Node, resolved};
use anno_files::game::Game;
use anno_files::people::{Actor, Asked, Timeline};
use anno_files::sequence::Sequences;
use anno_files::skeleton::{Layer, Skeleton};
use anno_files::whole_chain::Chains;

use crate::chain_scene;
use crate::field_workers;
use crate::fields::Farm;
use crate::shelf::Shelf;

/// Pictures a second.
const RATE: f64 = 60.0;
/// So long somebody is looked at, in seconds.
const LOOKS: f64 = 240.0;

#[derive(Default)]
struct Told {
    actors: usize,
    /// Pictures in which it moves, and those of them whose step is over 1.5 times the mean.
    steps: usize,
    jumps: usize,
    /// The most degrees that it turns in one picture, and how many are over 5.
    turn: f64,
    sharp: usize,
    /// How often it starts or stops with its whole speed from one picture to the next.
    jerks: usize,
}

fn yaw(rotation: [f64; 4]) -> f64 {
    2.0 * rotation[1].atan2(rotation[3])
}

impl Told {
    fn looks(&mut self, own: &Timeline) {
        self.actors += 1;
        let lasts = LOOKS.min((own.length - own.lead) as f64 / 1000.0);
        let places: Vec<_> = (0..(lasts * RATE) as usize)
            .map(|at| at as f64 / RATE)
            .filter(|now| own.opacity(*now) > 0.0)
            .map(|now| own.place(now))
            .collect();
        let steps: Vec<f64> = places
            .windows(2)
            .map(|two| {
                let [a, b] = [0, 1].map(|at| two[at].position);
                (b[0] - a[0]).hypot(b[2] - a[2])
            })
            .collect();
        let goes: Vec<f64> = steps.iter().copied().filter(|own| *own > 1e-7).collect();
        let mean = goes.iter().sum::<f64>() / goes.len().max(1) as f64;
        self.steps += goes.len();
        self.jumps += goes.iter().filter(|own| **own > 1.5 * mean).count();
        for (at, two) in places.windows(2).enumerate() {
            let turned = (yaw(two[1].rotation) - yaw(two[0].rotation)).to_degrees();
            let turned = (turned + 180.0).rem_euclid(360.0) - 180.0;
            self.turn = self.turn.max(turned.abs());
            self.sharp += usize::from(turned.abs() > 5.0);
            let [now, next] = [at, at + 1].map(|own| steps.get(own).copied().unwrap_or_default());
            let is_still = [now, next].map(|own| own <= 1e-7);
            self.jerks += usize::from(is_still[0] != is_still[1] && now.max(next) > 0.5 * mean);
        }
    }
}

impl std::fmt::Display for Told {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self { actors, steps, jumps, turn, sharp, jerks } = self;
        write!(to, "{actors} looked at; {steps} steps, {jumps} over 1.5 of the mean; ")?;
        write!(to, "turn at most {turn:.1} degrees a picture, {sharp} over 5; ")?;
        write!(to, "{jerks} times from standing to at least half the speed or back")
    }
}

/// How fast the feet of the model go back while they stand on the ground, in its own metres a
/// second, when it plays that *sequence*. None: it has no feet, or no such sequence.
fn treads(game: &Game, all: &Animations, cfg: &str, sequence: i64) -> Option<f64> {
    let root = Node::read(&String::from_utf8_lossy(&game.bytes(&game.loaded_cfg(cfg)).ok()?));
    let every = Sequences::read(&root).all;
    let own = every.iter().find(|own| own.id == sequence)?;
    let rule = all.rule(&root);
    let mut found = Vec::new();
    for (number, model) in root.entries("models", "MODEL").enumerate() {
        let Some(run) = own.clips.iter().find(|own| own.model == number) else { continue };
        let mesh = game.pick(&resolved(cfg, model.value("filename")))?;
        let Ok(mesh) = anno_files::rdm::read(&game.bytes(&mesh).ok()?, false) else { continue };
        let Some(skeleton) = Skeleton::of(&mesh).filter(|_| mesh.is_skinned) else { continue };
        let plays = all.of(game, cfg, &root, number).into_iter().nth(run.animation).flatten();
        let Some(plays) = plays.filter(|own| own.scale > 0.0) else { continue };
        let Ok(clip) = all.clip(game, &plays.file) else { continue };
        let Some(bound) = skeleton.bind(&clip) else { continue };
        let many = 60;
        let every = clip.seconds() / f64::from(many);
        let poses: Vec<_> = (0..many)
            .map(|at| {
                let seconds = f64::from(at) * every;
                skeleton.pose(&[Layer { clip: &clip, bound: &bound, seconds, share: 1.0 }], rule)
            })
            .collect();
        let is_foot = |name: &str| {
            let name = name.to_lowercase();
            ["foot", "toe", "hoof"].iter().any(|own| name.contains(own))
        };
        let feet = mesh.skeleton.iter().enumerate().filter(|own| is_foot(&own.1.name));
        for (joint, _) in feet {
            let ways: Option<Vec<[f64; 3]>> = poses
                .iter()
                .map(|own| skeleton.stand(own, joint).map(|own| [own[12], own[13], own[14]]))
                .collect();
            let Some(ways) = ways else { continue };
            let low = ways.iter().map(|own| own[1]).fold(f64::INFINITY, f64::min);
            let high = ways.iter().map(|own| own[1]).fold(f64::NEG_INFINITY, f64::max);
            // On the ground: the lowest tenth of its lift.
            let mut speeds: Vec<f64> = ways
                .windows(2)
                .filter(|two| two.iter().all(|own| own[1] <= low + 0.1 * (high - low)))
                .map(|two| (two[1][0] - two[0][0]).hypot(two[1][2] - two[0][2]) / every)
                .collect();
            speeds.sort_by(f64::total_cmp);
            if high - low > 0.01 && !speeds.is_empty() {
                found.push(speeds[speeds.len() / 2] * own.speed / plays.scale);
            }
        }
    }
    found.sort_by(f64::total_cmp);
    found.get(found.len() / 2).copied()
}

/// For each look and what it plays on its way: how fast it goes, and how fast its feet do.
fn feet(game: &Game, all: &[&Actor], what: &str) {
    let animations = Animations::open(game).unwrap();
    let mut known: BTreeMap<(String, i64), Vec<f64>> = BTreeMap::new();
    for own in all {
        let Some(cfg) = &own.cfg else { continue };
        let line = &own.timeline;
        for (from, until, walks) in line.movements() {
            let middle = (from + until) as f64 / 2000.0;
            let [a, b] = [0.0, 0.01].map(|own| line.place(middle + own));
            let away = (b.position[0] - a.position[0]).hypot(b.position[2] - a.position[2]);
            if let (true, Some(plays)) = (walks, line.clip(middle).0) {
                let speed = away / 0.01 / a.scale[0].max(1e-9);
                known.entry((cfg.clone(), plays)).or_default().push(speed);
            }
        }
    }
    for ((cfg, plays), mut speeds) in known {
        speeds.sort_by(f64::total_cmp);
        let goes = speeds[speeds.len() / 2];
        let name = cfg.rsplit('/').next().unwrap_or_default();
        let own = treads(game, &animations, &cfg, plays);
        let own = own.map_or("no feet".into(), |own| format!("{own:.2}, {:.2} of it", goes / own));
        println!("FEET {what} {name} {plays}: goes {goes:.2} a second, its feet {own}");
    }
}

#[test]
#[ignore = "needs the installed games: ANNO_GAMES"]
fn how_evenly_all_walk_and_drive() {
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let shelf = Shelf::read(folder.as_ref()).unwrap();
        let chains = Chains::read(&shelf.game).unwrap();
        let (mut carts, mut hands) = (Vec::new(), Vec::new());
        for own in chains.all() {
            let added = Default::default();
            let Ok(all) = chain_scene::with_carts(&shelf, &chains, own.guid, added) else {
                continue;
            };
            let lost = all.said.iter().filter(|own| own.contains("NOT DRAWN"));
            lost.for_each(|said| println!("EVEN {:?} {}: {said}", shelf.game.which, own.guid));
            carts.extend(all.goes.into_iter().map(|own| own.0));
            hands.extend(field_workers::in_scene(&shelf, &all.stands).into_iter().map(|own| own.0));
        }
        for (what, all) in [("carts", &carts), ("fields", &hands)] {
            let mut told = Told::default();
            all.iter().for_each(|own| told.looks(&own.timeline));
            println!("EVEN {:?} {what}: {told}", shelf.game.which);
            let all: Vec<&Actor> = all.iter().collect();
            feet(&shelf.game, &all, &format!("{:?} {what}", shelf.game.which));
        }
    }
}

/// How alike they are: who they are, what they play, and how many do the same at the same moment.
fn alike(all: &[Actor]) -> String {
    let (mut looks, mut plays, mut same) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    for own in all {
        *looks.entry(own.cfg.clone()).or_insert(0) += 1;
        let mut clips: Vec<_> = own.timeline.clips.iter().map(|own| own.sequence).collect();
        clips.sort_unstable();
        clips.dedup();
        *plays.entry(clips).or_insert(0) += 1;
        *same.entry(format!("{:?} {:?}", own.cfg, own.timeline)).or_insert(0) += 1;
    }
    let copies: usize = same.values().filter(|own| **own > 1).sum();
    let most = same.values().max().copied().unwrap_or(0);
    format!(
        "{} are there: {} models, {} sets of sequences, {copies} have a copy in step, at most \
         {most} the same",
        all.len(),
        looks.len(),
        plays.len(),
    )
}

/// Farms with fields (S34): who works there, and who belongs to the fields themselves, once drawn
/// by the file alone and once for each of the fields.
#[test]
#[ignore = "needs the installed games: ANNO_GAMES"]
fn how_alike_those_on_the_fields_are() {
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let shelf = Shelf::read(folder.as_ref()).unwrap();
        let owners = shelf.modules().unwrap();
        for cfg in owners.all.iter().filter_map(|own| own.files.first()) {
            let Some(farm) = Farm::of(&shelf.game, owners, &shelf.layouts, cfg) else { continue };
            let name = cfg.rsplit('/').next().unwrap_or_default();
            let hands: Vec<Actor> = field_workers::in_scene(&shelf, &farm.stands)
                .into_iter()
                .map(|own| own.0)
                .collect();
            if !hands.is_empty() {
                println!("ALIKE {:?} {name}, hands: {}", shelf.game.which, alike(&hands));
            }
            let (mut before, mut after) = (Vec::new(), Vec::new());
            for own in &farm.stands[1..] {
                let opening = crate::cast::opening(&own.cfg, &shelf.game, &shelf.catalogue);
                let Some(people) = opening.people else { continue };
                let asked = Asked::default();
                let place = own.place().position;
                before.extend(people.on(&own.cfg, &asked, &shelf.game).unwrap_or_default().actors);
                let found = people.on_at(&own.cfg, place, &asked, &shelf.game);
                after.extend(found.unwrap_or_default().actors);
            }
            if !after.is_empty() {
                println!("ALIKE {:?} {name}, by file: {}", shelf.game.which, alike(&before));
                println!("ALIKE {:?} {name}, by field: {}", shelf.game.which, alike(&after));
            }
        }
    }
}
