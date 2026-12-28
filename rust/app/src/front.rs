//! From which side the camera looks at an object when it opens, and where a film begins: its front.
//!
//! No file of the games calls anything a front; what they do say is in `anno_files::facing`. The rest
//! is ours, and each game has its own way:
//! - What goes somewhere by itself is seen from its long side and before its bow.
//! - Anno 1800: the three buildings that its computer player turns to the middle of the city (zoo,
//!   museum, garden) look where it says. That all others look to -x too was our guess, and wrong
//!   (heavy_06, 2026-12-27): they go the way of Anno 117, since the exe of Anno 1800 asks a building
//!   for the same marks, `feedback_door` (0x141875d40) and `transporter_spawn` (0x1410fd4c0).
//! - Anno 117: its buildings look to all sides. There the view counts that shows the most, and a
//!   little the side that most doors look to and that where the carts go out.
//!
//! Compared by eye with pictures from four corners of 52 objects of Anno 117 and 59 of Anno 1800:
//! `the_fronts_of_a_list` says it anew.
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use anno_effects::shape::shorter;
use anno_files::catalogue::Catalogue;
use anno_files::game::{Game, Which};
use anno_files::markers::{BOXES, Markers};
use anno_files::people;

use crate::camera::{BESIDE, PITCH, USUAL};
use crate::model::Model;
use crate::pieces::Pieces;
use crate::small::{Sight, Small};

/// Anno 1800: before the two sides of a building that the sun shines on.
const SUNNY: f64 = 0.75 * PI;
const EDGES: f64 = 0.3; // what they count beside the colours
const SAID: f64 = 0.1; // and what the doors and the carts do
const FAR: f64 = 0.15; // of the plot from its middle; carts that are nearer go out at no side
/// Anno 1800: doors that look so much to one side decide it; shorter, they look to all sides.
const AGREE: f64 = 0.15;
/// Views that lie so little further from the doors' side than the nearest count as near as it.
const AS_NEAR: f64 = 0.2;

/// What the files of its game say of the side to which an object looks.
#[derive(Clone, Debug, Default)]
pub struct Told {
    /// It goes somewhere by itself.
    moves: bool,
    /// Anno 1800: by how many quarters its game turns it to look to -x. None: it says nothing.
    turned: Option<u8>,
    /// The ways out of its doors, x and z.
    doors: Vec<[f64; 2]>,
}

impl Told {
    /// Of the object with that .cfg *file*.
    pub fn of(file: &str, catalogue: &Catalogue, game: &Game) -> Self {
        let facing = &catalogue.facing;
        let turned = facing.turned(file).filter(|_| game.which == Which::Anno1800);
        // Where the game itself says the side, the doors say no more.
        let doors = if turned.is_some() { Vec::new() } else { people::doors(file, game) };
        Self { moves: facing.moves(file), turned, doors }
    }
}

pub struct Front {
    /// Of the camera.
    pub yaw: f64,
    /// What says so.
    pub by: &'static str,
}

impl Front {
    pub fn of(model: &Model, pieces: &Pieces) -> Self {
        let told = &model.faces;
        if told.moves {
            return Self { yaw: USUAL, by: "it goes that way" };
        }
        match (model.which, told.turned) {
            (Some(Which::Anno1800), Some(turned)) => {
                let faces = FRAC_PI_2 * (1.0 - f64::from(turned));
                Self { yaw: beside(faces), by: "its game says how it turns it" }
            }
            // The side that its doors look to, and of the views before it the one that shows the
            // most: compared with what the user named of three buildings on 2026-12-27 (heavy_06,
            // residence_tier05_01, heavy_04), where the mark of the carts led away from it.
            (Some(Which::Anno1800), _) if length(middle(&told.doors)) > AGREE => {
                let seen = sights(model, pieces);
                let yaw = before(&seen, middle(&told.doors));
                let by = "its doors look there";
                yaw.map_or(Self { yaw: USUAL, by: "nothing of it is seen" }, |yaw| Self { yaw, by })
            }
            (Some(Which::Anno1800 | Which::Anno117), _) => {
                let (doors, carts) = (middle(&told.doors), carts(&model.plays.markers));
                let said = [0, 1].map(|axis| doors[axis] + carts[axis]);
                let by = match said {
                    [0.0, 0.0] => "it shows the most there",
                    _ => "it shows the most there, with its doors and carts",
                };
                let yaw = best(&sights(model, pieces), said);
                yaw.map_or(Self { yaw: USUAL, by: "nothing of it is seen" }, |yaw| Self { yaw, by })
            }
            (None, _) => Self { yaw: USUAL, by: "it is of no game" },
        }
    }
}

