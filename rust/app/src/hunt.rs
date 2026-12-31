//! The hunters of Anno 1800 (`anno_files::hunters` has the game's rules and numbers): an animal
//! goes about around the building, a hunter looks for it, goes up to it, shoots it and goes home.
//!
//! What the game's files and its exe do not say, or what was not read there, is OURS: they go
//! straight and only round their own building; the hunter comes from the gate of the building and
//! goes back to it; the next pair comes as soon as he is gone; a pair looks the same every time.
use anno_files::carts::Look;
use anno_files::cfg::{Node, Place};
use anno_files::game::Game;
use anno_files::hunters::{Hunters, Rules};
use anno_files::people::Actor;
use anno_files::sequence::{Sequence, Sequences};

use crate::cast::fitted;
use crate::chain_carts::picked;
use crate::dice::Dice;
use crate::woodcutters::{BESIDE, Hut, Leg, between, far, kept, told};

/// OURS, thousandths of a second: so long it goes before it begins again, as the trees do.
const LASTS: f64 = 1_800_000.0;
/// OURS: at the beginning they are at it for up to so long.
const BEFORE: f64 = 600_000.0;
/// OURS: so many points are tried for one that is free.
const TRIES: usize = 100;

/// A way that somebody is on.
pub(crate) struct Way {
    points: Vec<[f64; 2]>,
    began: f64,
    /// Tiles in a thousandth of a second.
    speed: f64,
}

impl Way {
    fn ends(&self) -> f64 {
        let long: f64 = self.points.windows(2).map(|own| far(own[0], own[1])).sum();
        self.began + long / self.speed
    }

    /// Its parts until *now*.
    fn legs(&self, now: f64, plays: i64) -> Vec<Leg> {
        let (mut from, mut found) = (self.began, Vec::new());
        for own in self.points.windows(2) {
            let until = from + far(own[0], own[1]) / self.speed;
            if from >= now || until <= from {
                break;
            }
            let share = ((now - from) / (until - from)).min(1.0);
            let ends = [own[0], between(own[0], own[1], share)];
            found.push(Leg { from, until: until.min(now), ends, plays });
            from = until;
        }
        found
    }
}

/// Somebody there: what they did, and what they do since when.
pub(crate) struct Body {
    pub at: [f64; 2],
    since: f64,
    pub way: Option<Way>,
    plays: i64,
    pub legs: Vec<Leg>,
}

impl Body {
    pub(crate) fn new(at: [f64; 2], since: f64, plays: i64) -> Self {
        Self { at, since, way: None, plays, legs: Vec::new() }
    }

    pub(crate) fn place(&self, now: f64) -> [f64; 2] {
        let last = self.way.as_ref().and_then(|own| own.legs(now, 0).pop());
        last.map_or(self.at, |own| own.ends[1])
    }

    pub(crate) fn is_there(&self, now: f64) -> bool {
        self.way.as_ref().is_none_or(|own| own.ends() <= now)
    }

    /// Writes down what they did until *now*.
    pub(crate) fn ends(&mut self, now: f64) {
        let place = self.place(now);
        match self.way.take() {
            Some(own) => {
                let mut legs = own.legs(now, self.plays);
                // The game looks only so often, and they arrive in between.
                if let Some(own) = legs.last_mut() {
                    own.until = now;
                }
                self.legs.extend(legs);
            }
            None if now > self.since => {
                let (from, ends) = (self.since, [self.at; 2]);
                self.legs.push(Leg { from, until: now, ends, plays: self.plays });
            }
            None => (),
        }
        (self.at, self.since) = (place, now);
    }

    pub(crate) fn stands(&mut self, now: f64, plays: i64) {
        self.ends(now);
        self.plays = plays;
    }

    /// *speed*: in tiles a second.
    pub(crate) fn goes(&mut self, now: f64, to: [f64; 2], hut: &Hut, (plays, speed): (i64, f64)) {
        self.ends(now);
        let points = Hut { gate: self.at, ..*hut }.way(to);
        (self.way, self.plays) = (Some(Way { points, began: now, speed: speed / 1000.0 }), plays);
    }

