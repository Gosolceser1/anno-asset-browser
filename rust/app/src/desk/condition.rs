//! What makes a model look wrong though all its files are there, for the Debug report
//! (`model_health` of app/debug_tools.py): pictures that are almost black or very small, colours of
//! an owner, a clip that moves none of the joints or tears the mesh. All of it is asked of the
//! object's own files. The limits are this program's own, as in Python: they only choose what is
//! told and change no picture.
use std::collections::{BTreeMap, BTreeSet};

use anno_export::any::any;
use anno_files::animation::{Animation, Animations};
use anno_files::cfg::Node;
use anno_files::clip::Clip;
use anno_files::game::Game;
use anno_files::material::Dye;
use anno_files::parts::{Kind, Part};
use anno_files::rdm::{self, Mesh, Model};
use anno_files::sequence::Sequences;
use anno_files::skeleton::{Layer, Matrix, Skeleton};

/// A picture whose mean brightness is lower looks black, of 255.
const DARK: f64 = 12.0;
/// One with no longer side looks blurred.
const SMALL: usize = 128;
/// So large is the copy of which the brightness is taken.
const COPY: usize = 64;
/// Looked at so often while the clip plays, at so many triangles.
const TIMES: usize = 4;
const TRIANGLES: usize = 2500;
/// An edge that is longer or shorter than these shares of what it was is a stretched one, when it
/// changes by more than this share of the size of the mesh: seams between two joints always do.
const LONGER: f64 = 1.5;
const SHORTER: f64 = 0.5;
const VISIBLE: f64 = 0.01;
/// From this share of its edges on, or with one torn, a mesh is named.
const MANY: f64 = 0.01;
const LISTED: usize = 20;

/// How far a clip pulls the edges of a mesh apart.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Stretch {
    edges: usize,
    stretched: usize,
    /// Longer though both ends follow the same joints alike, which nothing stiff does.
    torn: usize,
    worst: f64,
    /// Seconds into the clip.
    at: f64,
}

/// A material with the mesh it is on.
fn called(part: &Part, material: &str) -> String {
    format!("{} {material}", base(&part.mesh))
}

fn base(file: &str) -> &str {
    file.rsplit('/').next().unwrap_or(file)
}

fn brightness(pixels: &[[u8; 4]]) -> f64 {
    let own = |own: &[u8; 4]| {
        let [red, green, blue, _] = own.map(f64::from);
        0.299 * red + 0.587 * green + 0.114 * blue
    };
    pixels.iter().map(own).sum::<f64>() / pixels.len().max(1) as f64
}

/// What the pictures of the *parts* say: dark ones, small ones, and who wears an owner's colour.
/// *unread* takes the pictures that this program cannot read.
fn pictures(
    game: &Game,
    parts: &[Part],
    stops: &dyn Fn() -> bool,
    unread: &mut BTreeSet<String>,
) -> [BTreeSet<String>; 3] {
    let mut used: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    let mut dyed = BTreeSet::new();
    for part in parts {
        for own in part.materials.iter() {
            if let Some(file) = &own.diffuse {
                used.entry(file).or_default().insert(called(part, &own.name));
            }
            if matches!(own.dye, Dye::Owner { .. }) {
                dyed.insert(called(part, &own.name));
            }
        }
    }
    let (mut dark, mut small) = (BTreeSet::new(), BTreeSet::new());
    for (file, who) in used.into_iter().take_while(|_| !stops()) {
        let read = game.bytes(file).ok().and_then(|own| any(&own, COPY));
        let who = who.into_iter().next().unwrap_or_default();
        let Some(([wide, high], pixels)) = read else {
            unread.insert(format!("{file} ({who})"));
            continue;
        };
        let light = brightness(&pixels.own);
        if light < DARK {
            dark.insert(format!("{who}: {}, {light:.0} of 255", base(file)));
        }
        if wide.max(high) <= SMALL {
            small.insert(format!("{who}: {}, {wide} x {high}", base(file)));
        }
    }
    [dark, small, dyed]
}

/// Where a corner of the *mesh* stands in the *pose*; None: no joint holds it.
fn posed(mesh: &Mesh, at: usize, pose: &[Matrix]) -> Option<[f64; 3]> {
    let place = mesh.positions.get(at)?.map(f64::from);
    let (mut sum, mut found) = (0.0, [0.0; 3]);
    for own in &mesh.influences {
        for (&joint, &weight) in own.joints.get(at)?.iter().zip(own.weights.get(at)?) {
            let Some(by) = pose.get(usize::from(joint)).filter(|_| weight > 0) else { continue };
            let weight = f64::from(weight);
            for (axis, to) in found.iter_mut().enumerate() {
                let turned: f64 = (0..3).map(|own| by[4 * own + axis] * place[own]).sum();
                *to += (turned + by[12 + axis]) * weight;
            }
            sum += weight;
        }
    }
    (sum > 0.0).then(|| found.map(|own| own / sum))
}

