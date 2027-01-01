//! Who works on the fields of a farm (`fields`), each game by its own rule; how many, how long,
//! how far and what they play is the game's (`anno_files::field_hands`).
//!
//! Anno 1800: each goes from one field of the farm to another, for ever. Anno 117: each goes a
//! few steps on the fields, works, goes on, and after some work it leaves and another one comes.
//!
//! OURS: the farm works at full strength; the ways are straight and only go round the farm itself
//! (how the game finds a way was not read); all of it repeats after some minutes (`LASTS`), and
//! in Anno 117 the one who comes looks like the one who left. In the game the number also
//! follows the productivity and the quality setting.
use std::collections::HashMap;
use std::f64::consts::PI;
use std::iter::repeat_n;

use anno_files::carts::Look;
use anno_files::cfg::{Node, Place};
use anno_files::field_hands::{FieldHands, Hands, Rules, Wanders};
use anno_files::game::{Game, Which};
use anno_files::markers::{BUILDS, Markers};
use anno_files::modules::{Module, Owner, Owners};
use anno_files::people::{Actor, Step, Timeline};
use anno_files::scene::Stand;
use anno_files::sequence::Sequences;

use crate::cast;
use crate::chain_carts::picked;
use crate::dice::Dice;
use crate::farm_drivers;
use crate::fields::pieces;
use crate::journal::tells;
use crate::shelf::Shelf;
use crate::woodcutters::{Hut, far};

/// OURS, thousandths of a second: what one does begins anew after at least this time.
const LASTS: f64 = 300_000.0;
/// A stretch of ground: the corners of a triangle, x and z in the space of the game, from the
/// middle of the farm.
pub type Triangle = [[f64; 2]; 3];

/// The fields of a farm.
#[derive(Clone, Debug, Default)]
pub struct Fields {
    /// The number of the farm.
    pub owner: i64,
    /// Fields that are objects.
    pub stands: Vec<Stand>,
    /// Anno 1800: the tractor barn and the silo, each with the kind of the module.
    pub added: Vec<(String, Stand)>,
    /// Anno 117: fields with a drawn border, by the parts of their tiles.
    pub drawn: Vec<Vec<Triangle>>,
}

/// The rectangle around the ground that an object takes, unturned. None: it has none.
pub fn around(game: &Game, cfg: &str) -> Option<[[f64; 2]; 4]> {
    let markers = Markers::read(cfg, game);
    let points = markers.outlines.iter().filter(|own| own.0 == BUILDS).flat_map(|own| &own.1);
    let points: Vec<_> = points.collect();
    points.first()?;
    let side = |axis: usize| {
        let all = points.iter().map(|own| own[axis]);
        [all.clone().fold(f64::INFINITY, f64::min), all.fold(f64::NEG_INFINITY, f64::max)]
    };
    let ([left, right], [near, far]) = (side(0), side(1));
    Some([[left, near], [right, near], [right, far], [left, far]])
}

/// Where a point of an object is in the space of the game, as `Stand::place` puts it.
pub fn there(stand: &Stand, [x, z]: [f64; 2]) -> [f64; 2] {
    let (sin, cos) = stand.turn.to_radians().sin_cos();
    [x * cos - z * sin - stand.x, x * sin + z * cos + stand.z]
}

fn halves([a, b, c, d]: [[f64; 2]; 4]) -> Vec<Triangle> {
    vec![[a, b, c], [a, c, d]]
}

/// Which side of the line from *a* to *b* the point is on, times twice the area.
fn side(a: [f64; 2], b: [f64; 2], point: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0])
}

pub fn covers([a, b, c]: &Triangle, point: [f64; 2]) -> bool {
    let sides = [side(*a, *b, point), side(*b, *c, point), side(*c, *a, point)];
    let (least, most) = (-1e-9, 1e-9);
    sides.iter().all(|own| *own >= least) || sides.iter().all(|own| *own <= most)
}

struct Chance(Dice);

impl Chance {
    /// From 0 to below 1.
    fn share(&self) -> f64 {
        f64::from(self.0.roll()) / (f64::from(u32::MAX) + 1.0)
    }

    fn between(&self, [least, most]: [f64; 2]) -> f64 {
        least + (most - least) * self.share()
    }