    /// Turned to that point.
    fn looks(&mut self, now: f64, to: [f64; 2]) {
        self.ends(now);
        let away = far(self.at, to);
        if let (Some(last), true) = (self.legs.last_mut(), away > 1e-3) {
            // The timeline turns whoever goes: the least step to it, in the last moment.
            let turns = (last.until - 1.0).max(last.from);
            let ends = [last.ends[1], between(last.ends[1], to, 1e-3 / away)];
            let own = Leg { from: turns, until: last.until, ends, plays: last.plays };
            last.until = turns;
            self.at = own.ends[1];
            self.legs.push(own);
        }
    }
}

/// What one model of a hunter or an animal can do.
#[derive(Clone, Debug)]
struct Able {
    /// Its walk, that of who searches, and that home: the sequence, and tiles a second.
    walks: (i64, f64),
    searches: (i64, f64),
    goes_home: (i64, f64),
    idles: Vec<i64>,
    /// How long it takes to shoot, thousandths of a second.
    shoots: f64,
}

impl Able {
    /// None: the .cfg lacks something of it. *is_hunter*: only he searches, shoots and goes home.
    fn read(game: &Game, file: &str, rules: &Rules, size: f64, is_hunter: bool) -> Option<Self> {
        let text = game.bytes(&game.loaded_cfg(file)).ok()?;
        let all = Sequences::read(&Node::read(&String::from_utf8_lossy(&text))).all;
        let of = |id: i64| all.iter().find(|own| own.id == id);
        let goes = |id| of(id).map(|own: &Sequence| (id, own.speed * size));
        let walks = goes(rules.walks)?;
        let has = |id: &i64| of(*id).is_some();
        let idles: Vec<_> = rules.idles.iter().copied().filter(has).collect();
        let (searches, goes_home, shoots) = if is_hunter {
            let shoots = of(rules.shoots)?.length * 1000.0; // it is in seconds
            (goes(rules.searches)?, goes(rules.goes_home)?, shoots)
        } else {
            of(rules.dies)?;
            (walks, walks, 0.0)
        };
        let is_moving = [walks, searches, goes_home].iter().all(|own| own.1 > 0.0);
        let is_whole = is_moving && !idles.is_empty();
        is_whole.then_some(Self { walks, searches, goes_home, idles, shoots })
    }
}

/// What the hunter does; with it how much time is left.
enum Does {
    Searches,
    Rests(f64),
    Nears,
    Shoots(f64),
    Fetches,
    GoesHome,
}

/// Where it happens.
struct Ground<'a> {
    hut: &'a Hut,
    /// Half the side of the square around the building.
    side: f64,
    is_free: &'a dyn Fn([f64; 2]) -> bool,
    dice: &'a Dice,
}

impl Ground<'_> {
    /// From 0 to below 1.
    fn chance(&self) -> f64 {
        f64::from(self.dice.roll()) / (f64::from(u32::MAX) + 1.0)
    }

    fn within(&self, [least, most]: [f64; 2]) -> f64 {
        least + (most - least) * self.chance()
    }

    /// Somewhere free, so far from the building at least.
    fn point(&self, away: f64) -> Option<[f64; 2]> {
        let mut all = (0..TRIES).map(|_| [0; 2].map(|_| self.within([-self.side, self.side])));
        all.find(|own| far(*own, [0.0; 2]) > away && (self.is_free)(*own))
    }

    fn idle(&self, own: &Able) -> i64 {
        own.idles[(self.chance() * own.idles.len() as f64) as usize]
    }
}

