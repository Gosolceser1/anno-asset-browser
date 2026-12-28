//! The same piece in another view of an object: what was clicked stays clicked, and what is open
//! alone stays so, when another LOD or state takes the place of a view: app/same_piece.py.
//!
//! Every view numbers its pieces and small things anew, and each LOD has triangles of its own.
//! What they share is the parts that the .cfg places, and where on the object all of it is. The
//! shares below are the viewer's choice, not game rules.
use std::collections::HashMap;

use anno_crowd::cutting::room::{Ends, around, diagonal};
use anno_crowd::cutting::split::Split;
use anno_crowd::motion::alone::Place;
use anno_crowd::opening::plan::Plan;

use crate::burn::loose::nearest;
use crate::model::{Model, Placed};
use crate::naming::rows::{key_of, numbers};

pub const NOT_HERE: &str =
    "The piece you picked does not exist here. Switch back and it is picked again.";
const ALIKE: f64 = 0.15; // of the larger one's size: that far apart the corners of two boxes may be
const NEAR: f64 = 0.1; // of the clicked one's size: its surface is no further off in any LOD
const TOUCHES: f64 = 0.02; // of the same: that much further away than the nearest is still there

/// What names a material in every LOD, which numbers them differently.
type Named = (String, Option<String>);
/// How far away the nearest triangle of a piece or small thing is, and its number.
type Near = Vec<(f64, usize)>;

/// What placed each piece and small thing of a view, by its number.
pub struct Origins {
    all: Vec<Vec<Placed>>,
    named: Vec<Named>,
    /// What is near the click of the view before: with the material that was clicked, and with any.
    near: [Near; 2],
}

/// What was clicked, or is open alone, as the next view finds it.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    place: Place,
    from: Vec<Placed>,
    room: Ends,
    /// Where on the closed model it was clicked.
    pub point: Option<[f64; 3]>,
    material: Option<Named>,
}

impl Origins {
    /// *clicked*: in the view before this one.
    pub fn of(model: &Model, split: &Split, clicked: Option<&Mark>) -> Self {
        let mut found = vec![Vec::new(); split.boxes.len() + split.things.len()];
        let mut adds = |number: usize, placement: u32| {
            if let (Some(own), Some(placed)) = (found.get_mut(number), model.placed(placement)) {
                if !own.contains(placed) {
                    own.push(placed.clone());
                }
            }
        };
        for spot in &split.spots {
            if let Some(placement) = spot.placement {
                adds(spot.piece, placement);
            }
        }
        for (thing, number) in split.things.iter().zip(split.boxes.len()..) {
            let Some(first) = thing.triangles.first() else { continue };
            let run = model.runs.iter().find(|own| own.triangles.contains(first));
            if let Some(run) = run {
                adds(number, run.placement);
            }
        }
        // What lies between two cuts comes from where its wall does.
        for (whole, stories) in &split.stories {
            let own = found[*whole].clone();
            for &piece in &stories.pieces {
                if found[piece].is_empty() {
                    found[piece].clone_from(&own);
                }
            }
        }
        let named = model.looks.iter().map(|own| (own.name.clone(), own.diffuse.clone())).collect();
        let mut own = Self { all: found, named, near: Default::default() };
        if let Some((mark, point)) = clicked.and_then(|own| Some((own, own.point?))) {
            own.near = own.near(model, split, mark, point);
        }
        own
    }

