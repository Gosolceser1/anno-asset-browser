//! The blueprints of the games in the Show menu: the building as its own game draws it when it is
//! planned, then built, and when it is upgraded. The looks, their colour, their lines and how long
//! each takes are the game's (`anno_files::plans`, `anno_render::planned`); which comes after
//! which, and how long a plan stands, is ours.
use std::sync::Arc;
use std::thread::JoinHandle;

use anno_effects::plan_lines::{self, lines};
use anno_effects::shots::{Shot, planned as shot_of};
use anno_files::plans::{Edges, Plan, Rules};
use anno_render::gl::{Gl, TEXTURE_2D, TEXTURE0};
use anno_render::planned::{Look, PlanLines, Planned};
use anno_render::textures::Textures;
use anno_render::usual;
use anno_sound::happens::What;

use crate::burn::points::Solid;
use crate::noises::{By, Moment, Moments};
use crate::window::say;

const BUILT: &str = "Planned, then built";
const UPGRADED: &str = "Upgraded";
pub const NAMES: [&str; 2] = [BUILT, UPGRADED];

/// Nothing is there yet, a plan stands, and what is real is looked at. Seconds.
const EMPTY: f64 = 0.8;
/// It is held where it may not stand, and then where it may: there it is as it always is.
const HELD: f64 = 4.0;
const MAY: f64 = 1.2;
const STANDS: f64 = 6.0;
const REAL: f64 = 2.5;

/// How the game shows the building that one holds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Hold {
    /// It may stand there: it is drawn as it always is (INFERRED for Anno 117: who sets bit 1 of
    /// +0x2d of its mesh was not found).
    #[default]
    Free,
    /// That state of 0x140b33f90, in Anno 117 of 0x143508d70 (`anno_files::in_hand`); 0: it may
    /// not stand there.
    State(u8),
    /// One places plans (Anno 1800: the second argument there, bit 1 of +0x29 of its mesh).
    Plan,
    /// It is no longer held: it was set down at that second, really or as a plan.
    Down { since: f64, is_plan: bool },
}

/// It, where it stands (x, y and z), and how many radians it is turned.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    pub hold: Hold,
    pub stands: [f64; 4],
}

/// What an object has for it.
#[derive(Clone)]
pub struct Own {
    pub plan: Plan,
    pub rules: Arc<Rules>,
}

impl Own {
    /// Its colour in that *state* at the second *now*. None: it has none, or it was not found.
    fn refused(&self, state: u8, now: f64) -> Option<[f32; 4]> {
        self.rules.held.as_ref()?.color(state, now, self.plan.refused)
    }
}

/// None in the list: the model as it always is. No look: nothing.
type Stage = (Option<Option<Look>>, f64);

/// *is_bare*: the game goes from the plan to what is real at once, and has no upgrade. *is_held*:
/// one knows its colour where it may not stand; *refused*: how it is drawn there.
fn stages(
    name: &str,
    [built, upgraded]: [f64; 2],
    [is_bare, is_held]: [bool; 2],
    refused: Look,
) -> Option<Vec<Stage>> {
    let look = |own: Look| Some(Some(own));
    let is_built = if is_bare { 0.0 } else { built };
    Some(match name {
        BUILT => {
            let held = [(look(refused), HELD), (None, MAY)];
            let mut all = vec![(Some(None), EMPTY)];
            all.extend(held.into_iter().filter(|_| is_held));
            all.extend([
                (look(Look::PlanComes), built),
                (look(Look::Plan), STANDS),
                (look(Look::Built), is_built),
                (None, REAL),
            ]);
            all
        }
        UPGRADED if !is_bare => {
            vec![(Some(None), EMPTY), (look(Look::Upgraded), upgraded), (None, REAL)]
        }
        _ => return None,
    })
}

