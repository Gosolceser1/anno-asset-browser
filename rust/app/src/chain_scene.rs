//! A whole production chain on the ground: as many of each building as feed the next, by the goods
//! in a minute (`anno_files::whole_chain`), and each with what is built for it: as the game itself
//! ships that arrangement (`fields`), else as many as the game lets a player build. Who delivers
//! stands behind who takes it, the last building in front.
//!
//! Where they stand to each other is ours: no file of the games has such a place. The count is that
//! of the game with everything at 100 %; of a share of a building a whole one stands here.
use anno_files::markers::{BUILDS, Markers};
use anno_files::scene::Stand;
use anno_files::whole_chain::{Chain, Chains, Stage};

use crate::fields::Farm;
use crate::model::Model;
use crate::plays::Picks;
use crate::shelf::Shelf;

/// Metres between two buildings of a kind, and the road between two kinds. A tile has one.
const BETWEEN: f64 = 1.0;
const ROAD: f64 = 3.0;
/// Half of what an object takes that says no ground of its own.
const HALF: f64 = 2.0;
/// A share smaller than that is only rounding.
const LITTLE: f64 = 1e-6;

/// The lowest and highest x and z of what stands there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ground {
    x: [f64; 2],
    z: [f64; 2],
}

impl Ground {
    const NONE: Self =
        Self { x: [f64::INFINITY, f64::NEG_INFINITY], z: [f64::INFINITY, f64::NEG_INFINITY] };

    fn with(self, [x, z]: [f64; 2]) -> Self {
        let wider = |[low, high]: [f64; 2], own: f64| [low.min(own), high.max(own)];
        Self { x: wider(self.x, x), z: wider(self.z, z) }
    }

    /// That of an object, by its outlines of that *kind* or by all. None: it has none.
    fn of(markers: &Markers, kind: Option<&str>, stand: &Stand) -> Option<Self> {
        let outlines = markers.outlines.iter().filter(|own| kind.is_none_or(|kind| kind == own.0));
        let (sin, cos) = stand.turn.to_radians().sin_cos();
        let points = outlines.flat_map(|own| &own.1).map(|&[x, z]| {
            let x = -x; // the picture is mirrored (`Stand::place`)
            [stand.x + x * cos + z * sin, stand.z - x * sin + z * cos]
        });
        let found = points.fold(Self::NONE, Self::with);
        (found != Self::NONE).then_some(found)
    }

    /// That of all these together.
    fn of_all(all: &[Stand], shelf: &Shelf) -> Self {
        let mut known = std::collections::HashMap::new();
        all.iter().fold(Self::NONE, |found, own| {
            let read = || Markers::read(&own.cfg, &shelf.game);
            let markers: &Markers = known.entry(&own.cfg).or_insert_with(read);
            let one = Self::of(markers, None, own).unwrap_or(Self {
                x: [own.x - HALF, own.x + HALF],
                z: [own.z - HALF, own.z + HALF],
            });
            found.with([one.x[0], one.z[0]]).with([one.x[1], one.z[1]])
        })
    }

    fn size(&self) -> [f64; 2] {
        [self.x[1] - self.x[0], self.z[1] - self.z[0]]
    }
}

/// How many stand there for *many* that are needed.
fn whole(many: Option<f64>) -> usize {
    many.map_or(1, |own| ((own - LITTLE).ceil() as usize).max(1))
}

/// So many beside each other of *many* that are as large: a block about as deep as it is wide.
fn columns(many: usize, [wide, deep]: [f64; 2]) -> usize {
    let columns = (many as f64 * deep / wide).sqrt().ceil() as usize;
    columns.clamp(1, many.max(1))
}

/// All of one kind: what one consists of, how many steps before the end, how many there are, and
/// the place of the kind that takes what they make.
struct Kind {
    one: Vec<Stand>,
    ground: Ground,
    steps: usize,
    many: usize,
    next: Option<usize>,
}

impl Kind {
    fn columns(&self) -> usize {
        columns(self.many, self.ground.size().map(|own| own + BETWEEN))
    }

    fn size(&self) -> [f64; 2] {
        let columns = self.columns();
        let [wide, deep] = self.ground.size();
        let long = |one: f64, many: usize| (one + BETWEEN) * many as f64 - BETWEEN;
        [long(wide, columns), long(deep, self.many.div_ceil(columns))]
    }