    fn one<'a, T>(&self, all: &'a [T]) -> Option<&'a T> {
        all.get((self.share() * all.len() as f64) as usize)
    }

    /// Any point of these, each as likely as another.
    fn point(&self, all: &[Triangle]) -> Option<[f64; 2]> {
        let size = |[a, b, c]: &Triangle| side(*a, *b, *c).abs();
        let mut left = self.share() * all.iter().map(size).sum::<f64>();
        let own = all.iter().find(|own| {
            left -= size(own);
            left < 0.0
        });
        let [a, b, c] = own.or(all.last())?;
        let (mut u, mut v) = (self.share(), self.share());
        if u + v > 1.0 {
            (u, v) = (1.0 - u, 1.0 - v);
        }
        Some([0, 1].map(|axis| a[axis] + u * (b[axis] - a[axis]) + v * (c[axis] - a[axis])))
    }
}

/// A part of what somebody does: from where to where, so many thousandths long.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Leg {
    ends: [[f64; 2]; 2],
    lasts: f64,
    plays: i64,
}

/// What one model does: tiles a second on the way, and the numbers of its sequences.
#[derive(Clone, Debug, PartialEq)]
struct Does {
    speed: f64,
    walks: i64,
    /// One of these by chance at each place.
    works: Vec<i64>,
}

/// All that one does, and how well it is seen by when.
#[derive(Clone, Debug, Default, PartialEq)]
struct Told {
    legs: Vec<Leg>,
    seen: Vec<(f64, f64)>,
}

impl Told {
    fn lasts(&self) -> f64 {
        self.legs.iter().map(|own| own.lasts).sum()
    }

    /// In whole thousandths, as the timeline counts.
    fn adds(&mut self, from: [f64; 2], to: [f64; 2], lasts: f64, plays: i64) {
        let lasts = lasts.round();
        if lasts >= 1.0 {
            self.legs.push(Leg { ends: [from, to], lasts, plays });
        }
    }

    fn walks(&mut self, does: &Does, way: &[[f64; 2]]) {
        for own in way.windows(2) {
            let lasts = far(own[0], own[1]) / does.speed * 1000.0;
            self.adds(own[0], own[1], lasts, does.walks);
        }
    }

    fn is_seen(&self, now: f64) -> f64 {
        let Some(next) = self.seen.iter().position(|own| own.0 > now) else {
            return self.seen.last().map_or(1.0, |own| own.1);
        };
        let Some(last) = next.checked_sub(1).map(|at| self.seen[at]) else {
            return self.seen[next].1;
        };
        let next = self.seen[next];
        last.1 + (next.1 - last.1) * (now - last.0) / (next.0 - last.0)
    }

    /// The same round, begun so many whole thousandths later.
    fn from(&self, begins: f64) -> Self {
        let (mut left, mut before, mut after) = (begins, Vec::new(), Vec::new());
        for own in &self.legs {
            let first = left.clamp(0.0, own.lasts);
            left -= own.lasts;
            let share = first / own.lasts;
            let [a, b] = own.ends;
            let there = [0, 1].map(|axis| a[axis] + (b[axis] - a[axis]) * share);
            let parts =
                [(first, [a, there], &mut before), (own.lasts - first, [there, b], &mut after)];
            for (lasts, ends, to) in parts {
                if lasts > 0.0 {
                    to.push(Leg { ends, lasts, ..*own });
                }
            }
        }
        after.append(&mut before);
        let all = self.lasts();
        let share = self.is_seen(begins);
        let all_seen = self.seen.iter().copied();
        let (early, late): (Vec<(f64, f64)>, Vec<_>) = all_seen.partition(|own| own.0 <= begins);
        let mut seen = vec![(0.0, share)];
        seen.extend(late.into_iter().map(|own| (own.0 - begins, own.1)));
        seen.extend(early.into_iter().map(|own| (own.0 - begins + all, own.1)));
        Self { legs: after, seen }
    }

    /// The same from about there: from the next halt on, so that no way is cut in two.
    fn begun(&self, begins: f64) -> Self {
        let mut now = 0.0;
        let halts = self.legs.iter().filter_map(|own| {
            now += own.lasts;
            (own.ends[0] == own.ends[1]).then_some(now - own.lasts)
        });
        let halts: Vec<f64> = halts.collect();
        let next = halts.iter().find(|own| **own >= begins).or(halts.first());
        self.from(next.copied().unwrap_or(begins))
    }

