//! What of the materials an exported file does not show: a line for each kind, with how many have it.
use anno_files::material::Material;

type Has = fn(&Material) -> bool;

/// For the person who exported it.
#[rustfmt::skip]
const KINDS: [(&str, Has); 10] = [
    ("a picture that changes: the file has its first one", |own| own.layers.cycle.is_some()),
    ("a second picture over the first", |own| own.layers.second.is_some()),
    ("a second map of shade", |own| own.metallic.is_some() && own.occlusion.is_some()),
    ("a ground of several layers, a stone or an edge that fades (only the pictures by Blender show them)",
        |own| own.layers.splat.is_some() || own.layers.fade.is_some() || own.stone.is_some()),
    ("water: it is a still surface of one colour", |own| own.layers.water.is_some()),
    ("rooms behind windows", |own| own.layers.room.is_some()),
    ("cloth that hangs and blows by itself", |own| own.effect.ends_with("cloth.fx")),
    ("a picture that slides", |own| own.layers.scroll.is_some_and(|own| own != 0.0)),
    ("pieces that fly by a picture of their ways", |own| own.layers.pieces.is_some()),
    ("depth by a map of heights", |own| own.layers.relief.is_some()),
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
        let layers = anno_files::layers::Layers { scroll: Some(0.5), ..Default::default() };
        let slides = Material { layers, ..Material::default() };
        let other = Material { name: "b".into(), ..slides.clone() };
        assert!(told([Material::default()].iter()).is_empty());
        let one = told([slides.clone(), slides.clone(), Material::default()].iter());
        assert_eq!(one, ["1 material with a picture that slides"]);
        assert_eq!(told([slides, other].iter()), ["2 materials with a picture that slides"]);
    }
}