    /// Those that stand from *x* and *z* on.
    fn put(&self, [x, z]: [f64; 2]) -> Vec<Vec<Stand>> {
        let ([wide, deep], columns) = (self.ground.size().map(|own| own + BETWEEN), self.columns());
        let each = (0..self.many).map(|number| {
            let left = x - self.ground.x[0] + wide * (number % columns) as f64;
            let back = z - self.ground.z[0] + deep * (number / columns) as f64;
            let moved = |own: &Stand| Stand { x: own.x + left, z: own.z + back, ..own.clone() };
            self.one.iter().map(moved).collect()
        });
        each.collect()
    }
}

/// Where each building of all *kinds* stands, in their order, who delivers before who takes: a row
/// for each step, the last building in front, everyone straight behind the customer.
fn rows(kinds: &[Kind]) -> Vec<Vec<Vec<Stand>>> {
    // So wide is each with all who deliver to it.
    let mut behind = vec![0.0_f64; kinds.len()];
    let mut wide = vec![0.0_f64; kinds.len()];
    for (place, own) in kinds.iter().enumerate() {
        wide[place] = own.size()[0].max(behind[place] - ROAD);
        if let Some(next) = own.next {
            behind[next] += wide[place] + ROAD;
        }
    }
    let ends = || (0..kinds.len()).filter(|own| kinds[*own].next.is_none());
    let all: f64 = ends().map(|own| wide[own] + ROAD).sum::<f64>() - ROAD;
    let mut middle = vec![0.0; kinds.len()];
    let mut left = -all / 2.0;
    for own in ends() {
        middle[own] = left + wide[own] / 2.0;
        left += wide[own] + ROAD;
    }
    for to in (0..kinds.len()).rev() {
        let mut left = middle[to] - (behind[to] - ROAD) / 2.0;
        for own in (0..to).filter(|own| kinds[*own].next == Some(to)) {
            middle[own] = left + wide[own] / 2.0;
            left += wide[own] + ROAD;
        }
    }
    let deep = |steps: usize| {
        let row = kinds.iter().filter(|own| own.steps == steps);
        row.map(|own| own.size()[1]).fold(0.0, f64::max)
    };
    let most = kinds.iter().map(|own| own.steps).max().unwrap_or(0);
    let all: f64 = (0..=most).map(|steps| deep(steps) + ROAD).sum::<f64>() - ROAD;
    let put = |(own, middle): (&Kind, f64)| {
        // Each stands at the road to its customer.
        let front = all / 2.0 - (0..own.steps).map(|steps| deep(steps) + ROAD).sum::<f64>();
        let [wide, deep] = own.size();
        own.put([middle - wide / 2.0, front - deep])
    };
    kinds.iter().zip(middle).map(put).collect()
}

/// So many of a module behind the building that takes that *ground*, side by side. *files*: its
/// looks, by turns.
fn block(ground: &mut Ground, module: &Ground, files: &[String], many: usize) -> Vec<Stand> {
    let [wide, deep] = module.size();
    let columns = columns(many, [wide, deep]);
    let rows = many.div_ceil(columns);
    let left = (ground.x[0] + ground.x[1] - wide * columns as f64) / 2.0;
    let back = ground.z[0] - deep * rows as f64;
    *ground = ground.with([left, back]).with([left + wide * columns as f64, ground.z[1]]);
    let one = |number: usize| Stand {
        cfg: files[number % files.len()].clone(),
        x: left - module.x[0] + wide * (number % columns) as f64,
        z: back - module.z[0] + deep * (rows - 1 - number / columns) as f64,
        turn: 0.0,
    };
    (0..many).map(one).collect()
}

/// One building with what is built for it, and what is to be said of that.
fn furnished(shelf: &Shelf, guid: i64, look: &str) -> Result<(Vec<Stand>, Vec<String>), String> {
    let owners = shelf.modules()?;
    if let Some(own) = Farm::of(&shelf.game, owners, &shelf.layouts, look) {
        let lacks = own.lacks.iter().map(|own| format!("NOT DRAWN: {own}"));
        let from = format!("{} modules, arranged as in {}", own.stands.len() - 1, own.from);
        return Ok((own.stands, std::iter::once(from).chain(lacks).collect()));
    }
    let mut stands = vec![Stand { cfg: look.into(), ..Stand::default() }];
    let mut said = Vec::new();
    let mut ground = Ground::of_all(&stands, shelf);
    for (limit, modules) in owners.numbered(guid).map(|own| own.by_limit()).unwrap_or_default() {
        // What is added once is a choice of the player: a tractor, a silo.
        let Some(module) = modules.into_iter().find(|own| !own.is_added) else { continue };
        let name = &module.name;
        let own = Stand::default();
        let taken = module.files.first().filter(|_| module.folder.is_none());
        let taken = taken.map(|own| Markers::read(own, &shelf.game));
        let taken = taken.and_then(|markers| Ground::of(&markers, Some(BUILDS), &own));
        let taken = taken.filter(|own| own.size().iter().all(|own| *own > 0.0));
        let (Some(taken), Some(many)) = (taken, limit) else {
            said.push(format!("NOT DRAWN: {name}: no ground, no file or no number of its own"));
            continue;
        };
        said.push(format!("{many} x {name}, the most that the game allows; their places are ours"));
        stands.extend(block(&mut ground, &taken, &module.files, many as usize));
    }
    Ok((stands, said))
}