    fn timeline(&self) -> Option<Timeline> {
        let first = self.legs.first()?;
        let place = |[x, z]: [f64; 2]| [x, 0.0, z];
        // Who begins at work looks where it came to look.
        let came = self.legs.iter().rev().find(|own| far(own.ends[0], own.ends[1]) > 1e-6);
        let [one, other] = came.unwrap_or(first).ends;
        let yaw = (other[1] - one[1]).atan2(other[0] - one[0]);
        let (mut steps, mut at) = (Vec::new(), first.ends[0]);
        for Leg { ends: [from, to], lasts, plays } in &self.legs {
            let (seconds, sequence) = (lasts / 1000.0, Some(*plays));
            if at != *from {
                steps.push(Step::Goes { to: place(*from), speed: f64::INFINITY, sequence: None });
            }
            let away = far(*from, *to);
            steps.push(if away > 1e-6 {
                Step::Goes { to: place(*to), speed: away / seconds, sequence }
            } else {
                Step::Stands { seconds, sequence }
            });
            at = *to;
        }
        let own = Timeline::of_steps(place(first.ends[0]), yaw, &steps)?;
        let opacity = self.seen.iter().map(|own| (own.0.round() as i64, own.1)).collect();
        Some(Timeline { opacity, ..own })
    }
}

/// What a farm is to those who work on its fields.
struct Ground {
    fields: Vec<Vec<Triangle>>,
    /// The least and the most x, and z, of the farm itself: they go round it.
    farm: Option<[[f64; 2]; 2]>,
}

impl Ground {
    fn way(&self, from: [f64; 2], to: [f64; 2]) -> Vec<[f64; 2]> {
        Hut { gate: from, ground: self.farm }.way(to)
    }

    fn has(&self, point: [f64; 2]) -> bool {
        self.fields.iter().flatten().any(|own| covers(own, point))
    }

    /// Anno 1800: any point of any field, and work there; the last way leads to the first point.
    fn rounds(&self, does: &Does, works_for: [f64; 2], chance: &Chance) -> Option<Told> {
        let next = || chance.point(chance.one(&self.fields)?);
        let first = next()?;
        let mut told = Told { seen: vec![(0.0, 1.0)], ..Told::default() };
        let mut at = first;
        loop {
            let plays = *chance.one(&does.works)?;
            told.adds(at, at, chance.between(works_for), plays);
            let is_enough = told.lasts() >= LASTS;
            let to = if is_enough { first } else { next()? };
            told.walks(does, &self.way(at, to));
            if is_enough {
                return Some(told);
            }
            at = to;
        }
    }

    /// Anno 117: where the next place is; None: none of the tries was on a field.
    fn near(&self, at: [f64; 2], wanders: &Wanders, chance: &Chance) -> Option<[f64; 2]> {
        let most = chance.between([wanders.least, wanders.most]);
        let mut tries = (0..wanders.tries).map(|_| {
            // Two numbers together, folded at 1: any point of the circle, each as likely.
            let both = chance.share() + chance.share();
            let away = most * if both > 1.0 { 2.0 - both } else { both };
            let (sin, cos) = chance.between([-PI, PI]).sin_cos();
            [at[0] + away * cos, at[1] + away * sin]
        });
        tries.find(|own| self.has(*own))
    }

    /// Anno 117: one comes, works here and there, and leaves; then the next one.
    fn lives(
        &self,
        does: &Does,
        works_for: [f64; 2],
        (rules, wanders): (&Rules, &Wanders),
        chance: &Chance,
    ) -> Option<Told> {
        let all: Vec<Triangle> = self.fields.concat();
        let mut told = Told::default();
        while told.lasts() < LASTS {
            let begins = told.lasts();
            let mut at = chance.point(&all)?;
            for done in 1.. {
                if let Some(to) = self.near(at, wanders, chance) {
                    told.walks(does, &self.way(at, to));
                    at = to;
                }
                let plays = *chance.one(&does.works)?;
                told.adds(at, at, chance.between(works_for), plays);
                let drawn = (chance.share() * f64::from(wanders.of)) as u32;
                if drawn < wanders.each * done {
                    told.adds(at, at, rules.goes, plays);
                    break;
                }
            }
            let ends = told.lasts();
            let comes = rules.comes.min((ends - begins) / 2.0);
            let goes = rules.goes.min((ends - begins) / 2.0);
            told.seen.extend([
                (begins, 0.0),
                (begins + comes, 1.0),
                (ends - goes, 1.0),
                (ends, 0.0),
            ]);
        }
        Some(told)
    }
}

