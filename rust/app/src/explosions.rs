//! The explosions out of which a building comes in `anno_effects::coming::blasts`, and the
//! fireworks when it stands: the game's own effects, each game only its own. Which one goes off,
//! how large and when is a look of the viewer. In the game itself they belong to what is destroyed
//! (docs/shared/fixes/particles-and-effects.md). Anno 117 as shipped shows none there: its count is
//! 0 for every object (0x14295e94e, 0x14295e98f), and the default effect's file is not shipped.
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use anno_effects::coming::Blast;
use anno_effects::shape::Way;
use anno_files::cfg::Node;
use anno_files::daylight::Hour;
use anno_files::destroyed_1800::{Destroyed, PLACES, TURRET};
use anno_files::game::{Game, Which};
use anno_files::mounts::dummies;
use anno_files::parts::{Wish, with_mounts};
use anno_files::sequence::{Play, Sequences};
use anno_render::gl::Gl;
use anno_render::matrix::{Matrix, times};
use anno_render::particles::{Particles, Stands};

use crate::dice::Dice;
use crate::flung::{Flights, Flung};
use crate::model::is_mirrored;
use crate::shipped::placed;
use crate::smoke::{Around, Smoke};
use crate::window::say;

/// The way of the wind in the game, how strong it is and the strongest that counts
/// (`Around::wind`). None: it does not blow.
pub type Blows = Option<([f64; 2], f64, f64)>;

/// For what has none of its own: `ExplosionEffects` of the harbour buildings, a quest, one that
/// no asset names, and the fireball of a ship full of powder.
const OF_1800: [&str; 6] = [
    "data/graphics/effects/military/explosions/harbor_generic_xpl_01.cfg",
    "data/graphics/effects/military/explosions/harbor_generic_xpl_02.cfg",
    "data/graphics/effects/military/explosions/harbor_generic_xpl_03.cfg",
    "data/graphics/quest/objects/main_arc_alonso_castaways/explosions.cfg",
    "data/graphics/effects/military/explosions/explosion_01_land.cfg",
    "data/graphics/effects/military/projectiles/kamikaze_projectile_a.cfg",
];
/// Anno 117 does not ship what its buildings name; these are of its volcano.
const OF_117: [&str; 4] = [
    "data/dlc01/graphics/library/effects/impact/impact_ground_big_01.cfg",
    "data/dlc01/graphics/library/effects/lava/lava_explosion_huge_01.cfg",
    "data/dlc01/graphics/library/effects/impact/impact_sand_big_01.cfg",
    "data/dlc01/graphics/library/effects/lava/lava_explosion_huge_03.cfg",
];
const FIREWORKS_1800: [&str; 2] = [
    "data/jp/graphics/effects/buildings/fireworks/9_fireworks.cfg",
    "data/jp/graphics/effects/buildings/fireworks/25_fireworks.cfg",
];
const FIREWORKS: usize = 3; // one show in so many ends with them,
const KEPT: usize = 4; // so many are on the card at the most; then they take turns
const HIGH: f64 = 0.9; // so wide, in diagonals of the building,
const LONG: f64 = 7.0; // for so many seconds,
const FADES: f64 = 1.2; // the last of them ever fainter
/// It goes off when it covers so much of what it covers at the most: up to there the games' own
/// files show next to nothing, and what it throws would fly before one sees why.
const FLASH: f64 = 0.2;
/// The number of the turn, so that a check can ask for one.
const WANTED: &str = "ANNO_BLAST";

/// What an effect is on the card, and how wide it is by itself.
pub struct Kind {
    pub smoke: Smoke,
    pub wide: f64,
    /// The seconds of its own time until one sees it.
    begins: f64,
    /// What it throws up beside that.
    flung: Option<Flung>,
}

/// What goes off at the object itself, as large as in the game.
struct Own {
    kind: Kind,
    /// Around the object, as the viewer sees it.
    places: Vec<Way>,
}

/// What one show has; the card does not know it yet.
pub struct Files {
    which: Which,
    explosion: Kind,
    fireworks: Option<Kind>,
    own: Vec<Own>,
}

/// Which of them it is.
#[derive(Clone, Copy, PartialEq)]
enum What {
    Explosion,
    Firework,
    Own(usize),
}

impl Files {
    fn of(&mut self, what: What) -> Option<&mut Kind> {
        match what {
            What::Explosion => Some(&mut self.explosion),
            What::Firework => self.fireworks.as_mut(),
            What::Own(number) => self.own.get_mut(number).map(|own| &mut own.kind),
        }
    }
}

