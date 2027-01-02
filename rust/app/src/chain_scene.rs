//! A whole production chain on the ground: as many of each building as feed the next, by the goods
//! in a minute (`anno_files::whole_chain`), and each with what is built for it: as the game itself
//! ships that arrangement (`fields`), else as many as the game lets a player build. Who delivers
//! stands at the left of who takes it, the last building at the right end.
//!
//! Where they stand to each other is ours: no file of the games has such a place. The count is that
//! of the game with everything at 100 %; of a share of a building a whole one stands here.
use std::collections::{BTreeSet, HashMap};

use anno_effects::chain_ride::{Ride, Stop};
use anno_files::cfg::Place;
use anno_files::field_looks::FieldLooks;
use anno_files::game::{Game, Which};
use anno_files::helps::Added;
use anno_files::layouts::{Layout, Layouts};
use anno_files::markers::{BUILDS, Markers};
use anno_files::modules::{Module, Owners};
use anno_files::people::Actor;
use anno_files::scene::Stand;
use anno_files::whole_chain::{Chain, Chains, Stage};

use crate::chain_carts::{self, Carts, Trip};
use crate::chain_land::{self, Free, Land};
use crate::chain_ways::{Streets, partners};
use crate::fields::Farm;
use crate::model::Model;
use crate::plays::Picks;
use crate::shelf::Shelf;
use crate::streets::Tiles;

mod arranged;
mod coast;
pub(crate) use coast::NEEDS_SHORE;
mod railway;
mod reach;
mod streets;

/// OURS: between two buildings one street, which is one tile wide in both games: see the test
/// `a_street_is_one_tile_wide`.
const STREET: f64 = 1.0;
/// Half of what an object takes that says no ground of its own.
const HALF: f64 = 2.0;
/// OURS, tiles: so far what is drawn may stand past the ground, over its half of a street.
const OVER: f64 = STREET / 2.0;
/// OURS: a scene lies nowhere on a map, and the looks of fields go by the tile of the map. So the
/// farm stands on that one of so many places where the most of their looks are seen.
const PLACES: i32 = 64;
/// A share smaller than that is only rounding.
const LITTLE: f64 = 1e-6;
/// And so is that part of a tile.
const LITTLE_WAY: f64 = 0.01;
/// Where the carts of a building begin, in the .ifo of both games.
pub(crate) const GATE: &str = "transporter_spawn";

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

    /// The box of its meshes as the .ifo says it, where the *stand* is.
    fn drawn(markers: &Markers, stand: &Stand) -> Option<Self> {
        let own = markers.boxes.iter().find(|own| own.kind == "MeshBoundingBox")?;
        let sides = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
        let corners = sides.map(|[x, z]: [f64; 2]| {
            [own.place[0] + x * own.half[0], own.place[2] + z * own.half[2]]
        });
        let outlines = vec![(BUILDS, corners.to_vec())];
        Self::of(&Markers { outlines, ..Markers::default() }, None, stand)
    }

    /// This ground, and as many whole tiles more as it takes to hold what is *drawn*: the quay and
    /// the stilts of a building at the coast stand up to 5 tiles before its ground, in the sea. Half a
    /// tile may be past it: that is over its half of the street.
    fn holding(self, drawn: Option<Self>) -> Self {
        let Some(drawn) = drawn else { return self };
        let more = |past: f64| (past - OVER).ceil().max(0.0);
        let wider = |own: [f64; 2], drawn: [f64; 2]| {
            [own[0] - more(own[0] - drawn[0]), own[1] + more(drawn[1] - own[1])]
        };
        Self { x: wider(self.x, drawn.x), z: wider(self.z, drawn.z) }
    }

    /// That of all these together, with what is drawn past it.
    fn of_all(all: &[Stand], game: &Game) -> Self {
        let mut known = HashMap::new();
        all.iter().fold(Self::NONE, |found, own| {
            let read = || Markers::read(&own.cfg, game);
            let markers: &Markers = known.entry(&own.cfg).or_insert_with(read);
            let one = Self::of(markers, None, own).unwrap_or(Self {
                x: [own.x - HALF, own.x + HALF],
                z: [own.z - HALF, own.z + HALF],
            });
            let one = one.holding(Self::drawn(markers, own));
            found.with([one.x[0], one.z[0]]).with([one.x[1], one.z[1]])
        })
    }

    fn size(&self) -> [f64; 2] {
        [self.x, self.z].map(|own| own[1] - own[0])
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

/// All of one kind: what one consists of, how many steps before the end, and how many there are.
struct Kind {
    /// Its place among the stages of the chain, then among those who help.
    stage: usize,
    one: Vec<Stand>,
    ground: Ground,
    steps: usize,
    many: usize,
    /// The land that each of them needs for itself, and how far from its middle nobody else stands.
    land: Option<Land>,
    kept: f64,
}

impl Kind {
    /// Of one, with the land that is kept free around it.
    fn taken(&self) -> Ground {
        let Some(_) = self.land.filter(|_| self.kept > 0.0) else { return self.ground };
        let Stand { x, z, .. } = self.one[0];
        let own = self.ground.with([x - self.kept, z - self.kept]);
        own.with([x + self.kept, z + self.kept])
    }

    /// Of one, in whole tiles.
    fn tiles(&self) -> [f64; 2] {
        self.taken().size().map(|own| (own - LITTLE_WAY).ceil())
    }

    /// From one to the next: a street between them, and no tile that both have as their land.
    fn pitch(&self) -> [f64; 2] {
        let apart = self.land.map_or(0.0, |own| 2.0 * own.reach);
        self.tiles().map(|own| (own + STREET).max(apart))
    }

    fn columns(&self) -> usize {
        columns(self.many, self.pitch())
    }

    fn size(&self) -> [f64; 2] {
        let columns = self.columns();
        let ([wide, deep], pitch) = (self.tiles(), self.pitch());
        let long = |one: f64, pitch: f64, many: usize| pitch * (many - 1) as f64 + one;
        [long(wide, pitch[0], columns), long(deep, pitch[1], self.many.div_ceil(columns))]
    }

    /// Those that stand from *x* and *z* on.
    fn put(&self, [x, z]: [f64; 2]) -> Vec<Vec<Stand>> {
        let ([wide, deep], columns, ground) = (self.pitch(), self.columns(), self.taken());
        let each = (0..self.many).map(|number| {
            let left = x - ground.x[0] + wide * (number % columns) as f64;
            let back = z - ground.z[0] + deep * (number / columns) as f64;
            let moved = |own: &Stand| Stand { x: own.x + left, z: own.z + back, ..own.clone() };
            self.one.iter().map(moved).collect()
        });
        each.collect()
    }
}

/// Where each building of all *kinds* stands, in their order, who delivers before who takes: a
/// column for each step, the first good at the left and the last building at the right, everyone at
/// the street to the customer.
fn columns_of(kinds: &[Kind]) -> Vec<Vec<Vec<Stand>>> {
    let most = kinds.iter().map(|own| own.steps).max().unwrap_or(0);
    let long = |steps: usize, way: usize| {
        let sizes = kinds.iter().filter(|own| own.steps == steps).map(|own| own.size()[way]);
        (sizes.clone().fold(0.0, f64::max), sizes.map(|own| own + STREET).sum::<f64>() - STREET)
    };
    let all: f64 = (0..=most).map(|steps| long(steps, 0).0 + STREET).sum::<f64>() - STREET;
    // On whole tiles, so that all stand in the grid of the game.
    let (mut found, mut right) = (vec![Vec::new(); kinds.len()], (-all / 2.0).floor());
    for steps in (0..=most).rev() {
        right += long(steps, 0).0;
        let mut z = (-long(steps, 1).1 / 2.0).floor();
        for (place, own) in kinds.iter().enumerate().filter(|own| own.1.steps == steps) {
            let [wide, deep] = own.size();
            found[place] = own.put([right - wide, z]);
            z += deep + STREET;
        }
        right += STREET;
    }
    found
}

/// So many of a module at the left of the building that takes that *ground*, side by side: the
/// building stays at its street. *look*: the file of the one on a tile of the game, and how many
/// quarters it is turned there; *number*: how many were laid before it.
fn block(
    ground: &mut Ground,
    module: &Ground,
    many: usize,
    look: impl Fn(usize, (i32, i32)) -> (String, u8),
) -> Vec<Stand> {
    let [wide, deep] = module.size();
    let columns = columns(many, [wide, deep]);
    let rows = many.div_ceil(columns);
    let left = ground.x[0] - wide * columns as f64;
    let back = ((ground.z[0] + ground.z[1] - deep * rows as f64) / 2.0 - ground.z[0]).round();
    let back = back + ground.z[0];
    *ground = ground.with([left, back]).with([left, back + deep * rows as f64]);
    // Turned by a quarter it takes the same ground only then.
    let is_square = wide == deep && [module.x, module.z].iter().all(|own| own[0] == -own[1]);
    let one = |number: usize| {
        let x = left - module.x[0] + wide * (columns - 1 - number % columns) as f64;
        let z = back - module.z[0] + deep * (number / columns) as f64;
        // The picture is mirrored: the x of the game runs the other way.
        let (cfg, quarters) = look(number, ((-x).floor() as i32, z.floor() as i32));
        let turn = if is_square { f64::from(quarters) * 90.0 } else { 0.0 };
        Stand { cfg, x, z, turn, farm: 0 }
    };
    (0..many).map(one).collect()
}

/// Of the arrangements that the *game* ships for the building with the file *cfg* the one that is
/// taken, in a chain and alone (`arranged`). None: it ships none.
pub fn arrangement<'a>(
    game: &Game,
    owners: &Owners,
    layouts: &'a Layouts,
    cfg: &str,
) -> Option<&'a Layout> {
    let shipped = layouts.of(game, owners, cfg);
    if shipped.is_empty() {
        return None;
    }
    let ground = Ground::of_all(&[Stand { cfg: cfg.into(), ..Stand::default() }], game);
    arranged::chosen(&shipped, owners, [ground.x, ground.z])
}

