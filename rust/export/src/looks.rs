//! The materials of the games as glTF has them: CLOSE. What it has no word for is only named in `extras`.
use anno_files::json::Json;
use anno_files::layers::Film;
use anno_files::material::{Alpha, Dye, Material, Thin};
use anno_files::nodes::rocks;
use anno_files::surface::Mapping;

use crate::blends;
use crate::breeze;
use crate::depth;
use crate::glb::{Glb, object};
use crate::overlaid;
use crate::pictures::{Logo, Pictures, Wanted};
use crate::windows;

const TURNED_PLACES: &str = "KHR_texture_transform";
const STRONG_GLOW: &str = "KHR_materials_emissive_strength";
const SMALL: f64 = 1e-6;

/// What an effect draws. The names are those of the shipped shaders.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Usual,
    /// Its pictures are none of its surface, and what it covers shows through.
    Water,
    /// It lies on something or is clear: it is mixed with what is behind it.
    Clear,
    Cloth,
}

fn kind(effect: &str, is_always_mixed: bool) -> Kind {
    match effect {
        "model_water.fx" => Kind::Water,
        _ if is_always_mixed => Kind::Clear,
        "cloth.fx" => Kind::Cloth,
        _ => Kind::Usual,
    }
}

/// How glTF says that the places on the pictures are changed. None: it cannot, as they are turned and then stretched.
fn turned(own: &Mapping) -> Option<Json> {
    let [a, b, c, d, u, v] = own.matrix();
    let angle = (-c).atan2(a);
    let (sin, cos) = angle.sin_cos();
    // Its rows are cos x, sin y and -sin x, cos y.
    let (across, down) = (a * cos - c * sin, b * sin + d * cos);
    let is_so = (b - sin * down).abs() < SMALL && (d - cos * down).abs() < SMALL;
    is_so.then(|| {
        object([
            ("offset", Json::from_iter([u, v])),
            ("rotation", angle.into()),
            ("scale", Json::from_iter([across, down])),
        ])
    })
}

/// The first picture of a film. None: it has only one, as large as the texture.
fn first(own: &Film) -> Option<Json> {
    // More than one of them side by side cannot be told: the next ones of the film would be seen.
    let [across, down] = own.tiling.map(|own| own.min(1.0));
    let share = [across / own.columns.max(1.0), down / own.rows.max(1.0)];
    (share != [1.0; 2]).then(|| {
        object([
            ("offset", Json::from_iter([0.0; 2])),
            ("rotation", 0.0.into()),
            ("scale", Json::from_iter(share)),
        ])
    })
}

/// What the game's shaders do and glTF has no word for: the numbers of the game, for whoever builds it.
fn only_said(own: &Material) -> Vec<(String, Json)> {
    let mut found = Vec::new();
    if let Some(sheen) = &own.sheen {
        let color = Json::from_iter(sheen.color);
        found.push((
            "sheen",
            object([
                ("color", color),
                ("share", sheen.share.into()),
                ("power", sheen.power.into()),
            ]),
        ));
    }
    if let Some([red, green, blue, share]) = own.rim {
        let color = Json::from_iter([red, green, blue]);
        found.push(("clothSheen", object([("color", color), ("share", share.into())])));
    }
    for (name, _) in
        ["leavesNormalBelow", "leavesColorBelow"].iter().zip(own.leaves_below).filter(|own| own.1)
    {
        found.push((*name, true.into()));
    }
    if own.has_sun_spot {
        found.push(("sunLitSpot", true.into()));
    }
    if let Some(tiling) = &own.layers.world_tiling {
        let is_diagonal = tiling.is_diagonal.into();
        found.push((
            "worldTiling",
            object([("scale", tiling.scale.into()), ("isDiagonal", is_diagonal)]),
        ));
    }
    found.into_iter().map(|(name, own)| (name.to_owned(), own)).collect()
}

