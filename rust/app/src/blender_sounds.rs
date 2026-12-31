//! What an object sounds like, for Blender: a folder beside the .glb with a sound file for all that sounds as long as the
//! object stands there and one for each sound of its sequence with all the times that it comes in a round, and a list of
//! when each begins.
//! `tools/blender-scripts/blender_sounds.py` makes speakers of them. The mix is that of the window without a distance: how a
//! sound gets quieter is Blender's own way there, not the games' curves.
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anno_files::json::Json;
use anno_sound::around::Around;
use anno_sound::clip::{Frame, RATE};
use anno_sound::cues::Cue;
use anno_sound::ear::Ears;
use anno_sound::library::{Library, Set};
use anno_sound::mixer::Mixer;

use crate::cast;
use crate::model::Model;
use crate::plays::Picks;
use crate::shelf::Shelf;

/// Seconds of what never ends; then it begins again. The viewer's choice, as the next two.
const ROUND: f64 = 60.0;
/// The longest sound of a sequence, and how much is made at once.
const LONGEST: f64 = 30.0;
const BLOCK: f64 = 0.5;
/// The longest round of a sequence that gets a file of its own; in a longer one each time has its own entry.
const LONGEST_ROUND: f64 = 300.0;
/// The list in that folder.
const LIST: &str = "sounds.json";

/// The folder of the .glb *model*.
fn folder(model: &Path) -> PathBuf {
    model.with_extension("sounds")
}

/// Both sides as one: Blender only hears where a sound comes from if it has one.
fn wave(frames: &[Frame]) -> Vec<u8> {
    let bytes = 2 * frames.len() as u32;
    let mut own = Vec::with_capacity(44 + bytes as usize);
    own.extend(b"RIFF");
    own.extend((36 + bytes).to_le_bytes());
    own.extend(b"WAVEfmt ");
    own.extend(16_u32.to_le_bytes());
    own.extend(1_u16.to_le_bytes()); // plain numbers
    own.extend(1_u16.to_le_bytes()); // one channel
    own.extend(RATE.to_le_bytes());
    own.extend((2 * RATE).to_le_bytes());
    own.extend(2_u16.to_le_bytes());
    own.extend(16_u16.to_le_bytes());
    own.extend(b"data");
    own.extend(bytes.to_le_bytes());
    for [left, right] in frames {
        own.extend((i32::midpoint((*left).into(), (*right).into()) as i16).to_le_bytes());
    }
    own
}

/// What *mixer* plays, until it is over or for so many seconds. None: it is silent.
fn mixed(mut mixer: Mixer, longest: f64) -> Option<Vec<Frame>> {
    let mut found = Vec::new();
    while mixer.seconds() < longest && !(mixer.seconds() > 0.0 && mixer.is_over()) {
        found.extend(mixer.render((BLOCK * f64::from(RATE)) as usize, 1.0));
    }
    let long = found.iter().rposition(|own| *own != [0; 2])? + 1;
    found.truncate(long);
    Some(found)
}

/// Everything that one sound of a sequence plays in a round of so many frames.
struct Round {
    guid: i64,
    every: f64,
    mix: Vec<[i32; 2]>,
}

impl Round {
    /// What goes on beyond the end is heard as the next round begins.
    fn add(&mut self, start: f64, own: &[Frame]) {
        let long = self.mix.len();
        let from = (start * f64::from(RATE)) as usize;
        for (at, frame) in own.iter().enumerate() {
            let to = &mut self.mix[(from + at) % long];
            (0..2).for_each(|side| to[side] += i32::from(frame[side]));
        }
    }

    fn frames(&self) -> Vec<Frame> {
        let most = [i16::MIN, i16::MAX].map(i32::from);
        self.mix.iter().map(|own| own.map(|side| side.clamp(most[0], most[1]) as i16)).collect()
    }
}

fn entry(name: &str, file: &str, start: f64, every: f64) -> Json {
    Json::Object(vec![
        ("name".into(), name.into()),
        ("file".into(), file.into()),
        ("start".into(), start.into()),
        // After so many seconds it begins again; 0: never.
        ("every".into(), every.into()),
    ])
}

/// Write what the model *file* of *shelf* sounds like with those *picks* beside the .glb *model*: how many sounds.
pub fn of(shelf: &Shelf, file: &str, picks: Picks, model: &Path) -> Result<usize, String> {
    let opening = cast::picked(file, &shelf.game, &shelf.catalogue, picks);
    let plays = Model::of(&shelf.game, file, &opening)?.plays;
    if plays.sounds.is_empty() {
        return Ok(0);
    }
    let library = Arc::new(Library::open(&shelf.game.folder)?);
    let around = Around { region: plays.region.clone(), period: None };
    beside(library.sets(&plays.sounds, &around), model)
}

