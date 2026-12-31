//! What stands in the free ground around a building of Anno 117, and who goes there
//! (`anno_files::free_area` has the game's rules and numbers): hives, cages, nets, animals, and
//! workers who go from one to the next.
//!
//! CLOSE, not exact: the places keep all rules of the game, but its own numbers for them are not
//! readable. OURS: a worker comes from the gate of the building and goes back to it, the next one
//! comes as soon as he is gone, and they go straight and only round their own building.
use anno_files::carts::Look;
use anno_files::cfg::{Node, Place};
use anno_files::free_area::{FreeAreas, Own, Rules, many};
use anno_files::game::Game;
use anno_files::people::Actor;
use anno_files::sequence::Sequences;
use anno_files::work_area::Tile;

use crate::cast::fitted;
use crate::chain_carts::picked;
use crate::dice::Dice;
use crate::hunt::Body;
use crate::woodcutters::{Hut, Leg, far, kept, told};

/// OURS, thousandths of a second: so long it goes before it begins again, as the trees do.
const LASTS: f64 = 1_800_000.0;
/// OURS: at the beginning they are at it for so long.
const BEFORE: f64 = 600_000.0;

/// Where it happens.
pub struct Ground<'a> {
    pub hut: &'a Hut,
    /// The tiles of its area, and those of them on which nothing stands.
    pub all: &'a [Tile],
    pub free: &'a [Tile],
    /// How much of what it needs is free, in tiles, and how much it needs.
    pub feeds: [f64; 2],
    /// Where the building stands in the world, x and z.
    pub at: [f64; 2],
}

/// From 0 to 1.
fn chance(dice: &Dice) -> f64 {
    f64::from(dice.roll()) / f64::from(u32::MAX)
}

fn within(dice: &Dice, [least, most]: [f64; 2]) -> f64 {
    least + (most - least) * chance(dice)
}

/// One of 0 to *last*, that one too.
fn one_of(dice: &Dice, last: usize) -> usize {
    ((chance(dice) * (last + 1) as f64) as usize).min(last)
}

/// Whether that point lies on one of these *tiles*.
fn is_on(tiles: &[Tile], [x, z]: [f64; 2]) -> bool {
    tiles.iter().any(|own| {
        let [right, up] = [x - own.middle[0], z - own.middle[1]];
        // Which of its quarters: +x, +z, -x, -z.
        let quarter = match right.abs() >= up.abs() {
            true => usize::from(right < 0.0) * 2,
            false => 1 + usize::from(up < 0.0) * 2,
        };
        right.abs() <= 0.5 && up.abs() <= 0.5 && own.quarters[quarter]
    })
}

impl Ground<'_> {
    /// The box around the area: the least and the most x, and z.
    fn bounds(&self) -> [[f64; 2]; 2] {
        [0, 1].map(|axis| {
            let all = self.all.iter().map(|own| own.middle[axis]);
            let ends = all.fold([f64::INFINITY, f64::NEG_INFINITY], |own, at| {
                [own[0].min(at - 0.5), own[1].max(at + 0.5)]
            });
            // The game cuts them to whole tiles.
            ends.map(|own| (own + self.at[axis]).trunc() - self.at[axis])
        })
    }

    fn point(&self, dice: &Dice) -> [f64; 2] {
        self.bounds().map(|own| within(dice, own))
    }

    /// Where the next thing stands beside *others*.
    fn place(&self, rules: &Rules, dice: &Dice, others: &[[f64; 2]]) -> Option<[f64; 2]> {
        let is_good = |own: &[f64; 2]| {
            far(*own, [0.0; 2]) > rules.away
                && others.iter().all(|other| far(*own, *other) >= rules.apart)
                && is_on(self.free, *own)
        };
        let drawn = (0..rules.tries).map(|_| self.point(dice)).filter(is_good);
        let all: Vec<_> = drawn.take(rules.kept).collect();
        let last = all.len().checked_sub(1)?;
        all.get(one_of(dice, last)).copied()
    }
}

