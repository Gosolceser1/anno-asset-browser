//! Every entry of the Show menu one after the other, for whoever polishes them: `--strip all`, or a
//! group or a name instead of all, with `--record <folder>`. Of each a sheet of small pictures:
//! eight moments as the film camera sees them, and below the same from two sides that stand still.
//! Four of these together, half as large, are a page (`page_1.png` ...).
//! And a line in strips.txt of what can be measured: what hangs in the air when all lies still, how
//! deep things are in each other, what leaps (a piece, somebody, the camera, a part of the picture
//! that is another one all at once), how fast the camera turns, and whether the object is the same
//! after it as before it.
use std::collections::VecDeque;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::path::Path;

use anno_crowd::hologram;
use anno_effects::film_camera::Eye;
use anno_effects::shape::{Way, length, minus};
use anno_effects::shots::ALONE;
use anno_files::game::Which;

use crate::picture::Scene;
use crate::planned;
use crate::recorder::Look;
use crate::sheet;
use crate::show;
use crate::window::say;

const PACE: f64 = 60.0; // pictures a second
const LONGEST: usize = 7200; // pictures: two minutes
const WIDE: usize = 480; // dots of a small picture
const ACROSS: usize = 8; // pictures beside each other on a page, half as wide
const ROWS: usize = 8; // of a page
const PART: usize = 10; // dots along a side of a part of it that is looked at for itself
const EVERY: usize = 6; // pictures from one that is kept to the next, of what has no moments
const AWAY: f64 = 0.62; // the zoom of the sides: what flies is in the picture too
const HIGHER: f64 = 0.12; // radians: the other side looks from further up
const RESTS: usize = 240; // pictures after its end until nothing of it is left
const LEAPS: f64 = 4.0; // times as much as before and after it: that came all at once
const LEAST: [f64; 4] = [0.01, 0.01, 0.4, 7.0]; // of the size, of the size, degrees, of 255
const DIFFERS: f64 = 5.0; // of 255: a part that is not as it was
const TOLD: usize = 6; // of each kind
const FEW: usize = 8; // parts of the picture: fewer are a lamp that flickers, or an edge
const STILL: usize = 4; // which of the moments of `Show::looked_at` is the last before it runs back

/// The lines go up, as the card gives them.
type Small = Vec<[u8; 4]>;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Blueprint,
    Hologram,
    Assemble,
    TakeApart,
    Camera(usize),
}

impl Kind {
    fn group(self) -> &'static str {
        match self {
            Self::Blueprint => "Blueprints",
            Self::Hologram => "Holograms",
            Self::Assemble => "Assemble",
            Self::TakeApart => "Take apart",
            Self::Camera(_) => "Camera",
        }
    }
}

/// The entries of the menu for that game which *wanted* names: all, those of a group, or one.
fn entries(which: Option<Which>, wanted: &str) -> Vec<(Kind, &'static str)> {
    let shows = show::names_of(which).enumerate().map(|(number, name)| {
        (if number < show::together() { Kind::Assemble } else { Kind::TakeApart }, name)
    });
    let plans = planned::NAMES.into_iter().map(|own| (Kind::Blueprint, own));
    let holograms = hologram::STYLES.iter().map(|own| (Kind::Hologram, own.name));
    let shots = ALONE.iter().enumerate().map(|(number, own)| (Kind::Camera(number), own.0));
    plans
        .chain(holograms)
        .chain(shows)
        .chain(shots)
        .filter(|own| wanted == "all" || wanted == own.0.group() || wanted == own.1)
        .collect()
}

/// *pixels*, so *wide*, as a small picture.
fn smaller(pixels: &[[u8; 4]], wide: usize) -> Small {
    smaller_by(pixels, wide, (wide / WIDE).max(1))
}

/// The same with one dot for each square of so many along a side.
fn smaller_by(pixels: &[[u8; 4]], wide: usize, by: usize) -> Small {
    let (across, high) = (wide / by, pixels.len() / wide / by);
    let mut sums = vec![[0_u32; 3]; across * high];
    for (line, row) in pixels.chunks_exact(wide).take(high * by).enumerate() {
        let into = &mut sums[line / by * across..][..across];
        for (sum, dots) in into.iter_mut().zip(row.chunks_exact(by)) {
            for dot in dots {
                (0..3).for_each(|at| sum[at] += u32::from(dot[at]));
            }
        }
    }
    let many = (by * by) as u32;
    sums.iter()
        .map(|&own| own.map(|sum| (sum / many) as u8))
        .map(|[r, g, b]| [r, g, b, 255])
        .collect()
}

