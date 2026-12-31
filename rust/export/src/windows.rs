//! The light of windows by night, for Blender: what the scripts of "Open in Blender" make its nodes of. The calculation is
//! that of the game's own shaders (`anno_files::nodes::night`), once in the file; each material names its picture.
use anno_files::daylight_117;
use anno_files::daylight_1800;
use anno_files::game::{Game, Which};
use anno_files::json::Json;
use anno_files::material::Material;
use anno_files::model_number;
use anno_files::nodes::night::{self, Night};
use anno_files::surface_rules::SurfaceRules;

use crate::breeze;
use crate::glb::{Glb, object};
use crate::pictures::{Pictures, Wanted};

const MIDNIGHT: f64 = 0.0;

/// What a material says of its windows. None: it has none that shine.
///
/// *color*: what the game multiplies its picture by.
pub fn of_material(
    own: &Material,
    color: &[f64; 3],
    pictures: &mut Pictures,
    glb: &mut Glb,
) -> Option<Json> {
    let (picture, tint) = night::of(own)?;
    let picture = pictures.of(&Wanted::Plain { file: picture.into() }, glb)?;
    let mut said = vec![
        ("texture".to_owned(), picture.into()),
        ("numbers".to_owned(), object([("cEmissiveColor", Json::from_iter(tint))])),
    ];
    said.push(("color".to_owned(), Json::from_iter(*color)));
    let wanted = |file: &String| Wanted::Color {
        diffuse: file.clone(),
        has_alpha: false,
        over: [1.0_f64.to_bits(); 3],
    };
    let diffuse = own.diffuse.as_ref().and_then(|own| pictures.of(&wanted(own), glb));
    said.extend(diffuse.map(|own| ("diffuse".to_owned(), own.into())));
    Some(Json::Object(said))
}

/// What the file says of the night. None: it has no such windows. Err: what was NOT FOUND, and none shines.
pub fn told(game: &Game, name: &str, materials: &[&Material]) -> Result<Option<Json>, String> {
    if !materials.iter().any(|own| night::of(own).is_some()) {
        return Ok(None);
    }
    let steps = Night::read(game).map_err(|own| own.to_string())?;
    let light = breeze::light(game, name)?;
    let several = |own: Vec<String>| own.join("; ");
    let own = match game.which {
        Which::Anno1800 => daylight_1800::read(game, &light, Some(MIDNIGHT)),
        Which::Anno117 => daylight_117::read(game, &light, Some(MIDNIGHT)),
    };
    let own = own.map_err(several)?;
    let colors = SurfaceRules::read(game).windows.ok_or("NOT FOUND: the colour of windows")?;
    let count = model_number::count(game)?;
    // How many of the numbers that a model can get light each of the three.
    let mut many = [0_usize; 3];
    (0..count).for_each(|own| many[usize::from(model_number::windows(own, count))] += 1);
    let numbers = object([
        ("cGlowBrightness", own.glow.into()),
        ("cNightGlowBrightness", own.night_glow.into()),
    ]);
    Ok(Some(object([
        ("program", steps.told()),
        ("light", light.as_str().into()),
        ("numbers", numbers),
        // deferred_shading.fx of Anno 117 takes the colour as it is lit, Anno 1800 the bare picture.
        ("isAlbedo", (game.which == Which::Anno117).into()),
        ("colors", Json::from_iter(colors.into_iter().flatten().map(Json::from_iter::<[f64; 3]>))),
        ("many", Json::from_iter(many)),
    ])))
}
