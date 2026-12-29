//! "Only its images": the textures of the object on show as PNG, JPG or BMP files in the folder
//! of the Extract page (export_images in app/anno_asset_browser.py).
use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anno_export::images::{Alpha, Kind, Made, Way, convert_all};
use anno_files::cfg::Node;
use anno_files::extract::{Choice, Order};
use anno_files::game::Game;
use anno_files::material::materials;
use anno_files::rdm;
use anno_files::shaders::Class;

use super::extract::{Inside, Wanted, extracts};
use super::job::{End, Works};
use super::list::thousands;
use super::{State, images, report};
use crate::shelf::Shelf;

/// What the job is called; it begins like that of a model (`EXPORT`).
pub(super) const IMAGES_JOB: &str = "export images";
pub const KINDS: [(&str, Kind); 3] = [("PNG", Kind::Png), ("JPG", Kind::Jpg), ("BMP", Kind::Bmp)];
pub const ALPHAS: [(&str, Alpha); 3] = [
    ("Leave alpha out", Alpha::LeftOut),
    ("Alpha as a file of its own", Alpha::Apart),
    ("Alpha multiplied in", Alpha::MultipliedIn),
];
/// What the Extract page makes of the textures of an extraction.
pub const FORMATS: [(&str, Kind); 4] =
    [("png", Kind::Png), ("tga", Kind::Tga), ("jpg", Kind::Jpg), ("bmp", Kind::Bmp)];
pub const PAGE_ALPHAS: [(&str, Alpha); 3] =
    [("none", Alpha::Kept), ("separate", Alpha::Apart), ("premultiply", Alpha::MultipliedIn)];
const MOST: usize = 8; // of a model that nothing says anything about
const NAMED: usize = 10; // of those that stay a .dds

/// Whose pictures are wanted.
enum Of {
    /// A .cfg or a .rdm.
    Object(String),
    Files(Vec<String>),
    /// All below that folder.
    Folder(String),
}

/// The folder of a file or of a folder.
fn above(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |own| own.0)
}

/// The name of a model without its folder, its ending and the number of its detail.
fn plain(file: &str) -> &str {
    let name = file.rsplit(['/', '\\']).next().unwrap_or(file);
    let stem = name.rsplit_once('.').map_or(name, |own| own.0);
    match stem.rsplit_once("_lod") {
        Some((own, level)) if level.bytes().all(|own| own.is_ascii_digit()) => own,
        _ => stem,
    }
}

/// The colour pictures of the lone model *mesh* (_model_diffuses): what the first .cfg beside it
/// that has the model says, else those that are called like its materials.
fn colors_of(game: &Game, mesh: &str) -> Vec<String> {
    let root = format!("{}/", above(above(mesh)));
    let below = |ending: &'static str| {
        let is_own = |own: &&str| own.starts_with(&root) && own.ends_with(ending);
        game.names().filter(is_own).collect::<Vec<_>>()
    };
    let mut cfgs = below(".cfg");
    cfgs.sort_unstable_by_key(|own| (!own.contains("lod0"), *own));
    for cfg in cfgs {
        let Ok(bytes) = game.bytes(cfg) else { continue };
        let root = Node::read(&String::from_utf8_lossy(&bytes));
        let (mut entries, mut left) = (Vec::new(), vec![&root]);
        while let Some(node) = left.pop() {
            left.extend(node.children.iter().rev());
            if plain(&node.value("filename").to_lowercase()) == plain(mesh) {
                entries.push(node);
            }
        }
        let own = entries.into_iter();
        let own = own.flat_map(|own| materials(&root, own, Class::Model, cfg, mesh, game));
        let found: BTreeSet<String> = own.filter_map(|own| own.diffuse).collect();
        if !found.is_empty() {
            return found.into_iter().collect();
        }
    }
    let mut pictures = below(".dds");
    pictures.retain(|own| own.contains("diff") || own.contains("albedo"));
    pictures.sort_unstable();
    let model = game.bytes(mesh).ok().and_then(|own| rdm::read(&own, false).ok());
    let names = model.map_or(Vec::new(), |own| own.materials);
    let found = names.iter().filter_map(|own| named(&own.name, &pictures));
    let found: BTreeSet<String> = found.map(String::from).collect();
    if !names.is_empty() {
        return found.into_iter().collect();
    }
    let whole = pictures.iter().filter(|own| own.ends_with("_0.dds") || !has_size(own));
    whole.take(MOST).map(|own| (*own).to_string()).collect()
}

