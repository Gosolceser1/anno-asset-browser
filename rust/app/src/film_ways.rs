//! `--check <file> --ways`: the film camera through every show, picture by picture, told in numbers
//! for a look without a window: its largest step from one picture to the next, the steps that are
//! leaps, how long the middle of the object is outside the picture and how few of its parts are in
//! it (their middles, as they rest), how long the camera stands inside the box of a part as that
//! rests, how often its way from one picture to the next goes through a wall of the model while
//! that stands there whole (before a show begins and after it), whether a shot that flies between
//! the pieces found its way, and whether it is home again at the end. A show that does not end in
//! four minutes tells what still goes on. The show begins when the scene lets it, as in the window.
//!
//! All of it measures the viewer's own film camera, no rule of a game. A film has cuts that are
//! meant, and a part that has flown away leaves its box empty: a number here is a place to look at,
//! not a fault by itself.
use std::collections::HashMap;

use anno_effects::film_camera::Eye;
use anno_effects::shape::{Block, Pose, Way, shorter};
use anno_effects::shots::ALONE;

use crate::camera::{Camera, Matrix, times};
use crate::picture::Scene;
use crate::show;

/// Pictures a second, and when a show that does not end is given up.
const PACE: f64 = 60.0;
const LONGEST: u32 = 60 * 240;
/// From one picture to the next: so many sizes of the object, or so many degrees, are a leap.
const LEAP: f64 = 0.25;
const TURN: f64 = 20.0;
/// A piece that is so many sizes of the object from where it was, or so much less there, has moved.
const MOVED: f64 = 0.002;
const PALER: f64 = 0.05;
const NAMED: usize = 4; // seconds of leaps that a line names
const AT_HOME: f64 = 1e-6;
const CELLS: f64 = 24.0; // boxes of the grid of walls along the size of the object
const MANY: f64 = 4096.0; // boxes: a way through more of them looks at every wall

/// What the camera did in one show.
#[derive(Default)]
struct Ways {
    pictures: u32,
    /// The largest step in sizes of the object and the largest turn in degrees, with their seconds.
    step: (f64, f64),
    turn: (f64, f64),
    leaps: Vec<f64>,
    /// Pictures with the middle of the object outside, and the first second of them.
    outside: (u32, f64),
    /// The fewest middles of the object's parts in a picture, and its second.
    fewest: (usize, f64),
    /// Pictures on the way to which it went through a wall of the whole model, and the first
    /// second of them.
    walls: (u32, f64),
    /// The second from which it has its way between the pieces.
    way: Option<f64>,
    /// Whether a show plays, and the second at which it began; None: it never did.
    shown: bool,
    began: Option<f64>,
    /// Where the pieces were in the first picture, and the second at which one was elsewhere.
    rest: Vec<Pose>,
    moved: Option<f64>,
    /// What still went on when the check gave up.
    left: String,
    /// Pictures in which it stands in the box of a part, and the first second of them.
    inside: (u32, f64),
    /// Pictures that still give way to the last blow when the show and the camera are done, and by
    /// how many pixels the first of them does.
    settles: (u32, f64),
}

/// Where the camera stands and where it looks.
fn stands(camera: &Camera) -> Option<(Way, Way)> {
    let (place, _) = camera.stands()?;
    let view = camera.matrices().1;
    Some((place, [-view[2], -view[6], -view[10]]))
}

/// Whether a *point* is in the picture of those matrices multiplied.
fn shows(both: &Matrix, point: Way) -> bool {
    let along =
        |row: usize| (0..3).map(|k| both[4 * k + row] * point[k]).sum::<f64>() + both[12 + row];
    let (x, y, w) = (along(0), along(1), along(3));
    w > 0.0 && x.abs() <= w && y.abs() <= w
}

