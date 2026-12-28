//! Which clips of one sequence are on a model at a moment, and how much of each. Both games start and
//! end each clip by the track elements of the .cfg and mix all that run, as shares of their sum.
//!
//! Anno 1800: a clip rises from the floor to 1 while it runs beside the one before it; where the tracks
//! say nothing, over the span of the player (0x141dbc6e8 to 0x141dbc72d). At its end it goes at once, as
//! the player has no span for that until another sequence comes (0x141cc1e8e, 0x141dbc946).
//! Anno 117: it rises over the span of the player from nothing (0x142477f80), and past its end it runs on
//! and falls to nothing over such a span (0x142478216, 0x14247836d).
use anno_files::game::{Game, Which};
use anno_files::program::Program;

const SECOND: f64 = 1000.0; // the games count milliseconds

/// How clips give way to each other, in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spans {
    pub rises: f64,
    pub falls: f64,
    /// The weight that one begins with.
    pub floor: f64,
    /// It rises as long as the tracks have both.
    pub is_by_tracks: bool,
}

impl Spans {
    /// From the exe of the *game*. *floor*: `Fade::floor`.
    pub fn read(game: &Game, floor: f64) -> Result<Self, String> {
        let program = Program::open(&game.exe())?;
        // The code before the number makes sure that it is that one.
        let span = |at: u64, form: &str| {
            let found = program.located(at, &format!("{form}????????"));
            let (_, code) = found.ok_or_else(|| format!("{at:#x}: NOT FOUND in the exe"))?;
            let number =
                code[code.len() - 4..].try_into().map_err(|_| format!("{at:#x}: no number"))?;
            Ok::<_, String>(f64::from(i32::from_le_bytes(number)) / SECOND)
        };
        Ok(match game.which {
            Which::Anno1800 => {
                let rises = span(0x1_41CC_16CA, "4885db7430c7442438")?;
                Self { rises, falls: 0.0, floor, is_by_tracks: true }
            }
            Which::Anno117 => {
                let rises = span(0x1_4247_7F88, "85ffc5fa104e38b8")?;
                let falls = span(0x1_4247_8221, "6685d27505ba")?;
                Self { rises, falls, floor, is_by_tracks: false }
            }
        })
    }
}

/// When a clip runs, on the clock of its sequence.
#[derive(Clone, Copy, Debug)]
pub struct Runs {
    pub start: f64,
    /// Infinite: it is never stopped.
    pub end: f64,
    /// `sequence::Clip::beside`.
    pub beside: f64,
}

/// The clock of a sequence.
#[derive(Clone, Copy, Debug)]
pub struct Beat {
    pub length: f64,
    pub speed: f64,
    pub is_looped: bool,
}

/// What runs *seconds* after the sequence began, the newest first: the number of the clip, how long it
/// has run on the clock of the sequence, and its share.
pub fn all(clips: &[Runs], beat: Beat, spans: Spans, seconds: f64) -> Vec<(usize, f64, f64)> {
    let Beat { length, speed, is_looped } = beat;
    if speed <= 0.0 {
        return Vec::new();
    }
    let turns = is_looped && length > 0.0;
    let whole = match seconds.max(0.0) * speed {
        whole if turns || length <= 0.0 => whole,
        whole => whole.min(length),
    };
    let round = if turns { (whole / length).floor() } else { 0.0 };
    // What the round before began can still fall.
    let rounds = [Some(round), (round > 0.0).then_some(round - 1.0)];
    let mut found = Vec::new();
    for (at, own) in clips.iter().enumerate() {
        for round in rounds.into_iter().flatten() {
            let is_endless = turns && own.end.is_infinite();
            if is_endless && round != rounds[0].unwrap_or_default() {
                continue;
            }
            let from = own.start + if is_endless { 0.0 } else { round * length };
            if whole < from {
                continue;
            }
            let until = from - own.start + own.end;
            let rises = match own.beside * speed {
                span if spans.is_by_tracks && span > 0.0 => span,
                _ => spans.rises,
            };
            let after = |now: f64| (now - from) / speed;
            let had = |now: f64| match after(now) / rises {
                part if rises > 0.0 => spans.floor + (1.0 - spans.floor) * part.min(1.0),
                _ => 1.0,
            };
            let holds = !is_looped && own.end >= length;
            let weight = if whole < until || holds {
                had(whole)
            } else {
                let gone = (whole - until) / speed;
                if gone < spans.falls { had(until) * (1.0 - gone / spans.falls) } else { 0.0 }
            };
            if weight > 0.0 {
                found.push((at, whole - from, weight));
            }
        }
    }
    let total: f64 = found.iter().map(|own| own.2).sum();
    found.iter_mut().for_each(|own| own.2 /= total);
    found.sort_by(|one, other| one.1.total_cmp(&other.1));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEAT: Beat = Beat { length: 10.0, speed: 1.0, is_looped: true };
    const OF_1800: Spans = Spans { rises: 0.2, falls: 0.0, floor: 0.0, is_by_tracks: true };
    const OF_117: Spans = Spans { rises: 0.2, falls: 0.2, floor: 0.0, is_by_tracks: false };

    fn two() -> [Runs; 2] {
        [Runs { start: 0.0, end: 6.0, beside: 0.0 }, Runs { start: 4.0, end: 10.0, beside: 2.0 }]
    }

    fn told(spans: Spans, seconds: f64) -> Vec<(usize, i64, i64)> {
        let round = |own: f64| (own * 1000.0).round() as i64;
        let found = all(&two(), BEAT, spans, seconds);
        found.into_iter().map(|(at, runs, share)| (at, round(runs), round(share))).collect()
    }

    #[test]
    fn in_1800_one_rises_while_both_run_and_the_old_one_goes_at_its_end() {
        assert_eq!(told(OF_1800, 3.0), [(0, 3000, 1000)]);
        assert_eq!(told(OF_1800, 5.0), [(1, 1000, 333), (0, 5000, 667)]);
        assert_eq!(told(OF_1800, 6.0), [(1, 2000, 1000)]);
    }

    #[test]
    fn in_117_the_old_one_falls_past_its_end() {
        assert_eq!(told(OF_117, 5.0), [(1, 1000, 500), (0, 5000, 500)]);
        assert_eq!(told(OF_117, 6.1), [(1, 2100, 667), (0, 6100, 333)]);
        assert_eq!(told(OF_117, 6.3), [(1, 2300, 1000)]);
        assert_eq!(told(OF_117, 10.1), [(0, 100, 500), (1, 6100, 500)]); // over the end of the round
    }

    #[test]
    fn one_without_an_end_goes_on_through_the_rounds() {
        let own = [Runs { start: 0.0, end: f64::INFINITY, beside: 0.0 }];
        assert_eq!(all(&own, BEAT, OF_117, 25.0), [(0, 25.0, 1.0)]);
        let once = Beat { is_looped: false, ..BEAT };
        let last = [Runs { start: 0.0, end: 10.0, beside: 0.0 }];
        assert_eq!(all(&last, once, OF_117, 25.0), [(0, 10.0, 1.0)]); // the last stand stays
    }
}