/// What one model of a worker can do: its way to a thing, its work there, its way home; a way with
/// tiles a second.
#[derive(Clone, Debug)]
struct Worker {
    goes: (i64, f64),
    works: i64,
    goes_home: (i64, f64),
}

/// What one model of a thing can do.
#[derive(Clone, Debug)]
struct Thing {
    rests: i64,
    is_worked: i64,
    /// None: it stays where it is.
    walks: Option<(i64, f64)>,
}

/// The first of these that the .cfg has, with its speed.
fn first(all: &Sequences, wanted: &[i64]) -> Option<(i64, f64)> {
    let of = |id: &i64| all.all.iter().find(|own| own.id == *id);
    wanted.iter().find_map(of).map(|own| (own.id, own.speed))
}

fn sequences(game: &Game, file: &str) -> Option<Sequences> {
    let text = game.bytes(&game.loaded_cfg(file)).ok()?;
    Some(Sequences::read(&Node::read(&String::from_utf8_lossy(&text))))
}

impl Worker {
    fn read(game: &Game, file: &str, rules: &Rules) -> Option<Self> {
        let all = sequences(game, file)?;
        let moves = |wanted: &[i64]| first(&all, wanted).filter(|own| own.1 > 0.0);
        let goes_home = moves(&rules.goes_home)?;
        Some(Self { goes: moves(&rules.goes)?, works: first(&all, &rules.works)?.0, goes_home })
    }
}

impl Thing {
    /// What it plays need not be in the .cfg: an eel box has no sequences at all.
    fn read(game: &Game, file: &str, rules: &Rules, moves: bool) -> Option<Self> {
        let all = sequences(game, file)?;
        let plays = |wanted: &[i64]| {
            first(&all, wanted).map(|own| own.0).or(wanted.first().copied()).unwrap_or_default()
        };
        if !moves {
            let (rests, is_worked) = (plays(&rules.rests), plays(&rules.is_worked));
            return Some(Self { rests, is_worked, walks: None });
        }
        let stands = plays(&rules.idles);
        let walks = first(&all, &rules.walks).filter(|own| own.1 > 0.0)?;
        Some(Self { rests: stands, is_worked: stands, walks: Some(walks) })
    }
}

/// A thing: what it did in each life, and what it does now.
#[derive(Default)]
struct Set {
    body: Option<Body>,
    /// So long it stands before it goes on, and whether somebody comes for it.
    left: f64,
    is_reserved: bool,
    lives: Vec<Vec<Leg>>,
}

/// What a worker does; with it which thing it is for, and until when.
#[derive(Clone, Copy)]
enum Does {
    Goes(usize),
    Works(usize, f64),
    GoesHome,
}

#[derive(Default)]
struct Goer {
    body: Option<(Body, Does)>,
    lives: Vec<Vec<Leg>>,
}

