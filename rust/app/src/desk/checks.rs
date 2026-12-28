//! What the page Tools checks and looks up: jobs whose messages come on the page Output (the
//! "Check files" and "Look inside the archives" of app/anno_rda_gui.py).
use std::path::PathBuf;

use anno_files::extract::is_in_game;
use anno_files::game::Which;
use anno_files::inspect::SUMS;

use super::asked::About;
use super::blender::What;
use super::does::{Does, Page};
use super::extract::usual_folder;
use super::fields::Field;
use super::job::{End, Works};
use super::scenes::short;
use super::{State, asked, command};
use crate::dialog;
use crate::journal::Log;
use crate::shelf::Shelf;
use crate::system::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Task {
    /// The archives of the game: can they be read, and does every byte belong to something?
    Game,
    Budget,
    /// Try files of each archive as well, or not.
    Samples,
    Order,
    /// What the archives replace, and whether the game's own list of files says the same.
    Patched,
    Index,
    /// A folder that was extracted, and the same with another one.
    Folder,
    Folders,
    /// Whether a folder has all that its .cfg files name.
    Named,
    WritesSums,
    VerifiesSums,
    /// What the fields of "Look inside the archives" name.
    File,
    InAssets,
    Layers,
    Usual(usize),
    /// What of the open object is missing.
    Object,
    /// The program itself, and a report of how it stands.
    Program,
    Report,
    /// Open that log.
    Opens(Log),
    ReportsFolder,
    CacheFolder,
    ClearsCaches,
    /// Of the programs of the page Tools: where that one is, all of them again, and Blender.
    Locates(usize),
    LooksAgain,
    SetsUpAddon,
    LaunchesBlender,
    /// Give the object on show to Blender, and a scene that was saved there.
    Blender(What),
    OpensProject,
}

impl Task {
    /// It is there while a job runs: no job itself, and when something goes wrong one wants it.
    pub fn is_free(self) -> bool {
        matches!(
            self,
            Self::Program
                | Self::Report
                | Self::Opens(_)
                | Self::ReportsFolder
                | Self::CacheFolder
                | Self::ClearsCaches
        )
    }
}

/// Files that many want to look at: their names and paths. The first one stands in the field.
pub fn usual(which: Option<Which>) -> [(&'static str, &'static str); 3] {
    match which {
        Some(Which::Anno1800) => [
            ("assets.xml", "data/config/export/main/asset/assets.xml"),
            ("templates.xml", "data/config/export/main/asset/templates.xml"),
            ("texts_english.xml", "data/config/gui/texts_english.xml"),
        ],
        _ => [
            ("assets.xml", "data/base/config/export/assets.xml"),
            ("templates.xml", "data/base/config/export/templates.xml"),
            ("texts_english.xml", "data/base/config/gui/texts_english.xml"),
        ],
    }
}

impl State {
    /// The usual file of the game stands in its field, until another one was written there.
    pub(super) fn layers_follow(&self, before: Option<Which>) {
        if before.is_none() {
            self.entries.set(Field::FindFile, "institution_01");
        }
        let own = self.entries.text(Field::Layers);
        let old = usual(before).iter().position(|file| file.1 == own.trim());
        if let Some(at) = old.or(own.trim().is_empty().then_some(0)) {
            self.entries.set(Field::Layers, usual(self.which.get())[at].1);
        }
    }

    pub(super) fn looks(&self, look: Task) {
        match look {
            Task::Game => self.checks_game(),
            Task::Budget => self.job("descriptor chains", ("budget", &[]), asked::budget),
            Task::Samples => self.tries_files.set(!self.tries_files.get()),
            Task::Patched => self.reports_patched(),
            Task::Index => self.compares_index(),
            Task::Order => self.job("load order", ("order", &[]), asked::order),
            Task::Object => self.checks_object(),
            Task::Folder => self.checks_folder(),
            Task::Folders => self.compares_folders(),
            Task::Named => self.checks_names(),
            Task::WritesSums => self.writes_sums(),
            Task::VerifiesSums => self.verifies_sums(),
            Task::File => self.finds_file(),
            Task::InAssets => {
                let text = self.entries.text(Field::FindFile);
                if !text.trim().is_empty() {
                    unsafe { SetWindowTextW(self.search.get(), wide(text.trim()).as_ptr()) };
                    self.lists();
                }
                self.page.set(Page::Assets);
                self.is_listed.set(true);
            }
            Task::Layers => self.shows_layers(),
            Task::Program => self.tests_itself(),
            Task::Report => self.writes_report(),
            Task::Opens(own) => self.does(Does::Opens(own)),
            Task::ReportsFolder => self.opens_reports(),
            Task::CacheFolder => self.opens_cache(),
            Task::ClearsCaches => self.clears_caches(),
            Task::Locates(tool) => self.locates(tool),
            Task::LooksAgain => self.looks_for_programs(),
            Task::SetsUpAddon => self.sets_up_addon(),
            Task::LaunchesBlender => self.launches_blender(),
            Task::Blender(what) => self.gives_blender(what),
            Task::OpensProject => self.opens_project(),
            Task::Usual(at) => {
                self.entries.set(Field::Layers, usual(self.which.get())[at].1);
            }
        }
    }

    /// The line that asks the same in a terminal, of the game on show.
    pub(super) fn line_of(&self, question: &str, rest: &[&str]) -> String {
        let game = self.shelf().map(|own| own.game.folder.display().to_string());
        let which = || short(self.which.get().unwrap_or(Which::Anno117)).to_string();
        command::asks(question, &game.unwrap_or_else(which), rest)
    }

