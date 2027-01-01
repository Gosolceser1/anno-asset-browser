//! The lamps of an object as `KHR_lights_punctual`, as they shine at night. The colour, the reach and the cone are the
//! game's (`lamp_light`), what glTF calls a lamp is not quite the same:
//! - its light on a surface is colour / pi * candela / distance^2. Anno 117 fades like that (functions_light.fxh,
//!   GetPointLightAttenuation), so pi times the colour is the same light, but for the last of the reach.
//! - Anno 1800 fades by (1 - distance / reach)^falloff, and its surfaces get pi times as much. No strength makes those
//!   two alike: here they are at the distance where they touch, everywhere else the lamp of glTF is the brighter one.
//!
//! When a lamp is on only at times: `comes`. Left out: how its colour changes, what of it is seen in the air, and lamps that shine with an area.
use std::f64::consts::PI;

use anno_files::daylight::Hour;
use anno_files::game::{Game, Which};
use anno_files::gate::{self, Shown};
use anno_files::json::Json;
use anno_files::lamp_light::{Now, Rules, Shining};
use anno_files::lamps::Lamp;
use anno_files::skeleton::Matrix;
use anno_render::matrix::times;

use crate::comes::{self, Comes};
use crate::glb::object;

pub const NAME: &str = "KHR_lights_punctual";

/// A lamp of glTF shines along its own -z, one of the games along -y: a quarter turn about x, column by column.
#[rustfmt::skip]
const TURNED: Matrix =
    [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
/// The widest that a cone of glTF may be, to each side.
const WIDEST: f64 = PI / 2.0;

/// How the node of a lamp stands, for what the .cfg says is *place*.
pub fn stands(place: &Matrix) -> Matrix {
    times(place, &TURNED)
}

/// What the file has of that *lamp*, and when it shines if that changes: as strong as it ever is by night. *scale*: of
/// all that it stands on. Ok(None): it does not shine at night. Err: glTF has no such lamp.
pub fn lamp(
    lamp: &Lamp,
    scale: f64,
    rules: &Rules,
    game: &Game,
) -> Result<Option<(Json, Option<Comes>)>, &'static str> {
    if !lamp.lights_surfaces {
        return Ok(None);
    }
    if !Rules::knows(lamp) {
        return Err("a lamp that shines with an area");
    }
    let night = Hour::plain(true);
    let shines = |shown: &Shown| {
        let now = Now {
            seconds: 0.0,
            place: [0.0; 3],
            aim: [0.0, -1.0, 0.0],
            color: shown.color,
            scale: shown.scale * scale,
        };
        rules.shining(lamp, &now)
    };
    let much =
        |own: &Shown| shines(own).map_or(0.0, |own| own.color.into_iter().fold(0.0, f64::max));
    let comes = comes::of(&lamp.gates, &night, much);
    let shown = match &comes {
        Some(own) => own.most,
        None => gate::through(&lamp.gates, &mut Vec::new(), 0.0, 0.0, |own| night.shows(own)),
    };
    Ok(shines(&shown).map(|own| (written(lamp, &own, game.which), comes)))
}

fn candela(own: &Shining, which: Which) -> f64 {
    match which {
        Which::Anno117 => PI,
        Which::Anno1800 => {
            // Where distance^2 * (1 - distance / reach)^falloff is largest.
            let at = 2.0 / (2.0 + own.falloff);
            PI * PI * (at * own.reach).powi(2) * (1.0 - at).powf(own.falloff)
        }
    }
}

