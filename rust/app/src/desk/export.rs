//! "Export GLB…": the object on show as one file for other programs (export_glb in
//! app/anno_asset_browser.py).
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use anno_export::{Flat, Order, Progress, made, proposed, write};
use anno_files::cfg::{Place, multiplied};
use anno_files::game::Which;
use anno_files::mounts::{Mount, Mounts};
use anno_files::parts::{Around, Part, Parts, Wish, together, whole};
use anno_files::rdm::{self, Model};
use anno_files::scene::{SCENE, Stand};
use anno_files::sequence::Play;
use anno_files::street_bend::Bend;

use super::State;
use super::extract::usual_folder;
use super::farms::{self, With};
use super::job::{End, Works};
use super::report;
use crate::as_ruin;
use crate::cast::{self, Opening};
use crate::dialog;
use crate::dice::Dice;
use crate::laid_ground;
use crate::plays::{Picks, model_named, takes_level};
use crate::shelf::Shelf;
use crate::streets::{self, Laid, Tiles};

const SMALL: u32 = 16;

/// What of a .cfg is wanted.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Of {
    #[default]
    Whole,
    /// One of its models: the name of the .rdm, and which of those that share it (`model_named`).
    Model(String),
    /// The objects of the scene, instead of the one of that name, and the streets between them.
    Scene(Vec<Stand>, Tiles),
}

impl Of {
    /// By what it is called: the model, or the *file* itself.
    pub fn name<'a>(&'a self, file: &'a str) -> &'a str {
        if let Self::Model(own) = self { model_named(own).0 } else { file }
    }

    /// The parts of it, with what the user *picks* for it; None: those that the .cfg has. What is
    /// not found is told in *lines*.
    fn parts(
        &self,
        file: &str,
        picks: Picks,
        shelf: &Shelf,
        lines: &RefCell<Vec<String>>,
    ) -> Option<Parts> {
        let begins = |cfg: &str| opened(shelf, cfg, picks, &mut lines.borrow_mut());
        let one = |cfg: &str, place, (opening, mounts): (Opening, Vec<Mount>)| {
            let dice = Dice::fixed(cfg);
            let ruin = as_ruin::of(cfg, picks, &shelf.game, &|| dice.roll());
            let mounts =
                ruin.as_ref().map_or(mounts.clone(), |own| own.mounts(&mounts, &shelf.game));
            let play = Play {
                sequence: picks.sequence.or(opening.starts),
                preferred: opening.names.preferred(),
                placed: ruin.as_ref().map_or(0, |own| own.raised),
                ..Play::default()
            };
            let ground = picks.height();
            let wish = Wish { play, variant: 0, ground, random: &|| dice.roll() };
            let people = opening.people.as_deref().filter(|_| ruin.is_none());
            let state = picks.state;
            let around = Around { mounts: &mounts, people, state, place };
            let mut found =
                whole(ruin.as_ref().map_or(cfg, |own| &own.file), &around, &wish, &shelf.game);
            if picks.level.is_some() {
                takes_level(picks.level, &mut found, &shelf.game);
            }
            found
        };
        match self {
            Self::Whole if picks == Picks::default() => None,
            Self::Whole => Some(one(file, Place::default(), begins(file))),
            Self::Model(name) => {
                let mut found = one(file, Place::default(), begins(file));
                let (name, entry) = model_named(name);
                // The .cfg can name it in another folder (data/ or shared/) and as the .fbx that it
                // was made from.
                let stem = |own: &str| {
                    let own = own.rsplit('/').next().unwrap_or(own);
                    own.rsplit_once('.').map_or(own, |own| own.0).to_lowercase()
                };
                let is_it = |own: &Part| {
                    entry.is_none_or(|entry| own.entry == entry)
                        && (own.mesh == name || stem(&own.mesh) == stem(name))
                };
                if !found.all.iter().any(is_it) {
                    let all: Vec<_> = found.all.iter().map(|own| own.mesh.as_str()).collect();
                    crate::window::say(&format!("NOT FOUND: {name}; it has {}", all.join(", ")));
                }
                found.all.retain(|own| crate::plays::is_own_model(file, own) && is_it(own));
                found.people.clear();
                found.effects.clear();
                found.lamps.clear();
                // Once, and where the model itself has its middle.
                found.all.truncate(1);
                for own in &mut found.all {
                    own.place = Place::default();
                    own.hung.clear();
                }
                Some(found)
            }
            Self::Scene(all, _) => {
                let mut own: Vec<_> = all.iter().map(|own| begins(&own.cfg)).collect();
                lays_the_ground(shelf, all, &mut own, &mut lines.borrow_mut());
                let each = all.iter().zip(own);
                Some(together(each.map(|(at, own)| one(&at.cfg, at.place(), own)).collect()))
            }
        }
    }
}

