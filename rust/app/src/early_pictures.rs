//! The pictures of a model, read while its parts are put together: which files that takes is known
//! as soon as the parts are found. Opening does the two beside each other, which it did one after
//! the other.
use std::collections::{HashMap, HashSet};

use anno_files::coarser;
use anno_files::fewer_sizes_117::FewerSizes;
use anno_files::game::Game;
use anno_files::material::{Dye, Material};

/// The bytes of each file by its name.
pub type Files = HashMap<String, Vec<u8>>;

/// The masks of the colours, and the other pictures that *looks* name themselves, in lower case.
pub fn named<'a>(looks: impl Iterator<Item = &'a Material>) -> [HashSet<String>; 2] {
    let (mut masks, mut names) = (HashSet::new(), HashSet::new());
    for own in looks {
        if let Dye::Owner { mask } | Dye::Palette { mask, .. } = &own.dye {
            masks.extend(mask.as_ref().map(|name| name.to_lowercase()));
        }
        let plain =
            [&own.diffuse, &own.normal, &own.metallic, &own.gloss, &own.night_glow, &own.occlusion];
        let rock = own.stone.iter().flat_map(|own| {
            let rock = own.rock.iter().flat_map(|own| [&own.1, &own.2]);
            rock.chain(own.frost.iter().flat_map(|own| [&own.gloss, &own.ice]))
        });
        let wet = own.layers.water.iter().flat_map(|own| {
            std::iter::once(&own.flow).flatten().chain(own.detail.iter().flatten().flatten())
        });
        let all = plain.into_iter().flatten().chain(own.layers.pictures()).chain(rock).chain(wet);
        let all = all.chain(own.tint.as_ref().map(|own| &own.map));
        let all = all.chain(own.logo.as_ref().map(|own| &own.picture));
        names.extend(all.map(|name| name.to_lowercase()));
    }
    [masks, names]
}

/// The files of a model on their way to the card. Each goes when the last look that names it was
/// made, so that few of them are in the memory twice: those of the Hippodrome are 1.3 GB.
pub struct Leaving {
    files: Files,
    /// How many looks still want each; a file that is not here belongs to no look.
    wanted: HashMap<String, usize>,
}

impl Leaving {
    /// These *files*, of which each of the *looks* will be made once.
    pub fn new(files: Files, looks: &[Material]) -> Self {
        let mut wanted: HashMap<String, usize> = HashMap::new();
        for name in looks.iter().flat_map(of_one) {
            *wanted.entry(name).or_default() += 1;
        }
        Self { files, wanted }
    }

    pub fn get(&self, name: &str) -> Option<&Vec<u8>> {
        self.files.get(name)
    }

    /// That *look* is on the card.
    pub fn made(&mut self, look: &Material) {
        for name in of_one(look) {
            let Some(count) = self.wanted.get_mut(&name) else { continue };
            *count -= 1;
            if *count == 0 {
                self.files.remove(&name);
            }
        }
    }
}

/// All pictures that one *look* names, each once.
fn of_one(look: &Material) -> HashSet<String> {
    let [mut masks, names] = named(std::iter::once(look));
    masks.extend(names);
    masks
}

/// The files that the level of Texture opens for these *names*, each with the names that ask for
/// it.
pub fn files<'a>(
    names: impl Iterator<Item = &'a String>,
    game: &Game,
) -> HashMap<String, Vec<String>> {
    let first = coarser::first(game);
    let mut files: HashMap<String, Vec<String>> = HashMap::new();
    for name in names {
        let file = coarser::file(name, first, |own| game.has(own));
        files.entry(file).or_default().push(name.clone());
    }
    files
}

/// These *files* of a texture, without the sizes that the level of Texture leaves out in Anno 117.
pub fn cut(game: &Game, files: Files) -> Files {
    let told = |why| crate::journal::tells(&format!("NOT FOUND, the pictures stay whole: {why}"));
    let Some(rule) = FewerSizes::read(game).map_err(told).ok().flatten() else { return files };
    let all = files.into_iter();
    all.map(|(name, bytes)| (name.clone(), rule.cut(&name, bytes))).collect()
}

/// *does* it, and beside it reads the pictures that the *looks* name. --still early: one after the
/// other.
pub fn beside<T>(
    game: &Game,
    [masks, names]: &[HashSet<String>; 2],
    does: impl FnOnce() -> T,
) -> (T, Files) {
    if crate::stays("early") {
        return (does(), Files::new());
    }
    std::thread::scope(|scope| {
        let read = scope.spawn(|| {
            let files = files(names.union(masks), game);
            let all = game.named(files.keys()).into_iter();
            all.filter_map(|(name, bytes)| Some((name, bytes.ok()?))).collect()
        });
        let done = does();
        // What stopped there is read again afterwards.
        (done, read.join().unwrap_or_default())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_goes_with_the_last_look_that_names_it() {
        let look = |name: &str| Material { diffuse: Some(name.into()), ..Material::default() };
        let looks = [look("a.dds"), look("b.dds"), look("a.dds")];
        let files = ["a.dds", "b.dds", "foam.dds"].map(|own| (own.to_owned(), vec![1]));
        let mut own = Leaving::new(files.into(), &looks);
        let there =
            |own: &Leaving| ["a.dds", "b.dds", "foam.dds"].map(|name| own.get(name).is_some());
        let mut after = Vec::new();
        for look in &looks {
            own.made(look);
            after.push(there(&own));
        }
        assert_eq!(after, [[true; 3], [true, false, true], [false, false, true]]);
    }
}
