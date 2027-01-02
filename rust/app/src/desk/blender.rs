//! Blender on the page Tools and in the menus: where it and the programs of its add-on are, the
//! add-on, and the object on show opened in it (auto_blender_setup and _locate_tool in
//! app/anno_rda_gui.py, open_in_blender in app/anno_asset_browser.py).
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use anno_export::proposed;
use anno_files::animation::Animations;
use anno_files::extract::{Choice, Order, Pictures, is_in_game, needs, run};
use anno_files::json::Json;
use anno_files::model_number;
use anno_files::nodes::rocks::{rocks, told};

use super::export::{Of, exports};
use super::job::{End, Works};
use super::look::Theme;
use super::scenes::short;
use super::{Object, State};
use crate::blender::{
    Addon, Opening, TOOLS, addon, checks, draws, found, launches, opens, opens_again, saves_as,
    sets_up, staging,
};
use crate::blender_sounds;
use crate::dialog;
use crate::journal;
use crate::plays::Picks;
use crate::shelf::Shelf;

pub(super) const DRAW: &str = "draw "; // how the name of a job begins that makes a picture
/// The job after which a box says how it went.
pub(super) const ADDON_JOB: &str = "set up the Blender add-on";
/// And one after which only a failure is told so.
pub(super) const LAUNCH_JOB: &str = "launch Blender";
/// What the bottom line says when that job ended well (`launch_blender` in app/anno_rda_gui.py).
pub(super) const LAUNCHED: &str = "Blender launched with the Anno add-on ready.";

/// How the reason begins when the add-on could not be set up, and so Blender was not started.
pub(super) const NOT_READY: &str = "Setting up the Anno add-on failed: ";

/// The user pressed Stop while Blender ran: it was ended, and nothing is told as a fault.
fn stopped() -> End {
    End { is_stopped: true, ..End::default() }
}
const PICTURE: [u32; 2] = [2560, 1440]; // the script makes no larger one
const PAGE: &str = "https://www.blender.org/download/";
/// What the user kept for each of the `TOOLS`: the names that the Python program has.
const KEPT: [&str; TOOLS.len()] = ["blender", "rdm4", "texconv", "filedb"];
/// The files that "Locate…" shows at first for each of them (`_locate_tool` in app/anno_rda_gui.py).
const WANTED: [&str; TOOLS.len()] = ["blender.exe", "rdm4*.exe", "texconv.exe", "FileDBReader.exe"];

/// Where the programs are, as they were looked for last.
#[derive(Clone, Default)]
pub struct Programs {
    pub places: [Option<PathBuf>; TOOLS.len()],
    addon: Option<Addon>,
}

impl Programs {
    /// What the page says of one: where it is or what it is for, and in one word.
    pub fn line(&self, tool: usize) -> (String, &'static str) {
        let own = self.places[tool].as_ref();
        let folder = own.and_then(|own| own.parent()?.file_name()).unwrap_or_default();
        let text = match tool {
            0 if own.is_none() => "Open assets in Blender".into(),
            0 => folder.to_string_lossy().into_owned(),
            1 => "Convert models".into(),
            2 => "Convert textures".into(),
            _ => ".prp, .a7m".into(),
        };
        // This program itself works without any of them.
        (text, if own.is_some() { "Ready" } else { "Optional" })
    }

    /// What the import of the add-on needs and does not find: without rdm4 it has no models, without
    /// texconv no textures (`convert_to_glb`, `get_texture` in tools/blender-addons/io_annocfg).
    fn lacks(&self) -> Option<String> {
        let own = [1, 2].into_iter().filter(|&own| self.places[own].is_none());
        let names: Vec<_> = own.map(|own| TOOLS[own].0).collect();
        (!names.is_empty()).then(|| names.join(" and "))
    }

