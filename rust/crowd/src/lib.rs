//! People, layers and the pieces of a model, called from Python through ctypes.
pub mod boxes;
pub mod breaking;
pub mod columns;
pub mod cutting;
pub mod drawings;
pub mod effect_calls;
pub mod faces;
pub mod floors;
pub mod flying;
pub mod ground;
pub mod hologram;
pub mod joined;
pub mod labels;
pub mod lists;
pub mod loose;
pub mod motion;
pub mod names;
pub mod opening;
pub mod outline;
pub mod rows;
pub mod seen_box;
pub mod surface;
pub mod sway;
pub mod turning;
pub mod woven;

use anno_bridge::{guarded, read, write};
use boxes::Ends;
use faces::Faces;
use joined::{Joined, Mesh};
use labels::Labels;
use motion::{Answer, Motion, PlanTold, StateTold, View};
use names::{Job, Pieces, Story};
use sway::{Lamp, Moment, Sway, Swung};
use woven::Alike;

/// The version of the calls below. Python refuses a library with another one and works on alone.
#[unsafe(no_mangle)]
pub extern "C" fn anno_crowd_version() -> u32 {
    11
}

/// Triangles that follow each other on the vertices of one mesh, as Python has them.
#[repr(C)]
pub struct Stretch {
    x: *const f32,
    y: *const f32,
    z: *const f32,
    vertices: usize,
    /// The three vertices of each triangle in turn.
    corners: *const u32,
    triangles: usize,
    /// The number of the first triangle in the model.
    first: u32,
}

/// How long the lists are that `anno_crowd_joined_take` fills.
#[repr(C)]
pub struct Sizes {
    triangles: usize,
    groups: usize,
    boxes: usize,
}

/// The meshes that *count* *stretches* name.
///
/// # Safety
/// All pointers are as long as they say and stay unchanged as long as the meshes are used.
unsafe fn meshes<'a>(stretches: *const Stretch, count: usize) -> Option<Vec<Mesh<'a>>> {
    unsafe { read(stretches, count) }?
        .iter()
        .map(|own| unsafe {
            Some(Mesh {
                x: read(own.x, own.vertices)?,
                y: read(own.y, own.vertices)?,
                z: read(own.z, own.vertices)?,
                corners: read(own.corners, own.triangles.checked_mul(3)?)?,
                first: own.first,
            })
        })
        .collect()
}

/// Find what is joined corner to corner in *count* *stretches*. *records*: what moves each
/// corner, a number for each kind, or null when nothing or the same moves all. *found* gets what
/// `anno_crowd_joined_take` reads and `anno_crowd_joined_free` has to give back.
///
/// # Safety
/// All pointers are as long as they say and stay unchanged during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_joined(
    stretches: *const Stretch,
    count: usize,
    records: *const u32,
    records_count: usize,
    found: *mut *mut Joined,
    sizes: *mut Sizes,
) -> i32 {
    guarded(|| {
        let meshes = unsafe { meshes(stretches, count) }?;
        let records = match records.is_null() {
            true => None,
            false => Some(unsafe { read(records, records_count) }?),
        };
        let [found] = unsafe { write(found, 1) }? else { return None };
        let [sizes] = unsafe { write(sizes, 1) }? else { return None };
        let made = joined::find(&meshes, records)?;
        *sizes = Sizes {
            triangles: made.triangles.len(),
            groups: made.ends.len(),
            boxes: made.owners.len(),
        };
        *found = Box::into_raw(Box::new(made));
        Some(())
    })
}

/// Copy *found* into lists of the *sizes* told: the triangles of one group after the other,
/// where each group ends, the group and record of each box, and its six numbers.
///
/// # Safety
/// *found* is from `anno_crowd_joined` and not freed; the lists have the sizes told.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_joined_take(
    found: *const Joined,
    triangles: *mut u32,
    ends: *mut u32,
    owners: *mut [u32; 2],
    boxes: *mut [f64; 6],
) -> i32 {
    guarded(|| {
        let [found] = unsafe { read(found, 1) }? else { return None };
        unsafe {
            write(triangles, found.triangles.len())?.copy_from_slice(&found.triangles);
            write(ends, found.ends.len())?.copy_from_slice(&found.ends);
            write(owners, found.owners.len())?.copy_from_slice(&found.owners);
            write(boxes, found.boxes.len())?.copy_from_slice(&found.boxes);
        }
        Some(())
    })
}

