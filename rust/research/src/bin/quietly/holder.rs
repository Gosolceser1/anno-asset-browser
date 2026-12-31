//! Who has the turn for pictures, for those who wait behind it: a line in `logs/quietly.turn` of
//! the project, and in `logs/quietly.second` for the second place. Who gets the turn writes it, and
//! takes it away at the end. The turn itself is not in it (turns.rs): a line that a killed job left
//! behind is written over by the next one.
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::told;

/// By the number of the place (turns.rs).
const FILES: [&str; 2] = ["quietly.turn", "quietly.second"];

/// The line is there as long as this is.
pub struct Holder(Option<PathBuf>);

impl Holder {
    /// The *command* has that place from now on.
    pub fn writes(place: usize, command: &[OsString]) -> Self {
        Self::at(told::beside(FILES[place]), command)
    }

    fn at(file: Option<PathBuf>, command: &[OsString]) -> Self {
        let folder = std::env::current_dir().map_or(String::new(), |own| own.display().to_string());
        let line = format!("{} | {folder} | {}", told::now(), told::in_a_line(command));
        Self(file.filter(|own| std::fs::write(own, line).is_ok()))
    }
}

impl Drop for Holder {
    fn drop(&mut self) {
        self.0.iter().for_each(|own| _ = std::fs::remove_file(own));
    }
}

/// What to say to somebody who has to wait for these *places*.
pub fn told(places: &[usize]) -> String {
    let all = places.iter().map(|&own| said(told::beside(FILES[own]).as_deref()));
    all.collect::<Vec<_>>().join("; ")
}

fn said(file: Option<&Path>) -> String {
    match file.and_then(|own| std::fs::read_to_string(own).ok()) {
        Some(line) => format!("the turn is taken since {line}"),
        None => "the turn is taken; by whom is not known".into(),
    }
}

#[test]
fn the_line_is_there_as_long_as_the_turn() {
    let file = std::env::temp_dir().join(format!("quietly_{}.turn", std::process::id()));
    let own = Holder::at(Some(file.clone()), &["bash", "a.sh"].map(OsString::from));
    let line = said(Some(&file));
    assert!(
        line.starts_with("the turn is taken since 20") && line.ends_with(" | bash a.sh"),
        "{line}"
    );
    drop(own);
    assert!(!file.exists() && said(Some(&file)).ends_with("not known"));
}