/// The file of a *module* on that *tile* and its quarters, as the game varies what a player pulls
/// over an area (`FieldLooks`). Where it goes by another rule, or the look it takes has no file:
/// its looks by turns, which is OURS.
fn by_tile_of(
    module: &Module,
    by: Option<&FieldLooks>,
    number: usize,
    tile: (i32, i32),
) -> (String, u8) {
    let look = by.and_then(|own| own.look(&module.built, tile, module.looks.len()));
    let file = look.map(|own| &module.looks[own]).filter(|own| module.files.contains(own));
    let file = file.unwrap_or_else(|| &module.files[number % module.files.len()]);
    (file.clone(), by.map_or(0, |own| own.quarters(&module.built, tile)))
}

/// How many modules a building gets, and why: as many as it needs to work at its best, where the game
/// says so (Anno 1800: an oil refinery, which names no limit, as the oil fields set it). 0 there is
/// as many as it may have (`Owner::for_full`). Else the *most* that the game allows. None: not said.
fn built(most: Option<u32>, for_full: Option<u32>) -> Option<(u32, &'static str)> {
    let best = for_full.filter(|&own| own > 0 && most.is_none_or(|most| own < most));
    let best = best.map(|own| (own, "as many as it needs to work at its best"));
    best.or(most.map(|own| (own, "the most that the game allows")))
}

/// Only used after the chain found no shipped arrangement for this building.
fn missing_module(which: Which, module: &Module) -> String {
    let why = if which == Which::Anno117 && module.folder.is_some() {
        "no field boundary found in the layouts checked for this chain"
    } else {
        "no ground, no file or no number of its own"
    };
    format!("NOT DRAWN: {}: {why}", module.name)
}

/// One building with what is built for it, and what is to be said of that.
fn furnished(shelf: &Shelf, guid: i64, look: &str) -> Result<(Vec<Stand>, Vec<String>), String> {
    let owners = shelf.modules()?;
    let farm = Stand { cfg: look.into(), ..Stand::default() };
    let ground = Ground::of_all(std::slice::from_ref(&farm), &shelf.game);
    if let Some(own) = arrangement(&shelf.game, owners, &shelf.layouts, look) {
        let own = Farm::of_drawn(&shelf.game, owners, own, look);
        let lacks = own.lacks.iter().map(|own| format!("NOT DRAWN: {own}"));
        let from = format!("{} modules, arranged as in {}", own.stands.len() - 1, own.from);
        return Ok((own.stands, std::iter::once(from).chain(lacks).collect()));
    }
    let (mut stands, mut said, mut ground) = (vec![farm], Vec::new(), ground);
    let by_tile = FieldLooks::read(&shelf.game);
    let for_full = owners.numbered(guid).and_then(|own| own.for_full);
    for (limit, modules) in owners.numbered(guid).map(|own| own.by_limit()).unwrap_or_default() {
        // What is added once is a choice of the player: a tractor, a silo.
        let Some(module) = modules.into_iter().find(|own| !own.is_added) else { continue };
        let name = &module.name;
        let own = Stand::default();
        let taken = module.files.first().filter(|_| module.folder.is_none());
        let taken = taken.map(|own| Markers::read(own, &shelf.game));
        let taken = taken.and_then(|markers| Ground::of(&markers, Some(BUILDS), &own));
        let taken = taken.filter(|own| own.size().iter().all(|own| *own > 0.0));
        let (Some(taken), Some((many, why))) = (taken, built(limit, for_full)) else {
            said.push(missing_module(shelf.which(), module));
            continue;
        };
        said.push(format!("{many} x {name}, {why}; their places are ours"));
        let laid = |place: i32| {
            let mut ground = ground;
            let look = |number, (x, z): (i32, i32)| {
                by_tile_of(module, by_tile.as_ref(), number, (x + place, z))
            };
            (block(&mut ground, &taken, many as usize, look), ground)
        };
        let differ = |own: &(Vec<Stand>, Ground)| {
            own.0.iter().map(|own| own.cfg.clone()).collect::<BTreeSet<_>>().len()
        };
        // Of several the first.
        let best = (0..PLACES).rev().map(laid).max_by_key(differ);
        let Some((found, over)) = best else { continue };
        stands.extend(found);
        ground = over;
    }
    Ok((stands, said))
}

/// The buildings of the *chain* that have a file, and what is to be said of all.
fn kinds(shelf: &Shelf, chain: &Chain) -> Result<(Vec<Kind>, Vec<String>), String> {
    let (mut found, mut said) = (Vec::new(), Vec::new());
    for (stage, own) in chain.stages.iter().chain(&chain.help).enumerate() {
        let Stage { building, look, steps, many, .. } = own;
        let name = &building.name;
        let Some(look) = look.filter(|own| shelf.game.has(own)) else {
            if railway::rail(shelf, own).is_some() {
                continue;
            }
            said.push(format!("NOT DRAWN: {name}: its asset names no file that is shipped"));
            continue;
        };
        let (one, about) = furnished(shelf, building.guid, look)?;
        let needed = many.map_or("how many is not known".into(), |own| format!("{own:.2} needed"));
        said.push(format!("{} x {name} ({needed})", whole(*many)));
        said.extend(about.iter().map(|own| format!("  {name}: {own}")));
        let ground = Ground::of_all(&one, &shelf.game);
        let land = Land::of(shelf, building.guid, look);
        found.push(Kind { stage, one, ground, steps: *steps, many: whole(*many), land, kept: 0.0 });
    }
    Ok((found, said))
}