    /// How the add-on stands, and in which colour.
    pub fn addon(&self, theme: &Theme) -> (String, u32) {
        if self.places[0].is_none() {
            return ("Choose “Launch Blender” for download options.".into(), theme.warns);
        }
        let version = self.places[0].as_deref().and_then(version).unwrap_or_default();
        let own = match self.addon {
            Some(Addon::Current) if version.is_empty() => ("Add-on up to date", theme.fine),
            Some(Addon::Current) => {
                return (format!("Add-on up to date for Blender {version}"), theme.fine);
            }
            Some(Addon::Outdated) => ("Add-on is updated when Blender starts", theme.warns),
            Some(Addon::NotThere) => ("Add-on installs at Blender startup", theme.warns),
            Some(Addon::Damaged) => ("Add-on cannot be checked: use Set up add-on", theme.fails),
            Some(Addon::NoSource) => ("The app's add-on files are missing", theme.fails),
            _ => ("Add-on checked at Blender startup", theme.soft),
        };
        (own.0.into(), own.1)
    }
}

/// The version of the Blender at that place, by the name of its folder: "Blender 5.3".
fn version(blender: &Path) -> Option<String> {
    let folder = blender.parent()?.file_name()?.to_string_lossy();
    let own = folder.strip_prefix("Blender ")?;
    own.starts_with(|own: char| own.is_ascii_digit()).then(|| own.into())
}

/// What the scripts are told of the game: what cannot be read is left out, and they show it
/// without that rule.
fn rules(shelf: &Shelf, lines: &mut Vec<String>) -> Vec<(&'static str, OsString)> {
    let game = &shelf.game;
    let shaders = game.shaders();
    let mut says = vec![("ANNO_RDA_ALPHA_TEST", shaders.limits_by_number().into())];
    if let Some(gamma) = shaders.gamma {
        says.push(("ANNO_RDA_COLOR_GAMMA", gamma.to_string().into()));
    }
    match rocks(game) {
        Ok(own) if own.is_empty() => {}
        Ok(own) => says.push(("ANNO_RDA_ROCK_SHADERS", told(&own).to_string().into())),
        Err(why) => lines.push(format!("{why}; rocks keep their own plain picture")),
    }
    match model_number::count(game) {
        Ok(many) => says.push(("ANNO_RDA_MODEL_NUMBERS", many.to_string().into())),
        Err(why) => lines.push(format!("NOT FOUND: {why}")),
    }
    match Animations::open(game).map(|own| own.live()) {
        Ok(Some(bit)) => says.push(("ANNO_RDA_LIVE_POSE_MASK", bit.to_string().into())),
        Ok(None) => {}
        Err(why) => lines.push(format!("NOT FOUND: how its animations are posed: {why}")),
    }
    says
}

/// The files that *cfg* needs as an extraction lays them down, for the import of the add-on: the
/// .cfg among them, and their root.
pub(super) fn stages(
    shelf: &Shelf,
    cfg: &str,
    to: &Path,
    works: &Works,
) -> Result<(PathBuf, PathBuf), String> {
    let game = &shelf.game;
    let cfg = game.loaded_cfg(cfg);
    let found = needs(game, &[&cfg], Pictures::Every);
    let choice = Choice { files: Some(found.files), ..Choice::default() };
    let order = Order { to: to.to_path_buf(), choice, ..Order::default() };
    let made = run(game, &order, &works.stop, |own| works.goes(own))?;
    for (_, name, _) in &made.files {
        // Files that name each other under data/ lie under shared/ in Anno 117.
        let Some(rest) = name.strip_prefix("shared/") else { continue };
        let (own, twin) = (to.join(name), to.join("data").join(rest));
        if !twin.exists() {
            let made = twin.parent().map_or(Ok(()), fs::create_dir_all);
            let made = made.and_then(|()| fs::hard_link(&own, &twin));
            made.or_else(|_| fs::copy(&own, &twin).map(drop)).map_err(|own| own.to_string())?;
        }
    }
    Ok((to.join(&cfg), to.to_path_buf()))
}