/// Write the sounds of *set* beside *model*: how many there are. Nothing is written when it is silent.
fn beside(set: Set, model: &Path) -> Result<usize, String> {
    let to = folder(model);
    let mut files: Vec<(String, Vec<Frame>)> = Vec::new();
    let mut all = Vec::new();
    if let Some(mut own) = mixed(Mixer::new(set.ambient, Ears::default()), ROUND) {
        own.resize((ROUND * f64::from(RATE)) as usize, [0; 2]);
        files.push(("around.wav".into(), own));
        all.push(entry("Sounds around", "around.wav", 0.0, ROUND));
    }
    let mut known: HashMap<(i64, String, u64), Option<Vec<Frame>>> = HashMap::new();
    let mut rounds: Vec<Round> = Vec::new();
    for (cue, is_looped) in &set.cues {
        let key = (cue.guid, cue.cfg.clone());
        let Some(makes) = set.events.get(&key) else { continue };
        let long = lasts(cue, *is_looped);
        let file = known.entry((key.0, key.1, long.to_bits())).or_insert_with(|| {
            let mut mixer = Mixer::new(Vec::new(), Ears::default());
            mixer.start(0, makes.clone(), *is_looped, 0.0);
            mixed(mixer, long)
        });
        let Some(own) = file else { continue };
        let speed = if cue.speed > 0.0 { cue.speed } else { 1.0 };
        let every = if cue.repeats { cue.length / speed } else { 0.0 };
        let start = cue.start / speed;
        let long = (every * f64::from(RATE)) as usize;
        if long == 0 || every > LONGEST_ROUND {
            let name = format!("{}_{}.wav", cue.guid, files.len());
            all.push(entry(&format!("Sound {}", cue.guid), &name, start, every));
            files.push((name, own.clone()));
            continue;
        }
        let same = |own: &Round| own.guid == cue.guid && own.mix.len() == long;
        let at = rounds.iter().position(same).unwrap_or_else(|| {
            rounds.push(Round { guid: cue.guid, every, mix: vec![[0; 2]; long] });
            rounds.len() - 1
        });
        rounds[at].add(start, own);
    }
    for own in rounds {
        let name = format!("{}_{}.wav", own.guid, files.len());
        all.push(entry(&format!("Sound {}", own.guid), &name, 0.0, own.every));
        files.push((name, own.frames()));
    }
    if all.is_empty() {
        return Ok(0);
    }
    let count = all.len();
    let list = Json::Object(vec![("sounds".into(), Json::List(all))]);
    let writes = || {
        fs::create_dir_all(&to)?;
        for (name, own) in &files {
            fs::write(to.join(name), wave(own))?;
        }
        fs::write(to.join(LIST), list.to_string())
    };
    writes().map_err(|why| format!("{}: {why}", to.display()))?;
    Ok(count)
}

/// How long that sound is made: one without an end of its own stops with its sequence.
fn lasts(cue: &Cue, is_looped: bool) -> f64 {
    let end = cue.end.unwrap_or(cue.length);
    let own = if is_looped && end > cue.start { end - cue.start } else { LONGEST };
    own.min(LONGEST)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wave_says_how_long_it_is_and_has_one_side() {
        let own = wave(&[[100, 300], [-2, -4]]);
        assert_eq!(own.len(), 48);
        assert_eq!(own[40..44], 4_u32.to_le_bytes());
        assert_eq!(own[44..], [200, 0, 253, 255]);
    }

    #[test]
    fn a_round_goes_on_in_the_next_and_does_not_wrap_when_loud() {
        let mut own = Round { guid: 1, every: 3.0, mix: vec![[0; 2]; 3] };
        own.add(2.0 / f64::from(RATE), &[[30_000, -30_000], [5, 6]]);
        own.add(2.0 / f64::from(RATE), &[[30_000, -30_000]]);
        assert_eq!(own.frames(), [[5, 6], [0, 0], [i16::MAX, i16::MIN]]);
    }

    /// An object as "Open in Blender" makes it: the .glb, and its sounds beside it.
    #[test]
    #[ignore = "needs a game (ANNO_GAME), the .cfg of an object (ANNO_NAME) and a file to write (ANNO_GLB)"]
    fn an_object_goes_to_blender_with_its_sounds() {
        let told = |name| std::env::var(name).unwrap();
        let game = told("ANNO_GAME");
        // It can be the folder of a mod, too.
        let file = crate::modded::laid(game.as_ref(), told("ANNO_NAME")).unwrap();
        let shelf = Shelf::read(game.as_ref()).unwrap();
        let to = PathBuf::from(told("ANNO_GLB"));
        println!("{file}");
        let (own, report) = crate::desk::object_exported(&shelf, &file, 1024).unwrap();
        fs::write(&to, own).unwrap();
        println!(
            "{} of {} parts, {} further movements",
            report.placed, report.all, report.movements
        );
        report.left_out.iter().for_each(|own| println!("  NOT IN THE FILE: {own}"));
        println!("SOUNDS {}", of(&shelf, &file, Picks::default(), &to).unwrap());
    }

    #[test]
    fn what_is_silent_leaves_no_folder() {
        let to = std::env::temp_dir().join("anno-no-sounds.glb");
        assert_eq!(beside(Set::default(), &to), Ok(0));
        assert!(!folder(&to).exists());
    }
}
