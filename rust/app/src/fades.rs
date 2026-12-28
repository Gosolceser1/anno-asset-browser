//! Which sequences somebody shows at a moment, and how much of each: app/clip_crossfade.py. One
//! that replaces another fades in while the old one fades out (Anno 1800 0x141dbc810, weights
//! 0x142399c10): it rises from the floor to 1 over the span; once replaced it falls from what it
//! had then. The pose is the sum of both, as shares of 1. Anno 117 does the same from nothing, on its
//! own proof: the line 0x142528230, the shares 0x1425280a0, the one that goes 0x14247836d.
use anno_files::game::{Game, Which};
use anno_files::people::Timeline;
use anno_files::program::Program;

const SECOND: f64 = 1000.0; // the milliseconds of a Timeline
const SAME: f64 = 0.0005; // half a millisecond: the engine compares whole ones

/// Where Anno 117 gives a new clip its shares: `vxorps xmm5, xmm5, xmm5` makes the 0 that goes into the
/// second place (from), what 0x142527364 loaded into the third (to). Without this code: NOT FOUND.
const FROM_NOTHING: (u64, &str) = (
    0x142527372,
    concat!(
        "c5d057ed8904918bc7c4c17a105624412bc0413bf8410f46c4c4e1fa2ac0418b06c5fa59cac5e814c5c4",
        "e1fa2cd1488d0c40498b4528c4c1796eccc5fb11048889548808418b16418b4620498b4d40c5f8104424",
        "30c5fa10c3c4e37921c5108904918b551c418b0e0fbaf21f498b4558c4e37921c420",
    ),
);

/// How long a new sequence fades in, in seconds, and the weight that it begins with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fade {
    pub span: f64,
    pub floor: f64,
}

impl Fade {
    /// From the exe of the *game*; where it cannot be read nothing fades.
    pub fn read(game: &Game) -> Result<Self, String> {
        let program = Program::open(&game.exe())?;
        let number = |at: u64, form: &str| -> Result<[u8; 4], String> {
            let found = program.located(at, &format!("{form}????????"));
            let (_, code) = found.ok_or_else(|| format!("{at:#x}: NOT FOUND in the exe"))?;
            code[code.len() - 4..].try_into().map_err(|_| format!("{at:#x}: no number"))
        };
        let (span, floor) = match game.which {
            Which::Anno1800 => {
                let floor = f32::from_le_bytes(number(0x141DBC9D1, "c74044")?);
                (number(0x140ED768C, "c7442438")?, f64::from(floor))
            }
            Which::Anno117 => {
                let (at, code) = FROM_NOTHING;
                let begins = program.located(at, code).map(|_| 0.0); // the code itself says 0
                let floor = begins.ok_or_else(|| format!("{at:#x}: NOT FOUND in the exe"))?;
                (number(0x143C31146, "c7442438")?, floor)
            }
        };
        Ok(Self { span: f64::from(i32::from_le_bytes(span)) / SECOND, floor })
    }
}

/// A sequence, the seconds it has played, and its share.
pub type Layer = (Option<i64>, f64, f64);

/// One play: the number of its clip, when it began, and the seconds it has played.
type Play = (usize, f64, f64);

/// What the *timeline* shows after so many *seconds*, the newest first. *once*: after how many
/// seconds a sequence that does not repeat has ended.
pub fn layers(
    timeline: &Timeline,
    seconds: f64,
    fade: Option<Fade>,
    is_cut: impl Fn(Option<i64>, f64) -> bool,
) -> Vec<Layer> {
    let seconds = seconds.max(0.0);
    let now = timeline.clip(seconds);
    // What repeats can open in the middle of a clip: that one rises from there on.
    let [lead, length] = [timeline.lead, timeline.length].map(|own| own as f64 / SECOND);
    let is_again = seconds >= length && length > lead;
    let gone = if is_again { now.1.min((seconds - lead) % (length - lead)) } else { now.1 };
    let Some(fade) = fade.filter(|own| own.span > 0.0 && gone < own.span) else {
        return vec![(now.0, now.1, 1.0)];
    };
    let recent = plays(timeline, seconds, fade.span);
    let weights: Vec<f64> =
        (0..recent.len()).map(|at| weight(timeline, &recent, at, seconds, fade, &is_cut)).collect();
    let total: f64 = weights.iter().sum();
    let layer = |&(clip, _, local): &Play, share| (timeline.clips[clip].sequence, local, share);
    if total <= 0.0 {
        return vec![(now.0, now.1, 1.0)];
    }
    let seen = recent.iter().zip(&weights).filter(|own| *own.1 > 0.0);
    seen.map(|(play, weight)| layer(play, weight / total)).collect()
}

