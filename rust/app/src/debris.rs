//! The pieces that a building breaks into where something heavy lands, on the card: app/debris.py
//! and what app/floor_dust.py does with it. The pictures of the cracks come with them. How they fly says anno_effects::chips.
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Instant;

use anno_effects::chips::{self, Chip, FLOOR, Feel, PIECE, STONES, Site, TIMBER, Wall};
use anno_effects::falling::Contact;
use anno_effects::shape::{Block, Pose, Way};
use anno_effects::shards::{self, Pane};
use anno_files::game::Which;
use anno_render::fetched::Rounds;
use anno_render::looks::{Looks, Shared};
use anno_render::renderer::{Frame, Renderer};
use anno_render::scars::{Lies, Scars};
use anno_render::scene::{self, Corners, Settings};
use anno_render::sun_shadow::SunShadow;

use crate::card::address;
use crate::model::Model;
use crate::own_bits::OwnBits;
use crate::panes::Panes;
use crate::picture::bound::{Makes, TURN};
use crate::pieces::Pieces;
use crate::rubble::{Off, Rubble};
use crate::turns;

const LOOKS: usize = 400; // triangles of a piece that are looked at
const FAIR: f64 = 0.04; // of what lands: so much of it is made of something that breaks off it
const GOES: f64 = 0.6; // of the way home: what is still there then does not come back
const MOST: usize = 160; // of one kind at one time, more than all shards of glass

/// The walls of the pieces and what is on them.
pub struct Walls {
    walls: Vec<Vec<[Way; 3]>>,
    /// How many triangles of each material each piece has.
    counts: Vec<HashMap<usize, usize>>,
    /// The names of the textures, in small letters without their folder.
    names: Vec<String>,
    /// It is a ship, of wood.
    is_ship: bool,
}

impl Walls {
    pub fn of(model: &Model, pieces: &Pieces) -> Self {
        let mut own = Self {
            walls: vec![Vec::new(); pieces.blocks.len()],
            counts: vec![HashMap::new(); pieces.blocks.len()],
            names: Vec::new(),
            is_ship: model.dust.as_ref().is_some_and(|own| own.splashes.is_some()),
        };
        own.names = model
            .looks
            .iter()
            .map(|own| {
                let name = own.diffuse.as_deref().unwrap_or_default().to_lowercase();
                name.rsplit('/').next().unwrap_or_default().to_owned()
            })
            .collect();
        let (from, each) =
            if model.rest.is_empty() { (&model.numbers, model.each) } else { (&model.rest, 3) };
        let mut many = vec![0; pieces.blocks.len()];
        for &piece in &pieces.split.piece_of {
            many[piece as usize] += 1;
        }
        let mut seen = vec![0_usize; pieces.blocks.len()];
        for block in &model.blocks {
            for triangle in block.corners.start as usize / 3..block.corners.end as usize / 3 {
                let piece = pieces.split.piece_of[triangle] as usize;
                *own.counts[piece].entry(block.material).or_default() += 1;
                seen[piece] += 1;
                if !seen[piece].is_multiple_of((many[piece] / LOOKS).max(1)) {
                    continue;
                }
                let wall = [0, 1, 2].map(|corner| {
                    let at = model.first_like[3 * triangle + corner] as usize * each;
                    [0, 1, 2].map(|axis| f64::from(from[at + axis]))
                });
                if chips::out_of(&wall).is_some() {
                    own.walls[piece].push(wall);
                }
            }
        }
        own
    }

    /// Those at the seam of what these *pieces* are, in the *block*.
    fn seam(&self, pieces: &[usize], block: &Block) -> Vec<Wall> {
        let all: Vec<[Way; 3]> =
            pieces.iter().flat_map(|&own| self.walls[own].iter().copied()).collect();
        chips::seam(&all, block.low, block.high)
    }