/// Give *found* back.
///
/// # Safety
/// *found* is from `anno_crowd_joined`, or null, and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_joined_free(found: *mut Joined) {
    if !found.is_null() {
        guarded(|| {
            drop(unsafe { Box::from_raw(found) });
            Some(())
        });
    }
}

/// Keep the triangles *numbers* of *stretches* in *found*, to be asked about.
///
/// # Safety
/// All pointers are as long as they say and stay unchanged during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_faces(
    stretches: *const Stretch,
    count: usize,
    numbers: *const u32,
    numbers_count: usize,
    found: *mut *mut Faces,
) -> i32 {
    guarded(|| {
        let meshes = unsafe { meshes(stretches, count) }?;
        let numbers = unsafe { read(numbers, numbers_count) }?;
        let [found] = unsafe { write(found, 1) }? else { return None };
        *found = Box::into_raw(Box::new(Faces::of(&meshes, numbers)?));
        Some(())
    })
}

/// Ask *faces* question *kind* (faces.rs) with *count* *numbers*; *length* gets how many
/// numbers `anno_crowd_faces_answer` copies.
///
/// # Safety
/// *faces* is from `anno_crowd_faces`, not freed, and nobody else uses it meanwhile.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_faces_ask(
    faces: *mut Faces,
    kind: u32,
    numbers: *const f64,
    count: usize,
    length: *mut usize,
) -> i32 {
    guarded(|| {
        let [faces] = unsafe { write(faces, 1) }? else { return None };
        let [length] = unsafe { write(length, 1) }? else { return None };
        faces.ask(kind, unsafe { read(numbers, count) }?)?;
        *length = faces.answer.len();
        Some(())
    })
}

/// Copy the last answer of *faces* to *answer*.
///
/// # Safety
/// As for `anno_crowd_faces_ask`; *answer* has the length it told.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_faces_answer(faces: *const Faces, answer: *mut f64) -> i32 {
    guarded(|| {
        let [faces] = unsafe { read(faces, 1) }? else { return None };
        unsafe { write(answer, faces.answer.len()) }?.copy_from_slice(&faces.answer);
        Some(())
    })
}

/// Give *faces* back.
///
/// # Safety
/// *faces* is from `anno_crowd_faces`, or null, and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_faces_free(faces: *mut Faces) {
    if !faces.is_null() {
        guarded(|| {
            drop(unsafe { Box::from_raw(faces) });
            Some(())
        });
    }
}

/// Fill the *boxes_count* *boxes* with what each number of *records* moves in *stretches*, or
/// the first with all of it where *records* is null (boxes.rs).
///
/// # Safety
/// All pointers are as long as they say and stay unchanged during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_boxes(
    stretches: *const Stretch,
    count: usize,
    records: *const u32,
    records_count: usize,
    boxes: *mut Ends,
    boxes_count: usize,
) -> i32 {
    guarded(|| {
        let meshes = unsafe { meshes(stretches, count) }?;
        let records = match records.is_null() {
            true => None,
            false => Some(unsafe { read(records, records_count) }?),
        };
        boxes::measure(&meshes, records, unsafe { write(boxes, boxes_count) }?)
    })
}

/// What is right below each of *places_count* *places* in *stretches* (ground.rs). *strips*: how
/// many the places are sorted into.
///
/// # Safety
/// All pointers are as long as they say and stay unchanged during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_below(
    stretches: *const Stretch,
    count: usize,
    places: *const [f64; 3],
    places_count: usize,
    strips: usize,
    numbers: *mut u32,
    heights: *mut f64,
) -> i32 {
    guarded(|| {
        let meshes = unsafe { meshes(stretches, count) }?;
        let places = unsafe { read(places, places_count) }?;
        let numbers = unsafe { write(numbers, places_count) }?;
        ground::below(&meshes, places, strips, numbers, unsafe { write(heights, places_count) }?)
    })
}