/// None: the .cfg has no sequence for the way or for the work.
fn does(game: &Game, file: &str, hands: &Hands, rules: &Rules, size: f64) -> Option<Does> {
    let text = game.bytes(&game.loaded_cfg(file)).ok()?;
    let all = Sequences::read(&Node::read(&String::from_utf8_lossy(&text))).all;
    let first = |wanted: &[i64]| wanted.iter().find_map(|id| all.iter().find(|own| own.id == *id));
    let way = first(&rules.walks)?;
    // One without the work that was drawn for it plays the other in its place.
    let other = first(&rules.works).map(|own| own.id);
    let works = if hands.works.is_empty() { &rules.works[..1] } else { &hands.works[..] };
    let works = works.iter().map(|own| if first(&[*own]).is_some() { Some(*own) } else { other });
    let works: Option<Vec<i64>> = works.collect();
    let own = Does { speed: way.speed * size, walks: way.id, works: works? };
    (own.speed > 0.0).then_some(own)
}

/// The kind of the modules that are fields.
const MAIN: &str = "main";
/// The kinds of the tractor barn and of the silo.
const BARN: &str = "additionalmodule";
const ADDED: [&str; 2] = [BARN, "fertilizermodule"];

/// The *stand* as somebody sees it who stands in *middle* and looks the way it does.
pub fn from_there(stand: &Stand, middle: &Stand) -> Stand {
    let (sin, cos) = middle.turn.to_radians().sin_cos();
    let [x, z] = [middle.x - stand.x, stand.z - middle.z]; // the picture is mirrored
    Stand {
        cfg: stand.cfg.clone(),
        x: -(x * cos + z * sin),
        z: z * cos - x * sin,
        turn: stand.turn - middle.turn,
        ..Stand::default()
    }
}

/// The farms among the *stands* that somebody works for, each with its fields as it sees them.
/// OURS: a field belongs to the nearest farm that has such fields, since no stand says whose it is.
fn farms(owners: &Owners, all: &FieldHands, stands: &[Stand]) -> Vec<(usize, Fields)> {
    let is_one =
        |own: &&Owner| !all.of(own.guid).is_empty() || !all.vehicles(own.guid).0.is_empty();
    let farm = |(at, own): (usize, &Stand)| Some((at, owners.of(&own.cfg).filter(is_one)?));
    let farms: Vec<(usize, &Owner)> = stands.iter().enumerate().filter_map(farm).collect();
    let mut found: Vec<_> = farms
        .iter()
        .map(|&(at, own)| (at, Fields { owner: own.guid, ..Fields::default() }))
        .collect();
    for (at, stand) in stands.iter().enumerate() {
        if farms.iter().any(|own| own.0 == at) {
            continue;
        }
        let is_it = |own: &String| own.eq_ignore_ascii_case(&stand.cfg);
        // Drawn: its files are pieces that are laid beside each other.
        let kind = |own: &Module| {
            let is_drawn = own.folder.is_some();
            let mut files = own.files.iter().chain(&own.diagonal);
            let added = ADDED.into_iter().find(|kind| own.kind == *kind);
            let is_its = is_drawn || own.kind == MAIN || added.is_some();
            (is_its && files.any(is_it)).then_some((is_drawn, added))
        };
        let way = |own: &usize| far([stands[*own].x, stands[*own].z], [stand.x, stand.z]);
        let its = farms.iter().enumerate().filter_map(|(number, (at, own))| {
            Some((number, *at, own.modules.iter().find_map(kind)?))
        });
        let Some((number, farm, (is_drawn, added))) =
            its.min_by(|a, b| way(&a.1).total_cmp(&way(&b.1)))
        else {
            continue;
        };
        let (own, fields) = (from_there(stand, &stands[farm]), &mut found[number].1);
        if let Some(kind) = added {
            fields.added.push((kind.to_owned(), own));
            continue;
        }
        match pieces::covered(&stand.cfg).filter(|_| is_drawn) {
            Some(parts) => {
                let put = |part: Triangle| part.map(|point| there(&own, point));
                fields.drawn.push(parts.into_iter().map(put).collect());
            }
            None => fields.stands.push(own),
        }
    }
    found
}

/// Those who work on the fields of all farms that stand there, for `Shelf::scene_with`.
pub fn in_scene(shelf: &Shelf, stands: &[Stand]) -> Vec<(Actor, Place)> {
    if stands.len() < 2 {
        return Vec::new(); // no field beside it
    }
    let fails = |why: &str| {
        tells(&format!("NOT DRAWN: who works on the fields: {why}"));
        Vec::new()
    };
    let (owners, all) = match (shelf.modules(), shelf.field_hands()) {
        (Ok(owners), Ok(all)) => (owners, all),
        (Err(why), _) | (_, Err(why)) => return fails(why),
    };
    let mut found = Vec::new();
    for (at, fields) in farms(owners, all, stands) {
        if fields.stands.is_empty() && fields.drawn.is_empty() {
            continue;
        }
        let cfg = &stands[at].cfg;
        // Two farms of a kind side by side do not work in step.
        let dice = Dice::of(&format!("fields of {cfg} {at}"));
        let (hands, said) = of(&shelf.game, all, &fields, cfg, dice);
        said.iter().for_each(|own| tells(own));
        let dice = Dice::of(&format!("vehicles of {cfg} {at}"));
        let (drivers, said) = drivers(&shelf.game, all, &fields, cfg, &dice);
        said.iter().for_each(|own| tells(own));
        let all = hands.into_iter().chain(drivers);
        found.extend(all.map(|own| (own, stands[at].place())));
    }
    found
}

