//! How Anno 117 lets an arrow fly: Anno117.exe 0x143bc5f00 sets the place on the way and
//! 0x1432870c0 the height (docs/anno117/engine/arrow-flight.md). It goes evenly to its target;
//! its height is the parabola that leaves at the ShotAngle and goes through the target. The twin
//! of app/arrow_flight_117.py.
use anno_effects::shape::Way;

/// From *start* to *target* at *speed*, over the ground, leaving at *angle* degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub start: Way,
    pub target: Way,
    pub speed: f64,
    pub angle: f64,
}

impl Flight {
    /// The way over the ground.
    fn far(&self) -> f64 {
        (self.target[0] - self.start[0]).hypot(self.target[2] - self.start[2]).max(1e-9)
    }

    pub fn seconds(&self) -> f64 {
        self.far() / self.speed
    }

    /// The place and the unit way *seconds* after the shot. The engine lets it fall by 0.0005 at
    /// least; `reaches` keeps clear of shots so steep that this matters.
    pub fn at(&self, seconds: f64) -> (Way, Way) {
        let far = self.far();
        let share = (seconds / self.seconds()).clamp(0.0, 1.0);
        let (gone, slope) = (far * share, self.angle.to_radians().tan());
        let fall = (self.target[1] - self.start[1] - slope * far) / (far * far);
        let along = |axis: usize| self.target[axis] - self.start[axis];
        let rise = slope + 2.0 * fall * gone;
        let long = 1.0_f64.hypot(rise);
        let place = [
            self.start[0] + along(0) * share,
            self.start[1] + slope * gone + fall * gone * gone,
            self.start[2] + along(2) * share,
        ];
        (place, [along(0) / far / long, rise / long, along(2) / far / long])
    }
}

/// How far away an archer has to stand to hit *height* above the bow.
pub fn reaches(height: f64, angle: f64) -> f64 {
    height.max(0.0) / angle.to_radians().tan()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_leaves_at_its_angle_and_hits() {
        let own =
            Flight { start: [1.0, 2.0, 3.0], target: [9.0, 5.0, 9.0], speed: 5.0, angle: 45.0 };
        assert_eq!(own.seconds(), 2.0);
        let (place, way) = own.at(0.0);
        assert!(place == own.start && (way[1] - 0.5_f64.sqrt()).abs() < 1e-12);
        let (place, way) = own.at(7.0);
        assert!((0..3).all(|axis| (place[axis] - own.target[axis]).abs() < 1e-12) && way[1] < 0.0);
    }
}