/// One that has gone off, at the second of the model's own time.
struct Burns {
    what: What,
    began: f64,
    matrix: Matrix,
    slower: f64,
}

impl Burns {
    /// The seconds of its own time that have gone, and how much of it is left at the second *now*
    /// of the model's own time. None: it is over.
    fn goes(&self, kind: &Kind, now: f64) -> Option<(f64, f64)> {
        let gone = (now - self.began).max(0.0);
        if self.what != What::Firework {
            return kind.goes(gone, self.slower);
        }
        (gone < LONG).then(|| (gone / self.slower, ((LONG - gone) / FADES).min(1.0)))
    }
}

#[derive(Default)]
pub struct Explosions {
    folder: Option<PathBuf>,
    /// The .cfg that is open, and what its asset has go off (Anno 1800).
    object: Option<(String, Destroyed)>,
    first: Option<Files>,
    coming: Option<Receiver<Result<Files, String>>>,
    /// Those on the card, and which of them is next.
    files: Vec<Files>,
    next: usize,
    burn: Vec<Burns>,
    /// How many of the show have gone off.
    gone_off: usize,
}

/// Another number for each show of this run.
fn turn() -> usize {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let wanted = std::env::var(WANTED).ok().and_then(|own| own.parse().ok());
    wanted.unwrap_or_else(|| {
        let first = Dice::of("explosions").roll() as usize % 1000;
        first + NEXT.fetch_add(1, Ordering::Relaxed)
    })
}

impl Kind {
    pub fn read(cfg: &str, game: &Game) -> Result<Self, String> {
        crate::journal::tells(&format!("what goes off: {cfg}"));
        let play = |sequence| Self::played(cfg, game, sequence);
        if let Some(own) = play(None) {
            return Ok(own);
        }
        // What waits for a hit goes off in the first sequence that has it.
        let root = Node::read(&String::from_utf8_lossy(&game.bytes(&game.loaded_cfg(cfg))?));
        let mut all = Sequences::read(&root).all.into_iter();
        all.find_map(|own| play(Some(own.id))).ok_or_else(|| format!("{cfg}: shows nothing"))
    }

    /// That of the file *cfg* in its *sequence*. None: nothing is seen of it.
    fn played(cfg: &str, game: &Game, sequence: Option<i64>) -> Option<Self> {
        let play = Play { sequence, ..Play::default() };
        let wish = Wish { play, variant: 0, ground: 0.0, random: &|| 0 };
        let smoke = Smoke::of(&with_mounts(cfg, &[], &wish, game), game)?;
        let [low, high] = smoke.reach()?;
        let wide = f64::max(high[0] - low[0], high[2] - low[2]);
        let begins = smoke.begins(FLASH);
        (wide > 0.0).then(|| Self { smoke, wide, begins, flung: Flung::read(game, cfg, sequence) })
    }

    /// What a shell or a bomb of Anno 1800 shows on land and on water: `OnImpact` (0x140d8e4e0)
    /// takes one of these two for all that explodes, by the ground alone. *numbers*: those of the
    /// game's `<SequenceIDs>`.
    pub fn misses(
        cfg: &str,
        game: &Game,
        numbers: &HashMap<String, i64>,
    ) -> Result<Vec<Self>, String> {
        let read = |name: &&str| {
            let own = numbers.get(*name).and_then(|id| Self::played(cfg, game, Some(*id)));
            own.ok_or_else(|| format!("NOT FOUND: {name} of {cfg}"))
        };
        ["missland", "misswater"].iter().map(read).collect()
    }

    /// What is seen of it so many seconds after it hit at *matrix*, as large as that says.
    pub fn struck(
        &mut self,
        (hour, wind): (&Hour, Blows),
        matrix: &Matrix,
        gone: f64,
    ) -> Vec<Stands> {
        if !(0.0..self.smoke.lasts()).contains(&gone) {
            return Vec::new();
        }
        self.now(&Around { now: gone, hour, wind, cut: None, rises: None }, matrix, 1.0)
    }

    /// What such a hit throws at the same moment, for the next picture of the *flights*. Under
    /// *floor* one does not see it. *most*: half of how large a piece of it may be.
    pub fn throws_struck(
        &self,
        flights: &mut Flights,
        matrix: &Matrix,
        gone: f64,
        (floor, most): (f64, f64),
    ) {
        let left = (self.lasts() - gone) / FADES;
        if gone >= 0.0 && left > 0.0 {
            let when = (gone, left.min(1.0));
            self.flung.iter().for_each(|own| own.show(flights, matrix, when, floor, most));
        }
    }