fn far(one: [f64; 2], other: [f64; 2]) -> f64 {
    (one[0] - other[0]).hypot(one[1] - other[1])
}

/// Where a cart goes in and out at the building of the *stand*, as its .ifo says it; without that
/// its middle.
fn gate(markers: &Markers, stand: &Stand) -> [f64; 2] {
    let own = markers.boxes.iter().find(|own| own.name == GATE);
    let mut at = stand.place();
    let position = own.map_or([0.0; 3], |own| own.place);
    at.then(Place { position, ..Place::default() });
    let [x, _, z] = at.position;
    [-x, z] // the picture is mirrored (`Stand::place`)
}

/// Where the carts of a *chain* go whose *kinds* stand at these places: one for each maker, by
/// turns to all that take its good. Third: which goods find no way; last: the tiles of the streets.
fn trips(
    shelf: &Shelf,
    chain: &Chain,
    kinds: &[Kind],
    places: &[Vec<Vec<Stand>>],
) -> (Vec<Trip>, Vec<Stop>, Vec<String>, Streets) {
    let all: Vec<&Stand> = places.iter().flatten().flatten().collect();
    let mut known = HashMap::new();
    for own in &all {
        let read = || Markers::read(&own.cfg, &shelf.game);
        known.entry(own.cfg.as_str()).or_insert_with(read);
    }
    let ground =
        |own: &Stand| Ground::of(&known[own.cfg.as_str()], None, own).map(|own| [own.x, own.z]);
    // Nobody drives through a quay either.
    let held = |own: &Stand| {
        let markers = &known[own.cfg.as_str()];
        let held = Ground::of(markers, None, own)?.holding(Ground::drawn(markers, own));
        Some([held.x, held.z])
    };
    let grounds: Vec<[[f64; 2]; 2]> = all.iter().filter_map(|own| held(own)).collect();
    let mut streets = Streets::between(&grounds);
    let lands = kinds.iter().zip(places).filter_map(|(own, all)| Some((own.land?.reach, all)));
    let lands: Vec<(f64, [f64; 2])> = lands
        .flat_map(|(reach, all)| all.iter().map(move |own| (reach, [own[0].x, own[0].z])))
        .collect();
    streets.spare(|at| lands.iter().any(|(reach, middle)| far(at, *middle) <= *reach));
    // At its own gate a cart is loaded: no other one is unloaded there.
    let hands_on =
        |own: &Kind| chain.stages.get(own.stage).is_some_and(|own| !own.hands.is_empty());
    let senders = kinds.iter().zip(places).filter(|own| hands_on(own.0)).flat_map(|own| own.1);
    let own_gate = |own: &Stand| gate(&known[own.cfg.as_str()], own);
    let mut taken: Vec<[f64; 2]> = senders.map(|own| own_gate(&own[0])).collect();
    let (mut found, mut said) = (Vec::new(), Vec::new());
    // The buildings are counted in the order of their kinds.
    let before = |own: usize| places[..own].iter().map(Vec::len).sum::<usize>();
    let before: Vec<usize> = (0..kinds.len()).map(before).collect();
    for (from, kind) in kinds.iter().enumerate() {
        // Those who help name their takers by a list of their own.
        let Some(stage) = chain.stages.get(kind.stage) else { continue };
        // Whole-chain product flow skips the infrastructure stages. Do not
        // invent a parallel cart delivery for a railway connection.
        if stage.next.is_some_and(|i| railway::rail(shelf, &chain.stages[i]).is_some()) {
            continue;
        }
        let maker = stage.building.guid;
        let trip = |own| Trip { maker, ways: Vec::new(), from: before[from] + own, to: vec![] };
        let mut all: Vec<Trip> = (0..kind.many).map(trip).collect();
        for hands in &stage.hands {
            let Some(to) = kinds.iter().position(|own| own.stage == hands.to) else { continue };
            for [maker, taker] in partners(kind.many, kinds[to].many) {
                let ends = [&places[from][maker][0], &places[to][taker][0]];
                let [out, into] = ends.map(own_gate);
                let stop = ground(ends[1]).and_then(|own| streets.stop(&own, into, &taken));
                // Without room for one more it goes to the gate as well.
                let way = match stop {
                    Some(stop) => streets.way_to_stop(out, stop),
                    None => streets.way(out, into),
                };
                taken.extend(stop);
                match way {
                    Some(way) => {
                        all[maker].ways.push(way);
                        all[maker].to.push(before[to] + taker);
                    }
                    None => said.push(format!("NOT DRAWN: no way for {}", hands.product.name)),
                }
            }
        }
        found.extend(all.into_iter().filter(|own| !own.ways.is_empty()));
    }
    let stops = places.iter().flatten().map(|own| {
        let own = &own[0];
        let [x, z] = ground(own).unwrap_or([own.x, own.z].map(|own| [own - HALF, own + HALF]));
        let middle = [x, z].map(|own| (own[0] + own[1]) / 2.0);
        let side = if own_gate(own)[1] < middle[1] { -1.0 } else { 1.0 };
        Stop { middle, size: (x[1] - x[0]).hypot(z[1] - z[0]), side }
    });
    (found, stops.collect(), said, streets)
}

/// How it stands with the land of all *kinds* at these places, with the ways of the *trips*.
fn free(shelf: &Shelf, kinds: &[Kind], places: &[Vec<Vec<Stand>>], trips: &[Trip]) -> Vec<Free> {
    let Ok(areas) = shelf.areas() else { return Vec::new() };
    let lands = kinds.iter().zip(places).filter_map(|(own, all)| Some((own.land?, all)));
    let lands: Vec<_> = lands
        .flat_map(|(land, all)| all.iter().map(move |own| (land, [own[0].x, own[0].z])))
        .collect();
    let all: Vec<&Stand> = places.iter().flatten().flatten().collect();
    let ways: Vec<_> = trips.iter().flat_map(|own| own.ways.iter().cloned()).collect();
    chain_land::counted(shelf, areas, &lands, &all, &ways)
}

/// All that `laid` finds.
struct Laid {
    places: Vec<Vec<Vec<Stand>>>,
    trips: Vec<Trip>,
    stops: Vec<Stop>,
    lost: Vec<String>,
    free: Vec<Free>,
    /// The middles of the tiles that are street.
    roads: Vec<[f64; 2]>,
}

/// Where all *kinds* stand: as near to each other as the land allows that some of them need for
/// themselves. When even the whole circles do not do, that is what comes back.
fn laid(shelf: &Shelf, chain: &Chain, kinds: &mut [Kind]) -> Laid {
    let reach = kinds.iter().filter_map(|own| own.land).map(|own| own.reach).fold(0.0, f64::max);
    let mut less = reach.floor();
    loop {
        // In whole tiles from its rim, so that all stay in the grid of the game.
        for own in kinds.iter_mut() {
            own.kept = own.land.map_or(0.0, |own| (own.reach - less).max(0.0));
        }
        let places = columns_of(kinds);
        let (trips, stops, lost, streets) = trips(shelf, chain, kinds, &places);
        let free = free(shelf, kinds, &places, &trips);
        if less <= 0.0 || free.iter().all(Free::is_enough) {
            let roads = streets.laid();
            return Laid { places, trips, stops, lost, free, roads };
        }
        less -= 1.0;
    }
}

