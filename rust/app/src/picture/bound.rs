//! What a model has bound to the card once and for all pictures: the lists of its lamps, where the
//! parts of its sun shadow lie, and the map of its lamp shadows (Anno 117). A second model in the
//! same picture would take the places of the first, and that one would have the shadow and the
//! lamps of the second. So each step of the second begins with its own and ends with the first's.

use anno_render::usual;

use crate::card::{address, functions};
use crate::system::Pointer;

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
}

/// Those that are drawn into and read from: what they are, and how the card is asked for them.
const FRAMEBUFFERS: [[u32; 2]; 2] = [[0x8CA9, 0x8CA6], [0x8CA8, 0x8CAA]];
const VIEWPORT: u32 = 0x0BA2;

/// Where to the card draws.
pub(super) struct Target {
    buffers: [i32; 2],
    view: [i32; 4],
}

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

    pub fn target(&self) -> Target {
        let mut own = Target { buffers: [0; 2], view: [0; 4] };
        unsafe {
            for (found, [_, asks]) in own.buffers.iter_mut().zip(FRAMEBUFFERS) {
                (self.0.glGetIntegerv)(asks, found);
            }
            (self.0.glGetIntegerv)(VIEWPORT, own.view.as_mut_ptr());
        }
        own
    }

    pub fn draws_into(&self, own: Target) {
        unsafe {
            for (buffer, [kind, _]) in own.buffers.into_iter().zip(FRAMEBUFFERS) {
                (self.0.glBindFramebuffer)(kind, buffer as u32);
            }
            let [x, y, across, down] = own.view;
            (self.0.glViewport)(x, y, across, down);
        }
    }

    /// Bind *own* again; what was bound before.
    pub fn change(&self, own: &Bound) -> Bound {
        let (before, gl) = (self.now(), &self.0);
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