/// The streets of a scene, laid as in the picture, and what was not found for them.
fn streets_of(of: &Of, shelf: &Shelf, lines: &mut Vec<String>) -> Laid {
    let Of::Scene(_, tiles) = of else { return Laid::default() };
    if tiles.is_empty() {
        return Laid::default();
    }
    let Some(laid) = shelf.lays_streets(tiles) else {
        lines.push("NOT FOUND: the streets of the game".into());
        return Laid::default();
    };
    lines.extend(laid.notes.iter().map(|own| format!("NOT DRAWN: {own}")));
    laid
}

/// What of the *laid* streets lies flat on the ground.
fn flats(laid: &Laid) -> Vec<Flat> {
    let one = |own: &crate::streets::Flat| {
        let material = own.materials.first()?.clone();
        let cfg = material.origin.written.by.as_ref().map_or(String::new(), |own| own.file.clone());
        Some(Flat { cfg, material, mesh: own.mesh.clone(), scale: own.scale })
    };
    laid.flats.iter().filter_map(one).collect()
}

/// What belongs to the streets and to no .cfg of an object, as in the picture (model.rs, `street`).
fn on_streets(mounts: &[Mount], shelf: &Shelf, random: &dyn Fn() -> u32) -> Parts {
    let around = Around { mounts, ..Around::default() };
    let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random };
    let mut found = whole("", &around, &wish, &shelf.game);
    found.missing.retain(|own| !own.is_empty());
    found
}

/// The pieces that are laid along a curve, as in the picture (model.rs, `bends`): each has a mesh of its own.
fn bent(
    all: &[(String, Bend)],
    shelf: &Shelf,
    random: &dyn Fn() -> u32,
    lines: &mut Vec<String>,
) -> (Vec<Parts>, Vec<(String, Rc<Model>)>) {
    let mut meshes = Vec::new();
    let mut read = HashMap::new();
    let mut one = |(number, (cfg, bend)): (usize, &(String, Bend))| {
        let (cfg, label) = (cfg.clone(), "a street".to_owned());
        let mount = Mount { cfg, place: Place::default(), joint: None, label };
        let mut found = on_streets(&[mount], shelf, random);
        for (at, part) in found.all.iter_mut().enumerate() {
            let place = std::mem::take(&mut part.place);
            if part.mesh.is_empty() {
                // INFERRED: a decal is not bent. It stands where its middle lies on the curve.
                let [x, _, z] = bend.turned([0.0, 0.0, 1.0], place.position[2]);
                let half = x.atan2(z) / 2.0;
                part.place = Place {
                    position: bend.place(place.position),
                    rotation: multiplied([0.0, half.sin(), 0.0, half.cos()], place.rotation),
                    ..place
                };
                continue;
            }
            let straight = read.entry(part.mesh.clone()).or_insert_with(|| {
                // The second places on the textures come with the pieces, as for every mesh of the file.
                rdm::read(&shelf.game.bytes(&part.mesh)?, true).map_err(|why| why.to_string())
            });
            match straight {
                Ok(own) => {
                    let name = format!("{} bend {number}.{at}", part.mesh.replace('.', " "));
                    meshes.push((name.clone(), Rc::new(streets::bent(own, &place, bend))));
                    part.mesh = name;
                }
                Err(why) => lines.push(format!("NOT DRAWN: {}: {why}", part.mesh)),
            }
        }
        found
    };
    let parts = all.iter().enumerate().map(&mut one).collect();
    (parts, meshes)
}