/// One hunt that begins *then*: what the hunter and the animal do; it is over when he is home.
/// None: there is no place for an animal.
fn hunt(
    ground: &Ground,
    rules: &Rules,
    [hunter, animal]: [&Able; 2],
    then: f64,
) -> Option<[Vec<Leg>; 2]> {
    let mut now = then;
    let mut prey = Body::new(ground.point(rules.never_near)?, now, ground.idle(animal));
    let mut left = ground.within(rules.stands);
    let (mut is_held, mut is_dead, mut looked) = (false, false, 0.0);
    now += rules.tick;
    let mut one = Body::new(ground.hut.gate, now, ground.idle(hunter));
    let goal = |looked: f64, prey: [f64; 2]| {
        if looked < rules.looks { ground.point(0.0) } else { Some(prey) }
    };
    one.goes(now, goal(0.0, prey.at)?, ground.hut, hunter.searches);
    let mut does = Does::Searches;
    loop {
        now += rules.tick;
        if !is_held {
            if prey.way.is_none() {
                left -= rules.tick;
                if let (true, Some(to)) = (left <= 0.0, ground.point(0.0)) {
                    prey.goes(now, to, ground.hut, animal.walks);
                }
            } else if prey.is_there(now) {
                prey.stands(now, ground.idle(animal));
                left = ground.within(rules.stands);
            }
        }
        let is_at = prey.place(now);
        let away = far(one.place(now), is_at);
        does = match does {
            Does::Searches => {
                looked += rules.tick;
                if away <= rules.sees {
                    is_held = true;
                    prey.stands(now, ground.idle(animal));
                    one.goes(now, is_at, ground.hut, hunter.walks);
                    Does::Nears
                } else if one.is_there(now) {
                    one.stands(now, ground.idle(hunter));
                    Does::Rests(ground.within(rules.rests))
                } else {
                    Does::Searches
                }
            }
            Does::Rests(left) if left < rules.tick => {
                one.goes(now, goal(looked, is_at).unwrap_or(one.at), ground.hut, hunter.searches);
                Does::Searches
            }
            Does::Rests(left) => Does::Rests(left - rules.tick),
            Does::Nears if away < rules.close || one.is_there(now) => {
                one.looks(now, is_at);
                one.stands(now, rules.shoots);
                Does::Shoots(hunter.shoots)
            }
            Does::Nears => Does::Nears,
            Does::Shoots(left) => {
                let left = left - rules.tick;
                if !is_dead && left < rules.falls {
                    is_dead = true;
                    prey.stands(now, rules.dies);
                }
                if left <= 0.0 {
                    one.goes(now, is_at, ground.hut, hunter.searches);
                    Does::Fetches
                } else {
                    Does::Shoots(left)
                }
            }
            Does::Fetches if one.is_there(now) => {
                prey.ends(now + rules.fades);
                one.goes(now, ground.hut.gate, ground.hut, hunter.goes_home);
                Does::GoesHome
            }
            Does::Fetches => Does::Fetches,
            Does::GoesHome if one.is_there(now) => {
                one.ends(now);
                return Some([one.legs, prey.legs]);
            }
            Does::GoesHome => Does::GoesHome,
        };
    }
}

/// All hunts of one pair in that time: what the hunter does, and what the animals do.
fn hunts(ground: &Ground, rules: &Rules, able: [&Able; 2]) -> [Vec<Vec<Leg>>; 2] {
    let starts = ground.within([-BEFORE, 0.0]);
    let (mut now, mut found) = (starts, [Vec::new(), Vec::new()]);
    while now < LASTS {
        let Some(own) = hunt(ground, rules, able, now) else { break };
        now = own.iter().flatten().fold(now, |own, leg| own.max(leg.until)) + rules.tick;
        for (all, legs) in found.iter_mut().zip(own) {
            all.push(kept(legs, 0.0, LASTS));
        }
    }
    found
}

