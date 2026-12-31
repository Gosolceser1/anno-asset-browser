//! Has the graphics card work out how the pieces of a show fall onto each other
//! (anno_effects::rigid_bodies), a few pictures of that film in each picture that is drawn, so
//! that none comes late: `Bake` of app/rigid_bodies.py.
use std::ffi::{CStr, c_char, c_void};
use std::ptr::null;

use anno_effects::rigid_bodies::{FILM, Job, program};

use crate::card::{Card, address, functions};
use crate::system::Pointer;

const PICTURES: usize = 4; // of the film, for each that is drawn
const LONGEST: u64 = 1_000_000_000; // nanoseconds: so long it waits at a time
const COMPUTE: u32 = 0x91B9;
const STORAGE: u32 = 0x90D2; // GL_SHADER_STORAGE_BUFFER
const COPIED: u32 = 0x88E9; // GL_DYNAMIC_READ: the program reads it
const ALL: u32 = 0xFFFF_FFFF; // GL_ALL_BARRIER_BITS
const DONE: u32 = 0x9117; // GL_SYNC_GPU_COMMANDS_COMPLETE
const FLUSH: u32 = 1; // GL_SYNC_FLUSH_COMMANDS_BIT
const SIGNALED: [u32; 2] = [0x911A, 0x911C]; // was done already, is done now

functions! { Functions:
    glUseProgram(program: u32);
    glGetUniformLocation(program: u32, name: *const c_char) -> i32;
    glUniform1i(place: i32, value: i32);
    glUniform1f(place: i32, value: f32);
    glUniform4f(place: i32, x: f32, y: f32, z: f32, w: f32);
    glGenBuffers(count: i32, found: *mut u32);
    glDeleteBuffers(count: i32, buffers: *const u32);
    glBindBuffer(kind: u32, buffer: u32);
    glBindBufferBase(kind: u32, binding: u32, buffer: u32);
    glBufferData(kind: u32, bytes: isize, data: *const c_void, how: u32);
    glGetBufferSubData(kind: u32, from: isize, bytes: isize, to: *mut c_void);
    glDispatchCompute(x: u32, y: u32, z: u32);
    glMemoryBarrier(what: u32);
    glFenceSync(when: u32, flags: u32) -> *const c_void;
    glClientWaitSync(fence: *const c_void, flags: u32, longest: u64) -> u32;
    glDeleteSync(fence: *const c_void);
}

/// The numbers that differ from call to call.
struct Places {
    what: i32,
    seconds: i32,
    picture: i32,
}

/// A film that the card works on.
struct Bake {
    job: Job,
    buffers: [u32; 7],
    /// How many pictures of it were asked for.
    picture: usize,
    /// The card is done when it has come here.
    fence: Option<*const c_void>,
}

/// The program that does it, in the thread of a Card.
pub struct Collider {
    gl: Functions,
    program: u32,
    bake: Option<Bake>,
}

impl Collider {
    /// Why it cannot: OpenGL before 4.3, say.
    pub fn new(card: &Card) -> Result<Self, String> {
        let gl = Functions::load()?;
        let program = card.program_of(&[(COMPUTE, &program())])?;
        let mut own = Self { gl, program, bake: None };
        own.begin(Job::first_use());
        own.finish();
        Ok(own)
    }

    /// Work on that *job* from now on, and no more on the one before.
    pub fn begin(&mut self, job: Job) {
        self.stop();
        let (gl, mut buffers) = (&self.gl, [0; 7]);
        // SAFETY: a Collider lives in the thread of its Card, whose context is current there. There
        // is room for as many names as are asked for, and each list is read with its own length
        // during the call.
        unsafe {
            (gl.glGenBuffers)(buffers.len() as i32, buffers.as_mut_ptr());
            for (&buffer, own) in buffers.iter().zip(job.buffers()) {
                use anno_effects::rigid_bodies::Buffer::{Bytes, Has};
                let (data, bytes) = match &own {
                    Has(data) => (data.as_ptr().cast(), data.len()),
                    Bytes(bytes) => (null(), *bytes),
                };
                (gl.glBindBuffer)(STORAGE, buffer);
                (gl.glBufferData)(STORAGE, bytes as isize, data, COPIED);
            }
            (gl.glBindBuffer)(STORAGE, 0);
        }
        self.bake = Some(Bake { job, buffers, picture: 0, fence: None });
    }

