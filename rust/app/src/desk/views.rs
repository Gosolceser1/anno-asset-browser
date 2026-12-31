//! The tiles of the start page show their objects as they stood in the 3D view last time
//! (app/kept_icons.py, `VIEWS`). Each picture is a file, in the same place and under the same name
//! as those of the Python program, so both show what the other one has kept.
use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

use anno_files::game::Which;
use anno_files::inspect::sha1;
use anno_files::{png, png_read};

use super::caches;
use super::icons::Icon;
use super::scenes::short;

const KEPT: usize = 60; // files; the oldest go first
const SIZE: [usize; 2] = [480, 300];

/// Where that of the object *path* is kept.
pub fn file(which: Which, path: &str) -> Option<PathBuf> {
    let name = sha1(format!("{}|{}", short(which), path.to_lowercase()).as_bytes());
    Some(caches::folder()?.join("views").join(name + ".png"))
}

/// The middle of a picture, as much of it as has the shape of *to*, and shrunk to that. Its rows
/// stay in their order.
fn fits(own: &[[u8; 4]], [wide, high]: [usize; 2], to: [usize; 2]) -> Option<Vec<[u8; 3]>> {
    if wide == 0 || high == 0 || to.contains(&0) || own.len() < wide * high {
        return None;
    }
    let across = wide.min(high * to[0] / to[1]).max(1);
    let down = high.min(wide * to[1] / to[0]).max(1);
    let (left, top) = ((wide - across) / 2, (high - down) / 2);
    let span = |at: usize, whole: usize, into: usize| {
        let first = at * whole / into;
        first..((at + 1) * whole / into).max(first + 1)
    };
    let mut made = Vec::with_capacity(to[0] * to[1]);
    for y in 0..to[1] {
        for x in 0..to[0] {
            let (mut sum, mut many) = ([0_u32; 3], 0);
            for row in span(y, down, to[1]) {
                for pixel in &own[(top + row) * wide + left..][span(x, across, to[0])] {
                    sum = [0, 1, 2].map(|at| sum[at] + u32::from(pixel[at]));
                    many += 1;
                }
            }
            made.push(sum.map(|own| ((own + many / 2) / many) as u8));
        }
    }
    Some(made)
}

/// Keep this picture, its lowest row first, in the file *to*; an older one goes.
pub fn keep(own: &[[u8; 4]], size: [usize; 2], to: &Path) -> Option<()> {
    let small = fits(own, size, SIZE)?;
    let rows = small.as_chunks::<{ SIZE[0] }>().0;
    let upright: Vec<u8> = rows.iter().rev().flatten().flatten().copied().collect();
    let folder = to.parent()?;
    fs::create_dir_all(folder).ok()?;
    // Whole or not at all, also when the program ends right now.
    let fresh = to.with_extension(format!("{}.new", std::process::id()));
    fs::write(&fresh, png::packed(&upright, SIZE[0], 3)?).ok()?;
    fs::rename(&fresh, to).ok()?;
    let is_view = |own: &PathBuf| own.extension().is_some_and(|own| own == "png");
    let all = fs::read_dir(folder).ok()?.flatten().map(|own| own.path()).filter(is_view);
    let mut all: Vec<_> = all.map(|own| (changed(&own), own)).collect();
    all.sort_by_key(|own| std::cmp::Reverse(own.0));
    all.iter().skip(KEPT).for_each(|own| _ = fs::remove_file(&own.1));
    Some(())
}

fn changed(file: &Path) -> Option<SystemTime> {
    fs::metadata(file).ok()?.modified().ok()
}

fn read(file: &Path, size: [usize; 2]) -> Option<Icon> {
    let own = png_read::read(&fs::read(file).ok()?)?;
    let pixels = own.pixels.chunks_exact(own.channels);
    let pixels: Vec<[u8; 4]> = pixels.map(|own| [own[0], own[1], own[2], 255]).collect();
    let small = fits(&pixels, own.size, size)?;
    let for_windows: Vec<u8> = small.iter().flat_map(|own| [own[2], own[1], own[0], 255]).collect();
    Icon::whole(&for_windows, size.map(|own| own as i32))
}

/// When its file was written, and the picture in it, if it is one.
type Seen = (Option<SystemTime>, Option<Rc<Icon>>);

/// Those that were shown since the start.
#[derive(Default)]
pub struct Views(RefCell<HashMap<(PathBuf, [i32; 2]), Seen>>);

impl Views {
    /// The object *path* as it stood last time, in that size; None: it was not seen yet.
    pub fn last(&self, which: Which, path: &str, size: [i32; 2]) -> Option<Rc<Icon>> {
        let file = file(which, path)?;
        let now = changed(&file);
        let mut all = self.0.borrow_mut();
        let own = all.entry((file.clone(), size)).or_default();
        if own.0 != now {
            let made = read(&file, size.map(|own| own.max(0) as usize));
            *own = (now, made.map(Rc::new));
        }
        own.1.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_is_shrunk() {
        // Six wide and two high, to one square: the two columns in the middle count.
        let own: Vec<[u8; 4]> = (0..12)
            .map(|at| if (2..4).contains(&(at % 6)) { [10, 20, 30, 0] } else { [200; 4] })
            .collect();
        assert_eq!(fits(&own, [6, 2], [1, 1]), Some(vec![[10, 20, 30]]));
        assert_eq!(fits(&own, [6, 3], [1, 1]), None);
    }

    #[test]
    fn a_kept_one_stands_upright() {
        let folder = std::env::temp_dir().join(format!("anno-views-{}", std::process::id()));
        let file = folder.join("views").join("a.png");
        let (light, dark) = ([[250, 0, 0, 255]; 960], [[0, 0, 90, 255]; 960]);
        // The lowest row comes first.
        let own: Vec<[u8; 4]> =
            (0..600).flat_map(|row| if row < 300 { dark } else { light }).collect();
        assert_eq!(keep(&own, [960, 600], &file), Some(()));
        let own = png_read::read(&fs::read(&file).unwrap()).unwrap();
        assert_eq!((own.size, own.channels), (SIZE, 3));
        assert_eq!((&own.pixels[..3], own.pixels.last()), (&[250, 0, 0][..], Some(&90)));
        fs::remove_dir_all(folder).unwrap();
    }
}