/// What Blender is to do with an object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Opens,
    /// A picture of it.
    Draws,
    /// Open, save, open again and export it, without a window.
    Checks,
}

/// What *report* of blender_check.py says, in lines, and whether all went well.
fn read(report: &Path) -> Result<(Vec<String>, bool), String> {
    let text = fs::read_to_string(report).map_err(|_| "Blender wrote no report".to_string())?;
    let own = Json::read(&text).ok_or("the report of Blender is damaged")?;
    let number = |name: &str| {
        let own = own.at(&["opened", name]).and_then(Json::number);
        own.map_or("?".into(), |own| own.to_string())
    };
    let mode = own.get("import_mode").and_then(Json::text).unwrap_or("?");
    let mut lines = vec![format!(
        "Imported by {mode}: {} objects, {} surfaces, {} of {} pictures in the file",
        number("objects"),
        number("polygons"),
        number("packed_images"),
        number("images")
    )];
    for what in ["problems", "warnings"] {
        if let Some(Json::List(rows)) = own.get(what) {
            let rows = rows.iter().filter_map(Json::text);
            lines.extend(rows.map(|own| format!("  {}: {own}", what.trim_end_matches('s'))));
        }
    }
    Ok((lines, own.get("ok").and_then(Json::is) == Some(true)))
}

/// What is said when Blender gets the finished model alone.
fn finished(lacks: &str) -> String {
    format!(
        "{lacks} not found: Blender gets the finished model with its textures, not the single parts \
         that the Anno add-on would import. Tools > Locate… says where to look"
    )
}

/// What is said when a Blender with *label* in it ended with an error.
fn tells_error(label: &str, works: &Works) -> impl FnOnce(i32) + Send + 'static {
    let (label, says) = (label.to_owned(), works.later());
    move |number| {
        journal::notes(&format!("Blender with {label} ended with the number {number}"));
        let text = format!("Blender stopped with an error: {label}. ");
        says(text + "For details, use Help > Save diagnostic report.");
    }
}