    fn breaks(&self, off: Off, pieces: &[usize]) -> bool {
        if matches!(off, Off::All | Off::Land) {
            return off == Off::All || !self.is_ship;
        }
        let mut sums: HashMap<usize, usize> = HashMap::new();
        for (&material, &many) in pieces.iter().flat_map(|&own| &self.counts[own]) {
            *sums.entry(material).or_default() += many;
        }
        let all: usize = sums.values().sum();
        let fair = |own: &(&usize, &usize)| *own.1 as f64 > FAIR * all as f64;
        let has = |own: usize| match off {
            Off::Own(look) => look == own,
            _ => off.words().iter().any(|word| self.names[own].contains(word)),
        };
        sums.iter().filter(fair).any(|own| has(*own.0))
    }
}

/// Something that lands, or will.
#[derive(Clone)]
pub struct Throw {
    pub pieces: Vec<usize>,
    pub block: Block,
    /// How far it is from its place.
    pub under: Way,
    pub contact: Option<Contact>,
    /// How many bits fly: 1 is a whole floor.
    pub share: f64,
    /// They are the rubble of a building that is taken apart.
    pub stays: bool,
    /// It lands so many seconds from now, and the bits go into its joint.
    pub ahead: Option<f64>,
}

const BITS: u8 = 2;
const MARKS: u8 = 3;

/// What is on the card.
struct Ready {
    /// Of the last picture; empty: nothing flew.
    bones: Vec<[f32; 16]>,
    renderer: Renderer,
    kinds: Vec<chips::Kind>,
    offs: Vec<Off>,
    scars: Scars,
    /// Pictures since it is there: the driver ends its work on programs and textures only when they
    /// are drawn first, which would hold up the middle of a show. So both are drawn unseen before,
    /// each in a picture of its own: `BITS`, `MARKS`.
    pictures: u8,
}

/// Do that; with --times it is told how long it took.
fn timed<T>(what: &str, does: impl FnOnce() -> T) -> T {
    let begins = Instant::now();
    let done = does();
    if crate::told("--times").next().is_some() {
        let took = begins.elapsed().as_secs_f64() * 1000.0;
        println!("debris: {what} {took:.1} ms");
    }
    done
}

/// What it has on the card while it comes: given back when it is given up.
struct Half(Option<(Renderer, Looks)>);

impl Drop for Half {
    fn drop(&mut self) {
        if let Some((mut renderer, mut looks)) = self.0.take() {
            looks.textures.forget(renderer.gl());
            renderer.forget();
        }
    }
}

