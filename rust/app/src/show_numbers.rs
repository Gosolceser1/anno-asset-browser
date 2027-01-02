//! Every show played by numbers, without a window and without the film of what falls onto each
//! other, which the card works out: what jumps, how long nothing moves, how the camera turns.
use anno_effects::film_camera::{FilmCamera, Playing};
use anno_effects::shape::{minus, plus};
use anno_files::whole_chain::Chains;

use super::*;
use crate::artillery::Artillery;
use crate::carried::{Moved, Stand};
use crate::{camera::Camera, plays::Picks, shelf::Shelf, ways_in::WaysIn};

#[path = "who_reacts.rs"]
mod reacts;

/// Which share of a square picture the ship covers, as if it filled the ellipsoid in its box.
fn covered([eye, at]: View, own: &airship::Now, ship: &Block) -> f64 {
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    };
    let unit = |a: [f64; 3]| {
        let long = a.iter().map(|own| own * own).sum::<f64>().sqrt();
        a.map(|own| own / long)
    };
    let ahead = unit(minus(at, eye));
    let side = unit(cross(ahead, [0.0, 1.0, 0.0]));
    let up = cross(side, ahead);
    let half: [f64; 3] = std::array::from_fn(|i| 0.5 * (ship.high[i] - ship.low[i]));
    // Into the ball that the ship is then.
    let into = |a: [f64; 3]| {
        let ([x, z], [a, b, c]) = (own.way, a);
        [(a * z - c * x) / half[0], b / half[1], (a * x + c * z) / half[2]]
    };
    let from = into(minus(eye, own.place));
    let dot = |a: [f64; 3], b: [f64; 3]| (0..3).map(|i| a[i] * b[i]).sum::<f64>();
    let (many, wide) = (40, (0.5 * crate::camera::FIELD).tan());
    let hits = (0..many * many).filter(|own| {
        let [x, y] = [own % many, own / many]
            .map(|own| ((own as f64 + 0.5) / many as f64 * 2.0 - 1.0) * wide);
        let ray = into(std::array::from_fn(|i| ahead[i] + x * side[i] + y * up[i]));
        let (a, b, c) = (dot(ray, ray), dot(ray, from), dot(from, from) - 1.0);
        let root = b * b - a * c;
        root > 0.0 && (c < 0.0 || -b > 0.0)
    });
    hits.count() as f64 / (many * many) as f64
}

#[test]
fn the_film_arc_does_not_redirect_the_planned_pieces() {
    for front in [0.0, 0.8, 3.5] {
        assert_eq!(side_of("Whirlwind", front), Some(front + 0.5 * (0.4 - 0.3)));
        assert_eq!(side_of("Blown up", front), Some(front));
        assert_eq!(side_of("Collapsing into a heap", front), Some(front));
    }
}

#[test]
#[ignore = "reads the game"]
fn the_airship_never_fills_the_picture() {
    let games = std::env::var("ANNO_GAMES").expect("ANNO_GAMES");
    let folder = std::path::Path::new(games.split(';').next().unwrap());
    let shelf = Shelf::read(folder).unwrap();
    let ship =
        Artillery::read(folder, &std::collections::HashMap::new()).unwrap().airship.unwrap().own;
    for file in [
        "data/graphics/buildings/residence/residence_tier02_01/residence_tier02_01.cfg",
        "data/graphics/buildings/production/heavy_04/heavy_04.cfg",
    ] {
        let mut model = shelf.model(file, Picks::default()).unwrap();
        let pieces = Pieces::new(&mut model).unwrap();
        let weapons = Weapons { airship: Some(ship), ..Weapons::default() };
        let manner = Manner::of_1800(Vec::new(), None);
        let stone = anno_effects::stone::OF_1800;
        for toward in [[0.7, 0.7], [-1.0, 0.0], [0.0, -1.0]] {
            let show = Show::new(pace::BOMBED, &pieces, toward, &manner, &stone, weapons);
            let show = show.unwrap();
            let (middle, far) = (pieces.whole().middle(), 1.3 * pieces.whole().diagonal());
            let [x, y, z] = middle;
            let last = [[x + toward[0] * far, y + 0.5 * far, z + toward[1] * far], middle];
            let mut most = (0.0, 0.0);
            for step in 0..250 {
                let at = step as f64 * 0.05;
                let share = covered(show.ride(at, last), &show.airship(at).unwrap(), &ship.ship);
                if share > most.0 {
                    most = (share, at);
                }
            }
            println!("{file} {toward:?}: {:.2} at {:.2} s", most.0, most.1);
            assert!(most.0 < 0.36, "the hull fills the picture");
        }
    }
}

