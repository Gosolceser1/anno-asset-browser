//! The map of the sun's shadow, drawn by the graphics card in a window that nobody sees: which side of a
//! face casts one.
//! That map stands on its head, so a slip here leaves out the wrong side, and of closed walls one would
//! hardly see it.
use anno_render::gl::{FRAMEBUFFER, Gl, TEXTURE_2D};
use anno_render::matrix::{Matrix, look_along, times};
use anno_render::renderer::{Frame, Renderer};
use anno_render::scene::{Block, Caster, Corners, Material, Settings};
use anno_render::split::{Own, Split};
use anno_render::sun::Shining;
use anno_render::sun_box::ShadowRules;
use anno_render::sun_parts::{Camera, Cut, Noise};

use crate::card::address;

const SIZE: i32 = 64; // texels of the map across and down
const DEPTH: u32 = 0x1902; // the words of glcorearb.h
const DEPTH_PLACE: u32 = 0x8D00;
const FLOAT: u32 = 0x1406;

/// A square that lies flat and looks up or down.
fn square(looks_up: bool) -> Vec<f32> {
    // From above these go round against the clock.
    let around = [[-1.0, 1.0], [1.0, 1.0], [1.0, -1.0], [-1.0, -1.0]];
    let (order, side) =
        if looks_up { ([0, 1, 2, 0, 2, 3], 1.0) } else { ([0, 2, 1, 0, 3, 2], -1.0) };
    let corner = |at: usize| [around[at][0], 0.0, around[at][1], 0.5, 0.5, 0.0, side, 0.0];
    order.into_iter().flat_map(corner).collect()
}

/// Rules that belong to no game: one part that holds all.
fn cut() -> Cut {
    let split = Split {
        map_size: SIZE,
        most: 1,
        step: 0.3,
        one: 1.0,
        look_range: 1.2,
        look_power: 2.0,
        half: 0.5,
        farthest: 300.0,
        overlap: 1.1,
        is_mixed: false,
        unused: 9999.0,
        nearest: 1.0,
        empty_depth: 0.99,
        plane_limit: 0.01,
        margin: 5.0,
        cells: None,
        own: Own::Anno1800 { count: 4, part: 0, factor: 0.7 },
    };
    let noise = Noise::new([1, 1], &[0]).unwrap();
    Cut { split, glide: None, noise, rise: Some([0.0, 0.0]) }
}

/// From two metres behind the middle of the world to 50 metres ahead.
fn camera() -> Camera {
    let mut away: Matrix = std::array::from_fn(|at| f64::from(u8::from(at % 5 == 0)));
    away[14] = -8.0; // so far behind the middle
    let view = times(&away, &look_along([0.3, -0.8, 0.5], [0.0, 1.0, 0.0]));
    let (near, far) = (1.0, 50.0);
    let mut projection = [0.0; 16];
    (projection[0], projection[5]) = (2.0, 2.0);
    projection[10] = -(far + near) / (far - near);
    projection[11] = -1.0;
    projection[14] = -2.0 * far * near / (far - near);
    Camera { projection, view, size: [SIZE; 2] }
}

/// How many texels of a map something was drawn into.
fn drawn(gl: &Gl, map: u32) -> usize {
    let (before, mut buffer) = (gl.bound_frame(), 0);
    let mut found = vec![0.0f32; (SIZE * SIZE) as usize];
    gl.makes_frame(&mut buffer);
    gl.glBindFramebuffer(FRAMEBUFFER, buffer);
    gl.glFramebufferTexture2D(FRAMEBUFFER, DEPTH_PLACE, TEXTURE_2D, map, 0);
    // SAFETY: the context of the Card is current on this thread; the list has a float for each texel.
    unsafe { (gl.glReadPixels)(0, 0, SIZE, SIZE, DEPTH, FLOAT, found.as_mut_ptr().cast()) };
    gl.glBindFramebuffer(FRAMEBUFFER, before);
    gl.deletes_frame(buffer);
    // The box of the map goes to whole metres, and the square is turned in it: this texel is empty.
    let empty = found[0];
    found.iter().filter(|&&own| own != empty).count()
}

/// How much a square casts into the map. None: this card draws without the table; then all cast with
/// both sides. The context of a card has to be current.
fn casts(looks_up: bool, front_only: bool, casts_backs: bool) -> Option<usize> {
    let find = |name: &str| address(name).map_or(std::ptr::null(), |own| own.cast());
    // SAFETY: as the function asks: the context of a card is current.
    let mut own = unsafe { Renderer::new(&find) }.unwrap();
    let numbers = square(looks_up);
    let first_like: Vec<u32> = (0..6).collect();
    let corners = Corners {
        skinned: false,
        numbers: &numbers,
        first_like: &first_like,
        more: &[],
        copies: &[],
    };
    let block = Block { material: 0, corners: 0..6, copies: None, middle: [0.0; 3] };
    let material =
        Material { caster: Caster { front_only, ..Caster::default() }, ..Material::default() };
    own.model(&corners, vec![block], vec![material]).unwrap();
    own.casts_backs = casts_backs;
    let camera = camera();
    let rules = ShadowRules { bias: [0.0, 1.0], slope_power: 1.0, depth_margin: 1.0 };
    let sun = Shining {
        rules: &rules,
        sun: [0.3, 1.0, 0.2],
        scene: [[-1.0; 3], [1.0; 3]],
        seen: times(&camera.projection, &camera.view),
        softness: 1.0,
        samples: 1,
        rows: &[],
    };
    let settings = Settings::new();
    let frame = Frame { settings: &settings, scrolled: 0.0 };
    assert!(own.cast_parts(&sun, &cut(), &camera, &frame, &mut []).unwrap());
    let is_sorted = own.sorts_casters();
    let found = own.sun_map().map(|(_, map)| drawn(own.gl(), map));
    own.forget();
    is_sorted.then_some(found.unwrap())
}

/// What is wrong with it; only what looks at the sun may cast a shadow where the game says so.
pub fn faults() -> Vec<String> {
    let Some(up) = casts(true, true, false) else {
        println!("NOT CHECKED: the card has no table for the sun's casters");
        return Vec::new();
    };
    let texels = |looks_up: bool, front_only: bool, casts_backs: bool| {
        casts(looks_up, front_only, casts_backs).unwrap_or_default()
    };
    let down = texels(false, true, false);
    let (both, all) =
        ([texels(true, false, false), texels(false, false, false)], texels(false, true, true));
    println!(
        "texels: {up} looks up, {down} looks down, {both:?} with both sides, {all} by --still backs"
    );
    [
        (up > 100, format!("the square looks at the sun, and {up} texels hold it")),
        (down == 0, format!("the square looks away from the sun, and {down} texels hold it")),
        (both == [up; 2] && all == up, format!("both sides: {both:?} and {all} texels, not {up}")),
    ]
    .into_iter()
    .filter_map(|(is_right, why)| (!is_right).then_some(why))
    .collect()
}