    /// What it works on.
    pub fn job(&self) -> Option<&Job> {
        self.bake.as_ref().map(|own| &own.job)
    }

    /// Whether there is a film that is not ready.
    pub fn works(&self) -> bool {
        self.bake.is_some()
    }

    /// Some more of it; the numbers of the film once it is there.
    pub fn go_on(&mut self) -> Option<Vec<f32>> {
        self.some(PICTURES);
        self.read(0)
    }

    /// All the rest of it now: the card is waited for.
    pub fn finish(&mut self) -> Option<Vec<f32>> {
        self.some(usize::MAX);
        while self.works() {
            if let Some(film) = self.read(LONGEST) {
                return Some(film);
            }
        }
        None
    }

    /// Have the card work out so many *pictures* more.
    fn some(&mut self, pictures: usize) {
        let Some(bake) = self.bake.as_mut().filter(|own| own.fence.is_none()) else { return };
        let (gl, job) = (&self.gl, &bake.job);
        let until = job.pictures().min(bake.picture.saturating_add(pictures));
        // SAFETY: as in `begin`; the name ends with a 0 and lives through the call.
        let place = |name: &CStr| unsafe { (gl.glGetUniformLocation)(self.program, name.as_ptr()) };
        let (whole, number) = (
            // SAFETY: as in `begin`; only a number is handed over.
            |name: &CStr, value: usize| unsafe { (gl.glUniform1i)(place(name), value as i32) },
            // SAFETY: as in `begin`; only a number is handed over.
            |name: &CStr, value: f64| unsafe { (gl.glUniform1f)(place(name), value as f32) },
        );
        // SAFETY: as in `begin`; only numbers are handed over, and the buffers are those that
        // `begin` made.
        unsafe {
            (gl.glUseProgram)(self.program);
            for (binding, &buffer) in (0..).zip(&bake.buffers) {
                (gl.glBindBufferBase)(STORAGE, binding, buffer);
            }
            whole(c"u_count", job.bodies.len());
            whole(c"u_keys", job.keys_of_each());
            number(c"u_ground", job.ground);
            number(c"u_pull", job.pull);
            number(c"u_end", job.ends());
            let [bends, tears, shatters, rubs] = job.holds.map(|own| own as f32);
            (gl.glUniform4f)(place(c"u_holds"), bends, tears, shatters, rubs);
            let places = Places {
                what: place(c"u_what"),
                seconds: place(c"u_seconds"),
                picture: place(c"u_frame"),
            };
            for call in (bake.picture..until).flat_map(|picture| job.calls(picture)) {
                (gl.glUniform1i)(places.what, call.task as i32);
                (gl.glUniform1f)(places.seconds, call.seconds);
                (gl.glUniform1i)(places.picture, call.picture);
                (gl.glDispatchCompute)(job.groups() as u32, 1, 1);
                (gl.glMemoryBarrier)(ALL);
            }
            for binding in 0..bake.buffers.len() as u32 {
                (gl.glBindBufferBase)(STORAGE, binding, 0);
            }
            (gl.glUseProgram)(0);
            bake.picture = until;
            if until == job.pictures() {
                bake.fence = Some((gl.glFenceSync)(DONE, 0));
            }
        }
    }

    /// The film, when the card is done within so many nanoseconds.
    fn read(&mut self, waits: u64) -> Option<Vec<f32>> {
        let (gl, bake) = (&self.gl, self.bake.as_ref()?);
        let fence = bake.fence?;
        // SAFETY: as in `begin`; the fence was made in `some` and is taken away only by `stop`.
        if !SIGNALED.contains(&unsafe { (gl.glClientWaitSync)(fence, FLUSH, waits) }) {
            return None;
        }
        let mut film = vec![0.0_f32; bake.job.film_numbers()];
        // SAFETY: as in `begin`; `film` has as many bytes as are asked for, and the buffer was made
        // with that many (`Job::film_numbers`).
        unsafe {
            (gl.glBindBuffer)(STORAGE, bake.buffers[FILM]);
            let bytes = size_of_val(film.as_slice()) as isize;
            (gl.glGetBufferSubData)(STORAGE, 0, bytes, film.as_mut_ptr().cast());
            (gl.glBindBuffer)(STORAGE, 0);
        }
        self.stop();
        Some(film)
    }

