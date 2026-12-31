//! A module in the build mode belongs to a building that stands there: a field to its farm, a wing
//! to the palace, an enclosure to the zoo. Where it may lie says `anno_files::plot`, as in the
//! building plot (`plot`): near enough, or in touch with the building or a piece that hangs on it
//! (Anno 1800 0x140d04780), and no more of a kind than the building allows.
//! OURS: in the games one builds a module out of the menu of its building; here it is chosen from
//! the list, and takes the first building that lets it lie there. Where no such building stands, a
//! module is put down like any other object.
use std::collections::HashMap;
use std::sync::Arc;

use anno_files::footprints::Rules;
use anno_files::game::Game;
use anno_files::layouts::Placed;
use anno_files::modules::Owner;
use anno_files::placement::Placement;
use anno_files::plot::{Plot, Why};
use anno_files::scene::Stand;

/// A building that has modules, as its file shows it. Slow to read.
pub struct Home {
    pub cfg: String,
    plot: Plot,
    /// What each file of its modules is: the number, and which look.
    looks: HashMap<String, (i64, usize)>,
}

impl Home {
    pub fn read(
        game: &Game,
        owner: &Owner,
        cfg: &str,
        (rules, placement): (&Rules, &Placement),
    ) -> Result<Self, String> {
        let mut looks = HashMap::new();
        for own in &owner.modules {
            for (at, look) in own.looks.iter().enumerate() {
                looks.entry(look.clone()).or_insert((own.guid, at));
            }
        }
        let plot = Plot::new(game, owner, cfg, rules, placement)?;
        Ok(Self { cfg: cfg.into(), plot, looks })
    }

    /// Whether that module is one of its own.
    pub fn has(&self, guid: i64) -> bool {
        self.looks.values().any(|own| own.0 == guid)
    }

    /// The module of its own that this file shows.
    pub fn module(&self, cfg: &str) -> Option<i64> {
        self.looks.get(cfg).map(|own| own.0)
    }
}

/// One that stands there, with the modules that it has.
pub struct Near {
    /// Its building as it stands in the scene.
    pub stand: Stand,
    plot: Plot,
    laid: Vec<Placed>,
}

fn placed((guid, variation): (i64, usize), by: [f64; 2], eighths: i32) -> Placed {
    let turn = eighths as f32 * std::f32::consts::FRAC_PI_4;
    Placed { guid, variation, place: [by[0] as f32, 0.0, by[1] as f32], turn }
}

/// How something lies on the map: its place and its turn in eighths.
pub type Lies = ([f64; 2], i32);

impl Near {
    /// *modules*: the file of each, and how it lies.
    pub fn new<'a>(
        home: &Arc<Home>,
        (stand, (place, turn)): (&Stand, Lies),
        modules: impl Iterator<Item = (&'a str, Lies)>,
    ) -> Self {
        let laid = modules.filter_map(|(cfg, (at, turn))| {
            let own = *home.looks.get(cfg)?;
            Some(placed(own, [at[0] - place[0], at[1] - place[1]], turn))
        });
        let (stand, laid) = (stand.clone(), laid.collect());
        Self { stand, laid, plot: home.plot.clone().moved(place, turn) }
    }

    fn refuses(&self, piece: (i64, usize), (at, turn): Lies) -> Option<Why> {
        let from = self.plot.stands;
        self.plot.refuses(&self.laid, piece, [at[0] - from[0], at[1] - from[1]], turn)
    }
}

/// The first of *all* that lets the piece lie there. Err: why none does; one that it is out of
/// reach of says less than one that has another reason.
pub fn of(all: &[Near], piece: (i64, usize), lies: Lies) -> Result<&Near, Why> {
    let mut found = None;
    for own in all {
        match own.refuses(piece, lies) {
            // What is not known does not hold the user back.
            None | Some(Why::Unknown(_)) => return Ok(own),
            Some(why @ (Why::TooFar | Why::Loose)) => found = found.or(Some(why)),
            Some(why) => found = Some(why),
        }
    }
    Err(found.unwrap_or(Why::TooFar))
}
