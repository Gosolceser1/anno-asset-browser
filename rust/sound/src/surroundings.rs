//! The noise of a place (Anno 1800): what lies around the ear, as numbers that one endless sound follows.
//!
//! The game keeps a grid of cells of 4 by 4 metres with what each is: meadow, forest, coast, a kind of building. An object
//! on a cell counts more than its ground: of all whose `AmbientMoodProvider/DynamicEnvironmentType` is not `None` the
//! one with the highest `EnvironmentTypePriorities/Priority` (0x140c477c2 to 0x140c47804). When the camera moves,
//! 0x140c46750 counts the cells in four squares around the ear e, k = 0 to 3 (0x140c46f70), and tells for each kind
//!
//! ```text
//! percent = count * 100 / n^2             under EnvironmentTypeMapping/<kind>/AssociatedGameParameterSector<k + 1>
//! f = the way the camera looks on the ground, turned by k * 90 degrees:  f.x = c * d.x - s * d.z, f.z = s * d.x + c * d.z
//! r = (f.z, -f.x)
//! p(i, j) = e + 2 m * f + 2 m * r + 4 m * (i * f + j * r),  i and j from 0 to n - 1;  its cell is trunc(p / 4 m)
//! ```
//!
//! n, one for all four, is how far one sees there, at most 32 m (0x140c46a70 to 0x140c46d5f): a and b are the shares of
//! 32 m along f and r that are in the picture;
//!
//! ```text
//! A = trunc(floor(10 * a * 8) / 10), B = trunc(b * 8 + 0.7),  n = max over k of min(max(A, B), A + 2, B + 2), at least 1
//! ```
//!
//! What plays is the `EnvironmentEvent` of the asset with `MetaSoundConfig`, from the beginning of a game on.
//!
//! Left out: the ground itself (meadow, forest, coast, water), as a scene of the viewer has no map: cells without an object
//! are counted and told to nobody, so that one hears the buildings as loud as the game has them, and no meadow.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use anno_files::cfg::Node;

use crate::ear::View;
use crate::index::down;

type Point = [f64; 3];

const KINDS: &str = "environmenttypemapping";
const PRIORITIES: &str = "environmenttypepriorities";
/// No object is of that kind.
const NONE: &str = "none";
const SECTORS: usize = 4;

/// What stands in the program.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbers {
    /// Metres of a cell.
    pub cell: f64,
    /// So many cells are seen at most.
    pub most: f64,
    /// What is added to the second share, in cells.
    pub more: f64,
}

/// What the game tells of each kind.
#[derive(Clone, Debug, PartialEq)]
pub struct Surroundings {
    /// By the kind in small letters: the number of the value for each square.
    kinds: HashMap<String, [Option<u32>; SECTORS]>,
    priorities: HashMap<String, f64>,
    numbers: Numbers,
    /// The sound asset that follows it.
    pub event: i64,
}

impl Surroundings {
    /// *session* and *meta*: what the two assets say. *number*: under which number the banks know an asset.
    pub fn of(
        session: &Node,
        meta: &Node,
        numbers: Numbers,
        number: impl Fn(i64) -> Option<u32>,
    ) -> Result<Self, String> {
        let event = meta.value("environmentevent").parse();
        let event = event.map_err(|_| "EnvironmentEvent is not named")?;
        let kinds = session.child(KINDS).into_iter().flat_map(|own| &own.children);
        let of = |own: &Node, at: usize| {
            let own = own.value(&format!("associatedgameparametersector{}", at + 1));
            own.parse().ok().and_then(&number)
        };
        let kinds: HashMap<_, _> =
            kinds.map(|own| (own.name.clone(), std::array::from_fn(|at| of(own, at)))).collect();
        if kinds.is_empty() {
            return Err("EnvironmentTypeMapping names no kind".into());
        }
        let all = session.child(PRIORITIES).into_iter().flat_map(|own| &own.children);
        let priorities = all.filter_map(|own| Some((own.name.clone(), own.number("priority")?)));
        Ok(Self { kinds, priorities: priorities.collect(), numbers, event })
    }

