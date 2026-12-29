//! `--check <file> --glide <time> <time> [<time> ...]`: the way from one time of day to the next as a film, for a look
//! without a window: some of its pictures in a folder of the file's name, and how long the longest took. With `each`
//! behind the times all of its pictures are saved. A time is dawn, day, dusk, night, or at-<thousandths of a second after
//! midnight>; run-<from>-<to>-<each> is a day that runs: it moves on by so many thousandths in each step of the game.
use std::path::Path;
use std::time::Instant;

use crate::picture::Scene;
use crate::recorder::Look;
use crate::trace::{Trace, mark};
use crate::wishes::{Sees, Time};

/// Pictures a second, how many of them are saved, and when a way that does not end is given up.
const PACE: f64 = 60.0;
const EACH: usize = 6;
const ALL: &str = "each";
const LONGEST: usize = 1200;

/// Seconds of a step of both games (`anno_files::hours`), as the window tells a day that runs.
const STEP: f64 = 0.1;

/// A time to go to, and for a day that runs until when and by how much in each step.
#[derive(Clone, Copy)]
pub struct Wanted {
    time: Time,
    runs: Option<(u32, u32)>,
}

/// The times that the line of the program names; empty: it does not ask for it.
pub fn wanted() -> Result<Vec<Wanted>, String> {
    let time = |word: String| {
        if let Some(own) = word.strip_prefix("run-") {
            let all: Option<Vec<u32>> = own.split('-').map(|own| own.parse().ok()).collect();
            if let Some(&[from, to, each]) = all.as_deref().filter(|own| own.last() != Some(&0)) {
                return Ok(Wanted { time: Time::At(from), runs: Some((to, each)) });
            }
        }
        if let Some(own) = word.strip_prefix("at-").and_then(|own| own.parse().ok()) {
            return Ok(Wanted { time: Time::At(own), runs: None });
        }
        let all = [Time::Dawn, Time::Day, Time::Dusk, Time::Night];
        let own = all.into_iter().find(|own| own.name().to_lowercase() == word);
        let own = own.map(|time| Wanted { time, runs: None });
        own.ok_or(format!("--glide: {word} is no time of day"))
    };
    words().filter(|word| word != ALL).map(time).collect()
}

fn words() -> impl Iterator<Item = String> {
    crate::told("--glide").take_while(|word| !word.starts_with("--"))
}

pub fn films(
    scene: &mut Scene,
    look: &Look,
    folder: &Path,
    times: &[Wanted],
) -> Result<String, String> {
    let (mut pixels, mut said, mut now) = (Vec::new(), Vec::new(), 0.0);
    let each = if words().any(|word| word == ALL) { 1 } else { EACH };
    for (number, &Wanted { time, mut runs }) in times.iter().enumerate() {
        scene.takes_wish(Sees::Game(time))?;
        let (mut many, mut longest, mut told, mut at_now) = (0, (0.0_f64, 0), now, time);
        scene.trace = Some(Trace::new(1000.0 / PACE)?);
        loop {
            now += 1.0 / PACE;
            let begun = Instant::now();
            mark(&mut scene.trace, "movement, dust and collisions");
            scene.step(now)?;
            scene.draw()?;
            mark(&mut scene.trace, "waits for the card");
            (look.wait)();
            scene.trace.iter_mut().for_each(Trace::ends);
            let took = begun.elapsed().as_secs_f64() * 1e3;
            if took > longest.0 {
                longest = (took, many);
            }
            if let (Time::At(at), Some((to, each))) = (at_now, runs)
                && now - told >= STEP
            {
                at_now = Time::At((at + each).min(to));
                scene.takes_wish(Sees::Game(at_now))?;
                (told, runs) = (now, runs.filter(|_| at + each < to));
            }
            let goes_on = (scene.glides() || runs.is_some()) && many < LONGEST;
            if number > 0 && (many % each == 0 || !goes_on) {
                (look.read)(&mut pixels);
                let name = format!("{number}_{}_{many:03}.tga", time.name().to_lowercase());
                (look.save)(&folder.join(name).to_string_lossy(), &pixels)?;
            }
            many += 1;
            if !goes_on {
                break;
            }
        }
        let steps = scene.trace.take().map(|own| own.steps_and_late()).unwrap_or_default();
        let (took, at) = longest;
        said.push(format!(
            "{}: {many} pictures, the longest {took:.1} ms, number {at}\n{steps}",
            time.name()
        ));
    }
    Ok(said.join("\n"))
}