fn written(lamp: &Lamp, own: &Shining, which: Which) -> Json {
    let most = own.color.into_iter().fold(0.0, f64::max);
    let kind = if own.cone == [0.0; 2] { "point" } else { "spot" };
    let mut found = vec![
        ("name".to_owned(), Json::Text(lamp.name.clone())),
        ("type".to_owned(), kind.into()),
        ("color".to_owned(), own.color.into_iter().map(|own| own.max(0.0) / most).collect()),
        ("intensity".to_owned(), (most * candela(own, which)).into()),
        ("range".to_owned(), own.reach.into()),
    ];
    if kind == "spot" {
        let outer = lamp.cone[1].clamp(f64::from(f32::EPSILON), WIDEST);
        // The inner one has to be the smaller.
        let inner = lamp.cone[0].clamp(0.0, outer * (1.0 - f64::from(f32::EPSILON)));
        let cone = [("innerConeAngle", inner.into()), ("outerConeAngle", outer.into())];
        found.push(("spot".to_owned(), object(cone)));
    }
    Json::Object(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shining(falloff: f64) -> Shining {
        let (place, back, cone) = ([0.0; 3], [0.0; 3], [0.0; 2]);
        Shining { place, reach: 6.0, color: [2.0, 1.0, 0.0], falloff, back, cone }
    }

    /// The light on a white surface that faces it.
    #[test]
    fn the_lamp_of_1800_is_never_darker_and_touches_once() {
        for falloff in [0.5, 1.0, 2.0] {
            let strength = candela(&shining(falloff), Which::Anno1800);
            let share =
                |far: f64| (strength / PI / far.powi(2)) / (PI * (1.0 - far / 6.0).powf(falloff));
            let least = (1..600).map(|own| share(f64::from(own) / 100.0)).fold(f64::MAX, f64::min);
            assert!((1.0..1.001).contains(&(least + 1e-9)), "{falloff}: {least}");
        }
    }

    #[test]
    fn a_lamp_shines_down_its_own_y() {
        let mut place = [0.0; 16];
        [0, 5, 10, 15].into_iter().for_each(|at| place[at] = 1.0);
        let own = stands(&place);
        // -z of the node is -y of the lamp of the game.
        assert_eq!([-own[8], -own[9], -own[10]], [0.0, -1.0, 0.0]);
    }

    /// Reads the installed games. ANNO_GLB: a folder that gets the files, for a look at them in Blender.
    #[test]
    #[ignore]
    fn houses_have_their_lamps() {
        use anno_files::parts::{Around, whole};
        for (game, name) in [("Anno 1800", "1800"), ("Anno 117 - Pax Romana", "117")] {
            let path = format!("C:/Program Files (x86)/Steam/steamapps/common/{game}");
            let game = Game::open(std::path::Path::new(&path)).unwrap();
            let all = anno_files::catalogue::Catalogue::read(&game).unwrap();
            let mut done = 0;
            for cfg in all.named().filter(|own| own.contains("/buildings/")) {
                let order = crate::Order {
                    name: cfg,
                    starts: None,
                    preferred: Vec::new(),
                    around: Around::default(),
                    parts: None,
                    random: &|| 0,
                    side: Some(64),
                    flats: &[],
                    meshes: &[],
                };
                let wish = anno_files::parts::Wish {
                    play: Default::default(),
                    variant: 0,
                    ground: 0.0,
                    random: order.random,
                };
                let found = whole(cfg, &order.around, &wish, &game);
                let lit = found.lamps.iter().filter(|own| own.lights_surfaces).count();
                if lit < 3 {
                    continue;
                }
                let (file, report) =
                    crate::made(&game, &order, &Default::default(), |_| ()).unwrap();
                let long = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
                let text = String::from_utf8_lossy(&file[20..20 + long]);
                let nodes = text.matches("\"name\":\"lamp ").count()
                    + text.matches("\"name\": \"lamp ").count();
                println!(
                    "{cfg}: {} lamps, {lit} light surfaces, {nodes} in the file",
                    found.lamps.len()
                );
                let left = report.left_out.iter().filter(|own| own.contains("lamp"));
                left.for_each(|own| println!("  {own}"));
                assert!((1..=lit).contains(&nodes));
                if let Ok(to) = std::env::var("ANNO_GLB") {
                    std::fs::write(format!("{to}/{name}-{done}.glb"), &file).unwrap();
                }
                done += 1;
                if done == 5 {
                    break;
                }
            }
            assert_eq!(done, 5);
        }
    }

    /// Reads the installed games: a mesh opened by itself has the materials of the window.
    #[test]
    #[ignore]
    fn a_lone_mesh_has_its_materials_and_no_lamp() {
        for game in ["Anno 1800", "Anno 117 - Pax Romana"] {
            let path = format!("C:/Program Files (x86)/Steam/steamapps/common/{game}");
            let game = Game::open(std::path::Path::new(&path)).unwrap();
            let is_wall = |own: &&str| own.contains("/buildings/") && own.ends_with("_lod0.rdm");
            let mut names: Vec<_> = game.names().filter(is_wall).collect();
            names.sort_unstable();
            for name in names.iter().step_by(names.len() / 5).take(5) {
                let order = crate::Order {
                    name,
                    starts: None,
                    preferred: Vec::new(),
                    around: Default::default(),
                    parts: None,
                    random: &|| 0,
                    side: Some(64),
                    flats: &[],
                    meshes: &[],
                };
                let (_, report) = crate::made(&game, &order, &Default::default(), |_| ()).unwrap();
                println!("{name}: {} materials, {} pictures", report.materials, report.pictures);
                assert!(report.materials > 0);
            }
        }
    }
}