/// What is to be said of the land of a chain: for each kind the least that one of them has.
fn told_of_land(shelf: &Shelf, free: &[Free]) -> Vec<String> {
    let Ok(areas) = shelf.areas() else { return Vec::new() };
    let mut kinds: Vec<usize> = free.iter().map(|own| own.area).collect();
    kinds.dedup();
    let least = |area: usize| {
        let all = free.iter().filter(move |own| own.area == area);
        let own = all.min_by(|a, b| a.share.total_cmp(&b.share))?;
        let [share, needed] = [own.share, own.needed].map(|own| own * 100.0);
        let name = &areas.all[area].name;
        let ends = if own.is_enough() { "" } else { ": NOT ENOUGH" };
        Some(format!("{name}: {share:.0} % of its land is free, {needed:.0} needed{ends}"))
    };
    kinds.into_iter().filter_map(least).collect()
}

/// A chain on the ground.
pub struct Whole {
    /// Where everything stands.
    pub stands: Vec<Stand>,
    /// The carts between them.
    pub goes: Vec<(Actor, Place)>,
    /// What the film camera needs to go with them: for `Model::tour`.
    pub tour: Option<Ride>,
    /// How many of each are needed, what drives and what is not drawn.
    pub said: Vec<String>,
}

/// The whole chain with that number, and the tiles of the streets between its buildings.
/// *added*: what the player adds to work faster, which changes how many there are.
/// Err: why it cannot be shown, in words.
#[cfg(test)]
pub fn with_streets(
    shelf: &Shelf,
    chains: &Chains,
    guid: i64,
    added: Added,
) -> Result<(Whole, Tiles), String> {
    for_scene(shelf, chains, guid, added, None)
}

/// Preserve the trip reconstruction of older files saved before warehouses.
pub fn for_scene(
    shelf: &Shelf,
    chains: &Chains,
    guid: i64,
    added: Added,
    saved: Option<usize>,
) -> Result<(Whole, Tiles), String> {
    preview(shelf, chains, guid, added, saved, false)
}

/// The complete model remains available with ground off. When reconstructing
/// carts for a saved file the caller verifies every saved stand before use.
pub fn preview(
    shelf: &Shelf,
    chains: &Chains,
    guid: i64,
    added: Added,
    saved: Option<usize>,
    land: bool,
) -> Result<(Whole, Tiles), String> {
    let missing = || format!("NOT FOUND: a chain {guid} in the build menu");
    let chain = chains.whole_with(guid, added).ok_or_else(missing)?;
    let (mut kinds, mut said) = kinds(shelf, &chain)?;
    coast::check(shelf, &chain, &mut kinds, &mut said, land)?;
    let Laid { places, mut trips, stops, lost, free, roads } = laid(shelf, &chain, &mut kinds);
    // A chain that several regions have stands in the first of them.
    let region = chains.regions(guid).first().map_or("", |own| own.id.as_str());
    let mut streets = streets::tiles(&shelf.game, region, &roads).unwrap_or_else(|why| {
        said.push(why);
        Tiles::new()
    });
    let count = places.iter().flatten().map(Vec::len).sum::<usize>();
    let add_stores = shelf.which() == Which::Anno1800 && saved != Some(count);
    let mut free = free;
    let before = streets.len();
    if add_stores
        && let Some(updated) =
            reach::storage::join(shelf, chains, &chain, &kinds, &places, &mut streets)
    {
        free = updated;
        said.push(format!("Extra street tiles for work-area access: {}", streets.len() - before));
    }
    reach::check(&shelf.game, chains, &places, &streets, &mut trips, &mut said);
    let long = |own: &Vec<[f64; 2]>| own.windows(2).map(|own| far(own[0], own[1])).sum::<f64>();
    let most = trips.iter().flat_map(|own| &own.ways).map(long).fold(0.0, f64::max);
    let Carts { goes, said: told, ride: tour } =
        chain_carts::of(&shelf.game, chains, region, &trips, &stops);
    said.push(format!("the longest way of a cart is {most:.0} tiles"));
    said.extend(told.into_iter().chain(lost));
    let road_count = roads.len() + (streets.len() - before);
    railway::lay(shelf, &chain, &kinds, &places, &mut streets, &mut said);
    let before_store = streets.len();
    let stores = if add_stores {
        reach::storage::place(
            shelf,
            chains,
            (&chain, region),
            &kinds,
            &places,
            (&mut streets, &mut free),
            &mut said,
        )
    } else {
        Vec::new()
    };
    said.extend(told_of_land(shelf, &free));
    let street_count = road_count + (streets.len() - before_store);
    said.push(format!("{street_count} tiles of street"));
    let stands: Vec<Stand> = places.into_iter().flatten().flatten().chain(stores).collect();
    if stands.is_empty() {
        return Err(format!("nothing of the chain {} can be drawn", chain.own.name));
    }
    let all = format!("the chain {}: {} objects", chain.own.name, stands.len());
    let said = std::iter::once(all).chain(said).collect();
    Ok((Whole { stands, goes, tour, said }, streets))
}

/// The same without the streets.
#[cfg(test)]
pub fn with_carts(
    shelf: &Shelf,
    chains: &Chains,
    guid: i64,
    added: Added,
) -> Result<Whole, String> {
    with_streets(shelf, chains, guid, added).map(|own| own.0)
}

