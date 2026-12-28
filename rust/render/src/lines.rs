//! Lines of one colour in front of the finished picture, for what the viewer explains: the bones.
//! The twin of _draw_lines in app/gl_viewer.py.
use std::ffi::c_void;

use crate::gl::*;
use crate::matrix::Matrix;
use crate::program::Program;
use crate::scene::Value;

const VERTEX: &str = include_str!("../shaders/lines.vert");
const FRAGMENT: &str = include_str!("../shaders/lines.frag");

#[derive(Default)]
pub struct Lines {
    made: Option<(Program, u32, u32)>,
}

impl Lines {
    /// Draw a line from each first to each second one of the *ends*. *depth*: the texture of the
    /// scene's depth, which hides what is behind it; None: all lines are in front.
    pub fn draw(
        &mut self,
        gl: &Gl,
        (projection, view): (&Matrix, &Matrix),
        ends: &[[f32; 3]],
        color: [f32; 3],
        depth: Option<u32>,
    ) -> Result<(), String> {
        let (program, array, buffer) = match &mut self.made {
            Some(own) => own,
            none => {
                let (program, mut array, mut buffer) = (Program::new(gl, VERTEX, FRAGMENT)?, 0, 0);
                unsafe {
                    (gl.glGenVertexArrays)(1, &mut array);
                    (gl.glGenBuffers)(1, &mut buffer);
                    (gl.glBindVertexArray)(array);
                    (gl.glBindBuffer)(ARRAY_BUFFER, buffer);
                    (gl.glEnableVertexAttribArray)(0);
                    (gl.glVertexAttribPointer)(0, 3, FLOAT, 0, 12, std::ptr::null());
                }
                none.insert((program, array, buffer))
            }
        };
        let floats = |own: &Matrix| Value::Matrices4(own.iter().map(|&at| at as f32).collect());
        let bytes = size_of_val(ends) as isize;
        unsafe {
            (gl.glUseProgram)(program.id);
            program.set_one(gl, "u_proj", &floats(projection));
            program.set_one(gl, "u_view", &floats(view));
            program.set_one(gl, "u_color", &Value::Floats(3, color.to_vec()));
            program.set_one(gl, "u_hides", &Value::Ints(1, vec![depth.is_some().into()]));
            if let Some(depth) = depth {
                program.set_one(gl, "u_depth", &Value::Ints(1, vec![0]));
                (gl.glActiveTexture)(TEXTURE0);
                (gl.glBindTexture)(TEXTURE_2D, depth);
            }
            (gl.glDisable)(DEPTH_TEST);
            (gl.glDisable)(BLEND);
            (gl.glBindVertexArray)(*array);
            (gl.glBindBuffer)(ARRAY_BUFFER, *buffer);
            let from: *const c_void = ends.as_ptr().cast();
            (gl.glBufferData)(ARRAY_BUFFER, bytes, from, STREAM_DRAW);
            (gl.glDrawArrays)(LINES, 0, ends.len() as i32);
            (gl.glBindVertexArray)(0);
            (gl.glEnable)(DEPTH_TEST);
        }
        Ok(())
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
