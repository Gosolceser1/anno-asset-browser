//! Scenes that were saved in Blender, in the window: opened beside the object that they were made
//! of (`open_blender_project` and `toggle_project_compare` of app/anno_asset_browser.py).
use super::leads::{self, Lead};
use super::scenes::short;
use super::texts::What;
use super::{Object, State, Wanted};
use crate::dialog;
use crate::journal;
use crate::plays::Picks;
use crate::project::{Project, is_saved};

impl State {
    /// The user chooses one; it is shown, and "Open in Blender" goes on with it.
    pub(super) fn opens_project(&self) {
        let Some(which) = self.which.get() else { return };
        let from = self.saves_to(which).join("blender").join(short(which));
        let window = self.window.get();
        let title = "Open Blender project";
        let Some(blend) = dialog::open(window, title, &from, "Blender project", "blend") else {
            return;
        };
        let own = Project::of(&blend);
        if !own.game.is_empty() && own.game != short(which) {
            let text = "To open the project, select Anno";
            return self.say(format!("{text} {}.", own.game));
        }
        let warned = |text: String| {
            if own.warning.is_empty() { text } else { format!("{text} · {}", own.warning) }
        };
        if !own.glb.is_file() {
            let name = own.name();
            self.say(warned(format!(
                "Opening {name} in Blender. Save the project to create a GLB preview."
            )));
            return self.goes_on(own.blend);
        }
        self.project.replace(Some(own.clone()));
        self.puts(&own.glb.to_string_lossy(), false);
        self.say(warned(format!("Opening {}…", own.name())));
    }

    /// Show that file: the saved scene, or a file of the game. *stays*: seen from where it is now.
    pub(super) fn puts(&self, file: &str, stays: bool) {
        if self.shelf().is_some() {
            self.page.set(super::Page::Assets);
            self.load_selection(file, stays);
        }
    }

    /// A preview can finish loading after the user has switched to Tools or Extract.
    pub(super) fn load_selection(&self, file: &str, stays: bool) {
        let Some(shelf) = self.shelf() else { return };
        self.asks_no_more(); // a chain that is still worked out does not take its place
        let lead = if is_saved(file) {
            let name = self.project.borrow().as_ref().map(Project::name).unwrap_or_default();
            Lead { name, files: vec![file.into()], ..Lead::default() }
        } else {
            leads::of(&shelf, file)
        };
        self.is_empty.set(false);
        self.has_text.set(None);
        self.has_thumbs.set(false);
        self.has_images.set(false);
        self.listen.closes();
        let is_shown = self
            .object
            .borrow()
            .as_ref()
            .is_some_and(|own| own.is_shown && own.which == shelf.which() && own.file == file);
        let (which, file, why) = (shelf.which(), file.to_owned(), String::new());
        self.object.replace(Some(Object { which, lead, file: file.clone(), is_shown, why }));
        self.lay_out();
        journal::begins(&file);
        let picks = stays.then(Picks::default);
        // The thread that reads them is there as long as this window.
        let _ = self.wants.send(Wanted {
            shelf,
            file,
            picks,
            before: None,
            starts: None,
            stands: Vec::new(),
            floor: super::scenes::Floor::default(),
            fresh: Vec::new(),
            carts: None,
            is_wider: false,
            with: super::farms::With::of(&self.now.get().wishes),
        });
    }

    /// Which of the two is on show: the scene saved in Blender? None: neither, or it is not known
    /// what it was made of.
    pub(super) fn is_edited(&self) -> Option<bool> {
        let (project, object) = (self.project.borrow(), self.object.borrow());
        let (own, file) = (project.as_ref()?, &object.as_ref()?.file);
        let is_edited = own.glb.to_string_lossy() == *file;
        let is_known = own.source.ends_with(".cfg");
        (is_known && (is_edited || own.source.eq_ignore_ascii_case(file))).then_some(is_edited)
    }

    pub(super) fn swaps(&self) {
        let Some(is_edited) = self.is_edited() else { return };
        let own = self.project.borrow().clone();
        let Some(own) = own else { return };
        if is_edited {
            self.puts(&own.source, true);
        } else {
            self.puts(&own.glb.to_string_lossy(), true);
        }
    }

    /// The changes are told of the saved scene, also from the object.
    pub(super) fn goes_to_edited(&self, what: What) {
        if what == What::Changes && self.is_edited() == Some(false) {
            self.swaps();
        }
    }

    /// The scene to go on with in Blender, when it is that what is on show.
    pub(super) fn saved_scene(&self) -> Option<Project> {
        let (project, object) = (self.project.borrow(), self.object.borrow());
        let file = &object.as_ref()?.file;
        project.clone().filter(|own| own.glb.to_string_lossy() == *file)
    }
}
