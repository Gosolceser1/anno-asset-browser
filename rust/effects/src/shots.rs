//! The shots of the film camera: where it is and how it moves in each effect, and those that the
//! Show menu plays alone.
//!
//! They follow what people who make films say about size and weight: stand low, where a person
//! could stand; move slowly, with a beginning and an end, and stand still when it hits; go round
//! a thing, so that one sees how deep it is; and rise with what rises. The numbers are the
//! viewer's own, the games have none for this.
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Where the camera is, seen from the front of the model, or from the view that the user has if
/// that is not known.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rig {
    /// Radians around the model.
    pub around: f64,
    /// From 0, about as high as it was, to 1, the eyes of somebody on the ground, or to -1, high above.
    pub low: f64,
    /// A share of the way to the model.
    pub nearer: f64,
    /// What it looks at: from -1, the foot of the model, to 1, its top.
    pub looks: f64,
    /// How far beside it the model is, a share of the picture's width.
    pub beside: f64,
}

impl Rig {
    /// The one after that *share* of the way to *last*.
    pub fn toward(&self, last: &Rig, share: f64) -> Rig {
        let on = |a: f64, b: f64| a + (b - a) * share;
        rig(
            on(self.around, last.around),
            on(self.low, last.low),
            on(self.nearer, last.nearer),
            on(self.looks, last.looks),
            on(self.beside, last.beside),
        )
    }
}

/// The camera goes to where it *begins*, and from there slowly to where it *ends*.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub begins: Rig,
    pub ends: Rig,
    /// A directed shot starts after its own lead, arcs towards this control point and holds.
    pub arc: Option<Rig>,
    /// Additional seconds to hold the last pose after the action has settled.
    pub hold: f64,
    /// How much one feels that somebody holds it, 0 to 1.
    pub sways: f64,
    /// It stands straight before the side of the model that is nearest.
    pub square: bool,
    /// How long it takes when it plays alone.
    pub seconds: f64,
    /// It goes between the pieces that hang in the air and not around them.
    pub through: bool,
    /// It stands beside a gun far away and flies behind its first shell (shell_ride.rs).
    pub rides: bool,
    /// The background is already part of this ride. Enter it directly instead of
    /// circling the stage and turning our back on the action first.
    pub opening_ride: bool,
    /// It goes with the carts of a production chain (chain_ride.rs).
    pub tours: bool,
    /// It flies into a building that is open from above (inside.rs).
    pub inside: bool,
    /// The seconds until it is where it begins,
    pub comes: f64,
    /// and so many before that the effect may begin. One that shoots says it itself (`Show::filmed`).
    pub early: f64,
    /// Whether one has to see the floor of what is open from above when it begins, and when it ends.
    pub sees_floor: [bool; 2],
}

/// How it looks into a building that is open from above: from over its rim down to its floor.
const LOOKS_IN: Rig = rig(0.0, -0.75, 0.35, -0.6, 0.0);

impl Shot {
    /// Sample exactly the same path for framing and playback.
    pub fn at(&self, share: f64) -> Rig {
        match self.arc {
            Some(_) if share == 1.0 => self.ends,
            Some(via) => {
                self.begins.toward(&via, share).toward(&via.toward(&self.ends, share), share)
            }
            None => self.begins.toward(&self.ends, share),
        }
    }

    /// As it films a model whose front is at the yaw *faces*.
    pub fn facing(mut self, faces: f64) -> Self {
        if self.square {
            let turns = FRAC_PI_2 * (faces / FRAC_PI_2).round_ties_even() - faces;
            self.begins.around += turns;
            self.ends.around += turns;
        }
        self
    }

    /// From where around the model it films, on the whole. What sees it from all sides sees it burst from the
    /// first one.
    pub fn side(&self) -> f64 {
        let (begins, ends) = (self.begins.around, self.ends.around);
        if (ends - begins).abs() > 0.5 * PI { begins } else { 0.5 * (begins + ends) }
    }

    /// The same for such a building: one sees its inside while that is whole, before it *breaks*
    /// or when it stands.
    pub fn looks_in(mut self, breaks: bool) -> Self {
        if self.inside {
            return self;
        }
        if let Some(via) = &mut self.arc {
            if breaks {
                // See the intact floor before the first release, with room for the blast.
                self.begins.low = LOOKS_IN.low;
                self.sees_floor[0] = true;
                return self;
            }
            // Look over an open rim at the crest of the sweep. At halfway a quadratic
            // curve weights the control twice as much as either endpoint.
            via.low = -2.0 - 0.5 * (self.begins.low + self.ends.low);
            return self;
        }
        // A flight behind a shot begins far away: then one looks into the ruin.
        let begins = breaks && !self.rides;
        let end = if begins { &mut self.begins } else { &mut self.ends };
        *end = Rig { around: end.around, ..LOOKS_IN };
        self.sees_floor = [begins, !begins];
        self
    }
}