/// Whether the name of a picture ends with the number of its size.
fn has_size(file: &str) -> bool {
    let stem = file.strip_suffix(".dds").unwrap_or(file);
    let size = stem.rsplit_once('_').map_or("", |own| own.1);
    !size.is_empty() && size.bytes().all(|own| own.is_ascii_digit())
}

/// The picture whose name has that of the *material* (_local_material_diffuses): as it stands, or
/// all of its words, or its words without a number at the end. The shortest name counts.
fn named<'a>(material: &str, pictures: &[&'a str]) -> Option<&'a str> {
    let low = material.to_lowercase();
    let words: Vec<&str> =
        low.split(|own: char| !own.is_ascii_alphanumeric()).filter(|own| !own.is_empty()).collect();
    let token = words.join("_");
    let bare = token.trim_end_matches(|own: char| own.is_ascii_digit()).trim_end_matches('_');
    let has_all = |stem: &str, words: &str| {
        words.split('_').all(|word| stem.split('_').any(|own| own == word))
    };
    let rank = |file: &&'a str| {
        let name = file.rsplit('/').next().unwrap_or(file);
        let stem = name.rsplit_once('.').map_or(name, |own| own.0);
        let score = match () {
            _ if token.is_empty() => return None,
            _ if stem.contains(&token) => 3,
            _ if has_all(stem, &token) => 2,
            _ if bare != token && bare.len() >= 3 && has_all(stem, bare) => 1,
            _ => return None,
        };
        Some((score, Reverse(stem.len()), *file))
    };
    pictures.iter().filter_map(rank).max().map(|own| own.2)
}

/// Where *file* of the game lies below *to*, if it is there.
fn placed(to: &Path, file: &str) -> Option<PathBuf> {
    // Anno 117 reads data/ where a name begins with shared/.
    let other = file.strip_prefix("shared/").map(|rest| format!("data/{rest}"));
    let path = |name: &str| name.split('/').fold(to.to_path_buf(), |path, part| path.join(part));
    [Some(file.to_string()), other]
        .into_iter()
        .flatten()
        .map(|own| path(&own))
        .find(|own| own.is_file())
}

/// Runs in the thread of the job.
fn exports(
    shelf: &Shelf,
    of: Of,
    to: &Path,
    way: Way,
    lists: bool,
    works: &Works,
) -> Result<End, String> {
    let game = &shelf.game;
    let mut files = match of {
        Of::Object(file) if file.ends_with(".cfg") => images::names(game, &file)?,
        Of::Object(file) => colors_of(game, &file),
        Of::Files(files) => files,
        Of::Folder(folder) => {
            let below = format!("{folder}/");
            game.names().filter(|own| own.starts_with(&below)).map(String::from).collect()
        }
    };
    files.retain(|own| own.ends_with(".dds"));
    if files.is_empty() {
        return Err("no image of the game belongs to it".into());
    }
    let choice = Choice { files: Some(files.iter().cloned().collect()), ..Choice::default() };
    let order = Order { to: to.into(), choice, ..Order::default() };
    let mut end = extracts(
        shelf,
        &Wanted {
            order,
            verifies: false,
            lists,
            way: None,
            islands: Inside::Nothing,
            object: None,
        },
        works,
    )?;
    if end.is_stopped {
        return Ok(end);
    }
    let sources: Vec<PathBuf> = files.iter().filter_map(|own| placed(to, own)).collect();
    let all = sources.len();
    let made = convert_all(&sources, way, &works.stop, |done| works.counts(done, all, "images"));
    says(&mut end, &made, files.len(), way);
    end.details = format!(" · {} images · {}", thousands(made.pictures), report::size(made.bytes));
    Ok(end)
}

