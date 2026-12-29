//! The fine meshes of a model's cloth, and which of its pieces show one simulation together.
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::Arc;

use anno_cloth::mesh::Sheet;
use anno_cloth::strips::ORDER;
use anno_files::cfg::Place;
use anno_files::cloth::ropes::Ropes;
use anno_files::cloth::{Marks, Rules, Sheet as Says};
use anno_files::game::Game;
use anno_files::hurt::Hurt;
use anno_files::parts::{Kind, Part, Parts};
use anno_files::rdm::{self, Group, Mesh};
use anno_render::matrix::Matrix;

/// One mesh that is drawn.
#[derive(Clone)]
pub struct Piece {
    /// Its first corner in the model.
    pub first: u32,
    pub sheet: Arc<Sheet>,
    pub says: Says,
    pub stands: Place,
    /// Which simulation it shows: the number of the piece that has it, its own or another one.
    pub shows: usize,
    /// From its own space to where its corners are in the model: on a bone they stay in it.
    pub view: Matrix,
}

/// All of a model.
#[derive(Clone)]
pub struct Woven {
    pub rules: Rules,
    pub ropes: Option<Ropes>,
    /// `unit_scale::camera`; None: NOT FOUND, and every cloth stays as fine as near by.
    pub camera: Option<[f64; 2]>,
    /// How damaged it looks; None: NOT FOUND, and no cloth of it does.
    pub hurt: Option<Hurt>,
    pub pieces: Vec<Piece>,
}

/// A model file as it is drawn, and the sheet of each of its meshes that can move.
struct Cut {
    model: Rc<rdm::Model>,
    sheets: Vec<Option<Arc<Sheet>>>,
}

/// While a model is made.
pub struct Loom {
    woven: Woven,
    cuts: HashMap<String, Cut>,
    /// Of each part the one whose simulation it shows.
    leaders: Vec<usize>,
    /// The piece of each part and mesh.
    known: HashMap<(usize, usize), usize>,
}

/// Of each part the number of the one that steps for it. Both games give the pieces of an entry without
/// <UniqueSimulation> 1 a few simulations in turn (1800: 0x141e50bd0, 117: 0x142531780); all others have
/// their own.
fn leaders(all: &[Part], rules: &Rules) -> Vec<usize> {
    let mut rings: HashMap<(&str, usize), (Vec<usize>, usize)> = HashMap::new();
    let each = all.iter().enumerate().map(|(number, part)| {
        if !part.sheet.as_ref().is_some_and(|own| own.shares) || rules.shared == 0 {
            return number;
        }
        let (first, turn) = rings.entry((&part.cfg, part.entry)).or_default();
        if first.len() < rules.shared {
            first.push(number);
            return number;
        }
        *turn += 1;
        first[(*turn - 1) % first.len()]
    });
    each.collect()
}

/// The sheet of each mesh of *model*, split so often; None: it has no colours, or nothing of it is free.
fn sheets(model: &rdm::Model, limits: &[f64], own: (&Marks, u32)) -> Vec<Option<Arc<Sheet>>> {
    let each = model.meshes.iter().map(|mesh| {
        if mesh.colors.len() < mesh.positions.len() {
            return None;
        }
        let positions: Vec<_> = mesh.positions.iter().map(|own| own.map(f64::from)).collect();
        let triangles: Vec<[u32; 3]> = mesh.indices.as_chunks().0.to_vec();
        let own = Sheet::of(&positions, &triangles, &mesh.colors, limits, own);
        (own.pinned.len() < own.rest.len()).then(|| Arc::new(own))
    });
    each.collect()
}