/// What all do until `LASTS`: the things, then the workers. *things*, *workers*: how each is.
fn lives(
    ground: &Ground,
    own: &Own,
    rules: &Rules,
    [things, workers]: [&[usize]; 2],
    (thing, worker): (&[Thing], &[Worker]),
    dice: &Dice,
) -> [Vec<Vec<Vec<Leg>>>; 2] {
    let mut sets: Vec<Set> = things.iter().map(|_| Set::default()).collect();
    let mut goers: Vec<Goer> = workers.iter().map(|_| Goer::default()).collect();
    let [x, z] = ground.at;
    let mut now = -BEFORE;
    let rests = |set: &mut Set, plays: i64, now: f64| {
        if let Some(body) = &mut set.body {
            body.stands(now, plays);
        }
        set.left = within(dice, rules.stands);
    };
    // The places of a fixed one do not change: tried once for each count.
    let mut is_full = false;
    while now < LASTS {
        let places = |sets: &[Set]| -> Vec<[f64; 2]> {
            sets.iter().filter_map(|own| Some(own.body.as_ref()?.place(now))).collect()
        };
        let next = sets.iter().position(|own| own.body.is_none()).filter(|_| !is_full);
        let mut is_set = false;
        if let Some(next) = next {
            let others = places(&sets);
            let seed = z.trunc() + x.trunc() + others.len() as f64;
            let seeded = own.is_fixed.then(|| Dice::fixed(&format!("free area {seed}")));
            match ground.place(rules, seeded.as_ref().unwrap_or(dice), &others) {
                Some(at) => {
                    let rest = thing[things[next]].rests;
                    sets[next].body = Some(Body::new(at, now, rest));
                    sets[next].left = within(dice, rules.stands);
                    is_set = true;
                }
                None => is_full = own.is_fixed,
            }
        }
        let next = goers.iter().position(|own| own.body.is_none()).filter(|_| !is_set);
        if let Some(next) = next {
            let count = sets.len();
            let from = if count > 0 { one_of(dice, count) } else { 0 };
            let is_free = |at: &usize| sets[*at].body.is_some() && !sets[*at].is_reserved;
            let found = (0..count).map(|own| (from + own) % count).find(is_free);
            if let Some(at) = found {
                sets[at].is_reserved = true;
                rests(&mut sets[at], thing[things[at]].is_worked, now);
                let to = sets[at].body.as_ref().map_or([0.0; 2], |own| own.place(now));
                let goes = worker[workers[next]].goes;
                let mut body = Body::new(ground.hut.gate, now, goes.0);
                body.goes(now, to, ground.hut, goes);
                goers[next].body = Some((body, Does::Goes(at)));
            }
        }
        now += rules.tick;
        for (set, how) in sets.iter_mut().zip(things) {
            let how = &thing[*how];
            let (Some(walks), Some(body)) = (how.walks, &mut set.body) else { continue };
            if body.way.is_some() {
                if body.is_there(now) {
                    rests(set, how.rests, now);
                }
                continue;
            }
            set.left -= rules.tick;
            if !set.is_reserved && set.left < 0.0 {
                // The game goes to any point of the box to which there is a way.
                let mut to = (0..rules.way_tries).map(|_| ground.point(dice));
                if let Some(to) = to.find(|own| is_on(ground.free, *own)) {
                    body.goes(now, to, ground.hut, walks);
                }
            }
        }
        for (goer, how) in goers.iter_mut().zip(workers) {
            let how = &worker[*how];
            let Some((body, does)) = &mut goer.body else { continue };
            match *does {
                Does::Goes(at) => {
                    let to = sets[at].body.as_ref().map_or(body.at, |own| own.place(now));
                    if body.is_there(now) || far(body.place(now), to) < own.near {
                        body.stands(now, how.works);
                        *does = Does::Works(at, now + rules.works_for);
                    }
                }
                Does::Works(at, until) if now > until => {
                    let set = &mut sets[at];
                    set.is_reserved = false;
                    if let Some(mut gone) = set.body.take_if(|_| own.is_taken) {
                        gone.ends(now + rules.fades[1]);
                        set.lives.push(gone.legs);
                    } else {
                        rests(set, thing[things[at]].rests, now);
                    }
                    body.goes(now, ground.hut.gate, ground.hut, how.goes_home);
                    *does = Does::GoesHome;
                }
                Does::Works(..) => (),
                Does::GoesHome => {
                    if body.is_there(now) {
                        body.ends(now);
                        goer.lives.push(std::mem::take(&mut body.legs));
                        goer.body = None;
                    }
                }
            }
        }
    }
    let cut = |lives: Vec<Vec<Leg>>, body: Option<Body>| {
        let last = body.map(|mut own| {
            own.ends(now);
            own.legs
        });
        let all = lives.into_iter().chain(last).map(|own| kept(own, 0.0, LASTS));
        all.filter(|own: &Vec<Leg>| !own.is_empty()).collect()
    };
    let sets = sets.into_iter().map(|own| cut(own.lives, own.body)).collect();
    let goers = goers.into_iter().map(|own| cut(own.lives, own.body.map(|own| own.0)));
    [sets, goers.collect()]
}

