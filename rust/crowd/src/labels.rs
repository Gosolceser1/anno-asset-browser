//! The names beside an open exploded view, each with a line to what it names (`arrange` of
//! app/exploded_labels.py). What can have a name is told once; from then on a picture is one
//! call.
use crate::columns::{
    Columns, Floor, Layout, Part, Place, Room, beside, beside_the_card, sides_of,
};
use crate::cutting::room::Ends;
use crate::lists::List;
use crate::motion::named::{Key as InPlan, Opened};
use crate::outline::Outline;
use crate::seen_box::{Bounds, Camera, Point, Seen, Spot, distance};

/// Seconds a name takes to its new place in the column.
const GLIDE: f64 = 0.2;
/// Of a box's diagonal: a place this far outside is still in it.
const SLACK: f64 = 0.02;
/// Parts whose sizes differ by less than one of so many are equally large.
const ALIKE: f64 = 1e6;
const NO_TEXT: u32 = u32::MAX;

/// So many of a list, from the first one on.
#[repr(C)]
#[derive(Clone, Copy)]
struct Range {
    first: u32,
    count: u32,
}

impl Range {
    fn of<'a, T>(&self, all: &'a [T]) -> Option<&'a [T]> {
        all.get(self.first as usize..)?.get(..self.count as usize)
    }
}

/// A part or unit that may be named.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Item {
    size: [f64; 2],
    part: u32,
    unit: i32,
    /// Which text; what has the same one is named once.
    text: u32,
    land: i32,
    units: Range,
    /// The pieces that its small things go with, and all of its pieces.
    reach: Range,
    whole: Range,
    /// Whether it comes first, whether it has a name in any case, whether it is a floor.
    first: u32,
    always: u32,
    numbered: u32,
}

/// Pieces that stay together as long as they go the same way.
#[repr(C)]
#[derive(Clone, Copy)]
struct Unit {
    around: Bounds,
    pieces: Range,
}

/// All that can have a name.
#[repr(C)]
pub struct ItemsTold {
    items: List<Item>,
    units: List<Unit>,
    pieces: List<u32>,
    /// Of each piece its box, that with its small things, and the places on its surface.
    boxes: List<Bounds>,
    reaches: List<Bounds>,
    places: List<Range>,
    points: List<Point>,
    /// Another number: the parts are grouped another way, and no name stays where it was.
    group: u32,
    /// Whether the units are floors.
    floors: u32,
}

/// One picture.
#[repr(C)]
pub struct PictureTold {
    projection: [f64; 16],
    view: [f64; 16],
    size: [f64; 2],
    taken: [f64; 2],
    now: f64,
    offsets: List<Point>,
    /// The way of each piece once everything has arrived.
    goal: List<Point>,
    /// Instead of what is worked out from those, for each item: its box now, what is seen of
    /// it, of what it will be, all of that, and that with its small things. No numbers where
    /// nothing is left of it.
    given: List<[Bounds; 4]>,
    /// Whether a line ends at the side of the box and not on the surface.
    boxed: u32,
}

/// A name of the picture.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Named {
    pub place: Spot,
    /// The line, in the world.
    pub from: Point,
    pub to: Point,
    pub item: u32,
}

#[repr(C)]
pub struct Answer {
    names: List<Named>,
    /// Whether names are on their way to another place.
    moving: u32,
}

type Key = (u32, i32);

/// What the last layout was worked out for.
#[derive(PartialEq)]
struct Asked {
    keys: Vec<Key>,
    parts: Vec<Part>,
    room: Room,
    others: Vec<[f64; 4]>,
    around: Vec<Spot>,
}

/// The items as they were told.
#[derive(Default)]
struct Told {
    items: Vec<Item>,
    units: Vec<Unit>,
    pieces: Vec<u32>,
    boxes: Vec<Bounds>,
    reaches: Vec<Bounds>,
    places: Vec<Range>,
    points: Vec<Point>,
    group: u32,
    floors: bool,
}

#[derive(Default)]
pub struct Labels {
    told: Told,
    layout: Vec<(Key, Place)>,
    asked: Option<Asked>,
    shown: Vec<(Key, Spot)>,
    /// How far each was from its new place, at the moment `since`.
    behind: Vec<(Key, Spot)>,
    since: f64,
    names: Vec<Named>,
}

/// The four boxes of an item, see `PictureTold::given`.
struct Boxes {
    now: Option<Bounds>,
    then: Option<Bounds>,
    lies: Bounds,
    reach: Bounds,
}

fn range(first: usize, count: usize) -> Range {
    Range { first: first as u32, count: count as u32 }
}

