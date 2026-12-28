//! The soft darkening around an object and the light that its walls throw back, read for the card (`probes`).
use std::collections::HashMap;

use anno_files::game::{Game, Which};
use anno_files::material::{Alpha, Material};
use anno_files::probes::{ProbeRules, Standing, defines, volume};
use anno_render::probes::Surroundings;
use anno_render::scene::Kind;

/// Of a model, and what each of its materials takes of it.
#[derive(Clone, Debug, Default)]
pub struct Surround {
    pub around: Surroundings,
    pub uses: Vec<i32>,
}

impl Surround {
    /// *standing*: what the model is made of. *ground*: its height.
    /// None: a number was NOT FOUND, which is told.
    pub fn read(
        game: &Game,
        standing: &[Standing],
        looks: &[Material],
        ground: f64,
    ) -> Option<Self> {
        let tells = |why: &str| {
            crate::journal::tells(&format!("NOT FOUND, no soft darkening around it: {why}"));
        };
        let rules = ProbeRules::read(game).map_err(|why| tells(&why)).ok()?;
        let (sum, wrong) = volume(game, standing, &rules);
        for own in &wrong {
            crate::journal::tells(&format!("NOT READ: the probe grid {own}"));
        }
        let mut known = HashMap::new();
        let uses = looks.iter().map(|own| {
            let read = || defines(game, &own.effect);
            let set = known.entry(own.effect.as_str()).or_insert_with(read);
            set.as_ref().map_or(0, |set| rules.takes(set, is_bare(own, game.which)))
        });
        let uses = uses.collect();
        let (texels, layers) = sum.picture(rules.bounce > 0.0);
        let [wide, deep] = sum.size;
        let look = rules.look;
        let small = |own: f64| own as f32;
        let around = Surroundings {
            texels,
            size: [wide as i32, deep as i32, layers as i32],
            place: [
                sum.origin[0] as f32,
                sum.origin[1] as f32,
                1.0 / wide as f32,
                1.0 / deep as f32,
            ],
            fade: rules.fade.map(small),
            ranges: rules.ranges.map(small),
            dark: [rules.strength, rules.maximum, look.boost, look.offset].map(small),
            bounce: [rules.bounce, look.radius, sum.layers as f64, ground - look.lift].map(small),
            random: [look.random[0], look.random[1], look.samples].map(small),
            middle: [0.0; 3], // until all corners are there
        };
        Some(Self { around, uses })
    }
}

/// Water, glass, and what is seen through and is no decal; only Anno 117 asks.
fn is_bare(own: &Material, which: Which) -> bool {
    let kind = anno_render::looks::kind_of(own);
    which == Which::Anno117
        && (matches!(kind, Kind::Water | Kind::Glass)
            || own.alpha == Alpha::Blend && kind != Kind::Decal)
}