    /// The numbers of all its values.
    pub fn told(&self) -> Vec<u32> {
        self.kinds.values().flatten().flatten().copied().collect()
    }
}

/// What an asset says that it is for the ear, in small letters.
pub fn kind(values: &Node) -> Option<String> {
    let own = down(values, &["ambientmoodprovider", "dynamicenvironmenttype"])?;
    Some(own.text.trim().to_lowercase()).filter(|own| !own.is_empty())
}

/// An object that counts: its kind, and its corners in the picture, one after the other around it.
pub type Ground = (String, [[f64; 2]; 4]);

/// Percent by the number of the value.
type Percents = Arc<HashMap<u32, f64>>;

/// What lies around in a scene.
pub struct Cells {
    rule: Arc<Surroundings>,
    cells: HashMap<[i64; 2], String>,
    /// What was told for that camera last: each sound and each switch asks.
    last: Mutex<Option<(View, Percents)>>,
}

/// Whether the two have an area in common: nothing lies between them along any of their edges.
fn overlap(one: &[[f64; 2]; 4], other: &[[f64; 2]; 4]) -> bool {
    const TOUCHES: f64 = 1e-6;
    let span = |all: &[[f64; 2]; 4], [x, z]: [f64; 2]| {
        let all = all.iter().map(|own| own[0] * x + own[1] * z);
        all.fold([f64::INFINITY, f64::NEG_INFINITY], |own, at| [own[0].min(at), own[1].max(at)])
    };
    let ways = [one, other]
        .into_iter()
        .flat_map(|own| [1, 3].map(|next| [own[next][1] - own[0][1], own[0][0] - own[next][0]]));
    ways.filter(|own| own[0].hypot(own[1]) > TOUCHES).all(|[x, z]| {
        let long = x.hypot(z);
        let way = [x / long, z / long];
        let ([low, high], [least, most]) = (span(one, way), span(other, way));
        low + TOUCHES < most && least + TOUCHES < high
    })
}

impl Cells {
    /// None: nothing there counts.
    pub fn of(rule: Arc<Surroundings>, all: &[Ground]) -> Option<Self> {
        let size = rule.numbers.cell;
        let mut cells: HashMap<[i64; 2], (String, f64)> = HashMap::new();
        for (kind, corners) in all.iter().filter(|own| own.0 != NONE) {
            let Some(&priority) = rule.priorities.get(kind).filter(|own| **own > 0.0) else {
                continue;
            };
            // The game counts x the other way than the picture.
            let corners = corners.map(|[x, z]| [-x, z]);
            let ends = |axis: usize| {
                let all = corners.iter().map(|own| own[axis] / size);
                let low = all.clone().fold(f64::INFINITY, f64::min).floor() as i64;
                low..=all.fold(f64::NEG_INFINITY, f64::max).floor() as i64
            };
            for x in ends(0) {
                for z in ends(1) {
                    let [left, back] = [x, z].map(|own| own as f64 * size);
                    let (right, front) = (left + size, back + size);
                    let cell = [[left, back], [right, back], [right, front], [left, front]];
                    if cells.get(&[x, z]).is_none_or(|own| own.1 < priority)
                        && overlap(&cell, &corners)
                    {
                        cells.insert([x, z], (kind.clone(), priority));
                    }
                }
            }
        }
        let cells: HashMap<_, _> = cells.into_iter().map(|(at, own)| (at, own.0)).collect();
        (!cells.is_empty()).then(|| Self { rule, cells, last: Mutex::default() })
    }

