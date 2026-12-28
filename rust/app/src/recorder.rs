//! Plays a show without a window and writes down every picture of it (`--check --record <folder>`
//! with `--show "<name>"` or `--show all`), and marks what goes wrong: tools/dev/tracing/
//! recorder.py. A line of trace.jsonl for each picture: when, how long it took, how bright it is
//! and where the camera is. Marks: SLOW, a JUMP in brightness (with the pictures before and after
//! it), an ERROR of OpenGL. What the driver says goes into the log (driver_log.rs). With
//! `--sheet <seconds>` also its pictures so many seconds apart (sheet.rs), and with `--short` it
//! draws only those, which takes a tenth of the time. `--from <seconds>` draws nothing before that,
//! `--limit <seconds>` ends each show there, and `--views` (views.rs) has its last picture from
//! other places. `--speed`: the times alone, no picture is looked at.
use std::fmt::Write as _;
use std::path::Path;
use std::time::Instant;

use crate::picture::Scene;
use crate::sheet::Sheet;
use crate::show;
use crate::trace::{Trace, mark};
use crate::views;

const PACE: f64 = 60.0; // pictures a second
const GOAL: f64 = 6.25; // milliseconds for a picture: 160 a second
const SLOW: f64 = 50.0; // milliseconds for one picture
const JUMP: f64 = 2.5; // of 255, between two pictures that follow each other
const EACH: usize = 37; // one of so many pixels is looked at
const LONGEST: usize = 7200; // pictures: two minutes
const LIES: usize = 30; // pictures from one look at what lies where to the next
const JOINS: f64 = 0.2; // seconds before a picture of the sheet: from there on --short draws all, as
// some of it comes together over several pictures
const MARKS: usize = 40; // that are written out

type Pixels = Vec<[u8; 4]>;

/// One picture of the show, ready to be looked at, and what OpenGL has to say.
pub struct Look<'a> {
    pub read: &'a dyn Fn(&mut Pixels) -> u32,
    /// Only until the card has drawn it.
    pub wait: &'a dyn Fn() -> u32,
    pub save: &'a dyn Fn(&str, &Pixels) -> Result<(), String>,
    pub wide: usize,
}

/// How bright the picture is in the mean, red, green and blue.
fn mean(pixels: &Pixels) -> [f64; 3] {
    let (mut sum, mut many) = ([0_u64; 3], 0_u64);
    for own in pixels.iter().step_by(EACH) {
        (0..3).for_each(|at| sum[at] += u64::from(own[at]));
        many += 1;
    }
    sum.map(|own| own as f64 / many.max(1) as f64)
}

fn all(mean: [f64; 3]) -> f64 {
    mean.iter().sum::<f64>() / 3.0
}

#[derive(Default)]
struct Record {
    lines: String,
    /// What each step of a picture took.
    steps: String,
    marks: Vec<String>,
    /// Where all that fell lies in the end.
    lies: String,
    times: Vec<f64>,
}

