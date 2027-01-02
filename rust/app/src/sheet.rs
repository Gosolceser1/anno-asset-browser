//! Pictures of a show so many seconds apart: `--sheet <seconds>` with `--record`.
//! Small ones stand beside each other on one sheet; each large
//! one, with `--dots 3840`, is a file of its own that has its second in its name.
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};

use anno_files::png;

const COLUMNS: usize = 4;
const CHANNELS: usize = 3;
const LARGE: usize = 1600; // dots wide: from there on nobody would see them all on one sheet
const PACKS: usize = 3; // so many large ones are packed at once: each needs 100 MB

#[derive(Default)]
pub struct Sheet {
    /// Seconds between two of them; 0: no sheet.
    every: f64,
    /// How wide each picture is.
    wide: usize,
    /// From the lowest line up, as the card gives them.
    taken: Vec<Vec<[u8; 4]>>,
    /// The file for the sheet, and how many pictures were due.
    file: PathBuf,
    due: usize,
    /// The large ones that are packed beside the film: it takes longer than drawing them.
    packs: Vec<JoinHandle<Result<(), String>>>,
}

fn done(pack: JoinHandle<Result<(), String>>) -> Result<(), String> {
    pack.join().unwrap_or_else(|_| Err("a picture of the film could not be packed".into()))
}

impl Sheet {
    /// The one for that *file* of pictures so *wide*, the first of them at the second *from*.
    pub fn wanted(file: PathBuf, wide: usize, from: f64) -> Self {
        let every = crate::told("--sheet").next().and_then(|own| own.parse().ok());
        let every: f64 = every.filter(|own| *own > 0.0).unwrap_or(0.0);
        let due = if every > 0.0 { (from / every).ceil() as usize } else { 0 };
        Self { every, wide, file, due, ..Self::default() }
    }

    /// Whether one is due at that second, or within so many seconds *after* it.
    pub fn is_near(&self, seconds: f64, after: f64) -> bool {
        self.every > 0.0 && seconds + after >= self.due as f64 * self.every
    }

    fn frame_path(&self, seconds: f64) -> PathBuf {
        let name = self.file.file_stem().unwrap_or_default().to_string_lossy();
        // The recorder supplies at most one frame per 1/60 s, even for smaller intervals.
        // A tenth of a second can give several concurrent PNG writers the same path.
        let frame = if self.every < 0.1 {
            format!("{name}_{seconds:07.3}.png")
        } else {
            format!("{name}_{seconds:05.1}.png")
        };
        self.file.with_file_name(frame)
    }

    /// The picture at that second, if one is due.
    pub fn takes(&mut self, seconds: f64, picture: &[[u8; 4]]) -> Result<(), String> {
        if !self.is_near(seconds, 0.0) {
            return Ok(());
        }
        self.due += 1;
        if self.wide < LARGE {
            self.taken.push(picture.to_vec());
            return Ok(());
        }
        let file = self.frame_path(seconds);
        let (own, wide) = (picture.to_vec(), self.wide);
        self.packs.push(thread::spawn(move || write(&file, &[own], wide)));
        if self.packs.len() > PACKS { done(self.packs.remove(0)) } else { Ok(()) }
    }

    /// Write the sheet, if there is something on it.
    pub fn saves(self) -> Result<(), String> {
        self.packs.into_iter().try_for_each(done)?;
        if self.taken.is_empty() {
            return Ok(());
        }
        write(&self.file, &self.taken, self.wide)
    }
}

/// Those pictures, each so *wide*, beside each other in one *file*.
pub fn write(file: &Path, taken: &[impl AsRef<[[u8; 4]]>], wide: usize) -> Result<(), String> {
    write_in(file, taken, wide, COLUMNS)
}

/// The same with that many *columns*.
pub fn write_in(
    file: &Path,
    taken: &[impl AsRef<[[u8; 4]]>],
    wide: usize,
    columns: usize,
) -> Result<(), String> {
    let (pixels, wide) = beside(taken, wide, columns);
    let bytes = png::packed(&pixels, wide, CHANNELS).ok_or("the sheet cannot be packed")?;
    std::fs::write(file, bytes).map_err(|why| format!("{}: {why}", file.display()))
}