/// Bring it to the card. In a work of `turns` it stops between its pictures, and wherever the
/// driver takes long.
fn made(own: &Rubble) -> Result<Ready, String> {
    let find = |name: &str| address(name).map_or(std::ptr::null(), |own| own.cast());
    // The context stays current in this thread as long as there is a Card.
    // SAFETY: its context stays current in this thread as long as there is a Card, and `find` gives
    // the functions of that context.
    let renderer = timed("its renderer", || unsafe { Renderer::beside(&find) })?;
    let mut looks = Looks::new(renderer.gl(), None).ok_or("no texture")?;
    looks.textures.fetches = true;
    let mut half = Half(Some((renderer, looks)));
    let (renderer, looks) = half.0.as_mut().ok_or("nothing")?;
    renderer.surface_shader = own.surface.as_deref().cloned();
    let mut rounds = Rounds::default();
    // The card is asked for the next one when it has ended the last.
    let mut ends_round = |renderer: &Renderer| {
        rounds.begins(renderer.gl());
        let rounds = std::cell::RefCell::new(&mut rounds);
        anno_render::pause::until(|| rounds.borrow_mut().is_over(renderer.gl()));
    };
    let read = |name: &str| own.pictures.get(name).map(|own| own.as_slice());
    // No bit of a wall has water or relief.
    let (waters, rules) = Default::default();
    let shared = Shared { waters: &waters, rules: &rules, rooms: None, has_stone: false };
    let mut materials = Vec::new();
    for look in &own.looks {
        // One picture at a time, or three large ones would come at once: it stays for the material.
        for name in [&look.diffuse, &look.normal, &look.metallic].into_iter().flatten() {
            let alone = anno_files::material::Material {
                diffuse: Some(name.clone()),
                ..Default::default()
            };
            looks.material(renderer.gl(), &alone, &shared, read);
            ends_round(renderer);
        }
        materials.push(looks.material(renderer.gl(), look, &shared, read));
        ends_round(renderer);
    }
    // What tells how deep a wall's relief is: the bits have none.
    let is_relief =
        |name: &&String| own.looks.iter().any(|look| look.layers.height.as_ref() == Some(*name));
    for name in looks.left_out.iter().filter(|name| !is_relief(name)) {
        crate::window::say(&format!("NOT DRAWN: the texture {name} of the debris"));
    }
    let marks = own.scars.each_ref().map(|own| {
        let found = looks.textures.shipped(renderer.gl(), own.as_ref()?);
        ends_round(renderer);
        found
    });
    let scars = timed("the scars", || Scars::new(renderer.gl(), marks))?;
    anno_render::pause::gives();
    // Every copy hangs on a bone of its own.
    let all = own.kinds.len() * MOST;
    let copies: Vec<[f32; 4]> = (0..all).map(|bone| [bone as f32, 0.0, 0.0, 0.0]).collect();
    let blocks = own.blocks.iter().map(|(kind, block)| {
        let first = (kind * MOST) as u32;
        scene::Block { copies: Some(first..first + MOST as u32), ..block.clone() }
    });
    let corners = Corners {
        skinned: true,
        numbers: &own.numbers,
        first_like: &own.first_like,
        copies: &copies,
        ..Corners::default()
    };
    let blocks = blocks.collect();
    timed("its mesh and programs", || renderer.model(&corners, blocks, materials))?;
    let (renderer, _) = half.0.take().ok_or("nothing")?;
    let (kinds, offs) = (own.kinds.clone(), own.offs.clone());
    Ok(Ready { renderer, kinds, offs, scars, pictures: 0, bones: Vec::new() })
}

type Known = Vec<(PathBuf, Arc<Rubble>)>;
static KNOWN: Mutex<Known> = Mutex::new(Vec::new());

/// That of the game in *folder*, which stays in memory for the next model.
fn rubble(folder: PathBuf) -> Result<Arc<Rubble>, String> {
    // Whoever comes while it is read waits for it.
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(own) = known.iter().find(|own| own.0 == folder) {
        return Ok(own.1.clone());
    }
    let own = Arc::new(Rubble::read(&folder)?);
    known.push((folder, own.clone()));
    Ok(own)
}

fn fails(why: String) {
    crate::window::say(&format!("no debris: {why}"));
}

pub struct Debris {
    coming: Option<Receiver<Result<Arc<Rubble>, String>>>,
    /// What was read and is not on the card yet, and the work that brings it there.
    read: Option<Arc<Rubble>>,
    work: Option<Makes<Ready>>,
    ready: Option<Ready>,
    /// No picture was drawn yet: the first one has enough to do.
    is_new: bool,
    contacts: Contacts,
    clock: f64,
    home: f64,
}

/// Inputs of one step or pane burst, retained only while the rubble loads.
struct Pending {
    at: f64,
    thrown: Vec<Throw>,
    panes: Vec<Pane>,
}

struct Contacts {
    pending: Vec<Pending>,
    walls: Walls,
    panes: Panes,
    /// The pieces whose panes are gone in this show.
    burst: BTreeSet<usize>,
    feel: &'static Feel,
    diagonal: f64,
    chips: Vec<Chip>,
    chance: u64,
}