/// The mean colour of each part of a small picture, line by line.
fn parts(small: &Small) -> Vec<[f64; 3]> {
    let (across, high) = (WIDE / PART, small.len() / WIDE / PART);
    let mut found = vec![[0.0; 3]; across * high];
    for (at, dot) in small.iter().enumerate().take(high * PART * WIDE) {
        let own = &mut found[at / WIDE / PART * across + (at % WIDE / PART).min(across - 1)];
        (0..3).for_each(|channel| own[channel] += f64::from(dot[channel]));
    }
    found.iter().map(|own| own.map(|sum| sum / (PART * PART) as f64)).collect()
}

/// How much each part differs, at the most of its colours.
fn differ(one: &[[f64; 3]], other: &[[f64; 3]]) -> Vec<f64> {
    let most =
        |(a, b): (&[f64; 3], &[f64; 3])| (0..3).map(|at| (a[at] - b[at]).abs()).fold(0.0, f64::max);
    one.iter().zip(other).map(most).collect()
}

/// Where in the picture that part is: from the left and from the top, 0 to 1.
fn place(number: usize, many: usize) -> [f64; 2] {
    let across = WIDE / PART;
    let high = (many / across).max(1);
    let (line, column) = (number / across, number % across);
    [(column as f64 + 0.5) / across as f64, 1.0 - (line as f64 + 0.5) / high as f64]
}

/// How much each of many numbers changed, for three pictures that follow each other: a change that
/// is much more than those before and after it came all at once.
#[derive(Default)]
struct Changes(VecDeque<Vec<f64>>);

impl Changes {
    /// The change of the picture before this one: which leapt, by how much. None before it knows.
    fn takes(&mut self, own: Vec<f64>, least: f64) -> Vec<(usize, f64)> {
        self.0.push_back(own);
        if self.0.len() > 3 {
            self.0.pop_front();
        }
        let [before, now, after] = match self.0.make_contiguous() {
            [before, now, after] if before.len() == now.len() && now.len() == after.len() => {
                [&*before, &*now, &*after]
            }
            _ => return Vec::new(),
        };
        let leaps = |&number: &usize| {
            now[number] >= least && now[number] > LEAPS * before[number].max(after[number])
        };
        (0..now.len()).filter(leaps).map(|number| (number, now[number])).collect()
    }
}

/// What was seen to leap: how much, when, and what.
#[derive(Default)]
struct Leaps {
    changes: [Changes; 4],
    pieces: Vec<Way>,
    people: Vec<Way>,
    eye: Option<(Way, Way)>,
    parts: Vec<[f64; 3]>,
    found: [Vec<(f64, f64, String)>; 4],
    fastest: (f64, f64),
    /// The most degrees that the picture is shaken, and when.
    shakes: (f64, f64),
}

fn moved(before: &[Way], now: &[Way], size: f64) -> Vec<f64> {
    if before.len() != now.len() {
        return Vec::new();
    }
    before.iter().zip(now).map(|(a, b)| length(minus(*a, *b)) / size).collect()
}

impl Leaps {
    /// What the picture at that second of the show shows: *small*, None when it was drawn anew.
    fn sees(&mut self, scene: &mut Scene, seconds: f64, small: &Small) {
        let size = scene.block.diagonal();
        let earlier = seconds - 1.0 / PACE; // it is told one picture later
        let pieces: Vec<Way> = scene.poses().iter().map(|own| own.way).collect();
        let people: Vec<Way> = scene.people().iter().map(|own| own.middle()).collect();
        let changes = [
            moved(&self.pieces, &pieces, size),
            moved(&self.people, &people, size),
            self.turns(scene, seconds),
            {
                let now = parts(small);
                let own = differ(&self.parts, &now);
                self.parts = now;
                own
            },
        ];
        (self.pieces, self.people) = (pieces, people);
        for (kind, own) in changes.into_iter().enumerate() {
            let many = own.len();
            let leaps = self.changes[kind].takes(own, LEAST[kind]);
            if kind == 3 {
                // Many parts at once are one thing.
                if leaps.len() < FEW {
                    continue;
                }
                let Some(most) = leaps.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else { continue };
                let [x, y] = place(most.0, many);
                let told = format!("{} parts, most at {x:.2} {y:.2}", leaps.len());
                self.found[kind].push((most.1 * leaps.len() as f64, earlier, told));
                continue;
            }
            for (number, by) in leaps {
                self.found[kind].push((by, earlier, format!("{number} by {by:.3}")));
            }
        }
    }

