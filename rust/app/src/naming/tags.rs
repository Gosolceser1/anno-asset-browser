//! A name as a small picture, drawn by Windows, and how that comes into the 3D picture: the names
//! are part of it, or they would come to the screen a moment after it and wobble against their
//! lines. app/name_tag.py and app/gl_name_tags.py.
use std::collections::HashMap;
use std::ptr::null_mut;

use anno_render::gl::*;
use anno_render::program::Program;
use anno_render::scene::Value;

use super::Look;
use crate::desk::look::{Font, Letters};
use crate::system::*;

const PAD: [i32; 2] = [4, 1]; // around the text, in pixels
const LONGEST: usize = 30; // characters beside the model; the card has the whole name
const ONE_LINE: u32 = 0x20 | 0x100 | 0x800; // DT_SINGLELINE, DT_NOCLIP, DT_NOPREFIX
const VERTEX: &str = "#version 330 core
uniform vec4 u_place;       // left, top, width, height in pixels from the top left
uniform vec2 u_picture;
out vec2 v_at;
void main() {
    v_at = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    vec2 at = (u_place.xy + v_at * u_place.zw) / u_picture;
    gl_Position = vec4(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0, 0.0, 1.0);
}
";
const FRAGMENT: &str = "#version 330 core
uniform sampler2D u_tag;
in vec2 v_at;
layout(location = 0) out vec4 o_color;
void main() { o_color = vec4(texture(u_tag, v_at).rgb, 1.0); }
";

/// Too long a name without what is before its last word: that one says what it is ("roof"), the
/// first ones which one.
pub fn shortened(text: &str) -> String {
    let length = |own: &str| own.chars().count();
    let first = |own: &str, many: usize| own.chars().take(many).collect::<String>();
    if length(text) <= LONGEST {
        return text.to_owned();
    }
    match text.rsplit_once(' ').filter(|own| !own.0.is_empty() && length(own.1) <= LONGEST / 2) {
        Some((before, last)) => {
            format!("{}… {last}", first(before, LONGEST - 2 - length(last)).trim_end())
        }
        None => first(text, LONGEST - 1).trim_end_matches([' ', '…']).to_owned() + "…",
    }
}

/// What draws the names, in one look.
pub struct Tags {
    look: Look,
    letters: Letters,
    made: Option<(Program, u32)>,
    /// Of each text, and whether it stands out, its texture.
    textures: HashMap<(String, bool), u32>,
}

/// A name at its place, and whether it stands out.
pub struct Tag<'a> {
    pub text: &'a str,
    pub place: [f64; 2],
    pub is_marked: bool,
}

impl Tags {
    pub fn new(look: Look) -> Self {
        let letters = Letters::new(look.dpi, look.is_larger);
        Self { look, letters, made: None, textures: HashMap::new() }
    }

    pub fn look(&self) -> Look {
        self.look
    }

    /// How large the picture of *text* is.
    pub fn size(&self, text: &str) -> [i32; 2] {
        let wide = self.letters.wide(&shortened(text), Font::Usual);
        [wide + 2 * PAD[0], self.letters.line + 2 * PAD[1]]
    }

    /// Its pixels: red, green, blue and one unused, the upper row first.
    fn pixels(&self, text: &str, is_marked: bool) -> Option<Vec<u8>> {
        let [wide, high] = self.size(text);
        let [ink, paper] = if is_marked { self.look.marked } else { self.look.usual };
        let head = BitmapHead {
            size: size_of::<BitmapHead>() as u32,
            wide,
            high: -high, // the first line is the upper one
            planes: 1,
            bits: 32,
            ..BitmapHead::default()
        };
        let letters = crate::system::wide(&shortened(text));
        let mut bits = null_mut();
        let many = (wide * high * 4) as usize;
        let whole = Rect { left: 0, top: 0, right: wide, bottom: high };
        let mut place = Rect { left: PAD[0], top: PAD[1], ..whole };
        // SAFETY: the picture has *many* bytes, and they are copied before it is given back.
        let mut found = unsafe {
            let device = CreateCompatibleDC(null_mut());
            let picture = CreateDIBSection(device, &head, 0, &mut bits, null_mut(), 0);
            if picture.is_null() || bits.is_null() {
                DeleteDC(device);
                return None;
            }
            let before =
                [picture, self.letters.font(Font::Usual)].map(|own| SelectObject(device, own));
            let brush = CreateSolidBrush(paper);
            FillRect(device, &raw const whole, brush);
            SetTextColor(device, ink);
            SetBkColor(device, paper);
            DrawTextW(device, letters.as_ptr(), -1, &mut place, ONE_LINE);
            GdiFlush();
            let found = std::slice::from_raw_parts(bits.cast::<u8>(), many).to_vec();
            before.into_iter().for_each(|own| {
                SelectObject(device, own);
            });
            DeleteObject(brush);
            DeleteObject(picture);
            DeleteDC(device);
            found
        };
        found.as_chunks_mut::<4>().0.iter_mut().for_each(|own| own.swap(0, 2));
        Some(found)
    }

