//! What Python calls of figures.rs (app/figure_steps.py).
use anno_bridge::{DONE, FAILED, REFUSED, guarded, read, write};

use crate::figures::{
    Bound, Figure, Figures, Hung, Limits, Plays as Playing, State, Tables, Thing, Trouble, World,
};
use crate::gates::{Clock, Colors, Gate, Run, Window};
use crate::joints::{Skeleton, Tracks};
use crate::matrix::Matrix;
use crate::motion::Constants;
use crate::packed::Packed;
use crate::unit_scale::Eye;
use crate::{Crowd, Plays};

/// Somebody shows more clips than there is room for; how many then stands in the tables' `room`.
const NO_ROOM: i32 = 3;

impl Packed<'_> {
    fn figure(&mut self) -> Option<Figure> {
        let (number, part, first_place) = (self.count()?, self.count()?, self.count()?);
        let walker = self.walker()?;
        let plays = match (self.maybe()?, self.maybe()?) {
            (Some(record), _) => Playing::Record(record),
            (None, Some(sequence)) => Playing::Sequence(sequence),
            (None, None) => Playing::Nothing,
        };
        let (mode, skeleton) = (self.one()? as f32, self.count()?);
        let frame = if self.flag()? { Some((self.some()?, self.some()?)) } else { None };
        let size = if self.flag()? { Some(self.size()?) } else { None };
        let mut roots: Vec<Option<Matrix>> = Vec::new();
        for _ in 0..self.count()? {
            roots.push(if self.flag()? { Some(self.some()?) } else { None });
        }
        let unused_clock = (self.one()?, self.one()?);
        let mut unused = Vec::new();
        for _ in 0..self.count()? {
            unused.push(self.some()?);
        }
        let mut hung = Vec::new();
        for _ in 0..self.count()? {
            hung.push(Hung {
                place: self.count()?,
                matrix: self.some()?,
                walks: self.flag()?,
                walker: self.walker()?,
                joint: self.count()?,
                fades: self.flag()?,
                gates: self.many(Self::gate)?,
            });
        }
        let steady = hung.iter().flat_map(|thing| &thing.gates).all(Gate::is_steady);
        self.is_empty().then(|| Figure {
            number,
            part,
            first_place,
            walker,
            plays,
            mode,
            skeleton,
            frame,
            size,
            roots,
            unused,
            unused_clock,
            hung,
            steady,
            state: State::default(),
        })
    }

    fn bits(&mut self) -> Option<u64> {
        Some(self.one()? as u64)
    }

    fn gate(&mut self) -> Option<Gate> {
        Some(Gate {
            day: self.maybe()?,
            clock: if self.flag()? { Some(self.clock()?) } else { None },
            need: self.bits()?,
            fade: if self.flag()? { Some((self.flag()?, self.one()?)) } else { None },
            colors: if self.flag()? { Some(self.colors()?) } else { None },
        })
    }

    fn clock(&mut self) -> Option<Clock> {
        Some(match self.count()? {
            0 => Clock::Layers(self.many(Self::clock)?),
            1 => Clock::Script {
                length: self.one()?,
                lead: self.one()?,
                runs: self.many(|own| {
                    let (begin, end, since) = (own.one()?, own.one()?, own.one()?);
                    Some(Run { begin, end, since, clock: own.count()? })
                })?,
                clocks: self.many(Self::clock)?,
            },
            _ => Clock::Plain {
                length: self.one()?,
                looped: self.flag()?,
                speed: self.one()?,
                windows: self.many(|own| {
                    Some(Window { bits: own.bits()?, start: own.one()?, end: own.one()? })
                })?,
            },
        })
    }

    fn colors(&mut self) -> Option<Colors> {
        Some(Colors {
            listens: self.bits()?,
            start_invisible: self.flag()?,
            states: self.many(|own| Some((own.one()?, own.one()?, own.bits()?)))?,
        })
    }

    fn thing(&mut self) -> Option<Thing> {
        let (place, walker) = (self.count()?, self.walker()?);
        let frame = if self.flag()? { Some((self.some()?, self.some()?)) } else { None };
        let size = if self.flag()? { Some(self.size()?) } else { None };
        let mirrored = self.flag()?;
        let mut links = Vec::new();
        for _ in 0..self.count()? {
            links.push(self.link()?);
        }
        self.is_empty().then(|| Thing {
            place,
            walker,
            frame,
            size,
            links,
            mirrored,
            held: None,
            lag: 0.0,
            once: false,
        })
    }
}

