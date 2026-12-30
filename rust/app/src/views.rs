//! `--views <view> ...` with `--record` or `--check <picture>`: the last picture once more from each of these
//! views, for whoever looks for something in it. A view is "yaw,pitch,zoom", in degrees and as
//! the wheel zooms (1 has the whole model), as "105m" from so far away, or "fill": all of it fills
//! the picture, as when it is opened in the window. Behind the first two can stand ",x,y,z"
//! if it looks at a place: in sizes of the model from the middle of its ground, as `lies.txt`
//! gives the places; with a "t" at the end in tiles of the picture ("30,20,8m,-2,0.5,5t"). The view "hunt" goes by itself to what hangs in the air (hanging.rs) and what
//! ends upright or high up: from low outside, and from above. "gun" goes to the first gun of a
//! show, from three sides, and "people" to three of them.
use std::path::Path;

use anno_effects::shape::Block;
use anno_files::png;

use crate::picture::Scene;
use crate::recorder::Look;

const CHANNELS: usize = 3;
/// Until then somebody who is too far away has gone (255 / 30 ticks of a tenth of a second).
pub const GOES: std::time::Duration = std::time::Duration::from_millis(1000);
const HUNTED: usize = 6; // bodies that "hunt" goes to
const LOOKS: [f64; 2] = [6.0, 55.0]; // degrees: from how high up
const SHARE: f64 = 0.45; // of the picture that such a body fills, about
const NEAREST: f64 = 12.0; // the zoom, at most
const NEAR: f64 = 0.05; // of the model: so much around something small is seen too
const BY_GUN: [(&str, [f64; 2]); 3] =
    [("side", [90.0, 8.0]), ("back", [150.0, 25.0]), ("front", [40.0, 12.0])];
// degrees around it from the way in which it fires, and from how high up
const PEOPLE: usize = 3; // so many of them "people" goes to,
const FROM_NEAR: f64 = 6.0; // times as far away as they are tall,
const OVER_THEM: f64 = 22.0; // and from so many degrees up

/// As the wheel zooms, from so far away, or so that all of it fills the picture as in the window.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Near {
    Zoom(f64),
    Away(f64),
    Fills,
}

#[derive(Clone, Debug, PartialEq)]
pub struct View {
    name: String,
    yaw: f64,
    pitch: f64,
    near: Near,
    at: Option<[f64; 3]>,
    /// `at` is in tiles of the picture, not in sizes of the model.
    is_in_scene: bool,
}

impl View {
    fn read(word: &str) -> Result<Self, String> {
        let (word, is_in_scene) = word.strip_suffix('t').map_or((word, false), |own| (own, true));
        let is_away = word.split(',').nth(2).is_some_and(|own| own.ends_with('m'));
        let number = |own: &str| own.trim().trim_end_matches('m').parse().ok();
        if let Some(own) = word.strip_suffix(",fill") {
            return Ok(Self { near: Near::Fills, ..Self::read(&format!("{own},1"))? });
        }
        let numbers: Vec<f64> = word.split(',').filter_map(number).collect();
        let (own, at) = match numbers[..] {
            [yaw, pitch, zoom] => ([yaw, pitch, zoom], None),
            [yaw, pitch, zoom, x, y, z] => ([yaw, pitch, zoom], Some([x, y, z])),
            _ => return Err(format!("--views {word}: not yaw,pitch,zoom or yaw,pitch,zoom,x,y,z")),
        };
        let [yaw, pitch, near] = own;
        let near = if is_away { Near::Away(near) } else { Near::Zoom(near) };
        let [yaw, pitch] = [yaw, pitch].map(f64::to_radians);
        Ok(Self { name: String::new(), yaw, pitch, near, at, is_in_scene })
    }
}

/// Whether the program is to look itself for what is wrong.
pub fn hunts_for() -> bool {
    has_word("hunt") || crate::told("--strip").next().is_some()
}

/// To a place in the scene around which something so large, half of it, is.
fn toward(scene: &Scene, name: &str, place: [f64; 3], half: f64) -> [View; 2] {
    // From outside: nothing stands before it there.
    let middle = scene.block.middle();
    let yaw = (place[0] - middle[0]).atan2(place[2] - middle[2]);
    let zoom = (SHARE * scene.block.diagonal() / half.max(1e-6)).clamp(1.0, NEAREST);
    LOOKS.map(|pitch| View {
        name: format!("{name}_{pitch:.0}"),
        yaw,
        pitch: pitch.to_radians(),
        near: Near::Zoom(zoom),
        at: Some(place),
        is_in_scene: true,
    })
}

/// To each of what may lie wrong in the scene as it is now; what hangs is told in hanging.txt.
fn hunts(scene: &Scene, folder: &Path) -> Result<Vec<View>, String> {
    let mut views = Vec::new();
    let mut told = String::new();
    if let Some((found, size)) = scene.hangs() {
        for (number, own) in found.iter().enumerate() {
            let at = own.middle.map(|own| format!("{own:.2}")).join(" ");
            told += &format!("{number}: {} cells at {at}, {}\n", own.cells, own.name);
            if number < HUNTED {
                let half = own.half.max(NEAR * size);
                views.extend(toward(scene, &format!("hangs_{number}"), own.middle, half));
            }
        }
    }
    let file = folder.join("hanging.txt");
    std::fs::write(&file, told).map_err(|why| format!("{}: {why}", file.display()))?;
    let found = scene.show.as_ref().map(|own| own.ruins.suspects()).unwrap_or_default();
    for own in found.into_iter().take(HUNTED) {
        let Some(place) = scene.place_of(own.at) else { continue };
        views.extend(toward(scene, &own.name, place, own.half * scene.block.diagonal()));
    }
    Ok(views)
}

