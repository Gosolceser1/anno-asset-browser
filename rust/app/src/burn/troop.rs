//! Anno 117's archer with burning arrows, out of the game's own files. The archer of the Roman
//! towers shoots at ships with them: its asset's AttackBehaviorTorch names the projectile, whose
//! asset has the speed, the angle and the model. The archer's file says when the arrow leaves the
//! bow. The twin of app/archers_117.py and app/troop_117.py.
use std::path::Path;

use anno_effects::shape::{Way, length, minus};
use anno_files::emitter::fires;
use anno_files::game::{Game, Which};
use anno_files::muzzles::Leaves;
use anno_files::out_of_step::OutOfStep;
use anno_render::matrix::Matrix;

use crate::artillery::{
    ASSETS_117, Assets, EARTH_117, STEP, Shell, leaves, middle, missing, placed, text, vanishes,
};
use crate::figure::{Figure, Reads};
use crate::named::Names;
use crate::shipped::Shipped;

// Which one comes is the viewer's choice.
const ARCHER: &str =
    "data/base/graphics/roman/units/army/archer_stationary_01/archer_stationary_01.cfg";
/// The names in the game's tables: while it waits and while it shoots.
const NAMES: [&str; 2] = ["Ranged Idle", "Ranged Attack"];
/// The folder of what lies on the bow.
const ARROW: &str = "/arrow/";
/// The flame of a burning arrow and its trail.
const BURNS: &str =
    "data/base/graphics/library/effects/projectiles/projectile_arrow_burning_01.cfg";

/// What the volley has to know of it.
#[derive(Clone, Copy, Debug)]
pub struct Drill {
    /// How long the archer's shooting takes, and the second of it at which the arrow leaves.
    pub shoots: f64,
    pub leaves: f64,
    /// Where the arrow is then, and the angle at which it points.
    pub bow: Way,
    pub turned: f64,
    /// The archer's height.
    pub tall: f64,
    /// Of the arrow, over the ground, and the angle in degrees at which it leaves.
    pub speed: f64,
    pub angle: f64,
    /// Half its length, and which end is its tip: 1 or -1 on x.
    pub half: f64,
    pub tip: f64,
}

pub struct Troop {
    pub waits: Figure,
    pub shoots: Figure,
    pub arrow: Figure,
    pub drill: Drill,
    /// What burns on the arrow, and where its file has it.
    pub burns: Vec<(Shipped, Matrix)>,
    /// Those that go round and round do not begin together.
    pub steps: OutOfStep,
    /// The file of the earth on which they stand.
    pub earth: Option<Vec<u8>>,
}

impl Troop {
    /// That of the game in *folder*; None: it is Anno 1800, which has no archers.
    pub fn read(folder: &Path) -> Result<Option<Self>, String> {
        let game = Game::shared(folder)?;
        if game.which != Which::Anno117 {
            return Ok(None);
        }
        let assets = Assets::read(&game, ASSETS_117, "<AttackBehaviorTorch")?;
        let shot = assets.tagged(ARCHER).find_map(|own| {
            let guid = text(own.find("attackbehaviortorch")?, "projectileguid");
            (!guid.is_empty()).then_some(guid)
        });
        let shot = shot.and_then(|guid| assets.projectile(&guid));
        let shot = shot.ok_or_else(|| missing("the archer's burning projectile"))?;
        let speed = shot.speed.ok_or_else(|| missing("the speed of the arrow"))?;
        drop(assets);

        let mut reads = Reads::new(&game)?;
        let own = reads.root(&game.loaded_cfg(ARCHER))?;
        let (root, sequences) = &*own;
        let names = Names::of_117(&game)?;
        let [Some(waits), Some(shoots)] = NAMES.map(|name| names.first(sequences, name)) else {
            return Err(missing("the archer's sequences"));
        };
        let leaves = leaves(root, sequences, shoots, ARROW)
            .ok_or_else(|| missing("when the arrow leaves the bow"))?;
        let lasts = sequences.all.iter().find(|own| own.id == shoots);
        let lasts = lasts.map_or(0.0, |own| own.length / own.speed);
        let waits = Figure::read(&mut reads, ARCHER, &[], Some(waits))?;
        let shooting = shoots;
        let shoots = Figure::read(&mut reads, ARCHER, &[], Some(shoots))?;
        let held = vanishes(&placed(&shoots, leaves - STEP), &placed(&shoots, leaves + STEP));
        let bow = middle(&held).ok_or_else(|| missing("the arrow in the archer's hand"))?;
        let [x, _, z] = points(&held, bow);
        // Where and when it leaves say the files; the arrow in the hand only how it lies there.
        let shot_from = Leaves::read(&game, ARCHER, shooting)?;
        crate::window::say(&format!(
            "an archer: the arrow is gone from the hand at {leaves:.3} s, last at {bow:.3?}; the \
             game's leaves at {:.3} s from {:.3?}",
            shot_from.seconds, shot_from.place
        ));
        let arrow = Shell::read(&mut reads, &shot.model, false)?;
        let tall = placed(&waits, 0.0).iter().map(|own| own[1]).fold(0.0, f64::max);
        let drill = Drill {
            shoots: lasts,
            leaves: shot_from.seconds,
            bow: shot_from.place,
            turned: (-z).atan2(x),
            tall,
            speed,
            angle: shot.angle,
            half: 0.5 * arrow.long,
            tip: arrow.tip,
        };
        let mut burns = Vec::new();
        for own in fires(BURNS, None, &game) {
            let matrix = own.emitter.place.matrix();
            burns.push((Shipped::of(own.emitter, &game)?.0, matrix));
        }
        if burns.is_empty() {
            crate::window::say(&format!("the archers' arrows do not burn: {}", missing(BURNS)));
        }
        let earth = game.bytes(EARTH_117).map_err(|why| {
            crate::window::say(&format!("no earth under the archers: {why}"));
        });
        for figure in [&waits, &shoots, &arrow.figure] {
            figure.left_out.iter().for_each(|why| crate::window::say(&format!("an archer: {why}")));
        }
        let (steps, earth) = (OutOfStep::read(&game)?, earth.ok());
        Ok(Some(Self { waits, shoots, arrow: arrow.figure, drill, burns, steps, earth }))
    }
}

/// The way in which an arrow points whose corners are *held* around *bow*: its ends are farthest
/// apart, and the tip is the end away from the archer.
fn points(held: &[Way], bow: Way) -> Way {
    let farthest = |from: Way| {
        let far = |own: &&Way| length(minus(**own, from));
        held.iter().max_by(|a, b| far(a).total_cmp(&far(b))).copied().unwrap_or(from)
    };
    let one = farthest(bow);
    let way = minus(one, farthest(one));
    if way[0] * bow[0] + way[2] * bow[2] < 0.0 { way.map(|own| -own) } else { way }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arrow_points_away_from_the_archer() {
        let held = [[0.2, 1.0, 0.0], [1.0, 1.0, 0.1], [0.6, 1.1, 0.0]];
        let way = points(&held, [0.6, 1.0, 0.0]);
        assert!(way[0] > 0.7 && way[2] > 0.0, "{way:?}");
    }
}
