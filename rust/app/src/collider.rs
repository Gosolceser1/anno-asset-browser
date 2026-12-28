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
        let place = |name: &CStr| unsafe { (gl.glGetUniformLocation)(self.program, name.as_ptr()) };
        let (whole, number) = (
            |name: &CStr, value: usize| unsafe { (gl.glUniform1i)(place(name), value as i32) },
            |name: &CStr, value: f64| unsafe { (gl.glUniform1f)(place(name), value as f32) },
        );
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
        if !SIGNALED.contains(&unsafe { (gl.glClientWaitSync)(fence, FLUSH, waits) }) {
            return None;
        }
        let mut film = vec![0.0_f32; bake.job.film_numbers()];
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
        unsafe {
            (self.gl.glDeleteBuffers)(bake.buffers.len() as i32, bake.buffers.as_ptr());
            if let Some(fence) = bake.fence {
                (self.gl.glDeleteSync)(fence);
            }
        }
    }
}