/// The hum of the airship on the way of the film camera: how loud each side hears it, in decibels
/// below what fits. Once as it flies, and once as if it stood where it was first seen. The game
/// draws parts of the sound by chance, so each second is the mean of many runs.
#[test]
#[ignore = "reads the game"]
fn the_airship_is_heard_from_where_it_flies() {
    use anno_sound::happens::{What, Whose};
    use anno_sound::{clip::RATE, ear, library::Library, mixer::Mixer};

    const STEPS: usize = 20; // a second
    const SECONDS: usize = 11;
    const RUNS: usize = 12;
    const QUIET: f64 = 0.01; // so that nothing is cut off
    let games = std::env::var("ANNO_GAMES").expect("ANNO_GAMES");
    let folder = std::path::Path::new(games.split(';').next().unwrap());
    let sounds = std::sync::Arc::new(Library::open(folder).unwrap());
    let ship = Artillery::read(folder, &std::collections::HashMap::new()).unwrap();
    let ship = ship.airship.unwrap().own;
    let file = "data/graphics/buildings/residence/residence_tier02_01/residence_tier02_01.cfg";
    let mut model = Shelf::read(folder).unwrap().model(file, Picks::default()).unwrap();
    let pieces = Pieces::new(&mut model).unwrap();
    let weapons = Weapons { airship: Some(ship), ..Weapons::default() };
    let (manner, stone) = (Manner::of_1800(Vec::new(), None), anno_effects::stone::OF_1800);
    let show = Show::new(pace::BOMBED, &pieces, [0.7, 0.7], &manner, &stone, weapons).unwrap();
    let (middle, away) = (pieces.whole().middle(), 1.3 * pieces.whole().diagonal());
    let last = [[middle[0] + 0.7 * away, middle[1] + 0.5 * away, middle[2] + 0.7 * away], middle];
    let whose = Whose::File(airship::SHIP.into());
    let found = sounds.happens(&whose, What::Moves, &Default::default());
    assert!(!found.is_empty(), "the airship has no sound");
    for flies in [true, false] {
        let (mut sums, mut ears) = ([[0.0; 2]; SECONDS], [0.0; SECONDS]);
        for _ in 0..RUNS {
            let place = ear::Stands::from(show.airship(0.0).unwrap().place);
            let mut plays = None;
            for step in 0..SECONDS * STEPS {
                let at = step as f64 / STEPS as f64;
                let ([eye, to], now) = (show.ride(at, last), show.airship(at).unwrap());
                let (ahead, long) = (minus(to, eye), far(to, eye));
                let ahead = ahead.map(|own| own / long);
                sounds.looks(ear::View { place: eye, ahead, edges: None });
                if flies {
                    place.moves(now.place);
                }
                ears[step / STEPS] = sounds.ears().values(&place)[&0];
                let plays = plays.get_or_insert_with(|| {
                    let all = found.iter().map(|own| sounds.makes(own, "", place.clone())(0.0));
                    Mixer::new(all.collect(), sounds.ears())
                });
                for frame in plays.render(RATE as usize / STEPS, QUIET * now.shown()) {
                    let sums = &mut sums[step / STEPS];
                    (0..2).for_each(|side| sums[side] += f64::from(frame[side]).powi(2));
                }
            }
        }
        println!("HUM {}", if flies { "as it flies" } else { "from one place" });
        for (second, (own, ear)) in sums.iter().zip(ears).enumerate() {
            let [left, right] = own.map(|own| {
                let own = (own / f64::from(RATE) / RUNS as f64).sqrt() / QUIET;
                20.0 * (own / f64::from(i16::MAX)).max(1e-5).log10()
            });
            println!("{second:3} s, {ear:5.1} from the ear: left {left:6.1}, right {right:6.1}");
        }
    }
    println!("PROBLEMS {:?}", sounds.problems());
}

const PICTURES: f64 = 60.0; // a second
const COMES_HOME: f64 = 15.0; // seconds after the end: half around the model is a long way

/// MANY: only what is wrong is told.
macro_rules! tell {
    ($($own:tt)*) => {
        if std::env::var_os("MANY").is_none() {
            println!($($own)*);
        }
    };
}
const THREADS: usize = 4; // that play shows at the same time
const POINTS: usize = 600; // of the model that are followed
const STILL: f64 = 0.0004; // of its size in a picture: so little is no movement to the eye
const FRONT: f64 = 0.8; // the yaw before the front of each model
const WIDE: f64 = 1.6; // times as wide as high a picture is

fn far(a: [f64; 3], b: [f64; 3]) -> f64 {
    minus(a, b).iter().map(|own| own * own).sum::<f64>().sqrt()
}

/// What was the largest, and when.
#[derive(Default)]
struct Most(f64, f64);

impl Most {
    fn is(&mut self, own: f64, at: f64) {
        if own > self.0 {
            *self = Self(own, at);
        }
    }
}

struct Films {
    camera: Camera,
    film: FilmCamera,
    before: Option<([f64; 3], [f64; 3], f64)>,
    /// Degrees a second that it turns, how much that changes in one picture, and sizes a second
    /// that it goes.
    turns: Most,
    kicks: Most,
    goes: Most,
    /// The first and the last of them in this picture.
    rate: (f64, f64),
}

impl Films {
    fn sees(&mut self, size: f64, at: f64) {
        let place = self.camera.stands();
        let place = place.unwrap_or_else(|| panic!("no place for {:?}", self.camera.eye())).0;
        let view = self.camera.matrices().1;
        let ahead = [-view[2], -view[6], -view[10]];
        if let Some((from, before, rate)) = self.before {
            let turned = 2.0 * (0.5 * far(ahead, before)).min(1.0).asin();
            let now = turned.to_degrees() * PICTURES;
            self.turns.is(now, at);
            self.kicks.is((now - rate).abs(), at);
            let goes = far(place, from) / size * PICTURES;
            self.goes.is(goes, at);
            self.rate = (now, goes);
            self.before = Some((place, ahead, now));
        } else {
            self.before = Some((place, ahead, 0.0));
        }
    }
}

/// Where in a picture a *point* is, -1 and 1 at its edges. None: behind the camera.
fn on_it([eye, ahead]: View, point: [f64; 3]) -> Option<[f64; 2]> {
    let long = ahead[0].hypot(ahead[2]).max(1e-9);
    let side = [-ahead[2] / long, 0.0, ahead[0] / long];
    let up = [-ahead[1] * ahead[0] / long, long, -ahead[1] * ahead[2] / long];
    let own = minus(point, eye);
    let along = |way: [f64; 3]| (0..3).map(|axis| own[axis] * way[axis]).sum::<f64>();
    let deep = along(ahead) * (0.5 * crate::camera::FIELD).tan();
    (deep > 0.0).then(|| [along(side) / deep / WIDE, along(up) / deep])
}

/// Whether that *piece* is blown off or struck at about that second: then it goes all at once.
fn is_thrown(show: &Show, piece: usize, gone: f64) -> bool {
    let (Plan::Apart(own), Some(played)) = (&show.plan, show.played(gone)) else { return false };
    let core = own.flight.pieces[piece].way.map(|way| own.flight.ways[way].core());
    let begins = core.filter(|own| own.top > own.lets_go).and_then(|own| own.lets_go);
    begins.is_some_and(|at| (played - at).abs() < 3.0 / PICTURES)
}

/// Whether a thing of that *size* around *at* is in it, and not only as a dot.
fn is_seen(eye: View, at: [f64; 3], size: f64) -> bool {
    on_it(eye, at).is_some_and(|own| own.iter().all(|own| own.abs() < 1.0))
        && size / far(at, eye[0]).max(1e-9) > 0.02
}