const fn rig(around: f64, low: f64, nearer: f64, looks: f64, beside: f64) -> Rig {
    Rig { around, low, nearer, looks, beside }
}

const fn shot(begins: Rig, ends: Rig) -> Shot {
    Shot {
        begins,
        ends,
        arc: None,
        hold: 0.0,
        sways: 0.0,
        square: false,
        seconds: 15.0,
        through: false,
        rides: false,
        opening_ride: false,
        tours: false,
        inside: false,
        comes: 2.0,
        early: 0.6, // that begins still
        sees_floor: [false; 2],
    }
}

/// Before the first effect: once around it, higher than somebody on the ground stands.
pub const ROUND: Shot =
    Shot { comes: 2.5, ..shot(rig(0.0, 0.45, 0.0, 0.0, 0.0), rig(TAU, 0.45, 0.0, 0.0, 0.0)) };
/// Into what is open from above, over the end opposite the front, and out before that.
pub const INTO: Shot =
    Shot { inside: true, ..shot(rig(0.0, 0.45, 0.0, 0.0, 0.0), rig(0.0, 0.45, 0.0, 0.0, 0.0)) };

/// The shot of each effect: slowly closer while a house fills; low, where one stands in the
/// street, for what falls; still and further away for what is blown up; up with what leaves.
pub const EFFECTS: [(&str, Shot); 33] = [
    (
        "From the middle outwards",
        shot(rig(-0.2, 0.55, 0.0, -0.1, 0.0), rig(0.2, 0.8, 0.1, 0.0, 0.0)),
    ),
    ("From the outside in", shot(rig(0.2, 0.55, 0.0, -0.1, 0.0), rig(-0.2, 0.8, 0.1, 0.0, 0.0))),
    (
        "Floor by floor from the sky",
        shot(rig(-0.12, 1.0, 0.0, 0.2, 0.0), rig(0.12, 1.0, 0.1, 0.0, 0.0)),
    ),
    (
        "Raining down, tumbling",
        shot(rig(0.2, 0.8, 0.0, 0.15, 0.0), rig(-0.2, 0.85, 0.08, 0.0, 0.0)),
    ),
    (
        "Growing out of the ground",
        shot(rig(-0.2, 1.0, 0.3, -0.85, 0.0), rig(0.2, 0.85, 0.0, 0.0, 0.0)),
    ),
    (
        "Clockwork, screwed out of the ground",
        shot(rig(-0.5, 0.9, 0.25, -0.75, 0.0), rig(0.3, 0.8, 0.0, 0.0, 0.0)),
    ),
    ("Rebuilt from its ruin", shot(rig(-0.2, 0.7, 0.15, -0.7, 0.0), rig(0.2, 0.8, 0.0, 0.0, 0.0))),
    (
        "Folding up like a pop-up card",
        shot(rig(0.2, -0.1, 0.05, -0.4, 0.0), rig(-0.15, 0.85, 0.05, 0.0, 0.0)),
    ),
    (
        "Wave from one end to the other",
        shot(rig(-0.3, 0.6, 0.0, 0.0, 0.0), rig(0.3, 0.7, 0.08, 0.0, 0.0)),
    ),
    // Leave room above the incoming pieces, rise with the spiral and settle low at a corner.
    (
        "Whirlwind",
        Shot {
            arc: Some(rig(0.50, -1.0, -0.50, 0.32, 0.0)),
            hold: 1.3,
            comes: 1.6,
            early: 0.0,
            ..shot(rig(-0.36, 0.95, -0.46, 0.24, -0.05), rig(0.72, 0.90, 0.0, 0.0, 0.0))
        },
    ),
    (
        "Orbit, docking one by one",
        shot(rig(-0.35, 0.4, -0.05, 0.0, 0.0), rig(0.35, 0.6, 0.08, 0.0, 0.0)),
    ),
    (
        "Magnet, floating pieces snap in",
        shot(rig(0.15, 0.6, -0.05, 0.0, 0.0), rig(-0.15, 0.75, 0.12, 0.0, 0.0)),
    ),
    (
        "Explosion running backwards",
        shot(rig(0.35, 0.85, -0.08, 0.0, 0.0), rig(-0.2, 0.9, 0.08, 0.0, 0.0)),
    ),
    (
        "Out of an explosion",
        Shot {
            sways: 0.3,
            ..shot(rig(0.2, 1.0, -0.12, 0.1, 0.0), rig(-0.15, 0.85, 0.06, 0.0, 0.0))
        },
    ),
    (
        "Blast after blast",
        Shot {
            sways: 0.3,
            ..shot(rig(-0.25, 1.0, -0.12, 0.1, 0.0), rig(0.2, 0.85, 0.06, 0.0, 0.0))
        },
    ),
    (
        "Blown up",
        // Hold the axis through the blast. Pull back first, then let the dust settle in frame.
        Shot {
            early: 0.0,
            arc: Some(rig(0.0, 0.48, -0.72, 0.15, 0.0)),
            ..shot(rig(0.0, 0.80, -0.08, 0.0, 0.0), rig(0.0, 0.22, -0.44, -0.10, 0.0))
        },
    ),
    (
        "Blown up in slow motion",
        shot(rig(-0.45, 0.9, -0.05, 0.0, 0.0), rig(0.45, 0.4, 0.05, 0.0, 0.0)),
    ),
    (
        "Blown up, bullet time: once around it",
        shot(rig(0.0, 0.9, 0.0, -0.1, 0.0), rig(TAU, 0.45, 0.05, 0.0, 0.0)),
    ),
    (
        "Blown up, bullet time: flown through",
        Shot { through: true, ..shot(rig(0.0, 0.9, 0.0, 0.0, 0.0), rig(PI, 0.4, 0.0, 0.0, 0.0)) },
    ),
    (
        "Blown up, bullet time: under fire",
        shot(rig(0.3, 0.95, 0.15, 0.0, 0.0), rig(-1.45, 0.8, 0.0, 0.0, 0.0)),
    ),
    (
        "Shelled from far away",
        Shot {
            sways: 0.3,
            rides: true,
            comes: 5.5,
            ..shot(rig(0.0, 1.0, 0.0, 0.0, 0.0), rig(0.0, 0.75, 0.0, -0.1, 0.0))
        },
    ),
    (
        "Bombed from an airship",
        Shot {
            sways: 0.3,
            rides: true,
            comes: 6.0,
            ..shot(rig(0.25, 1.0, 0.0, 0.0, 0.0), rig(0.25, 0.7, -0.05, 0.1, 0.0))
        },
    ),
    (
        "Under an erupting volcano",
        Shot {
            opening_ride: true,
            sways: 0.4,
            rides: true,
            comes: 4.0,
            ..shot(rig(0.2, 1.0, 0.0, 0.0, 0.0), rig(0.2, 0.7, -0.05, 0.1, 0.0))
        },
    ),
    (
        "Shaken down by an earthquake",
        Shot {
            sways: 1.0,
            ..shot(rig(-0.05, 0.85, 0.0, 0.0, 0.0), rig(0.05, 0.35, 0.05, -0.25, 0.0))
        },
    ),
    (
        "Lifted and slammed by gravity",
        Shot {
            sways: 0.3,
            ..shot(rig(0.0, 1.0, -0.08, 0.2, 0.0), rig(0.0, 0.35, -0.04, -0.2, 0.0))
        },
    ),
    (
        "Collapsing into a heap",
        // Follow the falling silhouette down and round the corner. Stay clear of the walls.
        Shot {
            early: 0.0,
            arc: Some(rig(0.04, 0.38, -0.25, -0.34, 0.0)),
            ..shot(rig(-0.22, 0.14, -0.08, 0.0, 0.0), rig(0.34, 0.64, -0.11, -0.53, 0.0))
        },
    ),
    (
        "Felled like a tree",
        Shot {
            sways: 0.3,
            ..shot(rig(0.0, 1.0, -0.1, 0.0, 0.0), rig(0.0, 0.35, -0.06, -0.2, 0.0))
        },
    ),
    (
        "Torn away by a storm",
        Shot { sways: 0.8, ..shot(rig(-0.1, 0.8, -0.05, 0.0, 0.0), rig(0.1, 0.4, 0.0, -0.1, 0.0)) },
    ),
    (
        "Carried off by a whirlwind",
        Shot {
            sways: 0.4,
            ..shot(rig(-0.3, 0.8, -0.05, 0.0, 0.0), rig(0.4, 0.95, -0.05, 0.2, 0.0))
        },
    ),
    (
        "Losing its weight, then crashing down",
        shot(rig(-0.25, 0.9, -0.25, 0.4, 0.0), rig(0.25, 0.35, -0.1, -0.1, 0.0)),
    ),
    ("Into a black hole", shot(rig(-0.35, 0.5, -0.05, 0.0, 0.0), rig(0.35, 0.7, 0.2, 0.0, 0.0))),
    (
        "Swallowed by the ground",
        Shot { sways: 0.3, ..shot(rig(0.0, 0.5, 0.0, 0.0, 0.0), rig(0.15, 0.35, 0.15, -0.8, 0.0)) },
    ),
    (
        "Lifted off piece by piece",
        shot(rig(-0.2, 0.9, 0.05, -0.1, 0.0), rig(0.2, 1.0, 0.0, 0.35, 0.0)),
    ),
];