/// Pictures of that width, *each* of them, in so many *columns*, line by line from the top, and how wide all is.
fn beside(taken: &[impl AsRef<[[u8; 4]]>], each: usize, columns: usize) -> (Vec<u8>, usize) {
    let high = taken.first().map_or(0, |own| own.as_ref().len() / each);
    let wide = each * columns.min(taken.len());
    let mut found = vec![0; wide * high * taken.len().div_ceil(columns) * CHANNELS];
    for (number, own) in taken.iter().map(AsRef::as_ref).enumerate() {
        let (left, top) = (number % columns * each, number / columns * high);
        for (line, pixels) in own.chunks_exact(each).rev().enumerate() {
            let begins = ((top + line) * wide + left) * CHANNELS;
            let into = found[begins..begins + each * CHANNELS].as_chunks_mut::<CHANNELS>().0;
            into.iter_mut()
                .zip(pixels)
                .for_each(|(into, own)| into.copy_from_slice(&own[..CHANNELS]));
        }
    }
    (found, wide)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_frames_have_distinct_chronological_paths() {
        let sheet =
            Sheet { every: 1.0 / 60.0, file: "shots/sheet_show.png".into(), ..Sheet::default() };
        let frames: Vec<_> = (0..=60).map(|n| sheet.frame_path(f64::from(n) / 60.0)).collect();
        assert!(frames.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(frames[0], Path::new("shots/sheet_show_000.000.png"));
        assert_eq!(frames[1], Path::new("shots/sheet_show_000.017.png"));
        assert_eq!(frames[59], Path::new("shots/sheet_show_000.983.png"));
        assert_eq!(frames[60], Path::new("shots/sheet_show_001.000.png"));
        assert!(sheet.frame_path(99.983) < sheet.frame_path(100.0));
    }

    #[test]
    fn ordinary_frames_keep_their_tenths() {
        for every in [0.1, 0.5, 2.0] {
            let sheet = Sheet { every, file: "sheet_test.png".into(), ..Sheet::default() };
            assert_eq!(sheet.frame_path(0.0), Path::new("sheet_test_000.0.png"));
            assert_eq!(sheet.frame_path(12.66), Path::new("sheet_test_012.7.png"));
        }
    }

    #[test]
    fn they_stand_beside_each_other_from_the_top() {
        let one = |own: u8| (0..4).map(|at| [own + at, 0, 0, 255]).collect::<Vec<_>>();
        let all: Vec<_> = (1..=5).map(|own| one(10 * own)).collect();
        let (found, wide) = beside(&all, 2, COLUMNS);
        assert_eq!((wide, found.len()), (8, 8 * 4 * 3));
        let red = |x: usize, y: usize| found[(y * wide + x) * 3];
        // The upper line of a picture is its last one.
        assert_eq!([red(0, 0), red(1, 0), red(0, 1), red(2, 0)], [12, 13, 10, 22]);
        assert_eq!([red(0, 2), red(1, 3), red(2, 2)], [52, 51, 0]);
        // One line of four is as good as two of two.
        assert_eq!(beside(&all, 4, COLUMNS).1, 16);
        assert_eq!(beside(&all, 4, COLUMNS).0[..12], [10, 0, 0, 11, 0, 0, 12, 0, 0, 13, 0, 0]);
    }

    #[test]
    fn one_is_taken_when_it_is_due() {
        let mut own = Sheet { every: 0.5, ..Sheet::default() };
        [0.0, 0.2, 0.5, 0.6, 1.1].into_iter().for_each(|at| own.takes(at, &[[0; 4]]).unwrap());
        assert_eq!(own.taken.len(), 3);
        let mut own = Sheet::default();
        own.takes(1.0, &[[0; 4]]).unwrap();
        assert!(own.taken.is_empty());
    }
}