    fn texture(&mut self, gl: &Gl, own: &Tag) -> Option<u32> {
        let key = (own.text.to_owned(), own.is_marked);
        if let Some(&own) = self.textures.get(&key) {
            return Some(own);
        }
        let ([wide, high], pixels) = (self.size(own.text), self.pixels(own.text, own.is_marked)?);
        let mut texture = 0;
        // SAFETY: the caller has the context of *gl* in this thread; *pixels* are wide * high of four bytes.
        unsafe {
            (gl.glGenTextures)(1, &mut texture);
            (gl.glBindTexture)(TEXTURE_2D, texture);
            let from = pixels.as_ptr().cast();
            (gl.glTexImage2D)(TEXTURE_2D, 0, RGBA8, wide, high, 0, RGBA, UNSIGNED_BYTE, from);
            for which in [TEXTURE_MIN_FILTER, TEXTURE_MAG_FILTER] {
                (gl.glTexParameteri)(TEXTURE_2D, which, NEAREST);
            }
        }
        self.textures.insert(key, texture);
        Some(texture)
    }

    /// Draw *tags* over the finished picture of that *size*.
    pub fn draw(&mut self, gl: &Gl, tags: &[Tag], size: [i32; 2]) -> Result<(), String> {
        let found: Vec<_> = tags.iter().map(|own| self.texture(gl, own)).collect();
        let (mut program, array) = match self.made.take() {
            Some(own) => own,
            None => {
                let mut array = 0;
                // SAFETY: the caller has the context of *gl* in this thread; one number is asked for.
                unsafe { (gl.glGenVertexArrays)(1, &mut array) };
                (Program::new(gl, VERTEX, FRAGMENT)?, array)
            }
        };
        // SAFETY: as above; the program and the array were made in this context.
        unsafe {
            (gl.glDisable)(DEPTH_TEST);
            (gl.glDisable)(BLEND);
            (gl.glUseProgram)(program.id);
            (gl.glBindVertexArray)(array);
            (gl.glActiveTexture)(TEXTURE0);
        }
        program.set_one(gl, "u_tag", &Value::Ints(1, vec![0]));
        program.set_one(gl, "u_picture", &Value::Floats(2, size.map(|own| own as f32).to_vec()));
        for (own, texture) in tags.iter().zip(found) {
            let Some(texture) = texture else { continue };
            let ([left, top], [wide, high]) = (own.place, self.size(own.text));
            let place = vec![left as f32, top as f32, wide as f32, high as f32];
            program.set_one(gl, "u_place", &Value::Floats(4, place));
            // SAFETY: as above; the shader makes its four corners itself, no buffer is read.
            unsafe {
                (gl.glBindTexture)(TEXTURE_2D, texture);
                (gl.glDrawArrays)(TRIANGLE_STRIP, 0, 4);
            }
        }
        // SAFETY: as above.
        unsafe {
            (gl.glBindTexture)(TEXTURE_2D, 0);
            (gl.glBindVertexArray)(0);
            (gl.glEnable)(DEPTH_TEST);
        }
        self.made = Some((program, array));
        // Those of names that are gone are given back.
        self.textures.retain(|(text, is_marked), texture| {
            let stays = tags.iter().any(|own| own.text == text && own.is_marked == *is_marked);
            if !stays {
                // SAFETY: as above; it is one of ours, and `retain` forgets it now.
                unsafe { (gl.glDeleteTextures)(1, &*texture) };
            }
            stays
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_name_keeps_its_last_word() {
        assert_eq!(shortened("1 · wall"), "1 · wall");
        let said = shortened("a very long name of the northern wall roof");
        assert_eq!(said, "a very long name of the… roof");
        assert_eq!(shortened(&"x".repeat(40)), "x".repeat(29) + "…");
    }
}