    /// Bring it to the card.
    pub fn add(&mut self, gl: &Gl, to: (&mut Particles, &mut Flights)) {
        self.smoke.add(gl, to.0);
        self.flung.iter_mut().for_each(|own| own.add(to.1));
    }

    /// How many pieces it throws.
    #[cfg(test)]
    pub fn throws_many(&self) -> usize {
        self.flung.as_ref().map_or(0, Flung::many)
    }

    /// That it goes off on *place*, *wide* and with that *turn*: its matrix, and how many times
    /// as long it takes. None: as wide as in the game.
    pub fn at(&self, place: Way, wide: Option<f64>, turn: f64) -> (Matrix, f64) {
        let larger = wide.map_or(1.0, |wide| wide / self.wide);
        // What is larger takes longer, as with all that falls.
        (placed(place, larger, turn, 1.0), larger.sqrt().max(1.0))
    }

    /// The seconds of its own time so many *since* it went off, when it takes *slower* times as
    /// long, and how much of it is left. None: it is over.
    pub fn goes(&self, since: f64, slower: f64) -> Option<(f64, f64)> {
        let (gone, lasts) = (since.max(0.0) + self.begins * slower, self.lasts() * slower);
        (gone < lasts).then(|| (gone / slower, ((lasts - gone) / FADES).min(1.0)))
    }

    /// The seconds until nothing of it is seen any more.
    pub fn lasts(&self) -> f64 {
        self.smoke.lasts().max(self.flung.as_ref().map_or(0.0, Flung::lasts))
    }

    /// What of it goes up at *matrix* after that many of its own *seconds*, *left* of it.
    pub fn now(&mut self, around: &Around, matrix: &Matrix, left: f64) -> Vec<Stands> {
        // Only the model's own smoke can leave a trail (`Particles::follow`).
        let all = self.smoke.now(around, |_| None).into_iter();
        let all = all.filter(|one| one.how.left.is_none()).map(|mut one| {
            one.matrix = times(matrix, &one.matrix);
            one.tint[3] *= left;
            one
        });
        all.collect()
    }

    /// The same of what it throws, for the next picture of the *flights*. Under *floor* one does
    /// not see it.
    pub fn throws(
        &self,
        flights: &mut Flights,
        matrix: &Matrix,
        (seconds, left): (f64, f64),
        floor: f64,
    ) {
        self.flung
            .iter()
            .for_each(|own| own.show(flights, matrix, (seconds, left), floor, f64::INFINITY));
    }
}

impl Files {
    /// The next one of the open *game* for the *object*, so that a show can begin with its model.
    pub fn next(game: &Game, object: Option<&(String, Destroyed)>) -> Option<Self> {
        let tells = |why: &String| say(&format!("no explosion: {why}"));
        Self::read(game, object, turn()).inspect_err(tells).ok()
    }

    fn read(
        game: &Game,
        object: Option<&(String, Destroyed)>,
        turn: usize,
    ) -> Result<Self, String> {
        let which = game.which;
        let pick = |all: &[&str], turn: usize| Kind::read(all[turn % all.len()], game);
        let tells = |why: &String| say(&format!("an explosion is left out: {why}"));
        if which == Which::Anno117 {
            let explosion = pick(&OF_117, turn)?;
            return Ok(Self { which, explosion, fireworks: None, own: Vec::new() });
        }
        let is_wanted = turn % FIREWORKS == FIREWORKS - 1;
        let fireworks = is_wanted.then(|| pick(&FIREWORKS_1800, turn / FIREWORKS));
        let fireworks = fireworks.and_then(|own| own.inspect_err(tells).ok());
        let mut own = Vec::new();
        let mut explosion = None;
        if let Some((cfg, object)) = object {
            let dice = Dice::of(&format!("{cfg} {turn}"));
            let all = dummies(cfg, game);
            let side = if is_mirrored(which) { -1.0 } else { 1.0 };
            let named = |name: &str| -> Vec<Way> {
                let has = |own: &&(String, _)| own.0.to_lowercase().starts_with(name);
                let found = all.iter().filter(has).map(|own| own.1.position);
                found.map(|[x, y, z]| [side * x, y, z]).collect()
            };
            if let Some(file) = object.files.get(dice.roll() as usize % object.files.len().max(1)) {
                explosion = Kind::read(file, game).inspect_err(tells).ok();
                // NOT DRAWN: those of an object without such dummies. The game puts them into its
                // box by chance; here the large one stands there.
                let places = named(PLACES);
                let [least, most] = object.count;
                let many = least + dice.roll() as usize % (most.max(least) - least + 1);
                let first = dice.roll() as usize;
                if !places.is_empty() && many > 0 {
                    let places = (0..many).map(|at| places[(first + at) % places.len()]).collect();
                    let kind = Kind::read(file, game).inspect_err(tells).ok();
                    own.extend(kind.map(|kind| Own { kind, places }));
                }
            }
            if let Some(file) = &object.turret {
                let places: Vec<_> = named(TURRET).into_iter().take(1).collect();
                if !places.is_empty() {
                    let kind = Kind::read(file, game).inspect_err(tells).ok();
                    own.extend(kind.map(|kind| Own { kind, places }));
                }
            }
        }
        let explosion = match explosion {
            Some(own) => own,
            None => pick(&OF_1800, turn)?,
        };
        Ok(Self { which, explosion, fireworks, own })
    }
}