/// What is heard of them at that *place*: a plan is put down and becomes real with the same sound, and Anno 1800 tells
/// that of an upgrade then too ("Built, upgraded, fallen" in docs/shared/fixes/sound.md).
fn moments(stages: &[Stage], is_117: bool, place: [f64; 3]) -> Vec<Moment> {
    let (mut found, mut at) = (Vec::new(), 0.0);
    for (number, &(look, long)) in stages.iter().enumerate() {
        let all: &[What] = match look.flatten() {
            Some(Look::PlanComes) => &[What::Built],
            Some(Look::Built) if is_117 => &[What::Built],
            Some(Look::Built) => &[What::Built, What::Upgraded],
            Some(Look::Upgraded) => &[What::Upgraded],
            _ => &[],
        };
        let own = |&what: &What| Moment::new(number, at, By::House, what, place);
        found.extend(all.iter().map(own));
        at += long;
    }
    found
}

/// Which stage it is, and how much of it is over, 0 to 1. None: all are over.
fn at(stages: &[Stage], seconds: f64) -> Option<(Option<Option<Look>>, f64)> {
    let mut left = seconds.max(0.0);
    for &(look, long) in stages {
        if left < long {
            return Some((look, left / long));
        }
        left -= long;
    }
    None
}

/// Those of an object, and the one that plays.
pub struct Plans {
    own: Option<Own>,
    /// cNoiseTex2 on the card; it lies in the place of that of the wind, which is the same.
    noise: Option<u32>,
    lines: PlanLines,
    finds: Option<JoinHandle<Vec<[[f32; 3]; 2]>>>,
    plays: Option<(Vec<Stage>, f64)>,
    /// The building is not built: one holds it.
    held: Option<Held>,
    moments: Moments,
    now: Option<Planned>,
    /// How high it is, and half of its longest side.
    size: [f64; 2],
    is_117: bool,
    /// Anno 117 alone: a material of it is a ground of several layers (SPLAT_MAP_ENABLED), and
    /// then it is neither built nor upgraded with an effect (0x1424c13b0, 0x1424bb891).
    is_bare: bool,
}

impl Plans {
    pub fn new(own: Option<Own>, is_117: bool, has_layers: bool) -> Self {
        Self {
            own,
            noise: None,
            lines: PlanLines::default(),
            finds: None,
            plays: None,
            held: None,
            moments: Moments::default(),
            now: None,
            size: [1.0; 2],
            is_117,
            is_bare: is_117 && has_layers,
        }
    }

    /// Begin the one with that *name*; how long it takes. None: there is none. *without*: which
    /// materials have no lines.
    pub fn begin(
        &mut self,
        name: &str,
        now: f64,
        [low, high]: [[f64; 3]; 2],
        solid: impl FnOnce() -> Solid,
        without: Vec<bool>,
    ) -> Option<f64> {
        let own = self.own.as_ref()?;
        let is_held = own.refused(0, 0.0).is_some();
        let stages = stages(name, own.plan.lasts, [self.is_bare, is_held], self.refused())?;
        let edges = own.rules.edges.clone();
        let half = [0, 1, 2].map(|axis| (high[axis] - low[axis]) / 2.0);
        let middle = [0, 1, 2].map(|axis| low[axis] + half[axis]);
        self.moments = Moments::new(moments(&stages, self.is_117, middle));
        self.size = [half[1], half[0].max(half[1]).max(half[2])];
        let has_lines = |own: &Stage| own.0.flatten().is_some_and(Look::has_lines);
        if stages.iter().any(has_lines) {
            self.seeks_lines(edges, solid, without);
        }
        let long = stages.iter().map(|own| own.1).sum();
        self.plays = Some((stages, now));
        Some(long)
    }

    /// Find its lines beside the drawing, once.
    fn seeks_lines(&mut self, edges: Edges, solid: impl FnOnce() -> Solid, without: Vec<bool>) {
        if self.lines.is_empty() && self.finds.is_none() {
            let solid = solid();
            self.finds = Some(std::thread::spawn(move || {
                let began = std::time::Instant::now();
                let rules =
                    plan_lines::Rules { near: edges.near, alike: edges.alike, angle: edges.angle };
                let found = solid.parts(|own| !without.get(own).copied().unwrap_or(false));
                let found: Vec<_> =
                    found.iter().flat_map(|(corners, list)| lines(corners, list, &rules)).collect();
                let took = began.elapsed().as_secs_f64();
                say(&format!("{} lines of the plan in {took:.2} s", found.len()));
                found
            }));
        }
    }

