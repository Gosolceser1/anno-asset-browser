//! What a show and the wind do to all else: cloth, dust, the shake.

use std::time::Instant;

use anno_effects::air::Air;
use anno_effects::film_camera::Plays;
use anno_render::particles::Stands;
use anno_sound::happens::What;

use crate::cloth::Blasts;
use crate::dusty::{Raises, Seen};
use crate::heard;
use crate::limit::Without;
use crate::settles::Settles;
use crate::show::Show;
use crate::swaying::{Blower, Gale};

use super::Scene;

const LONGEST_FELT: f64 = 0.05; // seconds: a slow picture does not make the bump jump

/// What goes on for a while is heard, as loud as that: told with every picture.
pub(super) fn goes_on(what: What, place: [f64; 3], loud: f64) {
    heard::is_beside(heard::Beside { whose: None, what, place, loud, when: Instant::now() });
}

impl Scene {
    /// The cloth in the wind and in the air that the show pushes away.
    pub(super) fn flutters(&mut self, now: f64) {
        let gale = |own: &Show| {
            let view = self.camera.matrices().1;
            let long = view[2].hypot(view[10]).max(f64::MIN_POSITIVE);
            let toward = [view[2] / long, view[10] / long];
            Gale::of(Blower::of(own.name)?, own.gone(now), own.calm(), toward, self.side)
        };
        self.model.gale = self.show.as_ref().and_then(gale);
        if let Some(own) = &self.model.gale {
            let (place, loud) = (self.pieces.whole().middle(), own.share);
            let is_hole =
                self.show.as_ref().and_then(|own| Blower::of(own.name)) == Some(Blower::Hole);
            goes_on(if is_hole { What::Pulls } else { What::Blows }, place, loud);
        }
        self.model.wear = self.show.as_ref().map_or(0.0, |own| own.wear(own.gone(now)));
        let blasts = self.show.as_ref().map(|own| own.blasts(own.gone(now)));
        self.model.blasts = (blasts.unwrap_or_default(), self.block.diagonal(), self.side);
        let sways = self.show.as_ref().map(|own| own.sways(own.gone(now)));
        self.model.sways = sways.unwrap_or_default();
        let flaps = self.show.as_ref().map(|own| own.flaps(own.gone(now)));
        self.model.flaps = flaps.unwrap_or_default();
        let show = self.show.as_ref().filter(|_| self.model.has_cloth());
        let blasts = show.and_then(|show| {
            let played = show.played(show.gone(now))?;
            let all = || {
                let groups = 0..show.groups().len();
                groups.flat_map(|own| show.landings(own, 0.0, show.seconds())).collect()
            };
            let size = self.block.diagonal();
            Some(Blasts(self.air.get_or_insert_with(|| Air::of(size, all())), played))
        });
        let wind = self.day.as_mut().and_then(|own| own.wind.as_mut());
        self.model.swings(wind, blasts);
    }

    /// From now on its wind blows to *degrees* of the game and never turns. The side of its x.
    #[cfg(test)]
    pub fn blows_to(&mut self, degrees: f64) -> f64 {
        if let Some(day) = &mut self.day {
            day.wind = day.wind.take().map(|own| own.held(degrees));
        }
        self.side
    }

    /// What the plants and the shadows of the clouds are told of the wind.
    #[cfg(test)]
    pub fn told_of_wind(&self) -> Vec<String> {
        self.model.told_of_wind()
    }

    /// Which way the open game's wind blows. Without one the dust only falls.
    pub(super) fn takes_wind(&mut self) {
        let wind = self.day.as_mut().and_then(|own| own.wind.as_mut());
        let [x, z] = wind.map_or([0.0; 2], |own| own.at(self.lived).0);
        let long = x.hypot(z);
        self.blows = if long > 0.0 { [self.side * x / long, z / long] } else { [0.0; 2] };
    }