/// The buildings of the *chain* that have a file, and what is to be said of all.
fn kinds(shelf: &Shelf, chain: &Chain) -> Result<(Vec<Kind>, Vec<String>), String> {
    let (mut found, mut said) = (Vec::new(), Vec::new());
    for stages in [&chain.stages, &chain.help] {
        let mut places: Vec<Option<usize>> = vec![None; stages.len()];
        for (at, own) in stages.iter().enumerate() {
            let Stage { building, look, steps, many, .. } = own;
            let name = &building.name;
            let Some(look) = look.filter(|own| shelf.game.has(own)) else {
                said.push(format!("NOT DRAWN: {name}: its asset names no file that is shipped"));
                continue;
            };
            let (one, about) = furnished(shelf, building.guid, look)?;
            let needed =
                many.map_or("how many is not known".into(), |own| format!("{own:.2} needed"));
            said.push(format!("{} x {name} ({needed})", whole(*many)));
            said.extend(about.iter().map(|own| format!("  {name}: {own}")));
            places[at] = Some(found.len());
            let ground = Ground::of_all(&one, shelf);
            found.push(Kind { one, ground, steps: *steps, many: whole(*many), next: None });
        }
        for (at, place) in places.iter().enumerate() {
            let mut next = stages[at].next;
            // Who delivers to something without a file stands behind the one after it.
            while let Some(to) = next.filter(|own| places[*own].is_none()) {
                next = stages[to].next;
            }
            if let Some(place) = place {
                found[*place].next = next.and_then(|own| places[own]);
            }
        }
    }
    Ok((found, said))
}

/// Where everything of a chain stands, and what is to be said of it: how many of each are needed and
/// what is not drawn. Err: why it cannot be shown, in words.
pub fn begins(
    shelf: &Shelf,
    chains: &Chains,
    guid: i64,
) -> Result<(Vec<Stand>, Vec<String>), String> {
    let missing = || format!("NOT FOUND: a chain {guid} in the build menu");
    let chain = chains.whole(guid).ok_or_else(missing)?;
    let (kinds, said) = kinds(shelf, &chain)?;
    let stands: Vec<Stand> = rows(&kinds).into_iter().flatten().flatten().collect();
    if stands.is_empty() {
        return Err(format!("nothing of the chain {} can be drawn", chain.own.name));
    }
    let all = format!("the chain {}: {} objects", chain.own.name, stands.len());
    Ok((stands, std::iter::once(all).chain(said).collect()))
}

