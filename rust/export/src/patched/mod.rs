//! "Patched files": what the archives of a game replace, as a page for the browser, with a page of the texts and one
//! of the pictures that the newest archive changed. The twin of the command `overwrites --focus latest
//! --content-diffs --visual-diffs --html` of app/anno_rda_extract.py.
mod all;
mod images;
mod named;
mod new_names;
mod page;
mod reading;
pub mod ruled;
mod scaled;
mod texts;
mod words;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use anno_files::game::Game;
use anno_files::inspect::Progress;
use anno_files::inspect::changes::{Changes, changes, latest};

pub use images::Images;
pub use named::{Named, named};
pub use texts::{LARGEST, Texts, is_text};
pub use words::date;

const MOST: usize = 20; // folders and files that are named

/// What was written.
pub struct Written {
    pub changes: Changes,
    /// The number of the newest archive.
    pub latest: Option<usize>,
    pub page: PathBuf,
    pub bytes: u64,
    pub texts: (PathBuf, Texts),
    pub images: (PathBuf, Images),
    /// What could not be read.
    pub problems: Vec<String>,
}

/// What stands behind the last point of a name, in lower case.
fn ending(name: &str) -> String {
    name.rsplit_once('.').map_or(String::new(), |own| own.1.to_lowercase())
}

fn write(place: &Path, text: &str) -> Result<(), String> {
    fs::write(place, text).map_err(|why| format!("{} cannot be written: {why}", place.display()))
}

/// Write the pages: *place*, and two beside it. *game* and *generated*: its name and the time, as they stand on them.
/// `None`: stopped, and nothing is written.
pub fn report(
    game: &Game,
    place: &Path,
    (label, generated): (&str, &str),
    stop: &AtomicBool,
    told: impl Fn(Progress),
) -> Result<Option<Written>, String> {
    let goes = |done| told(Progress { done, all: 3 });
    let beside = |what: &str| {
        let stem = place.file_stem().unwrap_or_default().to_string_lossy();
        place.with_file_name(format!("{stem}-{what}.html"))
    };
    goes(0);
    let changes = changes(game, MOST)?;
    let latest = latest(&changes.steps);
    let step = latest.ok_or("no archive replaces a file of another")?;
    goes(1);
    let mut problems = Vec::new();
    let (texts, of_texts) = texts::page(game, &changes, step, stop, &mut problems);
    goes(2);
    let (images, of_images) = images::page(game, &changes, step, stop);
    if stop.load(Ordering::Relaxed) {
        return Ok(None);
    }
    let texts_at = beside("diffs");
    let images_at = beside("images");
    let name = |own: &Path| own.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut others = Vec::new();
    if of_texts.shown > 0 {
        others.push((name(&texts_at), format!("content diffs ({})", of_texts.shown)));
    }
    if of_images.shown > 0 {
        others.push((name(&images_at), format!("visual diffs ({})", of_images.shown)));
    }
    let around = page::Around { game: label, generated, focus: latest, others: &others };
    let page = page::page(&changes, &around);
    write(&texts_at, &texts)?;
    write(&images_at, &images)?;
    write(place, &page)?;
    goes(3);
    Ok(Some(Written {
        changes,
        latest,
        page: place.into(),
        bytes: page.len() as u64,
        texts: (texts_at, of_texts),
        images: (images_at, of_images),
        problems,
    }))
}
