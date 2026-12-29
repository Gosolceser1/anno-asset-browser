//! The building plot: the user lays the modules of a building himself, on the tiles of the game,
//! and sees the farm whole. What is laid is kept in a file of its own beside the settings; nothing
//! goes into the game. The rules are those of `anno_files` (`footprints`, `placement`): the ground
//! of each piece, how far it may be, and how many of a kind there may be.
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use anno_files::footprints::{Ground, Rules};
use anno_files::game::Which;
use anno_files::layouts::Placed;
use anno_files::modules::{Module, Owner};
use anno_files::placement::{Placement, Reach};
use anno_files::scene::Stand;

use super::bars::Line as Row;
use super::does::Does;
use super::farms::With;
use super::look::{Font, Letters, Theme};
use super::part::{Kind as Shape, Part, Side};
use super::popup::Line;
use super::{News, State, is};
use crate::ifo_lines::Colored;
use crate::model::Model;
use crate::plays::Picks;
use crate::shelf::Shelf;
use crate::system::{KillTimer, Rect, SetTimer};
use crate::wishes::Sees;
use crate::{Told, journal};

pub const PAUSE: usize = 93; // the timer
const PAUSE_MS: u32 = 700; // clicking on: the farm is built once for all of it
const LIFT: f32 = 0.04; // metres over the ground, that the lines are seen on it
const ABOVE: f32 = 0.08; // those of the pieces are over those of the tiles
const HIGH: [f32; 3] = [ABOVE, 0.7, 1.4]; // the frame of the piece at the mouse: over the corn
const AROUND: i64 = 12; // tiles that are shown where the game sets no radius
/// Our own colours: the tiles, the building, what is laid, and the piece at the mouse.
const TILES: [f32; 3] = [0.45, 0.48, 0.52];
const HOUSE: [f32; 3] = [1.0, 0.85, 0.2];
const LAID: [f32; 3] = [0.35, 0.75, 1.0];
const MAY: [f32; 3] = [0.3, 1.0, 0.4];
const MAY_NOT: [f32; 3] = [1.0, 0.25, 0.2];

const HOW: &str = "Left lays · Shift+drag lays many · Right takes away · R turns";
const BORDER: &str = "the game draws its border: it has no tiles";
const ADDED: &str = "the game adds it itself";
const SLANTED: &str = "stands only on the slanted grid";
const UNSHIPPED: &str = "its model is not shipped";

/// What the user does with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// Begin, and end.
    Shown,
    Done,
    /// The modules, and one of them.
    Kinds,
    Hold(usize),
    Turns,
    Clears,
}

/// The same for the picture.
pub enum Plots {
    Shown(Option<Box<Plot>>),
    Holds(usize),
    Turns,
    Clears,
}

/// One of the modules that can be laid.
struct Kind {
    guid: i64,
    name: String,
    /// The look that is laid: the place in `Module::looks`.
    look: usize,
    /// All of a group count together.
    group: usize,
    limit: Option<u32>,
    /// None: it names no ground.
    ground: Option<Ground>,
    /// Nothing else may stand where it does.
    blocks: bool,
    /// Why it cannot be laid here.
    why_not: Option<&'static str>,
}