/// Before a building that is planned and built, or upgraded: slowly past its front, as a player looks
/// at what was just placed.
pub const fn planned(is_upgrade: bool) -> Shot {
    if is_upgrade {
        return shot(rig(-0.1, 0.7, 0.05, -0.1, 0.0), rig(0.1, 0.75, 0.08, 0.0, 0.0));
    }
    shot(rig(-0.35, 0.7, 0.0, -0.1, 0.0), rig(0.25, 0.8, 0.08, 0.0, 0.0))
}

/// These take as long as their build-up. One goes round what is made of light as slowly as round a
/// statue, and sees a drawing straight from the front.
pub const HOLOGRAMS: [(&str, Shot); 8] = [
    ("Hologram build-up", shot(rig(-0.3, 0.75, 0.0, -0.3, 0.0), rig(0.3, 0.8, 0.05, 0.0, 0.0))),
    (
        "Blueprint from side to side",
        Shot {
            square: true,
            ..shot(rig(0.0, 0.6, 0.0, 0.0, -0.06), rig(0.0, 0.6, 0.0, 0.0, 0.06))
        },
    ),
    ("Glass cubes", shot(rig(0.3, 0.7, 0.0, -0.3, 0.0), rig(-0.2, 0.8, 0.05, 0.0, 0.0))),
    (
        "Energy shield from the middle",
        shot(rig(-0.1, 0.8, 0.2, -0.3, 0.0), rig(0.1, 0.85, -0.05, 0.0, 0.0)),
    ),
    (
        "Falling code from the top down",
        shot(rig(0.2, -0.1, 0.0, 0.4, 0.0), rig(-0.1, 0.9, 0.0, -0.1, 0.0)),
    ),
    (
        "Faulty signal",
        Shot { sways: 0.6, ..shot(rig(0.0, 0.8, 0.0, 0.0, 0.0), rig(0.0, 0.8, 0.1, 0.0, 0.0)) },
    ),
    (
        "Forged from glowing metal",
        shot(rig(-0.2, 1.0, 0.1, -0.35, 0.0), rig(0.2, 0.9, 0.0, 0.0, 0.0)),
    ),
    (
        "Beamed in as golden dust",
        shot(rig(0.35, 0.8, 0.0, -0.1, 0.0), rig(-0.25, 0.85, 0.05, 0.0, 0.0)),
    ),
];