/// The chain with that number, for --chain.
pub fn opened(shelf: &Shelf, guid: i64, picks: Picks) -> Result<Model, String> {
    let (stands, said) = begins(shelf, &Chains::read(&shelf.game)?, guid)?;
    said.iter().for_each(|own| crate::journal::tells(own));
    shelf.scene(&stands, picks)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    const TILE: Ground = Ground { x: [-1.0, 3.0], z: [-2.0, 2.0] };

    fn kind(steps: usize, many: usize, next: Option<usize>) -> Kind {
        let one = vec![Stand { cfg: format!("{steps}.cfg"), ..Stand::default() }];
        Kind { one, ground: TILE, steps, many, next }
    }

    fn moved(own: &Ground, to: &Stand) -> Ground {
        Ground { x: own.x.map(|own| own + to.x), z: own.z.map(|own| own + to.z) }
    }

    /// Whether the grounds of two are apart.
    fn are_apart(one: &Ground, other: &Ground) -> bool {
        let apart = |a: [f64; 2], b: [f64; 2]| a[1] <= b[0] + 1e-3 || b[1] <= a[0] + 1e-3;
        apart(one.x, other.x) || apart(one.z, other.z)
    }

    fn all_are_apart(all: &[Ground], what: &str) {
        for (at, one) in all.iter().enumerate() {
            assert!(all[..at].iter().all(|other| are_apart(one, other)), "{what}: {at}");
        }
    }

    #[test]
    fn a_share_of_a_building_is_a_whole_one() {
        let all = [None, Some(0.25), Some(1.0), Some(2.0 + 1e-9), Some(2.5)];
        assert_eq!(all.map(whole), [1, 1, 1, 2, 3]);
    }

    #[test]
    fn who_delivers_stands_behind_the_customer_and_nobody_in_another() {
        let all = [
            kind(2, 5, Some(1)),
            kind(1, 2, Some(3)),
            kind(1, 1, Some(3)),
            kind(0, 1, None),
            kind(0, 1, None),
        ];
        let found = rows(&all);
        assert_eq!(found.iter().map(Vec::len).collect::<Vec<_>>(), [5, 2, 1, 1, 1]);
        let far = |own: &[Vec<Stand>]| own.iter().map(|own| own[0].z).fold(f64::MIN, f64::max);
        let near = |own: &[Vec<Stand>]| own.iter().map(|own| own[0].z).fold(f64::MAX, f64::min);
        assert!(far(&found[0]) < near(&found[1]) && far(&found[1]) < near(&found[3]));
        let middle = |own: &[Vec<Stand>]| {
            let all = own.iter().map(|own| own[0].x);
            (all.clone().fold(f64::MAX, f64::min) + all.fold(f64::MIN, f64::max)) / 2.0
        };
        assert!((middle(&found[0]) - middle(&found[1])).abs() < 1e-9);
        let all: Vec<Ground> = found.iter().flatten().map(|own| moved(&TILE, &own[0])).collect();
        all_are_apart(&all, "made up");
    }

    #[test]
    fn fields_lie_behind_their_farm() {
        let module = Ground { x: [-0.5, 0.5], z: [-1.0, 1.0] };
        let mut ground = TILE;
        let own = block(&mut ground, &module, &["a.cfg".into(), "b.cfg".into()], 7);
        assert_eq!((own.len(), own[0].cfg.as_str(), own[1].cfg.as_str()), (7, "a.cfg", "b.cfg"));
        let all: Vec<Ground> = own.iter().map(|own| moved(&module, own)).chain([TILE]).collect();
        all_are_apart(&all, "fields");
        assert!(all.iter().all(|own| own.z[0] >= ground.z[0] && own.x[1] <= ground.x[1] + 1e-9));
    }

    /// Every chain of both games: nothing stands in something else, and the count is the game's.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn all_chains_of_both_games_find_room() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(Path::new(folder)).unwrap();
            let chains = Chains::read(&shelf.game).unwrap();
            let (mut sizes, mut told) = (Vec::new(), std::collections::BTreeSet::new());
            for own in chains.all() {
                let chain = chains.whole(own.guid).unwrap();
                let (kinds, said) = kinds(&shelf, &chain).unwrap();
                told.extend(
                    said.into_iter().filter(|own| own.contains("NOT") || own.contains(':')),
                );
                let drawn = |own: &&Stage| own.look.is_some_and(|own| shelf.game.has(own));
                let stages = chain.stages.iter().chain(&chain.help).filter(drawn);
                assert!(stages.map(|own| whole(own.many)).eq(kinds.iter().map(|own| own.many)));
                let found = rows(&kinds);
                let mut all = Vec::new();
                for (kind, own) in kinds.iter().zip(&found) {
                    assert_eq!(own.len(), kind.many);
                    let first = &kind.one[0];
                    all.extend(own.iter().map(|own| {
                        let (x, z) = (own[0].x - first.x, own[0].z - first.z);
                        moved(&kind.ground, &Stand { x, z, ..Stand::default() })
                    }));
                }
                all_are_apart(&all, &own.name);
                let ground = all.iter().fold(Ground::NONE, |found, own| {
                    found.with([own.x[0], own.z[0]]).with([own.x[1], own.z[1]])
                });
                let objects = found.iter().flatten().map(Vec::len).sum::<usize>();
                sizes.push((objects, all.len(), ground.size(), own.guid, own.name.clone()));
            }
            sizes.sort_by_key(|own| own.0);
            println!("CHAINS {:?}: {}", shelf.game.which, sizes.len());
            for at in [0, sizes.len() / 4, sizes.len() / 2, sizes.len() * 3 / 4] {
                println!("CHAINS of all by size: {:?}", sizes[at]);
            }
            sizes.iter().rev().take(5).for_each(|own| println!("CHAINS largest {own:?}"));
            told.iter().for_each(|own| println!("TOLD {:?} {own}", shelf.game.which));
        }
    }
}
