//! How a blast throws the pieces of a building, measured in a film of each game, and how long the
//! next floor stands in Anno 1800 (app/manner_1800.py and app/manner_117.py say what is proven of
//! it). Each game has its own film; what cannot be read is told, and the viewer's own way stays.
use anno_effects::manner::{Moment, throws};
use anno_effects::scene::Throw;
use anno_files::cfg::Node;
use anno_files::clip::{Clip, Track};
use anno_files::game::{Game, Which};

use crate::flying::Movement;
use crate::journal;
use crate::window::say;

const FILM_1800: &str =
    "data/graphics/effects/debris/anims/shared_destruction_object_01_death01.rdm";
const DEFAULTS_1800: &str = "data/config/export/main/asset/properties.xml";
const FILM_117: &str = "data/base/graphics/library/effects/earth/collapsing_building_small_01.cfg";
const DELAY: &str = "DestructionDelayPerFloor"; // milliseconds
const RESTS: f64 = 0.02; // of its fall: so near to its lowest place it is on the ground

#[derive(Clone, Debug, Default)]
pub struct Thrown {
    pub throws: Vec<Throw>,
    /// Seconds after which the next floor gives in; None: the game has no such number.
    pub floor_by_floor: Option<f64>,
}

impl Thrown {
    pub fn read(game: &Game) -> Self {
        let (flights, floor_by_floor) = match game.which {
            Which::Anno1800 => (flights_1800(game), delay(game)),
            Which::Anno117 => (flights_117(game), None),
        };
        let flights = flights.unwrap_or_else(|why| {
            say(&format!("NOT FOUND: how this game throws broken pieces: {why}"));
            Vec::new()
        });
        let own = Self { throws: throws(&flights), floor_by_floor };
        if let Some(most) = own.throws.last() {
            journal::tells(&format!(
                "buildings break as in the game: {} throws, the strongest {:.2} up, {:.2} out, \
                 {:.2} turned; the next floor after {:?} s",
                own.throws.len(),
                most.up,
                most.out,
                most.spin,
                own.floor_by_floor
            ));
        }
        own
    }
}

fn delay(game: &Game) -> Option<f64> {
    let found = game.bytes(DEFAULTS_1800).ok().and_then(|own| {
        let text = String::from_utf8_lossy(&own);
        let after = text.split_once(&format!("<{DELAY}>"))?.1;
        after.split_once('<')?.0.trim().parse::<u32>().ok()
    });
    if found.is_none() {
        say(&format!("NOT FOUND: {DELAY} in {DEFAULTS_1800}, so all floors break at once"));
    }
    found.map(|own| f64::from(own) / 1000.0)
}

fn flights_1800(game: &Game) -> Result<Vec<Vec<Moment>>, String> {
    let clip = Clip::read(&game.bytes(FILM_1800)?, None);
    let clip = clip.map_err(|why| format!("{FILM_1800}: {why:?}"))?;
    Ok(clip.tracks.iter().filter_map(flight).collect())
}

/// The moments of one piece until it is down.
fn flight(track: &Track) -> Option<Vec<Moment>> {
    let keys = &track.keys;
    if keys.len() < 3 {
        return None;
    }
    let low = keys.iter().map(|own| own.place[1]).fold(f64::INFINITY, f64::min);
    // Of equal ones the first.
    let top =
        (0..keys.len()).rev().max_by(|&a, &b| keys[a].place[1].total_cmp(&keys[b].place[1]))?;
    let near = low + RESTS * (keys[top].place[1] - low);
    let down = top + keys[top..].iter().position(|own| own.place[1] <= near)?;
    let moment =
        |own: &anno_files::clip::Key| Moment { at: own.time, place: own.place, turn: own.turn };
    (down > 0).then(|| keys[..=down].iter().map(moment).collect())
}

fn flights_117(game: &Game) -> Result<Vec<Vec<Moment>>, String> {
    let root = Node::read(&String::from_utf8_lossy(&game.bytes(FILM_117)?));
    let text = |name: &str| root.find(&name.to_lowercase()).map_or("", |own| own.text.trim());
    let number = |name: &str| {
        let own = text(name).parse::<f64>().ok().filter(|own| own.is_finite());
        own.ok_or(format!("{FILM_117}: {name}"))
    };
    let picture = |name: &str| {
        let own = Movement::read(&game.bytes(text(name))?);
        own.ok_or(format!("{}: not a picture of movement", text(name)))
    };
    let (low, high) = (number("cVtxAnimPosMin")?, number("cVtxAnimPosMax")?);
    let speed = number("cVtxAnimSpeed")?;
    if speed <= 0.0 {
        return Err(format!("{FILM_117}: cVtxAnimSpeed is {speed}"));
    }
    let (places, turns) = (picture("cVtxAnimPosTex")?, picture("cVtxAnimRotTex")?);
    Ok(seen(&places, &turns, [low, high], 1.0 / speed))
}

/// The moments of each piece until it is out of sight: from then on all have the same place,
/// under the ground.
fn seen(
    places: &Movement,
    turns: &Movement,
    [low, high]: [f64; 2],
    seconds: f64,
) -> Vec<Vec<Moment>> {
    let gone = places.texel(0, places.high - 1);
    let of = |column: usize| {
        let there = (0..places.high).map(|frame| (frame, places.texel(column, frame)));
        let there = there.filter(|own| own.1 != gone);
        let moment = |(frame, place): (usize, [f64; 4])| Moment {
            at: frame as f64 * seconds / places.high as f64,
            place: [0, 1, 2].map(|at| place[at] * (high - low) + low),
            turn: turns.texel(column, frame).map(|own| own * 2.0 - 1.0),
        };
        there.map(moment).collect::<Vec<_>>()
    };
    (0..places.wide).map(of).filter(|own| own.len() > 1).collect()
}

#[cfg(test)]
mod tests {
    use anno_files::clip::Key;

    use super::*;

    #[test]
    fn a_flight_ends_on_the_ground() {
        let key = |time: f64, high: f64| Key {
            turn: [0.0, 0.0, 0.0, 1.0],
            place: [time, high, 0.0],
            time,
        };
        let heights = [0.0, 2.0, 3.0, 1.0, 0.0, 0.0];
        let keys = heights.iter().enumerate().map(|(at, &own)| key(at as f64, own)).collect();
        let track = Track { joint: "a".into(), keys };
        let own = flight(&track).unwrap();
        assert_eq!((own.len(), own[4].place), (5, [4.0, 0.0, 0.0]));
        // It rose 3 in 2 seconds.
        assert_eq!(throws(&[own]).len(), 1);
        assert!(flight(&Track { joint: "b".into(), keys: Vec::new() }).is_none());
    }
}
