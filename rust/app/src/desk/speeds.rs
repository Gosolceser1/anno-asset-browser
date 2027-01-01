//! The speeds to choose from: those of the game that is shown, read from its files, and the slow ones
//! of this program for a closer look.
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use anno_files::game::Which;
use anno_files::program::Program;
use anno_files::speeds::Speeds;

use crate::shelf::Shelf;
use crate::{clock, journal};

/// OURS, as the Python window had them, in per cent.
const OURS: [u32; 5] = [10, 25, 50, 100, 200];

/// Of each game that was opened.
static KNOWN: Mutex<Vec<(Which, Speeds)>> = Mutex::new(Vec::new());

/// Read this installation's normal tick interval for the running daylight control.
/// Confirmed 2027-01-01 by shows (Codex Astra, Extra High). The signatures below locate the
/// signed add immediates in the due test and in the frame cap, in milliseconds.
fn tick_step(which: Which, program: &Program) -> Option<u32> {
    let (gate, cap) = match which {
        // Anno 1800: TryToStep called at 0x1400e4fd8 (E8 F3 F1 63 00) compares
        // cursor[+78] + step <= clock[+60] + budget[+48]. The frame loop limits
        // positive budget to cursor - clock + step after advancing the cursor.
        Which::Anno1800 => (
            (0x140724429, "48 8B 4B 60 48 03 4B 48 48 8B 43 78 48 83 C0 ?? 48 3B C1 7E ??", 15),
            (0x1400e51d1, "48 8B 4B 78 48 2B 4B 60 48 83 C1 ?? 48 85 C0 79 ??", 11),
        ),
        // Anno 117: TryToStep called at 0x14046a2c9 (E8 12 B0 B4 02) compares
        // cursor[+98] + step with clock[+68] + budget[+50]. Equality and overrun
        // take the due path. The variable-rate frame cap uses this game's fields.
        Which::Anno117 => (
            (
                0x142fb5405,
                "4C 8B 47 68 48 8B 87 98 00 00 00 4C 03 47 50 48 83 C0 ?? 49 3B C0 74 ?? 0F 8D",
                18,
            ),
            (0x14046a5dc, "49 8B 8E 98 00 00 00 49 2B 4E 68 48 83 C1 ?? 48 85 C0 79 ??", 14),
        ),
    };
    let read = |(at, signature, index): (u64, &str, usize)| {
        let (_, code) = program.located(at, signature)?;
        u32::try_from(i8::from_le_bytes([*code.get(index)?])).ok()
    };
    let step = read(gate)?;
    (step > 0 && read(cap)? == step).then_some(step)
}

/// Read those of that game, once, and keep how long its day is: never on the thread of the window.
pub fn reads(shelf: &Shelf) {
    let which = shelf.which();
    if let Some(day) = shelf.clock() {
        let step = Program::open(&shelf.game.exe()).ok().and_then(|exe| tick_step(which, &exe));
        if step.is_none() {
            journal::tells("NOT FOUND: daylight clock tick in executable, running day unavailable");
        }
        clock::knows(which, day, step);
    }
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
    #[ignore = "reads the executable of each installation in ANNO_GAMES"]
    fn both_games_have_their_own_executable_clock_tick() {
        use anno_files::game::Game;
        let mut checked = Vec::new();
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';').map(str::trim) {
            let game = Game::open(folder.as_ref()).unwrap();
            let exe = Program::open(&game.exe()).unwrap();
            let step = tick_step(game.which, &exe).unwrap();
            println!("{:?} gate and cap agree at {step} ms", game.which);
            let other = match game.which {
                Which::Anno1800 => Which::Anno117,
                Which::Anno117 => Which::Anno1800,
            };
            assert_eq!(tick_step(other, &exe), None);
            checked.push(game.which);
        }
        assert!(checked.contains(&Which::Anno1800) && checked.contains(&Which::Anno117));
    }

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