    /// The dust of the floors that are opened and closed; whether some is in the air.
    pub(super) fn settles(&mut self, now: f64) -> bool {
        let Some(stuff) = &self.stuff else { return false };
        if self.settles.is_none() && !self.opening.events.is_empty() {
            self.settles = Settles::new(&self.pieces, stuff);
        }
        let Some(own) = &mut self.settles else { return false };
        let (events, poses) = (&self.opening.events, &self.opening.poses);
        let at = (now, (self.camera.yaw, self.blows));
        self.clouds = own.step((stuff, &self.made), events, poses, at);
        own.is_seen()
    }

    /// What breaks off the floors that are closed, and what a show has left lying there; whether
    /// some is still to be seen.
    pub(super) fn crumbles(&mut self, now: f64) -> bool {
        let gone = now - self.crumbled.replace(now).unwrap_or(now);
        let thrown = self.settles.as_mut().map(|own| std::mem::take(&mut own.throws));
        let mut thrown = thrown.unwrap_or_default();
        thrown.extend(self.breaks_off(now));
        self.debris.step(gone.clamp(0.0, LONGEST_FELT), &thrown, 0.0);
        if self.lies.is_some() {
            self.left_lying -= gone.clamp(0.0, LONGEST_FELT) / anno_effects::marks::GOES;
        }
        if self.left_lying <= 0.0 {
            (self.lies, self.left_lying) = (None, 1.0);
        }
        self.debris.is_seen() || self.lies.is_some()
    }

    /// Let the picture give way a little where something heavy has landed; whether it moves.
    pub(super) fn feels(&mut self, now: f64) -> bool {
        let gone = now - self.felt.replace(now).unwrap_or(now);
        let mut seconds = gone.clamp(0.0, LONGEST_FELT);
        let has_weight = self.wishes.dust;
        for own in self.opening.events.drain(..).filter(|own| has_weight && own.felt > 0.0) {
            self.thud.iter_mut().for_each(|thud| thud.hit(own.felt));
            let hard = own.felt.max(0.0).sqrt();
            self.shaken.iter_mut().for_each(|shaken| shaken.hit(hard, false));
        }
        // What was set down in the build mode.
        if let Some(hard) = self.thumped(now).filter(|_| has_weight) {
            self.thud.iter_mut().for_each(|thud| thud.hit(hard));
            self.shaken.iter_mut().for_each(|shaken| shaken.hit(hard.sqrt(), false));
        }
        let (mut rumbles, mut apart) = (0.0, false);
        if let Some(show) = self.show.as_ref().filter(|_| self.opening.is_home()) {
            let gone = show.gone(now);
            (rumbles, apart) = (show.rumbles(gone), show.is_apart());
            rumbles = show.sign(now).map_or(rumbles, |(_, hard)| hard.max(rumbles));
            // One thing goes on at a time, and an airship is louder than that.
            if rumbles > 0.0 && show.airship(show.nears(now)).is_none() {
                let place = self.pieces.whole().middle();
                let what = if show.erupts() { What::Erupts } else { What::Shakes };
                goes_on(what, place, rumbles);
            }
            // While time stands after a large blow the picture does not swing either.
            seconds *= show.pace(gone);
            let raises = self.raises.iter().filter(|_| has_weight);
            for &hard in raises.flat_map(Raises::landed) {
                self.thud.iter_mut().for_each(|thud| thud.slam(hard, apart));
                self.shaken.iter_mut().for_each(|shaken| shaken.hit(hard, apart));
            }
        }
        let rumbles = if has_weight { rumbles } else { 0.0 };
        self.thud.iter_mut().for_each(|thud| thud.rumble(rumbles, apart));
        self.shaken.iter_mut().for_each(|shaken| shaken.rumble(rumbles, apart));
        // Where the camera would stand without that.
        let pan = std::array::from_fn(|axis| self.camera.pan[axis] - self.lowered[axis]);
        self.camera.pan = pan;
        let sinks = self.thud.as_mut().and_then(|own| own.step(seconds, self.camera.size[1]));
        let mut lowered = sinks.map(|down| [0.0, down]);
        if let (Some(shaken), Some((place, _))) = (&mut self.shaken, self.camera.stands()) {
            let center = self.camera.center;
            let far = (0..3).map(|axis| (place[axis] - center[axis]).powi(2)).sum::<f64>().sqrt();
            let shaken = shaken.step(seconds, place, far);
            self.camera.turned = [0.0; 2]; // `sways` asks the camera that does not shake
            lowered = shaken.map(|own| self.camera.sways(own.away));
            self.camera.turned = shaken.map_or([0.0; 2], |own| own.turned);
        }
        self.lowered = lowered.unwrap_or([0.0; 2]);
        self.camera.pan = std::array::from_fn(|axis| pan[axis] + self.lowered[axis]);
        lowered.is_some()
    }

