//! A scene that was saved in Blender: which object of which game it is, and its .glb as a model for
//! the window (`open_blender_project` of app/anno_asset_browser.py).
mod changes;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;

use anno_export::jpeg;
use anno_export::opened::{self, Look, Saved};
use anno_files::casters::Casts;
use anno_files::json::Json;
use anno_files::material::{Alpha, Material};
use anno_files::surface::Surface;
use anno_render::unpacked::{Pixels, as_file};

use crate::desk::as_exported;
use crate::model::Model;
use crate::shelf::Shelf;

pub use changes::{Diff, summary};

const ABOUT: &str = ".anno-project.json";
const LARGEST: u32 = 2048; // pixels of a side; a larger picture is made smaller
const MOST_CHANGES: usize = 200; // materials that are listed

/// What the file beside a saved scene says of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Project {
    pub blend: PathBuf,
    pub glb: PathBuf,
    /// "1800" or "117"; "": it is not known.
    pub game: String,
    /// The object that it was made of, by its name in the archives; "": not known.
    pub source: String,
    pub saves: String,
    pub saved_at: String,
    /// Why nothing is known of it; "": all is well.
    pub warning: String,
}

impl Project {
    /// *path*: its .blend, its .glb or the file beside them.
    pub fn of(path: &Path) -> Self {
        let whole = path.to_string_lossy();
        let stem = match whole.strip_suffix(ABOUT) {
            Some(own) => own.to_owned(),
            None => path.with_extension("").to_string_lossy().into_owned(),
        };
        let mut own = Self {
            blend: format!("{stem}.blend").into(),
            glb: format!("{stem}.glb").into(),
            saves: "?".into(),
            saved_at: "?".into(),
            ..Self::default()
        };
        let Ok(text) = fs::read_to_string(format!("{stem}{ABOUT}")) else { return own };
        let Some(about @ Json::Object(_)) = Json::read(&text) else {
            own.warning = format!(
                "{} is unreadable — game check and saved GLB name skipped",
                Path::new(&format!("{stem}{ABOUT}")).file_name().unwrap_or_default().display()
            );
            return own;
        };
        let told = |name: &str| match about.get(name)? {
            Json::Text(own) => Some(own.clone()).filter(|own| !own.is_empty()),
            Json::Number(own) => Some(own.to_string()),
            _ => None,
        };
        own.game = told("game").unwrap_or_default();
        own.source = told("source").unwrap_or_default().to_lowercase();
        own.saves = told("saves").unwrap_or(own.saves);
        own.saved_at = told("saved_at").unwrap_or(own.saved_at);
        if let (Some(name), Some(folder)) = (told("glb"), path.parent()) {
            own.glb = folder.join(name);
        }
        own
    }

    pub fn name(&self) -> String {
        self.blend.file_name().unwrap_or_default().to_string_lossy().into_owned()
    }

    fn note(&self) -> String {
        format!(
            "Blender project · {} save(s) · last {} · Open in Blender reopens {}",
            self.saves,
            self.saved_at,
            self.name()
        )
    }
}

/// Whether that *file* is one of these, and none of the games'.
pub fn is_saved(file: &str) -> bool {
    file.to_lowercase().ends_with(".glb")
}

/// The pictures as the renderer takes them: each once for each way in which it is wanted.
struct Pictures<'a> {
    unpacked: &'a [Option<Pixels>],
    made: HashMap<String, Vec<u8>>,
}