/// Give each of *count* *boxes* the number of its group by *rule* (woven.rs).
///
/// # Safety
/// All lists have *count* entries.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_woven(
    boxes: *const Ends,
    diagonals: *const f64,
    count: usize,
    rule: *const Alike,
    groups: *mut u32,
) -> i32 {
    guarded(|| {
        let (boxes, diagonals) = unsafe { (read(boxes, count)?, read(diagonals, count)?) };
        let [rule] = unsafe { read(rule, 1) }? else { return None };
        woven::join(boxes, diagonals, rule, unsafe { write(groups, count) }?)
    })
}

/// What `anno_crowd_names` looks over (names.rs). The first list has one entry for each
/// stretch, the next two one for each triangle of the model.
#[repr(C)]
pub struct Named {
    materials: *const u32,
    piece_of: *const u16,
    numbers: *const u16,
    triangles: usize,
    crowd: *const u16,
    crowd_count: usize,
    jobs: *const Job,
    job_count: usize,
    stories: *const Story,
    story_count: usize,
    cuts: *const f64,
    cut_count: usize,
    story_numbers: *const u32,
    story_number_count: usize,
    pieces: usize,
    around: Ends,
    cells: f64,
}

/// Look over what *named* tells of *stretches*. *answer* gets what `anno_crowd_take` copies and
/// gives back, *length* how long it is.
///
/// # Safety
/// All pointers are as long as they say and stay unchanged during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_names(
    stretches: *const Stretch,
    count: usize,
    named: *const Named,
    answer: *mut *mut Vec<f64>,
    length: *mut usize,
) -> i32 {
    guarded(|| {
        let meshes = unsafe { meshes(stretches, count) }?;
        let [own] = unsafe { read(named, 1) }? else { return None };
        let [answer] = unsafe { write(answer, 1) }? else { return None };
        let [length] = unsafe { write(length, 1) }? else { return None };
        let pieces = unsafe {
            Pieces {
                count: own.pieces,
                piece_of: read(own.piece_of, own.triangles)?,
                numbers: read(own.numbers, own.triangles)?,
                crowd: read(own.crowd, own.crowd_count)?,
                stories: read(own.stories, own.story_count)?,
                cuts: read(own.cuts, own.cut_count)?,
                story_numbers: read(own.story_numbers, own.story_number_count)?,
            }
        };
        let (materials, jobs) =
            unsafe { (read(own.materials, count)?, read(own.jobs, own.job_count)?) };
        let found = names::look_over(&meshes, materials, jobs, &pieces, &own.around, own.cells)?;
        *length = found.len();
        *answer = Box::into_raw(Box::new(found));
        Some(())
    })
}

/// Copy *answer* to *to*, which is as long as was told, and give it back.
///
/// # Safety
/// *answer* is from `anno_crowd_names` and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_take(answer: *mut Vec<f64>, to: *mut f64) -> i32 {
    guarded(|| {
        if answer.is_null() {
            return None;
        }
        let answer = unsafe { Box::from_raw(answer) };
        unsafe { write(to, answer.len()) }?.copy_from_slice(&answer);
        Some(())
    })
}

/// Write what *told* tells of the pieces into *count* textures at *stories*, each *length*
/// floats (rows.rs).
///
/// # Safety
/// All pointers are as long as they say and stay unchanged during the call; the textures do not
/// share memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_rows(
    told: *const rows::Told,
    stories: *const *mut f32,
    count: usize,
    length: usize,
) -> i32 {
    guarded(|| {
        let [told] = unsafe { read(told, 1) }? else { return None };
        let shown = unsafe { rows::shown(told) }?;
        shown.write(&mut unsafe { rows::textures(stories, count, length) }?)
    })
}