/// Those *numbers*, put behind *all*.
fn some(all: &mut Vec<u32>, numbers: &[usize]) -> Range {
    all.extend(numbers.iter().map(|&own| own as u32));
    range(all.len() - numbers.len(), numbers.len())
}

fn found<T: Copy>(all: &[(Key, T)], key: Key) -> Option<T> {
    all.iter().find(|own| own.0 == key).map(|own| own.1)
}

fn is_there(own: &Bounds) -> Option<Bounds> {
    (!own.low[0].is_nan()).then_some(*own)
}

impl Told {
    /// The box of a unit's pieces, or that around all of them where they went different ways.
    fn unit_box(&self, unit: &Unit, offsets: &[Point]) -> Option<Bounds> {
        let pieces = unit.pieces.of(&self.pieces)?;
        let way = *offsets.get(*pieces.first()? as usize)?;
        if pieces.iter().all(|&piece| offsets.get(piece as usize) == Some(&way)) {
            return Some(unit.around.at(way));
        }
        self.around(pieces, &self.boxes, offsets)
    }

    fn around(&self, pieces: &[u32], boxes: &[Bounds], offsets: &[Point]) -> Option<Bounds> {
        Bounds::around(
            pieces.iter().map(|&piece| boxes[piece as usize].at(offsets[piece as usize])),
        )
    }

    fn item_box(&self, item: &Item, offsets: &[Point]) -> Option<Bounds> {
        let units = item.units.of(&self.units)?;
        let boxes: Option<Vec<_>> = units.iter().map(|unit| self.unit_box(unit, offsets)).collect();
        Bounds::around(boxes?.into_iter())
    }

    fn boxes_of(&self, item: &Item, offsets: &[Point], goal: &[Point]) -> Option<Boxes> {
        let (now, lies) = (self.item_box(item, offsets)?, self.item_box(item, goal)?);
        let reach = self.around(item.reach.of(&self.pieces)?, &self.reaches, goal)?;
        Some(Boxes { now: Some(now), then: Some(lies), lies, reach })
    }

    /// The place on the surface of *item* next to *side* of its *box*, that itself when none is
    /// in there.
    fn touched(&self, item: &Item, side: Point, own: &Bounds, offsets: &[Point]) -> Option<Point> {
        let slack = SLACK * own.diagonal();
        let (low, high) = (own.low.map(|value| value - slack), own.high.map(|value| value + slack));
        let (mut nearest, mut best) = (side, f64::INFINITY);
        for &piece in item.whole.of(&self.pieces)? {
            let way = offsets[piece as usize];
            for point in self.places.get(piece as usize)?.of(&self.points)? {
                let at: Point = std::array::from_fn(|axis| point[axis] + way[axis]);
                let far = distance(at, side);
                if far < best && (0..3).all(|axis| low[axis] <= at[axis] && at[axis] <= high[axis])
                {
                    (nearest, best) = (at, far);
                }
            }
        }
        Some(nearest)
    }

    fn fits(&self) -> bool {
        let count = self.boxes.len();
        self.reaches.len() == count
            && (self.places.is_empty() || self.places.len() == count)
            && self.pieces.iter().all(|&piece| (piece as usize) < count)
            && self.units.iter().all(|unit| unit.pieces.count > 0)
    }
}

/// What may have a name beside the open model, for `Labels::tells`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nameable {
    pub key: InPlan,
    /// Of its name, in pixels.
    pub size: [f64; 2],
    /// Which text; what has the same one is named once. None: it has none.
    pub text: Option<u32>,
    /// The rank of the ground or yard that it is.
    pub land: Option<u32>,
    pub is_first: bool,
    pub always: bool,
}

/// The camera of a picture, both matrices column by column; its size; how much of its lower left
/// corner is taken; and its second.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub projection: [f64; 16],
    pub view: [f64; 16],
    pub size: [f64; 2],
    pub taken: [f64; 2],
    pub now: f64,
}