    /// Work on nothing any more.
    pub fn stop(&mut self) {
        let Some(bake) = self.bake.take() else { return };
        // SAFETY: as in `begin`; the bake was taken out, so its buffers and its fence are deleted
        // once.
        unsafe {
            (self.gl.glDeleteBuffers)(bake.buffers.len() as i32, bake.buffers.as_ptr());
            if let Some(fence) = bake.fence {
                (self.gl.glDeleteSync)(fence);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use anno_effects::rigid_bodies::{Body, EACH, KEYS};

    use super::*;
    use crate::window::{Closes, Window};

    /// How high each of the *bodies* is after so many *seconds*, half its sides 0.03, from height 2.
    fn falls(card: &Card, places: &[[f64; 3]], bodies: Vec<Body>, seconds: f64) -> Vec<f32> {
        let one = |[x, y, z]: &[f64; 3]| [*x as f32, *y as f32, *z as f32, 0.0, 0.0, 0.0, 0.0, 1.0];
        let key: Vec<f32> = places.iter().flat_map(one).collect();
        assert_eq!(key.len(), EACH * bodies.len());
        let keys = key.repeat((seconds * KEYS as f64) as usize + 2);
        let many = bodies.len();
        let holds = [0.045, 0.1, 0.3, 0.5];
        let job = Job { bodies, keys, ground: 0.0, pull: 0.95, seconds: seconds + 3.0, holds };
        let mut own = Collider::new(card).unwrap();
        own.begin(job);
        let film = own.finish().unwrap();
        let picture = (seconds * anno_effects::rigid_bodies::FRAMES as f64) as usize;
        (0..many).map(|body| film[EACH * (picture * many + body) + 1]).collect()
    }

    /// Needs a graphics card. The gable of `theatre_01` of Anno 117 stayed in the air: its four
    /// chunks turned a little, and the limit of their speed took that from the fall.
    #[test]
    #[ignore = "needs a graphics card"]
    fn chunks_that_hold_together_fall_as_fast_as_one() {
        let (tell, _told) = std::sync::mpsc::channel();
        let window = Window::open(tell, None).unwrap();
        let _closes = Closes(window.place());
        let card = Card::new(window.place()).unwrap();
        let first = Job::first_use().bodies.remove(0);
        let body = |beside, bonds| Body {
            half: [0.031, 0.032, 0.026],
            cell: [0.031, 0.032, 0.026],
            spin: [0.05, 0.02, 0.03],
            beside,
            bonds,
            ..first.clone()
        };
        let at = |x: f64, z: f64| [0.031 * x, 2.0, 0.026 * z];
        let places = [at(-1.0, -1.0), at(1.0, -1.0), at(-1.0, 1.0), at(1.0, 1.0)];
        // The sides: -x, -y, -z, +x, +y, +z.
        let four = vec![
            body([-1, -1, -1, 1, -1, 2], 0b101000),
            body([0, -1, -1, -1, -1, 3], 0b100001),
            body([-1, -1, 0, 3, -1, -1], 0b001100),
            body([2, -1, 1, -1, -1, -1], 0b000101),
        ];
        let alone = falls(&card, &places[..1], vec![body([-1; 6], 0)], 1.5)[0];
        let held = falls(&card, &places, four, 1.5);
        println!("ALONE {alone}, HELD {held:?}");
        assert!((alone - (2.0 - 0.95 * 1.125)).abs() < 0.03, "{alone}");
        assert!(held.iter().all(|own| (own - alone).abs() < 0.03), "{held:?}, alone {alone}");
    }
}
