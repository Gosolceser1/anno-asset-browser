//! `--check <file> --glide <time> <time> [<time> ...]`: the way from one time of day to the next as a film, for a look
//! without a window: some of its pictures in a folder of the file's name, and how long the longest took. With `each`
//! behind the times all of its pictures are saved.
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

/// The times that the line of the program names; empty: it does not ask for it.
pub fn wanted() -> Result<Vec<Time>, String> {
    let time = |word: String| {
        let all = [Time::Dawn, Time::Day, Time::Dusk, Time::Night];
        let own = all.into_iter().find(|own| own.name().to_lowercase() == word);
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
    times: &[Time],
) -> Result<String, String> {
    let (mut pixels, mut said, mut now) = (Vec::new(), Vec::new(), 0.0);
    let each = if words().any(|word| word == ALL) { 1 } else { EACH };
    for (number, &time) in times.iter().enumerate() {
        scene.takes_wish(Sees::Game(time))?;
        let (mut many, mut longest) = (0, (0.0_f64, 0));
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
            let goes_on = scene.glides() && many < LONGEST;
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