impl Loom {
    /// For the cloth of the parts that *found* lists; None: there is none, or the numbers of its game
    /// were NOT FOUND, which is told, and it hangs still. *mesh*: reads the .rdm with that name.
    pub fn new(
        game: &Game,
        found: &Parts,
        mesh: &mut dyn FnMut(&str) -> Option<Rc<rdm::Model>>,
    ) -> Option<Self> {
        let is_cloth = |own: &&Part| own.kind == Kind::Cloth;
        found.all.iter().find(is_cloth)?;
        let Some(rules) = Rules::read(game) else {
            crate::journal::tells("NOT FOUND: the numbers of cloth in the exe; it hangs still");
            return None;
        };
        let ropes = Ropes::read(game);
        if ropes.is_none() {
            crate::journal::tells("NOT FOUND: the numbers of ropes in cloth.fx; none are drawn");
        }
        let leaders = leaders(&found.all, &rules);
        let names: BTreeSet<&str> =
            found.all.iter().filter(is_cloth).map(|own| &own.mesh[..]).collect();
        let models: Vec<_> = names.into_iter().filter_map(|own| Some((own, mesh(own)?))).collect();
        let limits = rules.limits();
        let own = (&rules.marks, rules.tears.most);
        // Each as fine as it may be when it is the only one near (0x141d8859d). What all together may
        // cost, and which of the coarser ones is stepped, `swings` minds in each step (0x141d865a5,
        // 0x14acd6350).
        let is_dear = |own: &Vec<Option<Arc<Sheet>>>, level: usize| {
            let edges: usize = own.iter().flatten().map(|own| own.edges.len()).sum();
            let passes = i64::from(rules.passes(level)) + rules.counts_more;
            level > 0 && edges * passes as usize > rules.most
        };
        let (mut fine, mut left) = (HashMap::new(), models.clone());
        for level in (0..=limits.len()).rev() {
            let now = Self::cut(&left, &limits[..level], own);
            fine.extend(now.into_iter().filter(|own| !is_dear(&own.1, level)));
            left.retain(|own| !fine.contains_key(own.0));
            if left.is_empty() {
                break;
            }
        }
        let cut = |(name, model): &(&str, Rc<rdm::Model>)| {
            let sheets = fine[name].clone();
            let meshes = model.meshes.iter().zip(&sheets);
            let meshes = meshes.map(|(mesh, sheet)| match sheet {
                Some(sheet) => drawn(mesh, sheet, ropes.is_some()),
                None => mesh.clone(),
            });
            let model = rdm::Model {
                meshes: meshes.collect(),
                materials: model.materials.clone(),
                skeleton: Vec::new(),
                is_skinned: false,
            };
            ((*name).to_owned(), Cut { model: Rc::new(model), sheets })
        };
        let cuts = models.iter().map(cut).collect();
        let camera = crate::unit_scale::camera(game).inspect_err(|own| {
            crate::journal::tells(&format!("{own}: how fine cloth is far away"))
        });
        let hurt = Hurt::read(game).inspect_err(|own| crate::journal::tells(own)).ok();
        let woven = Woven { rules, ropes, camera: camera.ok(), hurt, pieces: Vec::new() };
        Some(Self { woven, cuts, leaders, known: HashMap::new() })
    }