/// The quays and fences under objects side by side have one edge around them all, as in the
/// picture (`Shelf::scene`).
fn lays_the_ground(
    shelf: &Shelf,
    all: &[Stand],
    own: &mut [(Opening, Vec<Mount>)],
    lines: &mut Vec<String>,
) {
    let Some(mounts) = cast::mounts(&shelf.game).filter(|_| all.len() > 1) else { return };
    let each = all.iter().zip(own);
    let mut there: Vec<_> =
        each.map(|(at, own)| (at.cfg.as_str(), at.place(), &mut own.1)).collect();
    let [_, lost] = mounts.side_by_side(&mut there, &shelf.game);
    lines.extend(lost.iter().map(|own| format!("NOT DRAWN: {own}")));
}

/// How *file* appears at first, and what is mounted on it.
fn opened(
    shelf: &Shelf,
    file: &str,
    picks: Picks,
    lines: &mut Vec<String>,
) -> (Opening, Vec<Mount>) {
    let game = &shelf.game;
    let opening = cast::picked(file, game, &shelf.catalogue, picks);
    let mounted = match Mounts::read(game) {
        Ok(own) => own.on(file, picks.ship, game),
        Err(why) => {
            lines.push(format!("NOT FOUND: what is mounted on it: {why}"));
            Default::default()
        }
    };
    lines.extend(mounted.notes);
    lines.extend(mounted.told);
    (opening, mounted.all)
}

/// What *does* makes of the model *file* as it appears in the picture with those *picks* of the
/// user, and what could not be found for it. *side*: no side of its pictures is longer.
fn ordered<T>(
    shelf: &Shelf,
    file: &str,
    (of, picks): (&Of, Picks),
    side: Option<u32>,
    does: impl FnOnce(&Order) -> Result<T, String>,
) -> Result<(T, Vec<String>), String> {
    let game = &shelf.game;
    // Each export has a thread of its own; the window keeps its people.
    cast::draws_the_same(game);
    let mut lines = Vec::new();
    let is_scene = matches!(of, Of::Scene(..)); // each of its objects has an opening of its own
    let (opening, mounts) =
        if is_scene { Default::default() } else { opened(shelf, file, picks, &mut lines) };
    let told = RefCell::new(Vec::new());
    let dice = Dice::fixed(file);
    let streets = streets_of(of, shelf, &mut lines);
    let flats = flats(&streets);
    let (bends, meshes) = bent(&streets.bends, shelf, &|| dice.roll(), &mut lines);
    let bends = RefCell::new(bends);
    let parts = || {
        let own = of.parts(file, picks, shelf, &told).unwrap_or_default();
        if streets.stands.is_empty() && bends.borrow().is_empty() {
            return own;
        }
        let mut way = vec![on_streets(&streets.stands, shelf, &|| dice.roll())];
        way.append(&mut bends.borrow_mut()); // asked once, as `Order::parts` is
        // The export asks whether there are several objects: the streets come after them.
        let of: Vec<_> = own.all.iter().map(|own| own.object).collect();
        let next = of.iter().max().map_or(0, |own| own + 1);
        let mut found = together(vec![own, together(way)]);
        let of = of.into_iter().chain(std::iter::repeat(next));
        found.all.iter_mut().zip(of).for_each(|(own, object)| own.object = object);
        found
    };
    let people = opening.people.as_deref();
    let around = Around { mounts: &mounts, people, ..Around::default() };
    let preferred = opening.names.preferred();
    let order = Order {
        name: file,
        starts: picks.sequence.or(opening.starts),
        preferred,
        around,
        parts: (*of != Of::Whole || picks != Picks::default()).then_some(&parts),
        random: &|| dice.roll(),
        side,
        flats: &flats,
        meshes: &meshes,
    };
    let made = does(&order)?;
    lines.extend(told.take());
    let mut known = HashSet::new();
    lines.retain(|own| known.insert(own.clone()));
    Ok((made, lines))
}

