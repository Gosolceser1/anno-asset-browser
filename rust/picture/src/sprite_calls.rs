//! What Python calls of sprites.rs (app/particle_steps.py).
use anno_bridge::{guarded, read, write};

use crate::packed::Packed;
use crate::sprites::{Camera, Effect, Given, Run, Seen, Sheet, Sprites};

/// Numbers of a Given as Python packs them: whether there is one, the tint, the size, the matrix.
const GIVEN: usize = 1 + 4 + 1 + 16;

impl Packed<'_> {
    fn effect(&mut self) -> Option<Effect> {
        let effect = Effect {
            owner: self.maybe()?,
            run: match self.one()? as i64 {
                0 => Run::Own,
                1 => Run::Clip {
                    length: self.one()?,
                    speed: self.one()?,
                    looped: self.flag()?,
                    windows: self.many(Self::some)?,
                },
                _ => Run::Off,
            },
            replay: Some(self.one()?).filter(|&again| again > 0.0),
            time_scale: self.one()?,
            looped: self.flag()?,
            phase: self.one()?,
            duration: self.one()?,
            frames: self.one()?,
            center: self.some()?,
            lift: self.one()?,
            drift: self.one()?,
            tint: self.some()?,
            matrix: self.some()?,
            hangs: self.flag()?,
            sheets: self.many(|own| {
                Some(Sheet { additive: own.flag()?, order: own.one()?, fades: own.flag()? })
            })?,
        };
        self.is_empty().then_some(effect)
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn anno_picture_sprites_new() -> *mut Sprites {
    Box::into_raw(Box::default())
}

/// # Safety
/// *sprites* comes from `anno_picture_sprites_new` and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_sprites_free(sprites: *mut Sprites) {
    if !sprites.is_null() {
        drop(unsafe { Box::from_raw(sprites) });
    }
}

/// Add an effect (Packed::effect); its number is how many were added before it.
///
/// # Safety
/// *sprites* is alive and nobody else uses it; *numbers* has *count* numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_sprites_add(
    sprites: *mut Sprites,
    numbers: *const f64,
    count: usize,
) -> i32 {
    guarded(|| {
        let sprites = unsafe { sprites.as_mut() }?;
        sprites.add(Packed(unsafe { read(numbers, count) }?).effect()?);
        Some(())
    })
}

/// Sprites::begin. *answers*: *owners* of those of `anno_picture_owners_seen`.
///
/// # Safety
/// As for `anno_picture_sprites_add`; *found* has room for one of each effect.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_sprites_begin(
    sprites: *mut Sprites,
    elapsed: f64,
    answers: *const f64,
    owners: usize,
    found: *mut u8,
) -> i32 {
    guarded(|| {
        let sprites = unsafe { sprites.as_mut() }?;
        let found = unsafe { write(found, sprites.effects.len()) }?;
        sprites.begin(elapsed, unsafe { seen(answers, owners) }?, found);
        Some(())
    })
}

unsafe fn seen<'a>(answers: *const f64, owners: usize) -> Option<&'a [Seen]> {
    if owners == 0 {
        return Some(&[]);
    }
    Some(unsafe { read(answers, owners.checked_mul(size_of::<Seen>() / 8)?) }?.as_chunks().0)
}

/// Sprites::stand. *given*: GIVEN numbers for each effect; *places*: 3.
///
/// # Safety
/// As for `anno_picture_sprites_begin`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_sprites_stand(
    sprites: *mut Sprites,
    answers: *const f64,
    owners: usize,
    given: *const f64,
    ground: f64,
    places: *mut f64,
) -> i32 {
    guarded(|| {
        let sprites = unsafe { sprites.as_mut() }?;
        let count = sprites.effects.len();
        let given: Vec<Option<Given>> = unsafe { read(given, count.checked_mul(GIVEN)?) }?
            .as_chunks::<GIVEN>()
            .0
            .iter()
            .map(|own| {
                let own = Packed(own);
                let mut own = own;
                own.flag()?.then_some(())?;
                Some(Given { tint: own.some()?, size: own.one()?, matrix: own.some()? })
            })
            .collect();
        let places = unsafe { write(places, count.checked_mul(3)?) }?.as_chunks_mut().0;
        sprites.stand(unsafe { seen(answers, owners) }?, &given, ground, places);
        Some(())
    })
}

/// Sprites::order. *carried*: null or 4 numbers for each effect; *camera*: view, place, whether
/// there is a distance fade and its 4 numbers; *middles*: 3 and *depths* 1 for each effect;
/// *order* has room for every material, *count* gets how many are drawn.
///
/// # Safety
/// As for `anno_picture_sprites_begin`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_sprites_order(
    sprites: *mut Sprites,
    carried: *const f64,
    camera: *const f64,
    middles: *mut f64,
    depths: *mut f64,
    order: *mut u32,
    count: *mut u32,
) -> i32 {
    guarded(|| {
        let sprites = unsafe { sprites.as_mut() }?;
        let effects = sprites.effects.len();
        let carried = if carried.is_null() {
            None
        } else {
            Some(unsafe { read(carried, effects.checked_mul(4)?) }?.as_chunks().0)
        };
        let mut numbers = Packed(unsafe { read(camera, 16 + 3 + 1 + 4) }?);
        let (view, place) = (numbers.some()?, numbers.some()?);
        let (fades, fade) = (numbers.flag()?, numbers.some()?);
        let camera = Camera { view: &view, place, fade: fades.then_some(fade) };
        let middles = unsafe { write(middles, effects.checked_mul(3)?) }?.as_chunks_mut().0;
        let (mut found, depths) = (Vec::new(), unsafe { write(depths, effects) }?);
        sprites.order(carried, &camera, middles, depths, &mut found);
        unsafe { write(order, sprites.sheets.len()) }?[..found.len()].copy_from_slice(&found);
        unsafe { write(count, 1) }?[0] = found.len() as u32;
        Some(())
    })
}

/// The rows of the materials *numbers*, *stride* floats from one to the next, into *table*.
/// *still*: of every material the row as no picture changes it, *length* floats; *at*, *wind*: see
/// Sprites::row. A number that is none of the materials leaves its row to the caller.
///
/// # Safety
/// As for `anno_picture_sprites_begin`; *numbers* has *count*, *at* 6, *wind* 2 numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_sprites_rows(
    sprites: *const Sprites,
    numbers: *const u32,
    count: usize,
    still: *const f32,
    length: usize,
    at: *const usize,
    wind: *const f64,
    table: *mut f32,
    stride: usize,
) -> i32 {
    guarded(|| {
        let sprites = unsafe { sprites.as_ref() }?;
        let at = unsafe { read(at, 6) }?.first_chunk()?;
        let &wind = unsafe { read(wind, 2) }?.first_chunk()?;
        if length > stride || stride == 0 {
            return None;
        }
        let (still, table) = unsafe {
            (
                read(still, length.checked_mul(sprites.sheets.len())?)?,
                write(table, stride.checked_mul(count)?)?,
            )
        };
        for (&number, row) in unsafe { read(numbers, count) }?.iter().zip(table.chunks_mut(stride))
        {
            let number = number as usize;
            if number < sprites.sheets.len() {
                row[..length].copy_from_slice(&still[number * length..][..length]);
                sprites.row(number, at, wind, &mut row[..length])?;
            }
        }
        Some(())
    })
}