/// Before the side that is straight before a camera with the yaw *faces*, and a little to where the
/// sun of Anno 1800 stands.
fn beside(faces: f64) -> f64 {
    (faces + BESIDE.copysign(shorter(SUNNY - faces))).rem_euclid(TAU)
}

/// Each of the four sides from its left and from its right.
fn views() -> [f64; 8] {
    std::array::from_fn(|at| {
        let side = FRAC_PI_2 * (at / 2) as f64;
        (if at % 2 == 0 { side + BESIDE } else { side + FRAC_PI_2 - BESIDE }).rem_euclid(TAU)
    })
}

/// What there is to see of the object in each of `views`: without the ground, which looks the same
/// from all sides, and without people, who are somewhere else each time.
fn sights(model: &Model, pieces: &Pieces) -> [Sight; 8] {
    let split = &pieces.split;
    let counts = |(&piece, &number): (&u32, &u32)| {
        let (piece, number) = (piece as usize, number as usize);
        let is_ground = split.ground.get(piece) == Some(&true);
        !(is_ground || pieces.people.contains(&piece) || split.people.contains(&number))
    };
    let small = Small::new(model, split.piece_of.iter().zip(&split.numbers).map(counts).collect());
    std::thread::scope(|scope| {
        let small = &small;
        let all = views().map(|yaw| scope.spawn(move || small.seen(yaw, PITCH)));
        all.map(|own| own.join().unwrap_or_default())
    })
}

/// The view with the most to see. *said*: the way that the files speak for, x and z as the game has
/// them; the viewer shows both games with x the other way round.
fn best(seen: &[Sight; 8], said: [f64; 2]) -> Option<f64> {
    let mean = |of: fn(&Sight) -> f64| seen.iter().map(of).sum::<f64>() / seen.len() as f64;
    let means = [mean(|own| own.colors), mean(|own| own.edges)];
    let share = |own: f64, mean: f64| if mean > 0.0 { own / mean } else { 0.0 };
    let worth = |(own, yaw): (&Sight, f64)| {
        let (x, z) = yaw.sin_cos();
        let shows = share(own.colors, means[0]) + EDGES * share(own.edges, means[1]);
        (shows + SAID * (z * said[1] - x * said[0]), yaw)
    };
    let all = seen.iter().zip(views()).map(worth);
    let most = all.max_by(|one, two| one.0.total_cmp(&two.0));
    most.filter(|_| means != [0.0; 2]).map(|own| own.1)
}

fn length(way: [f64; 2]) -> f64 {
    way[0].hypot(way[1])
}

/// Of the views that stand before the side to which *said* goes the one that shows the most.
fn before(seen: &[Sight; 8], said: [f64; 2]) -> Option<f64> {
    let straight = (-said[0]).atan2(said[1]);
    let off = |yaw: f64| shorter(yaw - straight).abs();
    let nearest = views().into_iter().map(off).fold(f64::MAX, f64::min);
    let mut near = [Sight::default(); 8];
    for (at, yaw) in views().into_iter().enumerate() {
        if off(yaw) <= nearest + AS_NEAR {
            near[at] = seen[at];
        }
    }
    best(&near, [0.0; 2])
}

/// Where most of these *ways* go; short when they go to opposite sides.
fn middle(ways: &[[f64; 2]]) -> [f64; 2] {
    let many = ways.len().max(1) as f64;
    [0, 1].map(|axis| ways.iter().map(|own| own[axis]).sum::<f64>() / many)
}

/// The way in which carts leave the plot; nothing: in none, or there are no marks of them.
fn carts(markers: &Markers) -> [f64; 2] {
    let of_kind = |kind| markers.boxes.iter().find(|own| own.kind == kind);
    // The two kinds of box that say how large the object is, the last of `BOXES` first.
    let plot = BOXES.iter().rev().take(2).find_map(|&kind| of_kind(kind));
    let (from, half) = plot.map_or(([0.0; 3], [1.0; 3]), |own| (own.place, own.half));
    let is_cart = |name: &str| name.to_lowercase().starts_with("transporter");
    let marks = markers.boxes.iter().filter(|own| is_cart(&own.name));
    let ways: Vec<_> = marks.map(|own| [0, 2].map(|axis| own.place[axis] - from[axis])).collect();
    let [x, z] = middle(&ways);
    let (far, long) = ((x / half[0].max(0.1)).hypot(z / half[2].max(0.1)), x.hypot(z));
    if far > FAR { [x / long, z / long] } else { [0.0; 2] }
}

#[cfg(test)]
mod tests {
    use anno_files::markers::Marker;

    use super::*;
    use crate::shelf::Shelf;

    fn degrees(yaw: f64) -> i64 {
        yaw.to_degrees().round() as i64
    }