/// One show from its first picture to its last.
fn plays(
    scene: &mut Scene,
    look: &Look,
    folder: &Path,
    name: &str,
    into: &mut Record,
) -> Result<(), String> {
    if !scene.plays(name, 0.0) {
        return Err(format!("there is no show \"{name}\""));
    }
    scene.collides();
    let is_looked_at = !std::env::args().any(|word| word == "--speed");
    if is_looked_at {
        scene.waits_for_plan(); // else it comes while pictures are drawn, as in the window
    }
    scene.debris.comes(true);
    // A sheet shows what one sees in the window: there it waits until the camera is there.
    let as_seen = crate::told("--sheet").next().is_some();
    if let Some(show) = scene.show.as_mut().filter(|_| !as_seen) {
        show.begin(0.0);
    }
    let (mut before, mut now) = (Pixels::new(), Pixels::new());
    let mut bright = None;
    let mut lies = Vec::new();
    let file = name.to_lowercase().replace(|own: char| !own.is_alphanumeric(), "_");
    let second = |word| crate::told(word).next().and_then(|own| own.parse::<f64>().ok());
    let from = second("--from").unwrap_or(0.0);
    let mut sheet = Sheet::wanted(folder.join(format!("sheet_{file}.png")), look.wide, from);
    let views = views::wanted()?;
    let is_short = as_seen && std::env::args().any(|word| word == "--short");
    if is_short || from > 0.0 {
        scene.trace = None; // times of a film with gaps say nothing
    }
    let limit = second("--limit");
    for number in 0..LONGEST {
        let seconds = number as f64 / PACE;
        let begins = Instant::now();
        mark(&mut scene.trace, "movement, dust and collisions");
        let goes_on = scene.step(seconds)? && scene.is_playing();
        let moved = begins.elapsed().as_secs_f64() * 1e3;
        let ends = !goes_on || limit.is_some_and(|own| seconds >= own);
        let is_left_out = seconds < from || is_short && !sheet.is_near(seconds, JOINS);
        if is_left_out && !ends {
            bright = None; // the next one follows no other
            continue;
        }
        scene.draw()?;
        std::mem::swap(&mut before, &mut now);
        crate::trace::mark(&mut scene.trace, "waits for the card");
        // Both wait for the card.
        let error = if is_looked_at { (look.read)(&mut now) } else { (look.wait)() };
        scene.trace.iter_mut().for_each(Trace::ends);
        let took = begins.elapsed().as_secs_f64() * 1e3;
        let own = is_looked_at.then(|| mean(&now));
        if is_looked_at {
            sheet.takes(seconds, &now)?;
        }
        let eye = scene.camera.eye();
        let said = own.map(|[red, green, blue]| {
            format!("\"mean\": [{red:.2}, {green:.2}, {blue:.2}], ")
        });
        let _ = writeln!(
            into.lines,
            "{{\"show\": {name:?}, \"t\": {seconds:.3}, \"step_ms\": {moved:.2}, \
             \"all_ms\": {took:.2}, {}\"yaw\": {:.3}, \"zoom\": {:.3}}}",
            said.unwrap_or_default(),
            eye.yaw,
            eye.zoom
        );
        // The first ones wait for what is brought to the card.
        if number > 2 {
            into.times.push(took);
            if took > SLOW {
                into.marks.push(format!(
                    "SLOW {name} at {seconds:.2} s: {took:.0} ms, {moved:.0} of it to move"
                ));
            }
        }
        if error != 0 {
            into.marks.push(format!("ERROR {name} at {seconds:.2} s: OpenGL {error:#x}"));
        }
        let last = std::mem::replace(&mut bright, own);
        if let (Some(own), Some(last)) = (own, last)
            && (all(own) - all(last)).abs() > JUMP
        {
            let file = format!("jump_{:03}", into.marks.len());
            into.marks.push(format!(
                "JUMP {name} at {seconds:.2} s: {:.1} -> {:.1}, {file}",
                all(last),
                all(own)
            ));
            if into.marks.len() <= MARKS && !views.0 && views.1.is_empty() {
                for (own, end) in [(&before, "a"), (&now, "b")] {
                    let file = folder.join(format!("{file}{end}.tga"));
                    (look.save)(&file.to_string_lossy(), own)?;
                }
            }
        }
        if let Some(show) = scene.show.as_ref().filter(|_| number % LIES == 0) {
            lies = show.ruins.lies(); // gone with the show
        }
        if ends {
            views::draws(scene, look, folder, &views)?;
            into.lies += &format!("{name}:\n{}\n", lies.join("\n"));
            return sheet.saves();
        }
    }
    into.marks.push(format!("ERROR {name}: it does not end"));
    Ok(())
}

/// Record the show called *name*, or all of them; what there is to say.
pub fn records(
    scene: &mut Scene,
    look: &Look,
    folder: &Path,
    name: &str,
) -> Result<String, String> {
    let failed = |error| format!("{}: {error}", folder.display());
    std::fs::create_dir_all(folder).map_err(failed)?;
    let mut own = Record::default();
    let all = show::names_of(scene.which());
    let names: Vec<&str> = if name == "all" { all.collect() } else { vec![name] };
    for one in names {
        scene.trace = Some(Trace::new(GOAL)?);
        plays(scene, look, folder, one, &mut own)?;
        if let Some(trace) = scene.trace.take() {
            own.steps += &format!("\n{one}:\n{}", trace.steps_and_late());
        }
    }
    let Record { lines, steps, marks, lies, mut times } = own;
    times.sort_by(f64::total_cmp);
    let at = |share: f64| times.get((times.len() as f64 * share) as usize).copied().unwrap_or(0.0);
    let mut said = format!(
        "{} pictures, middle {:.1} ms, one of 100 over {:.1}, slowest {:.0} ms; {} marks",
        times.len(),
        at(0.5),
        at(0.99),
        times.last().unwrap_or(&0.0),
        marks.len()
    );
    marks.iter().take(MARKS).for_each(|own| said += &format!("\n  {own}"));
    said += &steps;
    std::fs::write(folder.join("trace.jsonl"), lines).map_err(failed)?;
    std::fs::write(folder.join("marks.txt"), marks.join("\n")).map_err(failed)?;
    std::fs::write(folder.join("lies.txt"), lies).map_err(failed)?;
    Ok(said)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_bright_a_picture_is() {
        let own = vec![[10, 20, 60, 255]; 100];
        assert_eq!(mean(&own), [10.0, 20.0, 60.0]);
        assert!((all(mean(&own)) - 30.0).abs() < 1e-9);
    }
}