impl Pictures<'_> {
    fn get(&self, number: Option<usize>) -> Option<&Pixels> {
        self.unpacked.get(number?)?.as_ref()
    }

    fn add(&mut self, name: String, make: impl FnOnce(&Self) -> Option<Vec<u8>>) -> Option<String> {
        if !self.made.contains_key(&name) {
            let own = make(self)?;
            self.made.insert(name.clone(), own);
        }
        Some(name)
    }

    /// glTF has the roughness and the metal in one picture; the shaders want the gloss in the alpha
    /// of the normal map, the metal in the red of a picture of its own and the shade in its alpha.
    fn material(&mut self, own: &Look) -> Material {
        let color = |all: &Self| {
            let own = all.get(own.diffuse)?;
            Some(as_file(own.across as u32, own.down as u32, own.own.as_flattened()))
        };
        let number = |own: Option<usize>| own.map_or("none".into(), |own| own.to_string());
        let diffuse =
            own.diffuse.and_then(|number| self.add(format!("saved/{number} color"), color));
        let name = format!("saved/{} {}", number(own.normal), number(own.rough));
        let normal = |all: &Self| {
            let (normal, rough) = (all.get(own.normal), all.get(own.rough));
            let size = normal.or(rough)?;
            let bare = (255.0 * (1.0 - own.roughness.clamp(0.0, 1.0))).round() as u8;
            Some(made(size, |place| {
                let [x, y, ..] = normal.map_or([128, 128, 0, 0], |own| own.at(place));
                let y = if own.is_green_up { u8::MAX - y } else { y };
                [x, y, 0, rough.map_or(bare, |own| u8::MAX - own.at(place)[1])]
            }))
        };
        let normal = self.add(format!("{name} normal"), normal);
        let metal = |all: &Self| {
            let own = all.get(own.rough)?;
            Some(made(own, |place| {
                let [shade, _, metal, _] = own.at(place);
                [metal, 0, 0, shade]
            }))
        };
        Material {
            name: own.name.clone(),
            diffuse,
            normal,
            metallic: self.add(format!("{name} metal"), metal),
            color: own.color,
            opacity: own.opacity,
            alpha: own.alpha,
            casts: casts(own.alpha),
            is_double_sided: own.is_double_sided,
            surface: Surface {
                gloss_factor: Some(1.0),
                bare_gloss: 1.0 - own.roughness.clamp(0.0, 1.0),
                has_highlights: true,
                reflects: true,
                ..Surface::default()
            },
            ..Material::default()
        }
    }
}

/// What a file of Blender says of its shadow: it has holes where the material has them.
fn casts(alpha: Alpha) -> Casts {
    let limit = if let Alpha::Mask(own) = alpha { own } else { 0.0 };
    Casts { sun: alpha != Alpha::Blend, lamps: alpha != Alpha::Blend, limits: [limit; 2] }
}

/// A picture as large as *size*; *one*: the pixel at a place of the texture.
fn made(size: &Pixels, one: impl Fn([f64; 2]) -> [u8; 4]) -> Vec<u8> {
    let (across, down) = (size.across, size.down);
    let middle = |at: usize, side: usize| (at as f64 + 0.5) / side as f64;
    let pixels: Vec<[u8; 4]> = (0..across * down)
        .map(|own| one([middle(own % across, across), middle(own / across, down)]))
        .collect();
    as_file(across as u32, down as u32, pixels.as_flattened())
}

/// A few at a time: unpacked they are large.
fn unpacked(own: &Saved) -> Vec<Option<Pixels>> {
    let one = |file: &Vec<u8>| {
        let read = jpeg::unpacked(file);
        let (across, down, pixels) =
            read.inspect_err(|why| crate::journal::tells(&format!("NOT DRAWN: {why}"))).ok()?;
        Pixels::read(&as_file(across, down, &pixels), LARGEST)
    };
    let mut found = Vec::new();
    for some in own.pictures.chunks(8) {
        found.extend(thread::scope(|own| {
            let all: Vec<_> = some.iter().map(|file| own.spawn(move || one(file))).collect();
            all.into_iter().map(|own| own.join().ok().flatten()).collect::<Vec<_>>()
        }));
    }
    found
}

/// The saved scene as a model, in the light of the object that it was made of.
pub fn model(shelf: &Shelf, file: &str) -> Result<Model, String> {
    let project = Project::of(Path::new(file));
    let bytes = fs::read(file).map_err(|why| format!("{file}: {why}"))?;
    let saved = opened::read(&bytes)?;
    drop(bytes);
    saved.problems.iter().for_each(|own| crate::journal::tells(&format!("NOT DRAWN: {own}")));
    let pixels = unpacked(&saved);
    let mut pictures = Pictures { unpacked: &pixels, made: HashMap::new() };
    let looks = saved.looks.iter().map(|own| pictures.material(own)).collect();
    let mut own = Model::of_saved(&shelf.game, file, &saved.pieces, looks, pictures.made)?;
    own.plays.summary += &format!("  |  {}", project.note());
    Ok(own)
}