impl Labels {
    /// What can have a name in the *opened* model. *reaches*: each piece with its small things;
    /// *places*: those on its surface; *group*: another number for another plan.
    pub fn tells(
        &mut self,
        opened: &Opened,
        names: &[Nameable],
        (reaches, places): (&[Ends], &[Vec<Point>]),
        group: u32,
    ) {
        let plan = opened.plan;
        let mut told = Told { group, floors: plan.floors, ..Told::default() };
        let bounds = |all: &[Ends]| all.iter().map(Bounds::of).collect();
        (told.boxes, told.reaches) = (bounds(&opened.split.boxes), bounds(reaches));
        for own in places {
            told.places.push(range(told.points.len(), own.len()));
            told.points.extend(own);
        }
        for own in names {
            let (part, unit) = own.key;
            let units = &plan.group.units[part];
            let first = told.units.len();
            for number in unit.map_or(0..units.len(), |unit| unit..unit + 1) {
                let pieces = some(&mut told.pieces, &plan.staying(&units[number]));
                let around = Bounds::of(&plan.group.boxes[part][number]);
                told.units.push(Unit { around, pieces });
            }
            let whole = plan.pieces_of(own.key);
            let item = Item {
                size: own.size,
                part: part as u32,
                unit: unit.map_or(-1, |unit| unit as i32),
                text: own.text.unwrap_or(NO_TEXT),
                land: own.land.map_or(-1, |land| land as i32),
                units: range(first, told.units.len() - first),
                reach: some(&mut told.pieces, &plan.staying(&whole)),
                whole: some(&mut told.pieces, &whole),
                first: own.is_first.into(),
                always: own.always.into(),
                numbered: (plan.is_by_floor() && unit.is_some()).into(),
            };
            told.items.push(item);
        }
        self.takes(told);
    }

    /// The names of that picture, and whether they are on their way to another place. *offsets*:
    /// where each piece is, and where it will be. *boxed*: of each item its box now, if only the
    /// box counts, as for a small thing alone.
    pub fn arranges(
        &mut self,
        frame: &Frame,
        (offsets, goal): (&[Point], &[Point]),
        (given, is_boxed): (&[[Option<Ends>; 4]], bool),
    ) -> Option<(&[Named], bool)> {
        let bounds = |own: Option<Ends>| Bounds::of(&own.unwrap_or([f64::NAN; 6]));
        let given: Vec<[Bounds; 4]> = given.iter().map(|own| own.map(bounds)).collect();
        let told = PictureTold {
            projection: frame.projection,
            view: frame.view,
            size: frame.size,
            taken: frame.taken,
            now: frame.now,
            offsets: List::of(offsets),
            goal: List::of(goal),
            given: List::of(&given),
            boxed: is_boxed.into(),
        };
        // SAFETY: the lists are of slices that live until the end of the call.
        let moving = unsafe { self.arrange(&told) }?.moving != 0;
        Some((&self.names, moving))
    }

    fn takes(&mut self, told: Told) {
        if told.group != self.told.group {
            self.layout.clear();
            self.asked = None;
        }
        self.told = told;
    }

    /// # Safety
    /// All lists are as long as they say and stay unchanged during the call.
    pub unsafe fn take_items(&mut self, told: &ItemsTold) -> Option<()> {
        // SAFETY: the caller of this function promises that the lists of *told* are as long as they
        // say and stay unchanged during the call.
        let told = unsafe {
            Told {
                items: told.items.read()?.to_vec(),
                units: told.units.read()?.to_vec(),
                pieces: told.pieces.read()?.to_vec(),
                boxes: told.boxes.read()?.to_vec(),
                reaches: told.reaches.read()?.to_vec(),
                places: told.places.read()?.to_vec(),
                points: told.points.read()?.to_vec(),
                group: told.group,
                floors: told.floors != 0,
            }
        };
        if !told.fits() {
            return None;
        }
        self.takes(told);
        Some(())
    }

    /// Find each name's place in the picture *told*.
    ///
    /// # Safety
    /// As for `take_items`.
    pub unsafe fn arrange(&mut self, told: &PictureTold) -> Option<Answer> {
        // SAFETY: the caller of this function promises that the lists of *told* are as long as they
        // say and stay unchanged during the call.
        let (offsets, goal) = unsafe { (told.offsets.read()?, told.goal.read()?) };
        // SAFETY: the caller of this function promises that the lists of *told* are as long as they
        // say and stay unchanged during the call.
        let given = unsafe { told.given.read()? };
        let (count, items) = (self.told.boxes.len(), &self.told.items);
        if offsets.len() != count || !given.is_empty() && given.len() != items.len() {
            return None;
        }
        let camera = Camera::new(told.projection, told.view, told.size[0], told.size[1]);
        let mut boxes = Vec::with_capacity(items.len());
        for (number, item) in items.iter().enumerate() {
            boxes.push(match given.get(number) {
                Some([now, then, lies, reach]) => {
                    Boxes { now: is_there(now), then: is_there(then), lies: *lies, reach: *reach }
                }
                None if goal.len() == count => self.told.boxes_of(item, offsets, goal)?,
                None => return None,
            });
        }
        // The largest first, once all have arrived.
        let mut keys: Vec<usize> = (0..items.len()).collect();
        let sizes: Vec<f64> =
            boxes.iter().map(|own| (own.lies.diagonal() * ALIKE).round()).collect();
        keys.sort_by(|&one, &two| sizes[two].total_cmp(&sizes[one]));
        let seen = self.told.named(&keys, &boxes, &camera);
        self.names.clear();
        if !seen.is_empty() {
            self.set_out(told, &camera, &keys, &boxes, &seen, offsets)?;
        }
        let moving = !self.behind.is_empty() && !self.names.is_empty();
        Some(Answer { names: List::of(&self.names), moving: moving.into() })
    }

