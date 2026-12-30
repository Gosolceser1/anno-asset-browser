//! A building as the games draw it while it is planned, built or upgraded: the numbers of those
//! looks (u_plan in the shaders) and the lines along its edges, written after ghost.fx of each
//! game.
use crate::gl::*;
use crate::program::Program;
use crate::scene::{Settings, Value};

const VERTEX: &str = include_str!("../shaders/plan_lines.vert");
const FRAGMENT: &str = include_str!("../shaders/plan_lines.frag");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// BluePrintBody and BluePrintLines.
    Plan,
    /// BluePrintConstruction and BluePrintLinesConstruction.
    PlanComes,
    /// GhostConstructionSolid and GhostConstructionShadow.
    Built,
    /// GhostUpgrade and GhostUpgradeShadow.
    Upgraded,
    /// GhostSolid and GhostLines of Anno 1800: held over a place where it may not stand.
    Held,
}

impl Look {
    pub fn has_lines(self) -> bool {
        matches!(self, Self::Plan | Self::PlanComes | Self::Held)
    }
}

/// One moment of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planned {
    pub look: Look,
    /// 0 to 1.
    pub time: f64,
    pub color: [f32; 4],
    /// Where it stands, half its height, and half of its longest side.
    pub foot: f64,
    pub high: f64,
    pub longest: f64,
    pub clock: f64,
    /// By what a colour without light is multiplied (GetUnshadedExposureFactor of Anno 117).
    pub unshaded: f64,
    /// Which ghost.fx draws it: that of Anno 117, or that of Anno 1800.
    pub is_117: bool,
    /// Where it stands besides, x, y and z, and the radians it is turned about its middle: what one
    /// holds goes with the mouse. The walls are moved by their pieces, the lines by this.
    pub stands: [f64; 4],
}

impl Planned {
    pub fn settings(own: Option<&Self>) -> Settings {
        let four = |name: &str, own: [f32; 4]| (name.into(), Value::Floats(4, own.to_vec()));
        let Some(own) = own else { return vec![four("u_plan", [0.0; 4])] };
        let look = 1 + own.look as i32;
        let parts = [f64::from(look), own.time, own.foot, own.high].map(|own| own as f32);
        let more =
            [own.longest, own.clock, own.unshaded, f64::from(own.is_117)].map(|own| own as f32);
        let stands = own.stands.map(|own| own as f32);
        vec![
            four("u_plan", parts),
            four("u_plan_more", more),
            four("u_plan_color", own.color),
            four("u_plan_at", stands),
        ]
    }
}

/// The lines on the card.
#[derive(Default)]
pub struct PlanLines {
    made: Option<(Program, u32, u32)>,
    count: i32,
}

impl PlanLines {
    /// *lines*: both ends of each.
    pub fn take(&mut self, gl: &Gl, lines: &[[[f32; 3]; 2]]) -> Result<(), String> {
        if self.made.is_none() {
            let (program, mut array, mut buffer) = (Program::new(gl, VERTEX, FRAGMENT)?, 0, 0);
            unsafe {
                (gl.glGenVertexArrays)(1, &mut array);
                (gl.glGenBuffers)(1, &mut buffer);
                (gl.glBindVertexArray)(array);
                (gl.glBindBuffer)(ARRAY_BUFFER, buffer);
                for (at, from) in [(0, 0), (1, 12_usize)] {
                    (gl.glEnableVertexAttribArray)(at);
                    (gl.glVertexAttribPointer)(at, 3, FLOAT, 0, 24, from as *const _);
                    (gl.glVertexAttribDivisor)(at, 1);
                }
            }
            self.made = Some((program, array, buffer));
        }
        let Some((_, _, buffer)) = &self.made else { return Ok(()) };
        self.count = lines.len() as i32;
        unsafe {
            (gl.glBindBuffer)(ARRAY_BUFFER, *buffer);
            let bytes = size_of_val(lines) as isize;
            (gl.glBufferData)(ARRAY_BUFFER, bytes, lines.as_ptr().cast(), STATIC_DRAW);
            (gl.glBindBuffer)(ARRAY_BUFFER, 0);
            (gl.glBindVertexArray)(0);
        }
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// sbGhostLines2: nearer ones alone, and they leave their depth. What is held has
    /// sbGhostLines: as near ones too, and they leave none.
    pub fn draw(&mut self, gl: &Gl, settings: &Settings, look: Look) {
        let Some((program, array, _)) = self.made.as_mut().filter(|_| self.count > 0) else {
            return;
        };
        let mut spot = [0; 4];
        unsafe {
            (gl.glGetIntegerv)(VIEWPORT, spot.as_mut_ptr());
            (gl.glUseProgram)(program.id);
            program.set(gl, settings);
            program.set_one(gl, "u_tall", &Value::Floats(1, vec![spot[3] as f32]));
            let is_held = look == Look::Held;
            begin(gl, if is_held { LEQUAL as u32 } else { LESS }, !is_held);
            (gl.glDisable)(CULL_FACE);
            (gl.glBindVertexArray)(*array);
            (gl.glDrawArraysInstanced)(TRIANGLE_STRIP, 0, 4, self.count);
            (gl.glBindVertexArray)(0);
            (gl.glDepthMask)(1);
            (gl.glDepthFunc)(LESS);
            (gl.glDisable)(BLEND);
        }
    }

    pub fn forget(&mut self, gl: &Gl) {
        if let Some((program, array, buffer)) = self.made.take() {
            unsafe {
                (gl.glDeleteProgram)(program.id);
                (gl.glDeleteVertexArrays)(1, &array);
                (gl.glDeleteBuffers)(1, &buffer);
            }
        }
    }
}

/// PREMULT_ALPHA_BLEND_STATES of both games.
pub(crate) fn begin(gl: &Gl, nearer: u32, keeps_depth: bool) {
    unsafe {
        (gl.glEnable)(DEPTH_TEST);
        (gl.glDepthFunc)(nearer);
        (gl.glDepthMask)(keeps_depth.into());
        (gl.glEnable)(BLEND);
        (gl.glBlendFuncSeparate)(ONE, ONE_MINUS_SRC_ALPHA, ONE, ONE_MINUS_SRC_ALPHA);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_has_its_number_in_the_shader() {
        let own = Planned {
            look: Look::Upgraded,
            time: 0.5,
            color: [1.0; 4],
            foot: 0.0,
            high: 2.0,
            longest: 3.0,
            clock: 7.0,
            unshaded: 1.0,
            is_117: true,
            stands: [1.0, 0.0, 2.0, 0.5],
        };
        let more = |own: Planned| Planned::settings(Some(&own))[1].1.clone();
        assert_eq!(more(own), Value::Floats(4, vec![3.0, 7.0, 1.0, 1.0]));
        assert_eq!(
            more(Planned { is_117: false, ..own }),
            Value::Floats(4, vec![3.0, 7.0, 1.0, 0.0])
        );
        assert_eq!(Planned::settings(Some(&own))[0].1, Value::Floats(4, vec![4.0, 0.5, 0.0, 2.0]));
        let stands = Value::Floats(4, vec![1.0, 0.0, 2.0, 0.5]);
        assert_eq!(Planned::settings(Some(&own))[3], ("u_plan_at".into(), stands));
        assert_eq!(Planned::settings(None).len(), 1);
        let held = Planned { look: Look::Held, ..own };
        assert_eq!(Planned::settings(Some(&held))[0].1, Value::Floats(4, vec![5.0, 0.5, 0.0, 2.0]));
        assert!(Look::Held.has_lines());
    }
}
