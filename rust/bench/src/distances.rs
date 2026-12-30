//! One object from many distances, with and without a switch of the program.
use std::path::Path;
use std::process::Command;

use crate::Asked;
use crate::compare::difference;
use crate::picture::Picture;

const AT: [u32; 8] = [1, 100, 200, 300, 450, 600, 1200, 2500]; // metres
const DOTS: [u32; 1] = [3840]; // how wide and high the picture is
const NO_TURN: i32 = 75; // of quietly

pub fn run(asked: &Asked) -> Result<bool, String> {
    let [exe, game, cfg, folder] = &asked.words[..] else {
        return Err(
            "distances needs an exe, a game's folder, a .cfg and a folder for the pictures".into(),
        );
    };
    let switch: Vec<&str> =
        asked.switch("--switch").ok_or("distances needs a --switch")?.split(' ').collect();
    let more: Vec<&str> = asked.switch("--more").map_or(Vec::new(), |own| own.split(' ').collect());
    let own = std::env::current_exe().map_err(|why| why.to_string())?;
    let quietly = own.with_file_name("quietly.exe");
    if !quietly.exists() {
        return Err(format!(
            "{} is not there: start the anno_bench of tools/dev",
            quietly.display()
        ));
    }
    std::fs::create_dir_all(folder).map_err(|why| format!("{folder}: {why}"))?;
    let name = Path::new(cfg).file_stem().unwrap_or_default().to_string_lossy();
    let mut is_same = true;
    for dots in asked.numbers("--dots", &DOTS)? {
        for at in asked.numbers("--at", &AT)? {
            let draw = |kind: &str, switch: &[&str]| {
                let file = format!("{folder}/{name}_{dots}_{at}_{kind}.tga");
                // What an earlier run left must not be taken for this one's.
                if let Err(why) = std::fs::remove_file(&file)
                    && why.kind() != std::io::ErrorKind::NotFound
                {
                    return Err(format!("{file}: {why}"));
                }
                let mut command = Command::new(&quietly);
                command.args(["picture", exe, "--check", &file, "--short", "--model", game, cfg]);
                command
                    .args(["--as-from", &at.to_string(), "--dots", &dots.to_string()])
                    .args(&more)
                    .args(switch);
                let told = command.output().map_err(|why| why.to_string())?;
                if !told.status.success() {
                    let text = [told.stdout, told.stderr].concat();
                    let text = String::from_utf8_lossy(&text);
                    let last: Vec<&str> = text.lines().rev().take(3).collect();
                    let why = if told.status.code() == Some(NO_TURN) {
                        "no turn"
                    } else {
                        "the program failed"
                    };
                    return Err(format!("{file}: {why}: {}", last.join(" | ")));
                }
                Picture::read(&file)
            };
            let [with, without] = [draw("with", &switch)?, draw("without", &[])?];
            match difference(&without, &with) {
                Some(own) => {
                    println!("{name}, {at} m, {dots} dots: {own}");
                    is_same &= own.any == 0;
                }
                None => {
                    return Err(format!("{name}, {at} m: the two pictures have not the same size"));
                }
            }
        }
    }
    Ok(is_same)
}