/// Who hunts from that *building*, and the animals, for `parts::walkers`; and what is to be said
/// of them. *is_free*: whether one can stand there, from the middle of the building.
pub fn of(
    game: &Game,
    all: &Hunters,
    (building, radius): (i64, f64),
    hut: &Hut,
    is_free: &dyn Fn([f64; 2]) -> bool,
) -> (Vec<(Actor, Place)>, Vec<String>) {
    let Some(own) = all.of(building) else { return Default::default() };
    let (Some(rules), Some(size)) = (all.rules.as_ref(), all.size) else {
        let lost = all.lost.iter().map(|own| format!("NOT DRAWN: who hunts: {own}"));
        return (Vec::new(), lost.collect());
    };
    let dice = Dice::of("hunters");
    let is_off = |[x, z]: [f64; 2]| {
        hut.ground.is_none_or(|[[left, right], [near, far]]| {
            let [x, z] = [(left - x).max(x - right), (near - z).max(z - far)];
            x.max(z) > BESIDE
        })
    };
    let is_open = |at: [f64; 2]| is_off(at) && is_free(at);
    let ground =
        Ground { hut, side: radius.trunc().min(rules.widest), is_free: &is_open, dice: &dice };
    let (mut found, mut said) = (Vec::new(), Vec::new());
    for _ in 0..own.pairs {
        let looks = [&own.hunters, &own.animals].map(|own| picked(own, dice.roll()));
        let [Some(hunter), Some(animal)] = looks else {
            said.push("NOT DRAWN: who hunts: the game names no model of them".into());
            continue;
        };
        let reads = |own: &Look, is_hunter| {
            let able = Able::read(game, &own.file, rules, size, is_hunter);
            able.ok_or_else(|| format!("NOT DRAWN: {}: it lacks a movement of a hunt", own.file))
        };
        let able = [reads(hunter, true), reads(animal, false)];
        let [Ok(hunts_as), Ok(goes_as)] = &able else {
            said.extend(able.into_iter().filter_map(Result::err));
            continue;
        };
        let lives = hunts(&ground, rules, [hunts_as, goes_as]);
        let shots = lives[1].iter().flatten().filter(|own| own.plays == rules.dies);
        let shots: Vec<_> = shots.collect();
        // One that falls already when it begins was shot before.
        let first = shots.iter().find(|own| own.from > 0.0).map_or(String::new(), |own| {
            let ([x, z], seconds) = (own.ends[0], own.from / 1000.0);
            let at = |leg: &&Leg| leg.plays == rules.shoots && leg.until > own.from;
            let by = lives[0].iter().flatten().find(at).map(|own| own.ends[0]);
            let by = by.map_or(String::new(), |[x, z]| format!("; he stands at {x:.1} and {z:.1}"));
            format!(", the first at {seconds:.1} s, {x:.1} and {z:.1} from the middle{by}")
        });
        said.push(format!(
            "a hunter shoots {} animals in {:.0} minutes{first}",
            shots.len(),
            LASTS / 60_000.0
        ));
        for (look, lives) in [hunter, animal].into_iter().zip(&lives) {
            let told = told(lives, LASTS, [rules.fades as i64; 2], None);
            if let Some(told) = told.and_then(|own| fitted(game, look.unit, own)) {
                found.push((Actor::going(look.file.clone(), told.sized(size)), Place::default()));
            }
        }
    }
    (found, said)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Rules {
        Rules {
            tick: 100.0,
            stands: [15e3, 30e3],
            rests: [1500.0, 3000.0],
            sees: 6.0,
            close: 3.0,
            looks: 90e3,
            falls: 1600.0,
            fades: 1300.0,
            widest: 30.0,
            never_near: 6.0,
            walks: 2000,
            searches: 2001,
            goes_home: 2002,
            shoots: 3000,
            dies: 1005,
            idles: vec![1000, 1001],
        }
    }

    #[test]
    fn a_hunt_goes_by_the_rules_of_the_game() {
        let able = |speed: f64| Able {
            walks: (2000, speed),
            searches: (2001, speed * 1.2),
            goes_home: (2002, speed * 1.2),
            idles: vec![1000],
            shoots: 4600.0,
        };
        let (hunter, animal, rules) = (able(0.25), able(0.2), rules());
        let hut = Hut { gate: [1.5, 0.0], ground: Some([[-2.0, 2.0], [-1.5, 1.5]]) };
        let is_free = |[x, z]: [f64; 2]| x.abs() > 2.3 || z.abs() > 1.8;
        for seed in 0..40 {
            let dice = Dice::fixed(&format!("hunt {seed}"));
            let ground = Ground { hut: &hut, side: 11.0, is_free: &is_free, dice: &dice };
            let [one, prey] = hunt(&ground, &rules, [&hunter, &animal], 0.0).unwrap();
            for own in [&one, &prey] {
                for pair in own.windows(2) {
                    // Nobody jumps, in time or in space.
                    assert!((pair[0].until - pair[1].from).abs() < 1e-6, "{seed}: {pair:?}");
                    assert!(far(pair[0].ends[1], pair[1].ends[0]) < 1e-6, "{seed}: {pair:?}");
                }
                let is_in = |at: &[f64; 2]| at.iter().all(|own| own.abs() <= 11.0 + 1e-9);
                assert!(own.iter().flat_map(|own| &own.ends).all(is_in), "{seed}");
            }
            assert!(far(prey[0].ends[0], [0.0; 2]) > 6.0);
            let shot = one.iter().find(|own| own.plays == 3000).unwrap();
            let dies = prey.last().unwrap();
            assert_eq!(dies.plays, 1005);
            // He is near when he shoots, and it falls 1.6 s before he is done.
            assert!(far(shot.ends[0], dies.ends[0]) < 3.0 + 1e-6);
            assert!((shot.until - shot.from - 4600.0).abs() < 1.0);
            assert!((shot.until - dies.from - 1500.0).abs() < 1.0, "{shot:?} {dies:?}");
            // He is beside it when it begins to vanish, and brings it home.
            let home = one.iter().find(|own| own.plays == 2002).unwrap();
            assert!(far(home.ends[0], dies.ends[0]) < 0.01);
            assert!((dies.until - home.from - 1300.0).abs() < 1.0);
            assert!(far(one.last().unwrap().ends[1], hut.gate) < 1e-6);
            // He looks at it.
            let turn = one[one.iter().position(|own| own.plays == 3000).unwrap() - 1].ends;
            let (a, b) = ([0, 1].map(|own| turn[1][own] - turn[0][own]), dies.ends[0]);
            let to = [0, 1].map(|own| b[own] - turn[0][own]);
            assert!(
                (a[0] * to[1] - a[1] * to[0]).abs() < 1e-6 && a[0] * to[0] + a[1] * to[1] > 0.0
            );
        }
    }

    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn nobody_shoots_from_farther_than_the_game_lets_them() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let all = Hunters::read(&game).unwrap();
            let (Some(rules), Some(size)) = (&all.rules, all.size) else { continue };
            for building in [112667, 1010558, 112673, 116034] {
                let own = all.of(building).unwrap();
                let read = |own: &Look, is| Able::read(&game, &own.file, rules, size, is).unwrap();
                let able = [read(&own.hunters[0], true), read(&own.animals[0], false)];
                let hut = Hut { gate: [1.5, 0.0], ground: Some([[-2.5, 2.5], [-2.0, 2.0]]) };
                let is_free = |[x, z]: [f64; 2]| x.abs() > 2.8 || z.abs() > 2.3;
                for seed in 0..60 {
                    let dice = Dice::fixed(&format!("shot {seed}"));
                    let ground = Ground { hut: &hut, side: 11.0, is_free: &is_free, dice: &dice };
                    let [one, prey] = hunts(&ground, rules, [&able[0], &able[1]]);
                    let falls = prey.iter().flatten().filter(|own| own.plays == rules.dies);
                    // One that falls already when it begins was shot before.
                    for falls in falls.filter(|own| own.from > 0.0) {
                        let is_it =
                            |own: &&Leg| own.plays == rules.shoots && own.until > falls.from;
                        let shot = one.iter().flatten().find(is_it);
                        // The last one may be cut off by the end.
                        let Some(shot) = shot else { continue };
                        let away = far(shot.ends[0], falls.ends[0]);
                        assert!(
                            away < rules.close + 1e-6,
                            "{building} {seed}: {away}\n{shot:?}\n{falls:?}\n{one:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_pair_hunts_again_and_again() {
        let able = Able {
            walks: (2000, 0.25),
            searches: (2001, 0.3),
            goes_home: (2002, 0.3),
            idles: vec![1000],
            shoots: 4600.0,
        };
        let (rules, dice) = (rules(), Dice::fixed("hunts"));
        let hut = Hut { gate: [0.0; 2], ground: None };
        let ground = Ground { hut: &hut, side: 11.0, is_free: &|_| true, dice: &dice };
        let [one, prey] = hunts(&ground, &rules, [&able, &able]);
        assert!(one.len() > 3 && one.len() == prey.len());
        let own = told(&one, LASTS, [1300; 2], None).unwrap();
        assert_eq!(own.length, LASTS as i64);
        // No place at all: nobody comes, and nothing hangs.
        let ground = Ground { is_free: &|_| false, ..ground };
        assert!(hunts(&ground, &rules, [&able, &able]).iter().all(Vec::is_empty));
    }
}