/// The share that is left of a sequence that played for long, so many *seconds* after another one
/// took its place.
pub fn left(seconds: f64, fade: Option<Fade>) -> f64 {
    let Some(Fade { span, floor }) = fade.filter(|own| seconds < own.span) else { return 0.0 };
    let gone = (seconds / span).max(0.0);
    let [new, old] = [floor + (1.0 - floor) * gone, 1.0 + (floor - 1.0) * gone];
    old / (new + old)
}

/// Whether a sequence that another one replaces after so many *seconds* goes at once instead of
/// fading out: its *length* in its own time, its *speed* and whether it repeats. *counted*: from
/// where to where in it runs the clip that is on then, if that has a LoopCount; an end of 0 is none.
/// Both games cut such a clip before its end (Anno 1800 0x141dbc954, Anno 117 0x14247822d), and
/// what does not repeat and has played exactly to its end (0x141dbc967, 0x142478238).
pub fn is_cut(
    seconds: f64,
    (length, speed, is_looped): (f64, f64, bool),
    counted: Option<[f64; 2]>,
) -> bool {
    let speed = if speed == 0.0 { 1.0 } else { speed };
    let round = length / speed;
    if !is_looped && (seconds - round).abs() <= SAME {
        return true;
    }
    let repeats = is_looped && round > 0.0;
    let on = if repeats { seconds.max(0.0) % round } else { seconds };
    // Replaced where a round ends, it is at its end.
    let is_whole = repeats && seconds > SAME && (on <= SAME || round - on <= SAME);
    let is_on = |[_, end]: [f64; 2]| end <= 0.0 || on * speed < end;
    !is_whole && counted.is_some_and(is_on)
}

fn weight(
    timeline: &Timeline,
    recent: &[Play],
    place: usize,
    elapsed: f64,
    Fade { span, floor }: Fade,
    is_cut: &impl Fn(Option<i64>, f64) -> bool,
) -> f64 {
    let (clip, began, _) = recent[place];
    let risen = |until: f64| (floor + (1.0 - floor) * (until - began) / span).min(1.0);
    if place == 0 {
        return risen(elapsed);
    }
    let replaced = recent[place - 1].1;
    let gone = (elapsed - replaced) / span;
    if gone >= 1.0 || is_cut(timeline.clips[clip].sequence, replaced - began) {
        return 0.0;
    }
    let had = risen(replaced);
    had + (floor - had) * gone
}

/// Back in time and across the repeats, up to the first one that began before the *span*.
fn plays(timeline: &Timeline, elapsed: f64, span: f64) -> Vec<Play> {
    let clips = &timeline.clips;
    let [lead, length] = [timeline.lead, timeline.length].map(|own| own as f64 / SECOND);
    let [start, since] =
        [|own: &anno_files::people::Clip| own.at, |own: &anno_files::people::Clip| own.since]
            .map(|of| clips.iter().map(|own| of(own) as f64 / SECOND).collect::<Vec<f64>>());
    let period = length - lead;
    let at = if elapsed < length || period <= 0.0 {
        elapsed
    } else {
        lead + (elapsed - lead).rem_euclid(period)
    };
    let mut passes = if period > 0.0 { ((elapsed - at) / period).round_ties_even() } else { 0.0 };
    let last = clips.len() - 1;
    let mut index = start.partition_point(|&own| own <= at).saturating_sub(1);
    let (mut recent, mut idle): (Vec<Play>, usize) = (Vec::new(), 0);
    loop {
        let offset = passes * period;
        if passes != 0.0 && since[index] < lead {
            // What repeats opens in the middle of this one.
            if clips[last].sequence == clips[index].sequence {
                // Set again without a restart: it simply plays on.
                index = last;
                passes = if since[last] >= lead { passes - 1.0 } else { 0.0 };
                idle += 1;
                if idle > clips.len() + 1 {
                    return recent;
                }
                continue;
            }
            recent.push((index, offset + lead, elapsed - offset - since[index]));
            index = last;
            passes -= 1.0;
        } else {
            let began = since[index];
            recent.push((index, offset + began, elapsed - offset - began));
            while index > 0 && since[index - 1] == began {
                index -= 1; // one play, cut where it was hidden
            }
            if passes != 0.0 && (index == 0 || began <= lead) {
                index = last;
                passes -= 1.0;
            } else if index == 0 {
                return recent;
            } else {
                index -= 1;
            }
        }
        idle = 0;
        if recent.last().is_none_or(|own| elapsed - own.1 >= span) {
            return recent;
        }
    }
}