    fn near(&self, model: &Model, split: &Split, mark: &Mark, point: [f64; 3]) -> [Near; 2] {
        let is_from = |placement| match model.placed(placement) {
            Some(own) => mark.from.contains(own),
            None => mark.from.is_empty(),
        };
        let whole = [0..model.first_like.len() as u32 / 3];
        let runs: Vec<_> = if model.runs.is_empty() {
            whole.into_iter().filter(|_| mark.from.is_empty()).collect()
        } else {
            let own = model.runs.iter().filter(|own| is_from(own.placement));
            own.map(|own| own.triangles.clone()).collect()
        };
        let more = TOUCHES * diagonal(&mark.room);
        // Of each material first; most of a model is too far away to be measured.
        let mut found = [HashMap::new(), HashMap::new()];
        let mut most = [f64::INFINITY; 2];
        for block in &model.blocks {
            let is_named = self.named.get(block.material) == mark.material.as_ref();
            for run in &runs {
                let from = run.start.max(block.corners.start / 3);
                for triangle in from..run.end.min(block.corners.end / 3) {
                    let first = triangle as usize * 3;
                    let [a, b, c] = [0, 1, 2].map(|at| place(model, model.first_like[first + at]));
                    let ends: Ends = std::array::from_fn(|at| match at {
                        0..3 => a[at].min(b[at]).min(c[at]),
                        _ => a[at - 3].max(b[at - 3]).max(c[at - 3]),
                    });
                    let least = away(&ends, point);
                    if least > most[1] + more && !(is_named && least <= most[0] + more) {
                        continue;
                    }
                    let far = nearest(point, [a, b, c]).0;
                    let number = split.numbers[triangle as usize] as usize;
                    for which in usize::from(!is_named)..2 {
                        most[which] = most[which].min(far);
                        let own: &mut f64 = found[which].entry(number).or_insert(far);
                        *own = own.min(far);
                    }
                }
            }
        }
        let mut most = most.into_iter();
        found.map(|own| {
            let most = most.next().unwrap_or_default() + more;
            let mut own: Near =
                own.into_iter().filter(|own| own.1 <= most).map(|own| (own.1, own.0)).collect();
            own.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            own
        })
    }

    /// `find` for a click on a surface: what is where that was. Of what touches there, as a lamp
    /// and its wall or two floors, it is the one that is most like what was clicked.
    fn surface(&self, split: &Split, plan: &Plan, mark: &Mark) -> Option<(Place, usize)> {
        let height = mark.point?[1];
        let story = |number: usize| match split.stories.get(&number) {
            Some(own) => own.pieces.get(own.cuts.partition_point(|&cut| cut <= height)).copied(),
            None => Some(number),
        };
        self.near.iter().find_map(|near| {
            let found = near.iter().filter_map(|&(far, number)| {
                let number = story(number)?;
                let place = key_of(split, plan, number)?;
                let is_one = mark.place.piece.is_some() || number >= split.boxes.len();
                let room = if is_one {
                    room_of_number(split, number)?
                } else {
                    room_of(split, plan, Place { piece: None, ..place })?
                };
                Some((apart(&mark.room, &room), far, place, number))
            });
            let best = found.min_by(|a, b| a.0.total_cmp(&b.0))?;
            let is_there =
                best.1 <= NEAR * diagonal(&mark.room) || plan.group.units[best.2.part].len() == 1;
            is_there.then_some((best.2, best.3))
        })
    }

    /// The small thing where one was clicked that is in other pieces here: a scaffold may be one
    /// thing in a LOD and four in the next. Not the wall it was on, if it is gone.
    fn thing_there(&self, split: &Split, plan: &Plan, mark: &Mark) -> Option<(Place, usize)> {
        mark.point?;
        let reach = NEAR * diagonal(&mark.room);
        let is_thing = |own: &&(f64, usize)| own.0 <= reach && own.1 >= split.boxes.len();
        let number = self.near[0].iter().find(is_thing)?.1;
        Some((key_of(split, plan, number)?, number))
    }

    fn share(&self, number: usize, from: &[Placed]) -> bool {
        let own = &self.all[number];
        // Nothing placed the only part of a single mesh.
        (own.is_empty() && from.is_empty()) || own.iter().any(|own| from.contains(own))
    }

    /// The Mark of that *place*, and of a click there at that *point* on the *material*.
    pub fn mark(
        &self,
        split: &Split,
        plan: &Plan,
        place: Place,
        point: Option<[f64; 3]>,
        material: Option<usize>,
    ) -> Option<Mark> {
        let mut from: Vec<Placed> = Vec::new();
        for own in numbers(plan, place).into_iter().flat_map(|own| self.all.get(own)).flatten() {
            if !from.contains(own) {
                from.push(own.clone());
            }
        }
        let material = material.and_then(|own| self.named.get(own).cloned());
        Some(Mark { place, from, room: room_of(split, plan, place)?, point, material })
    }

