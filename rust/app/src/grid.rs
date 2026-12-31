//! Lines on the ground, until there is a model to look at: something for the camera to go round.
use crate::camera::Matrix;
use crate::card::{Card, LINES};

const LINES_EACH: i32 = 20; // to each side of the middle, one unit apart

const VERTEX: &str = "#version 330 core
layout(location = 0) in vec3 at;
uniform mat4 u_proj, u_view;
out float v_far;
void main() {
    v_far = length(at.xz);
    gl_Position = u_proj * u_view * vec4(at, 1.0);
}";
const FRAGMENT: &str = "#version 330 core
in float v_far;
out vec4 color;
void main() { color = vec4(0.62, 0.68, 0.76, 0.75 * (1.0 - smoothstep(8.0, 20.0, v_far))); }";

pub struct Grid {
    program: u32,
    corners: u32,
    count: i32,
    projection: i32,
    view: i32,
}

impl Grid {
    pub fn new(card: &Card) -> Result<Self, String> {
        let (program, end) = (card.program(VERTEX, FRAGMENT)?, LINES_EACH as f32);
        let points: Vec<f32> = (-LINES_EACH..=LINES_EACH)
            .map(|line| line as f32)
            // In two halves each: how far away it is, is reckoned at the ends and in the middle.
            .flat_map(|at| {
                [[at, -end], [at, 0.0], [at, 0.0], [at, end]]
                    .into_iter()
                    .flat_map(|[a, b]| [[a, 0.0, b], [b, 0.0, a]])
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<[f32; 3]>>()
            .chunks_exact(8)
            .flat_map(|own| [0, 2, 4, 6, 1, 3, 5, 7].map(|number| own[number]))
            .flatten()
            .collect();
        Ok(Self {
            program,
            corners: card.corners(&points, 3),
            count: points.len() as i32 / 3,
            projection: card.uniform(program, c"u_proj"),
            view: card.uniform(program, c"u_view"),
        })
    }

    pub fn draw(&self, card: &Card, projection: &Matrix, view: &Matrix) {
        let gl = &card.gl;
        gl.glUseProgram(self.program);
            for (place, matrix) in [(self.projection, projection), (self.view, view)] {
                let values = matrix.map(|value| value as f32);
                // SAFETY: the context of the Card is current on this thread; a matrix is 16 numbers.
                unsafe { (gl.glUniformMatrix4fv)(place, 1, 0, values.as_ptr()) };
            }
            gl.glBindVertexArray(self.corners);
            // SAFETY: the context of the Card is current on this thread; the buffer has *count* corners.
            unsafe { (gl.glDrawArrays)(LINES, 0, self.count) };
    }
}