#[cfg(test)]
mod tests {
    use anno_files::people::Clip;

    use super::*;

    #[test]
    fn a_counted_clip_is_cut_before_its_end() {
        let plain = (2.0, 1.0, true);
        assert!(!is_cut(1.0, plain, None) && !is_cut(2.0, plain, None));
        assert!(is_cut(1.0, plain, Some([0.0, 0.0])) && is_cut(3.0, plain, Some([0.0, 1.5])));
        // At the end of a round, or once it is over by itself, it fades.
        assert!(!is_cut(4.0, plain, Some([0.0, 2.0])) && !is_cut(3.7, plain, Some([0.0, 1.5])));
        let once = (2.0, 2.0, false);
        assert!(is_cut(1.0, once, None) && !is_cut(0.8, once, None) && !is_cut(1.4, once, None));
        assert!(is_cut(0.8, once, Some([0.0, 2.0])) && !is_cut(1.4, once, Some([0.0, 2.0])));
    }

    #[test]
    fn one_rises_while_the_other_falls() {
        let clip = |at, sequence| Clip { at, sequence: Some(sequence), since: at };
        let timeline = Timeline {
            motion: Vec::new(),
            clips: vec![clip(0, 1), clip(2000, 2)],
            opacity: Vec::new(),
            scales: Vec::new(),
            lead: 0,
            length: 4000,
        };
        let fade = Some(Fade { span: 0.4, floor: 0.0 });
        let at = |seconds, cut| layers(&timeline, seconds, fade, |_, _| cut);
        assert_eq!(at(1.0, false), [(Some(1), 1.0, 1.0)]);
        let both = at(2.1, false);
        assert_eq!(both.iter().map(|own| own.0).collect::<Vec<_>>(), [Some(2), Some(1)]);
        assert!((both[0].2 - 0.25).abs() < 1e-9 && (both[1].1 - 2.1).abs() < 1e-9);
        assert_eq!(at(2.1, true), [(Some(2), 0.10000000000000009, 1.0)]); // it had ended
        let again = at(4.1, false); // the first again, over the last of the round before
        assert_eq!(again.iter().map(|own| own.0).collect::<Vec<_>>(), [Some(1), Some(2)]);
        assert_eq!(layers(&timeline, 2.1, None, |_, _| false).len(), 1);
        // What a gun does knows no timeline.
        for (seconds, floor) in [(0.0, 0.0), (0.1, 0.0), (0.1, 0.25), (0.39, 0.25)] {
            let fade = Some(Fade { span: 0.4, floor });
            let both = layers(&timeline, 2.0 + seconds, fade, |_, _| false);
            let old = both.iter().find(|own| own.0 == Some(1)).map_or(0.0, |own| own.2);
            assert!((left(seconds, fade) - old).abs() < 1e-9, "{seconds} {floor}");
        }
        assert_eq!([left(0.4, fade), left(0.0, None)], [0.0, 0.0]);
        // It opens in the middle of the first one, which rises there too.
        let timeline = Timeline { lead: 1000, ..timeline };
        let again = layers(&timeline, 4.1, fade, |_, _| false);
        assert_eq!(again.iter().map(|own| own.0).collect::<Vec<_>>(), [Some(1), Some(2)]);
        assert!((again[0].1 - 1.1).abs() < 1e-9 && (again[0].2 - 0.25).abs() < 1e-9);
        assert_eq!(layers(&timeline, 4.5, fade, |_, _| false).len(), 1);
    }
    /// The span of both games was read by hand in the exe, the floor of Anno 117 too.
    #[test]
    #[ignore = "reads the installed games"]
    fn the_games_say_how_a_sequence_begins() {
        let read = |folder: &str| {
            let folder = format!("C:/Program Files (x86)/Steam/steamapps/common/{folder}");
            Fade::read(&Game::open(folder.as_ref()).unwrap()).unwrap()
        };
        assert_eq!(read("Anno 117 - Pax Romana"), Fade { span: 0.166, floor: 0.0 });
        let own = read("Anno 1800");
        assert!(own.span > 0.0 && (0.0..1.0).contains(&own.floor), "{own:?}");
    }
}