/// The figures of one package among its *units*. *limits*: figures::Limits. What they play and
/// where they walk goes over to them: *crowd* and *plays* may not be used or freed any more, also
/// when the answer is null.
///
/// # Safety
/// *crowd* and *plays* come from their `new` calls; *limits* has 11 numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_figures_new(
    limits: *const f64,
    units: usize,
    crowd: *mut Crowd,
    plays: *mut Plays,
) -> *mut Figures {
    let mut made = std::ptr::null_mut();
    if crowd.is_null() || plays.is_null() {
        return made;
    }
    let (crowd, plays) = unsafe { (Box::from_raw(crowd), Box::from_raw(plays)) };
    guarded(|| {
        let &[step, long_step, longest_step, rests, early, turn, way, rush, even, jump, waits] =
            unsafe { read(limits, 11) }?
        else {
            return None;
        };
        let limits = Limits {
            step,
            long_step,
            longest_step,
            rests,
            early,
            turn,
            way,
            rush,
            even,
            jump,
            waits,
        };
        made = Box::into_raw(Box::new(Figures {
            limits,
            units,
            timelines: crowd.0,
            sequences: plays.sequences,
            records: plays.records,
            bound: Vec::new(),
            tracks: Tracks::default(),
            skeletons: Vec::new(),
            world: World::default(),
            figures: Vec::new(),
            things: Vec::new(),
            constants: None,
        }));
        Some(())
    });
    made
}

/// # Safety
/// *figures* comes from `anno_picture_figures_new` and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_figures_free(figures: *mut Figures) {
    if !figures.is_null() {
        drop(unsafe { Box::from_raw(figures) });
    }
}

/// The clips by their numbers: per clip its first row in the tracks (below 0: none) and duration.
///
/// # Safety
/// *figures* is alive and nobody else uses it; *numbers* has *count* numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_figures_bind(
    figures: *mut Figures,
    numbers: *const f64,
    count: usize,
) -> i32 {
    guarded(|| {
        let figures = unsafe { figures.as_mut() }?;
        let (rows, []) = unsafe { read(numbers, count) }?.as_chunks::<2>() else { return None };
        figures.bound = rows
            .iter()
            .map(|&[row, duration]| Bound { row: (row >= 0.0).then_some(row), duration })
            .collect();
        Some(())
    })
}

/// What the clips hold (joints::Tracks): *keys* of 8 numbers, *rows* of 4.
///
/// # Safety
/// As for `anno_picture_figures_bind`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_figures_tracks(
    figures: *mut Figures,
    keys: *const f32,
    keys_count: usize,
    rows: *const i32,
    rows_count: usize,
) -> i32 {
    guarded(|| {
        let figures = unsafe { figures.as_mut() }?;
        let (keys, rows) = unsafe { (read(keys, keys_count)?, read(rows, rows_count)?) };
        figures.tracks = Tracks {
            keys: keys.as_chunks::<8>().0.to_vec(),
            rows: rows.as_chunks::<4>().0.to_vec(),
        };
        Some(())
    })
}

/// Add a skeleton; its number is how many were added before it. Per joint: its parent (below 0:
/// none), the number of its root among the figure's, its rest and its inverse bind matrix.
///
/// # Safety
/// As for `anno_picture_figures_bind`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_figures_skeleton(
    figures: *mut Figures,
    numbers: *const f64,
    count: usize,
) -> i32 {
    guarded(|| {
        let figures = unsafe { figures.as_mut() }?;
        let (rows, []) = unsafe { read(numbers, count) }?.as_chunks::<34>() else { return None };
        let mut made = Skeleton::default();
        for row in rows {
            made.parents.push(crate::number(row[0]).filter(|&parent| parent < rows.len()));
            made.roots.push(row[1] as usize);
            made.rest.push(*row[2..].first_chunk()?);
            made.inverse_bind.push(*row[18..].first_chunk()?);
        }
        figures.skeletons.push(made);
        Some(())
    })
}

/// The *matrix* that figure *at* gives its *joint* at *seconds*, seen as in the last picture.
///
/// # Safety
/// *figures* is alive and nobody changes it; *matrix* has room for 16 numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_figures_joint(
    figures: *const Figures,
    at: usize,
    joint: usize,
    seconds: f64,
    matrix: *mut f64,
) -> i32 {
    guarded(|| {
        let made = unsafe { figures.as_ref() }?.joint(at, joint, seconds)?;
        unsafe { write(matrix, 16) }?.copy_from_slice(&made);
        Some(())
    })
}

/// The *matrix* of the thing at *place* that figure *at* carries, or of the one that stands by
/// itself, at *seconds* (Figures::loose).
///
/// # Safety
/// As for `anno_picture_figures_joint`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_figures_loose(
    figures: *const Figures,
    at: usize,
    place: usize,
    seconds: f64,
    matrix: *mut f64,
) -> i32 {
    guarded(|| {
        let made = unsafe { figures.as_ref() }?.loose(at, place, seconds)?;
        unsafe { write(matrix, 16) }?.copy_from_slice(&made);
        Some(())
    })
}

