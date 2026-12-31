//! Depth by a map of heights, for Blender: what the scripts of "Open in Blender" make its nodes of. The calculation is that
//! of the game's own shaders (`anno_files::nodes::relief`), once in the file; each material says how deep it is.
use anno_files::game::Game;
use anno_files::json::Json;
use anno_files::material::Material;
use anno_files::nodes::relief::{self, Relief};

use crate::glb::{Glb, object};
use crate::pictures::{Pictures, Wanted};

/// What a material says of its depth. None: it has none.
pub fn of_material(own: &Material, pictures: &mut Pictures, glb: &mut Glb) -> Option<Json> {
    let (scale, file) = relief::of(own)?;
    let picture = pictures.of(&Wanted::Plain { file: file.into() }, glb)?;
    let numbers = object([("cParallaxScale", scale.into())]);
    Some(object([("texture", picture.into()), ("numbers", numbers)]))
}

/// What the file says of it. None: nothing has such a depth. Err: what was NOT FOUND, and all is flat.
pub fn told(game: &Game, materials: &[&Material]) -> Result<Option<Json>, String> {
    if !materials.iter().any(|own| relief::of(own).is_some()) {
        return Ok(None);
    }
    Ok(Some(Relief::read(game).map_err(|own| own.to_string())?.told()))
}