fn far(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|axis| (a[axis] - b[axis]).powi(2)).sum::<f64>().sqrt()
}

/// Whether both corners follow the same joints by the same shares.
fn is_held_alike(mesh: &Mesh, a: usize, b: usize) -> bool {
    mesh.influences.iter().all(|own| {
        own.joints.get(a) == own.joints.get(b) && own.weights.get(a) == own.weights.get(b)
    })
}

/// How the *mesh* is pulled in a *pose* at that second, added to *found*.
fn pulls(mesh: &Mesh, pose: &[Matrix], seconds: f64, found: &mut Stretch) {
    let mut ends = [[f64::MAX; 3], [f64::MIN; 3]];
    for own in &mesh.positions {
        for axis in 0..3 {
            ends[0][axis] = ends[0][axis].min(f64::from(own[axis]));
            ends[1][axis] = ends[1][axis].max(f64::from(own[axis]));
        }
    }
    let visible = VISIBLE * far(ends[0], ends[1]);
    let all = mesh.indices.as_chunks::<3>().0;
    for corners in all.iter().step_by((all.len() / TRIANGLES).max(1)) {
        let corners = corners.map(|own| own as usize);
        let rests = corners.map(|own| mesh.positions.get(own).map(|own| own.map(f64::from)));
        let stands = corners.map(|own| posed(mesh, own, pose));
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let (Some(from), Some(to)) = (rests[a].zip(rests[b]), stands[a].zip(stands[b])) else {
                continue;
            };
            let (was, is) = (far(from.0, from.1), far(to.0, to.1));
            if was < 1e-5 || !is.is_finite() {
                continue;
            }
            found.edges += 1;
            let ratio = is / was;
            if (is - was).abs() < visible || ratio <= 0.0 {
                continue;
            }
            if ratio.max(1.0 / ratio) > found.worst {
                (found.worst, found.at) = (ratio.max(1.0 / ratio), seconds);
            }
            found.stretched += usize::from(!(SHORTER..=LONGER).contains(&ratio));
            let is_torn = ratio > LONGER && is_held_alike(mesh, corners[a], corners[b]);
            found.torn += usize::from(is_torn);
        }
    }
}

/// What is wrong with the *clip* on that *model*; None: nothing.
fn moved(model: &Model, clip: &Clip, animations: &Animations, root: &Node) -> Option<String> {
    let Some(skeleton) = Skeleton::of(model) else {
        return Some("mesh has no joints".into());
    };
    let Some(bound) = skeleton.bind(clip) else {
        let first = clip.tracks.first().map_or("", |own| own.joint.as_str());
        return Some(format!(
            "no matching joints for {} tracks, starting with {first}…",
            clip.tracks.len()
        ));
    };
    let mut found = Stretch::default();
    for time in 0..TIMES {
        let seconds = clip.seconds() * time as f64 / TIMES as f64;
        let layer = Layer { clip, bound: &bound, seconds, share: 1.0 };
        let pose = skeleton.pose(&[layer], animations.rule(root));
        model.meshes.iter().for_each(|own| pulls(own, &pose, seconds, &mut found));
    }
    let share = found.stretched as f64 / found.edges.max(1) as f64;
    (found.torn > 0 || share >= MANY).then(|| {
        format!(
            "{:.1} % of its edges change by more than half, at most x{:.1} at {:.2} s{}",
            100.0 * share,
            found.worst,
            found.at,
            if found.torn > 0 { "; some are torn" } else { "" }
        )
    })
}