impl Explosions {
    /// Of the game in *folder*: the first one is read beside the drawing.
    /// *first*: what was read with the model.
    pub fn of(
        folder: Option<PathBuf>,
        object: Option<(String, Destroyed)>,
        first: Option<Files>,
    ) -> Self {
        let mut own = Self { folder, object, first, ..Self::default() };
        if own.first.is_none() {
            own.reads();
        }
        own
    }

    fn reads(&mut self) {
        if self.files.len() >= KEPT {
            self.next = (self.next + 1) % KEPT;
            return;
        }
        self.coming = self.folder.clone().map(|folder| {
            let ((tell, told), object) = (mpsc::channel(), self.object.clone());
            thread::spawn(move || {
                let game = Game::shared(&folder);
                // Nobody waits for it any more when it cannot be sent.
                tell.send(game.and_then(|own| Files::read(&own, object.as_ref(), turn()))).ok()
            });
            told
        });
    }

    /// Before a show that has them: bring one to the card. Whether there is one.
    pub fn prepare(
        &mut self,
        gl: &Gl,
        (to, flights): (&mut Option<Particles>, &mut Flights),
    ) -> bool {
        self.leave();
        let first = self.first.take().map(Ok).or_else(|| {
            let came = self.coming.take()?.recv();
            Some(came.unwrap_or_else(|_| Err("reading them failed".into())))
        });
        if let Some(came) = first {
            match came.and_then(|own| Ok((Self::takes(gl, to, own.which)?, own))) {
                Ok((to, mut files)) => {
                    files.explosion.add(gl, (to, flights));
                    files.fireworks.iter_mut().for_each(|own| own.add(gl, (to, flights)));
                    files.own.iter_mut().for_each(|own| own.kind.add(gl, (to, flights)));
                    self.next = self.files.len();
                    self.files.push(files);
                }
                Err(why) => say(&format!("no explosion: {why}")),
            }
        }
        !self.files.is_empty()
    }