/// The bytes of such a file, for its triangles: its pictures are small.
pub fn as_exported(shelf: &Shelf, file: &str) -> Result<Vec<u8>, String> {
    let does = |order: &Order| made(&shelf.game, order, &AtomicBool::new(false), |_| ());
    Ok(ordered(shelf, file, (&Of::Whole, Picks::default()), Some(SMALL), does)?.0.0)
}

/// The same with larger pictures, and what is told of it.
#[cfg(test)]
pub fn object_exported(
    shelf: &Shelf,
    file: &str,
    side: u32,
) -> Result<(Vec<u8>, anno_export::Report), String> {
    let does = |order: &Order| made(&shelf.game, order, &AtomicBool::new(false), |_| ());
    Ok(ordered(shelf, file, (&Of::Whole, Picks::default()), Some(side), does)?.0)
}

/// The same of the objects of a scene, with what is told of it.
#[cfg(test)]
pub fn scene_exported(
    shelf: &Shelf,
    all: Vec<Stand>,
    streets: Tiles,
    side: u32,
) -> Result<(Vec<u8>, anno_export::Report), String> {
    let does = |order: &Order| made(&shelf.game, order, &AtomicBool::new(false), |_| ());
    Ok(ordered(shelf, SCENE, (&Of::Scene(all, streets), Picks::default()), Some(side), does)?.0)
}

/// Write that *of* the model *file* to *to*.
pub(super) fn exports(
    shelf: &Shelf,
    file: &str,
    of: (&Of, Picks),
    to: &Path,
    works: &Works,
) -> Result<End, String> {
    let told = |own: Progress| works.counts(own.done, own.all, "parts");
    let does = |order: &Order| write(&shelf.game, order, to, &works.stop, told);
    let (own, mut lines) = ordered(shelf, file, of, None, does)?;
    let is_partial = own.placed < own.all;
    let tells = is_partial || !lines.is_empty() || !own.left_out.is_empty();
    let how = if own.is_animated { "with its animation" } else { "without an animation" };
    lines.insert(0, format!("Exported to {}", to.display()));
    lines.insert(
        1,
        format!(
            "{} of {} parts, {} materials, {} pictures, {how}, {}",
            own.placed,
            own.all,
            own.materials,
            own.pictures,
            report::size(own.bytes as u64)
        ),
    );
    if !own.left_out.is_empty() {
        lines.push(String::new());
        lines.push("Not in the file:".into());
        lines.extend(own.left_out.iter().map(|own| format!("  {own}")));
    }
    let name = to.file_name().unwrap_or_default().to_string_lossy();
    Ok(End {
        details: format!(" · {name} · {} of {} parts", own.placed, own.all),
        lines,
        has_problems: is_partial,
        tells,
        stays: true,
        ..End::default()
    })
}

impl State {
    /// What of the object is on show: all of it, one model, or the scene.
    pub(super) fn on_show(&self) -> Of {
        if self.object.borrow().as_ref().is_some_and(|own| own.file == SCENE) {
            return Of::Scene(self.stands(), self.laid());
        }
        let plays = self.plays.borrow();
        let own = plays.picks.model.and_then(|own| plays.models.get(own));
        own.map_or(Of::Whole, |own| Of::Model(own.clone()))
    }

    /// The same for a file of what the picture shows: with its fields and wings, when they are seen,
    /// and a ground of Anno 117 as the area that it is shown as (`Shelf::model`).
    pub(super) fn on_picture(&self) -> Of {
        let of = self.on_show();
        if of != Of::Whole {
            return of;
        }
        let own = self.object.borrow().clone();
        let own = own.and_then(|own| Some((self.shelf_of(own.which)?, own.file)));
        let with = With::of(&self.now.get().wishes);
        let all = own.and_then(|(shelf, file)| {
            let area = shelf.catalogue.ground(&file);
            let area = area.and_then(|own| laid_ground::of(&shelf.game, own).ok());
            area.map(|own| own.0).or_else(|| farms::stands(&shelf, &file, with))
        });
        all.map_or(of, |all| Of::Scene(all, Tiles::new()))
    }