    /// The sheets of all *models*, on several cores.
    fn cut<'a>(
        models: &[(&'a str, Rc<rdm::Model>)],
        limits: &[f64],
        held: (&Marks, u32),
    ) -> HashMap<&'a str, Vec<Option<Arc<Sheet>>>> {
        let cores = std::thread::available_parallelism().map_or(1, |own| own.get().div_ceil(2));
        let all: Vec<(&str, &rdm::Model)> = models.iter().map(|own| (own.0, &*own.1)).collect();
        std::thread::scope(|scope| {
            let share = |own: &[(&'a str, &rdm::Model)]| -> Vec<_> {
                own.iter().map(|own| (own.0, sheets(own.1, limits, held))).collect()
            };
            let shares = all.chunks(all.len().div_ceil(cores).max(1));
            let works: Vec<_> = shares.map(|own| scope.spawn(move || share(own))).collect();
            works.into_iter().flat_map(|own| own.join().unwrap_or_default()).collect()
        })
    }

    /// The model file of a cloth as it is drawn.
    pub fn mesh(&self, name: &str) -> Option<Rc<rdm::Model>> {
        self.cuts.get(name).map(|own| own.model.clone())
    }

    /// The part with that *number* was put into the model from the corner *first* on. *view*: `Piece::view`.
    pub fn hangs(&mut self, number: usize, part: &Part, first: u32, view: &Matrix) {
        let (Some(cut), Some(says)) = (self.cuts.get(&part.mesh), &part.sheet) else { return };
        let mut first = first;
        for (at, (mesh, sheet)) in cut.model.meshes.iter().zip(&cut.sheets).enumerate() {
            if let Some(sheet) = sheet {
                let own = self.woven.pieces.len();
                self.known.insert((number, at), own);
                // Who steps for it comes before it, unless it is not drawn.
                let shows = self.known.get(&(self.leaders[number], at)).copied().unwrap_or(own);
                let shows = Some(shows).filter(|&own| {
                    self.woven.pieces.get(own).is_none_or(|own| Arc::ptr_eq(&own.sheet, sheet))
                });
                says.left_out.iter().for_each(|own| crate::journal::tells(own));
                self.woven.pieces.push(Piece {
                    first,
                    sheet: sheet.clone(),
                    says: Says::clone(says),
                    stands: part.place,
                    shows: shows.unwrap_or(own),
                    view: *view,
                });
            }
            first += mesh.positions.len() as u32;
        }
    }

    pub fn ends(self) -> Option<Woven> {
        (!self.woven.pieces.is_empty()).then_some(self.woven)
    }
}

fn halfway<const N: usize>(all: &mut Vec<[f32; N]>, [a, b]: [u32; 2]) {
    if let (Some(a), Some(b)) = (all.get(a as usize).copied(), all.get(b as usize).copied()) {
        all.push(std::array::from_fn(|at| (a[at] + b[at]) * 0.5));
    }
}

/// *mesh* as *sheet* splits it: behind its own corners the new ones, and behind those four for each
/// piece of a rope. The triangles stay in the groups of their materials.
fn drawn(mesh: &Mesh, sheet: &Sheet, has_ropes: bool) -> Mesh {
    let mut own = Mesh {
        name: mesh.name.clone(),
        positions: mesh.positions.clone(),
        normals: mesh.normals.clone(),
        uvs: mesh.uvs.clone(),
        second_uvs: mesh.second_uvs.clone(),
        colors: mesh.colors.clone(),
        ..Mesh::default()
    };
    for &blend in &sheet.blends {
        halfway(&mut own.positions, blend);
        halfway(&mut own.normals, blend);
        halfway(&mut own.uvs, blend);
        halfway(&mut own.second_uvs, blend);
        // They say how much a corner goes with the ground.
        let [a, b] = blend.map(|at| own.colors.get(at as usize).copied());
        if let (Some(a), Some(b)) = (a, b) {
            own.colors.push(std::array::from_fn(|at| a[at].midpoint(b[at])));
        }
    }
    let ropes = own.positions.len() as u32;
    for &([a, b], _) in &sheet.ropes {
        for end in [a, a, b, b] {
            own.positions.extend_from_within(end as usize..=end as usize);
            if own.normals.len() > end as usize {
                own.normals.extend_from_within(end as usize..=end as usize);
            }
            if own.uvs.len() > end as usize {
                own.uvs.extend_from_within(end as usize..=end as usize);
            }
            if own.second_uvs.len() > end as usize {
                own.second_uvs.extend_from_within(end as usize..=end as usize);
            }
            own.colors.extend_from_within(end as usize..=end as usize);
        }
    }
    for group in &mesh.groups {
        let is_own =
            |triangle: u32| (group.first / 3..(group.first + group.count) / 3).contains(&triangle);
        let first = own.indices.len() as u32;
        let triangles = sheet.triangles.iter().filter(|own| is_own(own.1));
        own.indices.extend(triangles.flat_map(|own| own.0));
        if has_ropes {
            let strips = sheet.ropes.iter().enumerate().filter(|(_, own)| is_own(own.1));
            own.indices.extend(
                strips.flat_map(|(at, _)| ORDER.map(|corner| ropes + 4 * at as u32 + corner)),
            );
        }
        let count = own.indices.len() as u32 - first;
        own.groups.push(Group { material: group.material, first, count });
    }
    own
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::parts::{Wish, with_mounts};
    use anno_files::sequence::Play;

    /// ANNO_GAMES: whose cloth is not as fine near by as each piece of it is in the game.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn whose_cloth_is_coarser() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(std::path::Path::new(folder)).unwrap();
            let is_cloth = |own: &&str| {
                let text = || game.bytes(own).unwrap_or_default().to_ascii_lowercase();
                own.ends_with(".cfg") && text().windows(7).any(|own| own == b">cloth<")
            };
            let files: Vec<&str> =
                game.names().filter(|own| own.starts_with("data/")).filter(is_cloth).collect();
            let (mut all, mut coarse, mut sums) = (0, Vec::new(), (0, 0.0_f64, 0));
            for &file in &files {
                let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
                let found = with_mounts(file, &[], &wish, &game);
                let mut mesh =
                    |name: &str| rdm::read(&game.bytes(name).ok()?, false).ok().map(Rc::new);
                let begun = std::time::Instant::now();
                let Some(own) = Loom::new(&game, &found, &mut mesh) else { continue };
                all += 1;
                let sheets = || own.cuts.values().flat_map(|own| own.sheets.iter().flatten());
                let level = sheets().map(|own| own.level).min().unwrap_or(0);
                let pieces = found.all.iter().filter(|own| own.kind == Kind::Cloth).count();
                let edges: usize = sheets().map(|own| own.edges.len()).sum();
                let corners: usize = sheets().map(|own| own.rest.len()).sum();
                (sums.0, sums.1) = (sums.0 + edges, sums.1.max(begun.elapsed().as_secs_f64()));
                sums.2 = sums.2.max(corners);
                if level < own.woven.rules.limits().len() {
                    coarse.push((level, pieces, begun.elapsed().as_secs_f64(), file));
                }
            }
            coarse.sort_by(|a, b| a.0.cmp(&b.0));
            println!(
                "COARSER {:?}: {} of {all}; edges, longest s, most corners {sums:.2?}",
                game.which,
                coarse.len()
            );
            coarse.iter().for_each(|own| {
                println!("COARSER level {} pieces {} {:.2} s {}", own.0, own.1, own.2, own.3)
            });
        }
    }
}