    /// How many degrees the camera turns. What shakes the picture is told apart from that.
    fn turns(&mut self, scene: &mut Scene, seconds: f64) -> Vec<f64> {
        let shaken = std::mem::take(&mut scene.camera.turned);
        let ((_, view), stands) = (scene.camera.matrices(), scene.camera.stands());
        scene.camera.turned = shaken;
        let shaken = shaken[0].hypot(shaken[1]).to_degrees();
        if shaken > self.shakes.0 {
            self.shakes = (shaken, seconds);
        }
        let way = [-view[2], -view[6], -view[10]];
        let Some((at, _)) = stands else { return Vec::new() };
        let Some((_, before)) = self.eye.replace((at, way)) else { return Vec::new() };
        let same: f64 = (0..3).map(|axis| before[axis] * way[axis]).sum();
        let turned = same.clamp(-1.0, 1.0).acos().to_degrees();
        if turned * PACE > self.fastest.0 {
            self.fastest = (turned * PACE, seconds);
        }
        vec![turned]
    }

    /// The picture is drawn anew: nothing is told of what differs then.
    fn anew(&mut self, small: &Small) {
        self.parts = parts(small);
        self.changes[3] = Changes::default();
    }

    fn told(mut self) -> String {
        let mut said = format!("turns {:.0} deg/s at {:.2} s", self.fastest.0, self.fastest.1);
        if self.shakes.0 > 0.0 {
            let _ = write!(said, ", shaken by {:.2} deg at {:.2} s", self.shakes.0, self.shakes.1);
        }
        for (kind, name) in ["piece", "person", "camera", "picture"].into_iter().enumerate() {
            let own = &mut self.found[kind];
            if own.is_empty() {
                continue;
            }
            own.sort_by(|a, b| b.0.total_cmp(&a.0));
            let _ = write!(said, " | {name} leaps {} times:", own.len());
            for (_, at, what) in own.iter().take(TOLD) {
                let _ = write!(said, " {at:.2} s {what};");
            }
        }
        said
    }
}

struct Strips<'a> {
    look: &'a Look<'a>,
    folder: &'a Path,
    /// How the object is seen when it opens, and the two sides that stand still.
    home: Eye,
    sides: [Eye; 2],
    pixels: Vec<[u8; 4]>,
    now: f64,
    /// The rows of the page that is not full yet, and how many pages there are.
    page: Vec<Small>,
    pages: usize,
}

