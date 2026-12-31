//! The gun that fires at a building, with its crew and its shell: each game's own. Anno 1800: the
//! monster gun of the harbour, whose shell the game itself calls "Big_Bertha_Shell", on its
//! tower. Anno 117: the onager of the Roman army with its burning stone.
//!
//! That it stands there and fires is a look of the viewer; the models, how they move, what they
//! fire, when it leaves the barrel and at what angle are the game's (app/artillery*.py).
use crate::explosions::Kind;
use std::collections::HashMap;
use std::path::Path;

use anno_effects::barrage::Cannon;
use anno_effects::eruption::Volcano;
use anno_effects::shape::{Block, Way, length, minus};
use anno_files::assets::{Entry, Reading, Wanted, entries};
use anno_files::cfg::{Node, Place, resolved};
use anno_files::game::{Game, Which};
use anno_files::material::Alpha;
use anno_files::mounts::{Mount, dummies};
use anno_files::muzzles::{Leaves, Muzzles};
use anno_files::sequence::Sequences;
use anno_render::matrix::Matrix;

use crate::airship;
use crate::cloth::Woven;
use crate::dice::Dice;
use crate::fades::{self, Fade};
use crate::figure::{Before, EACH, Figure, Reads};
use crate::model::is_mirrored;
use crate::named::{self, Names};
use crate::shipped::Shipped;
use crate::volcano;

// Which ones they are is the viewer's choice.
const TURRET: &str = "data/graphics/buildings/special/harbor_06/harbor_06_turret.cfg";
const ONAGER: &str = "data/base/graphics/roman/units/army/onager/onager.cfg";
const ASSETS_1800: &str = "data/config/export/main/asset/assets.xml";
pub const ASSETS_117: &str = "data/base/config/export/assets.xml";
/// Anno 1800, their names in `<SequenceIDs>`: while it waits and while it fires.
const BY_1800: [&str; 2] = ["idle01", "fight01"];
/// Anno 117, their names in the game's tables.
const BY_117: [&str; 2] = ["Combat Idle", "Ranged Attack"];
/// The folder of what lies in the sling.
const STONE: &str = "/stones/";
/// What a gun blows out: Anno 117 has no powder. There the stone burns, and its fire and smoke
/// go with it.
const BLOWS_1800: &str = "data/graphics/effects/military/shots/shot_cannon_01_large.cfg";
const BURNS_117: &str =
    "data/base/graphics/library/effects/projectiles/projectile_stone_big_burning_01.cfg";
/// A picture of the open game for the ground on which they stand: the island is not there.
const EARTH_1800: &str = "data/graphics/landscape/terrain/moderate/m_earth_01_diff_0.dds";
pub const EARTH_117: &str =
    "data/base/graphics/library/environment/materials/dirt/dirt_01/dirt_01_diff_0.dds";
pub const STEP: f64 = 1.0 / 30.0; // seconds between two looks at the stone in the sling

/// What is shot: its middle, how long it is, half of how thick, the side of x on which its tip
/// is, and whether it is round: that one tumbles.
pub struct Shell {
    pub figure: Figure,
    pub middle: Way,
    pub long: f64,
    pub thick: f64,
    pub tip: f64,
    pub is_round: bool,
}

pub struct Artillery {
    /// The number of what it shoots; 0: none was found.
    pub projectile: i64,
    pub is_117: bool,
    /// The sounds in the track with which it fires, each with its seconds from the moment in which the shell leaves it.
    pub tells: Vec<(f64, i64)>,
    /// Anno 117: what its shell shows where it hits. Of several files the game draws one by lot.
    /// Anno 1800: on land and on water, both on the ground.
    pub hits: Vec<Kind>,
    /// What is there and who holds what is not the same while it waits and while it fires.
    pub waits: Figure,
    pub fires: Figure,
    /// For each part of the second the same one of the first, and how the games go over from one
    /// sequence to the next.
    same: Vec<Option<usize>>,
    fade: Option<Fade>,
    /// The seconds after which it has fired and waits again.
    pub ends: Option<f64>,
    /// The cloth of both, one behind the other: they show one simulation.
    pub woven: Option<Woven>,
    pub shell: Shell,
    /// The seconds after which the shell leaves it.
    pub leaves: f64,
    pub cannon: Cannon,
    pub blows: Vec<Shipped>,
    pub burns: Vec<Shipped>,
    /// The file of the earth under them.
    pub earth: Option<Vec<u8>>,
    /// Anno 1800 alone has one.
    pub airship: Option<airship::Files>,
    /// What one has to know of that of Anno 117; the rest is read when it is wanted.
    pub volcano: Option<Volcano>,
}