/// Which share of all these places, each with how much of it is there, is in such a picture. All of
/// it within the box of the *whole*: there one sees walls and seats, of which these are the middles.
fn in_picture(eye: View, all: &[([f64; 3], f64)], whole: &Block) -> f64 {
    if (0..3).all(|at| (whole.low[at]..whole.high[at]).contains(&eye[0][at])) {
        return 1.0;
    }
    let is = |own: &&([f64; 3], f64)| own.1 > 0.1 && is_seen(eye, own.0, f64::INFINITY);
    all.iter().filter(is).count() as f64 / all.len().max(1) as f64
}

/// Which share of what is there of these places is beside such a picture; 0 when less than half
/// of all is there.
fn beside_it(eye: View, all: &[([f64; 3], f64)]) -> f64 {
    let there: Vec<_> = all.iter().filter(|own| own.1 > 0.5).collect();
    if there.len() * 2 < all.len() || there.is_empty() {
        return 0.0;
    }
    let off = there.iter().filter(|own| !is_seen(eye, own.0, f64::INFINITY)).count();
    off as f64 / there.len() as f64
}

/// Which share of the picture a frame around these *points* takes.
fn framed(eye: View, points: impl Iterator<Item = [f64; 3]>) -> f64 {
    let (mut low, mut high) = ([1.0_f64; 2], [-1.0_f64; 2]);
    for own in points.filter_map(|own| on_it(eye, own)) {
        for at in 0..2 {
            low[at] = low[at].min(own[at]).max(-1.0);
            high[at] = high[at].max(own[at]).min(1.0);
        }
    }
    (0..2).map(|at| 0.5 * (high[at] - low[at]).max(0.0)).product()
}

/// Points all over the box of that *gun* at *place* that fires in the way *away*.
fn all_over(gun: &Cannon, place: Way, away: [f64; 2]) -> impl Iterator<Item = Way> {
    let (own, Block { low, high }) = (*gun, gun.block);
    (0..216).map(move |at| {
        let share = [at % 6, at / 6 % 6, at / 36].map(|own| f64::from(own) / 5.0);
        let point = std::array::from_fn(|axis| low[axis] + share[axis] * (high[axis] - low[axis]));
        own.at(place, point, away)
    })
}

