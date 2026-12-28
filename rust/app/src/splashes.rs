//! The water and the splinters of `anno_effects::wet`, as each game has them for a shot that hits
//! the water or wood: which files a show takes for that is the viewer's own choice.
use anno_effects::wet::{LEVEL, Of, Splash};
use anno_files::daylight::Hour;
use anno_files::game::{Game, Which};
use anno_render::gl::Gl;
use anno_render::matrix::Matrix;
use anno_render::particles::{Particles, Stands};

use crate::explosions::Kind;
use crate::flung::Flights;
use crate::shipped::placed;
use crate::smoke::Around;
use crate::window::say;

/// The water of a shot that misses (`AnimalFrightAdditionalWaterCfg` of its balancing), and what
/// its cannons do to ships.
const OF_1800: [&str; 2] = [
    "data/graphics/effects/military/explosions/water_impact_01.cfg",
    "data/graphics/effects/military/explosions/impact_wood.cfg",
];
/// `Water` and `Wood` under the `ImpactEffects` of its projectiles.
const OF_117: [&str; 2] = [
    "data/base/graphics/library/effects/water/impact_splash_radial_01.cfg",
    "data/base/graphics/library/effects/earth/impact_wood_mid_01.cfg",
];
const FADES: f64 = 0.5; // the last seconds ever fainter

pub struct Splashes {
    /// Of water, of wood. None: the game's file is not there or shows nothing.
    kinds: [Option<Kind>; 2],
}

impl Splashes {
    pub fn read(game: &Game) -> Self {
        let files = match game.which {
            Which::Anno1800 => &OF_1800,
            Which::Anno117 => &OF_117,
        };
        let tells = |why: &String| say(&format!("NOT DRAWN: {why}"));
        Self { kinds: files.map(|own| Kind::read(own, game).inspect_err(tells).ok()) }
    }

    /// Bring them to the card.
    pub fn add(&mut self, gl: &Gl, (to, flights): (&mut Particles, &mut Flights)) {
        self.kinds.iter_mut().flatten().for_each(|own| own.add(gl, (to, flights)));
    }

    /// What is larger takes longer, as with all that falls.
    fn slower(kind: &Kind, wide: f64) -> f64 {
        (wide / kind.wide).sqrt().max(1.0)
    }

    /// The seconds of the longest of each kind, *widest* as it may be.
    pub fn lasts(&self, widest: f64) -> [f64; 2] {
        let lasts = |own: &Kind| own.lasts() * Self::slower(own, widest);
        self.kinds.each_ref().map(|own| own.as_ref().map_or(0.0, lasts))
    }

    /// The *live* ones when the clock by which they began says that.
    pub fn now(&mut self, live: &[Splash], clock: f64) -> Vec<Stands> {
        let (mut found, hour) = (Vec::new(), Hour::plain(false));
        for own in live {
            let Some(kind) = &mut self.kinds[usize::from(own.of == Of::Wood)] else { continue };
            if let Some((now, left, matrix)) = Self::goes(kind, own, clock) {
                let around = Around { now, hour: &hour, wind: None, cut: None, rises: None };
                found.extend(kind.now(&around, &matrix, left));
            }
        }
        found
    }

    /// What these throw at the same moment, for the next picture of the *flights*. It falls into
    /// the water.
    pub fn throws(&self, live: &[Splash], clock: f64, flights: &mut Flights) {
        for own in live {
            let Some(kind) = &self.kinds[usize::from(own.of == Of::Wood)] else { continue };
            if let Some((seconds, left, matrix)) = Self::goes(kind, own, clock) {
                kind.throws(flights, &matrix, (seconds, left), LEVEL);
            }
        }
    }

    /// The seconds of its own time that have gone, how much of it is left and where it stands.
    fn goes(kind: &Kind, own: &Splash, clock: f64) -> Option<(f64, f64, Matrix)> {
        let slower = Self::slower(kind, own.wide);
        let (gone, lasts) = (clock - own.began, kind.lasts() * slower);
        let turn = own.place[0] + own.place[2] + own.began; // no two of them alike
        let matrix = || placed(own.place, own.wide / kind.wide, turn, 1.0);
        (gone < lasts).then(|| (gone / slower, ((lasts - gone) / FADES).min(1.0), matrix()))
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    /// Reads the installed games.
    #[test]
    #[ignore]
    fn each_game_has_its_water_and_its_splinters() {
        let steam = Path::new("C:/Program Files (x86)/Steam/steamapps/common");
        for folder in ["Anno 1800", "Anno 117 - Pax Romana"] {
            let own = Splashes::read(&Game::open(&steam.join(folder)).unwrap());
            for (kind, name) in own.kinds.iter().zip(["water", "wood"]) {
                let kind = kind.as_ref().unwrap_or_else(|| panic!("{folder}: no {name}"));
                let many = kind.throws_many();
                println!(
                    "{folder}: {name} {:.2} wide, {:.2} s, {many} pieces",
                    kind.wide,
                    kind.lasts()
                );
                assert!(kind.wide > 0.2 && kind.lasts() > 0.5);
                assert_eq!(many > 0, name == "wood" && folder.contains("117"));
            }
        }
    }
}
