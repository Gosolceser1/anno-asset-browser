//! Which part of the model is chosen, and which are hidden: select_material, hide_selected,
//! isolate_selected and show_all_parts in app/mesh_viewer.py. A part is a material.
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use anno_files::scene::Stand;

use crate::camera::Camera;
use crate::framing::Framing;
use crate::model::Model;
use crate::titles::{self, Group, PICTURE, Row};

/// What the user does with parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The camera goes to the one that is chosen.
    Zoom,
    Hide,
    /// Only it is shown; the second time all are again.
    Alone,
    All,
}

/// What the window has to know of it.
#[derive(Clone, Debug, Default)]
pub struct Picked {
    /// What is chosen, in words; "": nothing.
    pub says: String,
    /// What the list of parts calls it.
    pub row: String,
    pub chosen: Option<usize>,
    pub hidden: BTreeSet<usize>,
    /// The right button was pressed at that place of the picture.
    pub asks: Option<[i32; 2]>,
}

/// What a part is called in every build of the same object, as each numbers them in its own way:
/// its object of the scene, its name, its picture, and which one of those it is.
type Name = (String, String, String, usize);

/// What the user did with the parts, for the next build.
#[derive(Default)]
pub struct Held {
    hidden: HashSet<Name>,
    chosen: Option<Name>,
}

pub struct Choice {
    parts: Arc<Vec<Group>>,
    stands: Arc<Vec<Stand>>,
    /// The places of the corners of each material.
    // Of what moves on joints: where it stood at first.
    corners: Vec<Vec<[f32; 3]>>,
    /// Where what moves comes later.
    swept: Vec<[f32; 3]>,
    pub chosen: Option<usize>,
    pub hidden: BTreeSet<usize>,
}

impl Choice {
    /// Of that *model*, before its corners are doubled.
    pub fn new(model: &Model) -> Self {
        let (places, each) =
            if model.rest.is_empty() { (&model.numbers, model.each) } else { (&model.rest, 3) };
        let mut corners = vec![Vec::new(); model.looks.len()];
        let mut last = vec![usize::MAX; places.len() / each];
        for block in &model.blocks {
            let own = block.corners.start as usize..block.corners.end as usize;
            for &corner in &model.first_like[own] {
                let corner = corner as usize;
                if std::mem::replace(&mut last[corner], block.material) != block.material {
                    let at = corner * each;
                    corners[block.material].push([places[at], places[at + 1], places[at + 2]]);
                }
            }
        }
        Self {
            parts: Arc::clone(&model.plays.parts),
            stands: Arc::clone(&model.plays.stands),
            corners,
            swept: model.swept.clone(),
            chosen: None,
            hidden: BTreeSet::new(),
        }
    }

    /// How the whole model is seen best from there.
    pub fn whole(&self, camera: &Camera) -> Option<Framing> {
        Framing::new(self.corners.iter().flatten().chain(&self.swept), [camera.yaw, camera.pitch])
    }

    /// Which object of a scene that part is on; None: this is none.
    pub fn stand(&self, part: usize) -> Option<usize> {
        let holds = |own: &&Group| own.rows.iter().any(|own| own.number == part);
        let own = self.parts.iter().find(holds)?;
        (own.object < self.stands.len()).then_some(own.object)
    }

    /// The corners of all of that object.
    pub fn corners_of(&self, stand: usize) -> impl Iterator<Item = &[f32; 3]> {
        let rows = self.parts.iter().filter(move |own| own.object == stand);
        rows.flat_map(|own| &own.rows).flat_map(|own| &self.corners[own.number])
    }

    /// The number of each part, and its name.
    fn names(&self) -> Vec<(usize, Name)> {
        let mut rows: Vec<(&str, &Row)> = Vec::new();
        for group in self.parts.iter() {
            let object = self.stands.get(group.object).map_or("", |own| own.cfg.as_str());
            rows.extend(group.rows.iter().map(|own| (object, own)));
        }
        rows.sort_by_key(|own| own.1.number);
        let mut used: HashMap<[&str; 3], usize> = HashMap::new();
        let mut found = Vec::new();
        for (object, row) in rows {
            let picture = row.facts.iter().find(|own| own.0 == PICTURE);
            let own = [object, row.name.as_str(), picture.map_or("", |own| own.1.as_str())];
            let many = used.entry(own).or_default();
            *many += 1;
            let [object, name, picture] = own.map(str::to_owned);
            found.push((row.number, (object, name, picture, *many)));
        }
        found
    }

    /// For the next build of the same object.
    pub fn held(&self) -> Held {
        let names = self.names();
        let hidden = names.iter().filter(|own| self.hidden.contains(&own.0));
        let chosen = names.iter().find(|own| Some(own.0) == self.chosen);
        Held {
            hidden: hidden.map(|own| own.1.clone()).collect(),
            chosen: chosen.map(|own| own.1.clone()),
        }
    }

    /// Go on with what was *held*; whether there was anything.
    pub fn takes_back(&mut self, held: &Held) -> bool {
        for (number, name) in self.names() {
            if held.hidden.contains(&name) {
                self.hidden.insert(number);
            } else if held.chosen.as_ref() == Some(&name) {
                self.chosen = Some(number);
            }
        }
        self.chosen.is_some() || !self.hidden.is_empty()
    }

    /// The user clicked on that material, None: beside the model. The same twice is none.
    pub fn clicks(&mut self, found: Option<usize>) {
        self.chosen = found.filter(|own| self.chosen != Some(*own));
    }

    /// These are hidden from now on; a part that is cannot be the chosen one.
    pub fn hides(&mut self, hidden: BTreeSet<usize>) {
        self.chosen = self.chosen.filter(|own| !hidden.contains(own));
        self.hidden = hidden;
    }

    /// Whether others are hidden then.
    pub fn does(&mut self, part: Part, camera: &mut Camera) -> bool {
        let before = self.hidden.clone();
        match (part, self.chosen) {
            (Part::All, _) => self.hidden.clear(),
            (Part::Zoom, Some(own)) => {
                let framing = Framing::new(self.corners[own].iter(), [camera.yaw, camera.pitch]);
                if let Some(framing) = framing {
                    framing.fills(camera);
                    camera.moves();
                }
            }
            (Part::Hide, Some(own)) => {
                self.hidden.insert(own);
                self.chosen = None;
            }
            (Part::Alone, Some(own)) => {
                let is_other = |at: &usize| *at != own && !self.corners[*at].is_empty();
                let others: BTreeSet<usize> = (0..self.corners.len()).filter(is_other).collect();
                self.hidden = if others == self.hidden { BTreeSet::new() } else { others };
            }
            (_, None) => {}
        }
        self.hidden != before
    }

    pub fn told(&self, asks: Option<[i32; 2]>) -> Picked {
        let title = self.chosen.map(|own| titles::title(&self.parts, own).unwrap_or_default());
        let says = title.as_ref().map_or(String::new(), |own| {
            let both = [&own.part, &own.file];
            let is_twice = own.part == own.file;
            let own = both.into_iter().filter(|own| !own.is_empty());
            let own: Vec<&str> =
                own.take(if is_twice { 1 } else { 2 }).map(String::as_str).collect();
            format!("Selected: {}", own.join(" · "))
        });
        let row = title.map(|own| own.row).unwrap_or_default();
        Picked { says, row, chosen: self.chosen, hidden: self.hidden.clone(), asks }
    }
}