    /// One holds the building so, from the next `step` on; its corners are at home. None: its plan
    /// is not known, and then it is drawn as it always is.
    pub fn holds(
        &mut self,
        held: Held,
        [low, high]: [[f64; 3]; 2],
        solid: impl FnOnce() -> Solid,
        without: Vec<bool>,
    ) -> Option<()> {
        self.held = Some(held);
        let edges = self.own.as_ref()?.rules.edges.clone();
        let half = [0, 1, 2].map(|axis| (high[axis] - low[axis]) / 2.0);
        self.size = [half[1], half[0].max(half[1]).max(half[2])];
        let has_lines = match held.hold {
            Hold::Free => false,
            Hold::State(_) => self.refused().has_lines(),
            Hold::Plan => true,
            Hold::Down { is_plan, .. } => is_plan,
        };
        if has_lines {
            self.seeks_lines(edges, solid, without);
        }
        Some(())
    }

    /// How the game draws what one holds where it may not stand.
    fn refused(&self) -> Look {
        if self.is_117 { Look::Tinted } else { Look::Held }
    }

    /// Seconds: so long the game draws it as being built; 0: not at all.
    pub fn builds_for(&self) -> f64 {
        self.own.as_ref().map_or(0.0, |own| own.plan.lasts[0].max(0.0))
    }

    /// How what one holds looks at the second *clock*, how much of that is over, 0 to 1, and its
    /// colour. None: as it always is.
    fn of_held(&self, hold: Hold, clock: f64) -> Option<(Look, f64, [f32; 4])> {
        let own = self.own.as_ref()?;
        match hold {
            Hold::Free => None,
            Hold::State(state) => Some((self.refused(), 1.0, own.refused(state, clock)?)),
            Hold::Plan => Some((Look::Plan, 1.0, own.plan.color)),
            Hold::Down { since, is_plan } => {
                let (gone, lasts) = (clock - since, self.builds_for());
                let look = match (gone < lasts, is_plan) {
                    (true, true) => Look::PlanComes,
                    (true, false) if !self.is_bare => Look::Built,
                    (_, true) => Look::Plan,
                    (_, false) => return None,
                };
                Some((look, (gone / lasts.max(f64::MIN_POSITIVE)).clamp(0.0, 1.0), own.plan.color))
            }
        }
    }

    /// Until its lines are found, and bring them to the card.
    pub fn waits(&mut self, gl: &Gl) {
        let Some(Ok(found)) = self.finds.take().map(JoinHandle::join) else { return };
        if let Err(why) = self.lines.take(gl, &found) {
            say(&format!("no lines of the plan: {why}"));
        }
    }