    fn set_out(
        &mut self,
        told: &PictureTold,
        camera: &Camera,
        keys: &[usize],
        boxes: &[Boxes],
        seen: &[Name],
        offsets: &[Point],
    ) -> Option<()> {
        let items = &self.told.items;
        let (mut span, mut span_then) = (WIDE, WIDE);
        let (mut around, mut around_then) = (Vec::new(), Vec::new());
        for name in seen {
            around.extend(name.now.corners);
            around_then.extend(name.then.corners);
            span = wider(span, name.now.across);
            span_then = wider(span_then, name.then.across);
        }
        let there = keys.iter().filter_map(|&key| camera.seen(&boxes[key].lies));
        let others: Vec<_> =
            there.map(|own| [own.across[0], own.across[1], own.down[0], own.down[1]]).collect();
        // The names stand beside all of the model, also what has no name itself.
        for own in keys.iter().filter_map(|&key| camera.seen(&boxes[key].reach)) {
            span = wider(span, own.across);
            span_then = wider(span_then, own.across);
            around.extend(own.corners);
            around_then.extend(own.corners);
        }
        let key_of = |name: &Name| (items[name.item].part, items[name.item].unit);
        let before: Layout = seen.iter().map(|name| found(&self.layout, key_of(name))).collect();
        let [wide, high] = told.size;
        let room = Room { span: span_then, wide, high, taken: told.taken };
        let mut parts: Vec<Part> = seen
            .iter()
            .map(|name| Part {
                starts: [name.then.left.0, name.then.right.0],
                size: items[name.item].size,
                always: items[name.item].always != 0,
                right: false,
            })
            .collect();
        for (part, right) in beside_the_card(&parts, &room, &before).into_iter().enumerate() {
            parts[part].right = right;
        }
        let floors: Vec<Floor> = seen
            .iter()
            .map(|name| {
                let (item, lies) = (&items[name.item], &boxes[name.item].lies);
                let (low, middle) = (lies.low[1], lies.middle()[1]);
                let numbered = item.numbered != 0;
                Floor { part: item.part, unit: item.unit, land: item.land, low, middle, numbered }
            })
            .collect();
        let ends: Vec<_> = parts.iter().map(|part| part.starts.map(|spot| spot[0])).collect();
        let on_left = sides_of(&ends, span_then, &before);
        // While nothing moves they stay as they are: the two rules could overrule each other
        // for ever.
        let asked = Asked {
            keys: seen.iter().map(key_of).collect(),
            parts,
            room,
            others,
            around: around_then,
        };
        let (mut layout, mut changed) = (before.clone(), false);
        if self.asked.as_ref() != Some(&asked) {
            let columns = Columns {
                parts: &asked.parts,
                floors: &floors,
                ordered: self.told.floors,
                room,
                others: &asked.others,
                around: &asked.around,
            };
            layout = columns.arranged(&before);
            let now: Vec<_> = asked
                .keys
                .iter()
                .zip(&layout)
                .filter_map(|(&key, place)| Some((key, (*place)?)))
                .collect();
            changed = differs(&self.layout, &now);
            self.layout = now;
        }
        // A name is as high as the end of its part where its line starts.
        let parts = &asked.parts;
        let heights: Vec<f64> = seen
            .iter()
            .zip(&on_left)
            .zip(parts)
            .map(|((name, &left), part)| match left && !part.right {
                true => name.now.left.0[1],
                false => name.now.right.0[1],
            })
            .collect();
        let named: Vec<usize> = (0..seen.len()).filter(|&key| layout[key].is_some()).collect();
        let places = beside(
            &named,
            parts,
            &heights,
            &Room { span, ..room },
            &layout,
            Some(&Outline::around(&around)),
        );
        let keyed: Vec<_> = places.iter().map(|&(key, spot)| (asked.keys[key], spot)).collect();
        glide(&mut self.shown, &mut self.behind, &mut self.since, &keyed, changed, told.now);
        for (number, name) in seen.iter().enumerate() {
            let Some(place) = found(&self.shown, asked.keys[number]) else { continue };
            let (item, on_left) = (&items[name.item], layout[number]?.left);
            let side = name.own.sides()[if on_left { name.now.left.1 } else { name.now.right.1 }];
            let end = [
                if on_left { place[0] + item.size[0] } else { place[0] },
                place[1] + item.size[1] / 2.0,
            ];
            let from = match told.boxed != 0 || self.told.places.is_empty() {
                true => side,
                false => self.told.touched(item, side, &name.own, offsets)?,
            };
            let way = [end[0] - name.now.middle[0], end[1] - name.now.middle[1]];
            let to = camera.moved(name.own.middle(), way);
            self.names.push(Named { place, from, to, item: name.item as u32 });
        }
        self.asked = Some(asked);
        Some(())
    }
}

