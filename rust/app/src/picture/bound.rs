//! What a model has bound to the card once and for all pictures: the lists of its lamps, where the
//! parts of its sun shadow lie, and the map of its lamp shadows (Anno 117). A second model in the
//! same picture would take the places of the first, and that one would have the shadow and the
//! lamps of the second. So each step of the second begins with its own and ends with the first's.

use std::time::Duration;

use anno_render::usual;

use crate::card::{address, functions};
use crate::system::Pointer;
use crate::turns::Making;

/// OURS: so much of each picture's time goes into what comes to the card while others are drawn.
/// At 160 pictures a second one has 6.2 ms.
pub(crate) const TURN: Duration = Duration::from_millis(2);

/// Something that comes to the card a little with every picture.
pub(crate) struct Makes<T> {
    work: Making<T>,
    card: Card,
    /// What it had bound when it stopped.
    bound: Bound,
    middle: Middle,
}

impl<T: 'static> Makes<T> {
    /// An error: something else is on its way.
    pub fn new(does: impl FnOnce() -> Result<T, String> + 'static) -> Result<Self, String> {
        let card = Card::new()?;
        let (bound, middle) = (card.now(), card.middle());
        Ok(Self { work: Making::begins(does)?, card, bound, middle })
    }

    /// One turn, or all that is left; the scene has its own bound to the card again afterwards.
    pub fn goes(&mut self, lasts: Option<Duration>) -> Option<Result<T, String>> {
        // The first says what is active, before the second goes through the units.
        let middle = self.card.middle();
        let before = self.card.change(&self.bound);
        self.card.goes_on(&self.middle);
        let done = match lasts {
            Some(own) => self.work.goes(own),
            None => Some(self.work.ends()),
        };
        self.middle = self.card.middle();
        self.bound = self.card.change(&before);
        self.card.goes_on(&middle);
        done
    }
}

const UNIFORM_BUFFER: u32 = 0x8A11;
const UNIFORM_BUFFER_BINDING: u32 = 0x8A28;
const TEXTURE0: u32 = 0x84C0;
const TEXTURE_2D: u32 = 0x0DE1;
const TEXTURE_BINDING_2D: u32 = 0x8069;
/// `render/src/lamps.rs` has the first three, `sun_fit::BLOCK` the last.
const PLACES: usize = 4;

functions! { Functions:
    glGetIntegeri_v(what: u32, place: u32, found: *mut i32);
    glGetIntegerv(what: u32, found: *mut i32);
    glBindBufferBase(kind: u32, place: u32, buffer: u32);
    glActiveTexture(unit: u32);
    glBindTexture(kind: u32, texture: u32);
    glBindFramebuffer(kind: u32, buffer: u32);
    glViewport(x: i32, y: i32, across: i32, down: i32);
    glUseProgram(program: u32);
    glBindVertexArray(array: u32);
    glBindBuffer(kind: u32, buffer: u32);
}

/// Those that are drawn into and read from: what they are, and how the card is asked for them.
const FRAMEBUFFERS: [[u32; 2]; 2] = [[0x8CA9, 0x8CA6], [0x8CA8, 0x8CAA]];
const VIEWPORT: u32 = 0x0BA2;

/// Where to the card draws.
pub(super) struct Target {
    buffers: [i32; 2],
    view: [i32; 4],
}

/// What a work has bound that is stopped in its middle (`turns`), or a picture that goes on then:
/// the program, the picture of each kind in the unit that is active, and the buffers.
pub(super) struct Middle {
    unit: i32,
    program: i32,
    array: i32,
    textures: [i32; 5],
    buffers: [i32; 4],
    into: Target,
}

const ACTIVE_TEXTURE: u32 = 0x84E0;
const CURRENT_PROGRAM: u32 = 0x8B8D;
const ARRAY_BINDING: u32 = 0x85B5;
/// What they are, and how the card is asked for them: flat, a cube, layers, a volume, a buffer.
const TEXTURES: [[u32; 2]; 5] = [
    [TEXTURE_2D, TEXTURE_BINDING_2D],
    [0x8513, 0x8514],
    [0x8C1A, 0x8C1D],
    [0x806F, 0x806A],
    [0x8C2A, 0x8C2C],
];
/// The same: corners, what is copied to a picture, that of a picture, settings. The list of the
/// corners goes with the array.
const BUFFERS: [[u32; 2]; 4] =
    [[0x8892, 0x8894], [0x88EC, 0x88EF], [0x8C2A, 0x8C2A], [UNIFORM_BUFFER, 0x8A28]];

