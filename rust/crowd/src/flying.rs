//! An effect of the Show menu as the open view sees it: where the pieces are at a second of it,
//! the people and crates on the ground whom it pushes (app/pushed_people.py), and what hangs
//! and swings (sway.rs).
use crate::breaking::{Broken, Told as BreaksTold};
use crate::effect_calls::{BreakCalls, Row, Show, ShowCalls, parts};
use crate::lists::List;
use crate::sway::{Host, Lamp, Sway};
use crate::turning::{Point, Turn, long, shift};

type Ways = Vec<Option<Point>>;

const NOWHERE: u32 = u32::MAX;
/// A crate goes so much less far than somebody.
const HEAVY: f64 = 0.6;

/// Somebody or a crate on the ground.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stander {
    feet: Point,
    /// Of the way over the ground, after which it is still on that.
    share: f64,
    /// Of a crate its width, height and depth; 0 for people.
    solid: Point,
    number: u32,
    /// The piece of the ground it stands on, `NOWHERE` for none.
    host: u32,
}

/// A lamp, its number and the piece it hangs on.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hung {
    lamp: Lamp,
    number: u32,
    host: u32,
}

#[repr(C)]
pub struct Told {
    show: ShowCalls,
    /// Seconds.
    lasts: f64,
    pub pieces: usize,
    /// Whether nothing is moved yet at its very beginning.
    begins_still: u32,
}

#[repr(C)]
pub struct CrewTold {
    standers: List<Stander>,
    lamps: List<Hung>,
}

/// The people, crates and lamps of a building.
#[derive(Default)]
struct Crew {
    standers: Vec<Stander>,
    feet: Vec<Point>,
    pushed: Vec<Row>,
    lamps: Vec<Hung>,
    places: Vec<[f64; 2]>,
    winds: Vec<[f64; 2]>,
    sway: Option<Sway>,
    /// The second of the show at which the lamps were last moved.
    before: f64,
}

pub struct Flying {
    show: ShowCalls,
    pub lasts: f64,
    rows: Vec<Row>,
    begins_still: bool,
    /// What breaks and what the pieces hit, if anything does.
    pub broken: Option<Broken<BreakCalls>>,
    crew: Crew,
}

/// Where all is, as `Motion` has it.
pub struct Scene<'a> {
    pub found: &'a mut Vec<Point>,
    pub faded: &'a mut Vec<f64>,
    pub things: &'a mut Ways,
    /// Of small things that are not all drawn: how much is gone.
    pub gone: &'a mut Vec<f64>,
    pub turns: &'a mut Vec<Option<Turn>>,
}

impl Scene<'_> {
    fn moves(&mut self, number: usize, way: Point) {
        let own = match self.found.get_mut(number) {
            Some(own) => own,
            None => self.things[number].get_or_insert([0.0; 3]),
        };
        for (at, more) in own.iter_mut().zip(way) {
            *at += more;
        }
    }
}

impl Flying {
    pub fn new(told: &Told) -> Flying {
        Flying {
            show: told.show,
            lasts: told.lasts,
            rows: vec![[0.0; 11]; told.pieces],
            begins_still: told.begins_still != 0,
            broken: None,
            crew: Crew::default(),
        }
    }

    /// What breaks from now on, and where that is now.
    ///
    /// # Safety
    /// The lists are as long as they say and stay unchanged during the call.
    pub unsafe fn take_breaks(&mut self, told: &BreaksTold) -> Option<()> {
        // SAFETY: it asks for what this function asks of its own caller: lists as long as they say
        // and unchanged during the call.
        self.broken = Some(unsafe { Broken::new(told, self.rows.len()) }?);
        Some(())
    }

    /// Who is on the ground and what hangs, from the second *now* of the show on.
    ///
    /// # Safety
    /// The lists are as long as they say and stay unchanged during the call.
    pub unsafe fn take_crew(&mut self, told: &CrewTold, count: usize, now: f64) -> Option<()> {
        // SAFETY: the caller of this function promises that the lists of *told* are as long as they
        // say and stay unchanged during the call.
        let (standers, lamps) = unsafe { (told.standers.read()?, told.lamps.read()?) };
        let is_there = |number: u32| (number as usize) < count;
        let is_piece = |number: u32| (number as usize) < self.rows.len();
        let fits = standers
            .iter()
            .all(|own| is_there(own.number) && (own.host == NOWHERE || is_piece(own.host)))
            && lamps.iter().all(|own| is_there(own.number) && is_piece(own.host));
        if !fits {
            return None;
        }
        let hanging: Vec<Lamp> = lamps.iter().map(|own| own.lamp).collect();
        self.crew = Crew {
            standers: standers.to_vec(),
            feet: standers.iter().map(|own| own.feet).collect(),
            pushed: vec![[0.0; 11]; standers.len()],
            lamps: lamps.to_vec(),
            places: hanging.iter().map(Lamp::place).collect(),
            winds: vec![[0.0; 2]; lamps.len()],
            sway: (!hanging.is_empty()).then(|| Sway::new(&hanging)),
            before: now,
        };
        Some(())
    }

    /// The way, the faded share and the turn of each piece at so many *seconds*. Whether the
    /// chunks of the broken ones are elsewhere than before.
    pub fn pieces(&mut self, seconds: f64, scene: &mut Scene) -> Option<bool> {
        if self.begins_still && seconds <= 0.0 {
            self.rows.fill([0.0; 11]);
        } else {
            self.show.shown(seconds, &mut self.rows)?;
        }
        let broke = match &mut self.broken {
            Some(broken) => broken.step(&self.show, seconds, &mut self.rows)?,
            None => false,
        };
        for (number, row) in self.rows.iter().enumerate() {
            let (way, turn) = parts(row);
            scene.found[number] = way;
            scene.faded[number] = row[3];
            scene.turns[number] = (turn.angle != 0.0).then_some(turn);
        }
        Some(broke)
    }