/// Make all that Blender opens, and start it.
fn hands_over(
    shelf: &Shelf,
    (file, (of, picks), what): (&str, (&Of, Picks), What),
    programs: &Programs,
    to: &Path,
    works: &Works,
) -> Result<End, String> {
    let blender = programs.places[0].as_deref().ok_or("Blender was not found")?;
    if what != What::Checks && is_in_game(to, &shelf.game.folder) {
        return Err("Choose a destination outside the game folder.".into());
    }
    let staged = staging()?;
    let begins = || {
        // One model is known by its own name, as if it had been opened alone.
        let about = of.name(file);
        let glb = staged.join(proposed(about));
        let mut end = exports(shelf, file, (of, picks), &glb, works)?;
        end.lines.remove(0);
        if *of == Of::Whole && what != What::Draws {
            let heard = blender_sounds::of(shelf, file, picks, &glb);
            end.lines.extend(heard.err().map(|why| format!("Without its sounds: {why}")));
        }
        let is_cfg = *of == Of::Whole && file.ends_with(".cfg") && what != What::Draws;
        let lacks = programs.lacks().filter(|_| is_cfg);
        let is_cfg = is_cfg && lacks.is_none();
        let cfg = if is_cfg && !works.is_stopped() {
            Some(stages(shelf, file, &staged.join("rda"), works)?)
        } else {
            None
        };
        if works.is_stopped() {
            return Ok(End { is_stopped: true, ..end });
        }
        let game = short(shelf.which());
        let label = about.rsplit('/').next().unwrap_or(about);
        let ending = if what == What::Draws { "png" } else { "blend" };
        let (name, _) = label.rsplit_once('.').unwrap_or((label, ""));
        let target = saves_as(to, game, name, ending);
        let blend = target.with_extension("blend");
        let mut says = rules(shelf, &mut end.lines);
        says.extend([
            ("ANNO_RDA_GAME", game.into()),
            ("ANNO_RDA_ASSET", label.into()),
            ("ANNO_RDA_SOURCE", about.into()),
            ("ANNO_RDA_PREVIEW_FOCUS", "0".into()),
            ("ANNO_RDA_SAVE_BLEND", blend.clone().into()),
            ("ANNO_RDA_OUTPUT_DIR", to.into()),
        ]);
        let tools = &programs.places;
        let report = staged.join("report.json");
        if what == What::Checks {
            says.retain(|own| own.0 != "ANNO_RDA_SAVE_BLEND");
            says.extend([
                ("ANNO_RDA_SAVE_BLEND", staged.join("check.blend").into()),
                ("ANNO_RDA_CHECK_REPORT", report.clone().into()),
                ("ANNO_RDA_CHECK_EXPORT", staged.join("export").into()),
            ]);
        }
        let stop = Some(&*works.stop);
        let own = Opening { blender, tools, staged: &staged, glb: &glb, cfg, stop, says };
        let line = match what {
            What::Opens => {
                opens(&own, tells_error(label, works))?;
                format!("Opened in Blender; it saves to {}", blend.display())
            }
            What::Draws => {
                let picture = target;
                picture
                    .parent()
                    .map_or(Ok(()), fs::create_dir_all)
                    .map_err(|own| own.to_string())?;
                draws(&own, &picture, PICTURE)?;
                let line = format!("Drawn by Blender: {}", picture.display());
                end.draws = Some((file.to_string(), picture));
                line
            }
            What::Checks => {
                let said = checks(&own)?;
                let (lines, is_good) =
                    read(&report).map_err(|own| format!("{own}\n{}", said.trim_end()))?;
                end.lines.splice(0..0, lines);
                end.has_problems |= !is_good;
                "Opened, saved, opened again and exported by Blender without a window".into()
            }
        };
        end.lines.insert(0, line);
        if let Some(own) = lacks {
            end.lines.insert(1, finished(&own));
        }
        end.stays = what == What::Opens;
        Ok(end)
    };
    let end = match begins() {
        Err(_) if works.is_stopped() => Ok(End { is_stopped: true, ..End::default() }),
        end => end,
    };
    // Blender itself lets it go; without Blender there is nobody who does.
    if what != What::Opens || end.as_ref().map_or(true, |own| own.is_stopped) {
        let _ = fs::remove_dir_all(&staged);
    }
    end
}

impl State {
    /// Look where the programs are; the page Tools shows it.
    pub(super) fn looks_for_programs(&self) {
        let said = KEPT.map(|name| self.kept.borrow().get(name).unwrap_or_default().to_string());
        let places = std::array::from_fn(|tool| found(tool, &said[tool]));
        let state = places[0].as_deref().map(|own: &Path| addon(own));
        *self.programs.borrow_mut() = Some(Programs { places, addon: state });
    }

    pub(super) fn programs(&self) -> Programs {
        if self.programs.borrow().is_none() {
            self.looks_for_programs();
        }
        self.programs.borrow().clone().unwrap_or_default()
    }

    pub(super) fn locates(&self, tool: usize) {
        let (name, _, files) = TOOLS[tool];
        let from = self.programs().places[tool].clone().unwrap_or_default();
        let from = from.parent().unwrap_or(Path::new("")).to_path_buf();
        let title = format!("Locate {}", files[0]);
        // The wanted program first, then any program, then all files: as the Python window offers them.
        let kinds = [(name, WANTED[tool]), ("Executable", "*.exe"), ("All files", "*")];
        let own = dialog::open_among(self.window.get(), &title, &from, &kinds);
        let Some(own) = own else { return };
        self.keeps(KEPT[tool], &own.display().to_string());
        self.looks_for_programs();
        self.say(format!("Saved: {}", own.display()));
    }