/// Whether the straight way *from* a point *to* another goes through that triangle.
fn crosses(from: Way, to: Way, [a, b, c]: &[Way; 3]) -> bool {
    let minus = |p: Way, q: Way| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
    let cross = |p: Way, q: Way| {
        [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]]
    };
    let dot = |p: Way, q: Way| p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
    let (way, one, other) = (minus(to, from), minus(*b, *a), minus(*c, *a));
    let across = cross(way, other);
    let flat = dot(one, across);
    if flat.abs() < 1e-12 {
        return false; // it goes along the triangle
    }
    let off = minus(from, *a);
    let around = cross(off, one);
    let (first, second) = (dot(off, across) / flat, dot(way, around) / flat);
    let along = dot(other, around) / flat;
    first >= 0.0 && second >= 0.0 && first + second <= 1.0 && (0.0..=1.0).contains(&along)
}

/// Every triangle of the whole model, in the boxes of a grid: a short way has few to look at.
#[derive(Default)]
struct Walls {
    all: Vec<[Way; 3]>,
    cell: f64,
    boxes: HashMap<[i64; 3], Vec<u32>>,
    wide: Vec<u32>, // walls through more boxes than MANY: every way looks at them
}

impl Walls {
    fn new(all: Vec<[Way; 3]>, size: f64) -> Self {
        let cell = (size / CELLS).max(1e-9);
        let mut boxes: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
        let mut wide = Vec::new();
        for (number, corners) in all.iter().enumerate() {
            let (low, high) = Self::reach(cell, corners);
            if Self::is_many(&low, &high) {
                wide.push(number as u32);
                continue;
            }
            for x in low[0]..=high[0] {
                for y in low[1]..=high[1] {
                    for z in low[2]..=high[2] {
                        boxes.entry([x, y, z]).or_default().push(number as u32);
                    }
                }
            }
        }
        Self { all, cell, boxes, wide }
    }

    /// Whether more boxes than MANY lie from *low* to *high*. Counted with a point: a long way through
    /// small boxes has more of them than a whole number holds.
    fn is_many(low: &[i64; 3], high: &[i64; 3]) -> bool {
        let count: f64 = (0..3).map(|axis| high[axis] as f64 - low[axis] as f64 + 1.0).product();
        count.is_nan() || count > MANY
    }

    /// The first and the last box that those *points* reach.
    fn reach(cell: f64, points: &[Way]) -> ([i64; 3], [i64; 3]) {
        let of = |pick: fn(f64, f64) -> f64, start: f64| -> [i64; 3] {
            std::array::from_fn(|axis| {
                let far = points.iter().map(|point| point[axis]).fold(start, pick);
                (far / cell).floor() as i64
            })
        };
        (of(f64::min, f64::INFINITY), of(f64::max, f64::NEG_INFINITY))
    }

    /// Whether the straight way *from* a point *to* another goes through one of them.
    fn crossed(&self, from: Way, to: Way) -> bool {
        let every = || self.all.iter().any(|wall| crosses(from, to, wall));
        if self.cell <= 0.0 {
            return every(); // no grid was made: there are no walls, or nothing has a size
        }
        let (low, high) = Self::reach(self.cell, &[from, to]);
        if Self::is_many(&low, &high) {
            return every();
        }
        let hits = |wall: &u32| crosses(from, to, &self.all[*wall as usize]);
        if self.wide.iter().any(hits) {
            return true;
        }
        (low[0]..=high[0]).any(|x| {
            (low[1]..=high[1]).any(|y| {
                (low[2]..=high[2]).any(|z| {
                    let here = self.boxes.get(&[x, y, z]).into_iter().flatten();
                    here.into_iter().any(hits)
                })
            })
        })
    }
}

/// Whether a piece is elsewhere *now* than *before*, for an object of that *size*: off its place,
/// turned, or less to be seen.
fn has_moved(before: &[Pose], now: &[Pose], size: f64) -> bool {
    before.iter().zip(now).any(|(old, own)| {
        let far = (0..3).map(|k| (own.way[k] - old.way[k]).powi(2)).sum::<f64>().sqrt();
        far > MOVED * size
            || (own.angle - old.angle).abs() > MOVED
            || (own.faded - old.faded).abs() > PALER
    })
}

/// Whether the model stands there whole at that second: no show, or one that has not begun.
fn is_whole(scene: &Scene, now: f64) -> bool {
    scene.show.as_ref().is_none_or(|show| show.gone(now) <= 0.0)
}