/// What stands in the area of that *building* and who goes there, for `parts::walkers`; and what
/// is to be said of them.
pub fn of(
    game: &Game,
    all: &FreeAreas,
    building: i64,
    ground: &Ground,
) -> (Vec<(Actor, Place)>, Vec<String>) {
    let Some(own) = all.of(building) else { return Default::default() };
    let Some(rules) = &all.rules else {
        let lost = all.lost.iter().map(|own| format!("NOT DRAWN: things in its free area: {own}"));
        return (Vec::new(), lost.collect());
    };
    let dice = Dice::of("free area");
    let mut said = Vec::new();
    let [free, needed] = ground.feeds;
    let mut chosen = |looks: &[Look], most: f64, what: &str, lack: &[bool]| -> Vec<usize> {
        let count = many(most, free, needed);
        if looks.is_empty() && count > 0 {
            said.push(format!("NOT DRAWN: {what} in its free area: the game names no model"));
        }
        let of = |own: &Look| looks.iter().position(|one| one == own);
        let one = || picked(looks, dice.roll()).and_then(of).filter(|own| !lack[*own]);
        (0..count).filter_map(|_| one()).collect()
    };
    let thing: Vec<_> =
        own.things.iter().map(|one| Thing::read(game, &one.file, rules, own.moves)).collect();
    let worker: Vec<_> =
        own.workers.iter().map(|one| Worker::read(game, &one.file, rules)).collect();
    let lack: Vec<_> = thing.iter().map(Option::is_none).collect();
    let things = chosen(&own.things, own.most_things, "the things", &lack);
    let lack: Vec<_> = worker.iter().map(Option::is_none).collect();
    let workers = chosen(&own.workers, own.most_workers, "the workers", &lack);
    let files = own.things.iter().zip(thing.iter().map(Option::is_none));
    let files = files.chain(own.workers.iter().zip(worker.iter().map(Option::is_none)));
    for (one, _) in files.filter(|own| own.1) {
        said.push(format!("NOT DRAWN: {}: it lacks a movement of a free area", one.file));
    }
    // Those that lack something are in neither list.
    let whole = Thing { rests: 0, is_worked: 0, walks: None };
    let thing: Vec<_> = thing.into_iter().map(|own| own.unwrap_or_else(|| whole.clone())).collect();
    let none = Worker { goes: (0, 1.0), works: 0, goes_home: (0, 1.0) };
    let worker: Vec<_> =
        worker.into_iter().map(|own| own.unwrap_or_else(|| none.clone())).collect();
    let [sets, goers] = lives(ground, own, rules, [&things, &workers], (&thing, &worker), &dice);
    let there = |all: &[Vec<Vec<Leg>>]| all.iter().filter(|own| !own.is_empty()).count();
    let rounds: usize = goers.iter().map(Vec::len).sum();
    said.push(format!(
        "in the free area: {} of {} things, {} workers, {rounds} rounds in {:.0} minutes; \
         {free:.0} tiles free, {needed:.0} needed",
        there(&sets),
        own.most_things,
        there(&goers),
        LASTS / 60_000.0
    ));
    let sets = things.iter().map(|at| &own.things[*at]).zip(sets);
    let goers = workers.iter().map(|at| &own.workers[*at]).zip(goers);
    let sets = sets.map(|(look, own)| (look, own, Some(chance(&dice) * std::f64::consts::TAU)));
    let goers = goers.map(|(look, own)| (look, own, None));
    let fades = rules.fades.map(|own| own as i64);
    let every: Vec<_> = sets.chain(goers).collect();
    let actor = |(look, lives, yaw): (&Look, Vec<Vec<Leg>>, Option<f64>)| {
        let told = fitted(game, look.unit, told(&lives, LASTS, fades, yaw)?)?;
        Some((Actor::going(look.file.clone(), told), Place::default()))
    };
    (every.into_iter().filter_map(actor).collect(), said)
}

#[cfg(test)]
mod tests {
    use anno_files::markers::Markers;
    use anno_files::work_area::is_whole;

