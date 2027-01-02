//! What whoever works on this program needs again and again: pictures compared, one object looked at from many
//! distances, and copies of `rust/` to work in, so that the project can be built at every moment.
mod compare;
mod copy;
mod distances;
mod kept;
mod leaks;
mod mod_times;
mod picture;
mod sheet;
mod tags;
mod watched;

use std::process::ExitCode;

const USAGE: &str = "\
    anno_bench --help | -h
    anno_bench --version
    anno_bench mod-times <log> [second-log]
        rank viewer --steps mod stages and compare matching peaks, in milliseconds
        use the same mods and cache conditions. Include the shelf list and, with
        mounted mods, references even if these finish after the UI handoff
        exit 1 for incomplete requests or no comparable stages, 2 for invalid input

Pictures are .tga files as the program writes them with --check, or .png files.

    anno_bench compare <a> <b> [<a> <b> ...] [--out <picture.png>]
        exit 1 if RGB or alpha differs. For 8-bit truecolor PNGs, a tRNS key makes exact RGB
        matches transparent and all other pixels opaque. RGBA PNGs and 32-bit TGAs with 8
        attribute bits supply alpha directly. Other RGB pixels are opaque.
        Reports RGB and alpha counts, differences over 12 of 255 and maxima separately.
        Shows a, b, RGB difference and, if changed, alpha in grey. Differences use 8x.
    anno_bench sheet <out.png> <a,b,...> [<row> ...] [--wide <pixels>]
        pictures side by side, one word a row, each made so wide (512)
    anno_bench distances <exe> <game folder> <cfg> <folder> --switch \"<words>\"
                         [--at 1,100,200,300,450,600,1200,2500] [--dots 3840] [--more \"<words>\"]
        an object from many distances, each with and without the words of the switch, and compared, for example
        --switch \"--still small\". Pictures without a window, each in its turn (quietly picture)
    quietly unseen anno_bench leaks <exe> <folder> [--rounds 4] [--stay 7] [--minutes 14] [--list <file>]
                         [--shows no] [--limits <memory MB>,<card MB>,<handles>,<threads>]
        opens the same objects round after round in a window on no screen, a random show for each,
        and tells what the program holds; the exit code is 1 when one opening adds more for good
        than the limits (5,5,1,0.3) from the second round on, when openings get slower, or when one
        fails. The list has a line for each object: 117 <file> or 1800 <file>. The folder must be a
        new one: tour, samples, table (told.txt), and the settings and the journal of the program
    quietly unseen anno_bench shows <exe> <folder> <list> [--times 3] [--stay 14] [--minutes 14]
                         [--on \"<game> <file>\"] [--then \"<game> <file>\"]
        what each show keeps: the object plays the show, then the other one is opened, and what is held there
        is compared with the time before the show. A line of the list: <show> @ <menu>, as the program has them
    anno_bench tags <file>
        the tags of a FileDB file: how often each is there, and how many bytes its attributes have

A copy of rust/ in a folder of your own (rust/ is what you change, base/ what it was):
    anno_bench copy new <folder>          make it; the folder must be empty or not there
    anno_bench copy diff <folder>         the files that you changed
    anno_bench copy sync <folder>         take over what others changed in the project since then (git merge-file)
    anno_bench copy lost <folder>         functions and types of the project that are not in your copy any more
    anno_bench copy into <folder> <name>  put your files into the project, new ones first; what was there goes to
                                          before/<name>. Nothing is written when somebody else changed one of them
A file that you deleted is only named: delete it in the project yourself.
";

/// The words of a command, and its switches with what follows each.
pub struct Asked {
    pub words: Vec<String>,
    switches: Vec<(String, String)>,
}

impl Asked {
    /// *known*: the switches of the command.
    fn of(words: impl Iterator<Item = String>, known: &[&str]) -> Result<Self, String> {
        let (mut own, mut words) = (Self { words: Vec::new(), switches: Vec::new() }, words);
        while let Some(word) = words.next() {
            if !word.starts_with("--") {
                own.words.push(word);
            } else if known.contains(&word.as_str()) {
                let value = words.next().ok_or(format!("{word} needs something behind it"))?;
                own.switches.push((word, value));
            } else {
                return Err(format!("{word} is not known here"));
            }
        }
        Ok(own)
    }

    pub fn switch(&self, name: &str) -> Option<&str> {
        self.switches.iter().rev().find(|own| own.0 == name).map(|own| own.1.as_str())
    }

    /// Whole numbers with commas between them.
    pub fn numbers(&self, name: &str, else_: &[u32]) -> Result<Vec<u32>, String> {
        let Some(own) = self.switch(name) else { return Ok(else_.to_vec()) };
        own.split(',').map(|one| one.trim().parse().map_err(|_| format!("{name} {own}"))).collect()
    }
}

/// Whether everything is as wanted.
fn run(mut words: impl Iterator<Item = String>) -> Result<bool, String> {
    let command = words.next().unwrap_or_default();
    if matches!(command.as_str(), "--help" | "-h" | "--version") {
        if words.next().is_some() {
            return Err(format!("anno_bench {command} takes no arguments"));
        }
        if command == "--version" {
            println!("anno_bench {}", env!("CARGO_PKG_VERSION"));
        } else {
            print!("{USAGE}");
        }
        return Ok(true);
    }
    let mut asked = |known: &[&str]| Asked::of(words.by_ref(), known);
    match command.as_str() {
        "compare" => compare::run(&asked(&["--out"])?),
        "mod-times" => mod_times::run(&asked(&[])?),
        "sheet" => sheet::run(&asked(&["--wide"])?),
        "distances" => distances::run(&asked(&["--switch", "--at", "--dots", "--more"])?),
        "leaks" => leaks::run(&asked(&[
            "--rounds",
            "--stay",
            "--list",
            "--shows",
            "--limits",
            "--minutes",
        ])?),
        "shows" => kept::run(&asked(&["--times", "--stay", "--on", "--then", "--minutes"])?),
        "tags" => tags::run(&asked(&[])?),
        "copy" => copy::run(&asked(&[])?),
        _ => Err(USAGE.to_owned()),
    }
}

fn main() -> ExitCode {
    match run(std::env::args().skip(1)) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(why) => {
            eprintln!("{}", why.trim_end());
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_are_standalone_and_empty_commands_still_fail() {
        assert!(run(std::iter::empty()).is_err());
        for option in ["--help", "-h", "--version"] {
            assert_eq!(run([option.to_owned()].into_iter()), Ok(true));
            assert!(run([option, "extra"].into_iter().map(str::to_owned)).is_err());
        }
    }

    #[test]
    fn switches_stand_anywhere() {
        let asked = |own: &str| Asked::of(own.split(' ').map(str::to_owned), &["--at"]);
        let own = asked("a --at 1,20 b").unwrap();
        assert_eq!(own.words, ["a", "b"]);
        assert_eq!(own.numbers("--at", &[]), Ok(vec![1, 20]));
        assert_eq!(own.numbers("--dots", &[7]), Ok(vec![7]));
        assert!(asked("a --at").is_err() && asked("--what 1").is_err());
    }
}