const WIDE: [f64; 2] = [f64::INFINITY, f64::NEG_INFINITY];

fn wider(span: [f64; 2], more: [f64; 2]) -> [f64; 2] {
    [span[0].min(more[0]), span[1].max(more[1])]
}

/// An item that can be named in this picture.
struct Name {
    item: usize,
    own: Bounds,
    now: Seen,
    /// The sides and order are those of the end: on the way the parts pass each other, and the
    /// names would swap places again and again.
    then: Seen,
}

impl Told {
    /// Those of *keys* that can be named: of what has the same text only the largest is, or the
    /// one that comes first in any case.
    fn named(&self, keys: &[usize], boxes: &[Boxes], camera: &Camera) -> Vec<Name> {
        let first = |&&key: &&usize| self.items[key].first != 0;
        let others = keys.iter().filter(|key| !first(key));
        let (mut said, mut found) = (vec![NO_TEXT], Vec::new());
        for &key in keys.iter().filter(first).chain(others) {
            let text = self.items[key].text;
            if said.contains(&text) {
                continue;
            }
            said.push(text);
            let Some(own) = boxes[key].now else { continue };
            let Some(now) = camera.seen(&own) else { continue };
            let then = boxes[key].then.and_then(|then| camera.seen(&then)).unwrap_or(now);
            found.push(Name { item: key, own, now, then });
        }
        found
    }
}

/// Whether names came or went, or have another side or order.
fn differs(before: &[(Key, Place)], now: &[(Key, Place)]) -> bool {
    let order = |layout: &[(Key, Place)]| {
        let mut found: Vec<_> =
            layout.iter().map(|&(key, place)| (place.rank, key, place.left)).collect();
        found.sort_unstable();
        found.into_iter().map(|(_, key, left)| (key, left)).collect::<Vec<_>>()
    };
    order(before) != order(now)
}

/// *shown* becomes *places*, on the way there from the last picture's when the names have
/// *changed* their sides or order; a jump would look like a flicker.
fn glide(
    shown: &mut Vec<(Key, Spot)>,
    behind: &mut Vec<(Key, Spot)>,
    since: &mut f64,
    places: &[(Key, Spot)],
    changed: bool,
    now: f64,
) {
    if changed {
        *behind = places
            .iter()
            .filter_map(|&(key, [left, top])| {
                let was = found(shown, key)?;
                Some((key, [was[0] - left, was[1] - top]))
            })
            .collect();
        *since = now;
    }
    let share = ((now - *since) / GLIDE).min(1.0);
    if share >= 1.0 {
        behind.clear();
    }
    let rest = 1.0 - share * share * (3.0 - 2.0 * share);
    *shown = places
        .iter()
        .map(|&(key, [left, top])| {
            let [x, y] = found(behind, key).unwrap_or([0.0; 2]);
            (key, [(left + x * rest).round_ties_even(), (top + y * rest).round_ties_even()])
        })
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_glides_to_its_new_place() {
        let (key, mut shown, mut behind, mut since) = ((0, -1), Vec::new(), Vec::new(), 0.0);
        let mut at = |top: f64, changed, now| {
            glide(&mut shown, &mut behind, &mut since, &[(key, [5.0, top])], changed, now);
            shown[0].1[1]
        };
        assert_eq!(at(100.0, true, 1.0), 100.0);
        assert_eq!(at(200.0, true, 2.0), 100.0);
        assert_eq!(at(200.0, false, 2.0 + GLIDE / 2.0), 150.0);
        assert_eq!(at(200.0, false, 2.0 + GLIDE), 200.0);
    }

    #[test]
    fn the_order_counts_and_not_the_numbers() {
        let at = |unit, rank| ((0, unit), Place { left: true, rank });
        assert!(!differs(&[at(1, 0), at(2, 1)], &[at(2, 7), at(1, 3)]));
        assert!(differs(&[at(1, 0), at(2, 1)], &[at(1, 1), at(2, 0)]));
        assert!(differs(&[at(1, 0)], &[]));
    }
}
