//! Which object a mesh belongs to: the .cfg nearby that names it (`_owner_cfg_for_rdm` of
//! app/anno_asset_browser.py), else one elsewhere in the game that names just this mesh.
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use anno_files::game::{Game, Which};

use super::caches;
use crate::journal::tells;
use crate::shelf::Shelf;

const NAMES: &str = "<filename>";
/// Goes up when `Owners::read` finds something else or the kept file looks different.
const VERSION: &str = "owners 1";

/// Which .cfg files name each mesh, by its path without detail level: read once for a game.
pub struct Owners(HashMap<String, BTreeSet<String>>);

/// A mesh as .cfg files name it: lower case, no extension, no detail level.
fn mesh(path: &str) -> Option<String> {
    let path = path.trim().to_lowercase().replace('\\', "/");
    let stem = path.strip_suffix(".rdm").or_else(|| path.strip_suffix(".fbx"))?;
    Some(plain(stem).into())
}

/// Which archives the game has now: the name, size and time of each.
fn archives(game: &Path) -> Option<String> {
    let mut all = Vec::new();
    for own in fs::read_dir(game.join("maindata")).ok()?.flatten() {
        let about = own.metadata().ok()?;
        let time = about.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
        all.push(format!("{}|{}|{time}", own.file_name().to_string_lossy(), about.len()));
    }
    all.sort();
    Some(format!("{VERSION}|{}|{}", game.display(), all.join("|")))
}

impl Owners {
    /// Those of the *game* that an earlier start has kept, else read now and kept.
    pub fn kept(game: &Game) -> Self {
        // What is kept is of the whole game: not of one with a damaged archive or with a mod.
        if !game.unread().is_empty() || !game.mods().is_empty() {
            return Self::read(game);
        }
        let name = match game.which {
            Which::Anno1800 => "owners-1800",
            Which::Anno117 => "owners-117",
        };
        let file = caches::folder().map(|own| own.join(name).with_extension(caches::LIST));
        let (Some(file), Some(archives)) = (file, archives(&game.folder)) else {
            return Self::read(game);
        };
        let text = fs::read_to_string(&file).ok();
        if let Some(own) = text.and_then(|text| Self::of_text(&text, &archives)) {
            return own;
        }
        let own = Self::read(game);
        if let Err(why) = keeps(&file, &own.text(&archives)) {
            tells(&format!("{}: not kept: {why}", file.display()));
        }
        own
    }

    /// The archives, then a line for each mesh and its files; the end tells that it is whole.
    fn text(&self, archives: &str) -> String {
        let mut text = format!("{archives}\n");
        for (mesh, cfgs) in &self.0 {
            text += mesh;
            cfgs.iter().for_each(|own| text.extend(["\t", own]));
            text.push('\n');
        }
        text + "end"
    }

    /// None: it is of other archives, or not whole.
    fn of_text(text: &str, archives: &str) -> Option<Self> {
        let rest = text.strip_prefix(archives)?.strip_prefix('\n')?.strip_suffix("end")?;
        let line = |own: &str| {
            let (mesh, cfgs) = own.split_once('\t')?;
            Some((mesh.to_string(), cfgs.split('\t').map(String::from).collect()))
        };
        rest.lines().map(line).collect::<Option<_>>().map(Self)
    }

    /// Of all .cfg files of the *game*; takes a while.
    pub fn read(game: &Game) -> Self {
        let mut found: HashMap<String, BTreeSet<String>> = HashMap::new();
        for cfg in game.names().filter(|own| own.ends_with(".cfg") && !own.starts_with("shared/")) {
            // One that cannot be read names nothing.
            let bytes = game.bytes(cfg).unwrap_or_default();
            let text = String::from_utf8_lossy(&bytes).to_lowercase();
            for name in text.split(NAMES).skip(1).filter_map(|own| own.split('<').next()) {
                if let Some(mesh) = mesh(name) {
                    found.entry(mesh).or_default().insert(cfg.into());
                }
            }
        }
        Self(found)
    }

    /// The one that has the name of the mesh, else the first. Clips are named by dozens of
    /// units, none of which is their owner.
    fn of(&self, file: &str) -> Option<String> {
        let mesh = mesh(file)?;
        let all = self.0.get(&mesh)?;
        let own = format!("{}.cfg", mesh.rsplit('/').next()?);
        let same = all.iter().find(|cfg| cfg.rsplit('/').next() == Some(&own));
        let any = all.first().filter(|_| !mesh.contains("/animations/"));
        same.or(any).cloned()
    }
}

/// Never half of it: another start of the program may be reading.
fn keeps(file: &Path, text: &str) -> std::io::Result<()> {
    fs::create_dir_all(file.parent().unwrap_or(file))?;
    let part = file.with_extension(format!("{}.part", std::process::id()));
    fs::write(&part, text)?;
    fs::rename(&part, file).inspect_err(|_| _ = fs::remove_file(&part))
}