/// What drives on the *fields* of the farm, and what is to be said of it.
fn drivers(
    game: &Game,
    all: &FieldHands,
    fields: &Fields,
    cfg: &str,
    dice: &Dice,
) -> (Vec<Actor>, Vec<String>) {
    let (vehicles, limits) = all.vehicles(fields.owner);
    if vehicles.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let (Some(drives), Some(rules), Some(size)) = (&all.drives, &all.rules, all.size) else {
        let lost = all.lost.iter().map(|own| format!("NOT DRAWN: what drives there: {own}"));
        return (Vec::new(), lost.collect());
    };
    let (Some(&walks), Some(&rests)) = (rules.walks.first(), rules.works.first()) else {
        return (Vec::new(), Vec::new());
    };
    let mounts = cast::mounts(game);
    let mounts = mounts.as_deref();
    let rules = farm_drivers::Rules { drives, limits, plays: [walks, rests], size, mounts };
    let yard = farm_drivers::Yard { cfg, fields: &fields.stands, added: &fields.added };
    farm_drivers::of(game, vehicles, &yard, &rules, dice)
}

/// Those who work on the *fields* of the farm with that file, as it sees them, and what is to be
/// said of them.
/// Of which entry each one is who comes, where so many of each are said, by the *factor* of the
/// street life; each game by its rule (`anno_files::field_hands`).
fn who_comes(many: &[u32], factor: f64, which: Which) -> Vec<usize> {
    let times = |own: u32| own as f32 * factor as f32; // as the games calculate it
    let all: Vec<usize> =
        many.iter().enumerate().flat_map(|(at, &own)| repeat_n(at, own as usize)).collect();
    match which {
        Which::Anno1800 => {
            let wanted = many.iter().map(|&own| times(own).round() as usize).sum();
            all.into_iter().take(wanted).collect()
        }
        Which::Anno117 => {
            let wanted = times(many.iter().sum()) as usize;
            all.iter().copied().cycle().take(wanted).collect()
        }
    }
}

