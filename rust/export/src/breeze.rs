//! The wind, for Blender: what the scripts of "Open in Blender" make its nodes of. The calculation is that of the game's own
//! shaders (`anno_files::nodes::wind`), once in the file; each material says which one moves it, with its numbers.
use std::collections::BTreeSet;

use anno_files::daylight_117;
use anno_files::daylight_1800;
use anno_files::game::{Game, Which};
use anno_files::json::Json;
use anno_files::material::Material;
use anno_files::nodes::waves;
use anno_files::nodes::wind::{self, Moves, PICTURES};
use anno_files::regions::Regions;
use anno_files::wind::WindRules;
use anno_files::wind_pictures;

use crate::glb::{Glb, object};
use crate::pictures::{Pictures, Wanted};

/// The strength of the wind is written for ten minutes, four times a second. Ours, no values of a game: what is longer
/// repeats them.
const EVERY: f64 = 0.25;
const MANY: usize = 2400;

fn plain(file: &str) -> Wanted {
    Wanted::Plain { file: file.into() }
}

/// What a material says of the wind that moves it, and of the small waves on it. None: nothing does, and it has none.
pub fn of_material(own: &Material, pictures: &mut Pictures, glb: &mut Glb) -> Option<Json> {
    let rippling = || {
        let (own, picture) = wind::of_ripples(own.layers.ripples.as_ref()?)?;
        let Json::Object(mut own) = own else { return None };
        own.push(("texture".into(), pictures.of(&plain(picture), glb)?.into()));
        Some(Json::Object(own))
    };
    let moving = own.sway.as_ref().map(wind::of_material).or_else(rippling);
    let waving = waves::of(own).and_then(|(mut own, picture)| {
        own.push(("texture".into(), pictures.of(&plain(picture), glb)?.into()));
        Some(Json::Object(own))
    });
    let Some(waving) = waving else { return moving };
    let mut both = match moving {
        Some(Json::Object(own)) => own,
        _ => Vec::new(),
    };
    both.push(("waves".into(), waving));
    Some(Json::Object(both))
}

/// The light document of the region that *name* belongs to by its path.
pub fn light(game: &Game, name: &str) -> Result<String, String> {
    let regions = Regions::open(game)?.0;
    let (region, _) = regions.choose(&[], name).ok_or("NOT FOUND: a region of the game")?;
    Ok(regions.ambient(game, region).ok_or("NOT FOUND: the light of its region")?)
}

/// What the file says of the wind itself. None: it moves nothing here. Err: what was NOT FOUND, and nothing moves.
pub fn told(
    game: &Game,
    name: &str,
    (materials, has_smoke): (&[&Material], bool),
    pictures: &mut Pictures,
    glb: &mut Glb,
) -> Result<Option<Json>, String> {
    let used: BTreeSet<&str> =
        materials.iter().flat_map(|own| [wind::moves(own), waves::draws(own)]).flatten().collect();
    if used.is_empty() && !has_smoke {
        return Ok(None);
    }
    let light = light(game, name)?;
    let several = |own: Vec<String>| own.join("; ");
    let day = match game.which {
        Which::Anno1800 => daylight_1800::read(game, &light, None),
        Which::Anno117 => daylight_117::read(game, &light, None),
    };
    let ambient = day.map_err(several)?.wind_strength.ok_or("NOT FOUND: WindStrength")?;
    let rules = WindRules::read(game).ok_or("NOT FOUND: the numbers of the wind")?;
    let course = rules.course(ambient, EVERY, MANY);
    let mut all = wind::read(game).map_err(|own| own.to_string())?;
    all.extend(waves::read(game).map_err(|own| own.to_string())?);
    let all: Vec<Moves> = all.into_iter().filter(|own| used.contains(own.name)).collect();
    let (noise, gust) = wind_pictures::names(game)?;
    let mut own = Vec::new();
    for (name, file) in PICTURES.into_iter().zip([Some(noise), gust]) {
        let Some(file) = file.filter(|_| all.iter().any(|own| own.asks(name))) else { continue };
        let number = pictures.of(&plain(&file), glb).ok_or(format!("NOT FOUND: {file}"))?;
        own.push((name.to_owned(), number.into()));
    }
    Ok(Some(object([
        ("programs", wind::told(&all)),
        ("textures", Json::Object(own)),
        ("light", light.as_str().into()),
        // The strongest that carries smoke.
        ("limit", rules.limit.into()),
        ("every", course.every.into()),
        ("strength", Json::from_iter(course.strength)),
        ("blown", Json::from_iter(course.blown)),
    ])))
}