/// Make pictures of the textures among the *files* that an extraction wrote or found there.
pub(super) fn converts(end: &mut End, files: &[&str], to: &Path, way: Way, works: &Works) {
    let files = files.iter().filter(|own| own.to_lowercase().ends_with(".dds"));
    let sources: Vec<PathBuf> = files.filter_map(|own| placed(to, own)).collect();
    if sources.is_empty() {
        return;
    }
    let all = sources.len();
    let made = convert_all(&sources, way, &works.stop, |done| works.counts(done, all, "images"));
    says(end, &made, all, way);
}

/// Tell what was *made* of so many pictures.
fn says(end: &mut End, made: &Made, all: usize, way: Way) {
    let name = FORMATS.iter().find(|own| own.1 == way.kind).map_or("", |own| own.0);
    end.lines.push(String::new());
    end.lines.push(format!(
        "{} of {} images converted to {}, {}",
        thousands(made.pictures),
        thousands(all),
        name.to_uppercase(),
        report::size(made.bytes)
    ));
    if made.alphas > 0 {
        end.lines.push(format!("{} files with an alpha of its own", thousands(made.alphas)));
    }
    if !made.failed.is_empty() {
        end.lines.push(format!("Not converted: {}", thousands(made.failed.len())));
        let row = |(file, why): &(PathBuf, String)| format!("  {}: {why}", file.display());
        end.lines.extend(made.failed.iter().take(NAMED).map(row));
        if made.failed.len() > NAMED {
            end.lines.push(format!("  … {} more", thousands(made.failed.len() - NAMED)));
        }
    }
    end.has_problems |= !made.failed.is_empty();
    end.is_stopped = made.is_stopped;
}

impl State {
    pub(super) fn exports_images(&self) {
        let file = self.list.file().map(|own| own.to_lowercase());
        let seen = self.images.files();
        let object = self.object.borrow().as_ref().map(|own| own.file.to_lowercase());
        let is_model = |own: &String| own.ends_with(".cfg") || own.ends_with(".rdm");
        let of = match (file.or(object.clone()), object) {
            (Some(own), _) if images::is_picture(&own) => Of::Files(vec![own]),
            (_, Some(own)) if is_model(&own) && !self.has_thumbs.get() => Of::Object(own),
            (Some(own), _) if is_model(&own) => Of::Object(own),
            _ if self.has_thumbs.get() && !seen.is_empty() => Of::Files(seen),
            (Some(own), _) => Of::Folder(above(&own).into()),
            _ => return self.say("Select a file or a folder first".into()),
        };
        let Some(shelf) = self.ready() else { return };
        let to = self.saves_to(shelf.which());
        let own = &self.extract;
        let way = Way {
            kind: KINDS[own.format.get()].1,
            alpha: ALPHAS[own.alpha.get()].1,
            deletes_source: own.deletes_dds.get(),
        };
        let lists = own.is_on(super::extract::LISTS);
        own.shows_files.set(lists);
        let shown = match &of {
            Of::Object(own) => vec![above(own).to_string()],
            Of::Files(files) => files.clone(),
            Of::Folder(own) => vec![own.clone()],
        };
        let made = Some((to.clone(), shown));
        self.starts(IMAGES_JOB, "", made, move |works| exports(&shelf, of, &to, way, lists, works));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_material_finds_its_picture() {
        let all = ["a/house_roof_old_diff_0.dds", "a/roof_diff_0.dds", "a/wall_big_diff_0.dds"];
        assert_eq!(named("Roof", &all), Some(all[1]));
        assert_eq!(named("big wall", &all), Some(all[2]));
        assert_eq!(named("roof_02", &all), Some(all[1]));
        assert_eq!((named("door", &all), named("", &all)), (None, None));
    }

    #[test]
    fn a_model_is_known_in_every_detail() {
        assert_eq!((plain("a\\b/wall_lod3.rdm"), plain("wall.rdm")), ("wall", "wall"));
        assert_eq!(plain("a/wall_lodge.rdm"), "wall_lodge");
    }
}
