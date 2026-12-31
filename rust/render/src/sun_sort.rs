//! The card sorts out which casters go into which part of the sun's map before it draws them, as both games do
//! (sun_sort.comp).
//!
//! The games test whole objects; here each part of the one object is tested, so more is left out. A part of a house
//! begins above the ground, and Anno 1800 adds only what is below an object: here both games add its full height.
//! For Anno 117 also by its map of cells that says where a shadow can be seen (`shadow_cells`). NOT HERE: its least
//! size (1,024 dots of the map, 0x1422a7f6e). It is asked of each mesh, a crowd as one, so from far away it leaves out
//! single people and small things: at most a tenth of the work (ANNO117-OPTIMIZATION-MAP.md 3.5, point 2).
use std::ffi::c_void;

use crate::gl::*;
use crate::program::{Begun, Program};
use crate::reach::Boxed;
use crate::scene::{Settings, Value};
use crate::shadow_cells::{Cells, Seen};
use crate::table::{Command, More};

const COMPUTE_SHADER: u32 = 0x91B9;
const STORAGE_BUFFER: u32 = 0x90D2;
const STREAM: u32 = 0x88E0;
const COMMAND_BARRIER: u32 = 0x40;
const THINGS: u32 = 4; // as in the shader
const DRAWS: u32 = 5;
const GIVEN: u32 = 7;
const COUNTS: u32 = 3;
const GROUP: u32 = 64;

/// What of the sun's map is drawn. All but the first is for a measurement alone: where its time goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Costs {
    #[default]
    All,
    /// Its corners are worked out and nothing is painted.
    Corners,
    /// The same with one triangle of each draw.
    Orders,
}

pub struct SunSort {
    program: Program,
    things: u32,
    /// The draws as they are given, and how many of them are left in each run.
    given: u32,
    pub counts: u32,
    /// What `given` holds.
    last: Vec<Command>,
    cells: Option<Cells>,
    pub costs: Costs,
    /// The lists of the picture before, for the room that they have: the Hippodrome has 24,000 things.
    pub spare: (Vec<Command>, Vec<Boxed>),
}

/// What the parts are told apart by.
pub struct Asked {
    pub parts: usize,
    pub ahead: [f64; 4],
    /// The way of the light.
    pub way: [f64; 3],
    pub overlap: f64,
    pub rise: [f64; 2],
    pub last_holds_all: bool,
    /// What the picture shows; None: the game does not ask for it.
    pub seen: Option<Seen>,
}

impl SunSort {
    pub fn new(gl: &Gl) -> Result<Self, String> {
        let text = include_str!("../shaders/sun_sort.comp");
        let program = Begun::of(gl, &[(COMPUTE_SHADER, text)]).done(gl)?;
        let mut made = [0; 3];
        unsafe { (gl.glGenBuffers)(3, made.as_mut_ptr()) };
        let [things, given, counts] = made;
        Ok(Self {
            program,
            things,
            given,
            counts,
            last: Vec::new(),
            cells: None,
            costs: Costs::All,
            spare: Default::default(),
        })
    }

    /// Of the *commands*, one for each of the *things*, put what each part needs into *draws*, which has room for all of
    /// them in each part. *begins*: where the runs begin; each stays behind its own beginning.
    pub fn sort(
        &mut self,
        gl: &Gl,
        more: &More,
        (commands, things, begins): (&[Command], &[Boxed], &[u32]),
        draws: u32,
        own: &Asked,
    ) {
        if things.is_empty() {
            return;
        }
        if own.seen.is_some() && self.cells.is_none() {
            self.cells =
                Cells::new(gl).inspect_err(|why| eprintln!("NOT FOUND shadow cells: {why}")).ok();
        }
        let seen = own.seen.as_ref().filter(|_| self.cells.is_some());
        if let Some((cells, seen)) = self.cells.as_mut().zip(seen) {
            cells.mark(gl, more, seen);
        }
        let pieces = seen.map_or(vec![0.0; 4], |own| own.pieces.concat());
        let floats = |many: u8, own: &[f64]| {
            Value::Floats(many as _, own.iter().map(|&own| own as f32).collect())
        };
        let whole = |own: usize| Value::Ints(1, vec![own as i32]);
        let settings: Settings = [
            ("u_has_cells", whole(usize::from(seen.is_some()))),
            ("u_cells", whole(seen.map_or(1, |own| own.cells as usize))),
            ("u_pieces", floats(4, &pieces)),
            ("u_count", whole(things.len())),
            ("u_parts", whole(own.parts)),
            ("u_runs", whole(begins.len())),
            ("u_ahead", floats(4, &own.ahead)),
            ("u_lowest", floats(1, &[own.way[1].abs().max(f64::from(f32::MIN_POSITIVE))])),
            (
                "u_most",
                Value::Ints(1, vec![if self.costs == Costs::Orders { 3 } else { i32::MAX }]),
            ),
            ("u_overlap", floats(1, &[own.overlap])),
            ("u_rise", floats(2, &own.rise)),
            ("u_last_holds_all", whole(usize::from(own.last_holds_all))),
        ]
        .map(|(name, value)| (name.to_owned(), value))
        .into();
        let mut counts = vec![0; own.parts * begins.len()];
        counts.extend_from_slice(begins);
        fill(gl, self.counts, &counts);
        fill(gl, self.things, things);
        if self.last != commands {
            self.last.clear();
            self.last.extend_from_slice(commands);
            fill(gl, self.given, commands);
        }
        unsafe {
            (more.glBindBufferBase)(STORAGE_BUFFER, THINGS, self.things);
            (more.glBindBufferBase)(STORAGE_BUFFER, GIVEN, self.given);
            (more.glBindBufferBase)(STORAGE_BUFFER, COUNTS, self.counts);
            (more.glBindBufferBase)(STORAGE_BUFFER, DRAWS, draws);
            (gl.glUseProgram)(self.program.id);
            self.program.set(gl, &settings);
            (more.glDispatchCompute)((things.len() as u32).div_ceil(GROUP), 1, 1);
            (more.glMemoryBarrier)(COMMAND_BARRIER);
            (more.glBindBufferBase)(STORAGE_BUFFER, DRAWS, 0);
        }
    }

    pub fn forget(&mut self, gl: &Gl) {
        self.cells.take().into_iter().for_each(|mut own| own.forget(gl));
        unsafe {
            (gl.glDeleteProgram)(self.program.id);
            (gl.glDeleteBuffers)(3, [self.things, self.given, self.counts].as_ptr());
        }
    }
}

/// The numbers of *own* into that *buffer* of the card.
fn fill<T>(gl: &Gl, buffer: u32, own: &[T]) {
    unsafe {
        (gl.glBindBuffer)(STORAGE_BUFFER, buffer);
        let bytes = size_of_val(own) as isize;
        (gl.glBufferData)(STORAGE_BUFFER, bytes, own.as_ptr().cast::<c_void>(), STREAM);
        (gl.glBindBuffer)(STORAGE_BUFFER, 0);
    }
}