/// The *matrices* of *count* joints and things at once (Figures::bones), 16 numbers each;
/// *asked* has 3 for each.
///
/// # Safety
/// As for `anno_picture_figures_joint`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_figures_bones(
    figures: *const Figures,
    asked: *const u32,
    count: usize,
    seconds: f64,
    matrices: *mut f64,
) -> i32 {
    guarded(|| {
        let asked = unsafe { read(asked, count.checked_mul(3)?) }?;
        let matrices = unsafe { write(matrices, count.checked_mul(16)?) }?;
        let (asked, matrices) = (asked.as_chunks().0, matrices.as_chunks_mut().0);
        unsafe { figures.as_ref() }?.bones(asked, seconds, matrices)
    })
}

/// Add a figure (Packed::figure); its number is how many were added before it.
///
/// # Safety
/// As for `anno_picture_figures_bind`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_figures_add(
    figures: *mut Figures,
    numbers: *const f64,
    count: usize,
) -> i32 {
    guarded(|| {
        let figures = unsafe { figures.as_mut() }?;
        let figure = Packed(unsafe { read(numbers, count) }?).figure()?;
        figures.figures.push(figure);
        Some(())
    })
}

/// Add a thing that moves by itself (Packed::thing). *constants*: motion::Constants, 3 numbers.
///
/// # Safety
/// As for `anno_picture_figures_bind`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_figures_thing(
    figures: *mut Figures,
    numbers: *const f64,
    count: usize,
    constants: *const f64,
) -> i32 {
    guarded(|| {
        let figures = unsafe { figures.as_mut() }?;
        let &[two_pi, half, oscillation_scale] = unsafe { read(constants, 3) }? else {
            return None;
        };
        figures.constants = Some(Constants { two_pi, half, oscillation_scale });
        figures.things.push(Packed(unsafe { read(numbers, count) }?).thing()?);
        Some(())
    })
}

/// Python's side of figures::Tables. *floats*: of each table; *places*: of *stands* and *known*.
#[repr(C)]
pub struct Given {
    first: *mut f32,
    second: *mut f32,
    floats: usize,
    parts_at: usize,
    layers_at: usize,
    room: usize,
    epoch: f64,
    stands: *mut f64,
    known: *mut u8,
    places: usize,
}

/// A picture *seconds* into the animation, *anew* or following the last one. *eye*: where the
/// camera is and its factor, null without one; *moved*: when it moved last; *out*: per night how
/// much of its people there is to see; *days*: World::days.
///
/// # Safety
/// *figures* and *given* are alive and nobody else uses them or the tables; the pointers have as
/// many numbers as the counts say, *eye* 4.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_figures_picture(
    figures: *mut Figures,
    seconds: f64,
    anew: u8,
    eye: *const f64,
    moved: f64,
    out: *const f64,
    nights: usize,
    days: *const f64,
    days_count: usize,
    given: *mut Given,
) -> i32 {
    let mut answer = REFUSED;
    let guard = guarded(|| {
        let (figures, given) = unsafe { (figures.as_mut()?, given.as_mut()?) };
        let eye = if eye.is_null() {
            None
        } else {
            let &[x, y, z, factor] = unsafe { read(eye, 4) }? else { return None };
            Some(Eye { place: [x, y, z], factor })
        };
        let (out, days) = unsafe { (read(out, nights)?, read(days, days_count)?) };
        figures.world = World { eye, out: out.to_vec(), days: days.to_vec(), moved };
        let mut tables = unsafe {
            Tables {
                first: write(given.first, given.floats)?,
                second: write(given.second, given.floats)?,
                parts_at: given.parts_at,
                layers_at: given.layers_at,
                room: given.room,
                epoch: given.epoch,
                stands: write(given.stands, given.places.checked_mul(16)?)?,
                known: write(given.known, given.places)?,
            }
        };
        let made = if anew != 0 {
            figures.start(seconds, &mut tables)
        } else {
            figures.go_on(seconds, &mut tables)
        };
        answer = match made {
            Ok(()) => DONE,
            Err(Trouble::Room(layers)) => {
                given.room = layers;
                NO_ROOM
            }
            Err(Trouble::Broken) => FAILED,
        };
        Some(())
    });
    if guard == DONE { answer } else { guard }
}

/// Figures::shorten.
///
/// # Safety
/// *figures* is alive and nobody else uses it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_figures_shorten(
    figures: *mut Figures,
    seconds: f64,
    everybody: u8,
) -> i32 {
    guarded(|| {
        unsafe { figures.as_mut() }?.shorten(seconds, everybody != 0);
        Some(())
    })
}

/// Figures::hold; a *held* or *now* that is not a number is none.
///
/// # Safety
/// *figures* is alive and nobody else uses it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_figures_hold(
    figures: *mut Figures,
    at: usize,
    held: f64,
    lag: f64,
    now: f64,
) -> i32 {
    let some = |value: f64| (!value.is_nan()).then_some(value);
    guarded(|| unsafe { figures.as_mut() }?.hold(at, some(held), lag, some(now)))
}
