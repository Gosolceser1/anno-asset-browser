//! How the camera of Anno 117 shakes when something hits the ground or the ground itself shakes: with
//! the game's own noise, strength and time (`shakes_117`, `noise_117`; 0x1435370a0).
//!
//! The viewer's own: which hits of a show are felt, how hard each is, and that a show's earthquake
//! shakes as long as the show says. The shift is along the axes of the world (0x14046e96b), and then
//! the camera turns where it stands (0x14046e9d8, 0x143c6de50).
use anno_files::shakes_117::Shakes;
use anno_render::matrix::Point;

/// Of all that while a building is taken apart: there the ground itself gives way at each hit.
const SOFTER: f64 = 0.35;
const FELT: f64 = 0.1; // how hard a hit of a show is at least that shakes the picture

/// How far the camera is out of its place, in metres, and how far it is turned up and then to the
/// left, in radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shaken {
    pub away: Point,
    pub turned: [f64; 2],
}

pub struct CameraShake {
    shakes: Shakes,
    /// Since when, and how hard, 0 to 1.
    hits: Vec<(f64, f64)>,
    rumbles: f64,
    clock: f64,
}

impl CameraShake {
    /// Without what was not found nothing shakes; that is told.
    pub fn new(shakes: Shakes) -> Self {
        let told = [
            (shakes.noise.is_none(), "with which noise Anno 117 shakes the picture"),
            (shakes.hit.is_none(), "how Anno 117 shakes the picture at a hit"),
            (shakes.tremor.is_none(), "how Anno 117 shakes the picture at an earthquake"),
        ];
        for (_, what) in told.iter().filter(|own| own.0) {
            crate::window::say(&format!("NOT FOUND: {what}; it stays"));
        }
        Self { shakes, hits: Vec::new(), rumbles: 0.0, clock: 0.0 }
    }

    /// Something hits so *hard*, 0 to 1 and more; softer while the building is taken *apart*.
    pub fn hit(&mut self, hard: f64, apart: bool) {
        if hard >= FELT {
            self.hits.push((self.clock, hard.min(1.0) * if apart { SOFTER } else { 1.0 }));
        }
    }

    /// From now on the ground shakes all the time, 0 to 1.
    pub fn rumble(&mut self, hard: f64, apart: bool) {
        self.rumbles = hard.min(1.0) * if apart { SOFTER } else { 1.0 };
    }

    /// A different show starts. Keep the game's noise and the clock, but no old impulses.
    pub fn settle(&mut self) {
        self.hits.clear();
        self.rumbles = 0.0;
    }

    /// Go on by so many *seconds*: what the shakes do now to a camera at *place*, *far* from what
    /// shakes. None: it stands still.
    pub fn step(&mut self, seconds: f64, place: Point, far: f64) -> Option<Shaken> {
        self.clock += seconds;
        let noise = self.shakes.noise?;
        let clock = self.clock;
        let lasts = self.shakes.hit.map_or(0.0, |own| own.lasts);
        self.hits.retain(|own| clock - own.0 < lasts);
        let hits = self.shakes.hit.map(|own| {
            let strength =
                |&(since, hard): &(f64, f64)| hard * own.strength(&noise, clock - since, far);
            (self.hits.iter().map(strength).fold(0.0, f64::max), own)
        });
        let tremor = self.shakes.tremor.map(|own| (self.rumbles * own.felt(&noise, far), own));
        if self.hits.is_empty() && self.rumbles == 0.0 {
            return None;
        }
        // The strongest counts alone, for the way and for the turn apart (0x14353785a).
        let all = || hits.into_iter().chain(tremor);
        let most = |one: &(f64, f64), two: &(f64, f64)| one.0.total_cmp(&two.0);
        let (high, cells) = all().map(|(hard, own)| (hard * own.high, own.cells)).max_by(most)?;
        let turns = all().map(|(hard, own)| (hard * own.turns, own.turn_cells)).max_by(most)?;
        let turned = noise.turn(place, clock * turns.1);
        Some(Shaken {
            away: noise.shift(place, clock * cells).map(|own| own * high),
            turned: turned.map(|own| own * turns.0.to_radians()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_show_forgets_the_last_impact_but_can_still_shake() {
        let mut own = CameraShake::new(Shakes::default());
        own.hit(1.0, false);
        own.rumble(1.0, true);
        own.step(0.25, [0.; 3], 1.0);
        assert!(!own.hits.is_empty() && own.rumbles > 0.);
        own.settle();
        assert!(own.hits.is_empty());
        assert_eq!(own.rumbles, 0.);
        own.hit(1., false);
        assert_eq!(own.hits, [(0.25, 1.)]);
    }

    #[test]
    fn without_the_games_own_numbers_it_stays() {
        let mut own = CameraShake::new(Shakes::default());
        own.hit(1.0, false);
        own.rumble(1.0, false);
        assert_eq!(own.step(0.1, [1.0, 2.0, 3.0], 50.0), None);
    }

    /// ANNO_117: the folder of the game.
    #[test]
    #[ignore]
    fn a_hit_of_the_game_shakes_and_is_over_in_its_time() {
        let folder = std::env::var("ANNO_117").unwrap();
        let game = anno_files::game::Game::open(std::path::Path::new(&folder)).unwrap();
        let shakes = anno_files::catalogue::Catalogue::read(&game).unwrap().shakes.unwrap();
        let hit = shakes.hit.expect("the shake of a hit");
        println!("{hit:?} {:?}", shakes.tremor);
        let mut own = CameraShake::new(shakes);
        own.hit(1.0, false);
        let frames = (160.0 * hit.lasts) as usize;
        let way: Vec<_> = (0..frames - 1)
            .map(|_| own.step(1.0 / 160.0, [12.3, 40.7, -33.1], 60.0).expect("it shakes"))
            .collect();
        let most =
            way.iter().flat_map(|own| own.away).fold(0.0, |most: f64, own| most.max(own.abs()));
        let turned = way.iter().flat_map(|own| own.turned).map(f64::to_degrees);
        let turned = turned.fold(0.0, |most: f64, own| most.max(own.abs()));
        println!("{most} m and {turned} degrees at most");
        assert!(most > 0.01 && most <= hit.high && turned > 0.01 && turned <= hit.turns);
        let jumps = way.windows(2).map(|own| (own[1].away[1] - own[0].away[1]).abs());
        assert!(jumps.fold(0.0, f64::max) < 0.2 * hit.high);
        assert_eq!((0..3).filter_map(|_| own.step(0.1, [0.0; 3], 60.0)).last(), None);
    }
}
