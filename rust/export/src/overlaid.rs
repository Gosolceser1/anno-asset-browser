//! Second pictures, pictures that slide and the rooms behind windows, for Blender: what the scripts of "Open in Blender"
//! make their nodes of. The calculations are those of the shaders of Anno 117 (`anno_files::nodes::second`, `rooms`).
use anno_files::game::Game;
use anno_files::json::Json;
use anno_files::material::Material;
use anno_files::nodes::{changes, rooms, second};
use anno_files::shaders::Shaders;

use crate::glb::{Glb, object};
use crate::pictures::{Pictures, Wanted};

/// What a material says of them, by the names under which the scripts look for it.
pub fn of_material(
    own: &Material,
    pictures: &mut Pictures,
    glb: &mut Glb,
) -> Vec<(&'static str, Json)> {
    let mut said = Vec::new();
    let mut plain = |file: &str, pictures: &mut Pictures| {
        pictures.of(&Wanted::Plain { file: file.into() }, glb).map(Json::from)
    };
    if let Some(over) = &own.layers.second
        && let Some(diffuse) = over.diffuse.as_ref().and_then(|own| plain(own, pictures))
    {
        let mut second = vec![
            ("diffuse".to_owned(), diffuse),
            ("gloss".to_owned(), own.surface.gloss_factor.unwrap_or(0.0).into()),
            ("numbers".to_owned(), object([("cMaterialBlendModifier", over.modifier.into())])),
        ];
        for (name, file) in [("normal", &over.normal), ("height", &own.layers.height)] {
            let picture = file.as_ref().and_then(|own| plain(own, pictures));
            second.extend(picture.map(|own| (name.to_owned(), own)));
        }
        said.push(("second", Json::Object(second)));
    }
    if let Some((room, window)) = rooms::of(own)
        && let Some(texture) = plain(window, pictures)
    {
        // How much smaller the picture is than that of the game, whose blurred copies are counted.
        let less = pictures.less(window);
        said.push((
            "room",
            object([
                ("texture", texture),
                ("smallerBy", (less as usize).into()),
                ("numbers", rooms::numbers(&room)),
            ]),
        ));
    }
    if let Some(cycle) = &own.layers.cycle
        && let Some(texture) = own.diffuse.as_ref().and_then(|own| plain(own, pictures))
    {
        let glow = cycle.glow.as_ref().map(|own| &own.0);
        let further = [("colors", cycle.colors.as_ref()), ("glow", glow)];
        let mut film = vec![
            ("texture".to_owned(), texture),
            ("way".to_owned(), changes::name(cycle).as_str().into()),
            ("speed".to_owned(), Json::from_iter(cycle.scroll)),
            ("numbers".to_owned(), changes::numbers(cycle)),
        ];
        for (name, file) in further {
            let picture = file.and_then(|own| plain(own, pictures));
            film.extend(picture.map(|own| (name.to_owned(), own)));
        }
        said.push(("changes", Json::Object(film)));
    }
    if let Some(speed) = own.layers.scroll {
        said.push(("slides", object([("speed", Json::from_iter([speed, 0.0]))])));
    }
    said
}

/// What the file says of second pictures. None: nothing has one. Err: what was NOT FOUND, and none is seen.
pub fn told(game: &Game, materials: &[&Material]) -> Result<Option<Json>, String> {
    if !materials.iter().any(|own| own.layers.second.is_some()) {
        return Ok(None);
    }
    Ok(Some(second::told(&second::read(game).map_err(|own| own.to_string())?)))
}

/// What it says of pictures that change, by the way in which they do.
pub fn changes(game: &Game, materials: &[&Material]) -> Result<Option<Json>, String> {
    let all: Vec<_> = materials.iter().filter_map(|own| own.layers.cycle.as_deref()).collect();
    if all.is_empty() {
        return Ok(None);
    }
    Ok(Some(changes::read(game, &all).map_err(|own| own.to_string())?))
}

/// What it says of the rooms, with the wall that all of them share.
pub fn rooms(
    game: &Game,
    materials: &[&Material],
    pictures: &mut Pictures,
    glb: &mut Glb,
) -> Result<Option<Json>, String> {
    if !materials.iter().any(|own| rooms::of(own).is_some()) {
        return Ok(None);
    }
    let steps = rooms::read(game).map_err(|own| own.to_string())?;
    let wall = Shaders::read(game).rooms.ok_or("NOT FOUND: their wall")?.wall;
    let wall = game.pick(&wall).unwrap_or(wall);
    let wall = pictures.of(&Wanted::Plain { file: wall.clone() }, glb).ok_or(wall)?;
    let program = Json::Object(steps.json().into());
    Ok(Some(object([("wall", wall.into()), ("program", program)])))
}
