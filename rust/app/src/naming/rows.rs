//! The rows of the parts tree: parts, their floors or pieces, and the small things on those
//! (app/part_rows.py). The window shows them (desk/tree.rs).
use std::cmp::Reverse;
use std::collections::HashMap;

use anno_crowd::cutting::split::Split;
use anno_crowd::cutting::things::Thing;
use anno_crowd::motion::alone::Place;
use anno_crowd::opening::plan::Plan;

use super::called::Called;

const NO_NAME: &str = "no name in the files";

/// One row; those in it come right after it.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub key: Place,
    pub text: String,
    pub triangles: usize,
    /// In how many others it is, and which one is the nearest of them.
    pub deep: usize,
    pub within: Option<usize>,
    /// Whether there are rows in it.
    pub opens: bool,
}

pub struct Rows<'a> {
    pub called: &'a Called,
    pub split: &'a Split,
    pub plan: &'a Plan,
    /// The material that most of a small thing is of.
    pub material_of: &'a dyn Fn(usize) -> Option<usize>,
}

/// The key of *number*, a piece or a small thing.
pub fn key_of(split: &Split, plan: &Plan, number: usize) -> Option<Place> {
    let thing = number.checked_sub(split.boxes.len());
    let piece = thing.map_or(Some(number), |own| Some(split.things.get(own)?.piece))?;
    let (part, unit) = plan.place_of(split, number)?;
    let units = &plan.group.units[part];
    Some(Place {
        part,
        unit: (units.len() > 1).then_some(unit),
        piece: (units[unit].len() > 1).then_some(piece),
        thing: thing.map(|_| number),
    })
}

/// Whether *own* is *other* or in it.
pub fn is_in(own: Place, other: Place) -> bool {
    let fits = |own: Option<usize>, other: Option<usize>| other.is_none() || own == other;
    own.part == other.part
        && fits(own.unit, other.unit)
        && fits(own.piece, other.piece)
        && fits(own.thing, other.thing)
}

/// The triangles of a small *thing*, also when it is one of an audience like another one.
pub fn triangles<'a>(split: &'a Split, thing: &'a Thing) -> &'a [u32] {
    let like = thing.like.and_then(|own| own.checked_sub(split.boxes.len()));
    like.and_then(|own| split.things.get(own)).map_or(&thing.triangles, |own| &own.triangles)
}

/// All pieces of *key*, or its small thing alone.
pub fn numbers(plan: &Plan, key: Place) -> Vec<usize> {
    match (key.thing, key.piece) {
        (Some(own), _) | (None, Some(own)) => vec![own],
        _ => plan.pieces_of((key.part, key.unit)),
    }
}

impl Rows<'_> {
    /// All rows, the parts first the largest, and last the ground they stand on.
    pub fn all(&self) -> Vec<Row> {
        let mut on: HashMap<usize, Vec<usize>> = HashMap::new();
        for (at, thing) in self.split.things.iter().enumerate() {
            on.entry(thing.piece).or_default().push(self.split.boxes.len() + at);
        }
        let part = |part| self.row(Place { part, unit: None, piece: None, thing: None });
        let mut parts: Vec<Row> = (0..self.plan.group.units.len()).map(part).collect();
        parts.sort_by_key(|own| {
            let is_land = self.called.land_of(self.split, self.plan, own.key.part).is_some();
            (is_land, Reverse(own.triangles))
        });
        let mut found = Vec::new();
        self.lists(numbered(parts), (0, None), &on, &mut found);
        found
    }

    fn lists(
        &self,
        rows: Vec<Row>,
        (deep, within): (usize, Option<usize>),
        on: &HashMap<usize, Vec<usize>>,
        found: &mut Vec<Row>,
    ) {
        for row in rows {
            let (key, at) = (row.key, found.len());
            found.push(Row { deep, within, ..row });
            let inside = self.inside(key, on);
            found[at].opens = !inside.is_empty();
            self.lists(inside, (deep + 1, Some(at)), on, found);
        }
    }

    fn inside(&self, key: Place, on: &HashMap<usize, Vec<usize>>) -> Vec<Row> {
        if key.thing.is_some() {
            return Vec::new();
        }
        let units = &self.plan.group.units[key.part];
        if key.unit.is_none() && key.piece.is_none() && units.len() > 1 {
            let one = |unit| self.row(Place { unit: Some(unit), ..key });
            let mut rows: Vec<Row> = (0..units.len()).map(one).collect();
            if self.plan.is_by_floor() {
                rows.reverse(); // floors are counted from the ground up
            }
            return numbered(rows);
        }
        let pieces = &units[key.unit.unwrap_or(0)];
        let mut rows: Vec<Row> = if key.piece.is_none() && pieces.len() > 1 {
            pieces.iter().map(|&own| self.row(Place { piece: Some(own), ..key })).collect()
        } else {
            let host = key.piece.or(pieces.first().copied());
            let things = host.and_then(|own| on.get(&own)).into_iter().flatten();
            things.map(|&own| self.row(Place { thing: Some(own), ..key })).collect()
        };
        rows.sort_by_key(|own| Reverse(own.triangles));
        numbered(rows)
    }

    fn row(&self, key: Place) -> Row {
        let (text, triangles) = if let Some(thing) = key.thing {
            let part = self.plan.pieces_of((key.part, None));
            let title = (self.material_of)(thing)
                .map(|own| self.called.title_on(own, &part, thing, self.split));
            let own = thing.checked_sub(self.split.boxes.len());
            let own = own.and_then(|own| self.split.things.get(own));
            (title.unwrap_or_default(), own.map_or(0, |own| triangles(self.split, own).len()))
        } else {
            let pieces = numbers(self.plan, key);
            let text = match key.piece {
                None => self.called.title(self.split, self.plan, (key.part, key.unit)),
                Some(piece) => {
                    let floor = &self.plan.group.units[key.part][key.unit.unwrap_or(0)];
                    self.called.title_of_piece(piece, floor)
                }
            };
            (text, pieces.iter().map(|&own| self.called.surface.triangles[own]).sum())
        };
        let text = if text.is_empty() { NO_NAME.into() } else { text };
        Row { key, text, triangles, deep: 0, within: None, opens: false }
    }
}

/// With a number behind each name that several of them have.
fn numbered(mut rows: Vec<Row>) -> Vec<Row> {
    let mut often: HashMap<String, usize> = HashMap::new();
    rows.iter().for_each(|own| *often.entry(own.text.clone()).or_default() += 1);
    let mut seen: HashMap<String, usize> = HashMap::new();
    for own in rows.iter_mut().filter(|own| often[&own.text] > 1) {
        let number = seen.entry(own.text.clone()).or_default();
        *number += 1;
        own.text += &format!(" · {number}");
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART: Place = Place { part: 1, unit: None, piece: None, thing: None };

    #[test]
    fn a_floor_is_in_its_part_and_not_the_other_way() {
        let floor = Place { unit: Some(2), ..PART };
        assert!(is_in(floor, PART) && is_in(PART, PART) && !is_in(PART, floor));
        assert!(!is_in(Place { part: 0, ..floor }, PART));
    }

    #[test]
    fn equal_names_get_numbers() {
        let row = |text: &str| Row {
            key: PART,
            text: text.into(),
            triangles: 1,
            deep: 0,
            within: None,
            opens: false,
        };
        let own = numbered(vec![row("wall"), row("roof"), row("wall")]);
        let own: Vec<&str> = own.iter().map(|own| own.text.as_str()).collect();
        assert_eq!(own, ["wall · 1", "roof", "wall · 2"]);
    }
}