    /// Where Blender is; without one the user is asked.
    fn blender(&self) -> Option<PathBuf> {
        if let Some(own) = &self.programs().places[0] {
            return Some(own.clone());
        }
        let buttons = ["Locate Blender…", "Open download page", "Cancel"];
        let text = "Blender is optional. Install Blender to open assets or render still images. \
                    Anno Asset Browser does not install Blender.";
        match self.chooses("Blender was not found", text, &buttons) {
            Some(0) => self.locates(0),
            Some(1) => self.opens_folder(Path::new(PAGE)),
            _ => {}
        }
        self.programs().places[0].clone()
    }

    pub(super) fn output_folder(&self) -> Option<PathBuf> {
        self.which.get().map(|which| self.saves_to(which))
    }

    pub(super) fn sets_up_addon(&self) {
        let Some(blender) = self.blender() else { return };
        let what = "Only the add-on is copied. Blender itself is not changed.";
        let text = format!("{}\n\n{what}", blender.display());
        let which = version(&blender).map_or("this Blender".into(), |own| format!("Blender {own}"));
        let title = format!("Install the Anno add-on in {which}?");
        let buttons = ["Install add-on", "Cancel"];
        if self.chooses(&title, &text, &buttons) != Some(0) {
            return;
        }
        let (tools, to) = (self.programs().places, self.output_folder().unwrap_or_default());
        self.extract.shows_files.set(false);
        self.starts(ADDON_JOB, "", None, move |works| {
            match sets_up(&blender, &tools, &to, true, Some(&works.stop)) {
                Err(_) if works.is_stopped() => Ok(stopped()),
                own => Ok(End { lines: own?, ..End::default() }),
            }
        });
    }

    /// Bring the add-on up to date, then open Blender.
    pub(super) fn launches_blender(&self) {
        let Some(blender) = self.blender() else { return };
        let (tools, to) = (self.programs().places, self.output_folder().unwrap_or_default());
        self.extract.shows_files.set(false);
        self.starts(LAUNCH_JOB, "", None, move |works| {
            let ready = sets_up(&blender, &tools, &to, false, Some(&works.stop));
            if works.is_stopped() {
                return Ok(stopped());
            }
            let mut lines = ready.map_err(|why| format!("{NOT_READY}{why}"))?;
            launches(&blender)?;
            lines.push(LAUNCHED.into());
            Ok(End { lines, ..End::default() })
        });
    }

    pub(super) fn gives_blender(&self, what: What) {
        if let Some(own) = self.saved_scene().filter(|_| what == What::Opens) {
            return self.goes_on(own.blend);
        }
        let Some(Object { which, lead, file, .. }) = self.object.borrow().clone() else {
            return self.say("Select an asset with a 3D model first.".into());
        };
        let file = file.to_lowercase();
        if !file.ends_with(".cfg") && !file.ends_with(".rdm") {
            return self.say("Select an asset with a 3D model first.".into());
        }
        if self.ready().is_none() || self.blender().is_none() {
            return;
        }
        let Some(shelf) = self.shelf_of(which) else { return };
        // A picture is drawn of what is seen; what is opened to be changed is the object itself.
        let of = if what == What::Draws { self.on_picture() } else { self.on_show() };
        let (programs, to) = (self.programs(), self.saves_to(which));
        let lacks = programs.lacks().filter(|_| what == What::Opens);
        // What is saved in Blender is compared with the object as the game has it
        // (project::compared).
        let picks = if what == What::Draws { self.picks_on_show() } else { Picks::default() };
        self.extract.shows_files.set(false);
        let made = (to.join("blender").join(short(which)), Vec::new());
        let (name, made) = match what {
            What::Opens => (format!("open {} in Blender", lead.name), Some(made)),
            What::Draws => (format!("{DRAW}{} in Blender", lead.name), Some(made)),
            What::Checks => (format!("check {} in Blender", lead.name), None),
        };
        if what == What::Draws {
            self.still.borrow_mut().request(&shelf, &file);
        }
        self.starts(&name, "", made, move |works| {
            hands_over(&shelf, (&file, (&of, picks), what), &programs, &to, works)
        });
        // Not before: a job begins with an empty line.
        if let Some(own) = lacks {
            self.say(format!("Without {own}: Blender gets the finished model"));
        }
    }