impl Strips<'_> {
    /// What is in the picture now.
    fn taken(&mut self) -> Small {
        (self.look.read)(&mut self.pixels);
        smaller(&self.pixels, self.look.wide)
    }

    /// The same moment from there, and the camera is back where it was.
    fn from(&mut self, scene: &mut Scene, eye: &Eye) -> Result<Small, String> {
        let before = (scene.camera.eye(), scene.camera.turned);
        scene.camera.follows(eye);
        scene.camera.turned = [0.0; 2];
        scene.draw_settled()?;
        let own = self.taken();
        scene.camera.follows(&before.0);
        scene.camera.turned = before.1;
        Ok(own)
    }

    /// Put *all* pictures of an entry onto the page.
    fn pages(&mut self, all: &[Small]) -> Result<(), String> {
        self.page.extend(all.iter().map(|own| smaller_by(own, WIDE, 2)));
        let dots = self.page.first().map_or(0, Vec::len);
        while !self.page.len().is_multiple_of(ACROSS) {
            self.page.push(vec![[0, 0, 0, 255]; dots]);
        }
        if self.page.len() >= ROWS * ACROSS {
            self.turns_page()?;
        }
        Ok(())
    }

    /// This page is done.
    fn turns_page(&mut self) -> Result<(), String> {
        if self.page.is_empty() {
            return Ok(());
        }
        self.pages += 1;
        let file = self.folder.join(format!("page_{}.png", self.pages));
        sheet::write_in(&file, &std::mem::take(&mut self.page), WIDE / 2, ACROSS)
    }

    /// Play that entry; what there is to say.
    fn plays(&mut self, scene: &mut Scene, kind: Kind, name: &str) -> Result<String, String> {
        let home = self.home;
        scene.step(self.now)?;
        let lived = scene.lived();
        let before = self.from(scene, &home)?;
        let begins = self.now;
        let starts = match kind {
            Kind::Camera(number) => scene.films(number, begins),
            _ => scene.plays(name, begins),
        };
        if !starts {
            return Ok("does not begin".into());
        }
        let deep = scene.collides().map_or(String::new(), |own| {
            let [ever, last, under] = [own.ever, own.last, own.under].map(|share| share * 100.0);
            format!("deep {ever:.2} last {last:.2} under {under:.2} | ")
        });
        scene.waits_for_plan();
        scene.debris.comes(true);
        let moments = scene.show.as_ref().map(|own| own.looked_at()).unwrap_or_default();
        let (mut film, mut sides, mut kept) = (Vec::new(), Vec::new(), Vec::new());
        let (mut leaps, mut hangs) = (Leaps::default(), None);
        let (mut began, mut long, mut over) = (begins, f64::INFINITY, 0.0);
        for number in 0.. {
            if number == LONGEST {
                return Ok("does not end".into());
            }
            self.now = begins + number as f64 / PACE;
            scene.step(self.now)?;
            if let Some(show) = &scene.show {
                (began, long) = (self.now - show.gone(self.now), show.seconds());
            }
            let gone = self.now - began;
            scene.draw()?;
            let small = self.taken();
            leaps.sees(scene, gone, &small);
            if moments.is_empty() && number % EVERY == 0 {
                kept.push(small.clone());
            }
            while moments.get(film.len()).is_some_and(|at| gone >= *at) {
                if kind == Kind::TakeApart && film.len() == STILL {
                    hangs = scene.hangs().map(|own| own.0);
                }
                film.push(small.clone());
                let side = self.sides[sides.len() % 2];
                sides.push(self.from(scene, &side)?);
                scene.draw_settled()?;
                let again = self.taken();
                leaps.anew(&again);
            }
            let plays = scene.is_playing() || scene.is_filmed();
            if !plays && film.len() == moments.len() {
                over = gone;
                break;
            }
        }
        for _picture in 0..RESTS {
            self.now += 1.0 / PACE;
            scene.step(self.now)?;
        }
        let strays = {
            let own = scene.camera.eye();
            (own.yaw - home.yaw).abs()
                + (own.pitch - home.pitch).abs()
                + (own.zoom - home.zoom).abs()
        };
        scene.camera.follows(&home);
        scene.lives_at(lived, self.now)?;
        let after = self.from(scene, &home)?;
        let file = format!("{}_{name}", kind.group()).to_lowercase();
        let file = file.replace(|own: char| !own.is_alphanumeric(), "_");
        if moments.is_empty() {
            let every = (kept.len() as f64 - 1.0) / 7.0;
            let at = |own: usize| (own as f64 * every).round() as usize;
            film = (0..8).filter_map(|own| kept.get(at(own)).cloned()).collect();
        }
        film.append(&mut sides);
        sheet::write(&self.folder.join(format!("{file}.png")), &film, WIDE)?;
        self.pages(&film)?;
        let differs = differ(&parts(&before), &parts(&after));
        let many = differs.iter().filter(|own| **own > DIFFERS).count();
        let most = (0..differs.len()).max_by(|a, b| differs[*a].total_cmp(&differs[*b]));
        let most = most.map(|own| (differs[own], place(own, differs.len())));
        let mut said = match long.is_finite() {
            true => format!("{long:.1} s, over at {over:.1} | {deep}"),
            false => format!("over at {over:.1} s | {deep}"),
        };
        if let Some(own) = hangs {
            let _ = write!(said, "hangs {}", own.len());
            for own in own.iter().take(TOLD) {
                let _ = write!(said, " {} ({} cells)", own.name, own.cells);
            }
            said += " | ";
        }
        said += &leaps.told();
        if strays > 1e-6 {
            let _ = write!(said, " | the camera does not come home: {strays:.4}");
        }
        if let Some((by, [x, y])) = most.filter(|_| many > 0) {
            let _ =
                write!(said, " | after it {many} parts differ, most by {by:.0} at {x:.2} {y:.2}");
            let file = self.folder.join(format!("{file}_after.png"));
            sheet::write(&file, &[before, after], WIDE)?;
        }
        let at = moments.iter().map(|own| format!("{own:.1}")).collect::<Vec<_>>().join(" ");
        if !at.is_empty() {
            let _ = write!(said, " | pictures at {at}");
        }
        Ok(said)
    }
}

