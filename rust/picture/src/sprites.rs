//! Which effects run in a picture, where they stand and in what order they are drawn: the rules
//! of app/particle_playback.py frame_draws, for all effects of a package that need no more.
use crate::matrix::{Matrix, product};

/// When an effect is on.
pub enum Run {
    /// By itself, from the start on.
    Own,
    /// In these windows of a sequence that is so long, goes so fast and starts anew or not.
    Clip {
        length: f64,
        speed: f64,
        looped: bool,
        windows: Vec<[f64; 2]>,
    },
    Off,
}

/// One material of an effect that is drawn.
pub struct Sheet {
    pub additive: bool,
    pub order: f64,
    /// Whether it fades with the distance (Anno 117).
    pub fades: bool,
}

pub struct Effect {
    /// The number of its owner in the answers of owners.rs, None: it always stands there.
    pub owner: Option<usize>,
    pub run: Run,
    pub replay: Option<f64>,
    pub time_scale: f64,
    pub looped: bool,
    pub phase: f64,
    pub duration: f64,
    pub frames: f64,
    pub center: [f64; 3],
    /// How much of the ground's move it takes.
    pub lift: f64,
    /// What the wind does to it.
    pub drift: f64,
    pub tint: [f64; 4],
    pub matrix: Matrix,
    /// It hangs on a joint: the picture gives its matrix, and its owner does not move it.
    pub hangs: bool,
    pub sheets: Vec<Sheet>,
}

/// What a picture says of one effect. The tint is multiplied into its own; *size* is that of its
/// share.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Given {
    pub tint: [f64; 4],
    pub size: f64,
    pub matrix: Matrix,
}

/// Where an effect is in this picture.
#[derive(Clone, Copy, Default)]
struct Now {
    time: f64,
    frame: Option<f64>,
    matrix: Matrix,
    tint: [f64; 4],
    size: f64,
    depth: f64,
    /// What the distance leaves of it.
    left: f64,
}

/// The picture's camera: its view matrix, its place, and Anno 117's distance fade.
pub struct Camera<'a> {
    pub view: &'a [f64; 16],
    pub place: [f64; 3],
    pub fade: Option<[f64; 4]>,
}

/// One answer of owners.rs: flags, local, opacity, how it moved, how it turned.
pub type Seen = [f64; 35];
const SEEN: u8 = 1;
const MOVED: u8 = 2;
const TURNED: u8 = 4;

/// What ``begin`` finds of an effect: its run is live, and it shows a frame.
pub const LIVE: u8 = 1;
pub const SHOWS: u8 = 2;

#[derive(Default)]
pub struct Sprites {
    pub effects: Vec<Effect>,
    now: Vec<Now>,
    /// Of each drawn material its effect and its number there.
    pub sheets: Vec<(usize, usize)>,
}

impl Run {
    fn seconds(&self, elapsed: f64) -> Option<f64> {
        let Run::Clip { length, speed, looped, windows } = self else {
            return matches!(self, Run::Own).then_some(elapsed);
        };
        let (length, speed) = (*length, if *speed > 0.0 { *speed } else { 1.0 });
        let clock = elapsed * speed;
        let at = if length <= 0.0 {
            clock
        } else if *looped {
            clock.rem_euclid(length)
        } else {
            clock.min(length)
        };
        let &[start, _] =
            windows.iter().find(|[start, end]| at >= *start && (at < *end || *end >= length))?;
        Some((at - start) / speed)
    }
}

impl Effect {
    fn seconds(&self, elapsed: f64) -> Option<f64> {
        self.run.seconds(self.replay.map_or(elapsed, |again| elapsed.rem_euclid(again)))
    }

    fn frame(&self, time: f64) -> Option<f64> {
        if self.duration <= 0.0 {
            return None;
        }
        let mut age = time / self.duration;
        if self.looped {
            age -= age.floor();
        } else if !(0.0..1.0).contains(&age) {
            return None;
        }
        Some(age * self.frames)
    }
}

fn place(matrix: &Matrix, [x, y, z]: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|row| {
        matrix[row] * x + matrix[4 + row] * y + matrix[8 + row] * z + matrix[12 + row]
    })
}

fn long(way: &[f64]) -> f64 {
    way.iter().map(|value| value * value).sum::<f64>().sqrt()
}