    /// Open a scene in Blender that was saved there.
    pub(super) fn goes_on(&self, blend: PathBuf) {
        let Some(which) = self.which.get() else { return };
        let to = self.saves_to(which);
        let Some(blender) = self.blender() else { return };
        let tools = self.programs().places;
        let made = blend.parent().map(|own| (own.to_path_buf(), Vec::new()));
        self.starts("open a Blender project", "", made, move |works| {
            let staged = staging()?;
            let game = ("ANNO_RDA_GAME", short(which).into());
            let says = vec![game, ("ANNO_RDA_OUTPUT_DIR", to.into())];
            let (blender, tools, glb) = (blender.as_path(), &tools, Path::new(""));
            let own = Opening { blender, tools, staged: &staged, glb, cfg: None, stop: None, says };
            let name = blend.file_name().unwrap_or_default().to_string_lossy();
            opens_again(&own, &blend, tells_error(&name, works))
                .inspect_err(|_| _ = fs::remove_dir_all(&staged))?;
            // As the Python window says it; here the saved scene comes back with that command.
            let lines = vec![format!(
                "Reopened {name} in Blender: Ctrl+S saves it, and Open Blender project… shows it \
                 here again"
            )];
            Ok(End { lines, stays: true, ..End::default() })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desk::look::THEMES;

    #[test]
    fn the_page_says_what_is_there() {
        let mut own = Programs::default();
        assert_eq!(own.line(0), ("Open assets in Blender".into(), "Optional"));
        assert_eq!(own.line(3), (".prp, .a7m".into(), "Optional"));
        assert_eq!(own.lacks().as_deref(), Some("rdm4 and texconv"));
        own.places[1] = Some("rdm4-bin.exe".into());
        assert_eq!(own.lacks().as_deref(), Some("texconv"));
        own.places[2] = Some("texconv.exe".into());
        assert_eq!(own.lacks(), None);
        assert_eq!(own.addon(&THEMES[0]).0, "Choose “Launch Blender” for download options.");
        own.places[0] = Some(r"C:\Blender Foundation\Blender 5.3\blender.exe".into());
        assert_eq!(own.addon(&THEMES[0]).0, "Add-on checked at Blender startup");
        own.addon = Some(Addon::Current);
        assert_eq!(own.line(0), ("Blender 5.3".into(), "Ready"));
        assert_eq!(own.addon(&THEMES[0]).0, "Add-on up to date for Blender 5.3");
    }

    /// Starts Blender without a window, with an object of Anno 1800 that has rocks and ice.
    /// ANNO_BLENDER_TO: where the picture goes.
    #[test]
    #[ignore]
    fn rocks_wear_their_stone_in_blender() {
        let game = "C:/Program Files (x86)/Steam/steamapps/common/Anno 1800";
        let file = "data/dlc03/graphics/buildings/production/production_colony03_06/\
                    production_colony03_06_slot01.cfg";
        let shelf = Shelf::read(Path::new(game)).unwrap();
        let places = std::array::from_fn(|tool| found(tool, ""));
        let programs = Programs { places, addon: None };
        let to = PathBuf::from(std::env::var("ANNO_BLENDER_TO").unwrap());
        for what in [What::Draws, What::Checks] {
            let end = hands_over(
                &shelf,
                (file, (&Of::Whole, Picks::default()), what),
                &programs,
                &to,
                &Works::alone(),
            )
            .unwrap();
            end.lines.iter().for_each(|own| println!("{own}"));
        }
    }
}