    /// All that is only air in this picture: dust, smoke and fire; and how soon soft ones thin out
    /// before a wall.
    pub(super) fn air(&mut self) -> (Vec<Stands>, Option<[f64; 2]>) {
        let show = self.show.as_ref().filter(|own| !own.is_apart());
        let rises = show.map(|own| (own.gone(self.last.unwrap_or(0.0)), own.calm()));
        let wind = self.day.as_mut().and_then(|own| own.wind.as_mut());
        let (smoke, edge) = self.model.smoke(rises, wind);
        if self.model.without == Some(Without::Dust) {
            return (Vec::new(), edge);
        }
        let mut found: Vec<Stands> = Vec::new();
        if self.wishes.dust {
            found.extend(self.clouds.iter().map(Seen::stands));
            found.extend_from_slice(&self.stones);
        }
        found.extend(smoke);
        let wind = self.day.as_mut().and_then(|own| own.wind.as_mut());
        let (lived, hour, wind) = self.model.burns_in(wind);
        found.extend(self.explosions.smoke(lived, hour, wind));
        if self.wishes.dust
            && let Some(site) = self.stuff.as_mut().and_then(|own| own.site.as_mut())
        {
            found.extend(site.now(self.last.unwrap_or(0.0), (hour, wind)));
        }
        if self.wishes.dust {
            let now = self.last.unwrap_or(0.0);
            let hands = self.put.iter_mut().chain(self.held.iter_mut());
            let dust = hands.filter_map(|own| own.dust.as_mut()).chain(&mut self.settling);
            found.extend(dust.flat_map(|own| own.now(now, (hour, wind))));
        }
        if let Some((seconds, clock)) = self.slice.burning() {
            found.extend(self.fire.stands(seconds, clock));
        }
        found.extend(self.archers.fires());
        let wind = self.day.as_mut().and_then(|own| own.wind.as_mut());
        let (_, hour, wind) = self.model.burns_in(wind);
        let wet = self.stuff.as_ref().is_some_and(|own| own.splashes.is_some());
        let mut guns = self.battery.now();
        let hits = guns.as_mut().filter(|_| self.wishes.dust);
        found.extend(hits.map_or(Vec::new(), |own| own.bursts(hour, wind, wet)));
        let guns = guns.iter().filter(|_| self.wishes.dust);
        found.extend(guns.flat_map(|own| own.smoke.iter().copied()));
        let airship = self.battery.airship();
        let airship = airship.filter(|_| self.wishes.dust);
        found.extend(airship.map_or(Vec::new(), |own| own.bursts(hour, wind, wet)));
        self.left.clear();
        if let Some(own) = self.battery.volcano().filter(|_| self.wishes.dust) {
            let before = self.model.trails();
            found.extend(own.smoke(before.len(), hour, wind));
            if own.trails().next().is_some() {
                self.left.extend(before.iter().chain(own.trails()).cloned());
            }
        }
        (found, edge)
    }
}
