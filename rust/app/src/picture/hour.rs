//! The light goes to the hour that was picked.

use super::Scene;
use crate::wishes::Time;

impl Scene {
    /// Whether the light is still on its way to the hour that was picked.
    pub fn glides(&self) -> bool {
        self.way.is_some()
    }

    /// Go on to the hour that the user picked, as both games do; whether the light is another one.
    pub(super) fn goes_to_hour(&mut self, now: f64) -> Result<bool, String> {
        let (Some((way, begun)), Some(day)) = (&mut self.way, &self.day) else {
            return Ok(false);
        };
        let gone = now - *begun.get_or_insert(now);
        let found = if self.show.is_some() { None } else { day.on(way, gone) };
        if let Some(mut timed) = found {
            if timed.begins {
                self.model.sky_begins();
            }
            timed.comes.take().into_iter().for_each(|own| self.model.sky_comes(own));
            day.grades(self.model.gl(), &mut self.finish, &timed, Some((way, gone)));
            let is_over = way.is_over();
            self.model.seen(&self.wishes, Some(&timed))?;
            if is_over {
                self.running_sky = self.way.take().and_then(|own| own.0.follows());
                self.day.iter_mut().for_each(|own| own.holds(timed.clone()));
            }
        } else {
            self.way = None;
            self.makes_hour(self.time);
            let timed = self.day.as_ref().and_then(|own| own.at(self.time));
            if let Some((day, own)) = self.day.as_ref().zip(timed) {
                day.grades(self.model.gl(), &mut self.finish, own, None);
            }
            self.model.seen(&self.wishes, timed)?;
        }
        if self.way.is_none() {
            self.sees_hand()?;
        }
        // The pictures before stay, as in the game: csSMAAFilter holds their colours to those of
        // now. Without them each picture would stand by its own shift, and the whole would tremble.
        Ok(true)
    }

    /// Have the light of an hour without a name at once, with its sky.
    pub(super) fn makes_hour(&mut self, time: Time) {
        let Some(day) = self.day.as_mut().filter(|_| matches!(time, Time::At(_))) else { return };
        day.makes(time, true);
        self.running_sky = None;
        if let Some(own) = day.brings_sky() {
            self.model.sky_comes(own);
        }
    }

    /// Whether a sun that goes with the camera stays where it is for now.
    pub(super) fn holds_sun(&self) -> bool {
        self.show.is_some() || self.film.plays()
    }
}