impl Debris {
    /// For a model of the game *which* in *folder*, None: nothing breaks off it. It is read
    /// beside the drawing.
    pub fn new(
        folder: Option<PathBuf>,
        which: Option<Which>,
        (walls, panes, bits): (Walls, Panes, OwnBits),
        diagonal: f64,
    ) -> Self {
        let coming = folder.map(|folder| {
            let (tell, told) = mpsc::channel();
            // When nobody waits for them any more they are not needed.
            thread::spawn(move || {
                tell.send(rubble(folder).map(|own| {
                    let mut own = Rubble::clone(&own);
                    bits.joins(&mut own);
                    Arc::new(own)
                }))
            });
            told
        });
        Self {
            coming,
            read: None,
            work: None,
            ready: None,
            is_new: true,
            contacts: Contacts {
                pending: Vec::new(),
                walls,
                panes,
                burst: BTreeSet::new(),
                feel: if which == Some(Which::Anno117) { &STONES } else { &TIMBER },
                diagonal,
                chips: Vec::new(),
                chance: 0x9E37_79B9_7F4A_7C15,
            },
            clock: 0.0,
            home: 0.0,
        }
    }

    /// Bring a bit more of it to the card when it is read; *waits*: until all is there.
    pub fn comes(&mut self, waits: bool) {
        if std::mem::take(&mut self.is_new) && !waits {
            return;
        }
        let came = self.coming.as_ref().and_then(|coming| match waits {
            true => Some(coming.recv().unwrap_or_else(|_| Err("reading failed".into()))),
            false => match coming.try_recv() {
                Ok(read) => Some(read),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => Some(Err("reading failed".into())),
            },
        });
        if let Some(came) = came {
            self.coming = None;
            self.read = came.map_err(fails).ok();
            if self.read.is_none() {
                self.begin_show();
            }
        }
        if self.work.is_none() {
            let Some(own) = self.read.clone() else { return };
            // A building that is on its way to the hand goes first.
            if !waits && !turns::is_free() {
                return;
            }
            let work = turns::is_free().then(|| Makes::new(move || made(&own)));
            self.work = work.and_then(Result::ok);
        }
        let done = match &mut self.work {
            Some(own) => own.goes((!waits).then_some(TURN)),
            None => self.read.as_deref().map(made), // no turns here: all of it now
        };
        if let Some(done) = done {
            (self.work, self.read) = (None, None);
            if crate::told("--times").next().is_some() {
                println!("debris: its longest turns, ms: {}", turns::longest(6).join("; "));
            }
            self.ready = done.map_err(fails).ok();
            if self.ready.is_none() {
                self.begin_show();
            }
        }
    }

    /// Something else is to come to the card first: it begins again after that.
    pub fn steps_aside(&mut self) {
        self.work = None;
    }

    /// Its scene goes: what is not there yet does not come any more.
    pub fn gives_up(&mut self) {
        (self.work, self.read, self.coming) = (None, None, None);
        self.begin_show();
    }

    /// A new show can replace the previous one without going through ends().
    pub fn begin_show(&mut self) {
        self.contacts.pending.clear();
        self.contacts.burst.clear();
    }

    /// Go on by *seconds*, in which that was thrown; the share *home* of the way home is over.
    pub fn step(&mut self, seconds: f64, thrown: &[Throw], home: f64) {
        self.comes(false);
        self.clock += seconds;
        self.home = home;
        self.contact(thrown, Vec::new());
    }

    /// Keep pane positions from the frame of impact, even if the wall has since moved.
    pub fn bursts(&mut self, pieces: &[usize], poses: &[Pose]) {
        if self.ready.is_none() && self.coming.is_none() && self.read.is_none() {
            return;
        }
        let fresh: Vec<_> =
            pieces.iter().copied().filter(|&i| self.contacts.burst.insert(i)).collect();
        let panes = self.contacts.panes.at(&fresh, poses);
        if !panes.is_empty() {
            self.contact(&[], panes);
        }
    }