fn seen<'a>(effect: &Effect, answers: &'a [Seen]) -> Option<Option<&'a Seen>> {
    match effect.owner {
        None => Some(None),
        Some(number) => answers.get(number).filter(|own| own[0] as u8 & SEEN != 0).map(Some),
    }
}

impl Sprites {
    pub fn add(&mut self, effect: Effect) {
        let number = self.effects.len();
        self.sheets.extend((0..effect.sheets.len()).map(|sheet| (number, sheet)));
        self.effects.push(effect);
        self.now.push(Now::default());
    }

    /// Which effects run at *elapsed*, LIVE and SHOWS of each into *found*.
    pub fn begin(&mut self, elapsed: f64, answers: &[Seen], found: &mut [u8]) {
        for ((effect, now), found) in self.effects.iter().zip(&mut self.now).zip(found) {
            (*found, now.frame) = (0, None);
            let Some(owner) = seen(effect, answers) else { continue };
            let local = match (&effect.run, owner) {
                (Run::Clip { .. }, Some(own)) => own[1],
                _ => elapsed,
            };
            let Some(seconds) = effect.seconds(local) else { continue };
            now.time = seconds / effect.time_scale + if effect.looped { effect.phase } else { 0.0 };
            now.frame = effect.frame(now.time);
            *found = LIVE | if now.frame.is_some() { SHOWS } else { 0 };
        }
    }

    /// Put them where they stand; *given*: of those that the picture says something of.
    /// *places* gets where each is, not a number for one that is not drawn.
    pub fn stand(
        &mut self,
        answers: &[Seen],
        given: &[Option<Given>],
        ground: f64,
        places: &mut [[f64; 3]],
    ) {
        let all = self.effects.iter().zip(&mut self.now).zip(given).zip(places);
        for (((effect, now), given), at) in all {
            *at = [f64::NAN; 3];
            if now.frame.is_none() {
                continue;
            }
            let Some(owner) = seen(effect, answers) else { continue };
            now.tint = given.map_or(effect.tint, |own| own.tint);
            if now.tint[3] <= 0.0 {
                now.frame = None;
                continue;
            }
            let mut matrix = match given {
                Some(own) if effect.hangs => own.matrix,
                _ => effect.matrix,
            };
            if let Some(own) = owner {
                let (flags, opacity) = (own[0] as u8, own[2]);
                if opacity < 1.0 {
                    now.tint[3] *= opacity;
                }
                let two = |first: usize| std::array::from_fn(|axis| own[first + axis]);
                if flags & MOVED != 0 && !effect.hangs {
                    matrix = product(&two(3), &matrix);
                }
                if flags & TURNED != 0 {
                    matrix = product(&matrix, &two(19));
                }
            }
            let size = given.map_or(1.0, |own| own.size);
            if size != 1.0 {
                matrix[..12].iter_mut().for_each(|value| *value *= size);
            }
            matrix[13] += ground * effect.lift;
            (now.matrix, *at) = (matrix, [matrix[12], matrix[13], matrix[14]]);
        }
    }

