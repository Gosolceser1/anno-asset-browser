//! A sound that goes one way: an ear beside that way hears it quieter.
//!
//! The curves by distance of the banks can have such a cone: up to the first of its angles a sound is as loud as it is,
//! from the second on it has all of the change. Anno1800.exe reads it at 0x144a5ee40, finds the angle at 0x144a2e620, for
//! each way in which a place can count, makes the sound quieter at 0x144a2db20, together with the curve, and duller at
//! 0x144a2d620. The game says of all that sounds that it goes up (`side`): a carriage is as loud as it is from above, and
//! quieter from low beside it.
//!
//! Anno 117 has no such rule here, as it is not proven there.
use crate::bank::Cone;
use crate::code::Code;
use crate::side::{Way, dot};

/// The numbers of the exe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbers {
    /// What makes of each angle, a whole one in degrees, half of it as an arc.
    half: [f64; 2],
    /// The angle to a cosine as the engine writes it: `Numbers::arc`.
    first: f64,
    steps: [f64; 6],
    straight: f64,
}

impl Numbers {
    pub fn read(code: &Code) -> Result<Self, String> {
        // The two angles go to 0x18 and 0x1c of the attenuation.
        let angles = "f30f1003f30f5905????????f30f114118f30f104304f30f5905????????f30f11411c";
        let angles = code.piece(0x144A5EE72, angles)?;
        let steps = [
            "f30f5905????????f30f5c05????????f30f59c1f30f5805????????f30f59c1",
            "f30f5c05????????f30f59c1f30f5805????????f30f59c1f30f5c05????????f30f59c1",
        ];
        let steps = code.piece(0x144A2E741, &steps.concat())?;
        Ok(Self {
            half: code.floats(&angles, [8, 26])?.map(f64::from),
            first: code.float(0x144A2E63F, "f30f1035????????0f297c24500f28d4")?,
            steps: code.floats(&steps, [4, 12, 24, 36, 48, 60])?.map(f64::from),
            straight: code.float(0x144A2E6D8, "f30f101d????????f3410f1168240f86")?,
        })
    }

    /// How much of what a cone does counts for a sound that is *way* off for the ear and goes *ahead* there: 0 as it
    /// is, 1 all (0x144a2dd75 to 0x144a2ddba).
    pub fn share(&self, cone: &Cone, way: Way, ahead: Way) -> f64 {
        let far = dot(way, way).sqrt();
        let angle = if far > 0.0 { self.arc(-dot(way, ahead) / far) } else { 0.0 };
        let [inner, outer] = [0, 1].map(|at| cone.angles[at] * self.half[at]);
        if angle <= inner {
            0.0
        } else if angle >= outer {
            1.0
        } else {
            (angle - inner) / (outer - inner)
        }
    }

    /// The angle to a cosine (0x144a2e71c to 0x144a2e798): at 1 it is 0.03 and not 0, as the engine has it.
    fn arc(&self, own: f64) -> f64 {
        let own = own.clamp(-1.0, 1.0);
        let size = own.abs();
        let [sixth, fifth, fourth, third, second, single] = self.steps;
        let more = ((sixth * size - fifth) * size + fourth) * size - third;
        let angle = self.first - ((more * size + second) * size - single) * size;
        if own >= 0.0 { angle } else { self.straight - angle }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::f64::consts::PI;

    use super::*;

    /// What the exe says.
    pub fn numbers() -> Numbers {
        Numbers {
            half: [0.00872664619; 2],
            first: 1.53795266,
            steps: [84.3146591, 242.719955, 262.813049, 131.11235, 29.6615391, 1.45183837],
            straight: 3.14159274,
        }
    }

    impl Numbers {
        /// The most that one of them differs from the one of *other*.
        pub fn furthest(&self, other: &Self) -> f64 {
            let all = |own: &Self| {
                let more = own.half.iter().chain(&own.steps);
                more.chain([&own.first, &own.straight]).copied().collect::<Vec<_>>()
            };
            let far = all(self).into_iter().zip(all(other)).map(|(own, other)| (own - other).abs());
            far.fold(0.0, f64::max)
        }
    }

    const UP: Way = [0.0, 1.0, 0.0];
    /// That of the carriages of Anno 1800.
    const CONE: Cone = Cone { angles: [115.0, 250.0], outside: -12.0, takes: [0.0; 2] };

    fn decibels(way: Way) -> f64 {
        numbers().share(&CONE, way, UP) * CONE.outside
    }

    #[test]
    fn half_an_angle_is_an_arc() {
        assert!((numbers().half[0] - PI / 360.0).abs() < 1e-9);
        // It is up to 0.034 beside the true one.
        for step in 0..=200 {
            let own = f64::from(step) / 100.0 - 1.0;
            let far = (numbers().arc(own) - own.acos()).abs();
            assert!(far < 0.034, "{own}: {far}");
        }
    }

    /// What 0x144a2e620 itself makes of an ear that is 10 to the side and so far above (`anno_research 1800 run`).
    #[test]
    fn the_game_finds_the_same_angles() {
        let all = [
            (-1000.0, 3.10833716),
            (-20.0, 2.64639401),
            (-3.0, 1.8885318),
            (0.0, 1.53795266),
            (3.0, 1.25306094),
            (10.0, 0.753643394),
            (20.0, 0.495198727),
            (1000.0, 0.0332555771),
        ];
        for (above, angle) in all {
            let own = numbers().arc(above / 10_f64.hypot(above));
            assert!((own - angle).abs() < 1e-5, "{above}: {own}, the game has {angle}");
        }
    }

    #[test]
    fn it_is_loudest_where_it_goes_to() {
        // The ear is above it, so that it is below the ear.
        assert_eq!(decibels([0.0, -9.0, 0.0]), 0.0);
        assert_eq!(decibels([5.0, -9.0, 0.0]), 0.0);
        // Beside it: 90 degrees are 32.5 of the 67.5 between the two halves.
        let beside = decibels([9.0, 0.0, 0.0]);
        assert!((beside + 12.0 * (90.0 - 57.5) / 67.5).abs() < 0.4, "{beside}");
        assert!((decibels([0.0, 0.0, -2.0]) - beside).abs() < 1e-9);
        // Under it all of the change counts, and at it none.
        assert!((decibels([0.0, 9.0, 0.0]) + 12.0).abs() < 1e-9);
        assert_eq!(decibels([0.0; 3]), 0.0);
    }

    #[test]
    fn it_never_gets_louder_away_from_where_it_goes() {
        let mut last = 0.0;
        for step in 0..=180 {
            let angle = f64::from(step).to_radians();
            // The way from the ear to the sound is the other way round.
            let own = decibels([-angle.sin(), -angle.cos(), 0.0]);
            assert!(own <= last + 0.35, "{step}: {own} after {last}");
            last = own;
        }
    }
}
