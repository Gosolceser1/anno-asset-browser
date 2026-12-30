//! A building that is set down in the build mode: from the click until the scene with it is made, a
//! few pictures or some seconds later.
//!
//! What it looks like is the game's: both draw what was just placed for `ConstructionEffectDuration`
//! (0.6 s as a rule) with the look of being built, in which it gives way under its own weight and
//! comes up again, start the dust of building at its foot and play the sound of building (Anno 1800
//! 0x14106a8c0, 0x141cc4080 and 0x1408c5323; Anno 117 0x14375f470, 0x1424d2030 and 0x143151c62). A
//! plan gets the look of a plan that comes, and the same dust and sound. An object without such a
//! time has neither look nor dust. NOT there: the 45 ms for each tile that the games wait (from a
//! place whose writer is unknown); a single click is that place.
//!
//! OURS: the picture gives way a little when the building has sunk deepest, by its size. Of several
//! that are set down in the same picture (a pulled row) the hardest does it, and one is heard: the
//! same sound many times at once would only be louder.
use std::time::Instant;

use anno_files::scene::Stand;
use anno_sound::happens::{What, Whose};

use crate::heard;
use crate::planned::{Held, Hold};
use crate::site_dust::SiteDust;

use super::{Scene, in_hand};

/// So much of the time is over when it has sunk deepest: ConstructionDeform of both ghost.fx.
const DEEPEST: f64 = 0.25;
/// OURS: a building with such a diagonal, in tiles, shakes the picture as a whole building of a show
/// does; and how little the smallest one does.
const HEAVY: f64 = 20.0;
const LIGHT: f64 = 0.1;

#[expect(dead_code, reason = "called by picture/thread.rs with window's next commit")]
/// The dust that is still in the air when the scene becomes another one.
pub struct InTheAir {
    dust: Vec<SiteDust>,
    /// The second of the scene that it leaves, and when that was.
    left: f64,
    at: Instant,
}

/// How hard a building of that size hits the ground, 0 to 1.
fn hard([low, high]: [[f64; 3]; 2]) -> f64 {
    let long = (0..3).map(|axis| (high[axis] - low[axis]).powi(2)).sum::<f64>().sqrt();
    (long / HEAVY).clamp(LIGHT, 1.0)
}

impl Scene {
    /// The building in the hand is placed there, at this moment: it stays there until the next scene
    /// comes, and one goes on holding it.
    pub fn sets_down(&mut self, own: &Stand) {
        let (now, level) = (self.last.unwrap_or(0.0), self.ground);
        // One clicked before it was there: it comes now.
        self.hand_is_there();
        let Some(hand) = &mut self.held else { return };
        let is_plan = hand.held.hold == Hold::Plan;
        let stands = [own.x, level, own.z, own.turn.to_radians()];
        let is_first = !hand.downs.iter().any(|own| own.hold == Hold::Down { since: now, is_plan });
        hand.downs.push(Held { hold: Hold::Down { since: now, is_plan }, stands });
        (hand.is_new, hand.begun) = (true, in_hand::DRAWN);
        let noise = heard::Noise {
            number: 0,
            whose: Some(Whose::File(own.cfg.replace('\\', "/"))),
            what: What::Built,
            place: [own.x, level + 0.5 * (hand.ends[0][1] + hand.ends[1][1]), own.z],
            loud: 1.0,
            lasts: 0.0,
            at: Instant::now(),
        };
        if is_first {
            heard::happens(noise);
        }
        let lasts = hand.model.builds_for();
        if lasts > 0.0 {
            hand.dust.iter_mut().for_each(|dust| dust.falls(stands, now));
            self.thumps.push((now + DEEPEST * lasts, hard(hand.ends)));
        }
    }

    /// Whether a building has not yet come to rest that was set down: so long the scene in which it
    /// really stands can wait.
    #[expect(dead_code, reason = "called by picture/thread.rs with window's next commit")]
    pub fn is_setting_down(&self) -> bool {
        let now = self.last.unwrap_or(0.0);
        self.hands().any(|hand| hand.goes_down(now))
    }

    /// The dust of these goes on in the next scene.
    #[expect(dead_code, reason = "called by picture/thread.rs with window's next commit")]
    pub fn leaves_dust(&mut self) -> InTheAir {
        let left = self.last.unwrap_or(0.0);
        let hands = self.put.iter_mut().chain(self.held.iter_mut());
        let mut dust: Vec<_> = hands.filter_map(|own| own.dust.take()).collect();
        dust.append(&mut self.settling);
        dust.retain(|own| own.is_seen(left));
        InTheAir { dust, left, at: Instant::now() }
    }

    /// That of the scene before, before the first step of this one.
    #[expect(dead_code, reason = "called by picture/thread.rs with window's next commit")]
    pub fn takes_dust(&mut self, own: InTheAir) {
        let shift = -own.left - own.at.elapsed().as_secs_f64();
        let Some(to) = &mut self.particles else { return };
        for mut dust in own.dust {
            dust.goes_on(shift);
            dust.add(self.model.gl(), (to, &mut self.flights));
            self.settling.push(dust);
        }
    }

    /// The second of the last step, for a check.
    pub fn second(&self) -> f64 {
        self.last.unwrap_or(0.0)
    }

    /// How hard the hardest of those hits the ground that have sunk deepest by *now*.
    pub(super) fn thumped(&mut self, now: f64) -> Option<f64> {
        let is_due = |own: &(f64, f64)| own.0 <= now;
        let due = self.thumps.iter().filter(|own| is_due(own)).map(|own| own.1).reduce(f64::max);
        self.thumps.retain(|own| !is_due(own));
        due
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_building_hits_harder_than_a_small_one() {
        let of = |size: f64| hard([[0.0; 3], [size; 3]]);
        assert!(of(0.1) == LIGHT && of(2.0) < of(6.0) && of(100.0) == 1.0);
    }
}