    /// Start a job that reads the game on show and writes nothing; *asks*: the question of
    /// `asked.rs` that is the same, and what it is about.
    fn job(
        &self,
        name: &str,
        (question, rest): (&str, &[&str]),
        work: impl FnOnce(&Shelf, &Works) -> Result<End, String> + Send + 'static,
    ) {
        let Some(shelf) = self.ready() else { return };
        self.extract.shows_files.set(false);
        self.starts(name, &self.line_of(question, rest), None, move |works| work(&shelf, works));
    }

    fn checks_object(&self) {
        let own = self.object.borrow().as_ref().map(|own| own.file.clone());
        let owner = |file: String| {
            let is_model = file.to_lowercase().ends_with(".rdm");
            if is_model { super::owner::of(&*self.shelf()?, &file) } else { Some(file) }
        };
        let file = own.and_then(owner);
        let Some(file) = file.filter(|own| own.to_lowercase().ends_with(".cfg")) else {
            return self.say("No object uses this file; select an object".into());
        };
        // The sequence of the player bar belongs to the object on show.
        let picked = self.plays.borrow().picks.sequence;
        let number = picked.map(|own| own.to_string());
        let words: Vec<&str> =
            [Some(file.as_str()), number.as_deref()].into_iter().flatten().collect();
        let cfg = file.clone();
        self.job("debug report", ("object", &words), move |shelf, works| {
            asked::object(shelf, works, &cfg, picked)
        });
    }

    fn checks_game(&self) {
        let samples = if self.tries_files.get() { asked::SAMPLES } else { 0 };
        self.job("archive check", ("check", &[&samples.to_string()]), move |shelf, works| {
            asked::archives(shelf, works, samples)
        });
    }

    /// A folder that the user chooses, beginning where extractions go.
    fn asks_folder(&self, title: &str) -> Option<PathBuf> {
        if self.jobs.runs() {
            self.ready(); // says so
            return None;
        }
        let own = self.entries.text(Field::SaveTo);
        let usual = usual_folder(self.which.get().unwrap_or(Which::Anno117));
        let from = if own.trim().is_empty() { usual } else { own.trim().into() };
        dialog::folder(self.window.get(), title, &from)
    }

    fn checks_folder(&self) {
        let Some(folder) = self.asks_folder("Folder to verify") else { return };
        let own = folder.display().to_string();
        self.job("verify", ("folder", &[&own]), move |shelf, works| {
            asked::folder(shelf, works, &folder, &About::default())
        });
    }

    fn compares_folders(&self) {
        let Some(newer) = self.asks_folder("Newer extracted folder to check") else { return };
        let title = "Older extracted folder to compare against";
        let Some(older) = self.asks_folder(title) else { return };
        self.extract.shows_files.set(false);
        let own = [&newer, &older].map(|own| own.display().to_string());
        let line = self.line_of("folders", &own.each_ref().map(String::as_str));
        self.starts("compare extracted folders", &line, None, move |works| {
            asked::folders(works, &newer, &older)
        });
    }

    fn checks_names(&self) {
        let Some(folder) = self.asks_folder("Blender extraction to check") else { return };
        let own = folder.display().to_string();
        self.job("Blender check", ("named", &[&own]), move |shelf, works| {
            asked::named(shelf, works, &folder)
        });
    }

    fn writes_sums(&self) {
        let title = format!("Folder to write {SUMS} in");
        let Some(folder) = self.asks_folder(&title) else { return };
        if self.shelves_hold(&folder) {
            return self.say("Nothing is written into the folder of the game".into());
        }
        self.extract.shows_files.set(false);
        let line = self.line_of("write-sums", &[&folder.display().to_string()]);
        self.starts("write SHA-1 checksums", &line, None, move |works| {
            asked::writes_sums(works, &folder)
        });
    }

    fn verifies_sums(&self) {
        let title = format!("Extracted folder containing {SUMS}");
        let Some(folder) = self.asks_folder(&title) else { return };
        let mut sums = folder.join(SUMS);
        if !sums.is_file() {
            // One with another name, or from elsewhere.
            let (window, title) = (self.window.get(), "Select checksum file");
            let (kind, endings) = ("SHA-1 manifest", "sha1;*.tsv;*.txt");
            let Some(own) = dialog::open(window, title, &folder, kind, endings) else { return };
            sums = own;
        }
        self.extract.shows_files.set(false);
        let own = [&folder, &sums].map(|own| own.display().to_string());
        let line = self.line_of("verify-sums", &own.each_ref().map(String::as_str));
        self.starts("verify SHA-1 checksums", &line, None, move |works| {
            asked::verifies_sums(works, &folder, &sums)
        });
    }

    /// Whether that folder or file belongs to one of the games that are open.
    pub(super) fn shelves_hold(&self, folder: &std::path::Path) -> bool {
        self.shelves.borrow().iter().any(|own| is_in_game(folder, &own.game.folder))
    }

    fn finds_file(&self) {
        let text = self.entries.text(Field::FindFile).trim().to_string();
        if text.is_empty() {
            return self.say("Enter a name to find first".into());
        }
        self.job("find asset", ("find", &[&text.clone()]), move |shelf, works| {
            works.cannot_stop();
            asked::finds(shelf, &text)
        });
    }

    fn shows_layers(&self) {
        let text = self.entries.text(Field::Layers).trim().to_string();
        if text.is_empty() {
            return self.say("Enter the path of a game file first".into());
        }
        self.job("inspect path", ("layers", &[&text.clone()]), move |shelf, works| {
            works.cannot_stop();
            asked::layers(shelf, &text)
        });
    }
}
