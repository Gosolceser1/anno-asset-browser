//! The light goes to the hour that was picked.

use super::Scene;

impl Scene {
    /// Whether the light is still on its way to the hour that was picked.
    pub fn glides(&self) -> bool {
        self.way.is_some()
    }

    /// Go on to the hour that the user picked, as both games do; whether the light is another one.
    pub(super) fn goes_to_hour(&mut self, now: f64) -> Result<bool, String> {
        let (Some((way, begun, on)), Some(day)) = (&mut self.way, &self.day) else {
            return Ok(false);
        };
        let gone = now - *begun.get_or_insert(now);
        let found = if self.show.is_some() { None } else { day.on(way, gone) };
        if let Some((mut timed, hour)) = found {
            *on = Some(hour);
            timed.comes.take().into_iter().for_each(|own| self.model.sky_comes(own));
            day.grades(self.model.gl(), &mut self.finish, &timed, Some((way, gone)));
            self.model.seen(&self.wishes, Some(&timed))?;
        } else {
            self.way = None;
            let timed = day.at(self.time);
            if let Some(own) = timed {
                day.grades(self.model.gl(), &mut self.finish, own, None);
            }
            self.model.seen(&self.wishes, timed)?;
        }
        // The pictures before stay, as in the game: csSMAAFilter holds their colours to those of
        // now. Without them each picture would stand by its own shift, and the whole would tremble.
        Ok(true)
    }

    /// Whether a sun that goes with the camera stays where it is for now.
    pub(super) fn holds_sun(&self) -> bool {
        self.show.is_some() || self.film.plays()
    }
}
