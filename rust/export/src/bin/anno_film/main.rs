//! Joins numbered pictures into one H.264 video: `anno_film <folder> <video.mp4> <megabits> <height>`.
//!
//! In the folder lie folders whose names begin with a digit, one for each scene, or the pictures themselves (PNG, or TGA
//! without compression). They come in the order of their names, 60 a second. The video is 16:9; a picture of another shape
//! gets black bars. It has no sound. Windows writes it (Media Foundation), so nothing else has to be installed.
//! The twin of tools/dev/film/encode.py, which did it inside Blender.
mod frames;
mod media;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use frames::Frame;
use media::Video;

/// Pictures a second, as the program records them.
const PACE: u32 = 60;
const HOW: &str = "anno_film <folder with pictures> <video.mp4> <megabits a second> <height>";

/// A scene: what it is called, and its pictures in their order.
type Scene = (String, Vec<PathBuf>);

/// What lies in *folder*, by name.
fn inside(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let failed = |why| format!("{}: {why}", folder.display());
    let all = std::fs::read_dir(folder).map_err(failed)?;
    let mut all: Vec<_> =
        all.map(|own| own.map(|own| own.path())).collect::<Result<_, _>>().map_err(failed)?;
    all.sort();
    Ok(all)
}

fn name(own: &Path) -> String {
    own.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// The pictures of *folder*, and how many other files lie there.
fn pictures(folder: &Path) -> Result<(Vec<PathBuf>, usize), String> {
    let is_picture = |own: &PathBuf| {
        own.extension()
            .is_some_and(|own| ["png", "tga"].iter().any(|one| own.eq_ignore_ascii_case(one)))
    };
    let files = inside(folder)?.into_iter().filter(|own| own.is_file());
    let (found, others): (Vec<_>, Vec<_>) = files.partition(is_picture);
    Ok((found, others.len()))
}

fn scenes(folder: &Path) -> Result<Vec<Scene>, String> {
    let is_scene =
        |own: &PathBuf| own.is_dir() && name(own).starts_with(|own: char| own.is_ascii_digit());
    let mut folders: Vec<_> = inside(folder)?.into_iter().filter(is_scene).collect();
    if folders.is_empty() {
        folders.push(folder.into());
    }
    let mut all = Vec::new();
    for own in folders {
        let (found, others) = pictures(&own)?;
        if others > 0 {
            println!("LEFT OUT {}: {others} files that are no PNG and no TGA", name(&own));
        }
        if !found.is_empty() {
            all.push((name(&own), found));
        }
    }
    if all.is_empty() { Err(format!("{}: no pictures", folder.display())) } else { Ok(all) }
}

fn joins(words: &[String]) -> Result<(), String> {
    let [folder, to, megabits, high] = words else { return Err(HOW.into()) };
    let megabits: f64 = megabits.parse().map_err(|_| HOW)?;
    let high: usize = high.parse().map_err(|_| HOW)?;
    // H.264 keeps one colour for four pixels: both sides are even.
    let size = [high * 16 / 9, high].map(|own| own & !1);
    if size[1] == 0 || !megabits.is_finite() || megabits <= 0.0 {
        return Err(HOW.into());
    }
    let all = scenes(Path::new(folder))?;
    // It is written beside its place and moved there when it is whole.
    let half = format!("{to}.half.mp4");
    let mut video = Video::new(Path::new(&half), size, PACE, (megabits * 1e6) as u32)?;
    let mut count = 0;
    let mut writes = || {
        for (name, files) in &all {
            let at = count as f64 / f64::from(PACE);
            println!("SCENE {name}: {} pictures from {at:.2} s on", files.len());
            for file in files {
                video.adds(&Frame::read(file)?.fitted(size).nv12())?;
                count += 1;
            }
        }
        video.ends()
    };
    let done = writes();
    drop(video);
    let done = done.and_then(|()| std::fs::rename(&half, to).map_err(|why| format!("{to}: {why}")));
    if done.is_err() {
        let _ = std::fs::remove_file(&half); // it is not whole; if it stays, its name says so
    }
    done?;
    let bytes = std::fs::metadata(to).map_err(|why| format!("{to}: {why}"))?.len();
    println!("WROTE {to}: {count} pictures, {} by {}, {bytes} bytes", size[0], size[1]);
    Ok(())
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    match joins(&words) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}
