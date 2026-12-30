//! The functions of OpenGL that drawing needs.
use std::ffi::{c_char, c_void};

pub const NONE: u32 = 0;
pub const LINES: u32 = 1;
pub const TRIANGLES: u32 = 4;
pub const TRIANGLE_STRIP: u32 = 5;
pub const DEPTH_BUFFER_BIT: u32 = 0x100;
pub const ALWAYS: u32 = 0x207;
pub const COLOR_BUFFER_BIT: u32 = 0x4000;
pub const RED: u32 = 0x1903;
pub const RGB: u32 = 0x1907;
pub const RGB9_E5: i32 = 0x8C3D;
pub const RGB8: i32 = 0x8051;
pub const RGB16F: i32 = 0x881B;
pub const RGB32F: i32 = 0x8815;
pub const TEXTURE_3D: u32 = 0x806F;
pub const WRAP_R: u32 = 0x8072;
pub const UNSIGNED_INT_5_9_9_9: u32 = 0x8C3E;
pub const BASE_LEVEL: u32 = 0x813C;
pub const R8: i32 = 0x8229;
pub const SWIZZLE_R: u32 = 0x8E42; // G, B and A follow
pub const LEQUAL: i32 = 0x203;
pub const VIEWPORT: u32 = 0xBA2;
pub const DEPTH_COMPONENT: u32 = 0x1902;
pub const DEPTH24: i32 = 0x81A6;
pub const COMPARE_MODE: u32 = 0x884C;
pub const COMPARE_FUNC: u32 = 0x884D;
pub const COMPARE_REF_TO_TEXTURE: i32 = 0x884E;
pub const FRAMEBUFFER_BINDING: u32 = 0x8CA6;
pub const FRAMEBUFFER_COMPLETE: u32 = 0x8CD5;
pub const DEPTH_PLACE: u32 = 0x8D00;
pub const READ_FRAMEBUFFER: u32 = 0x8CA8;
pub const DRAW_FRAMEBUFFER: u32 = 0x8CA9;
pub const COLOR_PLACE: u32 = 0x8CE0;
pub const FRAMEBUFFER: u32 = 0x8D40;
pub const ONE: u32 = 1;
pub const LESS: u32 = 0x201;
pub const EQUAL: u32 = 0x202;
pub const DST_COLOR: u32 = 0x306;
pub const SRC_ALPHA: u32 = 0x302;
pub const ONE_MINUS_SRC_ALPHA: u32 = 0x303;
pub const ONE_MINUS_SRC1_ALPHA: u32 = 0x88FB;
pub const CULL_FACE: u32 = 0xB44;
pub const CLOCKWISE: u32 = 0x900; // GL_CW
pub const COUNTER_CLOCKWISE: u32 = 0x901;
pub const DEPTH_TEST: u32 = 0xB71;
pub const RASTERIZER_DISCARD: u32 = 0x8C89;
pub const BLEND: u32 = 0xBE2;
pub const TEXTURE_2D: u32 = 0xDE1;
pub const TEXTURE_2D_SAMPLES: u32 = 0x9100;
pub const MAX_SAMPLES: u32 = 0x8D57;
pub const RGBA: u32 = 0x1908;
pub const RG: u32 = 0x8227;
pub const NEAREST: i32 = 0x2600;
pub const LINEAR: i32 = 0x2601;
pub const LINEAR_MIPMAP_LINEAR: i32 = 0x2703;
pub const REPEAT: i32 = 0x2901;
pub const CLAMP_TO_EDGE: i32 = 0x812F;
pub const WRAP_S: u32 = 0x2802;
pub const WRAP_T: u32 = 0x2803;
pub const MAX_LEVEL: u32 = 0x813D;
pub const UNPACK_ALIGNMENT: u32 = 0xCF5;
pub const ANISOTROPY: u32 = 0x84FE;
pub const MAX_ANISOTROPY: u32 = 0x84FF;
pub const RGBA8: i32 = 0x8058;
pub const RGBA16F: i32 = 0x881A;
pub const RGB10_A2: i32 = 0x8059;
pub const R11F_G11F_B10F: i32 = 0x8C3A;
pub const R16F: i32 = 0x822D;
pub const RG16F: i32 = 0x822F;
pub const HALF_FLOAT: u32 = 0x140B;
pub const TEXTURE_MAG_FILTER: u32 = 0x2800;
pub const TEXTURE_MIN_FILTER: u32 = 0x2801;
pub const POLYGON_OFFSET_FILL: u32 = 0x8037;
pub const POLYGON_OFFSET_LINE: u32 = 0x2A02;
pub const FRONT_AND_BACK: u32 = 0x0408;
pub const LINE: u32 = 0x1B01;
pub const FILL: u32 = 0x1B02;
pub const RGBA32F: i32 = 0x8814;
pub const R32F: i32 = 0x822E;
pub const UNSIGNED_BYTE: u32 = 0x1401;
pub const UNSIGNED_INT: u32 = 0x1405;
pub const FLOAT: u32 = 0x1406;
pub const TEXTURE0: u32 = 0x84C0;
pub const ARRAY_BUFFER: u32 = 0x8892;
pub const ELEMENT_BUFFER: u32 = 0x8893;
pub const STORAGE_BUFFER: u32 = 0x90D2;
pub const INDIRECT_BUFFER: u32 = 0x8F3F;
pub const PARAMETER_BUFFER: u32 = 0x80EE;
pub const STATIC_DRAW: u32 = 0x88E4;
pub const STREAM_DRAW: u32 = 0x88E0;
pub const STREAM_READ: u32 = 0x88E1;
pub const PIXEL_PACK_BUFFER: u32 = 0x88EB;
pub const COMMANDS_COMPLETE: u32 = 0x9117;
pub const ALREADY_SIGNALED: u32 = 0x911A;
pub const CONDITION_SATISFIED: u32 = 0x911C;
pub const FRAGMENT_SHADER: u32 = 0x8B30;
pub const VERTEX_SHADER: u32 = 0x8B31;
pub const COMPILE_STATUS: u32 = 0x8B81;
pub const LINK_STATUS: u32 = 0x8B82;
/// KHR_parallel_shader_compile: whether the driver is through with a program.
pub const COMPLETION_STATUS: u32 = 0x91B1;
pub const ACTIVE_UNIFORMS: u32 = 0x8B86;