/// The chain with that number, for --chain.
pub fn opened(shelf: &Shelf, guid: i64, picks: Picks) -> Result<Model, String> {
    let (own, laid) =
        preview(shelf, &Chains::read(&shelf.game)?, guid, Added::default(), None, picks.on_ground)?;
    own.said.iter().for_each(|own| crate::journal::tells(own));
    let picks = Picks { chain_ground: true, ..picks };
    let mut model = shelf.scene_on(&own.stands, &laid, &own.goes, picks)?;
    model.tour = own.tour;
    Ok(model)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::chain_ways::driven;

    /// Tiles: so far a wagon may be past the edge of the street where what pulls it turns. In 14
    /// draws of all carts of Anno 117 it was 0.55 at the most.
    const SWING: f64 = 0.6;
    const TILE: Ground = Ground { x: [-1.0, 3.0], z: [-2.0, 2.0] };

    fn kind(steps: usize, many: usize) -> Kind {
        let one = vec![Stand { cfg: format!("{steps}.cfg"), ..Stand::default() }];
        Kind { stage: 0, one, ground: TILE, steps, many, land: None, kept: 0.0 }
    }

    fn moved(own: &Ground, to: &Stand) -> Ground {
        Ground { x: own.x.map(|own| own + to.x), z: own.z.map(|own| own + to.z) }
    }

    impl Ground {
        /// Whether that point is on it, not only at its edge.
        fn holds(&self, at: [f64; 2]) -> bool {
            let is_in = |own: [f64; 2], at| own[0] < at && at < own[1];
            is_in(self.x, at[0]) && is_in(self.z, at[1])
        }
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

    /// How long the choice of an arrangement takes, for every building that has some.
    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn a_farm_is_arranged_at_once() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(Path::new(folder)).unwrap();
            let owners = shelf.modules().unwrap();
            let mut all = Vec::new();
            for cfg in owners.all.iter().filter_map(|own| own.files.first()) {
                // They are read before, as without the choice.
                let many = shelf.layouts.of(&shelf.game, owners, cfg).len();
                let clock = std::time::Instant::now();
                if arrangement(&shelf.game, owners, &shelf.layouts, cfg).is_some() {
                    all.push((clock.elapsed().as_secs_f64() * 1000.0, many, cfg));
                }
            }
            all.sort_by(|one, other| other.0.total_cmp(&one.0));
            let most = all.iter().map(|own| own.1).max();
            println!("ARRANGED {:?}: {} buildings, {most:?} at most", shelf.game.which, all.len());
            all.iter()
                .take(5)
                .for_each(|own| println!("ARRANGED {:.1} ms, {} {}", own.0, own.1, own.2));
            assert!(all[0].0 < 200.0, "{:?}", all[0]);
        }
    }

    #[test]
    fn a_building_gets_what_it_needs_to_work_at_its_best() {
        let many = |most, full| built(most, full).map(|own| own.0);
        assert_eq!([many(Some(6), Some(1)), many(None, Some(1))], [Some(1); 2]);
        for full in [Some(0), None, Some(6), Some(9)] {
            assert_eq!(many(Some(6), full), Some(6));
        }
        assert_eq!([many(None, None), many(None, Some(0))], [None; 2]);
    }

    #[test]
    fn only_a_drawn_module_in_117_needs_a_field_boundary() {
        let mut module = Module { name: "crop".into(), ..Module::default() };
        let original = "NOT DRAWN: crop: no ground, no file or no number of its own";
        assert_eq!(missing_module(Which::Anno117, &module), original);
        assert_eq!(missing_module(Which::Anno1800, &module), original);
        module.folder = Some("pieces".into());
        assert_eq!(missing_module(Which::Anno1800, &module), original);
        assert_eq!(
            missing_module(Which::Anno117, &module),
            "NOT DRAWN: crop: no field boundary found in the layouts checked for this chain"
        );
    }

    #[test]
    #[ignore = "needs both installed games: ANNO_GAMES"]
    fn only_drawn_fields_without_a_layout_report_a_missing_boundary() {
        let mut tested = BTreeSet::new();
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(Path::new(folder)).unwrap();
            let owners = shelf.modules().unwrap();
            // Roman Celtic grapes, Greco Roman wheat, Roman wheat and camels.
            // Anno 1800 grain has individual modules, potato has a shipped stamp.
            let cases = match shelf.which() {
                Which::Anno117 => &[(23723, 0), (152143, 0), (2693, 48), (152012, 3)][..],
                Which::Anno1800 => &[(1010262, 144), (1010265, 72)][..],
            };
            for &(guid, count) in cases {
                let cfg = &owners.numbered(guid).unwrap().files[0];
                let (stands, notes) = furnished(&shelf, guid, cfg).unwrap();
                assert_eq!(stands.len(), count + 1, "{guid}: {notes:?}");
                assert_eq!(&stands[0].cfg, cfg);
                let missing = notes.iter().filter(|line| line.starts_with("NOT DRAWN:"));
                let missing: Vec<_> = missing.collect();
                assert_eq!(missing.len(), usize::from(count == 0), "{guid}: {notes:?}");
                if count == 0 {
                    assert!(missing[0].contains("no field boundary found"));
                }
                println!("FARM {guid} {count} modules: {notes:?}");
                tested.insert(guid);
            }
        }
        assert_eq!(tested.len(), 6);
    }

    /// ANNO_GAMES: both. Every building of Anno 1800 that says with how many modules it is at its best.
    #[test]
    #[ignore = "reads the games"]
    fn the_refinery_gets_one_pump() {
        let games = std::env::var("ANNO_GAMES").unwrap();
        let shelf = Shelf::read(games.split(';').next().unwrap().as_ref()).unwrap();
        let mut many = Vec::new();
        for own in shelf.modules().unwrap().all.iter().filter(|own| own.for_full.is_some()) {
            let Some(look) = own.files.first().filter(|own| shelf.game.has(own)) else { continue };
            let (stands, said) = furnished(&shelf, own.guid, look).unwrap();
            println!(
                "FULL {} {}: {:?}, {} stand: {said:?}",
                own.guid,
                own.name,
                own.for_full,
                stands.len()
            );
            many.push((own.guid, stands.len() - 1));
        }
        assert!(many.contains(&(101_331, 1)), "{many:?}");
    }

    #[test]
    fn a_share_of_a_building_is_a_whole_one() {
        let all = [None, Some(0.25), Some(1.0), Some(2.0 + 1e-9), Some(2.5)];
        assert_eq!(all.map(whole), [1, 1, 1, 2, 3]);
    }

    #[test]
    fn the_good_goes_from_left_to_right_and_nobody_stands_in_another() {
        let all = [kind(2, 5), kind(1, 2), kind(1, 1), kind(0, 1), kind(0, 1)];
        let found = columns_of(&all);
        assert_eq!(found.iter().map(Vec::len).collect::<Vec<_>>(), [5, 2, 1, 1, 1]);
        let last = |own: &[Vec<Stand>]| own.iter().map(|own| own[0].x).fold(f64::MIN, f64::max);
        let first = |own: &[Vec<Stand>]| own.iter().map(|own| own[0].x).fold(f64::MAX, f64::min);
        // A street lies between two steps, and all of a step end at it.
        for (one, next) in [(0, 1), (1, 3)] {
            assert_eq!(first(&found[next]) - last(&found[one]), TILE.size()[0] + STREET);
        }
        assert_eq!(last(&found[1]), last(&found[2]));
        let all: Vec<Ground> = found.iter().flatten().map(|own| moved(&TILE, &own[0])).collect();
        all_are_apart(&all, "made up");
        assert!(all.iter().all(|own| own.x[0].fract() == 0.0 && own.z[0].fract() == 0.0));
    }

    #[test]
    fn a_quay_past_the_ground_is_held_in_whole_tiles() {
        let drawn = Ground { x: [-1.4, 3.6], z: [-6.2, 2.0] };
        let held = TILE.holding(Some(drawn));
        assert_eq!(held, Ground { x: [-1.0, 4.0], z: [-6.0, 2.0] });
        assert_eq!(TILE.holding(None), TILE);
    }

    #[test]
    fn fields_lie_beside_their_farm() {
        let module = Ground { x: [-0.5, 0.5], z: [-1.0, 1.0] };
        let mut ground = TILE;
        let look = |number: usize, _: (i32, i32)| (["a.cfg", "b.cfg"][number % 2].to_owned(), 1);
        let own = block(&mut ground, &module, 7, look);
        // Not square, so it is not turned.
        assert!(own.iter().all(|own| own.turn == 0.0));
        assert_eq!((own.len(), own[0].cfg.as_str(), own[1].cfg.as_str()), (7, "a.cfg", "b.cfg"));
        let all: Vec<Ground> = own.iter().map(|own| moved(&module, own)).chain([TILE]).collect();
        all_are_apart(&all, "fields");
        assert!(all.iter().all(|own| own.x[0] >= ground.x[0] && own.x[1] <= TILE.x[1]));
    }

    /// What each farm of both games shows: of how many looks its modules are, and who says so.
    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn the_modules_of_a_farm_do_not_all_look_alike() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(Path::new(folder)).unwrap();
            let owners = shelf.modules().unwrap();
            let (mut alike, mut differ, mut fewer) = ([0; 2], [0; 2], 0);
            for owner in &owners.all {
                let Some(look) = owner.files.first() else { continue };
                let is_shipped = arrangement(&shelf.game, owners, &shelf.layouts, look).is_some();
                let Ok((stands, _)) = furnished(&shelf, owner.guid, look) else { continue };
                for module in owner.modules.iter().filter(|own| own.looks.len() > 1) {
                    let its = stands.iter().skip(1).filter(|own| module.files.contains(&own.cfg));
                    let its: Vec<_> = its.map(|own| own.cfg.as_str()).collect();
                    let kinds: BTreeSet<_> = its.iter().collect();
                    if its.len() < 3 {
                        continue;
                    }
                    let found = if kinds.len() > 1 { &mut differ } else { &mut alike };
                    found[usize::from(is_shipped)] += 1;
                    // All but one of those that there is room for.
                    // Some assets name a file several times.
                    let files: BTreeSet<_> = module.files.iter().collect();
                    let most = files.len().min(its.len());
                    fewer += usize::from(!is_shipped && kinds.len() + 1 < most);
                    println!(
                        "LOOKS {:?} {} {}: {} of {} looks on {} pieces, shipped {is_shipped}",
                        shelf.game.which,
                        owner.guid,
                        module.name,
                        kinds.len(),
                        module.looks.len(),
                        its.len()
                    );
                }
            }
            println!("ALIKE {:?}: ours, shipped {alike:?}; differ {differ:?}", shelf.game.which);
            assert_eq!((alike[0], fewer), (0, 0), "farms whose place is ours show too few looks");
        }
    }

    /// Anno 1800 cuts the picture of a street into so many tiles beside each other; Anno 117 ships
    /// a piece of 1 x 1 for each street that one is about to build.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn a_street_is_one_tile_wide() {
        use anno_files::cfg::Node;
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = anno_files::game::Game::open(Path::new(folder)).unwrap();
            let text =
                |name: &str| String::from_utf8_lossy(&game.bytes(name).unwrap()).into_owned();
            if game.which == anno_files::game::Which::Anno1800 {
                let own = "data/graphics/effects/street/earth/earth_street_01/earth_street_01.cfg";
                let own = Node::read(&text(own));
                let half = own.entries("decals", "DECAL").next().unwrap();
                let half =
                    ['x', 'y', 'z'].map(|axis| half.number(&format!("extents.{axis}")).unwrap());
                println!("STREET 1800: half of the picture {half:?}");
                // `StyleRows` and `StyleCols` of the default values.
                let all = text("data/config/export/main/asset/properties.xml");
                let street = &all[all.find("<StyleRows>").unwrap()..];
                let number = |tag: &str| -> f64 {
                    let from = street.find(tag).unwrap() + tag.len();
                    street[from..].split('<').next().unwrap().parse().unwrap()
                };
                let [rows, columns] = ["<StyleRows>", "<StyleCols>"].map(number);
                println!("STREET 1800: {rows} rows, {columns} columns");
                assert_eq!([2.0 * half[0] / columns, 2.0 * half[2] / rows], [STREET; 2]);
            } else {
                // The piece has no outline that could be measured; its tag says the size.
                let all = game.bytes(anno_files::catalogue::sources(game.which).assets).unwrap();
                let all = String::from_utf8_lossy(&all);
                let tag = format!("<FilePath{STREET}x{STREET}Preview>");
                let files = all.split(&tag).skip(1).filter_map(|own| own.split('<').next());
                let file = files.into_iter().find(|own| own.contains("/street_")).unwrap();
                println!("STREET 117: {tag} {file}");
                assert!(game.has(file));
            }
        }
    }

    /// How many buildings of the chains reach below the ground, and how far: posts and foundations
    /// for the slopes of an island. They are the games' own models and stay.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn what_reaches_below_the_ground() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(Path::new(folder)).unwrap();
            let chains = Chains::read(&shelf.game).unwrap();
            let (mut all, mut below) = (std::collections::BTreeSet::new(), Vec::new());
            for own in chains.all() {
                let chain = chains.whole(own.guid).unwrap();
                let looks = chain.stages.iter().chain(&chain.help).filter_map(|own| own.look);
                all.extend(looks.filter(|own| shelf.game.has(own)).map(String::from));
            }
            for own in &all {
                let markers = Markers::read(own, &shelf.game);
                let mesh = markers.boxes.iter().find(|own| own.kind == "MeshBoundingBox");
                let Some(mesh) = mesh else { continue };
                below.push((mesh.place[1] - mesh.half[1], own));
            }
            below.sort_by(|one, other| one.0.total_cmp(&other.0));
            let deep = |least: f64| below.iter().filter(|own| own.0 < -least).count();
            let which = shelf.game.which;
            println!(
                "BELOW {which:?}: {} buildings, {} with a box, {} below 0.1, {} below 0.5: {:?}",
                all.len(),
                below.len(),
                deep(0.1),
                deep(0.5),
                &below[..below.len().min(8)]
            );
            assert!(deep(0.5) > 0);
        }
    }

    /// The shipped arrangements of each farm of the chains: how large and how ragged their fields are.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn how_ragged_the_fields_are() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(Path::new(folder)).unwrap();
            let chains = Chains::read(&shelf.game).unwrap();
            let owners = shelf.modules().unwrap();
            let mut seen = std::collections::BTreeSet::new();
            for own in chains.all() {
                let chain = chains.whole(own.guid).unwrap();
                println!("CHAIN {} {}", own.guid, own.name);
                for own in chain.stages.iter().chain(&chain.help) {
                    let Some(look) = own.look.filter(|own| shelf.game.has(own)) else { continue };
                    if !seen.insert(own.building.guid) {
                        continue;
                    }
                    let limits = owners
                        .numbered(own.building.guid)
                        .map(|own| own.by_limit().iter().map(|own| own.0).collect::<Vec<_>>());
                    let all = shelf.layouts.of(&shelf.game, owners, look);
                    let farm = Stand { cfg: look.into(), ..Stand::default() };
                    let ground = Ground::of_all(&[farm], &shelf.game);
                    let chosen = arranged::chosen(&all, owners, [ground.x, ground.z]);
                    let mut rows = Vec::new();
                    for own in &all {
                        let fields = own.drawn.iter().filter(|own| !own.is_fence);
                        let mut tiles = std::collections::HashSet::new();
                        let mut parts = 0;
                        for field in fields.clone() {
                            for (at, _) in field.covers.iter().enumerate().filter(|own| *own.1) {
                                let (row, tile) = (at / field.size[0], at % field.size[0] / 4);
                                let to =
                                    [field.corner[0] + tile as f32, field.corner[1] + row as f32];
                                tiles.insert(to.map(|own| (own * 2.0).round() as i32));
                                parts += 1;
                            }
                        }
                        let sides = [[2, 0], [-2, 0], [0, 2], [0, -2]];
                        let open = |own: &[i32; 2]| {
                            let is_open =
                                |by: &&[i32; 2]| !tiles.contains(&[own[0] + by[0], own[1] + by[1]]);
                            sides.iter().filter(is_open).count()
                        };
                        let border: usize = tiles.iter().map(open).sum();
                        let many = tiles.len().max(1) as f64;
                        // 1 is a square.
                        let ragged = border as f64 / (4.0 * many.sqrt());
                        rows.push((
                            ragged,
                            tiles.len(),
                            parts as f64 / 4.0,
                            fields.count(),
                            own.placed.len(),
                            own.from.clone(),
                        ));
                    }
                    if rows.is_empty() {
                        println!("RAGGED {} {look}: none shipped {limits:?}", own.building.guid);
                        continue;
                    }
                    let taken = all.iter().position(|own| std::ptr::eq(*own, chosen.unwrap()));
                    let taken = &rows[taken.unwrap()];
                    println!(
                        "TAKEN {} {look} before {:?} now {:?}",
                        own.building.guid,
                        (rows[0].0, rows[0].2),
                        (taken.0, taken.2)
                    );
                    println!(
                        "RAGGED {} {look} {limits:?} {} shipped, taken {taken:?}",
                        own.building.guid,
                        rows.len()
                    );
                    rows.sort_by(|one, other| other.1.cmp(&one.1).then(one.0.total_cmp(&other.0)));
                    for (ragged, tiles, whole, fields, placed, from) in rows.iter().take(6) {
                        println!(
                            "   {ragged:.2} ragged, {tiles} tiles ({whole}), {fields} fields, {placed} placed, {from}"
                        );
                    }
                }
            }
        }
    }

    /// Every chain of both games: nothing stands in something else, and the count is the game's.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn all_chains_of_both_games_find_room() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(Path::new(folder)).unwrap();
            let chains = Chains::read(&shelf.game).unwrap();
            let (mut ways, mut carts, mut gates) = (0, [0; 2], Vec::new());
            let (mut crowded, mut tours) = (0, Vec::new());
            // Before and now: how many need land, have too little, share some, how many tiles, and
            // the least part of what it needs that one has.
            let mut short = Vec::new();
            let (mut land, mut slowest) = ([(0, 0, 0, 0, f64::INFINITY); 2], 0.0_f64);
            let mut known: HashMap<String, Markers> = HashMap::new();
            let (mut sizes, mut told) = (Vec::new(), std::collections::BTreeSet::new());
            let mut laid_streets = std::collections::BTreeSet::new();
            let (mut road_tiles, mut steps_of_carts, mut beside) = (0, 0, Vec::new());
            for own in chains.all() {
                let chain = chains.whole(own.guid).unwrap();
                let (mut kinds, said) = kinds(&shelf, &chain).unwrap();
                told.extend(
                    said.into_iter().filter(|own| own.contains("NOT") || own.contains(':')),
                );
                let drawn = |own: &&Stage| own.look.is_some_and(|own| shelf.game.has(own));
                let stages = chain.stages.iter().chain(&chain.help).filter(drawn);
                assert!(stages.map(|own| whole(own.many)).eq(kinds.iter().map(|own| own.many)));
                // As it was before S35, only for the count: nobody knew of the land.
                let lands: Vec<_> = kinds.iter_mut().map(|own| own.land.take()).collect();
                let before = columns_of(&kinds);
                let trips_before = trips(&shelf, &chain, &kinds, &before).0;
                kinds.iter_mut().zip(lands).for_each(|(own, land)| own.land = land);
                let was = free(&shelf, &kinds, &before, &trips_before);
                let clock = std::time::Instant::now();
                let Laid { places: found, trips, stops, lost, free: is, roads } =
                    laid(&shelf, &chain, &mut kinds);
                slowest = slowest.max(clock.elapsed().as_secs_f64());
                for (own, all) in land.iter_mut().zip([&was, &is]) {
                    own.0 += all.len();
                    own.1 += all.iter().filter(|own| own.share < own.needed).count();
                    own.2 += all.iter().filter(|own| own.shared > 0).count();
                    own.3 += all.iter().map(|own| own.shared).sum::<usize>();
                    own.4 = all.iter().map(|own| own.share / own.needed).fold(own.4, f64::min);
                }
                if !is.is_empty() {
                    let kept = kinds.iter().map(|own| own.kept).fold(0.0, f64::max);
                    println!("LAND {}: {:?}, kept {kept}", own.name, told_of_land(&shelf, &is));
                }
                if !is.iter().all(Free::is_enough) {
                    short.push(own.name.clone());
                }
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
                assert!(lost.is_empty(), "{}: {lost:?}", own.name);
                ways += trips.iter().map(|own| own.ways.len()).sum::<usize>();
                let region = chains.regions(own.guid).first().map_or("", |own| own.id.as_str());
                let sent = chain_carts::of(&shelf.game, &chains, region, &trips, &stops);
                carts = [carts[0] + trips.len(), carts[1] + sent.goes.len()];
                told.extend(sent.said.iter().map(|said| format!("carts {}: {said}", own.name)));
                let steps = |own: &Kind| chain.stages.get(own.stage).map_or(0, |_| own.steps);
                let most = kinds.iter().map(steps).max().unwrap_or(0);
                if let Some(own) = &sent.ride {
                    tours.push((own.ends() - own.begins(), own.waits(), own.steps(), most));
                    // The camera goes where a cart is drawn.
                    for (seconds, at) in own.marks() {
                        let near = sent.goes.iter().map(|(cart, _)| {
                            let [x, _, z] = cart.timeline.place(seconds).position;
                            far([-x, z], at)
                        });
                        let near = near.fold(f64::INFINITY, f64::min);
                        assert!(near < 0.05, "{}: {near} tiles from the cart", chain.own.name);
                    }
                }
                // No step beside the street: only at a building it is on a tile of that one.
                let past = |own: &Ground, at: [f64; 2]| {
                    let past = |own: [f64; 2], at: f64| {
                        (own[0].floor() - at).max(at - own[1].ceil()).max(0.0)
                    };
                    past(own.x, at[0]).hypot(past(own.z, at[1]))
                };
                let tile = |[x, z]: [f64; 2]| Ground { x: [x, x], z: [z, z] };
                let on: Vec<Ground> =
                    roads.iter().map(|own| tile(*own)).chain(all.iter().copied()).collect();
                road_tiles += roads.len();
                let tiles = streets::tiles(&shelf.game, region, &roads).unwrap();
                assert_eq!(tiles.len(), roads.len(), "{}", own.name);
                laid_streets.extend(tiles.into_values().map(|own| (region.to_owned(), own)));
                let sends = |own: &Trip| {
                    chains.carts.of(own.maker, region, anno_files::carts::To::Consumer, false)
                };
                let files: Vec<&str> = trips
                    .iter()
                    .filter_map(sends)
                    .flat_map(|own| own.looks.iter().map(|own| own.file.as_str()))
                    .collect();
                let is_cart = |own: &&(Actor, Place)| {
                    own.0.cfg.as_ref().is_some_and(|own| files.contains(&own.as_str()))
                };
                // Who sends one and whose good finds a way: each of them drives.
                let send = trips.iter().filter(|own| sends(own).is_some()).count();
                let drive = sent.goes.iter().filter(is_cart).count();
                assert_eq!(drive, send, "{}: {:?}", own.name, sent.said);
                for (cart, _) in &sent.goes {
                    let half_seconds = cart.timeline.length / 500;
                    for part in 0..=half_seconds {
                        let [x, _, z] = cart.timeline.place(part as f64 / 2.0).position;
                        let far = on.iter().map(|own| past(own, [-x, z]));
                        let far = far.fold(f64::INFINITY, f64::min);
                        steps_of_carts += 1;
                        if far > 0.0 {
                            let cfg = cart.cfg.clone().unwrap_or_default();
                            let drives = files.contains(&cfg.as_str());
                            assert!(!drives, "{}: {cfg} at {x} {z}: {far}", own.name);
                            beside.push((far, own.name.clone(), [-x, z]));
                        }
                    }
                }
                for (cart, _) in &sent.goes {
                    assert!(shelf.game.has(cart.cfg.as_ref().unwrap()), "{:?}", cart.cfg);
                }
                let stands = found.iter().flatten().flatten();
                // Each by itself: between a farm and its fields there can be a gap.
                let built: Vec<Ground> = stands
                    .filter_map(|own| {
                        let read = || Markers::read(&own.cfg, &shelf.game);
                        let own_markers = known.entry(own.cfg.clone()).or_insert_with(read);
                        Ground::of(own_markers, None, own)
                    })
                    .collect();
                // Where carts stand: at their own gate, and where they are unloaded.
                let homes = trips.iter().map(|own| own.ways[0][0]);
                let ways_of_all = trips.iter().flat_map(|own| &own.ways);
                let stops: Vec<_> =
                    homes.chain(ways_of_all.map(|own| own[own.len() - 1])).collect();
                let is_close = |at: usize| stops[..at].iter().any(|own| far(*own, stops[at]) < 2.0);
                crowded += (0..stops.len()).filter(|own| is_close(*own)).count();
                for way in trips.iter().flat_map(|own| &own.ways) {
                    // It ends in a building each, and between them it is on the street.
                    for end in [way[0], way[way.len() - 1]] {
                        let past = |own: [f64; 2], at: f64| (own[0] - at).max(at - own[1]);
                        let past = |own: &Ground| past(own.x, end[0]).max(past(own.z, end[1]));
                        let past = all.iter().map(past).fold(f64::INFINITY, f64::min);
                        gates.push((past, own.name.clone()));
                    }
                    let lanes = driven(way, 0.25);
                    let street = |own: &[f64; 2]| !built.iter().any(|one| one.holds(*own));
                    let first = lanes.iter().position(street).unwrap();
                    let last = lanes.iter().rposition(street).unwrap();
                    let ways = way[1..way.len() - 1].windows(2);
                    for two in ways.chain(lanes[first..=last].windows(2)) {
                        let steps = (far(two[0], two[1]) * 4.0).ceil().max(1.0);
                        for part in 0..=steps as usize {
                            let at = [0, 1].map(|axis| {
                                two[0][axis] + (two[1][axis] - two[0][axis]) * part as f64 / steps
                            });
                            let is_in = |own: &Ground| own.holds(at);
                            assert!(!built.iter().any(is_in), "{}: {at:?} {way:?}", own.name);
                        }
                    }
                }
                let ground = all.iter().fold(Ground::NONE, |found, own| {
                    found.with([own.x[0], own.z[0]]).with([own.x[1], own.z[1]])
                });
                let objects = found.iter().flatten().map(Vec::len).sum::<usize>();
                sizes.push((objects, all.len(), ground.size(), own.guid, own.name.clone()));
            }
            beside.sort_by(|one, other| other.0.total_cmp(&one.0));
            println!(
                "ROADS {:?}: {road_tiles} tiles; {} of {steps_of_carts} steps beside them {:.3?}",
                shelf.game.which,
                beside.len(),
                &beside[..beside.len().min(12)]
            );
            // Only what a cart pulls swings out, where the animal turns on the spot.
            assert!(beside.first().is_none_or(|own| own.0 < SWING), "{:?}", beside[0]);
            println!("STREETS {:?}: {laid_streets:?}", shelf.game.which);
            println!("LAND {:?}: before {:?}, now {:?}", shelf.game.which, land[0], land[1]);
            println!("LAND {:?}: at most {slowest:.3} s for a chain", shelf.game.which);
            assert!(short.is_empty(), "too little land: {short:?}");
            tours.sort_by(|one: &(f64, f64, usize, usize), other| one.0.total_cmp(&other.0));
            let whole = tours.iter().filter(|own| own.2 == own.3).count();
            println!("TOURS {:?}: {}, {whole} of all steps", shelf.game.which, tours.len());
            for share in 0..=4 {
                println!("TOURS by seconds: {:.0?}", tours[(tours.len() - 1) * share / 4]);
            }
            tours.sort_by(|one, other| one.1.total_cmp(&other.1));
            for share in 0..=4 {
                println!("TOURS by waiting: {:.0?}", tours[(tours.len() - 1) * share / 4]);
            }
            sizes.sort_by_key(|own| own.0);
            println!("CHAINS {:?}: {}", shelf.game.which, sizes.len());
            gates.sort_by(|one: &(f64, String), other| other.0.total_cmp(&one.0));
            println!(
                "WAYS {:?}: {ways}; makers with a way, carts and what they pull {carts:?}; \
                 {crowded} stand within 2 tiles of another; gates \
                 past the ground: {:?}",
                shelf.game.which,
                &gates[..5]
            );
            for at in [0, sizes.len() / 4, sizes.len() / 2, sizes.len() * 3 / 4] {
                println!("CHAINS of all by size: {:?}", sizes[at]);
            }
            sizes.iter().rev().take(5).for_each(|own| println!("CHAINS largest {own:?}"));
            told.iter().for_each(|own| println!("TOLD {:?} {own}", shelf.game.which));
        }
    }

    /// By the boxes of their meshes, all chains of both games. It says, too, whose ground is not
    /// known and who asks for coast or water, which is not drawn (the user, 2026-12-30: not now).
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn no_building_is_drawn_in_another() {
        use std::collections::BTreeMap;
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(Path::new(folder)).unwrap();
            let which = shelf.game.which;
            let chains = Chains::read(&shelf.game).unwrap();
            let rules = anno_files::footprints::Rules::read(&shelf.game).unwrap();
            let (mut lacks, mut past) = (BTreeMap::new(), BTreeMap::<String, usize>::new());
            let (mut water, mut many, mut pairs) = (BTreeMap::<String, Vec<i64>>::new(), 0, 0);
            for own in chains.all() {
                let chain = chains.whole(own.guid).unwrap();
                let (mut kinds, _) = kinds(&shelf, &chain).unwrap();
                let laid = laid(&shelf, &chain, &mut kinds);
                let mut boxes: Vec<(usize, Ground, String)> = Vec::new();
                let stages: Vec<_> = chain.stages.iter().chain(&chain.help).collect();
                let mut number = 0;
                for (kind, places) in kinds.iter().zip(&laid.places) {
                    let building = &stages[kind.stage].building;
                    let grounds = rules.of(building.guid).map(|own| own.grounds.join(" or "));
                    let grounds = grounds.unwrap_or_default();
                    let named = format!("{} ({}): {grounds}", building.name, building.guid);
                    if ["coast", "water", "beach", "river", "sea"]
                        .iter()
                        .any(|own| grounds.to_lowercase().contains(own))
                    {
                        water.entry(named).or_default().push(own.guid);
                    }
                    for place in places {
                        number += 1;
                        for stand in place {
                            let markers = Markers::read(&stand.cfg, &shelf.game);
                            many += 1;
                            if Ground::of(&markers, Some(BUILDS), stand).is_none() {
                                *lacks.entry(stand.cfg.clone()).or_insert(0) += 1;
                            }
                            boxes.extend(
                                Ground::drawn(&markers, stand)
                                    .map(|own| (number, own, stand.cfg.clone())),
                            );
                        }
                    }
                }
                for (at, one) in boxes.iter().enumerate() {
                    for other in &boxes[..at] {
                        let in_x = one.1.x[1].min(other.1.x[1]) - one.1.x[0].max(other.1.x[0]);
                        let in_z = one.1.z[1].min(other.1.z[1]) - one.1.z[0].max(other.1.z[0]);
                        if one.0 != other.0 && in_x.min(in_z) > 0.05 {
                            pairs += 1;
                            let name = |own: &str| own.rsplit('/').next().unwrap().to_string();
                            let mut two = [name(&one.2), name(&other.2)];
                            two.sort();
                            let deep = in_x.min(in_z);
                            *past.entry(format!("{two:?} {deep:.1} deep")).or_default() += 1;
                        }
                    }
                }
            }
            println!("GROUND {which:?}: {many} pieces; {} files without one", lacks.len());
            lacks.iter().for_each(|own| println!("GROUND {which:?} none: {own:?}"));
            println!("MESHES {which:?}: {pairs} pairs in each other, {} kinds", past.len());
            past.iter().for_each(|own| println!("MESHES {which:?}: {own:?}"));
            println!("SHORE {which:?}: {} buildings ask for it", water.len());
            water.iter().for_each(|own| println!("SHORE {which:?}: {own:?}"));
            assert_eq!(pairs, 0, "{which:?}");
        }
    }
}
