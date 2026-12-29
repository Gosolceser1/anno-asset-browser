//! The speeds to choose from: those of the game that is shown, read from its files, and the slow ones
//! of this program for a closer look.
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use anno_files::game::Which;
use anno_files::speeds::Speeds;

use crate::shelf::Shelf;
use crate::{clock, journal};

/// OURS, as the Python window had them, in per cent.
const OURS: [u32; 5] = [10, 25, 50, 100, 200];

/// Of each game that was opened.
static KNOWN: Mutex<Vec<(Which, Speeds)>> = Mutex::new(Vec::new());

/// Read those of that game, once, and keep how long its day is: never on the thread of the window.
pub fn reads(shelf: &Shelf) {
    let which = shelf.which();
    shelf.clock().into_iter().for_each(|own| clock::knows(which, own));
    if of(which).is_some() {
        return;
    }
    match Speeds::read(&shelf.game) {
        Ok(own) => KNOWN.lock().unwrap_or_else(PoisonError::into_inner).push((which, own)),
        Err(why) => journal::tells(&why),
    }
}

fn of(which: Which) -> Option<Speeds> {
    let known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    known.iter().find(|own| own.0 == which).map(|own| own.1)
}

/// Each with its text and in per cent, the slowest first.
pub fn all(which: Option<Which>) -> Vec<(String, u32)> {
    with(which.and_then(of))
}

fn with(game: Option<Speeds>) -> Vec<(String, u32)> {
    let mut all: BTreeMap<u32, &str> = OURS.map(|own| (own, "")).into();
    if let Some(Speeds { slow, normal, fast, fastest }) = game {
        let own = [
            (slow, "slow"),
            (Some(normal), "normal"),
            (Some(fast), "fast"),
            (Some(fastest), "fastest"),
        ];
        let own = own.into_iter().filter_map(|(own, name)| Some((own?, name)));
        all.extend(own.map(|(own, name)| ((own * 100.0).round() as u32, name)));
    }
    let text = |(pace, name): (u32, &str)| {
        let text = format!("{}x", f64::from(pace) / 100.0);
        (if name.is_empty() { text } else { format!("{text} · {name} in the game") }, pace)
    };
    all.into_iter().map(text).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn those_of_the_game_stand_among_ours() {
        assert_eq!(with(None).iter().map(|own| own.1).collect::<Vec<_>>(), OURS);
        // Made up.
        let own = Speeds { slow: None, normal: 1.0, fast: 3.0, fastest: 7.5 };
        let all = with(Some(own));
        assert_eq!(all.len(), 7);
        assert_eq!(all[3], ("1x · normal in the game".into(), 100));
        assert_eq!(all[6], ("7.5x · fastest in the game".into(), 750));
        assert_eq!(all[4].0, "2x");
    }
}