    /// People and crates where the show pushes them, and what hangs; whether anything of that
    /// is elsewhere than its piece.
    pub fn crew(&mut self, seconds: f64, scene: &mut Scene) -> Option<bool> {
        let pushed = self.pushed(seconds, scene)?;
        Some(self.swung(seconds, scene)? || pushed)
    }

    fn pushed(&mut self, seconds: f64, scene: &mut Scene) -> Option<bool> {
        let crew = &mut self.crew;
        if crew.standers.is_empty() {
            return Some(false);
        }
        self.show.pushes(seconds, &crew.feet, &mut crew.pushed)?;
        let mut moved = false;
        for (own, row) in crew.standers.iter().zip(&crew.pushed) {
            if row[5..8] == [0.0; 3] {
                continue;
            }
            moved = true;
            let (mut way, turn) = parts(row);
            way[0] *= own.share;
            way[2] *= own.share;
            if own.solid[1] != 0.0 {
                way = on_its_side(own.solid, way, &turn);
            }
            // The ground tilts: its own turn goes, not its way.
            let host = scene.turns.get(own.host as usize).copied().flatten();
            if let Some(host) = host.filter(|_| turn.angle != 0.0) {
                let more = shift(&host, turn.pivot);
                way = std::array::from_fn(|axis| way[axis] + more[axis]);
            }
            let number = own.number as usize;
            scene.moves(number, way);
            match scene.faded.get_mut(number) {
                Some(faded) => *faded = faded.max(row[3]),
                None => scene.gone[number] = row[3],
            }
            if turn.angle != 0.0 {
                scene.turns[number] = Some(turn);
            }
        }
        Some(moved)
    }

    fn swung(&mut self, seconds: f64, scene: &mut Scene) -> Option<bool> {
        let crew = &mut self.crew;
        let Some(sway) = &mut crew.sway else { return Some(false) };
        let mut gone = seconds - crew.before;
        if gone > 0.0 {
            gone *= self.show.blows(seconds, &crew.places, &mut crew.winds)?;
            crew.before = seconds;
        }
        let hosts = crew.lamps.iter().zip(&crew.winds).map(|(own, &wind)| {
            let host = own.host as usize;
            Host::new(scene.found[host], scene.turns[host], wind)
        });
        let hosts: Vec<Host> = hosts.collect();
        let mut any = false;
        for (own, found) in crew.lamps.iter().zip(sway.go_on(gone, &hosts)?) {
            if let Some((way, turn)) = found {
                any = true;
                if way != [0.0; 3] {
                    scene.moves(own.number as usize, way);
                }
                scene.turns[own.number as usize] = Some(turn);
            }
        }
        Some(any)
    }
}

/// The way of a crate: over on its side it lies on the ground, not half in it.
fn on_its_side([wide, high, deep]: Point, way: Point, turn: &Turn) -> Point {
    let [x, _, z] = turn.axis;
    let level = long(&[x, z]);
    let out = 0.5 * (wide * z.abs() + deep * x.abs());
    let up = level * out * turn.angle.sin().abs() + level * high * (-turn.angle.cos()).max(0.0);
    let [x, y, z] = way.map(|value| value * HEAVY);
    [x, y + up, z]
}

/// Who walks: a piece or a small thing, the floor it is on, and how far from its place it is in
/// the air (app/held_people.py).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Walker {
    far: f64,
    number: u32,
    floor: u32,
}

/// Radians: so far somebody's floor may lean.
const TILTED: f64 = 0.05;

impl Walker {
    /// Whether it is off the ground.
    pub fn is_off(&self, offsets: &[Point], things: &Ways, turns: &[Option<Turn>]) -> bool {
        let leans = |number: u32| {
            turns
                .get(number as usize)
                .copied()
                .flatten()
                .is_some_and(|own| own.angle.abs() > TILTED)
        };
        let is_far = |way: Option<&Point>| way.is_some_and(|way| long(way) > self.far);
        let number = self.number as usize;
        let own = offsets.get(number).or_else(|| things.get(number)?.as_ref());
        let floor = (self.floor != NOWHERE).then_some(self.floor);
        floor.is_some_and(|floor| leans(floor) || is_far(offsets.get(floor as usize)))
            || leans(self.number)
            || is_far(own)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crate_lies_on_its_side_and_not_in_the_ground() {
        let turn =
            Turn { axis: [1.0, 0.0, 0.0], angle: std::f64::consts::FRAC_PI_2, pivot: [0.0; 3] };
        let way = on_its_side([1.0, 3.0, 2.0], [0.0; 3], &turn);
        assert!((way[1] - 1.0).abs() < 1e-12);
    }

    #[test]
    fn who_is_on_a_floor_that_leans_or_flies_is_in_the_air() {
        let walker = Walker { far: 0.2, number: 2, floor: 0 };
        let still = vec![[0.0; 3]; 2];
        let mut turns = vec![None; 3];
        assert!(!walker.is_off(&still, &vec![None; 3], &turns));
        assert!(walker.is_off(&[[0.0, 1.0, 0.0], [0.0; 3]], &vec![None; 3], &turns));
        assert!(walker.is_off(&still, &vec![None, None, Some([0.0, 0.0, 0.3])], &turns));
        turns[0] = Some(Turn { axis: [1.0, 0.0, 0.0], angle: -0.1, pivot: [0.0; 3] });
        assert!(walker.is_off(&still, &vec![None; 3], &turns));
    }
}