/// The motion of a model with *pieces* pieces and *count* numbers, those of its small things
/// among them. `anno_crowd_motion_free` has to give it back. Before the first step it needs
/// `anno_crowd_motion_plan` and `anno_crowd_motion_state`.
#[unsafe(no_mangle)]
pub extern "C" fn anno_crowd_motion(pieces: usize, count: usize) -> *mut Motion {
    Box::into_raw(Box::new(Motion::new(pieces, count)))
}

/// # Safety
/// *motion* is from `anno_crowd_motion` and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_motion_free(motion: *mut Motion) {
    if !motion.is_null() {
        drop(unsafe { Box::from_raw(motion) });
    }
}

/// From now on the pieces go the ways of the plan *told*.
///
/// # Safety
/// *motion* is from `anno_crowd_motion`; all lists are as long as they say.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_motion_plan(motion: *mut Motion, told: *const PlanTold) -> i32 {
    guarded(|| unsafe { motion.as_mut()?.take_plan(told.as_ref()?) })
}

/// Go on from the state *told*. After an error the motion is as it was.
///
/// # Safety
/// As for `anno_crowd_motion_plan`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_motion_state(
    motion: *mut Motion,
    told: *const StateTold,
) -> i32 {
    guarded(|| unsafe { motion.as_mut()?.take_state(told.as_ref()?) })
}

/// Move on to the moment *now*, in seconds. *plays*: 1 while the picture plays, and 2 more while
/// the effect waits.
///
/// # Safety
/// *motion* is from `anno_crowd_motion`, *answer* can be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_motion_step(
    motion: *mut Motion,
    now: f64,
    plays: u32,
    answer: *mut Answer,
) -> i32 {
    guarded(|| {
        let (motion, answer) = unsafe { (motion.as_mut()?, answer.as_mut()?) };
        *answer = motion.step(now, plays & 1 != 0, plays & 2 != 0)?;
        Some(())
    })
}

/// The effect *told* plays from now on; null: none does.
///
/// # Safety
/// *motion* is from `anno_crowd_motion`; all that *told* points to stays until another effect is
/// told or this one is over.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_motion_flight(
    motion: *mut Motion,
    told: *const flying::Told,
) -> i32 {
    guarded(|| unsafe { motion.as_mut()?.fly(told.as_ref()) })
}

/// Who is on the ground and what hangs while that effect plays.
///
/// # Safety
/// As for `anno_crowd_motion_plan`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_motion_crew(
    motion: *mut Motion,
    told: *const flying::CrewTold,
) -> i32 {
    guarded(|| unsafe { motion.as_mut()?.take_crew(told.as_ref()?) })
}

/// What breaks in that effect; told again with the film once that is there.
///
/// # Safety
/// As for `anno_crowd_motion_flight`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_motion_breaks(
    motion: *mut Motion,
    told: *const breaking::Told,
) -> i32 {
    guarded(|| unsafe { motion.as_mut()?.take_breaks(told.as_ref()?) })
}

/// What is in chunks: the numbers and all their poses, now and as the way home began.
#[repr(C)]
pub struct ApartView {
    now: breaking::ApartTold,
    lay: breaking::ApartTold,
}

/// *found* points to that until the next call with this *motion*.
///
/// # Safety
/// *motion* is from `anno_crowd_motion`, *found* can be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_motion_apart(
    motion: *const Motion,
    found: *mut ApartView,
) -> i32 {
    guarded(|| {
        let (motion, found) = unsafe { (motion.as_ref()?, write(found, 1)?.first_mut()?) };
        let (now, lay) = motion.apart()?;
        let told = breaking::ApartTold::of;
        *found = ApartView { now: told(Some(now)), lay: told(lay) };
        Some(())
    })
}

/// Of each of the *count* *walkers* whether it is in the air now.
///
/// # Safety
/// *motion* is from `anno_crowd_motion`; both lists are as long as *count* says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_motion_off(
    motion: *const Motion,
    walkers: *const flying::Walker,
    count: usize,
    found: *mut u8,
) -> i32 {
    guarded(|| {
        let (walkers, found) = unsafe { (read(walkers, count)?, write(found, count)?) };
        unsafe { motion.as_ref() }?.off(walkers, found);
        Some(())
    })
}