    use super::*;
    use crate::areas::is_built;
    use crate::shelf::Shelf;

    /// All ten buildings, on ground that is free but for the building: as many as the row says,
    /// each where the game may set it, and every worker at a thing when he works.
    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn everybody_works_at_a_thing_of_the_area() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let (areas, all) = (shelf.areas().unwrap(), shelf.free_areas().unwrap());
            let Some(rules) = &all.rules else { continue };
            for building in all.buildings() {
                let own = all.of(building).unwrap();
                let area = areas.all.iter().find(|own| own.guid == building).unwrap();
                let markers = Markers::read(&area.files[0], &shelf.game);
                let tiles = areas.tiles(area, is_whole(&markers).unwrap());
                let outlines: Vec<_> = markers.of_kind(anno_files::markers::BUILDS).collect();
                let free: Vec<_> =
                    tiles.iter().filter(|own| !is_built(&outlines, own.middle)).copied().collect();
                let hut = Hut::of(&markers);
                let ground = Ground {
                    hut: &hut,
                    all: &tiles,
                    free: &free,
                    feeds: [free.len() as f64, 1.0],
                    at: [200.0; 2],
                };
                let (found, said) = of(&shelf.game, all, building, &ground);
                println!("{building} {} ({}): {} of {said:?}", area.name, area.kind, found.len());
                let workers = if own.workers.is_empty() { 0.0 } else { own.most_workers };
                assert_eq!(found.len() as f64, own.most_things + workers, "{building}");

                let thing = own.things.iter();
                let read = |one: &Look| Thing::read(&shelf.game, &one.file, rules, own.moves);
                let thing: Vec<_> = thing.map(|own| read(own).unwrap()).collect();
                let worker = own.workers.iter();
                let read = |one: &Look| Worker::read(&shelf.game, &one.file, rules).unwrap();
                let worker: Vec<_> = worker.map(read).collect();
                println!("  {thing:?} {worker:?}");
                let numbers = (vec![0; own.most_things as usize], vec![0; workers as usize]);
                let dice = Dice::fixed("free");
                let many = [&numbers.0[..], &numbers.1[..]];
                let [sets, goers] = lives(&ground, own, rules, many, (&thing, &worker), &dice);
                let at = |set: &Vec<Vec<Leg>>, now: f64| {
                    let mut all = set.iter().flatten();
                    let own = all.find(|own| own.from <= now && now <= own.until)?;
                    let share = (now - own.from) / (own.until - own.from);
                    Some((crate::woodcutters::between(own.ends[0], own.ends[1], share), own.plays))
                };
                for set in &sets {
                    for life in set {
                        for pair in life.windows(2) {
                            assert!((pair[0].until - pair[1].from).abs() < 1e-6);
                            assert!(far(pair[0].ends[1], pair[1].ends[0]) < 1e-6);
                        }
                        assert!(life.iter().all(|own| is_on(&free, own.ends[1])));
                    }
                    if !own.moves {
                        assert!(far(set[0][0].ends[0], [0.0; 2]) > rules.away);
                    }
                }
                let still = sets.iter().filter_map(|own| Some(own.first()?.first()?.ends[0]));
                let still: Vec<_> = still.collect();
                for (one, at) in still.iter().enumerate().filter(|_| !own.moves) {
                    assert!(still[..one].iter().all(|own| far(*own, *at) >= rules.apart));
                }
                let mut works = 0;
                for leg in
                    goers.iter().flatten().flatten().filter(|own| own.plays == worker[0].works)
                {
                    let now = (leg.from + leg.until) / 2.0;
                    let here = sets.iter().filter_map(|own| at(own, now));
                    let is_it = |(place, plays): (_, i64)| {
                        far(place, leg.ends[0]) < own.near + 0.05 && plays == thing[0].is_worked
                    };
                    assert!(here.into_iter().any(is_it), "{building}: {leg:?}");
                    works += 1;
                }
                assert!(workers == 0.0 || works > 20, "{building}: {works}");
            }
        }
    }
}
