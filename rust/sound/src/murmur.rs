//! What people murmur at a place (Anno 1800): voices that come now and then from where the ear is.
//!
//! The buildings tell a grid what is murmured at them: `AmbientMoodProvider/Murmur` goes into the cell of 8 by 8 metres
//! (0x140267419) under the middle of the building and, where its `BuildBlocker` is larger than 25 square metres
//! (0x140230a31), into the cells under its four corners, each time one more (0x140230950, 0x1402304a0, 0x140c7fdd0). The
//! sound manager asks the grid each frame (0x140c4a0b0) and it begins one (0x140c4adc0) when the last one is over for
//! longer than `DelayBetweenMurmur`:
//!
//! * the cells from trunc(p - (s - 0.5)) to before trunc(p + (s - 0.5)) on both axes, p = the place of the ear / 8 m,
//!   s = `MurmurSectorSize`; for 1 that is one cell, half a cell beside the ear (0x140c4b340 to 0x140c4b398);
//! * in them, how often each kind is there, without the cells in which that kind was heard last (0x140c4b410);
//! * of the kinds only those with the highest `Priority` (0x140c4b945). One is drawn, weight = count * `WeightFactor`:
//!   r = random * sum of the weights; the first with weight >= r, else r goes down by it (0x140c4bab0);
//! * of its cells one is drawn by their counts in the same way (0x140c4bbe2). It sounds in the middle of it, (i + 0.5) * 8 m,
//!   on the ground (0x140c4c2ec), and is told under `MurmurCountGameParameter` how often its kind is there in the cells
//!   with |dx| + |dz| <= `MurmurCellRange` (0x140c4bfa2). Those cells are then the ones of the last time, until another
//!   one is heard (0x140c4c21b): who stays at a place hears it once.
//!
//! Left out, as nothing in the viewer has it: what a fire, a riot, an illness, a festival and a war murmur, and what goes by
//! the happiness of the residents, the attractiveness, a glacier and an event of a monument.
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use anno_files::cfg::Node;

use crate::index::{down, gather};

type Point = [f64; 3];
type Cell = [i64; 2];

/// The part of an asset that says it, and the list of its kinds.
pub const SESSION: &str = "sessionsoundconfig";
const KINDS: &str = "murmurtypemapping";

/// What is murmured, by the small letters of its name.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Kind {
    /// The sound asset.
    event: i64,
    priority: i64,
    weight: f64,
}

/// What the game says of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Murmurs {
    kinds: BTreeMap<String, Kind>,
    /// Seconds between the end of one and the next.
    pub delay: f64,
    /// `MurmurSectorSize` and `MurmurCellRange`, in cells.
    sector: i64,
    near: i64,
    /// The asset of the value that tells how many they are.
    pub count: i64,
    /// Metres of a cell.
    cell: f64,
    /// Square metres from which on a building is at its corners, too.
    large: f64,
}

impl Murmurs {
    /// *own*: what the asset says under `SESSION`; *usual*: files that hold what counts where it says nothing. *cell* and
    /// *large* stand in the program.
    pub fn of(own: &Node, usual: &[&Node], cell: f64, large: f64) -> Result<Self, String> {
        let (mut levels, mut plain) = (Vec::new(), Vec::new());
        usual.iter().for_each(|file| gather(file, SESSION, &mut levels));
        usual.iter().for_each(|file| gather(file, KINDS, &mut plain));
        levels.push(own);
        let number = |name: &str| {
            let own = levels.iter().rev().find_map(|own| own.number(name));
            own.ok_or_else(|| format!("{name} is in no file"))
        };
        let weight = plain.iter().rev().find_map(|own| own.number("weightfactor"));
        let mut kinds = BTreeMap::new();
        for own in own.child(KINDS).into_iter().flat_map(|own| &own.children) {
            let Ok(event) = own.value("murmurevent").parse() else { continue };
            let weight =
                own.number("weightfactor").or(weight).ok_or("WeightFactor is in no file")?;
            let priority = own.number("priority").unwrap_or_default() as i64; // 0: 0x1420b9183
            kinds.insert(own.name.clone(), Kind { event, priority, weight });
        }
        if kinds.is_empty() {
            return Err("MurmurTypeMapping names none".into());
        }
        Ok(Self {
            kinds,
            delay: number("delaybetweenmurmur")? / 1000.0,
            sector: number("murmursectorsize")? as i64,
            near: number("murmurcellrange")? as i64,
            count: number("murmurcountgameparameter")? as i64,
            cell,
            large,
        })
    }

    pub fn event(&self, kind: &str) -> Option<i64> {
        self.kinds.get(kind).map(|own| own.event)
    }
}

/// What an asset says that is murmured at it, in small letters.
pub fn kind(values: &Node) -> Option<String> {
    let own = down(values, &["ambientmoodprovider", "murmur"])?;
    Some(own.text.trim().to_lowercase()).filter(|own| !own.is_empty())
}

