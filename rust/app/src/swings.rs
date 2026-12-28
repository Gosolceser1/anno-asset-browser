//! What hangs on a building swings while a show moves what it hangs on (`_with_lamps` of
//! app/exploded_motion.py), and what only stands on the ground can be thrown over.
use std::collections::BTreeSet;

use anno_crowd::loose::{self, Loose};
use anno_crowd::sway::{Host, Lamp, Sway};
use anno_crowd::turning::Turn;
use anno_effects::pushed::Stander;
use anno_effects::shape::{Block, Pose, Spin};

use crate::model::Model;
use crate::pieces::Pieces;

pub struct Swings {
    loose: Loose,
    numbers: BTreeSet<usize>,
    /// That of the show now.
    sway: Option<Sway>,
}

impl Swings {
    pub fn of(model: &Model, pieces: &Pieces) -> Self {
        let (from, each) =
            if model.rest.is_empty() { (&model.numbers, model.each) } else { (&model.rest, 3) };
        let loose = loose::find(&pieces.split, |triangle| {
            [0, 1, 2].map(|corner| {
                let at = model.first_like[3 * triangle + corner] as usize * each;
                [0, 1, 2].map(|axis| f64::from(from[at + axis]))
            })
        });
        let numbers = loose.hanging.iter().map(|own| own.number).collect();
        Self { loose, numbers, sway: None }
    }

    /// A show begins: all hangs still.
    pub fn begins(&mut self) {
        let lamps: Vec<Lamp> = self.loose.hanging.iter().map(|own| own.lamp).collect();
        self.sway = (!lamps.is_empty()).then(|| Sway::new(&lamps));
    }

    /// The crates and barrels, which a blast throws over as it does people.
    pub fn standers(&self) -> impl Iterator<Item = Stander> + '_ {
        self.loose.standing.iter().map(|own| Stander {
            number: own.number,
            host: Some(own.host),
            block: Block { low: own.low, high: own.high },
            gone: [0.0; 3],
            stage: None,
            is_solid: true,
        })
    }

    /// Go on by *seconds*, when the pieces have those *poses* and there is that *wind* at a place
    /// (x, z). Those who do not hang still come to the small things that are *thrown*.
    pub fn step(
        &mut self,
        seconds: f64,
        poses: &[Pose],
        wind: impl Fn([f64; 2]) -> [f64; 2],
        thrown: &mut Vec<(usize, Pose)>,
    ) {
        let Some(sway) = &mut self.sway else { return };
        thrown.retain(|own| !self.numbers.contains(&own.0));
        let host = |own: &loose::Hanging| {
            let pose = &poses[own.host];
            let turn = pose.spin.filter(|_| pose.angle != 0.0);
            let turn = turn.map(|own| Turn { axis: own.axis, angle: pose.angle, pivot: own.pivot });
            Host::new(pose.way, turn, wind(own.lamp.place()))
        };
        let hosts: Vec<Host> = self.loose.hanging.iter().map(host).collect();
        let found = sway.go_on(seconds, &hosts).unwrap_or_default();
        for (own, swung) in self.loose.hanging.iter().zip(found) {
            let Some((way, turn)) = swung else { continue };
            let spin = Spin { axis: turn.axis, pivot: turn.pivot };
            thrown
                .push((own.number, Pose { way, spin: Some(spin), angle: turn.angle, faded: 0.0 }));
        }
    }
}