    /// Where the *mark* of another view is in this one, and the number of a piece or small thing
    /// there.
    pub fn find(&self, split: &Split, plan: &Plan, mark: &Mark) -> Option<(Place, usize)> {
        if mark.point.is_some() && mark.place.thing.is_none() {
            return self.surface(split, plan, mark);
        }
        let there = (0..self.all.len()).filter(|&own| self.share(own, &mark.from));
        let is_one = mark.place.piece.is_some() || mark.place.thing.is_some();
        let mut best: Option<(f64, Place, usize)> = None;
        for number in there {
            let Some(mut place) = key_of(split, plan, number) else { continue };
            if !is_one {
                if number >= split.boxes.len() {
                    continue;
                }
                let is_whole = mark.place.unit.is_none() || plan.group.units[place.part].len() == 1;
                place = Place { unit: place.unit.filter(|_| !is_whole), piece: None, ..place };
            }
            let Some(room) = room_of(split, plan, place) else { continue };
            if !is_one && best.is_some_and(|own| own.1 == place) {
                continue;
            }
            let far = apart(&mark.room, &room);
            let is_better = best.is_none_or(|own| far < own.0);
            if is_better && (!is_one || far <= ALIKE) {
                best = Some((far, place, number));
            }
        }
        let best = best.map(|(_, place, number)| (place, number));
        best.or_else(|| self.thing_there(split, plan, mark))
    }
}

/// Where a corner of the closed model is.
pub fn place(model: &Model, corner: u32) -> [f64; 3] {
    let own = corner as usize;
    let rest = model.rest.get(3 * own..3 * own + 3);
    let from = rest.unwrap_or_else(|| &model.numbers[own * model.each..][..3]);
    [0, 1, 2].map(|axis| f64::from(from[axis]))
}

fn room_of_number(split: &Split, number: usize) -> Option<Ends> {
    match number.checked_sub(split.boxes.len()) {
        Some(thing) => split.things.get(thing).map(|own| own.room),
        None => split.boxes.get(number).copied(),
    }
}

/// The box of it in the closed model.
fn room_of(split: &Split, plan: &Plan, place: Place) -> Option<Ends> {
    let all: Vec<Ends> =
        numbers(plan, place).into_iter().filter_map(|own| room_of_number(split, own)).collect();
    around(&all)
}

/// How far the *point* is outside of that box.
fn away(own: &Ends, point: [f64; 3]) -> f64 {
    let out = |axis: usize| (own[axis] - point[axis]).max(point[axis] - own[axis + 3]).max(0.0);
    (0..3).map(|axis| out(axis).powi(2)).sum::<f64>().sqrt()
}

/// How far the corners of two boxes are apart, as a share of the larger one's size. Their common
/// room would not do: a shutter that is a finger's width off shares none.
fn apart(one: &Ends, other: &Ends) -> f64 {
    let size = diagonal(one).max(diagonal(other));
    let far =
        |from: usize| (from..from + 3).map(|at| (one[at] - other[at]).powi(2)).sum::<f64>().sqrt();
    let both = far(0) + far(3);
    if size > 0.0 { both / (2.0 * size) } else { both }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_is_measured_to_the_surface() {
        assert_eq!(
            nearest([0.0, 2.0, 0.0], [[-1.0, 0.0, -1.0], [1.0, 0.0, -1.0], [0.0, 0.0, 1.0]]).0,
            2.0
        );
    }

    #[test]
    fn boxes_are_compared_by_their_corners() {
        let one = [0.0, 0.0, 0.0, 3.0, 4.0, 0.0];
        assert_eq!(apart(&one, &one), 0.0);
        assert!((apart(&one, &[1.0, 0.0, 0.0, 4.0, 4.0, 0.0]) - 0.2).abs() < 1e-12);
        assert_eq!(away(&one, [1.0, 1.0, 0.0]), 0.0);
        assert_eq!(away(&one, [6.0, 8.0, 0.0]), 5.0);
    }
}
