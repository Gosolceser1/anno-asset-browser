//! A house of a few triangles, for when no model of a game was chosen. It is made up.
use std::collections::HashMap;

use anno_render::scene::Block;

use crate::model::{EACH, Model, plain};
use crate::plays::Plays;

const HALF: [f32; 2] = [4.0, 3.0]; // of its width and depth
const WALLS: f32 = 4.5; // so high are they,
const ROOF: f32 = 7.0; // and the roof
const EAVES: f32 = 0.4; // so far that reaches out
const COLORS: [[f64; 3]; 2] = [[0.78, 0.70, 0.56], [0.55, 0.20, 0.13]];

type Point = [f32; 3];

/// The triangles of a flat shape with its corners one after the other around it.
fn face(numbers: &mut Vec<f32>, corners: &[Point]) {
    let side = |to: Point| -> Point { std::array::from_fn(|k| to[k] - corners[0][k]) };
    let ([a, b, c], [d, e, f]) = (side(corners[1]), side(corners[2]));
    let normal = [b * f - c * e, c * d - a * f, a * e - b * d];
    let long = normal.iter().map(|value| value * value).sum::<f32>().sqrt();
    for number in 1..corners.len() - 1 {
        for at in [corners[0], corners[number], corners[number + 1]] {
            numbers.extend(at);
            numbers.extend([0.5, 0.5]);
            numbers.extend(normal.map(|value| value / long));
        }
    }
}

/// (the numbers of all corners, how many of those are walls)
fn house() -> (Vec<f32>, usize) {
    let ([x, z], mut numbers) = (HALF, Vec::new());
    for side in [1.0, -1.0] {
        // From outside they go round against the clock.
        let long = [[-x, 0.0, z], [x, 0.0, z], [x, WALLS, z], [-x, WALLS, z]];
        face(&mut numbers, &long.map(|[a, b, c]| [a * side, b, c * side]));
        let gable =
            [[x, 0.0, z], [x, 0.0, -z], [x, WALLS, -z], [x, ROOF - 0.1, 0.0], [x, WALLS, z]];
        face(&mut numbers, &gable.map(|[a, b, c]| [a * side, b, c * side]));
    }
    let walls = numbers.len() / 8;
    let (far, out) = (x + EAVES, z + EAVES);
    let low = ROOF - (ROOF - WALLS) * out / z;
    for side in [1.0, -1.0] {
        let slope = [[-far, low, out], [far, low, out], [far, ROOF, 0.0], [-far, ROOF, 0.0]];
        face(&mut numbers, &slope.map(|[a, b, c]| [a * side, b, c * side]));
    }
    (numbers, walls)
}

pub fn model() -> Model {
    let (numbers, walls) = house();
    let count = (numbers.len() / 8) as u32;
    let block = |material, corners| Block { material, corners, copies: None, middle: [0.0; 3] };
    let high = [HALF[0] + EAVES, ROOF, HALF[1] + EAVES].map(f64::from);
    Model {
        times: Default::default(),
        path: String::new(),
        each: EACH,
        rest: Vec::new(),
        struck: Default::default(),
        destroyed: None,
        explosion: None,
        swept: Vec::new(),
        more: Vec::new(),
        living: None,
        plays: Plays::default(),
        numbers,
        first_like: (0..count).collect(),
        records: Vec::new(),
        record_names: Vec::new(),
        holes: Vec::new(),
        hole_numbers: Vec::new(),
        fillings: Vec::new(),
        gated_holes: Vec::new(),
        owner: None,
        dither: None,
        blocks: vec![block(0, 0..walls as u32), block(1, walls as u32..count)],
        runs: Vec::new(),
        entries: Vec::new(),
        drawn: Vec::new(),
        which: None,
        folder: None,
        plot: Vec::new(),
        tour: None,
        seen: None,
        area: Default::default(),
        reach: None,
        is_on_ground: false,
        grown: 0..0,
        streets: Vec::new(),
        cover: Default::default(),
        marks: None,
        grid: None,
        flown: Vec::new(),
        dust: None,
        day: None,
        lamps: None,
        tiny: None,
        closing: None,
        stains: None,
        stills: None,
        cloths: None,
        swaying: Default::default(),
        tinted: Vec::new(),
        smoke: None,
        waits: false,
        waters: Default::default(),
        mirror: None,
        samples: None,
        over_time: None,
        rules: Default::default(),
        rooms: None,
        rocks: None,
        winds: None,
        water_shader: None,
        surface_shader: None,
        burning: None,
        surround: None,
        standing: Vec::new(),
        colors: Vec::new(),
        lava: None,
        shakes: None,
        thrown: Default::default(),
        planned: None,
        faces: Default::default(),
        looks: COLORS.map(plain).into(),
        only_simpler: HashMap::new(),
        files: Vec::new(),
        objects: Vec::new(),
        slices: Vec::new(),
        pictures: HashMap::new(),
        depth: 0.0,
        low: [-high[0], 0.0, -high[2]],
        high,
    }
}
