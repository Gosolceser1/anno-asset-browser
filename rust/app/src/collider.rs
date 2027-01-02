//! Has the graphics card work out how the pieces of a show fall onto each other
//! (anno_effects::rigid_bodies), a few pictures of that film in each picture that is drawn, so
//! that none comes late: `Bake` of app/rigid_bodies.py.
use std::ffi::{CStr, c_char, c_void};
use std::ptr::null;

use anno_effects::rigid_bodies::{FILM, Job, Recording, program};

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
    pub fn go_on(&mut self) -> Option<Recording> {
        self.some(PICTURES);
        self.read(0)
    }

    /// All the rest of it now: the card is waited for.
    pub fn finish(&mut self) -> Option<Recording> {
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
    fn read(&mut self, waits: u64) -> Option<Recording> {
        let (gl, bake) = (&self.gl, self.bake.as_ref()?);
        let fence = bake.fence?;
        // SAFETY: as in `begin`; the fence was made in `some` and is taken away only by `stop`.
        if !SIGNALED.contains(&unsafe { (gl.glClientWaitSync)(fence, FLUSH, waits) }) {
            return None;
        }
        let mut film = vec![0.0_f32; bake.job.recorded_numbers()];
        // SAFETY: as in `begin`; `film` has as many bytes as are asked for, and the buffer was made
        // with that many (`Job::recorded_numbers`).
        unsafe {
            (gl.glBindBuffer)(STORAGE, bake.buffers[FILM]);
            let bytes = size_of_val(film.as_slice()) as isize;
            (gl.glGetBufferSubData)(STORAGE, 0, bytes, film.as_mut_ptr().cast());
            (gl.glBindBuffer)(STORAGE, 0);
        }
        let recording = Recording::new(&bake.job, film);
        self.stop();
        recording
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
    use anno_effects::rigid_bodies::{Body, EACH, FRAMES, KEYS};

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
        let film = own.finish().unwrap().into_poses();
        let picture = (seconds * anno_effects::rigid_bodies::FRAMES as f64) as usize;
        (0..many).map(|body| film[EACH * (picture * many + body) + 1]).collect()
    }

    /// A flat drop, a corner strike and a stone already at rest on the solver's contact plane.
    #[test]
    #[ignore = "needs a graphics card"]
    fn impacts_rebound_lose_energy_and_settle() {
        let (tell, _told) = std::sync::mpsc::channel();
        let window = Window::open(tell, None).unwrap();
        let _closes = Closes(window.place());
        let card = Card::new(window.place()).unwrap();
        let mut collider = Collider::new(&card).unwrap();
        let mut job = Job::first_use();
        job.seconds = 5.0;
        job.holds = [0.045, 0.1, 0.3, 0.5];
        let first = job.bodies[0].clone();
        job.bodies = vec![first; 3];
        let key = [
            [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0],
            [2.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.2_f32.sin(), 0.2_f32.cos()],
            [-2.0, 0.096, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0],
        ];
        job.keys = key.as_flattened().repeat(2);
        collider.begin(job);
        let recording = collider.finish().unwrap();
        let data = recording.poses();
        let poses = |body: usize| {
            data.as_chunks::<{ EACH * 3 }>().0.iter().map(move |row| &row[EACH * body..][..EACH])
        };
        let floor = 0.096;
        let heights: Vec<_> = poses(0).map(|row| row[1] - floor).collect();
        let contact = heights.iter().position(|&high| high < 0.002).unwrap();
        let (point, normal) = recording.contact(contact, 0).unwrap();
        assert_eq!(normal, [0.0, 1.0, 0.0]);
        assert_eq!(point[1], 0.0);
        assert!(point[0].abs() > 0.09 && point[2].abs() > 0.09);
        assert_eq!(recording.contact(contact - 1, 0), None);
        let peak =
            |from: usize, to: usize| heights[from..to].iter().copied().fold(0.0_f32, f32::max);
        let after = peak(contact + 2, heights.len());
        let settled = peak(heights.len() - FRAMES, heights.len());
        let tip = poses(1).map(|row| row[6].abs()).fold(1.0_f32, f32::min);
        let idle = poses(2).map(|row| (row[1] - floor).abs()).fold(0.0_f32, f32::max);
        println!("IMPACT frame={contact} rise={after} residual={settled} tilt={tip} rest={idle}");
        assert!(heights.iter().all(|high| *high >= -1e-5));
        // One gravity drop with the viewer's 0.2 restitution retains at most 4%
        // of its normal energy, allowing one recorded step of integration error.
        assert!((after / heights[0] - 0.04).abs() < 0.005);
        let apex = heights.iter().position(|&high| high == after).unwrap();
        let next = (apex..heights.len()).find(|&i| heights[i] < 0.001).unwrap();
        assert!(peak(next + 1, heights.len()) < after * 0.10);
        let cube = anno_effects::shape::Block { low: [-0.096; 3], high: [0.096; 3] };
        for row in poses(1) {
            let q = [4, 5, 6, 7].map(|axis| f64::from(row[axis]));
            assert!(f64::from(row[1]) + 1e-5 >= cube.halves(q)[1]);
        }
        assert!(idle < 1e-5 && settled < 1e-5 && tip < 0.1);

        // A free block moving into the side of an unreleased block, away from the ground.
        let mut job = Job::first_use();
        job.pull = 0.0;
        job.seconds = 1.0;
        let mut wall = job.bodies[0].clone();
        wall.free = None;
        job.bodies[0].speed[0] = 0.5;
        job.bodies.push(wall);
        let key =
            [[-0.3, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]];
        job.keys = key.as_flattened().repeat(2);
        collider.begin(job);
        let recording = collider.finish().unwrap();
        let (point, normal) = (0..FRAMES).find_map(|i| recording.contact(i, 0)).unwrap();
        assert_eq!(normal, [-1.0, 0.0, 0.0]);
        assert!((point[0] + floor as f64).abs() < 0.005 && point[1] > 0.9);
        assert!((0..FRAMES).all(|i| recording.contact(i, 1).is_none()));
    }

    #[test]
    #[ignore = "needs a graphics card and both installed games in ANNO_GAMES"]
    fn installed_buildings_strike_ground_and_stop() {
        use crate::{pieces::Pieces, plays::Picks, shelf::Shelf, show::Show};
        use anno_effects::{apart::Weapons, manner::Manner, stone};
        let games = std::env::var("ANNO_GAMES").unwrap();
        let (old, new) = games.split_once(';').unwrap();
        let (tell, _told) = std::sync::mpsc::channel();
        let window = Window::open(tell, None).unwrap();
        let _closes = Closes(window.place());
        let card = Card::new(window.place()).unwrap();
        let mut collider = Collider::new(&card).unwrap();
        let heavy = "data/graphics/buildings/production/heavy_04/heavy_04.cfg";
        let theatre = "data/base/graphics/roman/buildings/public/theatre/theatre_01.cfg";
        for (folder, file, manner, stone) in [
            (old, heavy, Manner::of_1800(Vec::new(), None), stone::OF_1800),
            (new, theatre, Manner::of_117(Vec::new()), stone::OF_117),
        ] {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let mut model = shelf.model(file, Picks::default()).unwrap();
            let pieces = Pieces::new(&mut model).unwrap();
            for name in ["Blown up", "Collapsing into a heap"] {
                let mut show =
                    Show::new(name, &pieces, [0.0, 1.0], &manner, &stone, Weapons::default())
                        .unwrap();
                let job = show.job().unwrap();
                let many = job.bodies.len();
                let free: Vec<_> = (0..many).filter(|&i| job.bodies[i].free.is_some()).collect();
                let expected = job.film_numbers();
                let extra = (job.recorded_numbers() - expected) * 4;
                let start = std::time::Instant::now();
                collider.begin(job);
                let recording = collider.finish().unwrap();
                let elapsed = start.elapsed();
                let data = recording.poses();
                assert_eq!(data.len(), expected);
                assert!(data.iter().all(|n| n.is_finite()));
                let frames = data.len() / (EACH * many);
                let pose = |frame, body| &data[(frame * many + body) * EACH..][..EACH];
                let mut hits = 0;
                let mut drift = 0.0_f32;
                let mut residuals = Vec::new();
                let mut up = 0.0_f32;
                for &body in &free {
                    for frame in 1..frames - 1 {
                        let now = pose(frame, body);
                        if now[3] > 0.1 {
                            hits += 1;
                            up = up.max((pose(frame + 1, body)[1] - now[1]) * FRAMES as f32);
                        }
                    }
                    let step = (0..3)
                        .map(|axis| {
                            (pose(frames - 1, body)[axis] - pose(frames - 2, body)[axis]).abs()
                        })
                        .fold(0.0_f32, f32::max);
                    drift = drift.max(step);
                    if step >= 0.001 {
                        residuals.push((body, step, pose(frames - 1, body)[1]));
                    }
                }
                println!(
                    "IMPACT {file} {name}: {many} bodies, {frames} frames, {hits} impulses, \
                     max upward speed {up:.5}, final step {drift:.6}, {:?}",
                    elapsed
                );
                show.filmed_falls(recording);
                let events: Vec<_> = (0..show.groups().len())
                    .flat_map(|id| show.landings(id, 0.0, show.seconds()))
                    .collect();
                let contacts: Vec<_> = events.iter().filter_map(|hit| hit.contact).collect();
                let floor = contacts
                    .iter()
                    .filter(|c| c.normal == [0.0, 1.0, 0.0] && c.point[1] == c.floor)
                    .count();
                println!(
                    "IMPACT contacts {}/{} ({floor} on ground), {extra} extra bytes",
                    contacts.len(),
                    events.len()
                );
                assert!(!contacts.is_empty());
                for c in contacts {
                    assert!(c.body < many && c.point.into_iter().all(f64::is_finite));
                    assert!((c.normal.into_iter().map(|x| x * x).sum::<f64>() - 1.0).abs() < 1e-6);
                }
                println!("RESIDUAL body, step, height: {residuals:?}");
                assert!(hits > 0);
            }
        }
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