/// The corners of the box around all *blocks*.
fn corners(blocks: &[Block]) -> Vec<Way> {
    let Some(first) = blocks.first() else {
        return Vec::new();
    };
    let (mut low, mut high) = (first.low, first.high);
    for block in blocks {
        for axis in 0..3 {
            low[axis] = low[axis].min(block.low[axis]);
            high[axis] = high[axis].max(block.high[axis]);
        }
    }
    let side =
        |corner: usize, axis: usize| if corner >> axis & 1 == 0 { low[axis] } else { high[axis] };
    (0..8).map(|corner| std::array::from_fn(|axis| side(corner, axis))).collect()
}

impl Ways {
    /// The picture at that second: *before* is where the camera stood and looked in the last one.
    fn takes(&mut self, scene: &Scene, object: &Object, before: &mut Option<(Way, Way)>, now: f64) {
        let Some((place, looks)) = stands(&scene.camera) else {
            return;
        };
        if let Some((old, looked)) = before.replace((place, looks)) {
            let far = (0..3).map(|k| (place[k] - old[k]).powi(2)).sum::<f64>().sqrt() / object.size;
            let cosine = (0..3).map(|k| looks[k] * looked[k]).sum::<f64>().clamp(-1.0, 1.0);
            let turned = cosine.acos().to_degrees();
            if far > self.step.0 {
                self.step = (far, now);
            }
            if turned > self.turn.0 {
                self.turn = (turned, now);
            }
            if far > LEAP || turned > TURN {
                self.leaps.push(now);
            }
            if is_whole(scene, now) && object.walls.crossed(old, place) {
                self.walls = (self.walls.0 + 1, if self.walls.0 == 0 { now } else { self.walls.1 });
            }
        }
        let (projection, view) = scene.camera.matrices();
        let both = times(&projection, &view);
        if !shows(&both, object.middle) {
            self.outside =
                (self.outside.0 + 1, if self.outside.0 == 0 { now } else { self.outside.1 });
        }
        let seen = object.middles.iter().filter(|&&middle| shows(&both, middle)).count();
        if self.pictures == 0 || seen < self.fewest.0 {
            self.fewest = (seen, now);
        }
        if scene.pieces.blocks.iter().any(|block| block.far(place) == 0.0) {
            self.inside = (self.inside.0 + 1, if self.inside.0 == 0 { now } else { self.inside.1 });
        }
        if self.way.is_none() && scene.flies_through() {
            self.way = Some(now);
        }
        if self.began.is_none() && scene.show.as_ref().is_some_and(|show| show.gone(now) > 0.0) {
            self.began = Some(now);
        }
        if self.moved.is_none() && self.shown {
            let poses = scene.poses();
            if self.rest.len() != poses.len() {
                self.rest = poses.to_vec();
            } else if has_moved(&self.rest, poses, object.size) {
                self.moved = Some(now);
            }
        }
        self.pictures += 1;
    }

    fn told(&self, name: &str, parts: usize, stray: &Stray) -> String {
        let leaps = if self.leaps.is_empty() {
            "no leap".to_string()
        } else {
            let first: Vec<_> =
                self.leaps.iter().take(NAMED).map(|at| format!("{at:.2}")).collect();
            format!("{} leaps (at {} s)", self.leaps.len(), first.join(", "))
        };
        let counted = |(many, first): (u32, f64)| {
            if many == 0 {
                "never".to_string()
            } else {
                format!("{many} pictures from {first:.2} s")
            }
        };
        let settles = match self.settles {
            (0, _) => String::new(),
            (many, by) => {
                format!("; then {many} pictures settle after the last blow, from {by:.4} pixels")
            }
        };
        let ended = if self.pictures >= LONGEST {
            format!(", DID NOT END ({})", self.left)
        } else {
            String::new()
        };
        let way = self
            .way
            .map_or(String::new(), |at| format!("; its way between the pieces from {at:.2} s"));
        let began = match (self.shown, self.began) {
            (false, _) => String::new(), // a shot of the camera alone
            (true, None) => ", its show never began".to_string(),
            (true, Some(at)) => format!(", its show began at {at:.2} s"),
        };
        let moved = match (self.shown, self.moved) {
            (false, _) => String::new(),
            (true, None) => ", no piece moved".to_string(),
            (true, Some(at)) => format!(", the first piece moved at {at:.2} s"),
        };
        format!(
            "{name}: {} pictures{began}{moved}{ended}; largest step {:.3} sizes at {:.2} s, largest \
             turn {:.1} degrees at {:.2} s, {leaps}; through a wall of the whole model: {}; middle \
             outside the picture: {}; fewest parts in it: {} of {parts} at {:.2} s; in the box of \
             a part: {}{way}{settles}; {}",
            self.pictures,
            self.step.0,
            self.step.1,
            self.turn.0,
            self.turn.1,
            counted(self.walls),
            counted(self.outside),
            self.fewest.0,
            self.fewest.1,
            counted(self.inside),
            stray.told(),
        )
    }
}