    /// Go on to *now*; whether one plays, and whether the model is drawn otherwise than before.
    pub fn step(&mut self, gl: &Gl, now: f64, clock: f64) -> (bool, bool) {
        if self.finds.as_ref().is_some_and(JoinHandle::is_finished) {
            self.waits(gl);
        }
        let is_down = self.held.is_some_and(|own| matches!(own.hold, Hold::Down { .. }));
        let needs_noise = self.plays.is_some() || is_down;
        if let (true, None, Some(own)) = (needs_noise, self.noise, &self.own) {
            self.noise = Textures::new(gl, None).shipped(gl, &own.rules.noise);
            if self.noise.is_none() {
                // No other picture stands in for it, and nothing is read from an empty unit.
                say("NOT DRAWN: the blueprint: the noise of the game's is in no known form");
                (self.own, self.plays) = (None, None);
            }
        }
        if let (true, Some(noise)) = (needs_noise, self.noise)
            && let Some(unit) = usual::unit("u_wind_noise")
        {
            // SAFETY: the functions are those of the context that is current in this thread; only
            // numbers are handed over.
            unsafe {
                (gl.glActiveTexture)(TEXTURE0 + unit);
                (gl.glBindTexture)(TEXTURE_2D, noise);
                (gl.glActiveTexture)(TEXTURE0);
            }
        }
        let before = self.now.take();
        if let Some(Held { hold, stands }) = self.held {
            let ([high, longest], is_117) = (self.size, self.is_117);
            self.now = self.of_held(hold, now).map(|(look, time, color)| Planned {
                look,
                time,
                color,
                foot: stands[1],
                high,
                longest,
                clock,
                is_117,
                stands,
            });
            return (self.now.is_some(), before != self.now);
        }
        let found = self.plays.as_ref().and_then(|(stages, began)| at(stages, now - began));
        if found.is_none() {
            self.plays = None;
        }
        if let (Some((Some(look), time)), Some(own)) = (found, &self.own) {
            // Nothing is a plan that covers nothing.
            let color = match look {
                None => [0.0; 4],
                Some(Look::Held | Look::Tinted) => own.refused(0, now).unwrap_or_default(),
                Some(_) => own.plan.color,
            };
            let look = look.unwrap_or(Look::Plan);
            let [high, longest] = self.size;
            let foot = 0.0;
            let is_117 = self.is_117;
            self.now = Some(Planned {
                look,
                time,
                color,
                foot,
                high,
                longest,
                clock,
                is_117,
                stands: [0.0; 4],
            });
        }
        (self.plays.is_some(), before != self.now)
    }

    pub fn ends(&mut self) {
        (self.plays, self.now) = (None, None);
    }

    pub fn plays(&self) -> bool {
        self.plays.is_some()
    }

    pub fn now(&self) -> Option<&Planned> {
        self.now.as_ref()
    }

    /// The same where the shaders of the plans draw it, and not those of the model.
    pub fn ghost(&self) -> Option<&Planned> {
        self.now().filter(|own| own.look != Look::Tinted)
    }

    /// What the lamps of the object are coloured with now; None: none of them shines.
    ///
    /// Both games ask the state of the object before they let a LIGHT of its `.cfg` shine: Anno 1800
    /// at 0x141ca1e6e (`test edx, 0C00A0h`), Anno 117 at 0x14232f8a3 (0x800a0). A plan has bit 19,
    /// so its lamps are off. What one holds in Anno 1800 has bit 31 alone: 0x141ca22c0 and
    /// 0x141ca24b4 give each lamp `diffuse * colour / 255 * alpha / 255` of that red. What is built or
    /// upgraded is no plan and keeps them. UNKNOWN: whether Anno 117 colours the lamps of what one
    /// holds; there they shine as always.
    pub fn tint(&self) -> Option<[f64; 4]> {
        let Some(now) = &self.now else { return Some([1.0; 4]) };
        match now.look {
            Look::Plan | Look::PlanComes => None, // also where nothing is there yet
            Look::Held => {
                let [red, green, blue, alpha] = now.color.map(f64::from);
                Some([red * alpha, green * alpha, blue * alpha, 1.0])
            }
            Look::Built | Look::Upgraded | Look::Tinted => Some([1.0; 4]),
        }
    }

    pub fn keeps_depth(&self) -> bool {
        !self.is_117
    }

    /// The sounds of it, each once.
    pub fn needs(&self) -> Vec<(By, What)> {
        self.moments.needs()
    }

    /// Those that come from the second *now* on until a little later (`noises::tells`).
    pub fn sounds(&mut self, now: f64) -> Vec<(Moment, f64)> {
        let began = self.plays.as_ref().map(|own| own.1);
        self.moments.come(|more| Some(now + more - began?))
    }

    pub fn draw_lines(&mut self, gl: &Gl, settings: &anno_render::scene::Settings) {
        let lines = self.now.filter(|own| own.look.has_lines());
        if let Some((now, own)) = lines.zip(self.own.as_ref()) {
            let thick = own.rules.thick;
            let own = [thick.wide, thick.near, thick.power, thick.pull];
            self.lines.draw(gl, settings, now.look, (own, thick.tall));
        }
    }
}

