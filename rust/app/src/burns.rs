//! The parts of a model of Anno 1800 into which damage burns holes, and which of them are open: the more hit points are
//! gone, the more (`anno_files::burnt_1800`, `anno_render::burnt`). A show counts as damage (`Show::wear`).
//!
//! OURS: which hole of an object is the first. The game takes the place of the object in memory.
use std::collections::HashMap;

use anno_files::burnt_1800::{Burnt, Damaged, Opening};
use anno_files::game::{Game, Which};
use anno_files::hurt::Hurt;
use anno_files::parts::Part;
use anno_render::burnt;
use anno_render::matrix::back;
use anno_render::renderer::Renderer;

use crate::dice::Dice;
use crate::model::UNMOVED;

/// Of a model while it is made.
#[derive(Default)]
pub struct Burns {
    /// None: not asked yet; inside: there are none, or something was NOT FOUND.
    rules: Option<Option<Burnt>>,
    files: HashMap<String, Option<Damaged>>,
    parts: Vec<burnt::Part>,
    /// How many holes the file of each part has, and which is its first.
    first: Vec<(usize, u32)>,
}

impl Burns {
    /// The number of that *part*, from 1. None: nothing burns holes into it. *side*: -1 where the scene is mirrored;
    /// None: it moves on joints.
    pub fn adds(&mut self, game: &Game, part: &Part, side: Option<f64>) -> Option<u32> {
        if game.which != Which::Anno1800 || crate::stays("unburnt") {
            return None;
        }
        let told = |why| {
            crate::journal::tells(&format!("NOT FOUND, damage burns no holes: {why}"));
            None
        };
        let rules = self.rules.get_or_insert_with(|| Burnt::read(game).unwrap_or_else(told));
        let rules = rules.as_ref()?;
        let file = self.files.entry(part.cfg.clone());
        let holes =
            file.or_insert_with(|| rules.of(game, &part.cfg)).as_ref()?.holes(part.entry)?;
        let own = if side.is_some() { back(&part.place.matrix())? } else { UNMOVED };
        let side = side.unwrap_or(1.0);
        // Mirrored things stand at the other side of x.
        let row = |row: usize| {
            [own[row] * side, own[4 + row], own[8 + row], own[12 + row]].map(|own| own as f32)
        };
        let start =
            Dice::of(&format!("{} {}", part.object, part.cfg)).roll() % rules.opening.starts;
        self.first.push((holes.spheres.len(), start));
        self.parts.push(burnt::Part { into_mesh: [row(0), row(1), row(2)], holes });
        Some(self.parts.len() as u32)
    }

    /// When all parts are in. None: it has no holes, or the shader or the byte of damage was NOT FOUND.
    pub fn done(self, game: &Game) -> Option<Burning> {
        let pictures = self.rules.flatten().filter(|_| !self.parts.is_empty())?;
        let own = burnt::text(game).and_then(|text| Ok((text, Hurt::read(game)?)));
        let told = |why| crate::journal::tells(&format!("NOT FOUND, damage burns no holes: {why}"));
        let (text, hurt) = own.map_err(told).ok()?;
        let rule = Rule { opening: pictures.opening, hurt, first: self.first };
        Some(Burning { text, pictures, parts: self.parts, rule })
    }
}

/// Of a model that is made.
pub struct Burning {
    text: String,
    pictures: Burnt,
    parts: Vec<burnt::Part>,
    rule: Rule,
}

impl Burning {
    /// None: the card has none of them.
    pub fn on_card(self, card: &mut Renderer) -> Option<Rule> {
        card.has_burnt(self.text, &self.pictures, &self.parts).then_some(self.rule)
    }
}

/// Which holes are open.
pub struct Rule {
    opening: Opening,
    hurt: Hurt,
    first: Vec<(usize, u32)>,
}

impl Rule {
    /// Those of the part number *at* when that share of the hit points is gone.
    pub fn open(&self, gone: f64) -> impl Fn(usize) -> u32 {
        let damage = self.hurt.byte(gone);
        move |at| {
            let own = self.first.get(at);
            own.map_or(0, |&(count, start)| self.opening.open(count, damage, start))
        }
    }
}
