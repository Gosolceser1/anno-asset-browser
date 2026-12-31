//! What the film camera has to know of a building: whether it is open from above, and what on it
//! is worth looking at (`_look_inside` and `_film_effect` of app/exploded_shows.py).
use std::sync::Arc;

use anno_effects::barrage::level;
use anno_effects::groups::Site;
use anno_effects::inside::Room;
use anno_effects::manner::Manner;
use anno_effects::open_middle;
use anno_effects::shape::{Block, Way};
use anno_effects::subjects;

use crate::lamplight::Lamplight;
use crate::model::Model;
use crate::pieces::Pieces;

pub const NO_ROOM: &str = "This building is not open from above: there is no way in.";
const FORGETS: f64 = 180.0; // seconds after which one wants to see all of the building again

pub struct WaysIn {
    pub room: Option<Arc<Room<'static>>>,
    /// The place of what is worth seeing on it.
    pub subject: Option<Way>,
    /// The second at which it was last filmed.
    seen: Option<f64>,
}

impl WaysIn {
    pub fn of(model: &Model, pieces: &Pieces, manner: &Manner) -> Self {
        let site = Site::new(&pieces.model([0.0, 1.0]), manner);
        let mut block = site.stands;
        block.low[1] = site.scene.whole.low[1];
        let ground = level(&block, site.scene.ground);
        let (from, each) =
            if model.rest.is_empty() { (&model.numbers, model.each) } else { (&model.rest, 3) };
        let triangles = || {
            model.first_like.as_chunks::<3>().0.iter().map(|own| -> [Way; 3] {
                [0, 1, 2].map(|corner| {
                    let at = own[corner] as usize * each;
                    [0, 1, 2].map(|axis| f64::from(from[at + axis]))
                })
            })
        };
        let many = model.first_like.len() / 3;
        let room = open_middle::find(triangles(), many, &block, ground).map(Arc::new);
        let split = &pieces.split;
        let built = triangles().zip(&split.piece_of);
        let built = built.filter(|(_, piece)| !pieces.people.contains(&(**piece as usize)));
        let persons = pieces.people.iter().filter_map(|&own| pieces.blocks.get(own));
        let mut people: Vec<Way> = persons.map(Block::middle).collect();
        people.extend(split.people.iter().filter_map(|&own| {
            let [a, b, c, d, e, f] = split.things.get(own.checked_sub(split.boxes.len())?)?.room;
            Some([(a + d) / 2.0, (b + e) / 2.0, (c + f) / 2.0])
        }));
        let lamps = model.lamps.as_ref().map(Lamplight::places).unwrap_or_default();
        let built = built.map(|(own, _)| own);
        let subject = subjects::best(&pieces.reach(), built, many, &people, &lamps);
        Self { room, subject, seen: None }
    }

    /// Whether the camera first goes once around it, at the second *now*.
    pub fn goes_around(&mut self, now: f64) -> bool {
        self.seen.replace(now).is_none_or(|seen| now - seen > FORGETS)
    }
}