/// A building at which something is murmured.
#[derive(Clone, Debug)]
pub struct Building {
    pub kind: String,
    pub middle: [f64; 2],
    /// Of its `BuildBlocker`, as it stands there. None: it has none.
    pub blocker: Option<[[f64; 2]; 4]>,
}

impl Building {
    /// *points*: of the blocker, in the file's own x and z; *at* and *turn*: where it stands in the picture.
    pub fn new(kind: String, points: &[[f64; 2]], at: Point, turn: f64) -> Self {
        let (sin, cos) = turn.to_radians().sin_cos();
        let edge = |axis: usize, far: fn(f64, f64) -> f64| {
            points.iter().map(|own| own[axis]).reduce(far).unwrap_or_default()
        };
        // In the picture x is mirrored.
        let [left, right] = [edge(0, f64::min), edge(0, f64::max)];
        let [back, front] = [edge(1, f64::min), edge(1, f64::max)];
        let corners = [[left, back], [left, front], [right, back], [right, front]].map(|[x, z]| {
            let x = -x;
            [at[0] + x * cos + z * sin, at[2] - x * sin + z * cos]
        });
        let blocker = (!points.is_empty()).then_some(corners);
        Self { kind, middle: [at[0], at[2]], blocker }
    }

    fn points(&self, large: f64) -> Vec<[f64; 2]> {
        let mut all = vec![self.middle];
        let far = |one: [f64; 2], other: [f64; 2]| (one[0] - other[0]).hypot(one[1] - other[1]);
        let is_large = |own: &&[[f64; 2]; 4]| far(own[0], own[1]) * far(own[0], own[2]) > large;
        all.extend(self.blocker.iter().filter(is_large).flatten());
        all
    }
}

/// One that is to be heard now.
#[derive(Clone, Debug, PartialEq)]
pub struct Next {
    pub event: i64,
    pub place: Point,
    /// How often its kind is there.
    pub count: f64,
}

/// What is murmured in a scene.
pub struct Crowds {
    rule: Arc<Murmurs>,
    cells: BTreeMap<Cell, BTreeMap<String, u32>>,
    /// The kind that was heard last, and where.
    last: Option<(String, HashSet<Cell>)>,
}

/// The first whose weight is not below what is left of *drawn*.
fn drawn<T>(all: Vec<(T, f64)>, share: f64) -> Option<T> {
    let mut left = share * all.iter().map(|own| own.1).sum::<f64>();
    for (own, weight) in all {
        if weight >= left {
            return Some(own);
        }
        left -= weight;
    }
    None
}

impl Crowds {
    /// None: nobody murmurs there.
    pub fn of(rule: Arc<Murmurs>, all: &[Building]) -> Option<Self> {
        let mut cells: BTreeMap<Cell, BTreeMap<String, u32>> = BTreeMap::new();
        for own in all.iter().filter(|own| rule.kinds.contains_key(&own.kind)) {
            for [x, z] in own.points(rule.large) {
                // The game counts x the other way than the picture.
                let cell = [-x, z].map(|own| (own / rule.cell).floor() as i64);
                *cells.entry(cell).or_default().entry(own.kind.clone()).or_default() += 1;
            }
        }
        (!cells.is_empty()).then_some(Self { rule, cells, last: None })
    }

    /// The sound assets that may come.
    pub fn events(&self) -> Vec<i64> {
        let kinds: HashSet<&String> = self.cells.values().flat_map(BTreeMap::keys).collect();
        kinds.into_iter().filter_map(|own| self.rule.event(own)).collect()
    }

    fn many(&self, cell: Cell, kind: &str) -> u32 {
        self.cells.get(&cell).and_then(|own| own.get(kind)).copied().unwrap_or_default()
    }