    fn takes<'a>(
        gl: &Gl,
        to: &'a mut Option<Particles>,
        which: Which,
    ) -> Result<&'a mut Particles, String> {
        Ok(match to {
            Some(own) => own,
            none => none.insert(Particles::new(gl, which)?),
        })
    }

    /// Nothing burns any more; what is the next one is read.
    pub fn leave(&mut self) {
        if self.gone_off > 0 && self.coming.is_none() {
            self.reads();
        }
        self.burn.clear();
        self.gone_off = 0;
    }

    /// Let go off whose second has come: *played*, that of the show; *now*, of the model's own time.
    pub fn step(&mut self, blasts: &[Blast], played: f64, now: f64) {
        while let Some(own) = blasts.get(self.gone_off).filter(|own| own.at <= played) {
            let turn = own.at + self.gone_off as f64;
            self.burns(What::Explosion, own.place, Some(own.wide), (now, turn));
            if self.gone_off == 0 {
                // All of the object's own go off in the same moment, as in the game.
                let own = self.files.get(self.next).map_or(&[][..], |own| &own.own);
                let places = own.iter().enumerate().flat_map(|(number, own)| {
                    own.places.iter().map(move |place| (What::Own(number), *place))
                });
                for (what, place) in places.collect::<Vec<_>>() {
                    self.burns(what, place, None, (now, place[0] + place[2]));
                }
            }
            self.gone_off += 1;
        }
    }

    /// The building stands, on *place* and with that diagonal.
    pub fn stands(&mut self, place: Way, size: f64, now: f64) {
        if self.gone_off > 0 && !self.burn.iter().any(|own| own.what == What::Firework) {
            self.burns(What::Firework, place, Some(HIGH * size), (now, 0.0));
        }
    }

    /// *wide*: so wide it is; None: as large as in the game.
    fn burns(&mut self, what: What, place: Way, wide: Option<f64>, (began, turn): (f64, f64)) {
        let kind = self.files.get_mut(self.next).and_then(|own| own.of(what));
        let Some(kind) = kind else { return };
        let (matrix, slower) = kind.at(place, wide, turn);
        self.burn.push(Burns { what, began, matrix, slower });
    }

    /// What of them is seen at the second *now* of the model's own time; empty: nothing.
    pub fn smoke(&mut self, now: f64, hour: &Hour, wind: Blows) -> Vec<Stands> {
        let mut found = Vec::new();
        let Some(files) = self.files.get_mut(self.next) else { return found };
        self.burn.retain(|own| {
            let Some(kind) = files.of(own.what) else { return false };
            let Some((now, left)) = own.goes(kind, now) else { return false };
            let around = Around { now, hour, wind, cut: None, rises: None };
            found.extend(kind.now(&around, &own.matrix, left));
            true
        });
        found
    }

    /// What they throw at the same second, for the next picture of the *flights*. All of them go
    /// off on the ground.
    pub fn throws(&mut self, now: f64, flights: &mut Flights) {
        let Some(files) = self.files.get_mut(self.next) else { return };
        for own in &self.burn {
            let Some(kind) = files.of(own.what) else { continue };
            if let Some(when) = own.goes(kind, now) {
                kind.throws(flights, &own.matrix, when, own.matrix[13]);
            }
        }
    }

    /// Whether something still burns when the show is over. If not, the next one is read.
    pub fn goes_on(&mut self) -> bool {
        if self.burn.is_empty() {
            self.leave();
        }
        !self.burn.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    /// Reads the installed games.
    #[test]
    #[ignore]
    fn each_of_them_shows_something() {
        let steam = Path::new("C:/Program Files (x86)/Steam/steamapps/common");
        let of_1800 = OF_1800.iter().chain(&FIREWORKS_1800).copied().collect::<Vec<_>>();
        for (folder, all) in [("Anno 1800", of_1800), ("Anno 117 - Pax Romana", OF_117.to_vec())] {
            let begins = std::time::Instant::now();
            let game = Game::open(&steam.join(folder)).unwrap();
            println!("{folder} opened in {:.2} s", begins.elapsed().as_secs_f64());
            for cfg in all {
                let begins = std::time::Instant::now();
                let own = Kind::read(cfg, &game).unwrap_or_else(|why| panic!("{why}"));
                let took = begins.elapsed().as_secs_f64();
                let many = own.throws_many();
                println!(
                    "{cfg}: {:.1} wide, {:.1} s, {many} pieces, read in {took:.2} s",
                    own.wide,
                    own.lasts()
                );
                assert!(own.wide > 1.0 && own.lasts() > 0.5, "{cfg}");
                assert_eq!(many > 0, cfg.contains("impact_ground_big"), "{cfg}");
            }
        }
    }

    /// Reads the installed game. Both end on land wide and low, and on water another way.
    #[test]
    #[ignore]
    fn a_shell_and_a_bomb_go_off_on_the_ground() {
        let steam = Path::new("C:/Program Files (x86)/Steam/steamapps/common/Anno 1800");
        let game = Game::open(steam).unwrap();
        let text = game.bytes("data/config/export/main/asset/assets.xml").unwrap();
        let numbers = crate::named::of_1800(&text);
        for name in ["projectile_cannon_area_very_large_01", "projectile_bomb_01"] {
            let cfg = format!("data/graphics/effects/military/projectiles/{name}.cfg");
            let own = Kind::misses(&cfg, &game, &numbers).unwrap();
            for (own, on) in own.iter().zip(["land", "water"]) {
                println!("{name} on {on}: {:.1} wide, {:.1} s", own.wide, own.lasts());
                assert!(own.wide > 5.0 && own.lasts() > 2.0, "{name} on {on}");
            }
            assert_ne!(own[0].wide, own[1].wide);
        }
    }
}