pub(super) struct Card(Functions);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Bound {
    buffers: [u32; PLACES],
    lamp_shadows: u32,
}

impl Card {
    pub fn new() -> Result<Self, String> {
        Functions::load().map(Self)
    }

    /// What is bound now.
    pub fn now(&self) -> Bound {
        let mut found = Bound::default();
        let gl = &self.0;
        let one = |ask: &dyn Fn(*mut i32)| {
            let mut own = 0;
            ask(&mut own);
            own as u32
        };
        // SAFETY: the functions are those of the context that is current in this thread; each
        // question asked here is answered with one number, for which there is room.
        unsafe {
            for (place, own) in (0..).zip(&mut found.buffers) {
                *own = one(&|to| (gl.glGetIntegeri_v)(UNIFORM_BUFFER_BINDING, place, to));
            }
            if let Some(unit) = usual::unit("u_lamp_atlas") {
                (gl.glActiveTexture)(TEXTURE0 + unit);
                found.lamp_shadows = one(&|to| (gl.glGetIntegerv)(TEXTURE_BINDING_2D, to));
                (gl.glActiveTexture)(TEXTURE0);
            }
        }
        found
    }

    /// All of that, to begin with; `goes_on` binds it again.
    pub fn middle(&self) -> Middle {
        let one = |asks: u32| {
            let mut own = 0;
            // SAFETY: the functions are those of the context that is current in this thread; each
            // of these questions is answered with one number, for which there is room.
            unsafe { (self.0.glGetIntegerv)(asks, &mut own) };
            own
        };
        Middle {
            unit: one(ACTIVE_TEXTURE),
            program: one(CURRENT_PROGRAM),
            array: one(ARRAY_BINDING),
            textures: TEXTURES.map(|own| one(own[1])),
            buffers: BUFFERS.map(|own| one(own[1])),
            into: self.target(),
        }
    }

    pub fn goes_on(&self, own: &Middle) {
        let gl = &self.0;
        self.draws_into(&own.into);
        // SAFETY: the functions are those of the context that is current in this thread; only
        // numbers are handed over, as the card gave them in `middle`.
        unsafe {
            (gl.glActiveTexture)(own.unit as u32);
            (gl.glUseProgram)(own.program as u32);
            (gl.glBindVertexArray)(own.array as u32);
            for (&texture, [kind, _]) in own.textures.iter().zip(TEXTURES) {
                (gl.glBindTexture)(kind, texture as u32);
            }
            for (&buffer, [kind, _]) in own.buffers.iter().zip(BUFFERS) {
                (gl.glBindBuffer)(kind, buffer as u32);
            }
        }
    }

    pub fn target(&self) -> Target {
        let mut own = Target { buffers: [0; 2], view: [0; 4] };
        // SAFETY: the functions are those of the context that is current in this thread; a frame
        // buffer is one number, and the view four, for which `view` has room.
        unsafe {
            for (found, [_, asks]) in own.buffers.iter_mut().zip(FRAMEBUFFERS) {
                (self.0.glGetIntegerv)(asks, found);
            }
            (self.0.glGetIntegerv)(VIEWPORT, own.view.as_mut_ptr());
        }
        own
    }

    pub fn draws_into(&self, own: &Target) {
        // SAFETY: the functions are those of the context that is current in this thread; only
        // numbers are handed over.
        unsafe {
            for (&buffer, [kind, _]) in own.buffers.iter().zip(FRAMEBUFFERS) {
                (self.0.glBindFramebuffer)(kind, buffer as u32);
            }
            let [x, y, across, down] = own.view;
            (self.0.glViewport)(x, y, across, down);
        }
    }

    /// Bind *own* again; what was bound before.
    pub fn change(&self, own: &Bound) -> Bound {
        let (before, gl) = (self.now(), &self.0);
        // SAFETY: the functions are those of the context that is current in this thread; only
        // numbers are handed over.
        unsafe {
            for (place, &buffer) in (0..).zip(&own.buffers) {
                (gl.glBindBufferBase)(UNIFORM_BUFFER, place, buffer);
            }
            if let Some(unit) = usual::unit("u_lamp_atlas") {
                (gl.glActiveTexture)(TEXTURE0 + unit);
                (gl.glBindTexture)(TEXTURE_2D, own.lamp_shadows);
                (gl.glActiveTexture)(TEXTURE0);
            }
        }
        before
    }
}