/// What a gun and its crew do now.
pub struct Does<'a> {
    /// 0: they wait, 1: they fire; how long already, and what is left of what they did before.
    pub figure: usize,
    pub seconds: f64,
    pub before: Option<Before<'a>>,
}

/// What the assets say of a projectile: its angle in degrees and its speed over the ground.
pub struct Projectile {
    pub model: String,
    pub angle: f64,
    pub speed: Option<f64>,
}

/// What the assets say of a gun.
struct Said {
    /// The number of its projectile.
    projectile: i64,
    shell: String,
    /// Degrees.
    angle: f64,
    after: Option<f64>,
    stands: String,
}

pub struct Assets {
    text: Vec<u8>,
    entries: Vec<Entry>,
}

impl Assets {
    pub fn text(&self) -> &[u8] {
        &self.text
    }

    pub fn read(game: &Game, file: &str, tag: &str) -> Result<Self, String> {
        let text = game.bytes(file)?;
        let found = Wanted::new(b"", tag.as_bytes())
            .and_then(|wanted| entries(&text, &wanted, Reading::Bytes));
        let entries = found.ok_or_else(|| format!("{file}: not readable"))?;
        Ok(Self { text, entries })
    }

    fn node(&self, own: &Entry) -> Node {
        Node::read(&String::from_utf8_lossy(&self.text[own.start as usize..own.end as usize]))
    }

    /// The first with the tag whose *name* says *cfg*.
    fn with(&self, name: &str, cfg: &str) -> Option<Node> {
        let tagged = self.entries.iter().filter(|own| own.tags != 0).map(|own| self.node(own));
        tagged
            .into_iter()
            .find(|own| own.find(name).is_some_and(|own| resolved("", &own.text) == cfg))
    }

    /// Those with the tag in which that *word* stands.
    pub fn tagged(&self, word: &str) -> impl Iterator<Item = Node> {
        let has = move |own: &&Entry| {
            let text = &self.text[own.start as usize..own.end as usize];
            own.tags != 0 && String::from_utf8_lossy(text).contains(word)
        };
        self.entries.iter().filter(has).map(|own| self.node(own))
    }

    /// What a projectile is; what it leaves out, that on which it is based says.
    pub fn projectile(&self, guid: &str) -> Option<Projectile> {
        let (mut model, mut angle, mut speed) = (None, None, None);
        let (mut guid, mut seen) = (guid.trim().parse::<i64>().ok()?, Vec::new());
        while guid >= 0 && !seen.contains(&guid) {
            seen.push(guid);
            let Some(entry) = self.entries.iter().find(|own| own.guid == guid) else { break };
            let node = self.node(entry);
            let said = |name: &str| {
                node.find(name).map(|own| own.text.clone()).filter(|text| !text.is_empty())
            };
            model = model.or_else(|| said("filename").map(|own| resolved("", &own)));
            angle = angle.or_else(|| said("shotangle")?.parse::<f64>().ok());
            speed = speed.or_else(|| said("projectilespeed")?.parse::<f64>().ok());
            guid = entry.base;
        }
        let angle = angle.filter(|angle| 0.0 < *angle && *angle < 90.0)?;
        Some(Projectile { model: model?, angle, speed: speed.filter(|own| *own > 0.0) })
    }
}

pub fn text(node: &Node, name: &str) -> String {
    node.find(name).map_or(String::new(), |own| own.text.clone())
}

pub fn missing(what: &str) -> String {
    format!("NOT FOUND: {what}")
}

/// The first dummy of that *group*.
fn dummy(cfg: &str, (names, group): (&Muzzles, &str), game: &Game) -> Option<Place> {
    let mut all = dummies(cfg, game).into_iter();
    all.find(|(name, _)| names.group(name) == group).map(|own| own.1)
}

/// The corners of what does not let anything through, *seconds* after it began to play, as the
/// viewer has them.
pub fn placed(figure: &Figure, seconds: f64) -> Vec<Way> {
    let mut bones: Vec<Matrix> = Vec::new();
    figure.pose(seconds, &mut bones);
    let bones: Vec<_> = bones.iter().map(|own| figure.stands_at(own)).collect();
    let all: Vec<Way> = figure.corners(&bones).collect();
    let solid = figure.blocks.iter().filter(|own| figure.looks[own.material].alpha != Alpha::Blend);
    solid
        .flat_map(|own| &all[own.corners.start as usize..own.corners.end as usize])
        .copied()
        .collect()
}