/// Where all is now; what *view* gets is there until *motion* is used again.
///
/// # Safety
/// As for `anno_crowd_motion_step`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_motion_view(motion: *mut Motion, view: *mut View) -> i32 {
    guarded(|| {
        *unsafe { view.as_mut() }? = unsafe { motion.as_mut() }?.view();
        Some(())
    })
}

/// `anno_crowd_rows` with the ways, turns and what is hidden from *motion*.
///
/// # Safety
/// As for both.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_motion_rows(
    motion: *const Motion,
    told: *const rows::Told,
    stories: *const *mut f32,
    count: usize,
    length: usize,
) -> i32 {
    guarded(|| {
        let (motion, told) = unsafe { (motion.as_ref()?, told.as_ref()?) };
        let (things, turned) = (motion.moved_things(), motion.turned_numbers());
        let turns: Vec<_> = motion.turns.iter().flatten().copied().collect();
        let shown = rows::Shown {
            offsets: &motion.offsets,
            faded: &motion.faded,
            moved: &things,
            turned: &turned,
            turns: &turns,
            gone: &motion.hidden,
            chunks: motion.apart().map_or(&[], |(now, _)| &now.poses),
            ..unsafe { rows::shown(told) }?
        };
        shown.write(&mut unsafe { rows::textures(stories, count, length) }?)
    })
}

/// The names beside an exploded view. `anno_crowd_labels_free` has to give them back.
#[unsafe(no_mangle)]
pub extern "C" fn anno_crowd_labels() -> *mut Labels {
    Box::into_raw(Box::default())
}

/// # Safety
/// *labels* is from `anno_crowd_labels` and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_labels_free(labels: *mut Labels) {
    if !labels.is_null() {
        drop(unsafe { Box::from_raw(labels) });
    }
}

/// From now on these are what can have a name.
///
/// # Safety
/// *labels* is from `anno_crowd_labels`; all lists are as long as they say.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_labels_items(
    labels: *mut Labels,
    told: *const labels::ItemsTold,
) -> i32 {
    guarded(|| unsafe { labels.as_mut()?.take_items(told.as_ref()?) })
}

/// The names of the picture *told*; what *answer* gets is there until *labels* is used again.
///
/// # Safety
/// As for `anno_crowd_labels_items`; *answer* can be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_labels_arrange(
    labels: *mut Labels,
    told: *const labels::PictureTold,
    answer: *mut labels::Answer,
) -> i32 {
    guarded(|| {
        let found = unsafe { labels.as_mut()?.arrange(told.as_ref()?) }?;
        *unsafe { answer.as_mut() }? = found;
        Some(())
    })
}

/// *count* *lamps* that hang on a building; null when they cannot be read.
/// `anno_crowd_sway_free` has to give them back.
///
/// # Safety
/// *lamps* is as long as *count* says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_sway(lamps: *const Lamp, count: usize) -> *mut Sway {
    match unsafe { read(lamps, count) } {
        Some(lamps) => Box::into_raw(Box::new(Sway::new(lamps))),
        None => std::ptr::null_mut(),
    }
}

/// # Safety
/// *sway* is from `anno_crowd_sway` and is not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_sway_free(sway: *mut Sway) {
    if !sway.is_null() {
        drop(unsafe { Box::from_raw(sway) });
    }
}

/// The lamps go on to the *moment*; *found* gets where each of the *count* is.
///
/// # Safety
/// *sway* is from `anno_crowd_sway`, *found* has room for all, lists are as long as they say.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_crowd_sway_step(
    sway: *mut Sway,
    moment: *const Moment,
    found: *mut Swung,
    count: usize,
) -> i32 {
    guarded(|| {
        let found = unsafe { write(found, count) }?;
        unsafe { sway.as_mut()?.step(moment.as_ref()?, found) }
    })
}