/// Play the show with that *name* and tell it in one line. *around*: the camera first goes once
/// around the model. What is wrong with it: *faults*.
fn played(
    name: &str,
    pieces: &Pieces,
    [stands, ground, somebody]: [&[Stand]; 3],
    (room, around): (Option<Arc<Room<'static>>>, bool),
    weapons: &Weapons,
    new: &dyn Fn(&str) -> Option<Show>,
    faults: &mut Vec<String>,
) {
    let mut must = |is_right: bool, what: &str| {
        if !is_right {
            faults.push(format!("{name}: {what}"));
        }
    };
    let Some(mut show) = new(name) else { return must(false, "does not begin") };
    let (whole, size) = (pieces.whole(), pieces.whole().diagonal());
    let mut camera = Camera::new(whole.middle(), 0.5 * size);
    camera.size = [3840.0, 2160.0];
    let [turns, kicks, goes, mut jumps, mut idle] = std::array::from_fn(|_| Most::default());
    let mut films = Films {
        camera,
        film: FilmCamera::default(),
        before: None,
        turns,
        kicks,
        goes,
        rate: (0.0, 0.0),
    };
    let cracks: Vec<_> = show.ruins.breaks.pieces.iter().map(|own| own.cracks).collect();
    let mut when: Vec<_> = cracks.iter().flatten().collect();
    when.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let some = when.iter().step_by((when.len() / 8).max(1));
    let some: Vec<_> = some.map(|own| format!("{:.1}-{:.1}", own[0], own[1])).collect();
    tell!("SHOW {name}: {} of {} that break crack: {}", when.len(), cracks.len(), some.join(" "));
    if let Some(falls) = &show.falls {
        let none = (0..pieces.blocks.len()).filter(|&own| falls.collisions.falls(own).is_none());
        let none = none.filter(|own| !pieces.split.ground[*own] && !pieces.people.contains(own));
        let none: Vec<_> = none.map(|own| own.to_string()).collect();
        let many = falls.collisions.bodies();
        tell!("SHOW {name}: {many} bodies fall; without one: piece {}", none.join(" "));
    }
    // The card works all of it out, until what goes last lies still.
    if let Some(job) = show.job() {
        let last = job.bodies.iter().filter_map(|own| own.free).fold(0.0, f64::max);
        let left = job.ends() - last;
        tell!("SHOW {name}: {:.1} s worked out, {left:.1} after the last falls", job.ends());
        must(left > 3.0, "something is still falling when all stops");
    }
    let (first_shot, mut early) = (show.first_shot(), 0.0);
    if let Some((shot, stage)) = show.filmed(room.clone()) {
        let mut eye = films.camera.eye();
        let how = Playing { alone: false, front: Some(FRONT), around };
        early = shot.early;
        films.film.play(&mut eye, shot, stage, how, 0.0);
        films.camera.follows(&eye);
    }
    let (mut poses, mut places) = (Vec::new(), [Vec::new(), Vec::new()]);
    let (mut now, mut rests, mut waited) = (0.0, 0.0, 0.0);
    let (mut stood, mut stands_longest, mut inside) = (0.0, Most::default(), 0.0);
    let (mut hull, mut comes, mut there) = (Most::default(), None, None);
    let mut leaper = String::new();
    let home = Moved { poses: &[], thrown: &[], ruins: None, floor: None };
    let at_home: Vec<_> = stands.iter().map(|own| (own.now(&home).place, 1.0)).collect();
    // Until all is gone, and until it is back.
    let (mut empty, mut empties, mut empties_after) = (0.0, Most::default(), Most::default());
    let nowhere = Block { low: [0.0; 3], high: [0.0; 3] };
    // How much is beside the picture at the most, and the longest time that it is a tenth.
    let (mut lost, mut offs, mut longest) = (0.0, Most::default(), Most::default());
    // The tip of a chimney that comes out of the ground is something to see already.
    let shows = |share: f64| share > 0.02 || share * stands.len() as f64 > 2.5;
    // TELLS: a part of the name of the show whose pictures are told four times a second.
    let tells = std::env::var("TELLS").is_ok_and(|own| name.contains(&own));
    let tell = |[at, now]: [f64; 2], [building, ship]: [f64; 2], has: bool, rate: (f64, f64)| {
        if tells && (now * PICTURES).round() % 15.0 == 0.0 {
            tell!(
                "SHOW {at:6.2} {now:6.2}: building {building:.2}, ship or gun {ship:.2}, more: {has}; \
                 the camera turns {:.1}, goes {:.3}",
                rate.0,
                rate.1
            );
        }
    };
    if let (Plan::Apart(own), true) = (&show.plan, tells) {
        let mut all: Vec<_> = own.flight.ways.iter().map(|own| own.core()).collect();
        all.sort_by(|a, b| b.ends.total_cmp(&a.ends));
        for own in all.iter().take(8) {
            let Block { low, high } = own.block;
            tell!(
                "SHOW goes from {:.2} to {:.2}, weighs {:.2}: {low:.1?} to {high:.1?}",
                own.starts,
                own.ends,
                own.weight
            );
        }
    }
    let calm = show.calm();
    let mut last = Vec::new();
    while now < 120.0 {
        now += 1.0 / PICTURES;
        if films.film.there() {
            there.get_or_insert(now);
        }
        let hanging = films.film.wants_way().then_some(&pieces.hanging);
        if let Some(hangs) = hanging.and_then(|own| show.hangs(&own.0, &own.1)) {
            films.film.look_for_way(move || hangs);
            films.film.waits_for_way();
        }
        show.waits_for(&films.film, now);
        let (gone, nears) = (show.gone(now), show.nears(now));
        let mut eye = films.camera.eye();
        films.film.step(&mut eye, Some((&show as &dyn Plays, nears)), now);
        films.camera.follows(&eye);
        let at = if show.began.is_none() { -now } else { gone };
        films.sees(size, at);
        let from = films.camera.stands().unwrap().0;
        let eye = [from, films.before.unwrap().1];
        if let Some(room) = &room {
            inside += f64::from(u8::from(room.shows_floor(from))) / PICTURES;
        }
        // What one sees move beside the pieces: the camera, the ship, the crews and what flies.
        let mut moves = films.rate.0 >= 1.0 || films.rate.1 >= 0.01;
        let (mut has, mut of_ship) = (false, 0.0);
        if let Some((own, ship)) = show.airship(nears).zip(weapons.airship) {
            // It stays in the air while the building comes back, but is not drawn any more.
            let share = covered([from, plus(from, eye[1])], &own, &ship.ship);
            let share = if own.shown() > 0.0 { share } else { 0.0 };
            hull.is(share, at);
            comes.get_or_insert((far(own.place, pieces.whole().middle()) / size, now));
            moves |= share > 0.0;
            of_ship = share;
            let long = far(ship.bomb.low, ship.bomb.high);
            let bomb =
                |bomb: &anno_effects::raid::Falling| is_seen(eye, bomb.place, bomb.larger * long);
            has |= share > 0.01 || own.falling.iter().any(bomb);
        }
        if let Some((row, own)) = show.guns(nears).zip(weapons.cannon) {
            let share = |place: &Way| framed(eye, all_over(&own, *place, row.away));
            let gun = row.places.iter().map(share).fold(0.0, f64::max);
            moves |= gun > 0.01;
            has |= gun > 0.01;
            of_ship = gun;
        }
        if let Some(own) = show.volcano(now) {
            // Its crater smokes all the time.
            let [x, y, z] = own.stands;
            let high = weapons.volcano.map_or(0.0, |of| own.larger * of.crater[1]);
            let rock = |own: &Seen| own.flies && is_seen(eye, own.place, 2.0 * own.thick);
            let is_there = is_seen(eye, [x, y + high, z], f64::INFINITY);
            if tells && (now * PICTURES).round() % 15.0 == 0.0 {
                let visible = own.rocks.iter().filter(|own| rock(&own.0)).count();
                tell!(
                    "VOLCANO projection first={around} t={now:.2} played={:.2} \
                     crater={is_there} rocks={visible}",
                    own.played
                );
            }
            moves |= is_there || own.rocks.iter().any(|own| rock(&own.0));
            has |= is_there;
        }
        let flying = show.flying(gone);
        moves |= !flying.is_empty();
        has |= flying.iter().any(|own| is_seen(eye, own.place, 2.0 * own.thick));
        if show.began.is_none() {
            waited = now;
            stood = if moves { 0.0 } else { stood + 1.0 / PICTURES };
            stands_longest.is(stood, at);
            let building = in_picture(eye, &at_home, &whole);
            empty = if has || shows(building) { 0.0 } else { empty + 1.0 / PICTURES };
            empties.is(empty, at);
            tell([at, now], [building, of_ship], has, films.rate);
            continue;
        }
        if gone >= show.seconds() {
            break;
        }
        // A whirlwind, and a black hole that has begun to swallow, are something to see by themselves.
        let round = |own: &anno_effects::twister::Cloud| {
            own.thick > 0.05 && is_seen(eye, own.place, 2.0 * own.size)
        };
        let hole = show.hole(gone).is_some_and(|own| is_seen(eye, own.middle, 2.0 * own.wide));
        let draws = hole || show.twister(gone).iter().any(round);
        moves |= draws;
        has |= draws;
        let floor = show.at(gone, &[], &mut poses);
        let moved = Moved { poses: &poses, thrown: &show.thrown, ruins: Some(&show.ruins), floor };
        let own: Vec<_> = stands.iter().map(|own| own.now(&moved)).collect();
        let seen: Vec<_> = own.iter().map(|own| (own.place, own.share)).collect();
        // The ground goes as the last of some shows, and comes back: that is to be seen too, and so
        // is somebody who flies.
        let goes = |all: &[Stand]| {
            let own = all.iter().map(|own| (own.now(&moved), own.now(&home).place));
            let own = own.filter(|(own, home)| {
                let is_off = far(own.place, *home) > 0.02 * size || own.share < 0.9;
                is_off && own.share > 0.1 && is_seen(eye, own.place, f64::INFINITY)
            });
            own.count() * 10 > all.len()
        };
        let goes = goes(ground) || goes(somebody);
        moves |= goes;
        has |= goes;
        if !last.is_empty() {
            let mut most = 0.0_f64;
            for (at, ((place, share), (from, was))) in seen.iter().zip(&last).enumerate() {
                if *share <= 0.02 || *was <= 0.02 {
                    continue;
                }
                let step = far(*place, *from) / size;
                most = most.max(step);
                // A jump is many times as far as the picture before.
                let had = places[1].get(at).map_or(step, |old| far(*from, *old) / size);
                let leaps = step > 0.02 && step > 5.0 * had;
                if leaps && !is_thrown(&show, stands[at].piece, gone) {
                    if step > jumps.0 {
                        leaper =
                            format!("by {step:.3} of its size at {gone:.2} s: {:?}", stands[at]);
                    }
                    jumps.is(step, gone);
                }
            }
            rests = if most < STILL { rests + 1.0 / PICTURES } else { 0.0 };
            if gone < calm || gone > calm + 4.0 {
                idle.is(rests, gone);
            }
            stood = if moves || most >= STILL { 0.0 } else { stood + 1.0 / PICTURES };
            let building = in_picture(eye, &seen, &nowhere);
            empty = if has || shows(building) { 0.0 } else { empty + 1.0 / PICTURES };
            tell([gone, now], [building, of_ship], has, films.rate);
            if gone < calm {
                stands_longest.is(stood, gone);
                empties.is(empty, gone);
            }
            empties_after.is(empty, gone);
            let beside = beside_it(eye, &seen);
            offs.is(beside, gone);
            lost = if beside > 0.1 { lost + 1.0 / PICTURES } else { 0.0 };
            longest.is(lost, gone);
        }
        places[1] = std::mem::replace(&mut last, seen).into_iter().map(|own| own.0).collect();
    }
    // Then the camera still looks at it for a moment and goes home.
    let over = now;
    films.film.show_is_over();
    while films.film.plays() && now < over + COMES_HOME {
        now += 1.0 / PICTURES;
        let mut eye = films.camera.eye();
        films.film.step(&mut eye, None, now);
        films.camera.follows(&eye);
        films.sees(size, show.seconds() + now - over);
        let sees = room.as_ref().is_some_and(|own| own.shows_floor(films.before.unwrap().0));
        inside += f64::from(u8::from(sees)) / PICTURES;
    }
    tell!("SHOW {name}: the camera is home {:.1} s after the end", now - over);
    must(!films.film.plays(), "the camera does not come home");
    if let Plan::Apart(own) = &show.plan {
        let release = own.times.clock.shown(own.cut_from);
        tell!(
            "SHOW {name}: first release {release:.2} s, all lies until {:.2} s",
            own.times.returns
        );
        if matches!(name, "Blown up" | "Collapsing into a heap") {
            must(show.told(release) == 0.0, "shot moved before the first release");
            must(show.told(own.times.returns) == 1.0, "shot did not settle before reversal");
        }
    }
    let ends = last.iter().zip(stands).filter(|(own, _)| own.1 > 0.02);
    let off = ends.map(|(own, stand)| far(own.0, stand.now(&home).place) / size);
    let off = off.fold(0.0, f64::max);
    let Films { turns, kicks, goes, .. } = films;
    tell!(
        "SHOW {name:44} {:5.1} s, waits {waited:4.1}, jump {:.3} at {:.2}, still {:.2} until \
         {:.2}, at the end {off:.3} off; camera turns {:.0} at {:.2}, kicks {:.0} at {:.2}, goes \
         {:.2} at {:.2}",
        show.seconds(),
        jumps.0,
        jumps.1,
        idle.0,
        idle.1,
        turns.0,
        turns.1,
        kicks.0,
        kicks.1,
        goes.0,
        goes.1,
    );
    must(off < 1e-3, &format!("it ends with a leap of {off:.3} sizes"));
    tell!(
        "SHOW {name}: nothing at all moves for {:.2} s until {:.2}",
        stands_longest.0,
        stands_longest.1
    );
    tell!(
        "SHOW {name}: nothing is in the picture for {:.2} s until {:.2}, with the way back {:.2} s \
         until {:.2}",
        empties.0,
        empties.1,
        empties_after.0,
        empties_after.1
    );
    // What comes out of the ground is too low for these points at first; films show it there.
    let low = ["Growing out of the ground", "Clockwork, screwed out of the ground"];
    let most = if low.contains(&name) { 0.8 } else { 0.5 };
    let told = format!(
        "a picture is empty for {:.2} s until {:.2} s, with the way back {:.2} s until {:.2} s",
        empties.0, empties.1, empties_after.0, empties_after.1
    );
    must(empties.0 < most && empties_after.0 < 1.0, &told);
    tell!(
        "SHOW {name}: at the most {:.2} of it is beside the picture, at {:.2}; more than a tenth \
         for {:.2} s until {:.2}",
        offs.0,
        offs.1,
        longest.0,
        longest.1
    );
    if let Some(first) = first_shot {
        // The camera says that it is there so much earlier.
        let (falls, there) = (show.began.unwrap() + first, there.unwrap() + early);
        let after = falls - there;
        tell!(
            "SHOW {name}: around first: {around}; the first shot {falls:.1} s after the start, \
             {after:.2} s after the camera is there"
        );
        if let Some((away, at)) = comes {
            tell!(
                "SHOW {name}: the ship first {away:.1} sizes away at {at:.2} s; its hull takes \
                 {:.2} of the picture at {:.2}",
                hull.0,
                hull.1
            );
            let told = format!("the hull fills {:.2} of the picture at {:.2} s", hull.0, hull.1);
            must(hull.0 < 0.36, &told);
        }
        let told = format!("the first shot comes {after:.2} s after the camera");
        must((0.0..0.5).contains(&after), &told);
    }
    if room.is_some() {
        tell!("SHOW {name}: its floor is seen for {inside:.1} s");
        must(inside > 1.0, "it never shows the inside");
    }
    let told =
        format!("nothing moves for {:.2} s until {:.2} s", stands_longest.0, stands_longest.1);
    must(stands_longest.0 < 1.0, &told);
    must(jumps.0 == 0.0, &format!("something leaps, {leaper}"));
    let told = format!(
        "the camera turns too fast: {:.0} at {:.2} s, kicks {:.0} at {:.2} s",
        turns.0, turns.1, kicks.0, kicks.1
    );
    must(turns.0 < 80.0 && kicks.0 < 10.0, &told);
}

/// How far a gun and its crew go from one picture to the next at the most, as a share of its size:
/// when they no longer wait but fire, when they have fired, and else while they fire.
fn goes_over(own: &Artillery) -> String {
    let (both, figures) = (own.both(), [&own.waits, &own.fires]);
    let at = |since: f64| -> Vec<Way> {
        let does = own.does(since, 3.0 + since);
        let (figure, mut bones) = (figures[does.figure], Vec::new());
        figure.pose_after(does.before.as_ref(), does.seconds, &mut bones);
        let bones: Vec<_> = bones.iter().map(|own| figure.stands_at(own)).collect();
        let all: Vec<Way> = figure.corners(&bones).collect();
        both.iter().map(|own| all[own[1 - does.figure]]).collect()
    };
    let (picture, ends) = (1.0 / 60.0, own.ends.unwrap_or(6.0));
    let (mut most, mut before) = ([(0.0, 0.0); 3], at(-2.0 * picture));
    for number in -1..(ends / picture) as i64 + 30 {
        let since = number as f64 * picture;
        let now = at(since);
        // What comes and goes, such as the stone in the sling, has no place while it is not there.
        let both = before.iter().zip(&now).filter(|(a, b)| **a != [0.0; 3] && **b != [0.0; 3]);
        let goes = both.map(|(a, b)| far(*a, *b)).fold(0.0, f64::max);
        let place = if since < 0.5 { 0 } else { 1 + usize::from(since < ends) };
        let goes = goes / own.cannon.size();
        if goes > most[place].0 {
            most[place] = (goes, since);
        }
        before = now;
    }
    let [fires, rests, else_] = most.map(|(goes, at)| format!("{goes:.4} at {at:.2} s"));
    format!(
        "{} of {} corners in both; it ends after {:?} s; at most {fires} when it begins, {rests} \
         when it is over, {else_} between",
        both.len(),
        own.fires.first_like.len(),
        own.ends,
    )
}

/// What a name of FILES begins with that means a whole scene, not one object.
const CHAIN: &str = "chain:";
const FARM: &str = "farm:";

/// What the shows of one game need beside the object.
struct Stage {
    shelf: Shelf,
    which: Which,
    weapons: Weapons,
    manner: Manner,
    stone: Stone,
}

impl Stage {
    fn read(folder: &std::path::Path, which: Which) -> Self {
        let own = Artillery::read(folder, &std::collections::HashMap::new()).ok();
        let cannon = own.as_ref().map(|own| own.cannon);
        if let Some(own) = &own {
            println!("SHOW == the shot leaves the gun after {:.2} s", own.leaves);
            println!("SHOW == from waiting to firing: {}", goes_over(own));
        }
        let volcano = own.as_ref().and_then(|own| own.volcano);
        let airship = own.and_then(|own| own.airship).map(|own| own.own);
        let (manner, stone) = match which {
            Which::Anno1800 => (Manner::of_1800(Vec::new(), None), anno_effects::stone::OF_1800),
            Which::Anno117 => (Manner::of_117(Vec::new()), anno_effects::stone::OF_117),
        };
        let weapons = Weapons { cannon, airship, volcano };
        Self { shelf: Shelf::read(folder).unwrap(), which, weapons, manner, stone }
    }

    /// Whether this game has it; a chain is asked for by its number when it is opened.
    fn has(&self, file: &str) -> bool {
        let game = &self.shelf.game;
        match file.strip_prefix(CHAIN) {
            Some(guid) => guid.parse().is_ok_and(|guid| {
                Chains::read(game).is_ok_and(|all| !all.regions(guid).is_empty())
            }),
            None => game.has(file.strip_prefix(FARM).unwrap_or(file)),
        }
    }

    /// *many* objects of all kinds, evenly out of all that there are.
    fn some(&self, many: usize) -> Vec<String> {
        let is_one = |own: &str| {
            ["/buildings/", "/units/", "/vehicle"].iter().any(|kind| own.contains(kind))
        };
        let names = self.shelf.game.names().filter(|own| own.ends_with(".cfg") && is_one(own));
        let mut all: Vec<String> = names.map(str::to_owned).collect();
        all.sort();
        let every = all.len().div_ceil(many).max(1);
        all.into_iter().step_by(every).collect()
    }

    /// The object of that *file*; after CHAIN the whole chain of that number with its streets and
    /// carts, after FARM the building with its fields.
    fn opened(&self, file: &str) -> Result<crate::model::Model, String> {
        if let Some(guid) = file.strip_prefix(CHAIN) {
            let guid = guid.parse().map_err(|_| format!("{file}: no number"))?;
            return crate::chain_scene::opened(&self.shelf, guid, Picks::default());
        }
        match file.strip_prefix(FARM) {
            Some(cfg) => crate::fields::opened(&self.shelf, cfg, Picks::default()),
            None => self.shelf.model(file, Picks::default()),
        }
    }

    /// Every show of the *file* that has *only* in its name; what is wrong. None: it cannot be shown.
    fn plays(&self, file: &str, only: &str) -> Option<Vec<String>> {
        let mut model = self.opened(file).ok()?;
        let pieces = Pieces::new(&mut model)?;
        if pieces.points.iter().all(Vec::is_empty) {
            return None; // only people walk there, or nothing is there at all
        }
        let room = WaysIn::of(&model, &pieces, &self.manner).room;
        let split = &pieces.split;
        let [stands, ground] = [false, true].map(|is_ground| -> Vec<Stand> {
            let own = pieces.points.iter().enumerate().filter(|(piece, _)| {
                split.ground[*piece] == is_ground && !pieces.people.contains(piece)
            });
            let on = |(piece, own): (usize, &Vec<Way>)| {
                own.iter().map(move |point| Stand::on(*point, piece, None)).collect::<Vec<_>>()
            };
            let all: Vec<Stand> = own.flat_map(on).collect();
            let every = (all.len() / POINTS).max(1);
            all.into_iter().step_by(every).collect()
        });
        // Who flies is to be seen as well. Nobody has points on walls: the corners and the middle.
        let has_none = |piece: &usize| !split.ground[*piece] && pieces.points[*piece].is_empty();
        let somebody = (0..pieces.blocks.len()).filter(has_none).flat_map(|piece| {
            let Block { low, high } = pieces.blocks[piece];
            let corner = move |own: usize| {
                std::array::from_fn(|axis| [low[axis], high[axis]][own >> axis & 1])
            };
            let middle = pieces.blocks[piece].middle();
            (0..8).map(corner).chain([middle]).map(move |own| Stand::on(own, piece, None))
        });
        let somebody: Vec<Stand> = somebody.collect();
        // Of a slab that is nothing but ground one looks at that.
        let stands = if stands.is_empty() { ground.clone() } else { stands };
        println!("SHOW == {file}: open from above: {}, {} points", room.is_some(), stands.len());
        let (lie, all) = (split.ground.iter().filter(|own| **own).count(), split.ground.len());
        println!("SHOW == {file}: {lie} of {all} pieces are ground");
        let make = |name: &str| {
            let side = side_of(name, FRONT)?;
            let toward = [side.sin(), side.cos()];
            Show::new(name, &pieces, toward, &self.manner, &self.stone, self.weapons)
        };
        let mut faults = Vec::new();
        let selected = |name: &&str| {
            if only.contains(';') {
                only.split(';').any(|wanted| wanted == *name)
            } else {
                name.contains(only)
            }
        };
        for name in names_of(Some(self.which)).filter(selected) {
            let shoots = [pace::SHELLED, pace::BOMBED, pace::ERUPTS].contains(&name);
            // What is put together is over before the camera would have been around it.
            let both = shoots
                || matches!(name, "Whirlwind" | "Blown up" | "Collapsing into a heap")
                || names_of(Some(self.which)).next() == Some(name);
            for around in [false, true].into_iter().take(1 + usize::from(both)) {
                let how = (room.clone(), around);
                let stands = [&stands[..], &ground[..], &somebody[..]];
                played(name, &pieces, stands, how, &self.weapons, &make, &mut faults);
            }
        }
        Some(faults)
    }
}

/// ANNO_GAMES: both. FILES: these objects, with ; between, `chain:<number>` and `farm:<file>` for a
/// whole scene; MANY: so many of each game, and then only
/// what is wrong is told; ONLY: a substring or exact titles separated by semicolons.
/// GAME: part of the folder of the only game.
#[test]
#[ignore = "reads the games"]
fn all_shows_are_played() {
    let told = |name: &str| std::env::var(name).unwrap_or_default();
    let (games, files, only) = (told("ANNO_GAMES"), told("FILES"), told("ONLY"));
    let (old, new) = games.split_once(';').unwrap();
    let residence = "residence_tier02_01/residence_tier02_01.cfg";
    let usual = [
        format!("data/graphics/buildings/residence/{residence}"),
        "data/graphics/buildings/production/heavy_04/heavy_04.cfg".to_owned(),
        format!("data/base/graphics/roman/buildings/residences/{residence}"),
        "data/base/graphics/roman/buildings/public/tavern/tavern_01.cfg".to_owned(),
    ];
    let wanted: Vec<_> =
        files.split(';').filter(|own| !own.is_empty()).map(str::to_owned).collect();
    let mut all = Vec::new();
    for (folder, which) in [(old, Which::Anno1800), (new, Which::Anno117)] {
        if !folder.contains(&told("GAME")) {
            continue;
        }
        let stage = Stage::read(folder.as_ref(), which);
        let files = match told("MANY").parse() {
            Ok(many) => stage.some(many),
            Err(_) if wanted.is_empty() => usual.to_vec(),
            Err(_) => wanted.clone(),
        };
        let files: Vec<_> = files.into_iter().filter(|own| stage.has(own)).collect();
        let (begun, next) = (std::time::Instant::now(), std::sync::atomic::AtomicUsize::new(0));
        let plays = || {
            let (mut found, mut left_out) = (Vec::new(), 0);
            while let Some(file) =
                files.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
            {
                let played = std::panic::AssertUnwindSafe(|| stage.plays(file, &only));
                match std::panic::catch_unwind(played) {
                    Ok(Some(own)) => {
                        found.extend(own.into_iter().map(|own| format!("{file}: {own}")));
                    }
                    Ok(None) => left_out += 1,
                    Err(_) => found.push(format!("{file}: the program stops")),
                }
            }
            (found, left_out)
        };
        let (mut faults, mut left_out) = (Vec::new(), 0);
        std::thread::scope(|scope| {
            let threads: Vec<_> = (0..THREADS).map(|_| scope.spawn(plays)).collect();
            for (found, none) in threads.into_iter().map(|own| own.join().unwrap()) {
                faults.extend(found);
                left_out += none;
            }
        });
        println!(
            "SHOW == {which:?}: {} objects in {:.1} s, {left_out} of them cannot be shown, {} faults",
            files.len(),
            begun.elapsed().as_secs_f64(),
            faults.len()
        );
        faults.sort();
        faults.iter().for_each(|own| println!("SHOW FAULT {own}"));
        all.extend(faults);
    }
    assert!(all.is_empty(), "{} faults", all.len());
}

/// ANNO_GAMES: of how many people nobody can say what they stand on, in every so-manieth object.
#[test]
#[ignore = "reads the installed games of ANNO_GAMES"]
fn who_stands_on_nothing() {
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let folder = std::path::Path::new(folder);
        let game = anno_files::game::Game::open(folder).unwrap();
        let own = game.names().filter_map(|own| own.strip_suffix(".fc"));
        let mut files: Vec<String> = own.map(|own| format!("{own}.cfg")).collect();
        files.retain(|own| own.contains("/buildings/") && game.has(own));
        files.sort();
        let only = std::env::var("ONLY").unwrap_or_default();
        files.retain(|own| own.contains(&only));
        let many = std::env::var("MANY").ok().and_then(|own| own.parse().ok()).unwrap_or(60);
        let every = (files.len() / many).max(1);
        let shelf = Shelf::read(folder).unwrap();
        let [mut all, mut up, mut held, mut flies] = [0; 4];
        for file in files.iter().step_by(every) {
            let Ok(mut model) = shelf.model(file, Picks::default()) else { continue };
            let Some(pieces) = Pieces::new(&mut model) else { continue };
            let (whole, none) = (pieces.whole(), std::collections::BTreeSet::new());
            let size = whole.diagonal();
            let riders = |blocks: &[anno_effects::shape::Block]| {
                anno_effects::weights::riders(blocks, &pieces.people, size, 0.0, &none)
            };
            let found = riders(&pieces.blocks);
            for &own in &pieces.people {
                let block = &pieces.blocks[own];
                let [x, _, z] = block.middle();
                let feet = [x, block.low[1], z];
                all += 1;
                if feet[1] <= anno_effects::weights::FLOOR * size {
                    continue;
                }
                up += 1;
                let Some(&on) = found.get(&own) else {
                    flies += 1;
                    let others = pieces.blocks.iter().enumerate();
                    let others = others.filter(|own| !pieces.people.contains(&own.0));
                    let far = others.map(|own| own.1.far(feet)).fold(f64::INFINITY, f64::min);
                    let high = block.high[1] - block.low[1];
                    println!("NOTHING {file}: {own} at {feet:.2?}, {high:.2} high, {far:.2} off");
                    continue;
                };
                let under = &pieces.blocks[on];
                let is_over = (under.low[0]..=under.high[0]).contains(&x)
                    && (under.low[2]..=under.high[2]).contains(&z);
                if !is_over {
                    held += 1;
                    let far = under.far(feet);
                    println!("BESIDE {file}: {own} at {feet:.2?}, {far:.2} from piece {on}");
                }
            }
        }
        println!("NOTHING == {all} people, {up} up, {held} beside something, {flies} on nothing");
    }
}

