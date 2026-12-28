//! What the scripts of Blender have to know of a material and glTF has no word for: how it uses
//! its alpha, the layers of a ground and how a decal fades at its edge. The colours that somebody
//! wears are in the picture (`Wanted::Owned`). The names are those under which app/blender_preview_utils.py looks for them; the twin
//! of splat_textures and alpha_fade_textures of app/glb_materials.py.
use anno_files::json::Json;
use anno_files::material::{Alpha, Material};

use crate::glb::{Glb, object};
use crate::pictures::{Pictures, Wanted};

/// How it uses its alpha. Without it Blender would draw leaves and water as whole sheets.
fn alpha(mode: Alpha, is_seen_through: bool) -> [(&'static str, Json); 2] {
    let (name, limit) = match mode {
        Alpha::Mask(limit) => ("MASK", limit.into()),
        Alpha::Blend => ("BLEND", Json::Nothing),
        _ if is_seen_through => ("BLEND", Json::Nothing),
        Alpha::Opaque | Alpha::Cut => ("OPAQUE", Json::Nothing),
    };
    [("alphaMode", name.into()), ("alphaCutoff", limit)]
}

pub fn of_material(
    own: &Material,
    (mode, is_seen_through): (Alpha, bool),
    pictures: &mut Pictures,
    glb: &mut Glb,
) -> Vec<(String, Json)> {
    let named = |(name, own): (&str, Json)| (name.to_owned(), own);
    let mut found: Vec<(String, Json)> = alpha(mode, is_seen_through).map(named).into();
    let mut picture = |file: &str, pictures: &mut Pictures| {
        pictures.of(&Wanted::Plain { file: file.into() }, glb).map(Json::from)
    };
    if let Some(fade) = &own.layers.fade
        && let Some(texture) = picture(&fade.alpha, pictures)
    {
        let mut fades = vec![("alphaTexture".to_owned(), texture)];
        let height = own.layers.height.as_ref();
        if let Some(([low, high], height)) = fade.heights.zip(height) {
            fades.extend(picture(height, pictures).map(|own| ("heightTexture".into(), own)));
            fades.extend([("low".into(), low.into()), ("high".into(), high.into())]);
        }
        found.push(("alphaFade".into(), Json::Object(fades)));
    }
    if let Some(splat) = &own.layers.splat
        && let Some(map) = picture(&splat.map, pictures)
    {
        let layers = splat.layers.iter().enumerate().filter_map(|(channel, layer)| {
            let layer = layer.as_ref()?;
            let texture = picture(&layer.diffuse, pictures)?;
            Some(object([
                ("channel", channel.into()),
                ("texture", texture),
                ("tiling", layer.tiling.into()),
            ]))
        });
        let layers: Vec<Json> = layers.collect();
        if !layers.is_empty() {
            let ground = object([
                ("mapTexture", map),
                ("layers", Json::List(layers)),
                ("worldTiling", splat.is_tiled_in_world.into()),
                ("mixAlbedo", splat.mixes_albedo.into()),
            ]);
            found.push(("splat".into(), ground));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blender_hears_how_alpha_is_used() {
        let of = |mode, is_seen_through| alpha(mode, is_seen_through).map(|own| own.1.to_string());
        assert_eq!(of(Alpha::Mask(0.25), false), ["\"MASK\"", "0.25"]);
        assert_eq!(of(Alpha::Blend, false), ["\"BLEND\"", "null"]);
        assert_eq!(of(Alpha::Opaque, true)[0], "\"BLEND\"");
        assert_eq!(of(Alpha::Opaque, false)[0], "\"OPAQUE\"");
    }
}
