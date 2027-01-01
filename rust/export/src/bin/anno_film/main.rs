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
const HOW: &str = "anno_film <folder with pictures> <video.mp4> <megabits a second> <height>
anno_film --help | -h | --version";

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
    } else {
        let (root, _) = pictures(folder)?;
        if !root.is_empty() {
            println!(
                "LEFT OUT {}: {} top-level pictures because numbered scene folders take priority",
                folder.display(),
                root.len()
            );
        }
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

fn settings(megabits: &str, high: &str) -> Result<([usize; 2], u32), String> {
    let megabits: f64 = megabits.parse().map_err(|_| HOW)?;
    // At the upper endpoint, scaling the parsed decimal first rounds just above MAX.
    if !(1e-6..=f64::from(u32::MAX) / 1e6).contains(&megabits) {
        return Err(format!("bitrate must be between 1 and {} bits per second", u32::MAX));
    }
    let high: usize = high.parse().map_err(|_| HOW)?;
    // H.264 keeps one colour for four pixels: both sides are even.
    let wide = high.checked_mul(16).ok_or("height too large")? / 9;
    let size = [wide, high].map(|own| own & !1);
    if size[1] == 0 {
        return Err("height must be at least two pixels".into());
    }
    // Media Foundation takes the NV12 buffer length as a u32.
    size[0]
        .checked_mul(size[1])
        .and_then(|n| n.checked_mul(3))
        .and_then(|n| u32::try_from(n / 2).ok())
        .ok_or("picture too large")?;
    Ok((size, (megabits * 1e6).trunc() as u32))
}

fn joins(words: &[String]) -> Result<(), String> {
    if matches!(words, [word] if word == "--version") {
        println!("anno_film {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if matches!(words, [word] if matches!(word.as_str(), "--help" | "-h")) {
        println!(
            "{HOW}\nPNG or uncompressed TGA, sorted by name, 60 fps, silent H.264.\n\
             Numbered scene folders take priority over top-level pictures."
        );
        return Ok(());
    }
    if words.iter().any(|word| matches!(word.as_str(), "--help" | "-h" | "--version")) {
        return Err(HOW.into());
    }
    let [folder, to, megabits, high] = words else { return Err(HOW.into()) };
    let (size, rate) = settings(megabits, high)?;
    let all = scenes(Path::new(folder))?;
    // It is written beside its place and moved there when it is whole.
    let half = format!("{to}.half.mp4");
    let mut video = Video::new(Path::new(&half), size, PACE, rate)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_dimensions_and_bitrate_fit_encoder_types() {
        assert_eq!(settings("12.5", "1080").unwrap(), ([1920, 1080], 12_500_000));
        assert_eq!(settings("0.000001", "3").unwrap(), ([4, 2], 1));
        assert_eq!(settings("4294.967295", "2").unwrap().1, u32::MAX);
        for bad in ["NaN", "inf", "-1", "0", "0.0000009", "4294.967296", "1e308"] {
            assert!(settings(bad, "1080").is_err(), "{bad}");
        }
        for height in [0, 1, 100_000, usize::MAX / 16, usize::MAX] {
            assert!(settings("1", &height.to_string()).is_err());
        }
    }

    #[test]
    fn information_returns_without_opening_a_video() {
        for flag in ["--help", "-h", "--version"] {
            assert!(joins(&[flag.into()]).is_ok());
            assert_eq!(joins(&[flag.into(), "extra".into()]), Err(HOW.into()));
            let mut args = ["missing", "out.mp4", "10", "720"].map(String::from);
            for index in 0..args.len() {
                let saved = std::mem::replace(&mut args[index], flag.into());
                assert_eq!(joins(&args), Err(HOW.into()));
                args[index] = saved;
            }
        }
    }
}