/// Write *own* into the file: its number there. *roll*: any number, for a prop that takes one of several colours.
pub fn add(own: &Material, roll: u32, lies: &str, pictures: &mut Pictures, glb: &mut Glb) -> usize {
    let effect = own.effect.rsplit('/').next().unwrap_or("");
    // A decal among the props is no material of its own kind.
    let kind = kind(effect, own.is_always_mixed && own.origin.prop.is_none());
    let mode = match own.alpha {
        _ if matches!(kind, Kind::Water | Kind::Clear) => Alpha::Blend,
        mode => mode,
    };
    let places = own.surface.mapping.as_ref().and_then(|own| {
        let found = turned(own);
        if found.is_none() {
            pictures.problems.push(
                "a material whose pictures are turned and stretched: glTF cannot say it".into(),
            );
        }
        found
    });
    let places = places.or_else(|| first(&own.layers.cycle.as_ref()?.film));
    if places.is_some() && !glb.further.contains(&TURNED_PLACES) {
        glb.further.push(TURNED_PLACES);
    }
    let shade = own.shade.unwrap_or([1.0; 3]);
    let is_solid = !matches!(kind, Kind::Water | Kind::Clear) && own.diffuse.is_some();
    // The clothes, the skin and the hair of Anno 117. It reads zeros where a palette is not shipped.
    let dyes = match &own.dye {
        Dye::Palette { mask: Some(_), palette, parts } if is_solid => match palette {
            Some(palette) => pictures.of_palette(palette, *parts, roll).unwrap_or_default(),
            None => vec![[0.0; 3]],
        },
        _ => Vec::new(),
    };
    let owned = match &own.dye {
        _ if matches!(kind, Kind::Water | Kind::Clear) => None,
        Dye::Owner { mask } if mask.is_some() || own.logo.is_some() => Some(mask.clone()),
        _ => None,
    };
    let owned = owned.filter(|_| own.diffuse.is_some() && pictures.has_owner());
    let owned = match &own.dye {
        Dye::Palette { mask, .. } if !dyes.is_empty() => Some(mask.clone()),
        _ => owned,
    };
    let gloss = own.surface.gloss_factor.unwrap_or(0.0);
    let plain_rough = pictures.rough(gloss * own.surface.bare_gloss);
    // In place of a diffuse texture that is turned off.
    let grey = pictures.plain;
    let mut picture = |wanted: Wanted, glb: &mut Glb| {
        let mut found = vec![("index".to_owned(), Json::from(pictures.of(&wanted, glb)?))];
        if matches!(wanted, Wanted::Shade { .. }) {
            found.push(("texCoord".into(), 1_usize.into()));
        } else if let Some(places) = &places {
            found.push(("extensions".into(), object([(TURNED_PLACES, places.clone())])));
        }
        Some(Json::Object(found))
    };

    let color = own.colors.get(roll as usize % own.colors.len().max(1)).unwrap_or(&own.color);
    let share = if own.is_plain && kind != Kind::Water { grey } else { 1.0 };
    // What is dyed has it in its picture.
    let tint = if owned.is_some() { [1.0; 3] } else { shade };
    let light: [f64; 3] = std::array::from_fn(|at| (color[at] * share * tint[at]).max(0.0));
    let [red, green, blue] = light.map(|own| own.min(1.0));
    // glTF has nothing brighter than 1: the picture gets the rest. The extras keep the colour.
    let over = light.map(|own| if is_solid { own.max(1.0).to_bits() } else { 1.0_f64.to_bits() });
    let less = match own.thin {
        Thin::Whole => 0.0,
        Thin::Mixed(less) | Thin::Holes(less) => less,
    };
    // glTF cannot bend the light on what lies below: a decal that only does that is not seen.
    let less = if own.leaves_below[1] { 1.0 } else { less };
    let opacity = (own.opacity * (1.0 - less)).clamp(0.0, 1.0);
    let has_alpha = mode != Alpha::Opaque;
    let mode = if less > 0.0 { Alpha::Blend } else { mode };
    let mut surface =
        vec![("baseColorFactor".to_owned(), Json::from_iter([red, green, blue, opacity]))];
    // Props have no names for their materials.
    let picture_name = own.diffuse.as_deref().and_then(|own| own.rsplit('/').next());
    let picture_name = picture_name.map(|own| own.rsplit_once('.').map_or(own, |own| own.0));
    let name = if own.name.is_empty() { picture_name.unwrap_or("") } else { &own.name };
    let mut found = vec![("name".to_owned(), name.into())];

    let diffuse = own.diffuse.clone().filter(|_| kind != Kind::Water);
    if let Some(diffuse) = diffuse.clone() {
        let logo = own.logo.as_ref().map(|own| Logo {
            picture: own.picture.clone(),
            is_inverted: own.is_inverted,
            places: lies.into(),
        });
        let wanted = match owned {
            Some(mask) => {
                let shade = shade.map(f64::to_bits);
                let dyes = dyes.iter().map(|own| own.map(f64::to_bits)).collect();
                Wanted::Owned { diffuse, has_alpha, mask, logo, shade, dyes, over }
            }
            None => Wanted::Color { diffuse, has_alpha, over },
        };
        surface.extend(picture(wanted, glb).map(|own| ("baseColorTexture".into(), own)));
    }
    if let Some(normal) = own.normal.clone() {
        let own = picture(Wanted::Normal { normal }, glb);
        found.extend(own.map(|own| ("normalTexture".into(), own)));
    }
    let is_red = own.normal.is_none() && own.gloss.is_some();
    if own.normal.is_some() || own.metallic.is_some() || is_red {
        let gloss = [gloss, own.surface.bare_gloss].map(f64::to_bits);
        let normal = own.normal.clone().or_else(|| own.gloss.clone());
        let wanted = Wanted::Rough { normal, metal: own.metallic.clone(), gloss, is_red };
        if let Some(own) = picture(wanted, glb) {
            found.push(("occlusionTexture".into(), own.clone()));
            surface.push(("metallicRoughnessTexture".into(), own));
        } else {
            surface.push(("metallicFactor".into(), 0.0.into()));
        }
    } else {
        let metal = own.surface.plain_metal.unwrap_or(0.0).clamp(0.0, 1.0);
        surface.push(("metallicFactor".into(), metal.into()));
        surface.push(("roughnessFactor".into(), plain_rough.into()));
    }
    // Both shades cannot be told: that of the metal map goes first.
    if let Some(shade) = own.occlusion.clone().filter(|_| own.metallic.is_none()) {
        found.retain(|own| own.0 != "occlusionTexture");
        let own = picture(Wanted::Shade { shade }, glb);
        found.extend(own.map(|own| ("occlusionTexture".into(), own)));
    }
    // It glows only where the normal map says so.
    let glow = own.surface.emissive.filter(|_| !own.surface.dimmed);
    let glow = glow.filter(|glow| glow.iter().any(|&part| part > 0.0));
    if let Some((glow, normal)) = glow.zip(own.normal.clone())
        && let Some(texture) = picture(Wanted::Glow { normal, diffuse }, glb)
    {
        let most = glow.into_iter().fold(1.0, f64::max);
        found.push(("emissiveTexture".into(), texture));
        found.push((
            "emissiveFactor".into(),
            Json::from_iter(glow.map(|part| (part / most).max(0.0))),
        ));
        if most > 1.0 {
            let strength = object([("emissiveStrength", most.into())]);
            found.push(("extensions".into(), object([(STRONG_GLOW, strength)])));
            if !glb.further.contains(&STRONG_GLOW) {
                glb.further.push(STRONG_GLOW);
            }
        }
    }
    // One glow in its own colour (model_lowpoly.fx of both games).
    if let Some(glow) = own.surface.plain_glow.filter(|&own| own > 0.0) {
        let color = [red, green, blue].map(|part| part * glow.min(1.0));
        found.push(("emissiveFactor".into(), Json::from_iter(color)));
        if glow > 1.0 {
            found.push((
                "extensions".into(),
                object([(STRONG_GLOW, object([("emissiveStrength", glow.into())]))]),
            ));
            if !glb.further.contains(&STRONG_GLOW) {
                glb.further.push(STRONG_GLOW);
            }
        }
    }
    found.push(("pbrMetallicRoughness".into(), Json::Object(surface)));
    match mode {
        Alpha::Mask(limit) => {
            found.push(("alphaMode".into(), "MASK".into()));
            found.push(("alphaCutoff".into(), limit.into()));
        }
        Alpha::Blend => found.push(("alphaMode".into(), "BLEND".into())),
        Alpha::Opaque if opacity < 1.0 => found.push(("alphaMode".into(), "BLEND".into())),
        Alpha::Opaque | Alpha::Cut => {}
    }
    found.push(("doubleSided".into(), own.is_double_sided.into()));

    let mask = match &own.dye {
        Dye::Owner { mask } | Dye::Palette { mask, .. } => mask.as_deref(),
        Dye::None => None,
    };
    let logo = own.logo.as_ref().map(|own| own.picture.as_str());
    let mut game = vec![("effect".to_owned(), Json::Text(own.effect.clone()))];
    let named = [("diffuse", &own.diffuse), ("normal", &own.normal), ("metal", &own.metallic)];
    let named = named.map(|(name, own)| (name, own.as_deref()));
    let shade = own.occlusion.as_deref();
    let further = [
        ("nightGlow", own.night_glow.as_deref()),
        ("ownerColorMask", mask),
        ("ownerLogo", logo),
        ("shade", shade),
        ("gloss", own.gloss.as_deref()),
    ];
    for (name, file) in named.into_iter().chain(further) {
        game.extend(file.map(|file| (name.to_owned(), file.into())));
    }
    game.push(("color".into(), Json::from_iter(*color)));
    game.extend(only_said(own));
    let mut extras = vec![("anno".to_owned(), Json::Object(game))];
    let stone = own.stone.as_ref().and_then(|own| {
        rocks::of_material(own, |file| pictures.of(&Wanted::Plain { file: file.into() }, glb))
    });
    // The names under which the scripts of Blender look for it.
    let mut told = blends::of_material(own, (mode, opacity < 1.0), pictures, glb);
    told.extend(stone.map(|own| ("terrainStone".to_owned(), own)));
    told.extend(breeze::of_material(own, pictures, glb).map(|own| ("wind".to_owned(), own)));
    told.extend(
        windows::of_material(own, color, pictures, glb).map(|own| ("night".to_owned(), own)),
    );
    told.extend(depth::of_material(own, pictures, glb).map(|own| ("relief".to_owned(), own)));
    let over = overlaid::of_material(own, pictures, glb);
    told.extend(over.into_iter().map(|(name, own)| (name.to_owned(), own)));
    told.push(("isGreenUp".to_owned(), true.into()));
    extras.push(("annoRda".to_owned(), Json::Object(told)));
    found.push(("extras".into(), Json::Object(extras)));
    glb.materials.push(Json::Object(found));
    glb.materials.len() - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_shows_its_first_picture() {
        let mut own =
            Film { columns: 4.0, rows: 2.0, frames: 8.0, frame_duration: 1.0, tiling: [1.0; 2] };
        let found = first(&own).unwrap();
        assert_eq!(found.get("scale"), Some(&Json::from_iter([0.25, 0.5])));
        own.tiling = [5.0, 0.5];
        let found = first(&own).unwrap();
        assert_eq!(found.get("scale"), Some(&Json::from_iter([0.25, 0.25])));
        (own.columns, own.rows, own.tiling) = (1.0, 1.0, [1.0; 2]);
        assert_eq!(first(&own), None);
    }

    #[test]
    fn turned_places_are_those_of_the_games() {
        let mut own = Mapping {
            tiling: [2.0, 3.0],
            is_flipped: [false, true],
            offset: [0.25, 0.5],
            rotation: 0.0,
            is_around_centre: true,
        };
        for (tiling, rotation) in [([2.0, 3.0], 0.0), ([2.0, 2.0], 30.0), ([2.0, 3.0], 90.0)] {
            (own.tiling, own.rotation) = (tiling, rotation);
            let found = turned(&own).unwrap();
            let pair = |name: &str| match found.get(name) {
                Some(Json::List(own)) => [own[0].number().unwrap(), own[1].number().unwrap()],
                _ => panic!("{name}"),
            };
            let (shift, scale) = (pair("offset"), pair("scale"));
            let (sin, cos) = found.get("rotation").and_then(Json::number).unwrap().sin_cos();
            let [a, b, c, d, u, v] = own.matrix();
            for [x, y] in [[0.0, 0.0], [1.0, 0.0], [0.3, 0.7]] {
                let (across, down) = (x * scale[0], y * scale[1]);
                let one =
                    [cos * across + sin * down + shift[0], -sin * across + cos * down + shift[1]];
                let other = [a * x + b * y + u, c * x + d * y + v];
                assert!(
                    one.iter().zip(other).all(|(one, other)| (one - other).abs() < 1e-9),
                    "{one:?} {other:?}"
                );
            }
        }
        (own.tiling, own.rotation) = ([2.0, 3.0], 30.0);
        assert_eq!(turned(&own), None);
    }
}
