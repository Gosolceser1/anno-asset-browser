//! What the program keeps until the next time: lines of `name = value` in the folder that the
//! Python program has for its own settings.
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

#[derive(Default)]
pub struct Kept {
    /// None: there is no such folder, and nothing is kept.
    file: Option<PathBuf>,
    values: BTreeMap<String, String>,
}

fn read(text: &str) -> BTreeMap<String, String> {
    let pairs = text.lines().filter_map(|line| line.split_once('='));
    pairs.map(|(name, value)| (name.trim().into(), value.trim().into())).collect()
}

impl Kept {
    pub fn read() -> Self {
        let folder =
            std::env::var_os("APPDATA").map(|own| PathBuf::from(own).join("anno-rda-extract"));
        let file = folder.map(|own| own.join("program.txt"));
        let text = file.as_ref().and_then(|own| fs::read_to_string(own).ok());
        let is_first = text.is_none();
        let mut values = read(&text.unwrap_or_default());
        // What was set in the Python program counts as long as nothing was set here.
        let before = file.as_deref().and_then(std::path::Path::parent).map(crate::before::read);
        for (name, value) in before.unwrap_or_default() {
            if is_first || !crate::before::ONCE.contains(&name.as_str()) {
                values.entry(name).or_insert(value);
            }
        }
        Self { file, values }
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.values.get(name).map(String::as_str)
    }

    /// Keep that; the file is written beside the old one and then takes its place.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        if self.get(name) == Some(value) {
            return Ok(());
        }
        self.values.insert(name.into(), value.into());
        let Some(file) = &self.file else { return Ok(()) };
        let text: String =
            self.values.iter().map(|own| format!("{} = {}\n", own.0, own.1)).collect();
        let fresh = file.with_extension("tmp");
        let written = file.parent().map_or(Ok(()), fs::create_dir_all);
        let written = written.and_then(|()| fs::write(&fresh, text));
        let written = written.and_then(|()| fs::rename(&fresh, file));
        written.map_err(|why| format!("The settings cannot be kept: {why}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_no_pair_is_passed_over() {
        let found = read("v-sync = off\n\nnonsense\ngame=117\n");
        assert_eq!(found.get("v-sync").map(String::as_str), Some("off"));
        assert_eq!(found.get("game").map(String::as_str), Some("117"));
        assert_eq!(found.len(), 2);
    }
}