    #[test]
    fn a_building_of_anno_1800_is_seen_from_before_and_from_where_the_sun_is() {
        // The zoo, the museum and the garden: -x, +x and -z of the game.
        let yaws = [0, 2, 3].map(|turned| beside(FRAC_PI_2 * (1.0 - f64::from(turned))));
        assert_eq!(yaws.map(degrees), [127, 233, 143]);
    }

    #[test]
    fn the_view_that_shows_most_wins_until_doors_speak_for_a_like_one() {
        let mut seen = [Sight { colors: 100.0, edges: 10.0 }; 8];
        seen[2].colors = 104.0;
        assert_eq!(best(&seen, [0.0; 2]).map(degrees), Some(127));
        // Doors to +x, which is straight before the yaw 270.
        let yaw = degrees(best(&seen, [1.0, 0.0]).unwrap());
        assert!([233, 307].contains(&yaw), "{yaw}");
        assert_eq!(best(&[Sight::default(); 8], [1.0, 0.0]), None);
    }

    #[test]
    fn the_doors_of_anno_1800_choose_the_side_and_what_shows_most_the_corner() {
        let mut seen = [Sight { colors: 100.0, edges: 10.0 }; 8];
        // The whole building shows most from behind; the doors look to yaw 90, between two corners.
        seen[4].colors = 300.0;
        seen[2].colors = 104.0;
        let yaw = degrees(before(&seen, [-1.0, 0.0]).unwrap());
        assert_eq!(yaw, 127, "of 53 and 127, which are as near, the one that shows more");
        // Doors that look to a corner: only the two views of that corner are near.
        let (x, z) = 222.0_f64.to_radians().sin_cos();
        assert!([217, 233].contains(&degrees(before(&seen, [-x, z]).unwrap())));
        assert_eq!(length(middle(&[[1.0, 0.0], [-1.0, 0.0]])), 0.0);
    }

    #[test]
    fn the_three_doors_of_heavy_06_show_the_corner_that_the_user_named() {
        // RotationY of feedback_door_0 to _2 in heavy_06.fc; the user's front is corner A.
        let doors = [4.955606_f64, 1.752738, 1.905692].map(|own| [own.cos(), own.sin()]);
        let said = middle(&doors);
        assert!(length(said) > AGREE);
        let seen = [Sight { colors: 100.0, edges: 10.0 }; 8];
        assert_eq!(degrees(before(&seen, said).unwrap()), 37);
    }

    #[test]
    fn doors_on_opposite_sides_and_carts_in_the_middle_say_nothing() {
        assert_eq!(middle(&[[1.0, 0.0], [-1.0, 0.0]]), [0.0; 2]);
        let mark = |kind, name: &str, place| {
            let (turn, half) = ([0.0, 0.0, 0.0, 1.0], [4.0, 1.0, 2.0]);
            Marker { kind, name: name.into(), place, turn, half }
        };
        let carts_at = |place| {
            let plot = mark("MeshBoundingBox", "", [1.0, 0.0, 0.0]);
            let boxes = vec![mark("Dummy", "Transporter_spawn", place), plot];
            carts(&Markers { boxes, ..Markers::default() })
        };
        assert_eq!(carts_at([1.0, 0.0, 3.0]), [0.0, 1.0]);
        assert_eq!(carts_at([1.4, 0.0, 0.1]), [0.0; 2]);
        assert_eq!(carts(&Markers::default()), [0.0; 2]);
    }

    #[test]
    #[ignore = "needs the games and ANNO_FRONTS, a list: folder TAB .cfg"]
    fn the_fronts_of_a_list() {
        let list = std::fs::read_to_string(std::env::var("ANNO_FRONTS").unwrap()).unwrap();
        let mut shelf: Option<(String, Shelf)> = None;
        for line in list.lines() {
            let Some((folder, file)) = line.split_once('\t') else { continue };
            if shelf.as_ref().is_none_or(|own| own.0 != folder) {
                let read = Shelf::read(std::path::Path::new(folder)).unwrap();
                shelf = Some((folder.to_owned(), read));
            }
            let own = shelf.as_ref().unwrap().1.model(file, Default::default());
            let Ok(mut model) = own else {
                println!("{file}\tit cannot be opened");
                continue;
            };
            let Some(pieces) = Pieces::new(&mut model) else {
                println!("{file}\tit has no pieces");
                continue;
            };
            let begins = std::time::Instant::now();
            let own = Front::of(&model, &pieces);
            let (ms, many) = (begins.elapsed().as_millis(), model.first_like.len() / 3);
            println!("{file}\t{:.1}\t{}\t{ms}\t{many}", own.yaw.to_degrees(), own.by);
        }
        println!("FRONTS READY");
    }
}
