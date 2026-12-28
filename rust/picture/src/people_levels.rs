//! Which of its meshes each person of Anno 117 is drawn with: the twin of
//! app/crowd_levels_117.py (Chooser.level), which says where the rules come from.
use anno_bridge::{guarded, read, write};

/// Numbers of one person: where it stands (a matrix), half the size of its box, the areas
/// below which each simpler mesh may be taken, and which meshes there are (bit 1: mesh 1, ...).
const ROW: usize = 16 + 3 + SIMPLER + 1;
const SIMPLER: usize = 4;

struct Rules {
    distances: [f64; SIMPLER],
    bias: f64,
}

struct Camera<'a> {
    view: &'a [f64; 16],
    proj: &'a [f64; 16],
    distance: Option<f64>, // for a camera without perspective
}

fn length(values: [f64; 3]) -> f64 {
    values.iter().map(|value| value * value).sum::<f64>().sqrt()
}

fn picture_area([x, y, z]: [f64; 3], radius: f64, camera: &Camera) -> f64 {
    let whole = 4.0 * radius * radius * camera.proj[0] * camera.proj[5];
    let room = z * z - radius * radius;
    if camera.distance.is_some() {
        whole
    } else if room <= 0.0 {
        f64::INFINITY
    } else {
        whole * ((x * x + room) * (y * y + room)).sqrt() / (room * room)
    }
}

fn level(row: &[f64; ROW], camera: &Camera, rules: &Rules) -> u8 {
    let (world, half, areas, there) = (&row[..16], &row[16..19], &row[19..23], row[23] as u32);
    let view = camera.view;
    let centre = std::array::from_fn(|axis| {
        view[axis] * world[12]
            + view[axis + 4] * world[13]
            + view[axis + 8] * world[14]
            + view[axis + 12]
    });
    let size = |k: usize| length([world[4 * k], world[4 * k + 1], world[4 * k + 2]]);
    let radius = length(std::array::from_fn(|k| half[k] * size(k)));
    let area = picture_area(centre, radius, camera) * rules.bias;
    let distance = camera.distance.unwrap_or_else(|| length(centre));
    let wanted = (0..SIMPLER)
        .rfind(|&k| areas[k] > area && distance > rules.distances[k] * rules.bias)
        .map_or(0, |finer| finer + 1);
    if wanted == 0 || there == 0 {
        return 0;
    }
    let simplest = there.ilog2() as usize;
    (wanted..=simplest).find(|&k| there >> k & 1 == 1).unwrap_or(simplest) as u8
}

/// The mesh of each person in *rows* (ROW numbers each). *camera*: the view and the projection
/// matrix by columns, and the distance that counts for one without perspective (else not a
/// number); *rules*: the distances beyond which the simpler meshes may be taken, and the bias.
///
/// # Safety
/// *rows* has *numbers* numbers, *camera* 33, *rules* 5, and *levels* room for one per person.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_picture_people_levels(
    rows: *const f64,
    numbers: usize,
    camera: *const f64,
    rules: *const f64,
    levels: *mut u8,
) -> i32 {
    guarded(|| {
        let (rows, []) = unsafe { read(rows, numbers) }?.as_chunks::<ROW>() else { return None };
        let (camera, rules) = unsafe { (read(camera, 33)?, read(rules, SIMPLER + 1)?) };
        let camera = Camera {
            view: camera[..16].try_into().ok()?,
            proj: camera[16..32].try_into().ok()?,
            distance: (!camera[32].is_nan()).then_some(camera[32]),
        };
        let rules = Rules { distances: rules[..SIMPLER].try_into().ok()?, bias: rules[SIMPLER] };
        for (row, out) in rows.iter().zip(unsafe { write(levels, rows.len()) }?) {
            *out = level(row, &camera, &rules);
        }
        Some(())
    })
}