/// How the film camera sees it.
pub fn shot(name: &str, seconds: f64) -> Shot {
    Shot { seconds, ..shot_of(name == UPGRADED) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plan_comes_stands_and_is_built() {
        let own = stages(BUILT, [0.5, 1.0], [false, false], Look::Held).unwrap();
        assert_eq!(at(&own, 0.0), Some((Some(None), 0.0)));
        assert_eq!(at(&own, EMPTY + 0.25), Some((Some(Some(Look::PlanComes)), 0.5)));
        assert_eq!(at(&own, EMPTY + 0.5 + STANDS + 0.25), Some((Some(Some(Look::Built)), 0.5)));
        assert_eq!(at(&own, EMPTY + 1.0 + STANDS + 0.1).unwrap().0, None);
        assert_eq!(at(&own, 100.0), None);
        assert!(
            stages("Lifted off piece by piece", [0.5, 1.0], [false, false], Look::Held).is_none()
        );
    }

    #[test]
    fn it_is_held_first_where_the_game_says_how_that_looks() {
        let own = |is_held| stages(BUILT, [0.5, 1.0], [false, is_held], Look::Held).unwrap();
        assert_eq!(at(&own(true), EMPTY + 1.0).unwrap().0, Some(Some(Look::Held)));
        assert_eq!(at(&own(true), EMPTY + HELD + 0.1).unwrap().0, None);
        // Without it nothing is another than before, and the sounds come at the same steps.
        assert_eq!(own(false).len(), 5);
        assert_eq!(own(true)[3..], own(false)[1..]);
        assert_eq!(moments(&own(true), false, [0.0; 3]).len(), 3);
    }

    #[test]
    fn a_plan_has_no_lamps_and_what_is_held_has_red_ones() {
        let mut plans = Plans::new(None, false, false);
        assert_eq!(plans.tint(), Some([1.0; 4]));
        let mut tint = |look| {
            plans.now = Some(Planned {
                look,
                time: 0.0,
                color: [1.0, 0.25, 0.5, 0.5],
                foot: 0.0,
                high: 1.0,
                longest: 1.0,
                clock: 0.0,
                is_117: false,
                stands: [0.0; 4],
            });
            plans.tint()
        };
        assert_eq!([tint(Look::Plan), tint(Look::PlanComes)], [None, None]);
        assert_eq!(tint(Look::Held), Some([0.5, 0.125, 0.25, 1.0]));
        assert_eq!([tint(Look::Built), tint(Look::Upgraded)], [Some([1.0; 4]); 2]);
    }

    #[test]
    fn it_sounds_when_the_plan_comes_and_when_it_is_real() {
        let own = stages(BUILT, [0.5, 1.0], [false, false], Look::Held).unwrap();
        let told = |is_117| -> Vec<_> {
            let own = moments(&own, is_117, [0.0; 3]);
            own.iter().map(|own| (own.at, own.what)).collect()
        };
        let real = EMPTY + 0.5 + STANDS;
        let new = [(EMPTY, What::Built), (real, What::Built)];
        assert_eq!(told(true), new);
        assert_eq!(told(false), [new[0], new[1], (real, What::Upgraded)]);
    }

    #[test]
    fn an_object_without_an_effect_goes_on_to_the_next_stage() {
        let own = stages(BUILT, [0.0, 0.0], [false, false], Look::Held).unwrap();
        assert_eq!(at(&own, EMPTY).unwrap().0, Some(Some(Look::Plan)));
        let own = stages(BUILT, [0.5, 1.0], [true, false], Look::Held).unwrap();
        assert_eq!(at(&own, EMPTY + 0.5 + STANDS + 0.1).unwrap().0, None);
        assert!(stages(UPGRADED, [0.5, 1.0], [true, false], Look::Held).is_none());
    }
}