pub fn around(places: &[Way]) -> Block {
    let pick = |pick: fn(f64, f64) -> f64, none: f64| {
        std::array::from_fn(|axis| places.iter().map(|own| own[axis]).fold(none, pick))
    };
    Block { low: pick(f64::min, f64::INFINITY), high: pick(f64::max, f64::NEG_INFINITY) }
}

pub fn middle(places: &[Way]) -> Option<Way> {
    let many = places.len() as f64;
    let sum = |axis: usize| places.iter().map(|own| own[axis]).sum::<f64>();
    (!places.is_empty()).then(|| std::array::from_fn(|axis| sum(axis) / many))
}

/// The places *before* of the triangles that are not there any more *after*.
pub fn vanishes(before: &[Way], after: &[Way]) -> Vec<Way> {
    let side = |own: &[Way; 3]| {
        (0..3).map(|at| length(minus(own[at], own[(at + 1) % 3]))).fold(0.0, f64::max)
    };
    let both = before.as_chunks().0.iter().zip(after.as_chunks().0);
    both.filter(|(here, there)| side(here) > 1e-6 && side(there) < 1e-6)
        .flat_map(|(here, _)| here.iter().copied())
        .collect()
}

/// The second of the sequence *id* at which what is in the folder *what* leaves the hand or the
/// sling: they hold it only while the sequence raises the bits that it waits for.
pub fn leaves(root: &Node, sequences: &Sequences, id: i64, what: &str) -> Option<f64> {
    let holds = |own: &&Node| resolved("", own.value("filename")).contains(what);
    let holds = root.entries("files", "FILE").find(holds).map_or(0, Node::need);
    let own = sequences.all.iter().find(|own| own.id == id)?;
    let raised = own.raised.iter().filter(|raised| raised.bits & holds != 0);
    raised.map(|raised| raised.end / own.speed).reduce(f64::min)
}

/// The sounds in the track of that sequence, each with its seconds from *leaves* on. Without those that go on: no gun
/// has one.
fn track(sequences: &Sequences, id: i64, leaves: f64) -> Vec<(f64, i64)> {
    let Some(own) = sequences.all.iter().find(|own| own.id == id) else { return Vec::new() };
    let once = own.sounds.iter().filter(|sound| !sound.is_looped);
    once.map(|sound| (sound.start / own.speed - leaves, sound.guid)).collect()
}

/// The cloth of two figures of one file, the second behind so many *corners* of the first: it
/// shows what the first does.
fn together(first: Option<Woven>, second: Option<Woven>, corners: u32) -> Option<Woven> {
    let (Some(mut own), Some(second)) = (first, second) else { return None };
    let count = own.pieces.len();
    for (at, mut piece) in second.pieces.into_iter().enumerate() {
        piece.first += corners;
        let like = own.pieces[..count].get(at);
        let like = like.filter(|own| own.sheet.rest == piece.sheet.rest);
        piece.shows = like.map_or(piece.shows + count, |own| own.shows);
        own.pieces.push(piece);
    }
    Some(own)
}

impl Shell {
    pub fn read(reads: &mut Reads, cfg: &str, is_round: bool) -> Result<Self, String> {
        let figure = Figure::read(reads, cfg, &[], None)?;
        let block = around(&placed(&figure, 0.0));
        let [long, high, deep] = std::array::from_fn(|axis| block.high[axis] - block.low[axis]);
        let tip = if is_mirrored(reads.game.which) { -1.0 } else { 1.0 };
        let (middle, thick) = (block.middle(), 0.5 * f64::max(high, deep));
        Ok(Self { figure, middle, long, thick, tip, is_round })
    }
}

impl Artillery {
    /// The second of its waiting at which the gun with that *number* begins. Anno 1800 draws a
    /// whole number of ms from 0 to the length of a looped sequence for each object (0x141069e3c).
    /// How Anno 117 does it is UNKNOWN: there it is the viewer's choice.
    pub fn starts(&self, number: usize) -> f64 {
        match self.waits.loops().map(|own| own.length) {
            Some(round) if !self.is_117 => {
                let share = f64::from(Dice::of(&format!("gun {number}")).roll());
                (share / 2.0_f64.powi(32) * (round * 1000.0 + 1.0)).floor() / 1000.0
            }
            _ => 1.7 * number as f64,
        }
    }