/// ANNO_GAMES: what is wider than that which it goes with, like the roof of a stall that is one
/// mesh with a beam, in every so-manieth object and in that of TAVERN.
#[test]
#[ignore = "reads the installed games of ANNO_GAMES"]
fn who_is_wider_than_its_host() {
    let own = std::env::var("TAVERN").unwrap_or_default();
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let folder = std::path::Path::new(folder);
        let game = anno_files::game::Game::open(folder).unwrap();
        let names = game.names().filter_map(|own| own.strip_suffix(".fc"));
        let mut files: Vec<String> = names.map(|own| format!("{own}.cfg")).collect();
        files.retain(|own| own.contains("/buildings/") && game.has(own));
        files.sort();
        let every = (files.len() / 60).max(1);
        let mut files: Vec<_> = files.into_iter().step_by(every).collect();
        files.extend(game.has(&own).then(|| own.clone()));
        let shelf = Shelf::read(folder).unwrap();
        for file in &files {
            let Ok(mut model) = shelf.model(file, Picks::default()) else { continue };
            let Some(pieces) = Pieces::new(&mut model) else { continue };
            let size = pieces.whole().diagonal();
            let sides = |own: &anno_effects::shape::Block| {
                let mut all: [f64; 3] =
                    std::array::from_fn(|at| (own.high[at] - own.low[at]) / size);
                all.sort_by(f64::total_cmp);
                all
            };
            for own in pieces.things() {
                let (thing, host) = (sides(&own.block), sides(&pieces.blocks[own.host]));
                if thing[1] > 0.03 && thing[1] > 1.5 * host[1] {
                    let at = own.block.middle().map(|own| own / size);
                    println!(
                        "WIDER {file}: {} on {}: {thing:.3?} on {host:.3?} at {at:.2?}",
                        own.number, own.host
                    );
                }
            }
        }
    }
}

