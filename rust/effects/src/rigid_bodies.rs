//! Boxes that fall, hit each other, push, break apart and come to rest: worked out by the graphics
//! card (rigid_bodies.glsl), once for a whole show, and then read like a film (film.rs). This is
//! what the card is told: app/rigid_bodies.py. It needs OpenGL 4.3.
//!
//! Each step the card moves every body, looks for what it has gone into, and moves it out again;
//! what is left of its way is its speed. That is position based dynamics with many small steps
//! (Müller and others, "Detailed Rigid Body Simulation with Extended Position Based Dynamics",
//! 2020), all bodies at the same time. Bonds hold the chunks of a wall together until they are
//! bent or torn. Detached ground strikes can rebound (rigid_bodies.glsl).
//!
//! Lengths are shares of the scene's size, so a large building behaves like a small one.
use crate::shape::{STILL, Way};
use crate::slabs::Slab;

pub const MOST: usize = 256; // bodies
pub const FRAMES: usize = 60; // pictures a second that are kept,
pub const STEPS: usize = 6; // and so many steps for each
pub const KEYS: usize = 20; // places a second of what still stands
pub const EACH: usize = 8; // numbers of one body in a key: its place, a 0 and its turn
const GROUP: usize = 32; // bodies of one work group
const NEVER: f64 = 1e6; // seconds
const STATE: usize = 80; // bytes of a State including the current contact
const KEPT: usize = 32; // and of a body in a picture of the film
/// The buffer that has the film in the end.
pub const FILM: usize = 4;

/// The solver appends a packed contact per body and picture after the original film.
/// Pose-only films still work. No second readback, and no change to the pose format.
pub struct Recording {
    data: Vec<f32>,
    poses: usize,
    bodies: usize,
}

impl Recording {
    pub fn new(job: &Job, data: Vec<f32>) -> Option<Self> {
        let poses = job.film_numbers();
        (data.len() == poses || data.len() == job.recorded_numbers()).then_some(Self {
            data,
            poses,
            bodies: job.bodies.len(),
        })
    }

    pub fn poses(&self) -> &[f32] {
        &self.data[..self.poses]
    }

    pub fn into_poses(mut self) -> Vec<f32> {
        self.data.truncate(self.poses);
        self.data.shrink_to_fit();
        self.data
    }

    /// Point in solver coordinates and outward unit normal. The layout is packed_normal
    /// in rigid_bodies.glsl. Only decode the landings retained by the show.
    pub fn contact(&self, frame: usize, body: usize) -> Option<(Way, Way)> {
        if body >= self.bodies {
            return None;
        }
        let index = frame.checked_mul(self.bodies)?.checked_add(body)?;
        let &[x, y, z, code] = self.data[self.poses..].as_chunks::<4>().0.get(index)?;
        if ![x, y, z].into_iter().all(f32::is_finite)
            || !(1.0..=16_777_216.0).contains(&code)
            || code.fract() != 0.0
        {
            return None;
        }
        let packed = code as u32 - 1;
        let normal = [0, 8, 16].map(|bits| f64::from((packed >> bits) & 255_u32) - 127.0);
        let length = crate::shape::length(normal);
        // Each of three components was rounded by at most half a unit.
        ((length - 127.0).abs() < 1.0)
            .then(|| ([x, y, z].map(f64::from), normal.map(|own| own / length)))
    }
}

/// The whole compute program.
pub fn program() -> String {
    let numbers = [("GROUP", GROUP), ("FRAMES", FRAMES), ("STEPS", STEPS), ("KEYS", KEYS)];
    let mut found = String::from("#version 430\n");
    for (name, value) in numbers {
        found += &format!("#define {name} {value}\n");
    }
    found + include_str!("rigid_bodies.glsl")
}

/// A box: *half* its sides, its *mass*, when it is *free* to fall (None: never), then its *speed*
/// and *spin*; *beside*: the bodies it is one with to -x, -y, -z, +x, +y, +z, -1 for none;
/// *bonds*: a bit for each of these that holds.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub half: Way,
    /// Half the sides of its place among the chunks, and how far the middle of that is from its
    /// own: what holds to it does so there.
    pub cell: Way,
    pub off: Way,
    pub mass: f64,
    pub free: Option<f64>,
    pub speed: Way,
    pub spin: Way,
    pub beside: [i32; 6],
    pub bonds: i32,
    /// The flat piece that it is, or a chunk of: that does not stay on its edge.
    pub slab: Option<Slab>,
}

impl Body {
    /// The Body struct of the shader.
    fn pack(&self, bytes: &mut Vec<u8>) {
        let floats = |bytes: &mut Vec<u8>, own: Way, last: f64| {
            for value in own.into_iter().chain([last]) {
                bytes.extend((value as f32).to_ne_bytes());
            }
        };
        floats(bytes, self.half, 1.0 / self.mass);
        floats(bytes, self.speed, self.free.unwrap_or(NEVER).min(NEVER));
        floats(bytes, self.spin, 0.0);
        let [a, b, c, d, e, f] = self.beside;
        for value in [a, b, c, self.bonds, d, e, f, 0] {
            bytes.extend(value.to_ne_bytes());
        }
        floats(bytes, self.cell, 0.0);
        floats(bytes, self.off, 0.0);
        let slab = self.slab.unwrap_or(Slab { normal: [0.0; 3], wide: 0.0 });
        floats(bytes, slab.normal, slab.wide);
    }
}

/// What a buffer begins with.
#[derive(Clone, Debug, PartialEq)]
pub enum Buffer {
    Has(Vec<u8>),
    Bytes(usize),
}