    /// What is murmured now where the *ear* is; None: nothing, or nothing new. *random*: gives 0 to 1.
    pub fn next(&mut self, ear: Point, random: &mut dyn FnMut() -> f64) -> Option<Next> {
        let far = self.rule.sector as f64 - 0.5;
        // No world of the game has a place below 0, where trunc and floor are not the same.
        let ends = [-ear[0], ear[2]].map(|own| {
            let own = own / self.rule.cell;
            ((own - far).floor() as i64, (own + far).floor() as i64)
        });
        let around =
            (ends[1].0..ends[1].1).flat_map(|z| (ends[0].0..ends[0].1).map(move |x| [x, z]));
        let around: Vec<Cell> = around.collect();
        let is_new = |cell: &Cell, kind: &str| {
            self.last.as_ref().is_none_or(|own| own.0 != kind || !own.1.contains(cell))
        };
        let counts = |kind: &str| -> Vec<(Cell, f64)> {
            let new = around.iter().filter(|own| is_new(own, kind));
            new.map(|own| (*own, f64::from(self.many(*own, kind))))
                .filter(|own| own.1 > 0.0)
                .collect()
        };
        let mut heard: Vec<((&String, &Kind), f64)> = Vec::new();
        let mut first = i64::MIN;
        for (name, kind) in &self.rule.kinds {
            let count: f64 = counts(name).iter().map(|own| own.1).sum();
            if count == 0.0 || kind.priority < first {
                continue;
            }
            if kind.priority > first {
                first = kind.priority;
                heard.clear();
            }
            heard.push(((name, kind), count * kind.weight));
        }
        let (name, kind) = drawn(heard, random())?;
        let [x, z] = drawn(counts(name), random())?;
        let (mut count, mut cells, near) = (0, HashSet::new(), self.rule.near);
        for dz in -near..=near {
            for dx in -(near - dz.abs())..=near - dz.abs() {
                let own = self.many([x + dx, z + dz], name);
                if own > 0 {
                    count += own;
                    cells.insert([x + dx, z + dz]);
                }
            }
        }
        let (name, event) = (name.clone(), kind.event);
        self.last = Some((name, cells));
        let [x, z] = [x, z].map(|own| (own as f64 + 0.5) * self.rule.cell);
        Some(Next { event, place: [-x, 0.0, z], count: count.into() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = "<SessionSoundConfig><MurmurSectorSize>1</MurmurSectorSize>\
        <MurmurCellRange>1</MurmurCellRange><DelayBetweenMurmur>20000</DelayBetweenMurmur>\
        <MurmurCountGameParameter>7</MurmurCountGameParameter><MurmurTypeMapping>\
        <Mine><MurmurEvent>1</MurmurEvent></Mine>\
        <Bar><MurmurEvent>2</MurmurEvent><WeightFactor>3</WeightFactor></Bar>\
        <War><MurmurEvent>3</MurmurEvent><Priority>10</Priority></War>\
        </MurmurTypeMapping></SessionSoundConfig>";
    const USUAL: &str = "<All><SessionSoundConfig><MurmurTypeMapping><MurmurEvent>0</MurmurEvent>\
        <WeightFactor>1</WeightFactor></MurmurTypeMapping></SessionSoundConfig></All>";

    fn crowds(all: &[(&str, f64, f64)], side: f64) -> Crowds {
        let (own, usual) = (Node::read(CONFIG), Node::read(USUAL));
        let rule = Murmurs::of(own.child(SESSION).unwrap(), &[&usual], 8.0, 25.0).unwrap();
        assert_eq!(rule.delay, 20.0);
        let half = side / 2.0;
        let square = [[-half, -half], [half, half]];
        let all =
            all.iter().map(|own| Building::new(own.0.into(), &square, [own.1, 0.0, own.2], 90.0));
        Crowds::of(rule.into(), &all.collect::<Vec<_>>()).unwrap()
    }

    /// Who hears cell 0, 0 of the game: half a cell beside it.
    const EAR: Point = [-8.0, 30.0, 8.0];

    #[test]
    fn who_stays_hears_it_once() {
        let mut own = crowds(&[("mine", -4.0, 4.0)], 2.0);
        let first = Next { event: 1, place: [-4.0, 0.0, 4.0], count: 1.0 };
        assert_eq!(own.next(EAR, &mut || 0.5), Some(first));
        assert_eq!(own.next(EAR, &mut || 0.5), None);
        assert_eq!(own.next([-30.0, 0.0, 30.0], &mut || 0.5), None);
        assert_eq!(own.events(), [1]);
    }

    #[test]
    fn what_matters_most_comes_first_and_the_rest_by_weight() {
        let mut own = crowds(&[("mine", -4.0, 4.0), ("bar", -4.0, 4.0), ("bar", -4.0, 4.0)], 2.0);
        // bar: 2 * 3, mine: 1 * 1.
        let mut second = own.next(EAR, &mut || 0.9).unwrap();
        assert_eq!((second.event, own.next(EAR, &mut || 0.0).unwrap().event), (1, 2));
        second = own.next(EAR, &mut || 0.9).unwrap();
        assert_eq!(second.event, 1, "the bar was heard last");
        let mut own = crowds(&[("bar", -4.0, 4.0), ("war", -4.0, 4.0)], 2.0);
        assert_eq!(own.next(EAR, &mut || 0.0).unwrap().event, 3);
    }

    #[test]
    fn a_large_building_is_at_its_corners_too() {
        // Its middle in cell 0, 0, two corners beside it on each axis and one across.
        let mut own = crowds(&[("mine", -6.0, 6.0)], 6.0);
        // |dx| + |dz| <= 1: the one across is too far.
        assert_eq!(own.next(EAR, &mut || 0.0).unwrap().count, 4.0);
        assert_eq!(crowds(&[("mine", -6.0, 6.0)], 5.0).next(EAR, &mut || 0.0).unwrap().count, 1.0);
    }
}