/// What was changed in it, against the object that it was made of.
pub fn compared(shelf: &Shelf, file: &str) -> Result<Vec<String>, String> {
    let project = Project::of(Path::new(file));
    if !project.source.ends_with(".cfg") {
        return Err("it is not known which object this was made of".into());
    }
    let read = fs::read(file).map_err(|why| format!("{file}: {why}"))?;
    // As Blender got it: people and machines stand in it as in the saved scene.
    let original = opened::read(&as_exported(shelf, &project.source)?)?;
    let edited = opened::read(&read)?;
    Ok(summary(&Diff::of(&original, &edited), MOST_CHANGES))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_beside_a_scene_is_read() {
        let folder = std::env::temp_dir().join(format!("anno-project-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let text =
            r#"{"game":"117","source":"data/A.cfg","glb":"b.glb","saves":3,"saved_at":"now"}"#;
        fs::write(folder.join("a.anno-project.json"), text).unwrap();
        fs::write(folder.join("c.anno-project.json"), "[1]").unwrap();
        let own = Project::of(&folder.join("a.anno-project.json"));
        assert_eq!(own, Project::of(&folder.join("a.blend")));
        assert_eq!((own.glb.clone(), own.source.as_str()), (folder.join("b.glb"), "data/a.cfg"));
        assert!(own.note().starts_with("Blender project · 3 save(s) · last now"));
        assert!(Project::of(&folder.join("c.blend")).warning.contains("unreadable"));
        assert_eq!(Project::of(&folder.join("d.blend")).glb, folder.join("d.glb"));
        fs::remove_dir_all(folder).unwrap();
    }

    /// How far a piece reaches, and the name of its look.
    type Reach = ([f64; 3], [f64; 3]);

    fn reaches(file: &[u8], place: &anno_files::skeleton::Matrix) -> Vec<Reach> {
        let own = opened::read(file).unwrap();
        assert!(own.problems.is_empty(), "{:?}", own.problems);
        let one = |(at, mesh): &(anno_files::skeleton::Matrix, anno_files::rdm::Mesh)| {
            let at = anno_render::matrix::times(place, at);
            let mut own = ([f64::MAX; 3], [f64::MIN; 3]);
            for corner in &mesh.positions {
                let corner = anno_render::matrix::moved(&at, corner.map(f64::from));
                for (axis, corner) in corner.into_iter().take(3).enumerate() {
                    own.0[axis] = own.0[axis].min(corner);
                    own.1[axis] = own.1[axis].max(corner);
                }
            }
            own
        };
        own.pieces.iter().map(one).collect()
    }

    /// Each object of a chain stands in the file of the whole scene as in a file of its own, only elsewhere. Read back
    /// as every program reads a .glb: of what bones hold, the place of its node counts nothing.
    #[test]
    #[ignore = "needs Anno 1800 (ANNO_GAME), the name of a chain (ANNO_CHAIN) and a file to write (ANNO_GLB)"]
    fn a_scene_has_its_objects_as_they_are_alone() {
        let shelf = Shelf::read(std::env::var("ANNO_GAME").unwrap().as_ref()).unwrap();
        let chains = anno_files::whole_chain::Chains::read(&shelf.game).unwrap();
        let named = std::env::var("ANNO_CHAIN").unwrap();
        let chain = chains.all().into_iter().find(|own| own.name.eq_ignore_ascii_case(&named));
        let chain = chain.expect("no such chain").guid;
        println!("the chain {chain}");
        let own = crate::chain_scene::with_carts(&shelf, &chains, chain, Default::default());
        let stands = own.unwrap().stands;
        let none = Default::default();
        let (file, report) =
            crate::desk::scene_exported(&shelf, stands.clone(), none, 512).unwrap();
        report.left_out.iter().for_each(|own| println!("  NOT IN THE FILE: {own}"));
        fs::write(std::env::var("ANNO_GLB").unwrap(), &file).unwrap();
        let mut scene = reaches(&file, &anno_files::skeleton::UNMOVED);
        let all = scene.len();
        let mut lost = 0;
        for at in &stands {
            // The file has its sides changed: so has the place in it.
            let mut place = at.place().matrix();
            for (number, own) in place.iter_mut().enumerate() {
                let is_side = (number / 4 == 0) != (number % 4 == 0);
                *own *= if is_side { -1.0 } else { 1.0 };
            }
            let alone = reaches(&as_exported(&shelf, &at.cfg).unwrap(), &place);
            let mut here = 0;
            for own in &alone {
                let far = |other: &Reach| {
                    let ends = own.0.iter().chain(&own.1).zip(other.0.iter().chain(&other.1));
                    ends.map(|(a, b)| (a - b).abs()).fold(0.0, f64::max)
                };
                let near =
                    (0..scene.len()).min_by(|a, b| far(&scene[*a]).total_cmp(&far(&scene[*b])));
                match near.filter(|own| far(&scene[*own]) < 0.01) {
                    Some(own) => drop(scene.swap_remove(own)),
                    None => {
                        here += 1;
                        let far = near.map(|own| far(&scene[own]));
                        println!("  NOT THE SAME: {own:.2?}, the nearest is {far:.2?} off");
                    }
                }
            }
            println!("{}: {here} of {} pieces are not the same", at.cfg, alone.len());
            lost += here;
        }
        println!(
            "{all} pieces in the scene, {} of them nobody has alone, {lost} lost",
            scene.len()
        );
        scene.iter().for_each(|own| println!("  ONLY THERE: {own:.2?}"));
    }

    /// A street with a bend beside a building: every piece of it is in the file, where the picture has it, and the
    /// building is as it is without a street.
    #[test]
    #[ignore = "needs both games (ANNO_GAMES), a folder to write to (ANNO_GLB)"]
    fn a_scene_has_its_streets() {
        use anno_files::game::Which;
        use anno_files::scene::Stand;
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let (street, house) = match shelf.which() {
                Which::Anno1800 => (1000178, "bakery_01.cfg"),
                Which::Anno117 => {
                    let own = crate::streets::Streets::read(&shelf.game).unwrap();
                    let crate::streets::Streets::Anno117(own) = own else { panic!() };
                    (own.all()[0], "bakery_01.cfg")
                }
            };
            let files = shelf.catalogue.things.iter().flat_map(|own| &own.files);
            let mut files = files.filter(|own| own.contains("/buildings/"));
            let first = files.clone().next().unwrap().clone();
            let cfg = files.find(|own| own.ends_with(house)).cloned().unwrap_or(first);
            let stands = vec![Stand { cfg, x: 12.0, ..Stand::default() }];
            let along = (0..8).map(|own| ([4 * own + 2, 2], street));
            let up = (1..6).map(|own| ([30, 4 * own + 2], street));
            let tiles: crate::streets::Tiles = along.chain(up).collect();
            let made = |tiles| crate::desk::scene_exported(&shelf, stands.clone(), tiles, 512);
            let (file, report) = made(tiles.clone()).unwrap();
            report.left_out.iter().for_each(|own| println!("  NOT IN THE FILE: {own}"));
            let to = std::env::var("ANNO_GLB").unwrap();
            fs::write(format!("{to}/street_{:?}.glb", shelf.which()), &file).unwrap();
            let unmoved = anno_files::skeleton::UNMOVED;
            let mut scene = reaches(&file, &unmoved);
            let far = |a: &Reach, b: &Reach| {
                let ends = a.0.iter().chain(&a.1).zip(b.0.iter().chain(&b.1));
                ends.map(|(a, b)| (a - b).abs()).fold(0.0, f64::max)
            };
            let mut worst = 0.0_f64;
            let nearest = |scene: &[Reach], wanted: &Reach| {
                scene.iter().map(|own| far(own, wanted)).fold(f64::INFINITY, f64::min)
            };
            let mut takes = |scene: &mut Vec<Reach>, wanted: &Reach, name: &str| {
                let near = (0..scene.len())
                    .min_by(|a, b| far(&scene[*a], wanted).total_cmp(&far(&scene[*b], wanted)));
                let near = near.unwrap_or_else(|| panic!("{name}: no piece is left for it"));
                let off = far(&scene[near], wanted);
                assert!(off < 0.02, "{name}: {wanted:.2?} is {off} off");
                worst = worst.max(off);
                scene.swap_remove(near);
            };
            let alone = reaches(&made(Default::default()).unwrap().0, &unmoved);
            alone.iter().for_each(|own| takes(&mut scene, own, "the building"));
            let laid = shelf.lays_streets(&tiles).unwrap();
            assert!(laid.notes.is_empty(), "{:?}", laid.notes);
            for own in &laid.flats {
                // The sides are changed in the file as in the picture: the tiles as the scene has them.
                let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
                for at in &own.mesh.meshes[0].positions {
                    for axis in 0..3 {
                        let side = if axis == 0 { -1.0 } else { 1.0 };
                        let at = side * f64::from(at[axis]) * own.scale[axis];
                        (low[axis], high[axis]) = (low[axis].min(at), high[axis].max(at));
                    }
                }
                let ends = [low[0], high[0], low[2], high[2]];
                let off = ends.iter().zip([0.0, 8.0, 0.0, 6.0]).map(|(a, b)| (a - b).abs());
                assert!(off.fold(0.0, f64::max) < 1e-5, "{ends:?}");
                takes(&mut scene, &(low, high), "the picture of the street");
            }
            for own in &laid.stands {
                let mut place = own.place.matrix();
                for (number, own) in place.iter_mut().enumerate() {
                    let is_side = (number / 4 == 0) != (number % 4 == 0);
                    *own *= if is_side { -1.0 } else { 1.0 };
                }
                let Ok(one) = as_exported(&shelf, &own.cfg) else {
                    println!("  {}: nothing to see alone", own.cfg);
                    continue;
                };
                reaches(&one, &place).iter().for_each(|piece| takes(&mut scene, piece, &own.cfg));
            }
            let (mut bent, mut stiff) = (0, 0);
            for (cfg, bend) in &laid.bends {
                let Ok(one) = as_exported(&shelf, cfg) else { continue };
                for (at, mesh) in &opened::read(&one).unwrap().pieces {
                    // As the file has it, straight; its sides are changed back for the curve.
                    let all: Vec<[f64; 3]> = mesh
                        .positions
                        .iter()
                        .map(|own| {
                            let own = anno_render::matrix::moved(at, own.map(f64::from));
                            [-own[0], own[1], own[2]]
                        })
                        .collect();
                    let around = |all: &mut dyn Iterator<Item = [f64; 3]>| {
                        let mut own = ([f64::MAX; 3], [f64::MIN; 3]);
                        for [x, y, z] in all {
                            for (axis, at) in [-x, y, z].into_iter().enumerate() {
                                (own.0[axis], own.1[axis]) =
                                    (own.0[axis].min(at), own.1[axis].max(at));
                            }
                        }
                        own
                    };
                    let along = around(&mut all.iter().map(|own| bend.place(*own)));
                    // A decal stays flat and square, and stands where its middle lies.
                    let whole = around(&mut all.iter().copied());
                    let [x, y, z] = [0, 1, 2].map(|own| (whole.0[own] + whole.1[own]) / 2.0);
                    let middle = bend.place([-x, y, z]);
                    let as_it_is = around(&mut all.iter().map(|own| {
                        let own = bend.turned([own[0] + x, own[1] - y, own[2] - z], z);
                        [0, 1, 2].map(|axis| own[axis] + middle[axis])
                    }));
                    if nearest(&scene, &along) < 0.02 {
                        bent += 1;
                        takes(&mut scene, &along, cfg);
                    } else {
                        stiff += 1;
                        takes(&mut scene, &as_it_is, cfg);
                    }
                }
            }
            println!("  {} bends: {bent} pieces bent, {stiff} decals", laid.bends.len());
            assert_eq!(bent > 0, shelf.which() == Which::Anno117);
            let (flat, stand) = (laid.flats.len(), laid.stands.len());
            println!(
                "{:?}: {} pieces of the building, {flat} pictures and {stand} files of the street, \
                 {} pieces left over, worst {worst:.4}",
                shelf.which(),
                alone.len(),
                scene.len()
            );
            assert!(scene.is_empty(), "{scene:.2?}");
        }
    }
}