fn of(
    game: &Game,
    all: &FieldHands,
    fields: &Fields,
    cfg: &str,
    dice: Dice,
) -> (Vec<Actor>, Vec<String>) {
    let hands = all.of(fields.owner);
    let mut said: Vec<String> = Vec::new();
    if hands.is_empty() {
        said.push("no farm hands come here in the game: who is on a pasture belongs to it".into());
        return (Vec::new(), said);
    }
    let (Some(rules), Some(size)) = (&all.rules, all.size) else {
        said.extend(all.lost.iter().map(|own| format!("NOT DRAWN: who works there: {own}")));
        return (Vec::new(), said);
    };
    let (mut known, mut bare) = (HashMap::new(), 0);
    let stands = fields.stands.iter().filter_map(|own| {
        let corners = known.entry(own.cfg.clone()).or_insert_with(|| around(game, &own.cfg));
        bare += usize::from(corners.is_none());
        Some(halves(corners.as_ref()?.map(|point| there(own, point))))
    });
    let mut grounds: Vec<Vec<Triangle>> = stands.collect();
    grounds.extend(fields.drawn.iter().filter(|own| !own.is_empty()).cloned());
    if bare > 0 {
        said.push(format!("NOT DRAWN: workers on {bare} fields without an outline"));
    }
    let farm = around(game, cfg);
    let farm = farm.map(|own| [[own[0][0], own[2][0]], [own[0][1], own[2][1]]]);
    let ground = Ground { fields: grounds, farm };
    let chance = Chance(dice);
    // Anno 117: all kinds together, and which one each is by how many of each there are.
    let mixed: Vec<Look> = hands
        .iter()
        .enumerate()
        .map(|(at, own)| Look {
            guid: at as i64,
            file: String::new(),
            weight: own.many.into(),
            unit: None,
        })
        .collect();
    let mut found = Vec::new();
    // The file of each look is read once, however many of them there are.
    let mut does_as = HashMap::new();
    // With a tractor barn others come, in another number (0x140beee60).
    let has_barn = fields.added.iter().any(|own| own.0 == BARN);
    let many = |own: &Hands| own.with_tractor.filter(|_| has_barn).unwrap_or(own.many);
    let many: Vec<u32> = hands.iter().map(many).collect();
    for at in who_comes(&many, all.factor(game.which), game.which) {
        let kind = match rules.wanders {
            Some(_) => picked(&mixed, chance.0.roll()).map_or(at, |own| own.guid as usize),
            None => at,
        };
        let own = &hands[kind];
        let Some(Look { file, unit, .. }) = picked(&own.looks, chance.0.roll()) else {
            continue;
        };
        let does = does_as
            .entry((kind, file.clone()))
            .or_insert_with(|| does(game, file, own, rules, size));
        let Some(does) = &*does else {
            said.push(format!("NOT DRAWN: {file}: it does not walk or work"));
            continue;
        };
        let told = match &rules.wanders {
            Some(wanders) => ground.lives(does, own.works_for, (rules, wanders), &chance),
            None => ground.rounds(does, own.works_for, &chance),
        };
        // Not all at once: each somewhere in its round.
        let told =
            told.and_then(|own| own.begun((own.lasts() * chance.share()).floor()).timeline());
        if let Some(told) = told.and_then(|own| cast::smoothed(game, *unit, own)) {
            found.push(Actor::going(file.clone(), told.sized(size)));
        }
    }
    said.insert(0, format!("{} work on the fields", found.len()));
    said.dedup();
    (found, said)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::layouts::{Drawn, Layout};

    #[test]
    fn the_street_life_says_how_many_come() {
        let come = |many: &[u32], factor, which| who_comes(many, factor, which);
        for which in [Which::Anno1800, Which::Anno117] {
            assert_eq!(come(&[2, 1], 1.0, which), [0, 0, 1]);
            assert!(come(&[], 1.5, which).is_empty());
        }
        // Anno 1800 rounds each 1.5 by itself, Anno 117 cuts the 3 of all.
        assert_eq!(come(&[3, 3], 0.5, Which::Anno1800), [0, 0, 0, 1]);
        assert_eq!(come(&[3, 3], 0.5, Which::Anno117), [0, 0, 0]);
        // Nobody beyond the number in Anno 1800.
        assert_eq!(come(&[2, 1], 1.5, Which::Anno1800), [0, 0, 1]);
        assert_eq!(come(&[2, 1], 1.5, Which::Anno117), [0, 0, 1, 0]);
    }

    const WANDERS: Wanders = Wanders { least: 0.5, most: 3.0, tries: 5, of: 101, each: 5 };

    fn does() -> Does {
        Does { speed: 0.5, walks: 1, works: vec![3, 4] }
    }

    fn rules() -> Rules {
        let wanders = Some(WANDERS);
        Rules { walks: vec![1], works: vec![3], comes: 700.0, goes: 1300.0, wanders }
    }

    fn chance() -> Chance {
        Chance(Dice::fixed("a farm"))
    }

    /// Two fields beside a farm.
    fn ground() -> Ground {
        let field = |x: f64| halves([[x, -4.0], [x + 4.0, -4.0], [x + 4.0, 4.0], [x, 4.0]]);
        Ground { fields: vec![field(-7.0), field(3.0)], farm: Some([[-2.0, 2.0], [-2.0, 2.0]]) }
    }

    fn at(own: &Timeline, ms: i64) -> [f64; 2] {
        let [x, _, z] = own.place(ms as f64 / 1000.0).position;
        [x, z]
    }

    fn plays(own: &Timeline, ms: i64) -> Option<i64> {
        own.clips.iter().rev().find(|own| own.at <= ms).and_then(|own| own.sequence)
    }

    #[test]
    fn any_point_of_a_field_is_as_likely() {
        let (own, chance) = (ground(), chance());
        let all = own.fields.concat();
        let points: Vec<_> = (0..8000).map(|_| chance.point(&all).unwrap()).collect();
        assert!(points.iter().all(|point| own.has(*point)));
        let left = points.iter().filter(|own| own[0] < 0.0).count();
        let near = points.iter().filter(|own| own[1] < 0.0).count();
        assert!((3700..4300).contains(&left) && (3700..4300).contains(&near), "{left} {near}");
        assert!(!own.has([0.0, 0.0]) && !own.has([7.1, 0.0]));
    }

    #[test]
    fn a_round_of_anno_1800_never_leaves_and_never_jumps() {
        let (own, chance) = (ground(), chance());
        for _ in 0..20 {
            let told = own.rounds(&does(), [30_000.0, 60_000.0], &chance).unwrap();
            let all = told.lasts();
            let told = told.from((all * chance.share()).floor());
            assert_eq!(told.lasts(), all);
            let time = told.timeline().unwrap();
            assert_eq!(time.length, all as i64);
            let mut works = Vec::new();
            for ms in (0..time.length).step_by(100) {
                let (one, next) = (at(&time, ms), at(&time, (ms + 100) % time.length));
                assert!(far(one, next) < 0.052, "{one:?} {next:?} at {ms}");
                assert_eq!(time.opacity(ms as f64 / 1000.0), 1.0);
                if plays(&time, ms) == Some(1) {
                    // Not through the farm.
                    assert!(one.iter().any(|own| own.abs() >= 1.99), "{one:?}");
                } else {
                    assert!(own.has(one), "{one:?}");
                    works.push(plays(&time, ms).unwrap());
                }
            }
            assert!(works.contains(&3) && works.contains(&4));
        }
    }

    #[test]
    fn a_worker_of_anno_117_leaves_unseen_and_the_next_comes_unseen() {
        let (own, chance) = (ground(), chance());
        let (mut lives, mut works) = (0, 0);
        for _ in 0..60 {
            let times = [10_000.0, 40_000.0];
            let told = own.lives(&does(), times, (&rules(), &WANDERS), &chance).unwrap();
            lives += told.seen.len() / 4;
            works += told.legs.iter().filter(|own| own.plays != 1 && own.lasts >= 1e4).count();
            let time = told.from((told.lasts() * chance.share()).floor()).timeline().unwrap();
            for ms in (0..time.length).step_by(50) {
                let (one, next) = (at(&time, ms), at(&time, (ms + 50) % time.length));
                let seen = time.opacity(ms as f64 / 1000.0);
                assert!((0.0..=1.0).contains(&seen));
                assert!(far(one, next) < 0.03 || seen < 0.05, "{one:?} {next:?} {seen}");
                assert!(own.has(one) || plays(&time, ms) == Some(1), "{one:?}");
            }
        }
        // Without end it is the sum over n of the product of (1 - 5 k / 101), k < n: 5.29.
        let each = f64::from(works as u32) / f64::from(lives as u32);
        assert!((4.6..5.8).contains(&each), "{works} pieces of work in {lives} lives");
    }

    #[test]
    fn a_step_is_as_long_as_the_game_has_it() {
        let ground = Ground {
            fields: vec![halves([[-9.0; 2], [9.0, -9.0], [9.0; 2], [-9.0, 9.0]])],
            farm: None,
        };
        let chance = chance();
        let ways: Vec<f64> = (0..4000)
            .map(|_| far([0.0; 2], ground.near([0.0; 2], &WANDERS, &chance).unwrap()))
            .collect();
        assert!(ways.iter().all(|own| *own <= 3.0));
        // The mean of 0.5 to 3, and of that two thirds, as for any circle.
        let mean = ways.iter().sum::<f64>() / 4000.0;
        assert!((mean - 1.75 * 2.0 / 3.0).abs() < 0.04, "{mean}");
    }

    /// Where a *stand* that is seen from *middle* is in the scene.
    fn put(stand: &Stand, middle: &Stand) -> Stand {
        let [x, z] = there(middle, [-stand.x, stand.z]);
        let turn = stand.turn + middle.turn;
        Stand { cfg: stand.cfg.clone(), x: -x, z, turn, ..Stand::default() }
    }

    #[test]
    fn a_field_is_where_its_farm_sees_it() {
        let middle = Stand { x: 12.0, z: -5.0, turn: 90.0, ..Stand::default() };
        let own = Stand { x: 3.0, z: 1.5, turn: 45.0, ..Stand::default() };
        let again = from_there(&put(&own, &middle), &middle);
        assert!((again.x - own.x).abs() + (again.z - own.z).abs() < 1e-9 && again.turn == 45.0);
        // Somebody at that field is there in the scene, too, when he stands where the farm does.
        let seen = there(&own, [0.5, 0.25]);
        let mut place = middle.place();
        let position = [seen[0], 0.0, seen[1]];
        place.then(Place { position, ..Place::default() });
        let [x, z] = there(&put(&own, &middle), [0.5, 0.25]);
        let [a, _, b] = place.position;
        assert!((a - x).abs() + (b - z).abs() < 1e-9, "{a} {b} {x} {z}");
    }

    /// The ground of a drawn field in a layout, by its parts: `fences` says how they lie.
    fn parts(own: &Layout, field: &Drawn) -> Vec<Triangle> {
        let covered = field.covers.iter().enumerate().filter(|own| *own.1);
        let parts = covered.map(|(at, _)| {
            let (row, tile, part) = (at / field.size[0], at % field.size[0] / 4, at % 4);
            let [x, z] = [field.corner[0] + tile as f32, field.corner[1] + row as f32];
            let corner = |at: usize| [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]][at % 4];
            [corner(part + 1), corner(part + 2), [0.5, 0.5]].map(|[right, down]| {
                let [x, _, z] = own.seen([x + right, 0.0, z + down]);
                [f64::from(x), f64::from(z)]
            })
        });
        parts.collect()
    }

    /// All farms that the games ship an arrangement of, two of each beside each other and turned.
    /// Every farm that the games ship with fields, over two minutes: who is where, by the rule.
    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn the_farms_of_the_games_are_worked_on() {
        let size = |own: &[Triangle]| {
            own.iter().map(|[a, b, c]| side(*a, *b, *c).abs() / 2.0).sum::<f64>()
        };
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = crate::shelf::Shelf::read(folder.as_ref()).unwrap();
            let hands = shelf.field_hands().unwrap();
            let owners = shelf.modules().unwrap();
            let ways = &hands.rules.as_ref().unwrap().walks;
            for cfg in owners.all.iter().filter_map(|own| own.files.first()) {
                let farm = crate::fields::Farm::of(&shelf.game, owners, &shelf.layouts, cfg);
                let Some(farm) = farm else { continue };
                let layouts = shelf.layouts.of(&shelf.game, owners, cfg);
                let layout = layouts.into_iter().find(|own| own.from == farm.from).unwrap();
                let drawn = layout.drawn.iter().filter(|own| !own.is_fence);
                let drawn: Vec<Triangle> = drawn.flat_map(|own| parts(layout, own)).collect();
                let middles = [
                    Stand { x: 100.0, z: -40.0, turn: 90.0, ..Stand::default() },
                    Stand { x: -100.0, z: 30.0, turn: 0.0, ..Stand::default() },
                ];
                let stands: Vec<Stand> = middles
                    .iter()
                    .flat_map(|to| farm.stands.iter().map(move |own| put(own, to)))
                    .collect();
                let own = owners.of(cfg).unwrap();
                let wanted: u32 = hands.of(own.guid).iter().map(|own| own.many).sum();
                let found = farms(owners, hands, &stands);
                let name = cfg.rsplit('/').next().unwrap();
                if wanted == 0 {
                    assert!(found.is_empty(), "{cfg}");
                    continue;
                }
                assert_eq!(found.len(), 2, "{cfg}");
                for (_, fields) in &found {
                    let laid = fields.drawn.concat();
                    let away = (size(&laid) - size(&drawn)).abs();
                    let hidden = drawn.iter().filter(|[a, b, c]| {
                        let middle = [0, 1].map(|axis| (a[axis] + b[axis] + c[axis]) / 3.0);
                        !laid.iter().any(|own| covers(own, middle))
                    });
                    let hidden = hidden.count();
                    println!(
                        "{:?} {name}: {} fields, {} pieces on {:.2} tiles, {away:.4} away from \
                         the layout, {hidden} parts missed",
                        shelf.game.which,
                        fields.stands.len(),
                        fields.drawn.len(),
                        size(&laid),
                    );
                    assert!(away < 0.01 && hidden == 0, "{cfg}");
                }
                let clock = std::time::Instant::now();
                let all = in_scene(&shelf, &stands);
                let took = clock.elapsed().as_secs_f64() * 1000.0;
                let (mut walks, mut works, mut unseen) = (0, 0, 0);
                for (one, _) in &all {
                    for ms in (0..120_000).step_by(1000) {
                        let now = ms % one.timeline.length;
                        unseen += usize::from(one.timeline.opacity(now as f64 / 1000.0) < 1.0);
                        let is_going =
                            plays(&one.timeline, now).is_some_and(|own| ways.contains(&own));
                        *(if is_going { &mut walks } else { &mut works }) += 1;
                    }
                }
                println!(
                    "  {} of 2 x {wanted} workers, {took:.0} ms; of their seconds {works} at \
                     work, {walks} on the way, {unseen} fading",
                    all.len()
                );
                let some = &found[0].1;
                if !some.stands.is_empty() || !some.drawn.is_empty() {
                    assert_eq!(all.len(), 2 * wanted as usize, "{cfg}");
                }
            }
        }
    }
}
