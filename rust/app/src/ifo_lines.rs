//! The lines that show the boxes and outlines of an .ifo in the picture: the drawing part of
//! app/ifo_markers.py, and what app/viewer_menu.py says of them (ifo_note).
use anno_files::cfg::{rotated, unit};
use anno_files::markers::{Marker, Markers};

use crate::desk::thousands;

const LIFT: f32 = 0.03; // over the ground, that the outlines are seen on it
const LEAST: f64 = 0.15; // the least arm of the cross in a dummy
const BEYOND: f64 = 1.5; // how far that reaches, in halves of its box
const CHOSEN: [f32; 3] = [1.0, 1.0, 1.0];
const DUMMY: &str = "Dummy";
/// The viewer's own colours, of each kind.
const LAMP: [f32; 3] = [1.0, 1.0, 0.75];
const ARM: f64 = 0.25; // of the star at a lamp

const COLORS: [(&str, [f32; 3]); 15] = [
    (DUMMY, [1.0, 0.85, 0.2]),
    ("IntersectBox", [0.3, 0.8, 1.0]),
    ("HitBox", [0.75, 0.45, 1.0]),
    ("BoundingBox", [0.55, 0.58, 0.65]),
    ("MeshBoundingBox", [0.55, 0.58, 0.65]),
    ("BuildBlocker", [1.0, 0.3, 0.3]),
    ("UnevenBlocker", [1.0, 0.55, 0.15]),
    ("FeedbackBlocker", [0.35, 0.95, 0.45]),
    ("PriorityFeedbackBlocker", [0.15, 0.7, 0.3]),
    ("QuayArea", [0.2, 0.55, 1.0]),
    ("InvisibleQuayArea", [0.45, 0.65, 0.9]),
    ("WaterBlocker", [0.1, 0.9, 0.95]),
    ("PathBlocker", [0.95, 0.35, 0.75]),
    ("ExtraBlocker", [0.8, 0.15, 0.15]),
    ("AirBlocker", [0.9, 0.9, 0.95]),
];

/// Lines of one colour, each from one place to the next.
pub type Colored = ([f32; 3], Vec<[f32; 3]>);

/// All of them, by colour. *side*: -1 when the view shows the x of the game mirrored; *chosen*:
/// the box with that number is white.
pub fn lines(own: &Markers, side: f64, chosen: Option<usize>) -> Vec<Colored> {
    let mut found: Vec<Colored> = Vec::new();
    let mut add =
        |color: [f32; 3], lines: Vec<[f32; 3]>| match found.iter_mut().find(|own| own.0 == color) {
            Some(own) => own.1.extend(lines),
            None => found.push((color, lines)),
        };
    for (number, marker) in own.boxes.iter().enumerate() {
        let color = if chosen == Some(number) { CHOSEN } else { color(marker.kind) };
        add(color, of_box(marker, side));
    }
    for (kind, corners) in &own.outlines {
        let at = |[x, z]: [f64; 2]| [(side * x) as f32, LIFT, z as f32];
        let next = corners.iter().cycle().skip(1);
        add(color(kind), corners.iter().zip(next).flat_map(|(a, b)| [at(*a), at(*b)]).collect());
    }
    found
}

/// A small star of three lines at each lamp of the object.
pub fn stars(lamps: impl Iterator<Item = [f64; 3]>, side: f64) -> Colored {
    let star = |place: [f64; 3]| {
        (0..6).map(move |end| {
            let mut own = place;
            own[end / 2] += if end % 2 == 0 { -ARM } else { ARM };
            [side * own[0], own[1], own[2]].map(|own| own as f32)
        })
    };
    (LAMP, lamps.flat_map(star).collect())
}

fn color(kind: &str) -> [f32; 3] {
    COLORS.iter().find(|own| own.0 == kind).map_or(CHOSEN, |own| own.1)
}

/// The twelve edges of a turned box, and a cross in a dummy.
fn of_box(own: &Marker, side: f64) -> Vec<[f32; 3]> {
    let turn = unit(own.turn);
    let at = |way: [f64; 3]| {
        let way = rotated(turn, way);
        let [x, y, z]: [f64; 3] = std::array::from_fn(|axis| own.place[axis] + way[axis]);
        [side * x, y, z].map(|own| own as f32)
    };
    // Each bit of a corner's number is a side of the box.
    let corner = |number: usize| {
        let sign = |axis: usize| if number >> axis & 1 == 1 { 1.0 } else { -1.0 };
        at(std::array::from_fn(|axis| sign(axis) * own.half[axis]))
    };
    let mut found = Vec::new();
    for from in 0..8 {
        for axis in (0..3).filter(|axis| from >> axis & 1 == 0) {
            found.extend([corner(from), corner(from | 1 << axis)]);
        }
    }
    if own.kind == DUMMY {
        let arm = own.half.iter().fold(LEAST, |most, half| most.max(half * BEYOND));
        for axis in 0..3 {
            let tip =
                |long: f64| at(std::array::from_fn(|own| if own == axis { long } else { 0.0 }));
            found.extend([tip(-arm), tip(arm)]);
        }
    }
    found
}

/// How many of each kind are there, in words.
pub fn told(own: &Markers) -> String {
    let counts = own.counts().into_iter().map(|(kind, number)| {
        let mut name = String::new();
        for sign in kind.chars() {
            if sign.is_ascii_uppercase() && !name.is_empty() {
                name.push(' ');
            }
            name.push(sign.to_ascii_lowercase());
        }
        let name = match (number, name.as_str()) {
            (1, _) => name,
            (_, "dummy") => "dummies".into(),
            _ if name.ends_with('x') => name + "es",
            _ => name + "s",
        };
        format!("{} {name}", thousands(number))
    });
    format!("Lines of the .ifo file: {}", counts.collect::<Vec<_>>().join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marker(kind: &'static str) -> Marker {
        let (place, turn) = ([1.0, 2.0, 3.0], [0.0, 0.0, 0.0, 1.0]);
        Marker { kind, name: String::new(), place, turn, half: [0.5; 3] }
    }

    #[test]
    fn a_box_has_twelve_edges_and_a_dummy_a_cross() {
        assert_eq!(of_box(&marker("HitBox"), 1.0).len(), 24);
        let own = of_box(&marker(DUMMY), -1.0);
        assert_eq!(own.len(), 30);
        assert_eq!(own[0], [-0.5, 1.5, 2.5]);
        assert_eq!(own[24..26], [[-0.25, 2.0, 3.0], [-1.75, 2.0, 3.0]]);
    }

    #[test]
    fn every_kind_has_its_colour_and_the_chosen_one_is_white() {
        let kinds = anno_files::markers::BOXES.iter().chain(&anno_files::markers::OUTLINES);
        assert!(kinds.into_iter().all(|kind| color(kind) != CHOSEN));
        let own = Markers {
            boxes: vec![marker(DUMMY), marker(DUMMY)],
            outlines: vec![("QuayArea", vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]])],
            ..Markers::default()
        };
        let lines = lines(&own, 1.0, Some(1));
        assert_eq!(lines.iter().map(|own| own.1.len()).collect::<Vec<_>>(), [30, 30, 6]);
        assert_eq!(lines[1].0, CHOSEN);
        assert_eq!(told(&own), "Lines of the .ifo file: 2 dummies, 1 quay area");
    }
}