/// The clips that the *parts* play and that do not fit them.
/// *unread* takes the clips that this program cannot read.
fn clips(
    game: &Game,
    parts: &[Part],
    stops: &dyn Fn() -> bool,
    unread: &mut BTreeSet<String>,
) -> Result<BTreeSet<String>, String> {
    let animations = Animations::open(game)?;
    let (mut found, mut seen) = (BTreeSet::new(), BTreeSet::new());
    let mut roots: BTreeMap<&str, Option<(Node, Sequences)>> = BTreeMap::new();
    let models = parts.iter().filter(|own| own.kind == Kind::Model);
    for part in models.take_while(|_| !stops()) {
        let Some(sequence) = part.sequence else { continue };
        if !seen.insert((part.cfg.as_str(), part.entry, sequence)) {
            continue;
        }
        let read = || {
            let own = Node::read(&String::from_utf8_lossy(&game.bytes(&part.cfg).ok()?));
            let sequences = Sequences::read(&own);
            Some((own, sequences))
        };
        let Some((root, sequences)) = roots.entry(&part.cfg).or_insert_with(read) else { continue };
        let Some(playing) = sequences.all.iter().find(|own| own.id == sequence) else { continue };
        let all = animations.of(game, &part.cfg, root, part.entry);
        let numbers = playing.clips.iter().filter(|own| own.model == part.entry);
        let numbers: BTreeSet<usize> = numbers.map(|own| own.animation).collect();
        // The games do not play one with the scale 0.
        let plays = |own: &&Animation| own.scale != 0.0 && !own.file.is_empty();
        let own = numbers.into_iter().filter_map(|own| all.get(own)?.as_ref()).filter(plays);
        let own: Vec<&Animation> = own.collect();
        if own.is_empty() {
            continue;
        }
        // The census names a mesh that cannot be read.
        let model = game.bytes(&part.mesh).ok().and_then(|own| rdm::read(&own, false).ok());
        let Some(model) = model else { continue };
        for own in own {
            let Ok(clip) = animations.clip(game, &own.file) else {
                unread.insert(own.file.clone());
                continue;
            };
            if let Some(why) = moved(&model, &clip, &animations, root) {
                found.insert(format!("{} with {}: {why}", base(&part.mesh), base(&own.file)));
            }
        }
    }
    Ok(found)
}

/// The lines about how the *parts* look; none: nothing was found.
/// *unread* takes the files that this program cannot read.
pub fn lines(
    game: &Game,
    parts: &[Part],
    stops: &dyn Fn() -> bool,
    unread: &mut BTreeSet<String>,
) -> Vec<String> {
    let [dark, small, dyed] = pictures(game, parts, stops, unread);
    let (moved, why) = match clips(game, parts, stops, unread) {
        Ok(own) => (own, None),
        Err(why) => (BTreeSet::new(), Some(format!("NOT FOUND: the animations: {why}"))),
    };
    let mut lines = Vec::new();
    for (title, about, own) in [
        ("Animation compatibility warnings", "missing joints or excessive mesh deformation", moved),
        ("Near-black textures", "the source texture is nearly black", dark),
        ("Low-resolution textures", "limited source resolution can blur details", small),
        ("Player-colored textures", "uses the selected player color", dyed),
    ] {
        if own.is_empty() {
            continue;
        }
        lines.extend([String::new(), format!("{title}: {}", own.len()), format!("  ({about})")]);
        lines.extend(own.iter().take(LISTED).map(|own| format!("  {own}")));
        if own.len() > LISTED {
            lines.push(format!("  … {} more", own.len() - LISTED));
        }
    }
    lines.extend(why);
    lines
}

#[cfg(test)]
mod tests {
    use anno_files::rdm::Influences;
    use anno_files::skeleton::UNMOVED;

    use super::*;

    #[test]
    fn black_is_dark_and_white_is_not() {
        assert_eq!(brightness(&[[0, 0, 0, 255]; 4]), 0.0);
        assert!((brightness(&[[255; 4]; 4]) - 255.0).abs() < 1e-6);
        assert!(brightness(&[[10, 10, 10, 0]]) < DARK);
    }

    /// A triangle whose third corner hangs on a second joint.
    fn mesh(third: u8) -> Mesh {
        let joints = vec![[0; 4], [0; 4], [third, 0, 0, 0]];
        Mesh {
            positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            influences: vec![Influences { joints, weights: vec![[255, 0, 0, 0]; 3] }],
            indices: vec![0, 1, 2],
            ..Mesh::default()
        }
    }

    #[test]
    fn a_joint_that_goes_away_stretches_two_edges() {
        let mut away = UNMOVED;
        away[13] = 5.0;
        let mut found = Stretch::default();
        pulls(&mesh(1), &[UNMOVED, away], 0.5, &mut found);
        assert_eq!((found.edges, found.stretched, found.torn, found.at), (3, 2, 0, 0.5));
        assert!((found.worst - 6.0).abs() < 1e-6);
        // All on one joint: it goes as a whole.
        let mut found = Stretch::default();
        pulls(&mesh(0), &[away, UNMOVED], 0.5, &mut found);
        assert_eq!((found.edges, found.stretched, found.torn), (3, 0, 0));
    }

    #[test]
    fn a_joint_that_grows_tears() {
        let large = std::array::from_fn(|at| if at < 12 { 3.0 * UNMOVED[at] } else { UNMOVED[at] });
        let mut found = Stretch::default();
        pulls(&mesh(0), &[large], 0.0, &mut found);
        assert_eq!((found.stretched, found.torn), (3, 3));
    }
}