/// Play all entries that *wanted* names.
pub fn makes(
    scene: &mut Scene,
    look: &Look,
    folder: &Path,
    wanted: &str,
) -> Result<String, String> {
    let failed = |error| format!("{}: {error}", folder.display());
    std::fs::create_dir_all(folder).map_err(failed)?;
    let all = entries(scene.which(), wanted);
    if all.is_empty() {
        return Err(format!("--strip {wanted}: no such group or show"));
    }
    if !look.wide.is_multiple_of(WIDE) {
        return Err(format!("--strip needs --dots whose width is {WIDE} or a multiple of it"));
    }
    let home = scene.camera.eye();
    let side = |around: f64, up: f64| {
        let (yaw, pitch, zoom) = (home.yaw + around, home.pitch + up, home.zoom * AWAY);
        Eye { yaw, pitch, zoom, ..home }
    };
    let sides = [side(0.0, 0.0), side(PI, HIGHER)];
    let mut own = Strips {
        look,
        folder,
        home,
        sides,
        pixels: Vec::new(),
        now: 0.0,
        page: Vec::new(),
        pages: 0,
    };
    let mut said = String::new();
    for (kind, name) in all {
        let told = own.plays(scene, kind, name)?;
        let line = format!("{} | {name} | {told}\n", kind.group());
        say(line.trim_end());
        said += &line;
        std::fs::write(folder.join("strips.txt"), &said).map_err(failed)?;
    }
    own.turns_page()?;
    Ok(format!("{} entries", said.lines().count()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_has_the_same_entries_for_each_game() {
        for which in [Which::Anno1800, Which::Anno117] {
            let all = entries(Some(which), "all");
            let many = |group| all.iter().filter(|own| own.0.group() == group).count();
            let groups = ["Blueprints", "Holograms", "Assemble", "Take apart", "Camera"].map(many);
            assert_eq!((all.len(), groups), (51, [2, 8, 15, 17, 9]), "{which:?}");
            assert_eq!(entries(Some(which), "Blown up").len(), 1);
        }
    }

    #[test]
    fn a_small_picture_is_the_mean_of_the_large_one() {
        let wide = 2 * WIDE;
        let one = |at: usize| if at % wide / 2 == 3 { [200, 100, 50, 255] } else { [0; 4] };
        let pixels: Vec<_> = (0..wide * 20).map(one).collect();
        let small = smaller(&pixels, wide);
        assert_eq!(small.len(), WIDE * 10);
        assert_eq!((small[3][..3].to_vec(), small[4][0]), (vec![200, 100, 50], 0));
        assert_eq!(parts(&small)[0], [20.0, 10.0, 5.0]);
        assert_eq!(place(0, 2 * WIDE / PART), [0.5 / 48.0, 0.75]);
    }

    #[test]
    fn what_comes_all_at_once_leaps() {
        let mut own = Changes::default();
        let all = [[1.0, 0.0], [1.1, 0.1], [1.2, 5.0], [1.1, 0.2], [1.0, 0.1]];
        let found: Vec<_> = all.iter().flat_map(|now| own.takes(now.to_vec(), 0.5)).collect();
        assert_eq!(found, [(1, 5.0)]);
    }
}