/// Where the driver has the function of that name; null: it has none.
pub type Loader<'a> = &'a dyn Fn(&str) -> *const c_void;

macro_rules! functions {
    ($($name:ident($($own:ident: $kind:ty),*) $(-> $gives:ty)?;)*) => {
        #[allow(non_snake_case)]
        pub struct Gl { $(pub $name: unsafe extern "system" fn($($kind),*) $(-> $gives)?,)* }

        impl Gl {
            /// All functions, or the name of the first that is missing.
            ///
            /// # Safety
            /// *find* gives the functions of the context that is current, and it stays current
            /// in this thread while they are used.
            pub unsafe fn load(find: Loader) -> Result<Self, String> {
                Ok(Self { $($name: {
                    let there = find(stringify!($name));
                    if there.is_null() {
                        return Err(format!("OpenGL has no {}", stringify!($name)));
                    }
                    // The driver's function has this shape: glcorearb.h.
                    unsafe { std::mem::transmute::<
                        *const c_void, unsafe extern "system" fn($($kind),*) $(-> $gives)?>(there) }
                },)* })
            }
        }
    };
}

functions! {
    glActiveTexture(unit: u32);
    glAttachShader(program: u32, shader: u32);
    glBindBuffer(kind: u32, buffer: u32);
    glBindBufferBase(kind: u32, place: u32, buffer: u32);
    glBindFramebuffer(kind: u32, buffer: u32);
    glBindTexture(kind: u32, texture: u32);
    glBindVertexArray(array: u32);
    glBlendFuncSeparate(from: u32, onto: u32, from_alpha: u32, onto_alpha: u32);
    glBlitFramebuffer(left: i32, low: i32, right: i32, high: i32, to_left: i32, to_low: i32,
        to_right: i32, to_high: i32, what: u32, how: u32);
    glBufferData(kind: u32, bytes: isize, data: *const c_void, how: u32);
    glBufferSubData(kind: u32, from: isize, bytes: isize, data: *const c_void);
    glCheckFramebufferStatus(kind: u32) -> u32;
    glClear(what: u32);
    glClearColor(red: f32, green: f32, blue: f32, cover: f32);
    glClientWaitSync(fence: *const c_void, how: u32, nanoseconds: u64) -> u32;
    glCompileShader(shader: u32);
    glCompressedTexImage2D(kind: u32, level: i32, inside: u32, across: i32, down: i32, edge: i32,
        bytes: i32, blocks: *const c_void);
    glCompressedTexImage3D(kind: u32, level: i32, inside: u32, across: i32, down: i32, deep: i32,
        edge: i32, bytes: i32, blocks: *const c_void);
    glCreateProgram() -> u32;
    glCreateShader(kind: u32) -> u32;
    glDeleteBuffers(count: i32, buffers: *const u32);
    glDeleteFramebuffers(count: i32, buffers: *const u32);
    glDeleteProgram(program: u32);
    glDeleteShader(shader: u32);
    glDeleteSync(fence: *const c_void);
    glDeleteTextures(count: i32, textures: *const u32);
    glDeleteVertexArrays(count: i32, arrays: *const u32);
    glDepthFunc(how: u32);
    glDepthMask(on: u8);
    glDisable(what: u32);
    glDrawArrays(how: u32, first: i32, count: i32);
    glDrawArraysInstanced(how: u32, first: i32, count: i32, copies: i32);
    glDrawArraysInstancedBaseInstance(how: u32, first: i32, count: i32, copies: i32, from: u32);
    glDrawBuffer(which: u32);
    glDrawBuffers(count: i32, places: *const u32);
    glFrontFace(way: u32);
    glClearDepth(depth: f64);
    glScissor(x: i32, y: i32, wide: i32, high: i32);
    glColorMaski(which: u32, red: u8, green: u8, blue: u8, alpha: u8);
    glPatchParameteri(what: u32, value: i32);
    glGenSamplers(count: i32, samplers: *mut u32);
    glDeleteSamplers(count: i32, samplers: *const u32);
    glPixelStorei(what: u32, value: i32);
    glSamplerParameteri(sampler: u32, what: u32, value: i32);
    glBindSampler(unit: u32, sampler: u32);
    glDrawElements(how: u32, count: i32, kind: u32, first: *const c_void);
    glDrawElementsInstancedBaseInstance(how: u32, count: i32, kind: u32, first: *const c_void,
        copies: i32, from: u32);
    glEnable(what: u32);
    glEnableVertexAttribArray(number: u32);
    glFenceSync(when: u32, how: u32) -> *const c_void;
    glFlush();
    glFramebufferTexture2D(kind: u32, place: u32, what: u32, texture: u32, level: i32);
    glFramebufferTextureLayer(kind: u32, place: u32, texture: u32, level: i32, layer: i32);
    glGenBuffers(count: i32, found: *mut u32);
    glGenFramebuffers(count: i32, found: *mut u32);
    glGenTextures(count: i32, found: *mut u32);
    glGenVertexArrays(count: i32, found: *mut u32);
    glGenerateMipmap(kind: u32);
    glGetActiveUniform(program: u32, number: u32, room: i32, length: *mut i32, size: *mut i32,
        kind: *mut u32, name: *mut c_char);
    glGetBufferSubData(kind: u32, from: isize, bytes: isize, found: *mut c_void);
    glGetFloatv(what: u32, found: *mut f32);
    glGetIntegerv(what: u32, found: *mut i32);
    glGetProgramInfoLog(program: u32, room: i32, length: *mut i32, text: *mut c_char);
    glGetProgramiv(program: u32, what: u32, found: *mut i32);
    glGetShaderInfoLog(shader: u32, room: i32, length: *mut i32, text: *mut c_char);
    glGetShaderiv(shader: u32, what: u32, found: *mut i32);
    glGetUniformBlockIndex(program: u32, name: *const c_char) -> u32;
    glGetUniformLocation(program: u32, name: *const c_char) -> i32;
    glLinkProgram(program: u32);
    glMultiDrawElements(how: u32, counts: *const i32, kind: u32, firsts: *const *const c_void,
        many: i32);
    glPolygonMode(faces: u32, how: u32);
    glPolygonOffset(slope: f32, steps: f32);
    glReadBuffer(which: u32);
    glReadPixels(x: i32, y: i32, across: i32, down: i32, form: u32, numbers: u32,
        pixels: *mut c_void);
    glShaderSource(shader: u32, count: i32, texts: *const *const c_char, lengths: *const i32);
    glTexImage2D(kind: u32, level: i32, inside: i32, across: i32, down: i32, edge: i32, form: u32,
        numbers: u32, pixels: *const c_void);
    glTexImage3D(kind: u32, level: i32, inside: i32, across: i32, down: i32, deep: i32,
        edge: i32, given: u32, sort: u32, data: *const c_void);
    glTexImage2DMultisample(kind: u32, samples: i32, inside: u32, across: i32, down: i32,
        same_places: u8);
    glTexParameterf(kind: u32, what: u32, value: f32);
    glTexParameteri(kind: u32, what: u32, value: i32);
    glTexSubImage2D(kind: u32, level: i32, x: i32, y: i32, across: i32, down: i32, form: u32,
        numbers: u32, pixels: *const c_void);
    glUniform1fv(place: i32, count: i32, values: *const f32);
    glUniform1iv(place: i32, count: i32, values: *const i32);
    glUniform2fv(place: i32, count: i32, values: *const f32);
    glUniform2iv(place: i32, count: i32, values: *const i32);
    glUniform3fv(place: i32, count: i32, values: *const f32);
    glUniform3iv(place: i32, count: i32, values: *const i32);
    glUniform4fv(place: i32, count: i32, values: *const f32);
    glUniform4uiv(place: i32, count: i32, values: *const u32);
    glUniformMatrix3fv(place: i32, count: i32, turned: u8, values: *const f32);
    glUniformMatrix4fv(place: i32, count: i32, turned: u8, values: *const f32);
    glUniformBlockBinding(program: u32, block: u32, place: u32);
    glUseProgram(program: u32);
    glVertexAttrib4f(number: u32, x: f32, y: f32, z: f32, w: f32);
    glVertexAttribDivisor(number: u32, copies: u32);
    glVertexAttribPointer(
        number: u32, parts: i32, kind: u32, even: u8, step: i32, at: *const c_void);
    glViewport(x: i32, y: i32, across: i32, down: i32);
}