    /// The share of the way from *from* along *to* that is in the picture of the camera.
    fn seen(view: &View, [wide, high]: [f64; 2], from: Point, to: Point) -> f64 {
        let [right, up, ahead] = view.axes();
        let dot = |one: Point, other: Point| -> f64 { (0..3).map(|at| one[at] * other[at]).sum() };
        let far = [0, 1, 2].map(|axis| from[axis] - view.place[axis]);
        let edges = [(right, wide), (right, -wide), (up, high), (up, -high)];
        let ends = edges.into_iter().filter_map(|(axis, edge)| {
            // Outside is where the way to the side is longer than the edge lets it be at that depth.
            let side = edge.signum();
            let off = |own: Point| side * dot(own, axis) - edge.abs() * dot(own, ahead);
            (off(to) > 0.0).then(|| -off(far) / off(to))
        });
        ends.fold(1.0, f64::min)
    }

    /// `values`, worked out once for each camera.
    pub fn known(&self, view: &View, ear: Point) -> Percents {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, own)) = last.as_ref().filter(|own| own.0 == *view) {
            return own.clone();
        }
        let own = Arc::new(self.values(view, ear).into_iter().collect::<HashMap<_, _>>());
        *last = Some((*view, own.clone()));
        own
    }

    /// One of them; None: it is none of these.
    pub fn value(&self, number: u32, view: &View, ear: Point) -> Option<f64> {
        self.known(view, ear).get(&number).copied()
    }

    /// The values and their numbers for that camera and that *ear*. All of them are told, also those that are 0.
    pub fn values(&self, view: &View, ear: Point) -> Vec<(u32, f64)> {
        let mut found: HashMap<u32, f64> =
            self.rule.told().into_iter().map(|own| (own, 0.0)).collect();
        let Numbers { cell, most, more } = self.rule.numbers;
        let long = view.ahead[0].hypot(view.ahead[2]);
        let Some(edges) = view.edges.filter(|_| long > 0.0) else {
            return found.into_iter().collect();
        };
        // From here on as the game counts x.
        let ahead = [-view.ahead[0] / long, view.ahead[2] / long];
        let at = [-ear[0], ear[2]];
        let ways: [_; SECTORS] = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
        let ways = ways.map(|(cos, sin)| {
            let own = [cos * ahead[0] - sin * ahead[1], sin * ahead[0] + cos * ahead[1]];
            [own, [own[1], -own[0]]]
        });
        let side = ways.iter().map(|own| {
            let [one, other] = own.map(|[x, z]| {
                let to = [-x * most * cell, 0.0, z * most * cell];
                Self::seen(view, edges, ear, to).max(0.0)
            });
            let one = ((one * most * 10.0).floor() / 10.0) as i64;
            let other = (other * most + more) as i64;
            one.max(other).min(one + 2).min(other + 2)
        });
        let side = side.max().unwrap_or_default().max(1);
        for (sector, [ahead, right]) in ways.into_iter().enumerate() {
            for (one, other) in (0..side).flat_map(|one| (0..side).map(move |own| (one, own))) {
                let [one, other] = [one, other].map(|own| (own as f64 + 0.5) * cell);
                let place = [0, 1].map(|axis| at[axis] + one * ahead[axis] + other * right[axis]);
                let Some(kind) = self.cells.get(&place.map(|own| (own / cell).floor() as i64))
                else {
                    continue;
                };
                let number = self.rule.kinds.get(kind).and_then(|own| own[sector]);
                let own = number.and_then(|own| found.get_mut(&own));
                own.into_iter().for_each(|own| *own += 100.0 / (side * side) as f64);
            }
        }
        found.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SESSION: &str = "<A><EnvironmentTypePriorities><Field><Priority>10</Priority></Field>\
        <Harbor><Priority>40</Priority></Harbor></EnvironmentTypePriorities><EnvironmentTypeMapping>\
        <Field><AssociatedGameParameterSector1>1</AssociatedGameParameterSector1>\
        <AssociatedGameParameterSector3>3</AssociatedGameParameterSector3></Field>\
        <Harbor><AssociatedGameParameterSector1>11</AssociatedGameParameterSector1></Harbor>\
        <Meadow><AssociatedGameParameterSector1>21</AssociatedGameParameterSector1></Meadow>\
        </EnvironmentTypeMapping></A>";
    const META: &str = "<A><EnvironmentEvent>5</EnvironmentEvent></A>";

    fn rule() -> Arc<Surroundings> {
        let [session, meta] = [SESSION, META].map(|own| Node::read(own).children[0].clone());
        let numbers = Numbers { cell: 4.0, most: 8.0, more: 0.7 };
        let own = Surroundings::of(&session, &meta, numbers, |own| Some(own as u32)).unwrap();
        assert_eq!(own.event, 5);
        own.into()
    }

    fn square(x: f64, z: f64, half: f64) -> [[f64; 2]; 4] {
        let [left, right, back, front] = [x - half, x + half, z - half, z + half];
        [[left, back], [right, back], [right, front], [left, front]]
    }

    /// From high up and steeply down along -z: all four squares are whole.
    fn told(all: &[Ground], edges: Option<[f64; 2]>) -> HashMap<u32, f64> {
        let long = 100.1_f64.hypot(1.0);
        let ahead = [0.0, -100.1 / long, -1.0 / long];
        let view = View { place: [0.0, 100.1, 1.0], ahead, edges };
        let cells = Cells::of(rule(), all).unwrap();
        cells.values(&view, [0.0; 3]).into_iter().collect()
    }

    #[test]
    fn what_lies_ahead_is_told_in_percent() {
        // 32 m ahead on both sides: all of the first square and none of the third.
        let field = |z| ("field".to_owned(), square(0.0, z, 32.0));
        let own = told(&[field(-32.0)], Some([9.0; 2]));
        assert_eq!((own[&1], own[&3], own[&11]), (100.0, 0.0, 0.0));
        let own = told(&[field(32.0)], Some([9.0; 2]));
        assert_eq!((own[&1], own[&3]), (0.0, 100.0));
        // Nobody knows how wide the picture is: nothing is told but that there is nothing.
        assert!(told(&[field(32.0)], None).values().all(|own| *own == 0.0));
    }

    #[test]
    fn the_highest_priority_counts_on_a_cell() {
        let field = ("field".to_owned(), square(0.0, -32.0, 32.0));
        // A quarter of each side of the first square, which lies at both sides of x = 0 or at one.
        let harbor = ("harbor".to_owned(), square(0.0, -16.0, 16.0));
        let meadow = ("meadow".to_owned(), square(0.0, -16.0, 16.0));
        let own = told(&[harbor.clone(), field.clone(), meadow], Some([9.0; 2]));
        assert_eq!((own[&11], own[&1], own[&21]), (50.0, 50.0, 0.0));
        assert_eq!(told(&[field, harbor], Some([9.0; 2])), own);
    }

    #[test]
    fn who_sees_less_counts_fewer_cells() {
        // A harbor of two by two cells ahead, half of it in the first square, which begins at the line of sight: 2 cells
        // of 64, or of 4 for who sees only two cells far.
        let harbor = ("harbor".to_owned(), square(0.0, -4.0, 4.0));
        let wide = told(std::slice::from_ref(&harbor), Some([9.0; 2]))[&11];
        let narrow = told(&[harbor], Some([0.081; 2]))[&11];
        assert_eq!((wide, narrow), (100.0 * 2.0 / 64.0, 100.0 * 2.0 / 4.0));
    }

    #[test]
    fn a_turned_object_lies_only_where_it_is() {
        let turned = [[0.0, -6.0], [6.0, 0.0], [0.0, 6.0], [-6.0, 0.0]];
        assert!(overlap(&square(2.0, 2.0, 2.0), &turned));
        assert!(!overlap(&square(6.0, 6.0, 2.0), &turned));
        assert!(!overlap(&square(2.0, 2.0, 2.0), &square(6.0, 2.0, 2.0)));
    }
}