/// The .cfg of the mesh *file*; None: none names it, or those far away are still being read.
pub fn of(shelf: &Shelf, file: &str) -> Option<String> {
    near(&shelf.game, file).or_else(|| shelf.owners.get()?.of(file))
}

fn above(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |own| own.0)
}

/// The name of a mesh without its detail level.
fn plain(stem: &str) -> &str {
    let own = stem.trim_end_matches(|own: char| own.is_ascii_digit());
    if own.len() < stem.len() { own.strip_suffix("_lod").unwrap_or(stem) } else { stem }
}

/// The .cfg nearby that names the mesh *file*.
fn near(game: &Game, file: &str) -> Option<String> {
    let file = file.to_lowercase();
    let folder = above(&file);
    let leaf = file.rsplit('/').next()?;
    let name = plain(leaf.strip_suffix(".rdm")?);
    let wanted =
        [leaf.into(), format!("{name}.fbx"), format!("{name}.rdm"), format!("{name}_lod0")];
    let roots = [above(folder), above(above(folder))];
    let under = |root: &str| -> Vec<&str> {
        let root = format!("{root}/");
        let is_there = |own: &&str| own.starts_with(&root) && own.ends_with(".cfg");
        let own: BTreeSet<(bool, &str)> =
            game.names().filter(is_there).map(|own| (!own.contains("lod0"), own)).collect();
        own.into_iter().map(|own| own.1).collect()
    };
    let names_it = |cfg: &&str| {
        let bytes = game.bytes(cfg).unwrap_or_default();
        let text = String::from_utf8_lossy(&bytes).to_lowercase();
        wanted.iter().any(|own| text.contains(own))
    };
    let near = under(roots[0]);
    let found = near.iter().find(|own| names_it(own)).copied();
    let found = found.or_else(|| under(roots[1]).into_iter().find(names_it));
    let only = if near.len() == 1 { near.first().copied() } else { None };
    found.or(only).map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_detail_level_is_no_part_of_the_name() {
        assert_eq!(["wall_01_lod2", "wall_01", "lod"].map(plain), ["wall_01", "wall_01", "lod"]);
        assert_eq!(mesh(" Data\\A\\b_LOD1.FBX "), Some("data/a/b".into()));
        assert_eq!(above("data/a/b.rdm"), "data/a");
    }

    #[test]
    fn what_is_kept_is_only_for_the_same_archives() {
        let cfgs = BTreeSet::from(["a.cfg", "b.cfg"].map(String::from));
        let own =
            Owners(HashMap::from([("m/x".into(), cfgs), ("m/y".into(), ["c.cfg".into()].into())]));
        let text = own.text("one");
        assert_eq!(Owners::of_text(&text, "one").map(|own| own.0), Some(own.0));
        assert!(Owners::of_text(&text, "two").is_none());
        assert!(Owners::of_text(&text[..text.len() - 5], "one").is_none());
    }

    /// Reads the installed games.
    #[test]
    #[ignore]
    fn of_the_games() {
        for name in ["Anno 1800", "Anno 117 - Pax Romana"] {
            let steam = Path::new("C:/Program Files (x86)/Steam/steamapps/common");
            let game = Game::open(&steam.join(name)).unwrap();
            let archives = archives(&game.folder).unwrap();
            let own = Owners::read(&game);
            let text = own.text(&archives);
            let begins = std::time::Instant::now();
            let again = Owners::of_text(&text, &archives).unwrap();
            println!(
                "{name}: {} meshes, {} bytes, {:?}",
                own.0.len(),
                text.len(),
                begins.elapsed()
            );
            assert_eq!(own.0, again.0);
            let far = |own: &&str| own.ends_with(".rdm") && near(&game, own).is_none();
            let few = game.names().filter(|own| own.contains("/rdm/")).filter(far).take(20);
            let found: Vec<_> = few.filter_map(|file| Some((file, own.of(file)?))).collect();
            println!("{} of 20 found, {:?}", found.len(), found.first());
        }
    }

    #[test]
    fn far_away_the_one_with_its_name_comes_first() {
        let cfgs = ["data/a/any.cfg", "data/z/well.cfg"].map(String::from);
        let of = |mesh: &str| (mesh.to_string(), BTreeSet::from(cfgs.clone()));
        let own = Owners(HashMap::from(["b/well", "b/water", "b/animations/turn"].map(of)));
        assert_eq!(own.of("b/well_lod0.rdm").as_deref(), Some("data/z/well.cfg"));
        assert_eq!(own.of("b/water.rdm").as_deref(), Some("data/a/any.cfg"));
        assert_eq!(own.of("b/animations/turn.rdm"), None);
    }
}