    fn contact(&mut self, thrown: &[Throw], panes: Vec<Pane>) {
        if let Some(ready) = &self.ready {
            self.contacts.play((&ready.kinds, &ready.offs), self.clock, thrown, &panes);
        } else if (self.coming.is_some() || self.read.is_some())
            && (!thrown.is_empty() || !panes.is_empty())
        {
            self.contacts.pending.push(Pending { at: self.clock, thrown: thrown.to_vec(), panes });
        }
    }
}

impl Contacts {
    fn play(
        &mut self,
        kinds: (&[chips::Kind], &[Off]),
        now: f64,
        thrown: &[Throw],
        panes: &[Pane],
    ) {
        // Replay in order so chance, expiry and the simultaneous chip limit match a warm load.
        for own in std::mem::take(&mut self.pending) {
            self.apply(kinds, own.at, &own.thrown, &own.panes);
        }
        self.apply(kinds, now, thrown, panes);
    }

    fn apply(
        &mut self,
        (kinds, offs): (&[chips::Kind], &[Off]),
        at: f64,
        thrown: &[Throw],
        panes: &[Pane],
    ) {
        chips::left(&mut self.chips, at);
        let own = &mut self.chance;
        let mut chance = || {
            *own ^= *own << 13;
            *own ^= *own >> 7;
            *own ^= *own << 17;
            (*own >> 11) as f64 / (1_u64 << 53) as f64
        };
        for own in thrown {
            let fits = |kind: usize| self.walls.breaks(offs[kind], &own.pieces);
            let numbers = chips::fitting(kinds, fits);
            let walls = self.walls.seam(&own.pieces, &own.block);
            let site = Site {
                height: own.block.low[1],
                under: own.under,
                contact: own.contact,
                diagonal: self.diagonal,
                starts: at + own.ahead.unwrap_or(0.0),
            };
            let floor = if own.ahead.is_some() { (FLOOR / 2.0).floor() } else { FLOOR };
            let count = chips::many(PIECE, floor, own.share);
            let feel = (self.feel, own.stays);
            let found = chips::thrown(&walls, (kinds, &numbers), count, site, feel, &mut chance);
            self.chips.extend(match own.ahead {
                Some(_) => chips::coming(found),
                None => chips::one_by_one(found, kinds, &mut chance),
            });
        }
        if !panes.is_empty() {
            let glass: Vec<_> = (0..offs.len()).filter(|&i| offs[i] == Off::Glass).collect();
            let when = (self.diagonal, at);
            self.chips.extend(shards::thrown(
                panes,
                self.panes.each,
                (kinds, &glass),
                when,
                &mut chance,
            ));
        }
        chips::left(&mut self.chips, at);
    }
}

impl Debris {
    /// The show is over: what lies there vanishes, or it is home already.
    pub fn ends(&mut self) {
        if self.home >= GOES {
            self.contacts.chips.clear();
        }
        chips::released(&mut self.contacts.chips, self.clock);
        self.begin_show();
        self.home = 0.0;
    }

    /// What lays cracks and dust on the ground, when it is there.
    pub fn scars(&mut self) -> Option<&mut Scars> {
        self.ready.as_mut().map(|own| &mut own.scars)
    }

    /// The scars in the one picture in which they have to be drawn unseen, with nothing that lies.
    pub fn new_scars(&mut self) -> Option<(&mut Scars, Lies)> {
        let ready = self.ready.as_mut().filter(|own| own.pictures == MARKS)?;
        let zero = [0.0; 2];
        let lies = Lies {
            scars: Vec::new(),
            ground: 0.0,
            middle: zero,
            half: zero,
            high: 0.0,
            shown: 0.0,
            color: [0.0; 3],
        };
        Some((&mut ready.scars, lies))
    }

    pub fn is_seen(&self) -> bool {
        !self.contacts.chips.is_empty()
    }