/// To the first gun of the show.
fn by_gun(scene: &mut Scene) -> Result<Vec<View>, String> {
    let (place, half, yaw) = scene.gun().ok_or("--views gun: this show has no gun")?;
    let zoom = SHARE * scene.block.diagonal() / half;
    Ok(BY_GUN
        .map(|(name, [around, pitch])| View {
            name: format!("gun_{name}"),
            yaw: yaw + around.to_radians(),
            pitch: pitch.to_radians(),
            near: Near::Zoom(zoom),
            at: Some(place),
            is_in_scene: true,
        })
        .to_vec())
}

/// To some of the people, from outside.
fn by_people(scene: &Scene) -> Vec<View> {
    let (all, middle) = (scene.people(), scene.block.middle());
    let every = (all.len() / PEOPLE).max(1);
    let view = |(number, own): (usize, &Block)| {
        let place = own.middle();
        View {
            name: format!("person_{number}"),
            yaw: (place[0] - middle[0]).atan2(place[2] - middle[2]),
            pitch: OVER_THEM.to_radians(),
            near: Near::Away(FROM_NEAR * (own.high[1] - own.low[1])),
            at: Some(place),
            is_in_scene: true,
        }
    };
    all.iter().step_by(every).take(PEOPLE).enumerate().map(view).collect()
}

fn has_word(own: &str) -> bool {
    crate::told("--views").take_while(|word| !word.starts_with("--")).any(|word| word == own)
}

/// Whether "hunt" was asked for, and the other views.
pub fn wanted() -> Result<(bool, Vec<View>), String> {
    let words = crate::told("--views").take_while(|word| !word.starts_with("--"));
    let words = words.filter(|word| !["gun", "people"].contains(&word.as_str()));
    let (hunts, own): (Vec<_>, Vec<_>) = words.partition(|word| word == "hunt");
    let own: Result<_, _> = own.iter().map(|word| View::read(word)).collect();
    Ok((!hunts.is_empty(), own?))
}

/// Draw what is there now from each of the *views*, and as `hunts` says.
pub fn draws(
    scene: &mut Scene,
    look: &Look,
    folder: &Path,
    (is_hunt, views): &(bool, Vec<View>),
) -> Result<(), String> {
    let mut pixels = Vec::new();
    let mut hunted = if *is_hunt { hunts(scene, folder)? } else { Vec::new() };
    if has_word("gun") {
        hunted.extend(by_gun(scene)?);
    }
    if has_word("people") {
        hunted.extend(by_people(scene));
    }
    for (number, view) in views.iter().chain(&hunted).enumerate() {
        let camera = &mut scene.camera;
        (camera.yaw, camera.pitch, camera.zoom) = (view.yaw, view.pitch, 1.0);
        camera.zoom = match view.near {
            Near::Zoom(zoom) => zoom,
            Near::Fills => 1.0,
            Near::Away(away) => camera.eye().away / away,
        };
        (camera.pan, camera.turned) = ([0.0; 2], [0.0; 2]);
        if let Some(at) = view.at {
            let place = if view.is_in_scene { Some(at) } else { scene.place_of(at) };
            scene.camera.center = place.ok_or("--views: the show is over, end it with --limit")?;
        }
        if view.near == Near::Fills {
            scene.fills_anew();
        }
        scene.looks_again();
        scene.draw_settled()?;
        (look.read)(&mut pixels);
        let name = if view.name.is_empty() { (number + 1).to_string() } else { view.name.clone() };
        let away = scene.camera.eye().away;
        let second = crate::clock::shown();
        let told = format!("{away:.1} away from what it looks at, at {second:.1} s of its clock");
        crate::window::say(&format!("view_{name}: {told}"));
        saves(&folder.join(format!("view_{name}.png")), &pixels, look.wide)?;
    }
    Ok(())
}

/// A picture whose lines, each so *wide*, go up, as the card gives them.
fn saves(file: &Path, pixels: &[[u8; 4]], wide: usize) -> Result<(), String> {
    let lines = pixels.chunks_exact(wide).rev().flatten();
    let lines: Vec<u8> = lines.flat_map(|own| [own[0], own[1], own[2]]).collect();
    let bytes = png::packed(&lines, wide, CHANNELS).ok_or("the picture cannot be packed")?;
    std::fs::write(file, bytes).map_err(|why| format!("{}: {why}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_has_three_numbers_or_a_place_too() {
        let own = View::read("90,-10,4").unwrap();
        assert!((own.yaw - std::f64::consts::FRAC_PI_2).abs() < 1e-12 && own.pitch < 0.0);
        assert_eq!((own.near, own.at), (Near::Zoom(4.0), None));
        assert_eq!(View::read("90,-10,105m").unwrap().near, Near::Away(105.0));
        assert_eq!(View::read("30,20,fill").unwrap().near, Near::Fills);
        assert_eq!(View::read("0,5,2,0.1,0,-0.2").unwrap().at, Some([0.1, 0.0, -0.2]));
        let own = View::read("0,5,8m,-2,0.5,5t").unwrap();
        assert_eq!((own.at, own.near), (Some([-2.0, 0.5, 5.0]), Near::Away(8.0)));
        assert!(own.is_in_scene && !View::read("0,5,2,1,0,2").unwrap().is_in_scene);
        assert!(View::read("0,5").is_err() && View::read("a,b,c").is_err());
    }
}