    /// The order in which their materials are drawn (particle_playback.ordered), as numbers of
    /// ``sheets``. *carried*: how far the viewer moves each effect and what is left of it, not a
    /// number for one that is gone. *middles* gets where the middle of each effect is.
    pub fn order(
        &mut self,
        carried: Option<&[[f64; 4]]>,
        camera: &Camera,
        middles: &mut [[f64; 3]],
        depths: &mut [f64],
        order: &mut Vec<u32>,
    ) {
        let view = camera.view;
        for (number, (effect, now)) in self.effects.iter().zip(&mut self.now).enumerate() {
            if now.frame.is_none() {
                continue;
            }
            if let Some(&[x, y, z, left]) = carried.and_then(|all| all.get(number)) {
                if x.is_nan() {
                    now.frame = None;
                    continue;
                }
                for (axis, way) in [x, y, z].into_iter().enumerate() {
                    now.matrix[12 + axis] += way;
                }
                if left < 1.0 {
                    now.tint[3] *= left;
                }
            }
            let m = &now.matrix;
            now.size = long(&m[..3]).max(long(&m[4..7])).max(long(&m[8..11])).max(1e-6);
            now.depth = view[2] * m[12] + view[6] * m[13] + view[10] * m[14] + view[14];
            middles[number] = place(m, effect.center);
            depths[number] = now.depth;
            now.left = camera.fade.map_or(1.0, |[near, far, here, there]| {
                let away: [f64; 3] =
                    std::array::from_fn(|axis| middles[number][axis] - camera.place[axis]);
                let share = (long(&away) - near) / (far - near);
                // Both ends in one place, and it is there: 0 / 0.
                let share = if share.is_nan() { 0.0 } else { share.clamp(0.0, 1.0) };
                here + (there - here) * share
            });
        }
        order.clear();
        order.extend(
            (0..self.sheets.len())
                .filter(|&at| self.now[self.sheets[at].0].frame.is_some())
                .map(|at| at as u32),
        );
        let key = |&at: &u32| {
            let (effect, sheet) = self.sheets[at as usize];
            let sheet = &self.effects[effect].sheets[sheet];
            let depth = if sheet.additive { 0.0 } else { self.now[effect].depth };
            (sheet.additive, depth, sheet.order)
        };
        order.sort_by(|a, b| {
            let ((a, near, first), (b, far, second)) = (key(a), key(b));
            a.cmp(&b).then(near.total_cmp(&far)).then(first.total_cmp(&second))
        });
    }

    /// Write what this picture changes of the row of the material *number* (gl_particle_rows):
    /// *at* says where its matrix, tint, time, frame, wind and size lie, in floats.
    pub fn row(
        &self,
        number: usize,
        at: &[usize; 6],
        wind: [f64; 2],
        row: &mut [f32],
    ) -> Option<()> {
        let &(effect, sheet) = self.sheets.get(number)?;
        let (effect, now) = (&self.effects[effect], &self.now[effect]);
        let mut put = |first: usize, values: &[f64]| {
            for (place, &value) in row.get_mut(first..first + values.len())?.iter_mut().zip(values)
            {
                *place = value as f32;
            }
            Some(())
        };
        let mut tint = now.tint;
        if effect.sheets[sheet].fades {
            tint[3] *= now.left;
        }
        put(at[0], &now.matrix)?;
        put(at[1], &tint)?;
        put(at[2], &[now.time])?;
        put(at[3], &[now.frame?])?;
        put(at[4], &wind.map(|value| value * effect.drift))?;
        put(at[5], &[now.size])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matrix::IDENTITY;

    fn effect(depth: f64, additive: bool, order: f64) -> Effect {
        let mut matrix = IDENTITY;
        matrix[14] = depth;
        Effect {
            owner: None,
            run: Run::Own,
            replay: None,
            time_scale: 1.0,
            looped: true,
            phase: 0.0,
            duration: 2.0,
            frames: 10.0,
            center: [0.0; 3],
            lift: 0.0,
            drift: 0.0,
            tint: [1.0; 4],
            matrix,
            hangs: false,
            sheets: vec![Sheet { additive, order, fades: false }],
        }
    }

    #[test]
    fn what_covers_comes_from_far_to_near_and_what_glows_after_it() {
        let mut all = Sprites::default();
        for (depth, additive, order) in
            [(-1.0, false, 0.0), (-9.0, true, 2.0), (-5.0, false, 0.0), (-2.0, true, 1.0)]
        {
            all.add(effect(depth, additive, order));
        }
        all.begin(1.0, &[], &mut [0; 4]);
        all.stand(&[], &[None; 4], 0.0, &mut [[0.0; 3]; 4]);
        let camera = Camera { view: &IDENTITY, place: [0.0; 3], fade: None };
        let mut order = Vec::new();
        all.order(None, &camera, &mut [[0.0; 3]; 4], &mut [0.0; 4], &mut order);
        assert_eq!(order, [2, 0, 3, 1]);
    }

    #[test]
    fn a_window_that_reaches_the_end_of_the_sequence_stays_open() {
        let run = |looped| Run::Clip { length: 4.0, speed: 2.0, looped, windows: vec![[3.0, 4.0]] };
        assert_eq!(run(true).seconds(1.0), None);
        assert_eq!(run(true).seconds(1.75), Some(0.25));
        assert_eq!(run(true).seconds(2.5), None);
        assert_eq!(run(false).seconds(2.5), Some(0.5));
    }
}