/// Those of the Show menu.
pub const ALONE: [(&str, Shot); 9] = [
    (
        "Into it and through it",
        Shot { inside: true, ..shot(rig(0.0, 0.45, 0.0, 0.0, 0.0), rig(0.0, 0.45, 0.0, 0.0, 0.0)) },
    ),
    (
        "Once around it, low",
        Shot {
            seconds: 40.0,
            ..shot(rig(0.0, 1.0, 0.05, 0.0, 0.0), rig(TAU, 1.0, 0.05, 0.0, 0.0))
        },
    ),
    (
        "Up from the street to the roof",
        shot(rig(-0.3, 1.0, 0.4, -0.9, 0.0), rig(0.3, -0.35, 0.0, 0.1, 0.0)),
    ),
    (
        "Slowly closer, from below",
        shot(rig(-0.1, 1.0, -0.2, -0.1, 0.0), rig(0.1, 1.0, 0.08, 0.1, 0.0)),
    ),
    (
        "From high above down to the street",
        shot(rig(-0.6, -1.0, -0.25, 0.0, 0.0), rig(0.1, 1.0, 0.1, 0.0, 0.0)),
    ),
    ("Away from close by", shot(rig(-0.1, 0.9, 0.35, -0.4, 0.0), rig(0.35, -0.4, -0.35, 0.0, 0.0))),
    (
        "Straight from the front",
        Shot { square: true, ..shot(rig(0.0, 0.8, -0.25, 0.0, 0.0), rig(0.0, 0.8, 0.0, 0.0, 0.0)) },
    ),
    ("Past it, sideways", shot(rig(-0.1, 0.9, -0.15, 0.0, -0.16), rig(0.1, 0.9, -0.15, 0.0, 0.16))),
    (
        "With the carts, from the first to the last",
        Shot { tours: true, ..shot(rig(0.0, 0.0, 0.0, 0.0, 0.0), rig(0.0, 0.0, 0.0, 0.0, 0.0)) },
    ),
];