    /// Put them where they are in this picture, before the shadows are drawn. What casts them, and
    /// whether it moved; None: there is nothing.
    pub fn poses(&mut self) -> Option<(&mut Renderer, bool)> {
        let ready = self.ready.as_mut()?;
        // Once more after the last one: its shadow has to go.
        if self.contacts.chips.is_empty() && ready.bones.is_empty() {
            return None;
        }
        let mut bones = vec![[0.0_f32; 16]; ready.kinds.len() * MOST];
        let mut taken = vec![0; ready.kinds.len()];
        for own in &self.contacts.chips {
            if taken[own.kind] == MOST {
                continue; // there is no bone left for it
            }
            let place = own.kind * MOST + taken[own.kind];
            taken[own.kind] += 1;
            let stands = own.bit.stands(self.clock, self.contacts.diagonal, self.home);
            bones[place] = stands.map(|own| own as f32);
        }
        let moved = ready.bones != bones;
        if moved {
            ready.renderer.pose(&bones);
        }
        ready.bones = if self.contacts.chips.is_empty() { Vec::new() } else { bones };
        Some((&mut ready.renderer, moved))
    }

    /// After `poses`.
    pub fn draw(&mut self, (settings, sun): (&Settings, Option<&SunShadow>)) -> Result<(), String> {
        let Some(ready) = &mut self.ready else { return Ok(()) };
        ready.pictures = ready.pictures.saturating_add(1);
        // The first time also without any: bones of nothing but zeros show nothing.
        if self.contacts.chips.is_empty() {
            if ready.pictures != BITS {
                return Ok(());
            }
            ready.renderer.pose(&vec![[0.0; 16]; ready.kinds.len() * MOST]);
        }
        ready.renderer.under(sun);
        ready.renderer.draw_solid(&Frame { settings, scrolled: 0.0 })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(game: Which) -> Debris {
        let wall = [[2.0, 0.0, -1.0], [2.0, 0.0, 1.0], [2.0, 4.0, 0.0]];
        let walls = Walls {
            walls: vec![vec![wall]],
            counts: vec![HashMap::new()],
            names: Vec::new(),
            is_ship: false,
        };
        let pane = Pane { place: [2.0, 3.0, 0.0], out: [1.0, 0.0, 0.0] };
        let panes = Panes { of: vec![vec![pane]], each: 1 };
        Debris::new(None, Some(game), (walls, panes, OwnBits::default()), 10.0)
    }

    fn hit(ahead: Option<f64>) -> Throw {
        Throw {
            pieces: vec![0],
            block: Block { low: [-2.0, 0.0, -1.0], high: [2.0, 4.0, 1.0] },
            under: [0.5, 0.0, 0.0],
            contact: None,
            share: 1.0,
            stays: false,
            ahead,
        }
    }

    #[test]
    fn different_bodies_of_one_group_replay_once_at_their_own_contacts() {
        let kinds = [chips::Kind { long: 1.0, middle: [0.0; 3], is_tile: false }];
        let loaded = (&kinds[..], &[Off::All][..]);
        for game in [Which::Anno117, Which::Anno1800] {
            let mut late = scene(game);
            let (_reading, receiver) = mpsc::channel();
            late.coming = Some(receiver);
            let mut warm = scene(game).contacts;
            let points = [[-3.0, 0.0, 1.5], [4.0, -1.0, -3.0]];
            for (body, point) in points.into_iter().enumerate() {
                let contact = Contact { point, normal: [0.0, 1.0, 0.0], body, floor: -1.0 };
                let one = [Throw { contact: Some(contact), stays: true, ..hit(None) }];
                late.step(0.125, &one, 0.0);
                warm.play(loaded, late.clock, &one, &[]);
            }
            for now in [0.5, 1.0] {
                late.contacts.play(loaded, now, &[], &[]);
                assert_eq!(warm.chance, late.contacts.chance);
                assert_eq!(late.contacts.chips.len(), warm.chips.len());
                let count = chips::many(PIECE, FLOOR, 1.0);
                assert_eq!(warm.chips.len(), count * points.len());
                for (n, chip) in late.contacts.chips.iter().enumerate() {
                    assert_eq!(chip.bit.place, points[n / count]);
                    let expected = warm.chips[n].bit.stands(now, warm.diagonal, 0.0);
                    assert_eq!(chip.bit.stands(now, late.contacts.diagonal, 0.0), expected);
                }
            }
        }
    }

    #[test]
    fn delayed_rubble_and_glass_match_a_warm_load_in_both_games() {
        let kinds = [chips::Kind { long: 1.0, middle: [0.0; 3], is_tile: false }; 2];
        let loaded = (&kinds[..], &[Off::All, Off::Glass][..]);
        for game in [Which::Anno117, Which::Anno1800] {
            let mut late = scene(game);
            let (reading, receiver) = mpsc::channel();
            late.coming = Some(receiver);
            let mut warm = scene(game).contacts;
            let pane = Pane { place: [2.0, 2.0, 0.5], out: [1.0, 0.0, 0.0] };
            late.step(0.25, &[hit(Some(0.25))], 0.0);
            late.bursts(&[0], &[Pose::new([0.0, -1.0, 0.5], 0.0, 0.0)]);
            warm.play(loaded, 0.25, &[hit(Some(0.25))], &[]);
            warm.play(loaded, 0.25, &[], &[pane]);
            late.step(0.125, &[hit(None)], 0.0);
            late.bursts(&[0], &[]);
            warm.play(loaded, 0.375, &[hit(None)], &[]);
            assert_eq!(late.contacts.pending.len(), 3);
            drop(reading);
            for now in [0.4, 0.5, 100.0] {
                late.contacts.play(loaded, now, &[], &[]);
                warm.play(loaded, now, &[], &[]);
                assert!(late.contacts.pending.is_empty());
                assert_eq!(warm.chance, late.contacts.chance);
                let poses = |c: &Contacts| {
                    c.chips
                        .iter()
                        .map(|x| (x.kind, x.bit.starts, x.bit.stands(now, c.diagonal, 0.0)))
                        .collect::<Vec<_>>()
                };
                assert_eq!(poses(&warm), poses(&late.contacts));
                if now == 0.4 {
                    assert!(warm.chips.iter().any(|x| x.kind == 1));
                    assert!(warm.chips.iter().any(|x| x.bit.back != 0.0));
                } else {
                    assert!(warm.chips.iter().all(|x| x.bit.back == 0.0));
                }
            }
            // The pane stays on the ground until the show ends.
            assert_eq!(late.contacts.chips.len(), 1);
            assert_eq!(late.contacts.chips[0].kind, 1);
            late.clock = 100.0;
            late.ends();
            late.contacts.play(loaded, 200.0, &[], &[]);
            assert!(late.contacts.chips.is_empty());
        }
    }

    #[test]
    fn pending_contacts_cannot_cross_show_or_load_boundaries() {
        for game in [Which::Anno117, Which::Anno1800] {
            for reset in [Debris::begin_show, Debris::ends, Debris::gives_up] {
                let mut own = scene(game);
                let (_reading, receiver) = mpsc::channel();
                own.coming = Some(receiver);
                own.step(0.25, &[hit(None)], 0.0);
                own.bursts(&[0], &[]);
                assert_eq!(own.contacts.pending.len(), 2);
                reset(&mut own);
                assert!(own.contacts.pending.is_empty());
                assert!(own.contacts.burst.is_empty());
                own.bursts(&[0], &[]);
                assert_eq!(own.contacts.pending.len(), usize::from(own.coming.is_some()));
            }
            let mut own = scene(game);
            let (reading, receiver) = mpsc::channel();
            own.coming = Some(receiver);
            own.step(0.25, &[hit(None)], 0.0);
            drop(reading);
            own.step(0.25, &[hit(None)], 0.0);
            assert!(own.coming.is_none());
            assert!(own.contacts.pending.is_empty());
        }
    }
}
