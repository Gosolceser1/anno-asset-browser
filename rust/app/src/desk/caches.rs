//! The folders for reports and for what is kept between two starts, and clearing that
//! (open_reports_folder, open_cache_folder and clear_browser_cache in app/anno_rda_gui.py). The Rust
//! program keeps the owners of the meshes there (owner.rs, `LIST`); all is made anew when it goes.
use std::fs;
use std::path::{Path, PathBuf};

use super::State;
use super::report::size;
use crate::journal;

/// Pictures of the start page, and models of older versions: these endings in these folders.
const INSIDE: [(&str, &[&str]); 4] = [
    ("icons", &["png"]),
    ("views", &["png"]),
    ("rdm-glb-v2", &["glb", "slim"]),
    ("rdm-glb-v2/images", &["png", "jpg", "dds"]),
];

/// The ending of what the Rust program keeps.
pub const LIST: &str = "list";

pub fn folder() -> Option<PathBuf> {
    let own = std::env::var_os("LOCALAPPDATA")?;
    Some(Path::new(&own).join("anno-rda-extract").join("browser-cache"))
}

/// Delete the files with these *endings* in *folder*: how many, and how large they were. One in
/// use stays, the next clearing takes it.
fn clears(folder: &Path, endings: &[&str]) -> (usize, u64) {
    let files = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut gone = (0, 0);
    for own in files {
        let path = own.path();
        let ending = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        let Ok(about) = own.metadata() else { continue };
        if about.is_file() && endings.contains(&ending.as_str()) && fs::remove_file(&path).is_ok() {
            gone = (gone.0 + 1, gone.1 + about.len());
        }
    }
    gone
}

fn clears_all(folder: &Path) -> (usize, u64) {
    let parts = INSIDE.iter().map(|own| clears(&folder.join(own.0), own.1));
    parts.fold(clears(folder, &["pkl", "json", LIST]), |all, own| (all.0 + own.0, all.1 + own.1))
}

impl State {
    fn opens_made_folder(&self, folder: Option<PathBuf>) {
        match folder.filter(|own| fs::create_dir_all(own).is_ok()) {
            Some(own) => self.opens_folder(&own),
            None => self.say("There is no such folder, and it could not be made".into()),
        }
    }

    pub(super) fn opens_reports(&self) {
        self.opens_made_folder(journal::beside("reports"));
    }

    pub(super) fn opens_cache(&self) {
        self.opens_made_folder(folder());
    }

    pub(super) fn clears_caches(&self) {
        let (files, bytes) = folder().map_or((0, 0), |own| clears_all(&own));
        self.reads_again();
        self.say(format!("Cleared {files} cache files ({}).", size(bytes)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_can_be_made_anew_goes() {
        let own = std::env::temp_dir().join(format!("anno-caches-{}", std::process::id()));
        fs::create_dir_all(own.join("icons")).unwrap();
        for name in ["a.pkl", "b.json", "e.list", "note.txt", "icons/c.png", "icons/d.txt"] {
            fs::write(own.join(name), b"123").unwrap();
        }
        assert_eq!(clears_all(&own), (4, 12));
        assert!(own.join("note.txt").is_file() && own.join("icons/d.txt").is_file());
        assert_eq!(clears_all(&own), (0, 0));
        fs::remove_dir_all(own).unwrap();
    }
}