/// A building with all that says how its modules may lie: read once, never on the window's thread.
pub struct Site {
    pub which: Which,
    pub cfg: String,
    ground: Ground,
    /// From the middle of the building to the crossings of the tiles, as the map has them.
    off: [f64; 2],
    kinds: Vec<Kind>,
    placement: Placement,
    reach: Reach,
    blocks: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    TooFar,
    Taken,
    Full(u32),
    /// It cannot be laid at all.
    Never(&'static str),
}

impl Why {
    fn text(self) -> String {
        match self {
            Self::TooFar => "Too far from the building".into(),
            Self::Taken => "Something stands there".into(),
            Self::Full(most) => format!("The game allows {most}"),
            Self::Never(why) => format!("Cannot be laid: {why}"),
        }
    }
}

/// The tile that a place lies in.
fn tile([x, z]: [f64; 2]) -> [i64; 2] {
    [x.floor() as i64, z.floor() as i64]
}

/// Quarters of a turn, from radians.
fn quarters(turn: f32) -> i32 {
    ((turn / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(4)
}

impl Site {
    /// Err: why nothing can be laid for it.
    pub fn read(shelf: &Shelf, cfg: &str) -> Result<Self, String> {
        let game = &shelf.game;
        let owner = shelf.modules()?.of(cfg).ok_or("it has no modules")?;
        let ground = Ground::read(cfg, game).ok_or("NOT FOUND: the ground that it takes")?;
        let (rules, placement) = (Rules::read(game)?, Placement::read(game)?);
        let rule = rules.of(owner.guid);
        let mut kinds = Vec::new();
        for (group, (limit, all)) in owner.by_limit().into_iter().enumerate() {
            for own in all {
                kinds.push(Kind::read(shelf, own, (group, limit), &rules));
            }
        }
        Ok(Self {
            which: game.which,
            cfg: cfg.into(),
            off: ground.is_on_line.map(|own| if own { 0.0 } else { 0.5 }),
            ground,
            reach: placement.reach(owner, rule, game),
            blocks: rule.is_none_or(|own| own.blocks),
            placement,
            kinds,
        })
    }

    fn kind(&self, guid: i64) -> Option<&Kind> {
        self.kinds.iter().find(|own| own.guid == guid)
    }

    fn on_map(&self, [x, z]: [f64; 2]) -> [f64; 2] {
        [x + self.off[0], z + self.off[1]]
    }

    /// The tiles that a piece takes, on the map.
    fn tiles(&self, ground: &Ground, place: [f64; 2]) -> Vec<[i64; 2]> {
        let [x, z] = self.on_map(place);
        ground.tiles.iter().map(|own| tile([own[0] + x, own[1] + z])).collect()
    }

    fn of_laid(&self, own: &Placed) -> Option<Vec<[i64; 2]>> {
        let ground = self.kind(own.guid)?.ground.as_ref()?.turned(quarters(own.turn));
        Some(self.tiles(&ground, [own.place[0].into(), own.place[2].into()]))
    }

    /// The nearest place where that ground lies on the tiles, seen from the building.
    fn snaps(&self, ground: &Ground, at: [f64; 2]) -> [f64; 2] {
        let at = self.on_map(at);
        std::array::from_fn(|axis| {
            let to =
                if ground.is_on_line[axis] { at[axis].round() } else { at[axis].floor() + 0.5 };
            to - self.off[axis]
        })
    }

    /// Why the game would refuse that piece there beside what is *laid*.
    fn refuses(&self, laid: &[Placed], kind: &Kind, place: [f64; 2], turn: i32) -> Option<Why> {
        let ground = match (&kind.ground, kind.why_not) {
            (Some(own), None) => own.turned(turn),
            (_, why) => return Some(Why::Never(why.unwrap_or(BORDER))),
        };
        let own: BTreeSet<_> = self.tiles(&ground, place).into_iter().collect();
        let is_on = |all: &[[i64; 2]]| all.iter().any(|one| own.contains(one));
        let on_house = self.blocks && is_on(&self.tiles(&self.ground, [0.0; 2]));
        let on_other = laid.iter().any(|one| {
            let blocks = self.kind(one.guid).is_some_and(|own| own.blocks);
            blocks && self.of_laid(one).is_some_and(|own| is_on(&own))
        });
        if on_house || on_other {
            return Some(Why::Taken);
        }
        // None: the game asks for the harbour, and here is none; the bar says so.
        if self.placement.is_near(self.reach, self.off, &ground, self.on_map(place)) == Some(false)
        {
            return Some(Why::TooFar);
        }
        let most = kind.limit?;
        (self.many(laid, kind.group) >= most as usize).then_some(Why::Full(most))
    }

    /// How many of that group are laid.
    fn many(&self, laid: &[Placed], group: usize) -> usize {
        let is = |own: &&Placed| self.kind(own.guid).is_some_and(|own| own.group == group);
        laid.iter().filter(is).count()
    }

    /// The sides of all tiles as far as the radius goes, each once.
    fn grid(&self, side: f64) -> Colored {
        let (far, is_round) = match self.reach {
            Reach::Tiles(own) => (own, true),
            Reach::Free | Reach::SameHarbour => (AROUND, false),
        };
        let from = tile(self.off);
        let mut sides = BTreeSet::new();
        for x in from[0] - far - 1..=from[0] + far {
            for z in from[1] - far - 1..=from[1] + far {
                let away = (x as f64 + 0.5 - self.off[0]).hypot(z as f64 + 0.5 - self.off[1]);
                if !is_round || away <= far as f64 {
                    let [a, b, c, d] = [[x, z], [x + 1, z], [x, z + 1], [x + 1, z + 1]];
                    sides.extend([(a, b), (a, c), (b, d), (c, d)]);
                }
            }
        }
        let at = |own: [i64; 2]| {
            let x = side * (own[0] as f64 - self.off[0]);
            [x as f32, LIFT, (own[1] as f64 - self.off[1]) as f32]
        };
        (TILES, sides.into_iter().flat_map(|(a, b)| [at(a), at(b)]).collect())
    }
}

impl Kind {
    fn read(
        shelf: &Shelf,
        own: &Module,
        (group, limit): (usize, Option<u32>),
        rules: &Rules,
    ) -> Self {
        // The first look that is shipped. How the game picks one of several is not looked up.
        let look = own.looks.iter().position(|look| own.files.contains(look));
        let file = look.map(|at| own.looks[at].clone()).unwrap_or_default();
        let ground = own.folder.is_none().then(|| Ground::read(&file, &shelf.game)).flatten();
        let rule = rules.of(own.guid);
        let is_slanted = rule.and_then(|own| own.grids).is_some_and(|own| !own[0]);
        let why_not = if own.is_added {
            Some(ADDED)
        } else if own.folder.is_some() {
            Some(BORDER)
        } else if look.is_none() {
            Some(UNSHIPPED)
        } else if ground.is_none() {
            Some("its file names no ground")
        } else {
            is_slanted.then_some(SLANTED)
        };
        // What the list calls it; else what assets.xml does.
        let thing = shelf.catalogue.things.iter().find(|one| one.guids.contains(&own.guid));
        let name = thing.map_or(&own.name, |own| &own.name).clone();
        let blocks = rule.is_none_or(|own| own.blocks);
        Self {
            guid: own.guid,
            name,
            look: look.unwrap_or(0),
            group,
            limit,
            ground,
            blocks,
            why_not,
        }
    }
}

/// What the window is told.
#[derive(Clone, Debug)]
pub struct Shown {
    pub laid: Vec<Placed>,
    pub says: String,
}

/// What is laid, and the piece at the mouse: lives with the picture.
pub struct Plot {
    site: Arc<Site>,
    laid: Vec<Placed>,
    held: usize,
    turn: i32,
    over: Option<[f64; 2]>,
    /// Shift and the left button are down: all on the way is laid.
    pub is_laying: bool,
    is_new: bool,
    said: String,
    grid: OnceCell<Colored>,
}

impl Plot {
    pub fn new(site: Arc<Site>, laid: Vec<Placed>, held: usize) -> Self {
        Self {
            site,
            laid,
            held,
            turn: 0,
            over: None,
            is_laying: false,
            is_new: true,
            said: String::new(),
            grid: OnceCell::new(),
        }
    }

    /// How far from the building a piece of the largest kind reaches that is laid beside it: so
    /// much has to be in the picture.
    pub fn room(&self) -> f64 {
        let far = |own: &Ground| {
            let all = own.outlines.iter().flatten().flatten();
            all.fold(0.0_f64, |most, own| most.max(own.abs()))
        };
        let kinds = self.site.kinds.iter().filter(|own| own.why_not.is_none());
        let most = kinds.filter_map(|own| own.ground.as_ref().map(far)).fold(0.0, f64::max);
        far(&self.site.ground) + 2.0 * most
    }

    /// The piece at the mouse: what it is, where it would lie, and why it may not.
    fn piece(&self) -> Option<(&Kind, [f64; 2], Option<Why>)> {
        let kind = self.site.kinds.get(self.held)?;
        let ground = kind.ground.as_ref()?.turned(self.turn);
        let place = self.site.snaps(&ground, self.over?);
        Some((kind, place, self.site.refuses(&self.laid, kind, place, self.turn)))
    }

    /// The mouse is over that place, seen from the building; whether the picture changes.
    pub fn goes(&mut self, to: Option<[f64; 2]>) -> bool {
        let before = self.piece().map(|own| own.1);
        self.over = to;
        if self.is_laying {
            return self.lays() || before != self.piece().map(|own| own.1);
        }
        before != self.piece().map(|own| own.1)
    }

    /// Lay the piece where the mouse is; whether the game would.
    pub fn lays(&mut self) -> bool {
        let Some((kind, [x, z], None)) = self.piece() else { return false };
        let own = Placed {
            guid: kind.guid,
            variation: kind.look,
            place: [x as f32, 0.0, z as f32],
            turn: self.turn as f32 * std::f32::consts::FRAC_PI_2,
        };
        self.laid.push(own);
        self.is_new = true;
        true
    }

    /// Take away what lies under the mouse.
    pub fn takes(&mut self) {
        let Some(at) = self.over.map(|own| tile(self.site.on_map(own))) else { return };
        let is_there = |own: &Placed| self.site.of_laid(own).is_some_and(|own| own.contains(&at));
        if let Some(own) = self.laid.iter().rposition(is_there) {
            self.laid.remove(own);
            self.is_new = true;
        }
    }

    pub fn does(&mut self, own: Plots) {
        match own {
            Plots::Shown(_) => {}
            Plots::Holds(own) => self.held = own,
            Plots::Turns => self.turn = (self.turn + 1) % 4,
            Plots::Clears => {
                self.is_new |= !self.laid.is_empty();
                self.laid.clear();
            }
        }
    }

    /// What the window has to know, if that is something else than before.
    pub fn news(&mut self) -> Option<Shown> {
        let why = self.piece().and_then(|own| own.2);
        let says = why.map_or(String::new(), Why::text);
        let is_new = std::mem::take(&mut self.is_new) || says != self.said;
        self.said.clone_from(&says);
        is_new.then(|| Shown { laid: self.laid.clone(), says })
    }

    /// The outlines of a piece as it lies.
    fn outline(ground: &Ground, [x, z]: [f64; 2], side: f64) -> Vec<[f32; 3]> {
        let at = |own: &[f64; 2]| [(side * (own[0] + x)) as f32, ABOVE, (own[1] + z) as f32];
        let one = |own: &Vec<[f64; 2]>| {
            let next = own.iter().cycle().skip(1);
            own.iter().zip(next).flat_map(|(a, b)| [at(a), at(b)]).collect::<Vec<_>>()
        };
        ground.outlines.iter().flat_map(one).collect()
    }

    pub fn lines(&self, side: f64) -> Vec<Colored> {
        let site = &self.site;
        let laid = self.laid.iter().filter_map(|own| {
            let ground = site.kind(own.guid)?.ground.as_ref()?.turned(quarters(own.turn));
            Some(Self::outline(&ground, [own.place[0].into(), own.place[2].into()], side))
        });
        let mut all = vec![
            self.grid.get_or_init(|| site.grid(side)).clone(),
            (HOUSE, Self::outline(&site.ground, [0.0; 2], side)),
            (LAID, laid.flatten().collect()),
        ];
        if let Some((kind, place, why)) = self.piece()
            && let Some(ground) = &kind.ground
        {
            let color = if why.is_none() { MAY } else { MAY_NOT };
            let ground = ground.turned(self.turn);
            let flat = Self::outline(&ground, place, side);
            let raised = |high| flat.iter().map(move |&[x, _, z]| [x, high, z]);
            let mut lines: Vec<_> = HIGH.into_iter().flat_map(raised).collect();
            // And a post at each corner.
            for &[x, _, z] in flat.iter().step_by(2) {
                lines.extend([[x, HIGH[0], z], [x, HIGH[2], z]]);
            }
            // A cross in it: a thin line alone is hard to see on the ground.
            for [x, z] in &ground.tiles {
                let at = |a: f64, b: f64| {
                    let across = side * (x + a + place[0]);
                    [across as f32, ABOVE, (z + b + place[1]) as f32]
                };
                lines.extend([at(-0.4, -0.4), at(0.4, 0.4), at(-0.4, 0.4), at(0.4, -0.4)]);
            }
            all.push((color, lines));
        }
        all.retain(|own| !own.1.is_empty());
        all
    }
}

/// What the user laid, by game and building.
type Farms = BTreeMap<(String, String), Vec<Placed>>;

fn file() -> Option<PathBuf> {
    let folder = PathBuf::from(std::env::var_os("APPDATA")?).join("anno-rda-extract");
    Some(folder.join("layouts.txt"))
}

/// A line "[game] building", and under it one for each piece: number, look, x, z and quarters.
fn parsed(text: &str) -> Farms {
    let (mut all, mut whose) = (Farms::new(), None);
    for line in text.lines().map(str::trim) {
        if let Some((game, cfg)) = line.strip_prefix('[').and_then(|own| own.split_once("] ")) {
            whose = Some((game.to_owned(), cfg.to_owned()));
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let (Some(whose), [guid, look, x, z, turn]) = (&whose, &words[..]) else { continue };
        let number = |own: &str| own.parse::<f32>().ok().filter(|own| own.is_finite());
        let (Ok(guid), Ok(variation), Some(x), Some(z), Ok(turn)) =
            (guid.parse(), look.parse(), number(x), number(z), turn.parse::<u8>())
        else {
            continue;
        };
        let turn = f32::from(turn % 4) * std::f32::consts::FRAC_PI_2;
        let own = Placed { guid, variation, place: [x, 0.0, z], turn };
        all.entry(whose.clone()).or_default().push(own);
    }
    all
}

fn written(all: &Farms) -> String {
    let mut text = String::new();
    for ((game, cfg), laid) in all {
        text += &format!("[{game}] {cfg}\n");
        for own in laid {
            let ([x, _, z], turn) = (own.place, quarters(own.turn));
            text += &format!("{} {} {x} {z} {turn}\n", own.guid, own.variation);
        }
    }
    text
}

/// All that was laid. *why*: the file is there and could not be read; then it is not written anew,
/// or all that stands in it would be lost.
#[derive(Default)]
struct Kept {
    farms: Farms,
    why: Option<String>,
}

/// Nothing where there is no file yet. Err: there is one, and it cannot be read.
fn read(file: Option<&Path>) -> Result<Farms, String> {
    match file.map(fs::read_to_string) {
        Some(Ok(text)) => Ok(parsed(&text)),
        Some(Err(why)) if why.kind() != std::io::ErrorKind::NotFound => Err(why.to_string()),
        _ => Ok(Farms::new()),
    }
}

/// Do that with all that was laid; read from the file once.
fn with_kept<T>(does: impl FnOnce(&mut Kept) -> T) -> T {
    static KNOWN: Mutex<Option<Kept>> = Mutex::new(None);
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    does(known.get_or_insert_with(|| match read(file().as_deref()) {
        Ok(farms) => Kept { farms, why: None },
        Err(why) => {
            journal::tells(&format!("NOT READ: what was laid (layouts.txt): {why}"));
            Kept { why: Some(why), ..Kept::default() }
        }
    }))
}

fn with_farms<T>(does: impl FnOnce(&mut Farms) -> T) -> T {
    with_kept(|own| does(&mut own.farms))
}

fn whose(which: Which, cfg: &str) -> (String, String) {
    (is(which).into(), cfg.to_lowercase())
}

/// What the user laid for that building.
pub fn laid(which: Which, cfg: &str) -> Vec<Placed> {
    with_farms(|all| all.get(&whose(which, cfg)).cloned().unwrap_or_default())
}

fn keeps(which: Which, cfg: &str, laid: &[Placed]) {
    with_farms(|all| match laid {
        [] => drop(all.remove(&whose(which, cfg))),
        _ => drop(all.insert(whose(which, cfg), laid.to_vec())),
    });
}

/// The file is written beside the old one and then takes its place.
fn writes() -> Result<(), String> {
    file().map_or(Ok(()), |file| with_kept(|own| writes_to(&file, own)))
}

fn writes_to(file: &Path, own: &mut Kept) -> Result<(), String> {
    if own.why.is_some() {
        // Perhaps it can be read by now. What was laid meanwhile goes over what stood there.
        let mut all = read(Some(file))
            .map_err(|why| format!("Not kept: layouts.txt is there but cannot be read: {why}"))?;
        all.append(&mut own.farms);
        (own.farms, own.why) = (all, None);
    }
    let fresh = file.with_extension("tmp");
    let done = file.parent().map_or(Ok(()), fs::create_dir_all);
    let done = done.and_then(|()| fs::write(&fresh, written(&own.farms)));
    let done = done.and_then(|()| fs::rename(&fresh, file));
    done.map_err(|why| format!("What was laid cannot be kept: {why}"))
}

/// The building with what the user laid for it; alone where that is nothing.
pub fn opened(shelf: &Shelf, cfg: &str, picks: Picks) -> Result<Model, String> {
    let laid = laid(shelf.which(), cfg);
    let owner = shelf.modules()?.of(cfg);
    let stands = stands(owner, cfg, &laid);
    if stands.len() < 2 { shelf.model(cfg, picks) } else { shelf.scene(&stands, picks) }
}

fn stands(owner: Option<&Owner>, cfg: &str, laid: &[Placed]) -> Vec<Stand> {
    let files: HashMap<i64, &Module> =
        owner.into_iter().flat_map(|own| &own.modules).map(|own| (own.guid, own)).collect();
    let mut all = vec![Stand { cfg: cfg.into(), ..Stand::default() }];
    for own in laid {
        // An update of the game can take one away.
        let file = files.get(&own.guid).and_then(|its| its.looks.get(own.variation));
        let Some(file) = file else {
            journal::tells(&format!("NOT DRAWN: the game has no module {} any more", own.guid));
            continue;
        };
        all.push(Stand {
            cfg: file.clone(),
            x: -f64::from(own.place[0]), // the picture is mirrored (`Stand::place`)
            z: own.place[2].into(),
            turn: f64::from(own.turn).to_degrees(),
        });
    }
    all
}

/// What the window knows of it.
#[derive(Default)]
pub struct Laying {
    site: RefCell<Option<Arc<Site>>>,
    laid: RefCell<Vec<Placed>>,
    says: RefCell<String>,
    held: Cell<usize>,
}

impl Laying {
    pub fn is_on(&self) -> bool {
        self.site.borrow().is_some()
    }

    fn line(&self, site: &Site, at: usize) -> String {
        let own = &site.kinds[at];
        let many = site.many(&self.laid.borrow(), own.group);
        match own.limit {
            Some(most) => format!("{} · {many} of {most}", own.name),
            None => format!("{} · {many}", own.name),
        }
    }

    /// Its row over the bar of the player; where that begins.
    pub fn lay(
        &self,
        parts: &mut Vec<Part>,
        (letters, theme): (&Letters, &Theme),
        (wide, bottom): (i32, i32),
    ) -> i32 {
        let site = self.site.borrow();
        let Some(site) = site.as_ref() else { return bottom };
        let top = bottom - letters.high - 9;
        let place = Rect { left: 0, top, right: wide, bottom };
        parts.push(Part::new(place, Shape::Fill(theme.bar), "", None));
        let edge = Rect { bottom: top + 1, ..place };
        parts.push(Part::new(edge, Shape::Fill(theme.line), "", None));
        let mut line = Row { parts, letters, left: 8, right: wide - 8, top: top + 5 };
        let does = |own| Some(Does::Plot(own));
        line.end(Shape::Button, "Done", does(Act::Done));
        line.end(Shape::Button, "Take all away", does(Act::Clears));
        line.end(Shape::Button, "Turn (R)", does(Act::Turns));
        let text = self.line(site, self.held.get());
        let choice = letters.wide(&text, Font::Usual) + 40;
        line.put_wide(Shape::Choice, &text, does(Act::Kinds), choice);
        line.left += 8;
        let says = self.says.borrow();
        let harbour = "The game asks for its harbour too, which is not here";
        let (text, color) = match (says.as_str(), site.reach) {
            ("", Reach::SameHarbour) => (harbour, theme.soft),
            ("", _) => (HOW, theme.soft),
            (own, _) => (own, theme.text),
        };
        let room = line.right - line.left - 8;
        line.put_wide(Shape::Label(Font::Usual, color, Side::Left), text, None, room);
        top
    }
}

impl State {
    pub(super) fn does_plot(&self, own: Act) {
        let laying = &self.laying;
        match own {
            Act::Shown if !laying.is_on() => self.begins_plot(),
            Act::Shown | Act::Done => self.ends_plot(),
            Act::Kinds => {
                let site = laying.site.borrow().clone();
                let Some(site) = site else { return };
                let line = |(at, own): (usize, &Kind)| match own.why_not {
                    Some(why) => Line::new(own.name.as_str(), why, Does::NotNow),
                    None => {
                        let text = laying.line(&site, at);
                        Line::choice(text, laying.held.get() == at, Does::Plot(Act::Hold(at)))
                    }
                };
                let lines: Vec<_> = site.kinds.iter().enumerate().map(line).collect();
                self.asks(Does::Plot(Act::Kinds), &lines);
            }
            Act::Hold(own) => {
                laying.held.set(own);
                self.tells_plot(Plots::Holds(own));
                self.lay_out();
            }
            Act::Turns => self.tells_plot(Plots::Turns),
            Act::Clears => self.tells_plot(Plots::Clears),
        }
    }

    fn tells_plot(&self, own: Plots) {
        let _ = self.tell.send(Told::Plots(own)); // the picture is gone only when all closes
    }

    /// The rules are read in a thread; `hears_site` goes on.
    fn begins_plot(&self) {
        let own = self.object.borrow().clone().filter(|own| own.is_shown);
        let Some((own, shelf)) = own.and_then(|own| Some((own.clone(), self.shelf_of(own.which)?)))
        else {
            return;
        };
        self.say("Reading the rules of the game…".into());
        let reporter = self.reporter.clone();
        std::thread::spawn(move || {
            let read = Site::read(&shelf, &own.file).map(Arc::new);
            reporter.tell(News::Site(own.file, read));
        });
    }

    pub(super) fn hears_site(&self, file: &str, read: Result<Arc<Site>, String>) {
        let is_open = self.object.borrow().as_ref().is_some_and(|own| own.file == file);
        if !is_open {
            return;
        }
        let site = match read {
            Ok(own) => own,
            Err(why) => return self.say(format!("Nothing can be laid here: {why}")),
        };
        let Some(held) = site.kinds.iter().position(|own| own.why_not.is_none()) else {
            let why = site.kinds.first().and_then(|own| own.why_not).unwrap_or("it has none");
            return self.say(format!("None of its modules can be laid here: {why}"));
        };
        self.say(String::new());
        let laid = laid(site.which, &site.cfg);
        let plot = Plot::new(site.clone(), laid.clone(), held);
        self.laying.laid.replace(laid);
        self.laying.says.take();
        self.laying.held.set(held);
        self.laying.site.replace(Some(site));
        if With::of(&self.now.get().wishes) != With::Laid {
            self.does(Does::Sees(Sees::Laid(true)));
        }
        self.tells_plot(Plots::Shown(Some(Box::new(plot))));
        // Only in the picture: our own grid would lie across the tiles.
        let _ = self.tell.send(Told::Sees(Sees::Grid(None)));
        self.lay_out();
    }

    /// The tiles go; what was laid stays to be seen.
    pub(super) fn ends_plot(&self) {
        if self.laying.is_on() {
            self.pauses_plot(true);
            self.laying.site.take();
            self.tells_plot(Plots::Shown(None));
            self.shows_grid_again();
            self.lay_out();
        }
    }

    /// Another object is there: the picture has let go of the tiles itself.
    pub(super) fn leaves_plot(&self) {
        if self.laying.is_on() {
            self.pauses_plot(false);
            self.laying.site.take();
            self.shows_grid_again();
        }
    }

    fn shows_grid_again(&self) {
        let _ = self.tell.send(Told::Sees(Sees::Grid(self.now.get().wishes.grid)));
    }

    pub(super) fn hears_plot(&self, own: Shown) {
        let site = self.laying.site.borrow().clone();
        let Some(site) = site else { return };
        let is_new = *self.laying.laid.borrow() != own.laid;
        self.laying.says.replace(own.says);
        if is_new {
            keeps(site.which, &site.cfg, &own.laid);
            self.laying.laid.replace(own.laid);
            unsafe { SetTimer(self.window.get(), PAUSE, PAUSE_MS, std::ptr::null()) };
        }
        self.lay_out();
    }

    /// The clicks paused, or it ends: write it down, and build the farm anew.
    pub(super) fn pauses_plot(&self, is_shown: bool) {
        // Not zero: that timer ran.
        if unsafe { KillTimer(self.window.get(), PAUSE) } == 0 {
            return;
        }
        if let Err(why) = writes() {
            self.say(why);
        }
        if is_shown && With::of(&self.now.get().wishes) == With::Laid {
            self.stands_anew();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_cannot_be_read_is_not_written_over() {
        let folder = std::env::temp_dir().join(format!("anno_layouts_{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("layouts.txt");
        assert_eq!(read(Some(&file)), Ok(Farms::new())); // none yet
        let strange = [b"[Anno 1800] a.cfg\n1 0 2 3 1\n".as_slice(), &[0xFF, 0xFE]].concat();
        fs::write(&file, &strange).unwrap();
        let why = read(Some(&file)).unwrap_err();
        let one = |guid| vec![Placed { guid, variation: 0, place: [0.0; 3], turn: 0.0 }];
        let farms = Farms::from([(("Anno 1800".into(), "b.cfg".into()), one(7))]);
        let mut own = Kept { farms, why: Some(why) };
        assert!(writes_to(&file, &mut own).is_err());
        assert_eq!(fs::read(&file).unwrap(), strange);
        // It can be read again: what stood there and what was laid meanwhile are both kept.
        fs::write(&file, &strange[..strange.len() - 2]).unwrap();
        writes_to(&file, &mut own).unwrap();
        assert_eq!(read(Some(&file)).unwrap().len(), 2);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_file_gives_back_what_was_laid() {
        let turn = 3.0 * std::f32::consts::FRAC_PI_2;
        let own = |guid, x| Placed { guid, variation: 2, place: [x, 0.0, -4.0], turn };
        let mut all = Farms::new();
        all.insert(whose(Which::Anno1800, "Data/A farm.cfg"), vec![own(7, 1.5), own(8, -3.0)]);
        all.insert(whose(Which::Anno117, "data/b.cfg"), vec![own(9, 0.0)]);
        assert_eq!(parsed(&written(&all)), all);
        assert_eq!(parsed("7 0 1 1 0\n[x] y\n7 0 a 1 0\nrubbish"), Farms::new());
    }

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn each_game_lays_and_refuses_by_its_own_rules() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let owners = shelf.modules().unwrap();
            let (mut can, mut cannot) = (0, BTreeMap::<String, usize>::new());
            for owner in &owners.all {
                let Some(cfg) = owner.files.first() else { continue };
                let begun = std::time::Instant::now();
                let site = match Site::read(&shelf, cfg) {
                    Ok(own) => Arc::new(own),
                    Err(why) => {
                        *cannot.entry(why).or_default() += 1;
                        continue;
                    }
                };
                let took = begun.elapsed().as_secs_f64();
                let Some(held) = site.kinds.iter().position(|own| own.why_not.is_none()) else {
                    let why = site.kinds.first().and_then(|own| own.why_not).unwrap_or("none");
                    *cannot.entry(why.into()).or_default() += 1;
                    continue;
                };
                can += 1;
                let mut plot = Plot::new(site.clone(), Vec::new(), held);
                // On the building itself nothing may stand; a thousand tiles away only without a radius.
                plot.goes(Some([0.1, 0.1]));
                if site.blocks {
                    assert_eq!(plot.piece().unwrap().2, Some(Why::Taken), "{cfg}");
                }
                plot.goes(Some([1000.2, 0.3]));
                let is_far = plot.piece().unwrap().2 == Some(Why::TooFar);
                assert_eq!(is_far, matches!(site.reach, Reach::Tiles(_)), "{cfg}");
                // As many as go, in rows from one corner to the other; none lies on another.
                let far = 24;
                let clock = std::time::Instant::now();
                for at in 0..(2 * far + 1) * (2 * far + 1) {
                    let [x, z] = [at % (2 * far + 1) - far, at / (2 * far + 1) - far];
                    plot.goes(Some([f64::from(x) + 0.25, f64::from(z) + 0.25]));
                    plot.lays();
                }
                let each = clock.elapsed().as_secs_f64() * 1e3 / 2401.0;
                let mut taken = BTreeSet::new();
                let all = plot.laid.iter().flat_map(|own| site.of_laid(own).unwrap());
                let (mut many, blocks) = (0, site.kinds[held].blocks);
                all.for_each(|own| {
                    many += 1;
                    taken.insert(own);
                });
                assert!(!blocks || taken.len() == many, "{cfg}");
                let kind = &site.kinds[held];
                assert!(!plot.laid.is_empty(), "{cfg}: none can be laid");
                assert!(kind.limit.is_none_or(|most| plot.laid.len() <= most as usize));
                println!(
                    "{cfg}: {} {} of {:?}, {:?}, read in {took:.2} s, {each:.3} ms each",
                    kind.name,
                    plot.laid.len(),
                    kind.limit,
                    site.reach
                );
            }
            println!("{}: {can} can, not: {cannot:?}", is(shelf.which()));
        }
    }
}
