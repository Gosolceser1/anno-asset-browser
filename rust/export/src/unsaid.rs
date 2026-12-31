//! What of the materials an exported file does not show: a line for each kind, with how many have it.
use anno_files::material::Material;
use anno_files::nodes::relief;

type Has = fn(&Material) -> bool;

/// For the person who exported it.
#[rustfmt::skip]
const KINDS: [(&str, Has); 7] = [
    ("a second map of shade", |own| own.metallic.is_some() && own.occlusion.is_some()),
    ("a ground of several layers, a stone or an edge that fades (only the pictures by Blender show them)",
        |own| own.layers.splat.is_some() || own.layers.fade.is_some() || own.stone.is_some()),
    ("water: it is a still surface of one colour", |own| own.layers.water.is_some()),
    ("cloth that hangs and blows by itself", |own| own.effect.ends_with("cloth.fx")),
    ("pieces that fly by a picture of their ways", |own| own.layers.pieces.is_some()),
    ("depth by a map of heights that throws a shadow into itself: Blender shows it without the shadow",
        |own| relief::of(own).is_some() && own.layers.relief.is_some_and(|own| own.has_own_shadow)),
    ("depth by a map of heights on a decal",
        |own| own.layers.relief.is_some() && relief::of(own).is_none()),
];

/// Each material counts once, however many colours of it are in the file.
pub fn told<'a>(all: impl Iterator<Item = &'a Material>) -> Vec<String> {
    let mut each: Vec<&Material> = Vec::new();
    for own in all {
        if !each.contains(&own) {
            each.push(own);
        }
    }
    let line = |(what, has): &(&str, Has)| {
        let many = each.iter().filter(|own| has(own)).count();
        let word = if many == 1 { "material" } else { "materials" };
        (many > 0).then(|| format!("{many} {word} with {what}"))
    };
    KINDS.iter().filter_map(line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_is_counted_once() {
        let effect = "data/shaders/cloth.fx".into();
        let hangs = Material { effect, ..Material::default() };
        let other = Material { name: "b".into(), ..hangs.clone() };
        assert!(told([Material::default()].iter()).is_empty());
        let one = told([hangs.clone(), hangs.clone(), Material::default()].iter());
        assert_eq!(one, ["1 material with cloth that hangs and blows by itself"]);
        assert_eq!(
            told([hangs, other].iter()),
            ["2 materials with cloth that hangs and blows by itself"]
        );
    }
}