    /// What the user picked for it in the view: state, sequence, ship, detail level and ground.
    pub(super) fn picks_on_show(&self) -> Picks {
        // Keep temporary water connections and regional ground in the viewer.
        Picks { model: None, on_ground: false, preview: 0, ..self.plays.borrow().picks }
    }

    pub(super) fn exports_object(&self) {
        let Some(own) = self.object.borrow().clone() else {
            return self.say("Select an asset with a 3D model first.".into());
        };
        let file = own.file.to_lowercase();
        if !file.ends_with(".cfg") && !file.ends_with(".rdm") {
            return self.say("Select an asset with a 3D model first.".into());
        }
        if self.ready().is_none() {
            return;
        }
        let Some(shelf): Option<Arc<Shelf>> = self.shelf_of(own.which) else { return };
        let (of, picks) = (self.on_picture(), self.picks_on_show());
        let to = home(own.which).join(proposed(of.name(&own.file)));
        let window = self.window.get();
        // In the folder of the last time, as the Python window; "Save to" only the first time.
        let kind = ("Binary glTF", "glb");
        let to = dialog::save_where_last(window, "Export model as GLB", &to, kind.0, kind.1);
        let Some(to) = to else { return };
        if self.shelves_hold(&to) {
            return self.say("Choose a destination outside the game folder.".into());
        }
        self.extract.shows_files.set(false);
        let Some(folder) = to.parent().map(Path::to_path_buf) else { return };
        let name = format!("{EXPORT}{}", own.lead.name);
        let place = to.display().to_string();
        let line = match &of {
            Of::Whole => self.line_of("glb", &[&file, &place]),
            Of::Model(own) => self.line_of("glb", &[&file, &place, own]),
            Of::Scene(..) => String::new(), // it has no file yet
        };
        let work = move |works: &Works| exports(&shelf, &file, (&of, picks), &to, works);
        self.starts(&name, &line, Some((folder, Vec::new())), work);
    }
}

/// How the name of such a job begins.
pub(super) const EXPORT: &str = "export ";

/// Where the dialog begins: the folder for files of that game, or the one above when it is not
/// there yet.
fn home(which: Which) -> std::path::PathBuf {
    let usual = usual_folder(which);
    let own = usual.ancestors().find(|own| own.is_dir()).map(Path::to_path_buf);
    own.unwrap_or(usual)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two fields of Anno 1800 side by side have no fence between them in the file; far from each
    /// other each has its own all round. Nothing of that is in Anno 117.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn a_scene_has_one_fence_around_its_fields() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let owners = shelf.modules().unwrap();
            let (mut fewer, mut known) = (0, HashSet::new());
            for own in owners.all.iter().flat_map(|own| &own.modules) {
                let Some(cfg) = own.files.first().filter(|_| own.built.plaza > 0) else { continue };
                if !known.insert(cfg.clone()) {
                    continue;
                }
                let lines = RefCell::new(Vec::new());
                let many = |x: f64| {
                    let at = |x| Stand { cfg: cfg.clone(), x, ..Stand::default() };
                    // As `exports`: else people stand there by chance, and count as parts.
                    cast::draws_the_same(&shelf.game);
                    let of = Of::Scene(vec![at(0.0), at(x)], Tiles::new());
                    of.parts("", Picks::default(), &shelf, &lines).unwrap().all.len()
                };
                let (beside, apart) = (many(1.0), many(50.0));
                println!("  {cfg}: {beside} parts side by side, {apart} apart");
                assert!(beside <= apart, "{cfg}");
                fewer += usize::from(beside < apart);
            }
            println!("{:?}: {fewer} of {} fields share a fence", shelf.which(), known.len());
            assert_eq!(fewer > 0, shelf.which() == Which::Anno1800);
        }
    }
}