/// The object as it rests, in the camera's own measures.
struct Object {
    middle: Way,
    size: f64,
    corners: Vec<Way>,
    /// The middle of each part.
    middles: Vec<Way>,
    /// Every triangle of it.
    walls: Walls,
}

/// The middle of each of the *blocks*.
fn middles(blocks: &[Block]) -> Vec<Way> {
    let middle = |block: &Block| std::array::from_fn(|k| 0.5 * (block.low[k] + block.high[k]));
    blocks.iter().map(middle).collect()
}

/// How far an eye is from another: each part of it by its name, radians, shares of the zoom, pixels
/// that the picture is moved, and its middle in sizes of the object.
struct Stray([(&'static str, f64); 5]);

impl Stray {
    fn new(eye: &Eye, home: &Eye, size: f64) -> Self {
        let pan = (0..2).map(|k| (eye.pan[k] - home.pan[k]).abs()).sum::<f64>();
        let middle = (0..3).map(|k| (eye.center[k] - home.center[k]).abs()).sum::<f64>() / size;
        Self([
            ("yaw", shorter(eye.yaw - home.yaw).abs()),
            ("pitch", (eye.pitch - home.pitch).abs()),
            ("zoom", (eye.zoom - home.zoom).abs()),
            ("pan", pan),
            ("middle", middle),
        ])
    }

    fn told(&self) -> String {
        let is_off = |own: &&(&str, f64)| own.1.is_nan() || own.1 >= AT_HOME;
        let off: Vec<_> =
            self.0.iter().filter(is_off).map(|(name, by)| format!("{name} {by:.4}")).collect();
        match off.is_empty() {
            true => "home again".into(),
            false => format!("NOT home: {}", off.join(", ")),
        }
    }
}

/// Whether the check has seen all of a show: it does not *play* any more, the camera does not
/// *film*, and the picture does not *give way* to the last blow. That moves the picture too, and
/// comes when the pieces shut, so it is there when the show ends and the camera is long home.
/// The fire that an explosion leaves is not waited for: it goes out with the pictures that are
/// drawn, and this check draws none.
fn is_over(plays: bool, films: bool, gives_way: bool) -> bool {
    !(plays || films || gives_way)
}

/// Go on picture by picture until nothing moves any more, and tell what the camera did; *home*:
/// where the user's view was before all of it.
fn follows(scene: &mut Scene, object: &Object, name: &str, home: &Eye) -> Result<String, String> {
    let mut ways = Ways { shown: scene.show.is_some(), ..Ways::default() };
    let (mut before, mut now) = (stands(&scene.camera), 0.0);
    loop {
        now += 1.0 / PACE;
        let moves = scene.step(now)?;
        scene.waits_for_way();
        ways.takes(scene, object, &mut before, now);
        let (plays, films, gives_way) = (scene.is_playing(), scene.is_filming(), scene.gives_way());
        if gives_way && is_over(plays, films, false) {
            if ways.settles.0 == 0 {
                let by = Stray::new(&scene.camera.eye(), home, object.size);
                ways.settles.1 = by.0[3].1;
            }
            ways.settles.0 += 1;
        }
        if !moves || is_over(plays, films, gives_way) {
            break;
        }
        if ways.pictures >= LONGEST {
            let goes = [(scene.is_playing(), "the show"), (scene.is_filming(), "the camera")];
            let goes: Vec<_> = goes.iter().filter(|own| own.0).map(|own| own.1).collect();
            ways.left = if goes.is_empty() {
                "neither the show nor the camera: something else still moves".to_string()
            } else {
                format!("{} still goes on", goes.join(" and "))
            };
            break;
        }
    }
    let parts = object.middles.len();
    Ok(ways.told(name, parts, &Stray::new(&scene.camera.eye(), home, object.size)))
}

/// Play every show to the end of its film, then every shot of the camera alone, and tell what the
/// camera did in each.
pub fn told(scene: &mut Scene, walls: Vec<[Way; 3]>) -> Result<String, String> {
    let size = (2.0 * scene.camera.radius).max(1e-9);
    let object = Object {
        middle: scene.camera.center,
        size,
        corners: corners(&scene.pieces.blocks),
        middles: middles(&scene.pieces.blocks),
        walls: Walls::new(walls, size),
    };
    // Where the user's view is before all of them: a show that does not come back there is told,
    // and the one after it is not blamed for it.
    let home = scene.camera.eye();
    let mut said = vec![format!(
        "the film camera in every show at {PACE} pictures a second. The object: middle {:.2?}, \
         size {size:.2}, {} parts, {} triangles, the box around them from {:.2?} to {:.2?}",
        object.middle,
        scene.pieces.blocks.len(),
        object.walls.all.len(),
        object.corners.first().copied().unwrap_or_default(),
        object.corners.last().copied().unwrap_or_default(),
    )];
    // --show <name>: only that one.
    let wanted = crate::told("--show").next();
    let is_wanted = |own: &str| wanted.as_ref().is_none_or(|wanted| wanted == own);
    for name in show::names_of(scene.which()).filter(|own| is_wanted(own)) {
        if !scene.plays(name, 0.0) {
            return Err(format!("the show {name} cannot be played"));
        }
        scene.collides();
        scene.waits_for_plan();
        said.push(follows(scene, &object, name, &home)?);
    }
    // The camera's own shots, without a show: the Camera group of the Show menu.
    for (number, (name, _)) in ALONE.iter().enumerate().filter(|own| is_wanted(own.1.0)) {
        if scene.films(number, 0.0) {
            said.push(follows(scene, &object, &format!("Camera, {name}"), &home)?);
        } else {
            said.push(format!("Camera, {name}: not flown, this object has no room to fly into"));
        }
    }
    Ok(said.join("\n"))
}

#[cfg(test)]
mod tests {
    use anno_effects::shape::HOME;

    use super::*;

    /// Exercise the actual viewer clock, including its camera wait, without running the game.
    #[test]
    #[ignore = "needs both installed games and a private graphics context. Run alone"]
    fn the_approach_is_steady_even_after_an_interrupted_earthquake() {
        use crate::card::Card;
        use crate::shelf::Shelf;
        use crate::window::{Closes, Window};
        use crate::wishes::Sees;
        use anno_files::game::Which;

        let (tell, _told) = std::sync::mpsc::channel();
        let window = Window::open(tell, None).unwrap();
        let _closes = Closes(window.place());
        let card = Card::new(window.place()).unwrap();
        let mut checked = [false; 2];
        let mut failures = 0;
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let file = match shelf.game.which {
                Which::Anno1800 => {
                    checked[0] = true;
                    "data/graphics/buildings/production/heavy_04/heavy_04.cfg"
                }
                Which::Anno117 => {
                    checked[1] = true;
                    "data/base/graphics/roman_celtic/buildings/production/food/bread/food_bakery.cfg"
                }
            };
            let model = shelf.model(file, Default::default()).unwrap();
            let mut scene = Scene::new(&card, model, None).unwrap();
            scene.camera.takes(crate::Event::Size { wide: 3840, high: 2400 });
            scene.step(0.).unwrap();
            let mut now = 0.;
            let quake = "Shaken down by an earthquake";
            for (name, film, dust) in [
                ("Blown up", true, true),
                (quake, false, true),
                (quake, true, true),
                ("Blown up", true, true),
                (quake, false, false),
            ] {
                scene.takes_wish(Sees::Filmed(film)).unwrap();
                scene.takes_wish(Sees::Dust(dust)).unwrap();
                assert!(scene.plays(name, now));
                scene.collides();
                let mut shakes = Vec::new();
                let mut sways = 0;
                let mut rest = Vec::new();
                let mut frames = 0;
                for tick in 0..60 {
                    scene.step(now).unwrap();
                    scene.waits_for_way();
                    let gone = scene.show.as_ref().unwrap().gone(now);
                    now += 1. / 60.;
                    if film && gone > 0. {
                        break;
                    }
                    frames += 1;
                    if scene.gives_way() {
                        shakes.push(tick);
                    }
                    if tick == 0 {
                        rest = scene.poses().to_vec();
                    }
                    if scene.poses().iter().zip(&rest).any(|(a, b)| a.way != b.way) {
                        sways += 1;
                    }
                }
                println!(
                    "OPEN {:?} {name} film={film} dust={dust} frames={frames} camera={} first={:?} pieces={sways}",
                    shelf.game.which,
                    shakes.len(),
                    shakes.first()
                );
                if film {
                    if frames < 2 || !shakes.is_empty() || sways != 0 {
                        failures += 1;
                    }
                } else if dust == shakes.is_empty() {
                    failures += 1;
                }
            }
        }
        assert_eq!(checked, [true, true]);
        assert_eq!(failures, 0);
    }

    #[test]
    fn a_point_before_the_camera_is_in_the_picture_and_one_behind_it_is_not() {
        let camera = Camera::new([0.0; 3], 1.0);
        let (projection, view) = camera.matrices();
        let both = times(&projection, &view);
        let (place, looks) = stands(&camera).unwrap();
        let ahead: Way = std::array::from_fn(|k| place[k] + looks[k]);
        let behind: Way = std::array::from_fn(|k| place[k] - looks[k]);
        assert!(shows(&both, [0.0; 3]) && shows(&both, ahead));
        assert!(!shows(&both, behind));
    }

    #[test]
    fn the_box_around_two_blocks_has_eight_corners_from_the_lowest_to_the_highest() {
        let blocks = [
            Block { low: [0.0, 0.0, 0.0], high: [1.0, 2.0, 3.0] },
            Block { low: [-1.0, 0.5, 0.0], high: [0.5, 1.0, 4.0] },
        ];
        let own = corners(&blocks);
        assert_eq!((own.len(), own[0], own[7]), (8, [-1.0, 0.0, 0.0], [1.0, 2.0, 4.0]));
        assert!(corners(&[]).is_empty());
    }

    #[test]
    fn a_piece_has_moved_when_one_sees_it() {
        let home = [HOME; 2];
        let with = |own: Pose| [HOME, own];
        assert!(!has_moved(&home, &home, 10.0));
        assert!(!has_moved(&home, &with(Pose::new([0.0, 0.01, 0.0], 0.0, 0.0)), 10.0));
        assert!(has_moved(&home, &with(Pose::new([0.0, 0.1, 0.0], 0.0, 0.0)), 10.0));
        assert!(has_moved(&home, &with(Pose::new([0.0; 3], 0.1, 0.0)), 10.0));
        assert!(has_moved(&home, &with(Pose::new([0.0; 3], 0.0, 0.5)), 10.0));
    }

    #[test]
    fn a_way_through_a_triangle_crosses_it_and_one_beside_it_or_short_of_it_does_not() {
        let wall = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
        assert!(crosses([0.5, 0.5, -1.0], [0.5, 0.5, 1.0], &wall));
        assert!(!crosses([3.0, 3.0, -1.0], [3.0, 3.0, 1.0], &wall), "beside it");
        assert!(!crosses([0.5, 0.5, -2.0], [0.5, 0.5, -1.0], &wall), "it ends before it");
        assert!(!crosses([0.0, 0.0, 1.0], [1.0, 1.0, 1.0], &wall), "along it, above");
    }

    #[test]
    fn the_grid_of_walls_finds_what_every_wall_alone_would_find() {
        let wall = |x: f64| [[x, -1.0, -1.0], [x, 3.0, -1.0], [x, -1.0, 3.0]];
        let walls = Walls::new((0..40).map(|number| wall(f64::from(number))).collect(), 40.0);
        assert!(walls.crossed([4.5, 0.0, 0.0], [5.5, 0.0, 0.0]), "through the wall at 5");
        assert!(!walls.crossed([4.1, 0.0, 0.0], [4.9, 0.0, 0.0]), "between two walls");
        assert!(!walls.crossed([4.5, 9.0, 9.0], [5.5, 9.0, 9.0]), "beside all of them");
        assert!(walls.crossed([-500.0, 0.0, 0.0], [500.0, 0.0, 0.0]), "a way through many boxes");
        assert!(!Walls::default().crossed([0.0; 3], [1.0; 3]), "no walls at all");
        let tiny = Walls::new(vec![wall(5.0)], 1e-6);
        assert_eq!((tiny.wide.len(), tiny.boxes.len()), (1, 0), "a wall through too many boxes");
        assert!(tiny.crossed([-1e9, 0.0, 0.0], [1e9, 0.0, 0.0]), "more boxes than a number holds");
        assert!(
            tiny.crossed([4.9999999, 0.0, 0.0], [5.0000001, 0.0, 0.0]),
            "a short way, a wide wall"
        );
        assert!(!tiny.crossed([4.9999999, 9.0, 9.0], [5.0000001, 9.0, 9.0]), "and beside it");
    }

    #[test]
    fn whole_turns_return_home_but_do_not_hide_a_remaining_yaw_or_pan() {
        let home = Camera::new([0.0; 3], 1.0).eye();
        for turns in [-2.0, -1.0, 1.0, 2.0] {
            let mut view = home;
            view.yaw += turns * std::f64::consts::TAU;
            assert_eq!(Stray::new(&view, &home, 2.0).told(), "home again");
            view.yaw -= 0.001;
            view.pan[0] += 1.0;
            assert_eq!(Stray::new(&view, &home, 2.0).told(), "NOT home: yaw 0.0010, pan 1.0000");
        }
    }

    #[test]
    fn a_camera_that_did_not_move_is_home_and_one_that_did_says_what_is_off() {
        let camera = Camera::new([0.0; 3], 1.0);
        assert_eq!(Stray::new(&camera.eye(), &camera.eye(), 2.0).told(), "home again");
        let mut moved = camera.eye();
        (moved.yaw, moved.pan[1]) = (moved.yaw + 0.5, 3.0);
        let told = Stray::new(&moved, &camera.eye(), 2.0).told();
        assert_eq!(told, "NOT home: yaw 0.5000, pan 3.0000");
    }

    /// Until 2026-12-27 the check looked where the camera is while the picture still gave way to
    /// the blow with which the pieces shut, and said of nearly every show that it is not home.
    #[test]
    fn the_check_waits_until_the_picture_has_settled_after_the_last_blow() {
        let mut camera = Camera::new([0.0; 3], 1.0);
        camera.size = [1920.0, 1080.0];
        let (home, mut thud) = (camera.eye(), anno_effects::thud::Thud::new());
        thud.slam(1.0, true);
        let (mut pictures, mut furthest) = (0, 0.0_f64);
        loop {
            let lowered = thud.step(1.0 / PACE, camera.size[1]);
            camera.pan[1] = home.pan[1] + lowered.unwrap_or(0.0);
            furthest = furthest.max(Stray::new(&camera.eye(), &home, 2.0).0[3].1);
            pictures += 1;
            // Neither a show nor a film: only the picture that gives way.
            if is_over(false, false, lowered.is_some()) || pictures == LONGEST {
                break;
            }
        }
        assert!(furthest > 0.5, "the blow moves the picture: {furthest}");
        assert!((2..LONGEST).contains(&pictures), "{pictures} pictures");
        assert_eq!(Stray::new(&camera.eye(), &home, 2.0).told(), "home again");
    }
}