/// What the card is to do in `u_what`.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Task {
    Stand = 0,
    Move = 1,
    Part = 2,
    Keep = 3,
}

/// One call of the program with that `u_seconds` and `u_frame`, -1 for a picture that is not kept.
/// The next one has to wait for what it writes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Call {
    pub task: Task,
    pub seconds: f32,
    pub picture: i32,
}

/// All that a film needs.
#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    pub bodies: Vec<Body>,
    /// For each KEYS-th of a second from the start on the place and the turn of every body, as
    /// long as any still stands.
    pub keys: Vec<f32>,
    /// How high the ground is, and how fast things fall.
    pub ground: f64,
    pub pull: f64,
    pub seconds: f64,
    /// See stone.rs: what bends, tears and shatters a bond, and how much one rubs on another.
    pub holds: [f64; 4],
}

impl Job {
    /// A single stone: at its first use the driver goes through the program once more, a quarter
    /// of a second in which no picture comes. Better before the building breaks.
    pub fn first_use() -> Self {
        let body = Body {
            half: [0.1; 3],
            cell: [0.1; 3],
            off: [0.0; 3],
            mass: 1.0,
            free: Some(0.0),
            speed: STILL,
            spin: STILL,
            beside: [-1; 6],
            bonds: 0,
            slab: None,
        };
        let keys = [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0].repeat(2);
        let holds = [0.0, 0.0, 0.0, 0.0];
        Self { bodies: vec![body], keys, ground: 0.0, pull: 1.0, seconds: 0.0, holds }
    }

    /// How many pictures the film has.
    pub fn pictures(&self) -> usize {
        ((self.seconds * FRAMES as f64).ceil().max(0.0) as usize + 1).max(2)
    }

    /// `u_keys`: how many keys there are.
    pub fn keys_of_each(&self) -> usize {
        self.keys.len() / (EACH * self.bodies.len().max(1))
    }

    /// `u_end`: the last second; all lies still by then.
    pub fn ends(&self) -> f64 {
        (self.pictures() - 1) as f64 / FRAMES as f64
    }

    /// How many groups of bodies a call works out.
    pub fn groups(&self) -> usize {
        self.bodies.len().div_ceil(GROUP)
    }

    /// How many numbers the film has.
    pub fn film_numbers(&self) -> usize {
        KEPT / 4 * self.pictures() * self.bodies.len()
    }

    pub fn recorded_numbers(&self) -> usize {
        self.film_numbers() + 4 * self.pictures() * self.bodies.len()
    }

    /// The buffers in the order of their bindings.
    pub fn buffers(&self) -> [Buffer; 7] {
        let (many, mut bodies) = (self.bodies.len(), Vec::new());
        for own in &self.bodies {
            own.pack(&mut bodies);
        }
        let keys = self.keys.iter().flat_map(|value| value.to_ne_bytes()).collect();
        let state = || Buffer::Bytes(STATE * many);
        let film = Buffer::Bytes(4 * self.recorded_numbers());
        let allowed = Buffer::Bytes(4 * many * many);
        [Buffer::Has(bodies), state(), state(), Buffer::Has(keys), film, allowed, state()]
    }

    /// The calls for that *picture*, one after the other.
    pub fn calls(&self, picture: usize) -> impl Iterator<Item = Call> + use<> {
        let stands = Call { task: Task::Stand, seconds: 0.0, picture: -1 };
        let steps = (0..STEPS).flat_map(move |step| {
            let share = (step + 1) as f64 / STEPS as f64 - 1.0;
            let seconds = ((picture as f64 + share) / FRAMES as f64) as f32;
            let kept = if step + 1 == STEPS { picture as i32 } else { -1 };
            [Task::Move, Task::Part, Task::Keep].map(|task| Call { task, seconds, picture: kept })
        });
        (picture == 0).then_some(stands).into_iter().chain(steps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_is_as_long_as_the_card_reads_it() {
        let job = Job::first_use();
        let [bodies, state, .., film, allowed, _] = job.buffers();
        assert!(matches!(bodies, Buffer::Has(own) if own.len() == 128));
        assert_eq!((state, allowed), (Buffer::Bytes(80), Buffer::Bytes(4)));
        assert_eq!((film, job.keys_of_each()), (Buffer::Bytes(96), 2));
    }

    #[test]
    fn contacts_are_optional_checked_and_separate_from_poses() {
        let job = Job::first_use();
        let poses = vec![0.0; job.film_numbers()];
        let old = Recording::new(&job, poses.clone()).unwrap();
        assert_eq!(old.contact(0, 0), None);
        let mut data = poses.clone();
        data.extend([
            1.0,
            2.0,
            3.0,
            0.0,
            4.0,
            5.0,
            6.0,
            1.0 + 127.0 + 254.0 * 256.0 + 127.0 * 65536.0,
        ]);
        let record = Recording::new(&job, data).unwrap();
        assert_eq!(record.contact(0, 0), None);
        assert_eq!(record.contact(1, 0), Some(([4.0, 5.0, 6.0], [0.0, 1.0, 0.0])));
        assert_eq!(record.contact(0, 1), None);
        assert_eq!(record.contact(usize::MAX, 0), None);
        assert_eq!(record.into_poses(), poses);
    }

    #[test]
    fn only_the_last_step_of_a_picture_is_kept() {
        let job = Job::first_use();
        let calls: Vec<Call> = job.calls(0).collect();
        assert_eq!((calls.len(), calls[0].task), (1 + 3 * STEPS, Task::Stand));
        assert_eq!(calls.iter().filter(|own| own.picture == 0).count(), 3);
        assert!(calls[18].seconds == 0.0 && job.calls(1).count() == 3 * STEPS);
    }
}