/// ANNO_GAMES: whoever a blast throws over lies on the ground at the end, not in it: what is under
/// the ground is not drawn. Who stands on a piece goes with that: only the film knows where.
#[test]
#[ignore = "reads the installed games of ANNO_GAMES"]
fn who_is_thrown_over_lies_on_the_ground() {
    let games = std::env::var("ANNO_GAMES").unwrap();
    let folders: Vec<&str> = games.split(';').collect();
    let mut faults = Vec::new();
    for (which, file) in [
        (0, "data/dlc06/graphics/vehicle/animal_handler/animal_handler_colony_02_03_back.cfg"),
        (1, "data/base/graphics/roman/units/army/slinger_lean_m_01/slinger_lean_m_01.cfg"),
    ] {
        let games = [Which::Anno1800, Which::Anno117];
        let stage = Stage::read(folders[which].as_ref(), games[which]);
        let mut model = stage.shelf.model(file, Picks::default()).unwrap();
        let pieces = Pieces::new(&mut model).unwrap();
        let (manner, stone) = (&stage.manner, &stage.stone);
        let show = Show::new("Blown up", &pieces, [0.6, 0.8], manner, stone, stage.weapons);
        let Some(mut show) = show else { panic!("{file}: no such show") };
        let living = model.living.as_ref().unwrap();
        let mut poses = Vec::new();
        let last = show.calm() - 0.05;
        for second in [0.5, 1.0, 1.3, 1.6, 2.0, 2.6, last] {
            let standers = living.standers(second);
            let cut = show.at(second, &standers, &mut poses);
            for own in standers.iter().filter(|own| own.host.is_none()) {
                let thrown = show.thrown.iter().find(|other| other.0 == own.number);
                let base = poses[own.host.unwrap_or(own.number)];
                let pose = thrown.map_or(base, |own| own.1);
                let [low, high] = [own.block.low, own.block.high];
                let corners = (0..8).map(|at| {
                    let own =
                        |axis: usize| if at >> axis & 1 == 0 { low[axis] } else { high[axis] };
                    let point = [own(0), own(1), own(2)];
                    let turned = pose.spin.map_or([0.0; 3], |own| own.shift(pose.angle, point));
                    plus(plus(point, pose.way), turned)[1]
                });
                let ends = corners.fold([f64::MAX, f64::MIN], |[a, b], y| [a.min(y), b.max(y)]);
                println!(
                    "LIES {file} {second:.2}: number {} host {:?} feet {low:.2?} to {high:.2?} way \
                     {:.2?} angle {:.2} faded {:.2} from {:.2?} cut {cut:?}",
                    own.number, own.host, pose.way, pose.angle, pose.faded, ends
                );
                let share = cut.map_or(0.0, |cut| (cut - ends[0]) / (ends[1] - ends[0]));
                if second == last && share > 0.1 {
                    faults.push(format!("{file}: {} is {share:.2} in the ground", own.number));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