    /// What they do so many seconds *since* they began to fire, less than 0: not yet; they had
    /// *waited* for so long now if they had not.
    pub fn does(&self, since: f64, waited: f64) -> Does<'_> {
        if since < 0.0 {
            return Does { figure: 0, seconds: waited, before: None };
        }
        // What follows on a sequence that is over is not faded in, see `fades`.
        if let Some(rests) = self.ends.map(|ends| since - ends).filter(|rests| *rests >= 0.0) {
            return Does { figure: 0, seconds: rests, before: None };
        }
        let share = fades::left(since, self.fade);
        let before = Before { figure: &self.waits, same: &self.same, seconds: waited, share };
        Does { figure: 1, seconds: since, before: (share > 0.0).then_some(before) }
    }

    /// The corners that they have in both, one of `fires` and one of `waits`.
    #[cfg(test)]
    pub fn both(&self) -> Vec<[usize; 2]> {
        self.fires.both(&self.same, &self.waits)
    }

    /// That of the game in *folder*.
    /// *struck*: see `Model::struck`.
    pub fn read(folder: &Path, struck: &HashMap<i64, Vec<String>>) -> Result<Self, String> {
        let game = Game::shared(folder)?;
        let mut reads = Reads::new(&game)?;
        let own = match game.which {
            Which::Anno1800 => Self::of_1800(&mut reads),
            Which::Anno117 => Self::of_117(&mut reads, struck),
        }?;
        for figure in [&own.waits, &own.fires, &own.shell.figure] {
            figure.left_out.iter().for_each(|why| crate::window::say(&format!("a gun: {why}")));
        }
        Ok(own)
    }

    fn of_1800(reads: &mut Reads) -> Result<Self, String> {
        let game = reads.game;
        let assets = Assets::read(game, ASSETS_1800, "<TurretCfg")?;
        let gun = assets.with("turretcfg", TURRET).ok_or_else(|| missing("the monster gun"))?;
        let shell = assets.projectile(&text(&gun, "projectileasset"));
        let Projectile { model: shell, angle, .. } = shell.ok_or_else(|| missing("its shell"))?;
        let after = text(&gun, "emitprojectiletimeafterstartanimation").parse().ok();
        let said = Said {
            projectile: text(&gun, "projectileasset").trim().parse().unwrap_or(0),
            shell,
            angle,
            after,
            stands: resolved("", &text(&gun, "filename")),
        };
        let numbers = named::of_1800(&assets.text);
        let ids = BY_1800.map(|name| numbers.get(name).copied());
        let [Some(waits), Some(fires)] = ids else { return Err(missing("its sequences")) };
        let names = Muzzles::read(game)?;
        let place = dummy(&said.stands, (&names, &names.turret), game);
        let end = dummy(TURRET, (&names, &names.muzzle), game);
        let (place, end) = place.zip(end).ok_or_else(|| missing("its muzzle"))?;
        let label = "the turret of the gun".to_owned();
        let mount = [Mount { cfg: TURRET.into(), place, joint: None, label }];
        // The muzzle looks along its x. The viewer sees Anno 1800 from the other side.
        let mut whole = place;
        whole.then(end);
        let ([x, y, z], out) = (whole.position, whole.matrix());
        let mut read = |id| Figure::with_cloth(reads, &said.stands, &mount, id);
        let (waits, fires) = (read(waits)?, read(fires)?);
        let leaves = said.after.ok_or_else(|| missing("when the shell leaves it"))?;
        let out = [-out[0], out[1], out[2]];
        let mut own = Self::with(reads, waits, fires, &said, leaves, [-x, y, z], out)?;
        let airship = airship::Files::read(reads, &assets);
        let tells = |why: &String| crate::window::say(&format!("no airship: {why}"));
        own.airship = airship.inspect_err(tells).ok();
        let tells = |why: &String| crate::window::say(&format!("a hit is left out: {why}"));
        let hits = Kind::misses(&said.shell, game, &numbers);
        own.hits = hits.inspect_err(tells).unwrap_or_default();
        Ok(own)
    }

    fn of_117(reads: &mut Reads, struck: &HashMap<i64, Vec<String>>) -> Result<Self, String> {
        let game = reads.game;
        let assets = Assets::read(game, ASSETS_117, "<ProjectileGUID")?;
        let gun = assets.with("modelpath", ONAGER).ok_or_else(|| missing("the onager"))?;
        let guid = text(&gun, "projectileguid");
        let shell = assets.projectile(&guid);
        let shell = shell.ok_or_else(|| missing("the stone of the onager"))?;
        let projectile = guid.trim().parse().map_err(|_| missing("the stone of the onager"))?;
        let Projectile { model: shell, angle, .. } = shell;
        let said = Said { projectile, shell, angle, after: None, stands: ONAGER.into() };
        let own = reads.root(&game.loaded_cfg(ONAGER))?;
        let (root, sequences) = &*own;
        let names = Names::of_117(game)?;
        let ids = BY_117.map(|name| names.first(sequences, name));
        let [Some(waits), Some(fires)] = ids else { return Err(missing("its sequences")) };
        let gone = leaves(root, sequences, fires, STONE)
            .ok_or_else(|| missing("when the stone leaves the sling"))?;
        let shot = Leaves::read(game, ONAGER, fires)?;
        let tells = track(sequences, fires, shot.seconds);
        let mut read = |id| Figure::with_cloth(reads, ONAGER, &[], id);
        let (waits, (fires, hung)) = (read(waits)?, read(fires)?);
        // Over the ground it goes as the stone does before, and up as the assets say.
        let (leaves, gone) = (gone, placed(&fires, gone + STEP));
        let stone = |at: f64| middle(&vanishes(&placed(&fires, at), &gone));
        let (before, now) = (stone(leaves - 3.0 * STEP), stone(leaves - STEP));
        let (before, now) = before.zip(now).ok_or_else(|| missing("the stone in the sling"))?;
        let muzzle = shot.place;
        crate::window::say(&format!(
            "the onager: the stone is gone from the sling at {leaves:.3} s, last at {now:.3?}; the game's leaves at \
             {:.3} s from {muzzle:.3?}",
            shot.seconds
        ));
        let [x, _, z] = minus(now, before);
        let flat = x.hypot(z);
        if flat == 0.0 {
            return Err(missing("where the onager throws to"));
        }
        let (up, along) = said.angle.to_radians().sin_cos();
        let way = [x / flat * along, up, z / flat * along];
        let mut own = Self::with(reads, waits, (fires, hung), &said, shot.seconds, muzzle, way)?;
        own.tells = tells;
        let files = struck.get(&said.projectile).into_iter().flatten();
        let read = |cfg: &String| Kind::read(cfg, game);
        let tells = |why: &String| crate::window::say(&format!("a hit is left out: {why}"));
        own.hits = files.filter_map(|cfg| read(cfg).inspect_err(tells).ok()).collect();
        let tells = |why: &String| crate::window::say(&format!("no volcano: {why}"));
        own.volcano = volcano::numbers(game, &names).inspect_err(tells).ok();
        Ok(own)
    }

    fn with(
        reads: &mut Reads,
        (waits, hung): (Figure, Option<Woven>),
        (fires, too): (Figure, Option<Woven>),
        said: &Said,
        leaves: f64,
        muzzle: Way,
        way: Way,
    ) -> Result<Self, String> {
        let long = length(way);
        let cannon = Cannon {
            muzzle,
            way: way.map(|own| own / long),
            angle: said.angle.to_radians(),
            block: around(&placed(&waits, 0.0)),
        };
        let is_117 = reads.game.which == Which::Anno117;
        let shell = Shell::read(reads, &said.shell, is_117)?;
        let effects = |cfg| Shipped::all(reads.game, cfg);
        let (blows, burns) = match is_117 {
            false => (effects(BLOWS_1800)?, Vec::new()),
            true => (Vec::new(), effects(BURNS_117)?),
        };
        let earth = if is_117 { EARTH_117 } else { EARTH_1800 };
        let earth = reads.game.bytes(earth).map_err(|why| {
            crate::window::say(&format!("no earth under the guns: {why}"));
        });
        let woven = together(hung, too, (waits.numbers.len() / EACH) as u32);
        let hits = Vec::new();
        let fade = Fade::read(reads.game);
        let tells = |why: &String| crate::window::say(&format!("no fading of a gun: {why}"));
        Ok(Self {
            projectile: said.projectile,
            is_117,
            tells: Vec::new(),
            hits,
            same: fires.same_in(&waits),
            fade: fade.inspect_err(tells).ok(),
            ends: fires.ends(),
            waits,
            fires,
            woven,
            shell,
            leaves,
            cannon,
            blows,
            burns,
            earth: earth.ok(),
            airship: None,
            volcano: None,
        })
    }
}
