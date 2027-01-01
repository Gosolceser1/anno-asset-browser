//! Search a whole Anno exe or all archives of a game in moments, without Binary Ninja.
mod about;
mod apart;
mod archives;
mod asset;
mod blocks;
mod brief;
mod called;
mod callers;
mod calls;
mod carried;
mod census;
mod changed;
mod classes;
mod code;
mod confirm;
mod consumers;
mod copies;
mod crosscheck;
mod database;
mod decode;
mod every;
mod exe;
mod fields;
mod flow;
mod formula;
mod given_names;
mod groups;
mod instruction;
mod kinds;
mod known;
mod lacks;
mod leads;
mod lift;
mod many;
mod map;
mod matching;
mod math;
mod meant;
mod name_tables;
mod named;
mod notes;
mod numbered;
mod numbers;
mod patterns;
mod proof;
mod property;
mod rebase;
mod records;
mod register;
mod said;
mod serializers;
mod settings;
mod shown;
mod sign;
mod slice;
mod sources;
mod states;
mod suggestions;
mod sweeps;
mod tags;
mod takers;
mod text;
mod texts;
mod together;
mod twins;
mod unpacked;
mod up;
mod uses;
mod whole;
mod word;
mod worded;
mod written;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use exe::Exe;

const HELP: &str = "\
Search a whole Anno exe or all archives of a game in moments, without Binary Ninja.

First of all, one question for everything (one to three seconds):
    anno_research both about NightTimespans      first (`is:`) what the studio's own file of each game says the
                                                 name is; what the settings files of both say of it, with
                                                 the defaults; which functions of the exes read it and what
                                                 is inside of it, and into which fields; what our notes and
                                                 our code say of it. Also 117 or 1800 alone
    anno_research both about 142671              the same of an asset: what it says, who names it, and the
                                                 code that has its number
    anno_research both about 0x14348c290         the same of an address: who uses it, notes and code
                                                 Night* or *Timespans: all that begin or end so; --all: also
                                                 the files of all objects and the texts that only hold the
                                                 word; --limit 200: shows more; --brief: a dozen lines,
                                                 without samples
    anno_research 117 asset 38158                an asset, whole: every property that it carries, each tag
                                                 with its value and from whom it is (the asset, its base, its
                                                 template, the default), * where it differs from the default,
                                                 and what a number or a choice in it means. --only Building:
                                                 that property; --changed: only the *; --brief: the head and
                                                 the first of its own values
    anno_research 117 property InfoTipBalancing  a property, whole: of each tag its type, choices, limits and
                                                 default, the studio's sentence, how many assets say it and
                                                 what most say, the function of the exe that takes it and its
                                                 field, and who of us names it. --field 0x18: which tag that
                                                 field is; --brief: the first ten
    anno_research 117 copy <folder>              are the settings files copied there still the game's?
    anno_research 117 settings <game> <folder rust> <out.tsv> [said]  the same for every tag of the game in
                                                 one table (docs/<game>/engine/names); said: with the studio's
                                                 sentences, which stay out of the repository

In the exe:
    anno_research 117 text \"Eye Adaptation\"      strings that hold the text, and the code that uses them
    anno_research 117 texts cheat \"not implemented\"  every readable text with one of these words, in large
                                                 or small letters, each with its users and their names
                                                 (6 users, more with --all; 400 texts, more with --limit)
    anno_research 117 code 0x14375fe70           the whole function around an address: who uses it, all
                                                 instructions with bytes, and the texts, numbers and
                                                 called functions they lead to; a small one that calls
                                                 nothing stands whole below its first call, after |
    anno_research 117 short 0x14375fe70          the same function as formulas, a tenth as long: what it
                                                 reads, works out, writes, calls and decides, its numbers,
                                                 what our notes say of what it calls, and a line on each
                                                 called function (--bare: without those). Read this first;
                                                 what is claimed of a function is proven with `code`.
                                                 b w i q f d v y [x]: 1, 2, 4, 8 bytes, a float, a double,
                                                 4 and 8 floats at x. arg1..arg4: rcx rdx r8 r9 as given,
                                                 farg1..farg4: xmm0..xmm3. r1 and f1: what call 1 gave
                                                 back in rax and in xmm0. t1: a value with a name.
                                                 v1: differs by the way one came. s_10, home_8: its own
                                                 stack. x.vt3(): slot 3 of the table of x. ?rax: what a
                                                 call left there. <u: without signs. u8() i16(): only so
                                                 much of it; a cut to 4 bytes is not marked
    anno_research 117 run 0x1426525f0 xmm0=0,0.5,1 rcx=@a a+0x10=7:i16
                                                 lets a function of the game calculate with numbers of
                                                 ours, once for each value of a list: what comes back in
                                                 rax and xmm0, and what it wrote. Into rcx rdx r8 r9,
                                                 xmm0..xmm3, more0..more7; @a: a room of 64 KB of its own,
                                                 a+0x10=..: what stands there; 1:2:3:4: four floats;
                                                 0x146..=..: a global. Only code that calculates runs;
                                                 it checks a formula and is never a source of values
    anno_research 117 callers 0x14375fe70        who calls it directly, and with what: of each caller the
                                                 line of its short form with the call (24 callers, more
                                                 with --limit); --by 2: all calls put together by what
                                                 they hand over as argument 2
    anno_research 117 changed <old.exe> <new.exe> [text]  what an update changed: every function of the
                                                 one beside its own in the other, how many are the same,
                                                 and of each that changed the numbers and lines; --out
                                                 <file.tsv>: all of them as a table
    anno_research 117 group 424 MilitaryWall     which number a group of settings has in the code, and
                                                 which group a number is
    anno_research 117 formula 8b4108034110c3     what these bytes of instructions do, in the same short
                                                 form: to try out how something is read
    anno_research 117 refs 0x1472e1a68           code and data that refer to an address; `carried` marks
                                                 an instruction that works with it without naming it,
                                                 which Binary Ninja's database knows (after `database`)
    anno_research 117 field 0xca0 0xca8          code that reads or writes [register + offset], each hit with its
                                                 instruction; below 0x80 only with --in <first> <last>
    anno_research 117 floats 0x1426525f0         constants a function loads
    anno_research 117 slots 0x1472e1a68 [count]  functions of a table, and where bare jumps go
    anno_research 117 bytes 0x1426525f0 [count]  what stands at an address (default 64 bytes)
    anno_research 117 pattern 488b01ba????????ff5018 ...  code with these bytes, ?? being any: in another
                                                 build, or where the same is done again; what stands in
                                                 the open parts, and where they lead
    anno_research 1800 map                       every group of settings with its number, its getters, its
                                                 fields and who uses each, once for a build of the game, into
                                                 tools/<exe>.map; `short` then names settings at their places:
                                                 f[r2 + 0x5c]{Walking.LeaningMaxAngle};
                                                 --plain: without. The file can be deleted at any time: it is
                                                 made again when it is needed (--map: another place for it)
    anno_research 1800 consumers Walking/LeaningMaxAngle ...   which functions use a setting, and the
                                                 line of each that does; without the tag every field
                                                 of the group. What could not be followed is counted;
                                                 --brief: the first few
    anno_research 117 sign 0x1426525f0 ...       the fewest bytes from there on that stand nowhere else, ??
                                                 for what an update moves: put beside an address in our
                                                 notes, `pattern` finds the place again in a newer exe
    anno_research 1800 up 0x140ddbc40            who calls it, who calls those and so on, as a tree
                                                 (--depth <steps>, default 4); what only a table of
                                                 functions holds is told with the table and the slot
    anno_research 1800 confirm <doc.md>          for every address of a doc: does an instruction still
                                                 begin there, are the texts and bytes of its line there;
                                                 it lists the lines to read again
    anno_research 1800 register <file>           every place of the exe that a table of our docs explains:
                                                 what the code does, what we use it for, what finds it
                                                 again, who confirmed it and when, where the long note
                                                 stands, and what its row lacks; kept as
                                                 docs/<game>/engine/names/REGISTER.tsv
    anno_research 1800 fields [file.tsv]         the names of fields and slots that we have proven, by class
                                                 (docs/<game>/engine/names/FIELDS.tsv, written by hand), and
                                                 each line that is not taken, with the reason. `short`,
                                                 `whole` and `code` write them beside the offset, as
                                                 {CTrain.Name}; ~ before a name: it is ours, not the
                                                 game's. --plain: without
    anno_research 1800 rebase <old exe> <new exe> after an update: where every address of our Rust code
                                                 is in the new exe, and how it was found; then the lines of
                                                 FIELDS.tsv for the new exe. Optional third path: Rust folder
    anno_research 117 number 57.2957795 ...      where a number stands as a constant, and the code that
                                                 takes it
    anno_research 117 class 0x144f7e3c0          a table of functions (one for each class): who names it,
                                                 its functions, and the tables most like it, which are its
                                                 family. Of a function: the tables that it names
    anno_research 117 differ <table> <table> ... the slots in which classes differ
    anno_research 117 sections                   sections, addresses, places in the file
    anno_research 117 database                   reads the saved Binary Ninja database beside the exe
                                                 (tools/Anno117.exe.bndb, or the file named), without
                                                 Binary Ninja: where its functions begin and their names,
                                                 into Anno117.exe.known. `short` and `code` then show a
                                                 function's name there, and the names of what it calls.
                                                 Also the uses of addresses that no bytes show, into
                                                 Anno117.exe.carried, for `refs`
    anno_research 117 database weight [file]     how heavy that database is: its saved states, the state
                                                 in use by the sections of the exe, the heaviest functions
                                                 and whether Binary Ninja gave their analysis up
    anno_research 117 names <folder>             lists of all names that the code uses, by kind, with
                                                 the functions that use them (docs/anno117/engine/names)

In the other exe (about five seconds):
    anno_research 1800 twin 0x14026a280 ...      the likely twin in Anno 117 of a function of Anno 1800, by
                                                 its texts, constants and numbers and those around it (and
                                                 `117 twin` the other way). --other <exe>: in that file,
                                                 such as a newer build of the same game. A twin is where to
                                                 look: what it does has to be read there

Fields of a structure, also those below 0x80:
    anno_research 1800 readers 0x20 0x24 0x28    functions that load floats from all these offsets
    anno_research 1800 readers --any 0x28 0x2c   functions that use all of them through one register in any
                                                 width, each with its lines in short
    anno_research 1800 callers 0x140401a70 --uses [--field 0x10]
                                                 what the callers do with what it gives back: which fields
                                                 they read and write, and which numbers they compare with
    anno_research 1800 whole 0x141100838:t15     one formula written out whole: everything from other lines
                                                 and blocks put in, down to what the function is given, what
                                                 it reads, its numbers and its calls; the conditions on the
                                                 way to it, and each leaf with the instruction that reads
                                                 it. The address is that of a line of `short`, `:t15` what
                                                 has that name there; without it all of that line. lerp(a,
                                                 b, t) is a + (b - a) * t, mix(a, b, t) is (1 - t) * a + t * b
    anno_research 1800 run 0x144999cf0 xmm0=0..3.2/0.1
                                                 a row of values: a line for each, a curve to look at
    `short` and `whole` know the C library's math by what it gives back for fixed numbers; that is kept in
    tools/Anno1800.exe.math, which can be deleted (--no-run: no function is called to find out)
    anno_research 1800 short 0x141c17090 --to 0x141c17200
                                                 only the lines that the value there is made of;
                                                 --from <address>: what is made of it
    short, code, callers, sign, consumers, about, asset and property take several in one start, `@<file>`
    the first word of each line of a file; --out <folder>: each answer into a file of its own, one line each
    anno_research 1800 storers 0x40 0x50 0x5c    functions that store to all these offsets
    anno_research 1800 writers 0x4d7c            all code that writes to an offset
    anno_research 1800 global 0x1462bc700 0x1b8 [bytes]  who reads and writes an offset of the thing
                                                 that a global pointer leads to, up to 400 bytes
                                                 behind its load
    anno_research 1800 tag Rotation90 ...        from a tag of a game file to its readers;
                                                 @<file> takes the tags from its lines

Whole readers of game files (<tags.tsv> is what census writes, one or more of them):
    anno_research 1800 schema 0x14402d200        all tags that a reader takes, with the classes
                                                 inside it; --depth <levels> (default 6)
                                                 field: rbx+0x18, arg1+0x18 (a thing the reader
                                                 was given), stack (goes on from there), - (none),
                                                 computed (worked out, not followed)
    anno_research 1800 catalog <folder> <tags.tsv> ...    every function that takes shipped tags,
                                                 and the outermost ones with all inside them
    anno_research 1800 tables <out.tsv> <tags.tsv> ...    tables of shipped names that no code
                                                 takes one by one, and who uses the tables

In the archives (<maindata> is that folder of the installed game):
    anno_research 1800 index <maindata> <out.tsv>       every entry, also replaced and deleted ones
    anno_research 1800 files <maindata> <part of name> ...  files as the game sees them;
                                                        --out <folder> writes them there
    anno_research 1800 census <maindata> <out.tsv>      all tags of all text files
    anno_research both lacks <game> <out.tsv>    what the files of that installed game name and it does not have:
                                                 animations, meshes, joints, effects and their pictures
    anno_research both sweep meshes <game> <out.tsv>     reads every .rdm of that installed game
    anno_research both sweep materials <game> <out.tsv>  every ShaderID and the effect that draws it, and entries that
                                                 name a mesh and that our program does not draw
    anno_research both sweep cloth <game> <out.tsv>      two seconds of wind on every cloth that a .cfg shows
    anno_research both sweep effects <game> <out.tsv>    every .rdp: what goes into the water or bends the picture
    anno_research both addresses <folder rust> <game> [game]  every exe address in our Rust code:
                                                        are its instructions there?
    anno_research both crosscheck <folder rust> <folder> <game> [game]  our code beside the files and the exe:
                                                        paths and names that are not there, tags that
                                                        nobody here reads, all readers of the exe
    anno_research both where <name,name> <folder rust> <game> [game]  one tag in files, exe and our code
    anno_research both apart save <file> <game> [game]  numbers of 400 objects of each game, before a change
    anno_research both apart compare <file> <meant> <game> [game]  the same after it: LEAK when a game
                                                        changed that was not meant (117, 1800, both, none)
                                                        a field that is new or gone is named, not compared

Options: --exe <file> (default: tools/Anno117.exe or tools/Anno1800.exe of this project,
the ones Binary Ninja works on, else the exe of the game that Steam installed),
--in <first> <last> (only code there), --limit <lines> (default 60).

Hits are found by their bytes, SSE and AVX forms alike, so a rare one can be the middle of
another instruction: the words behind `|` show it. Fields written through a pointer into the
structure are not seen.
";

struct Options {
    game: String,
    what: String,
    values: Vec<String>,
    exe: Option<PathBuf>,
    out: Option<PathBuf>,
    other: Option<PathBuf>,
    span: Option<(u64, u64)>,
    limit: usize,
    depth: usize,
    is_all: bool,
    is_bare: bool,
    is_brief: bool,
    is_changed: bool,
    /// Without the names of settings.
    is_plain: bool,
    /// Any width, not only floats; what callers do with what comes back.
    is_any: bool,
    is_uses: bool,
    /// Nothing of the exe is called to find out what it is.
    is_still: bool,
    /// The file of the map of settings.
    map: Option<PathBuf>,
    way: Option<slice::Way>,
    only: Option<String>,
    field: Option<u64>,
    /// The argument, from 1 on, by which calls are put together.
    by: Option<usize>,
    /// --limit was given.
    is_limited: bool,
}

/// How deep `schema` goes, and how many steps `up` goes.
const DEPTH: usize = 6;
const CALLERS: usize = 24; // shown, if --limit says nothing
const UP: usize = 4;
const TEXTS: usize = 400;

impl Options {
    fn read(mut words: impl Iterator<Item = String>) -> Result<Self, String> {
        let (mut plain, mut exe, mut out, mut other) = (Vec::new(), None, None, None);
        let (mut span, mut limit) = (None, 60);
        let (mut depth, mut is_all, mut is_bare) = (DEPTH, false, false);
        let (mut is_plain, mut is_any, mut is_uses) = (false, false, false);
        let (mut map, mut way, mut is_still) = (None, None, false);
        let (mut is_brief, mut is_changed, mut only, mut field) = (false, false, None, None);
        let (mut by, mut is_limited) = (None, false);
        while let Some(word) = words.next() {
            let mut next = || words.next().ok_or(format!("{word}: a value is missing"));
            match word.as_str() {
                "--exe" => exe = Some(PathBuf::from(next()?)),
                "--other" => other = Some(PathBuf::from(next()?)),
                "--out" => out = Some(PathBuf::from(next()?)),
                "--in" => span = Some((address(&next()?)?, address(&next()?)?)),
                "--depth" => depth = address(&next()?)? as usize,
                "--all" => is_all = true,
                "--bare" => is_bare = true,
                "--brief" => is_brief = true,
                "--changed" => is_changed = true,
                "--plain" => is_plain = true,
                "--any" => is_any = true,
                "--uses" => is_uses = true,
                "--no-run" => is_still = true,
                "--map" => map = Some(PathBuf::from(next()?)),
                "--to" => way = Some(slice::Way::To(address(&next()?)?)),
                "--from" => way = Some(slice::Way::From(address(&next()?)?)),
                "--only" => only = Some(next()?),
                "--field" => field = Some(address(&next()?)?),
                "--limit" => {
                    limit = whole(&next()?)?.try_into().map_err(|_| "--limit: below 0")?;
                    is_limited = true;
                }
                "--by" => by = Some(address(&next()?)? as usize),
                _ => plain.push(word),
            }
        }
        let mut plain = plain.into_iter();
        let (Some(game), Some(what)) = (plain.next(), plain.next()) else {
            return Err(HELP.into());
        };
        if !matches!(game.as_str(), "117" | "1800" | "both") {
            return Err(format!("{game}: the games are 117 and 1800"));
        }
        let values = many::values(plain.collect())?;
        match what.as_str() {
            "fields" if values.len() > 1 => {
                return Err(format!("usage: anno_research {game} fields [file.tsv]"));
            }
            "rebase" if values.len() > 3 => {
                return Err(format!(
                    "usage: anno_research {game} rebase <old exe> <new exe> [Rust folder]"
                ));
            }
            _ => {}
        }
        if values.is_empty() && !matches!(what.as_str(), "sections" | "database" | "map" | "fields")
        {
            if let Some(message) = suggestions::hint(&what) {
                return Err(message);
            }
            return Err(format!("{what}: what to look for is missing"));
        }
        Ok(Self {
            game,
            what,
            values,
            exe,
            out,
            other,
            span,
            limit,
            depth,
            is_all,
            is_bare,
            is_brief,
            is_changed,
            is_plain,
            is_any,
            is_still,
            is_uses,
            map,
            way,
            only,
            field,
            by,
            is_limited,
        })
    }

    fn path(&self) -> Result<PathBuf, String> {
        match &self.exe {
            Some(path) => Ok(path.clone()),
            None => project_exe(&format!("Anno{}.exe", self.game)),
        }
    }

    /// The file of the map: where --map says, beside the exe, or in the project's tools for that of the installed game,
    /// whose folder nobody writes into.
    fn map_file(&self, path: &Path) -> PathBuf {
        let tools = project().ok().map(|own| own.join("tools"));
        let is_ours = path.parent().is_some_and(|own| own.ends_with("tools"));
        let tools = tools.filter(|_| !is_ours);
        self.map.clone().unwrap_or_else(|| map::file(path, tools.as_deref()))
    }

    /// The values as questions of their own, *at_once* of them together.
    fn asked(&self, at_once: usize) -> many::Asked<'_> {
        many::Asked {
            game: &self.game,
            what: &self.what,
            values: &self.values,
            out: self.out.as_deref(),
            at_once,
        }
    }

    fn open(&self) -> Result<Exe, String> {
        Exe::open(&self.path()?)
    }
}

/// The exe *name* in this project's tools folder, looked for from the folder this program lies
/// in, then from the one it was started in.
fn project_exe(name: &str) -> Result<PathBuf, String> {
    [std::env::current_exe(), std::env::current_dir()]
        .into_iter()
        .flatten()
        .flat_map(|start| start.ancestors().map(PathBuf::from).collect::<Vec<_>>())
        .map(|folder| folder.join("tools").join(name))
        .find(|path| path.is_file())
        .or_else(|| installed_exe(name))
        .ok_or(format!("{name}: not in this project's tools folder nor installed; use --exe"))
}

/// The same file of the installed game, whoever installed it, where the tools folder has none.
fn installed_exe(name: &str) -> Option<PathBuf> {
    let games = anno_files::installs::all().into_iter();
    let own = games.map(|own| own.1.join("Bin/Win64").join(name)).find(|own| own.is_file())?;
    // One question asks for it several times; once is enough to know which file answers.
    static SAID: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());
    if let Ok(mut said) = SAID.lock()
        && !said.contains(&own)
    {
        eprintln!("{}: the installed game's", own.display());
        said.push(own.clone());
    }
    Some(own)
}

/// The folder of the installed game.
fn installed_folder(number: &str) -> Result<PathBuf, String> {
    let exe = installed_exe(&format!("Anno{number}.exe"));
    let folder = exe.as_deref().and_then(|exe| exe.ancestors().nth(3)).map(PathBuf::from);
    folder.ok_or(format!("Anno {number}: not found on this computer"))
}

/// The folder of this project, looked for as its tools are.
fn project() -> Result<PathBuf, String> {
    [std::env::current_exe(), std::env::current_dir()]
        .into_iter()
        .flatten()
        .flat_map(|start| start.ancestors().map(PathBuf::from).collect::<Vec<_>>())
        .find(|folder| folder.join("docs").is_dir() && folder.join("rust/Cargo.toml").is_file())
        .ok_or(
            "this question also looks into our notes and our code, in the project's folder with docs and rust: that is \
             neither above this program nor above the folder it was started in. Start it there, or ask what needs only \
             the exe (`code`, `short`, `callers`) with --exe"
                .into(),
        )
}

#[test]
fn evidence_commands_allow_only_one_optional_path() {
    for game in ["117", "1800"] {
        for (what, required) in [("fields", vec![]), ("rebase", vec!["old", "new"])] {
            let mut words = vec![game, what];
            words.extend(required);
            let read = |words: &[&str]| Options::read(words.iter().map(|word| word.to_string()));
            assert!(read(&words).is_ok());
            words.push("one");
            assert_eq!(read(&words).unwrap().values.last().unwrap(), "one");
            words.push("two");
            assert!(read(&words).is_err_and(|why| why.contains(&format!("{game} {what}"))));
        }
    }
}

/// The names of fields and slots, in the project's folder.
fn names_file(is_117: bool) -> &'static str {
    match is_117 {
        true => "docs/anno117/engine/names/FIELDS.tsv",
        false => "docs/anno1800/engine/names/FIELDS.tsv",
    }
}

/// All that is known of each of the values.
fn about(options: &Options) -> Result<String, String> {
    let numbers = if options.game == "both" { vec!["1800", "117"] } else { vec![&*options.game] };
    let games = numbers
        .into_iter()
        .map(|number| {
            let exe = match &options.exe {
                Some(path) => path.clone(),
                None => project_exe(&format!("Anno{number}.exe"))?,
            };
            Ok(about::Asked { number: number.into(), folder: installed_folder(number)?, exe })
        })
        .collect::<Result<Vec<_>, String>>()?;
    if let Some(own) = games.iter().find(|own| own.number == "1800") {
        map::load(&Exe::open(&own.exe)?, &options.map_file(&own.exe));
    }
    let project = project()?;
    let how = about::How {
        is_all: options.is_all,
        is_brief: options.is_brief,
        limit: if options.is_brief { 0 } else { options.limit },
    };
    let none = |_: &str, _: &str| String::new();
    many::told(&options.asked(1), |own| about::told(own, &games, &project, &how), none)
}

/// Properties with all their tags.
fn property(options: &Options) -> Result<String, String> {
    let how = property::How { field: options.field, is_brief: options.is_brief };
    let named = every::named(&project()?.join("rust"))?;
    let mut told = String::new();
    for number in ["1800", "117"].into_iter().filter(|own| [own, "both"].contains(&&*options.game))
    {
        let game = unpacked::Shipped::open(&installed_folder(number)?)?;
        let exe = match &options.exe {
            Some(path) => Exe::open(path)?,
            None => installed(number)?,
        };
        // The map is there for Anno 1800 only.
        if number == "1800"
            && let Some(path) = options.exe.clone().or_else(|| installed_exe("Anno1800.exe"))
        {
            map::load(&exe, &options.map_file(&path));
        }
        let none = |_: &str, _: &str| String::new();
        let one = |own: &str| property::told(&game, &exe, &named, own, &how);
        told += &many::told(&many::Asked { game: number, ..options.asked(1) }, one, none)?;
    }
    Ok(told)
}

/// Which numbers groups of settings have.
fn group(options: &Options) -> Result<String, String> {
    let game = unpacked::Shipped::open(&installed_folder(&options.game)?)?;
    numbered::told(&game, &options.open()?, &options.values)
}

/// Are the copies in these folders still what the game has?
fn copies(options: &Options) -> Result<String, String> {
    let folder = installed_folder(&options.game)?;
    options.values.iter().map(|own| copies::told(Path::new(own), &folder)).collect()
}

/// Assets with all that they have and from whom.
fn asset(options: &Options) -> Result<String, String> {
    let how = asset::How {
        only: options.only.as_deref(),
        is_changed: options.is_changed,
        is_brief: options.is_brief,
    };
    let mut told = String::new();
    for number in ["1800", "117"].into_iter().filter(|own| [own, "both"].contains(&&*options.game))
    {
        let game = unpacked::Shipped::open(&installed_folder(number)?)?;
        let files = asset::Files::read(&game)?;
        let known = asset::Known::of(&files)?;
        let none = |_: &str, _: &str| String::new();
        let one = |own: &str| Ok(known.told(whole(own)?, &how));
        told += &many::told(&many::Asked { game: number, ..options.asked(1) }, one, none)?;
    }
    Ok(told)
}

/// The likely twins of functions in the other game, or in another build. `@<file>`: from the lines of a file, each
/// with an address here and one there, how well known twins are found.
fn twin(exe: &Exe, options: &Options) -> Result<String, String> {
    let other = match (&options.other, options.game.as_str()) {
        (Some(path), _) => Exe::open(path)?,
        (None, "1800") => installed("117")?,
        _ => installed("1800")?,
    };
    let mut wanted = Vec::new();
    for value in &options.values {
        match value.strip_prefix('@') {
            Some(path) => {
                let text = std::fs::read_to_string(path).map_err(|why| format!("{path}: {why}"))?;
                for line in text.lines() {
                    let mut words = line.split_whitespace().map_while(|own| address(own).ok());
                    wanted.extend(words.next().map(|own| (own, words.next())));
                }
            }
            None => wanted.push((address(value)?, None)),
        }
    }
    twins::told(exe, &other, &wanted, (options.limit / 12).max(1))
}

/// The exe of that game in this project's tools.
fn installed(number: &str) -> Result<Exe, String> {
    Exe::open(&project_exe(&format!("Anno{number}.exe"))?)
}

fn whole(text: &str) -> Result<i64, String> {
    let (sign, digits) = text.strip_prefix('-').map_or((1, text), |digits| (-1, digits));
    let number = match digits.strip_prefix("0x").or_else(|| digits.strip_prefix("0X")) {
        Some(digits) => i64::from_str_radix(digits, 16),
        None => digits.parse(),
    };
    number.map(|number| sign * number).map_err(|_| format!("{text}: not a number"))
}

fn address(text: &str) -> Result<u64, String> {
    whole(text)?.try_into().map_err(|_| format!("{text}: not an address"))
}

/// So many found lines are shown with their instruction in words.
const WORDED: usize = 400;
const TOGETHER: usize = 8; // functions that are read at once
const CARRIED: &str = "carried"; // a use that only Binary Ninja's database knows
const LEAD: &str = "carried: no bytes of that function show the address, an earlier instruction \
                    worked it out. A lead from Binary Ninja's database: read the function.\n";

/// The found lines, those of the wanted part of the code only.
struct Lines<'a> {
    exe: &'a Exe,
    span: Option<(u64, u64)>,
    lines: Vec<(u64, String)>,
}

impl Lines<'_> {
    fn add(&mut self, address: u64, rest: &str) {
        if self.span.is_some_and(|(first, last)| !(first..last).contains(&address)) {
            return;
        }
        let place = match self.exe.function(address).first() {
            Some((start, _)) => format!("in {start:#x}"),
            None if self.exe.in_code(address) => "in a leaf function".into(),
            None => "in data".into(),
        };
        self.lines.push((address, format!("{address:#x}  {place}  {rest}")));
    }
}

fn run(words: Vec<String>) -> Result<String, String> {
    if let Some(query @ ("--help" | "-h" | "--version")) = words.first().map(String::as_str) {
        if words.len() != 1 {
            return Err(format!("anno_research {query} takes no arguments"));
        }
        return Ok(if query == "--version" {
            format!("anno_research {}\n", env!("CARGO_PKG_VERSION"))
        } else {
            HELP.to_owned()
        });
    }
    let options = Options::read(words.into_iter())?;
    if let Ok(own) = std::env::current_exe() {
        unpacked::keeps_beside(&own);
    }
    if options.what == "about" {
        // The names from the database are those of one exe: with both games asked, none.
        if options.game != "both" {
            known::load(&options.path()?);
        }
        return about(&options);
    }
    match options.what.as_str() {
        "asset" => return asset(&options),
        "property" => return property(&options),
        "group" => return group(&options),
        "copy" => return copies(&options),
        _ => {}
    }
    if let Some(told) = in_archives(&options) {
        return told;
    }
    if options.what == "formula" {
        // Machine code as it is typed: `488b4108c3`.
        let digits: String = options.values.concat().split_whitespace().collect();
        let bytes: Option<Vec<u8>> = (0..digits.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok())
            .collect();
        let exe = Exe::of_code(&bytes.ok_or("wanted: the bytes of instructions, as hex digits")?);
        let start = exe.sections[0].start;
        let told = brief::told(&exe, start, &notes::Notes::default(), true)?;
        return Ok(told + &typed(&exe, start, digits.len() as u64 / 2));
    }
    let exe = options.open()?;
    let path = options.path()?;
    known::load(&path);
    carried::load(&path);
    if !options.is_plain
        && matches!(options.what.as_str(), "short" | "whole" | "code")
        && let Ok(folder) = project()
    {
        given_names::load(&exe, &folder.join(names_file(options.game == "117")));
    }
    if !options.is_plain
        && options.game == "1800"
        && matches!(options.what.as_str(), "short" | "whole")
    {
        map::load(&exe, &options.map_file(&path));
    }
    if !options.is_plain && matches!(options.what.as_str(), "short" | "whole") {
        let file = options.map_file(&path).with_extension("math");
        math::load(&exe, &path, file, !options.is_still);
    }
    let mut told = String::new();
    let mut lines = Lines { exe: &exe, span: options.span, lines: Vec::new() };
    match options.what.as_str() {
        "sections" => return Ok(sections(&exe)),
        "database" => {
            let is_weighed = options.values.first().is_some_and(|own| own == "weight");
            let given = options.values.get(usize::from(is_weighed)).map(PathBuf::from);
            let beside = || PathBuf::from(format!("{}.bndb", path.display()));
            let from = given.unwrap_or_else(beside);
            if is_weighed {
                return states::told(&exe, &from);
            }
            let functions = known::write(&exe, &path, &from)?;
            return Ok(functions + &carried::write(&exe, &path, &from)?);
        }
        "bytes" => return bytes(&exe, &options),
        "slots" => return slots(&exe, &options),
        "class" => return class(&exe, &options),
        "differ" => return differ(&exe, &options),
        "number" => return number(&exe, &options),
        "code" => {
            let one = |own: &str| shown::function(&exe, &path, address(own)?);
            return each(&exe, &options, one);
        }
        "short" => return in_short(&exe, &options),
        "whole" => {
            return many::told(
                &options.asked(TOGETHER),
                |own| whole::told(&exe, own),
                |_, _| String::new(),
            );
        }
        "tries" => {
            let all =
                options.values.iter().map(|own| address(own)).collect::<Result<Vec<_>, _>>()?;
            return called::tries(&exe, &path, &all);
        }
        "callers" => {
            if let Some(at) = options.by {
                return each(&exe, &options, |own| callers::by(&exe, address(own)?, at));
            }
            let limit = if options.is_limited { options.limit } else { CALLERS };
            let field = options.field.map(|own| own as i64);
            return each(&exe, &options, |own| match options.is_uses {
                true => callers::uses(&exe, address(own)?, field, options.limit),
                false => callers::told(&exe, address(own)?, limit),
            });
        }
        "run" => {
            let [function, given @ ..] = &options.values[..] else { return Err(HELP.into()) };
            return called::told(&exe, &options.path()?, address(function)?, given);
        }
        "field" => fields(&mut lines, &options)?,
        "floats" => floats(&mut lines, &options)?,
        "writers" => {
            let (found, away) = fields::writers(&exe, &offsets(&options.values)?);
            if away > 0 {
                let _ = writeln!(told, "{away} places left out: inside another instruction");
            }
            for one in found {
                lines.add(one.address, &format!("{} {}", one.what, field(one.offset)));
            }
        }
        "readers" if options.is_any => {
            let offsets = offsets(&options.values)?;
            return Ok(together::told(&exe, &offsets, options.span, options.limit));
        }
        "readers" => {
            return Ok(functions(&fields::loading(&exe, &offsets(&options.values)?), &options));
        }
        "storers" => {
            return Ok(functions(&fields::storing(&exe, &offsets(&options.values)?), &options));
        }
        "global" => global(&mut lines, &options)?,
        "pattern" => {
            for value in &options.values {
                let pattern = patterns::Pattern::of(value)?;
                for place in pattern.places(&exe) {
                    lines.add(place, &pattern.told(&exe, place).join(", "));
                }
            }
        }
        "map" => {
            if options.game == "117" {
                return Err("Anno 117 is not followed yet".into());
            }
            return map::write(&exe, &options.map_file(&path));
        }
        "consumers" => {
            if options.game == "117" {
                return Err("Anno 117 is not followed yet".into());
            }
            let notes = our_notes(&options);
            let none = |_: &str, _: &str| String::new();
            let one = |own: &str| consumers::told(&exe, own, &notes, options.is_brief);
            return many::told(&options.asked(1), one, none);
        }
        "up" => {
            let notes = our_notes(&options);
            let depth = if options.depth == DEPTH { UP } else { options.depth };
            return each(&exe, &options, |own| up::told(&exe, address(own)?, depth, &notes));
        }
        "register" => {
            let [to] = &options.values[..] else { return Err("wanted: the file to write".into()) };
            return register::write(&exe, &project()?, options.game == "117", Path::new(to));
        }
        "confirm" => {
            return options.values.iter().map(|own| confirm::told(&exe, Path::new(own))).collect();
        }
        "fields" => {
            let is_117 = options.game == "117";
            let file = match &options.values[..] {
                [own] => PathBuf::from(own),
                _ => project()?.join(names_file(is_117)),
            };
            return given_names::told(&exe, &file, is_117);
        }
        "rebase" => {
            let [old, new, rust @ ..] = &options.values[..] else {
                return Err("wanted: the old exe, the new exe".into());
            };
            let rust = match rust {
                [own] => PathBuf::from(own),
                _ => project()?.join("rust"),
            };
            let other = if options.game == "117" { "1800" } else { "117" };
            let (old, new) = (Exe::open(Path::new(old))?, Exe::open(Path::new(new))?);
            let names = project()?.join(names_file(options.game == "117"));
            let names = given_names::Fields::open(&names, &old)?;
            return rebase::told(&old, &new, &rust, other, &names);
        }
        "changed" => {
            let [old, new, wanted @ ..] = &options.values[..] else {
                return Err("wanted: the old exe, the new exe".into());
            };
            let (mut old, mut new) = (Exe::open(Path::new(old))?, Exe::open(Path::new(new))?);
            let mut told = String::new();
            if options.game == "117" {
                let left = [old.first_code(), new.first_code()];
                let _ = writeln!(
                    told,
                    "left out, the protected part: {} parts of functions in the old, {} in the new",
                    left[0], left[1]
                );
            }
            let out = options.out.as_deref();
            told += &changed::told([&old, &new], &our_notes(&options), wanted, out, options.limit)?;
            return Ok(told);
        }
        "sign" => {
            return each(&exe, &options, |own| Ok(sign::told(&exe, address(own)?)));
        }
        "tag" => return tag(&exe, &options),
        "twin" => return twin(&exe, &options),
        "schema" => return schema(&exe, &options),
        "catalog" => return catalog(&exe, &options),
        "tables" => return tables(&exe, &options),
        "names" => return named::write(&exe, &options.game, Path::new(&options.values[0])),
        "refs" => {
            for value in &options.values {
                refs(&mut lines, address(value)?, "");
            }
        }
        "texts" => {
            let how = texts::How {
                is_all: options.is_all,
                limit: if options.is_limited { options.limit } else { TEXTS },
                protected: (options.game == "117").then_some(register::PROTECTED),
            };
            return texts::told(&exe, &options.values, &our_notes(&options), &how);
        }
        "text" => {
            let names: BTreeMap<u64, String> =
                options.values.iter().flat_map(|value| text::strings(&exe, value)).collect();
            for (address, name) in &names {
                let _ = writeln!(told, "{address:#x}  \"{}\"", start(name, 150));
                refs(&mut lines, *address, name);
            }
        }
        other => {
            return Err(suggestions::hint(other).unwrap_or_else(|| {
                format!("{other}: unknown search. Run anno_research for help.")
            }));
        }
    }
    let found = lines.lines.len();
    lines.lines.truncate(options.limit);
    let places: Vec<u64> = lines.lines.iter().map(|line| line.0).collect();
    let has_words = matches!(options.what.as_str(), "field" | "writers" | "global" | "refs");
    // Each one is a question to `dumpbin`: of a long list only its beginning gets them.
    let worded = &places[..places.len().min(WORDED)];
    let words = if has_words { shown::words(&exe, &options.path()?, worded) } else { Vec::new() };
    for (at, (_, line)) in lines.lines.iter().enumerate() {
        let words = words.get(at).filter(|own| !own.is_empty());
        let _ = writeln!(told, "{line}{}", words.map_or(String::new(), |own| format!("  | {own}")));
    }
    let _ = write!(told, "{found} found");
    if found > options.limit {
        let _ = write!(told, ", {} not shown (--limit)", found - options.limit);
    }
    if has_words && places.len() > WORDED {
        let _ = write!(told, "; the instruction beside the first {WORDED} only (--in narrows)");
    }
    told.push('\n');
    let marked = format!("  {CARRIED} 0x");
    if lines.lines.iter().any(|own| own.1.contains(&marked)) {
        told += LEAD;
    }
    Ok(told)
}

/// What our notes say of the functions of the game that is asked.
fn our_notes(options: &Options) -> notes::Notes {
    project().map_or_else(
        |_| notes::Notes::default(),
        |folder| {
            notes::Notes::read(&folder, options.game == "117", &about::LISTS, &about::NOT_OURS)
        },
    )
}

/// Whole functions in short, with what our notes say of those that they call.
fn in_short(exe: &Exe, options: &Options) -> Result<String, String> {
    let notes = our_notes(options);
    let is_bare = options.is_bare || options.way.is_some();
    let one = |own: &str| {
        let told = brief::told(exe, address(own)?, &notes, is_bare)?;
        options.way.map_or(Ok(told.clone()), |way| slice::told(&told, way))
    };
    let head = |own: &str, _: &str| {
        address(own).map_or(String::new(), |own| many::function(exe, own, &notes))
    };
    many::told(&options.asked(TOGETHER), one, head)
}

/// How typed bytes were cut into instructions, and what stands outside of them: one byte too many makes others of all
/// that come after it.
fn typed(exe: &Exe, start: u64, many: u64) -> String {
    let (mut told, mut at, mut is_back) =
        (String::from("the bytes as instructions:"), start, false);
    let all: BTreeMap<u64, decode::Code> = flow::instructions(exe, start).into_iter().collect();
    while let Some(own) = all.get(&at).filter(|_| at < start + many) {
        let from = exe.offset(at).unwrap_or(0);
        let bytes = &exe.data[from..from + own.length];
        let bytes: Vec<String> = bytes.iter().map(|own| format!("{own:02x}")).collect();
        let _ = write!(told, " {}", bytes.concat());
        is_back = own.map == 0 && matches!(own.opcode, 0xC2 | 0xC3);
        at += own.length as u64;
    }
    if at < start + many {
        let _ = write!(told, "; not gone through: the last {}", start + many - at);
    }
    if !is_back {
        told += "; NO RETURN at the end: a byte too many or too few, or only a part of a function";
    }
    let read = blocks::Read::new(exe, start);
    let outside = read.lifter.read_by.keys().filter_map(|own| {
        let formula::Node::Load(address, _) = read.lifter.pool.node(*own) else { return None };
        read.lifter.pool.is_number(address).filter(|own| !(start..start + many).contains(own))
    });
    let outside: BTreeSet<String> = outside.map(|own| format!("{own:#x}")).collect();
    if !outside.is_empty() {
        let all: Vec<String> = outside.into_iter().collect();
        let _ = write!(told, "; it reads {}, which is not among these bytes", all.join(", "));
    }
    told + "\n"
}

/// The same question for each of the addresses.
fn each(
    exe: &Exe,
    options: &Options,
    one: impl Fn(&str) -> Result<String, String> + Sync,
) -> Result<String, String> {
    let notes = if options.out.is_some() { our_notes(options) } else { notes::Notes::default() };
    let head = |own: &str, _: &str| {
        address(own).map_or(String::new(), |own| many::function(exe, own, &notes))
    };
    many::told(&options.asked(TOGETHER), one, head)
}

/// The answer of a search in the archives; none if another one is wanted.
fn in_archives(options: &Options) -> Option<Result<String, String>> {
    let values: Vec<&Path> = options.values.iter().map(Path::new).collect();
    Some(match (options.what.as_str(), &values[..]) {
        ("index", [folder, out]) => archives::index(folder, out),
        ("census", [folder, out]) => archives::census(folder, out),
        ("lacks", [folder, out]) => lacks::write(folder, out),
        ("settings", [folder, rust, out, how @ ..]) if how.len() < 2 => {
            let is_told = how.first().is_some_and(|own| *own == Path::new("said"));
            options.open().and_then(|exe| {
                if options.game == "1800" {
                    map::load(&exe, &options.map_file(&options.path()?));
                }
                every::write(folder, &exe, rust, out, is_told)
            })
        }
        ("settings", _) => Err("wanted: the folder of a game, our folder rust, a file".into()),
        ("sweep", [what, folder, out]) => sweeps::write(&what.to_string_lossy(), folder, out),
        ("sweep", _) => Err("wanted: meshes, materials, cloth or effects, the folder of a game, a file".into()),
        ("lacks", _) => Err("wanted: the folder of a game and the file to write".into()),
        ("addresses", [sources, games @ ..]) if !games.is_empty() => proof::told(games, sources),
        ("apart", [how, file, games @ ..]) if *how == Path::new("save") && !games.is_empty() => {
            apart::save(file, games)
        }
        ("apart", [how, file, meant, games @ ..])
            if *how == Path::new("compare") && !games.is_empty() =>
        {
            apart::compare(file, meant, games)
        }
        ("apart", _) => {
            Err("wanted: save <file> <game> ... or compare <file> <meant> <game> ...".into())
        }
        ("crosscheck", [rust, out, games @ ..]) if !games.is_empty() => {
            crosscheck::told(rust, out, games, &[], installed)
        }
        ("where", [names, rust, games @ ..]) if !games.is_empty() => {
            let names = names.to_string_lossy();
            let names: Vec<String> = names.split(',').map(String::from).collect();
            crosscheck::told(rust, rust, games, &names, installed)
        }
        ("crosscheck" | "where", _) => {
            Err("wanted: <folder rust> <folder to write to> <game> ..., or <names> <folder rust> <game> ...".into())
        }
        ("addresses", _) => Err("wanted: the folder rust and those of the games".into()),
        ("index" | "census", _) => Err("wanted: the folder maindata and the file to write".into()),
        ("files", [folder, _, ..]) => {
            archives::files(folder, &options.values[1..], options.out.as_deref(), options.limit)
        }
        ("files", _) => Err("wanted: the folder maindata and parts of names".into()),
        _ => return None,
    })
}

fn offsets(values: &[String]) -> Result<Vec<i32>, String> {
    values
        .iter()
        .map(|value| {
            i32::try_from(whole(value)?).map_err(|_| format!("{value}: too far for a field"))
        })
        .collect()
}

fn field(offset: i32) -> String {
    let sign = if offset < 0 { "-" } else { "" };
    format!("[+{sign}{:#x}]", offset.unsigned_abs())
}

/// The functions, each with the places where it uses the fields.
fn functions(found: &BTreeMap<u64, Vec<fields::Use>>, options: &Options) -> String {
    let wanted =
        |start: &u64| options.span.is_none_or(|(first, last)| (first..last).contains(start));
    let found: Vec<_> = found.iter().filter(|(start, _)| wanted(start)).collect();
    let mut told = String::new();
    for (start, uses) in found.iter().take(options.limit) {
        let uses: Vec<String> = uses
            .iter()
            .take(12)
            .map(|one| format!("{}@{:#x}", field(one.offset), one.address))
            .collect();
        let _ = writeln!(told, "{start:#x}  {}", uses.join(" "));
    }
    let _ = write!(told, "{} functions", found.len());
    if found.len() > options.limit {
        let _ = write!(told, ", {} not shown (--limit)", found.len() - options.limit);
    }
    told.push('\n');
    told
}

fn global(lines: &mut Lines, options: &Options) -> Result<(), String> {
    let [pointer, offset, rest @ ..] = &options.values[..] else {
        return Err("wanted: the address of the global pointer and the offset".into());
    };
    let window = rest.first().map_or(Ok(400), |value| address(value))? as usize;
    let offset = offsets(std::slice::from_ref(offset))?[0];
    for (load, one) in fields::through_global(lines.exe, address(pointer)?, offset, window) {
        lines.add(
            one.address,
            &format!("{} {}, pointer loaded at {load:#x}", one.what, field(offset)),
        );
    }
    Ok(())
}

fn schema(exe: &Exe, options: &Options) -> Result<String, String> {
    let mut told = String::new();
    for value in &options.values {
        let wanted = address(value)?;
        let root = exe.owner(wanted);
        if exe.whole_function(root).is_empty() {
            return Err(format!("{value}: not in the code"));
        }
        let found = serializers::Schema::of(exe, root, options.depth, options.game == "117");
        let _ = writeln!(told, "{}", found.lines.join("\n"));
        let _ = writeln!(told, "{} classes, {} tags below {root:#x}", found.classes(), found.tags);
    }
    Ok(told)
}

fn save(path: &Path, text: &str) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)
            .map_err(|error| format!("{}: {error}", folder.display()))?;
    }
    std::fs::write(path, text).map_err(|error| format!("{}: {error}", path.display()))
}

/// The *most* kinds of files that most of the *tags* are in.
fn kinds<'a>(
    shipped: &serializers::Shipped,
    tags: impl Iterator<Item = &'a String>,
    most: usize,
) -> String {
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for kind in tags.filter_map(|tag| shipped.get(tag)).flatten() {
        *count.entry(kind).or_default() += 1;
    }
    let mut kinds: Vec<_> = count.into_iter().collect();
    kinds.sort_by_key(|&(_, times)| std::cmp::Reverse(times));
    kinds.iter().take(most).map(|&(kind, _)| kind).collect::<Vec<_>>().join(",")
}

fn first(tags: &BTreeSet<String>, count: usize) -> String {
    tags.iter().take(count).map(String::as_str).collect::<Vec<_>>().join(", ")
}

fn catalog(exe: &Exe, options: &Options) -> Result<String, String> {
    let [folder, tables @ ..] = &options.values[..] else { return Err(HELP.into()) };
    if tables.is_empty() {
        return Err("wanted: the folder to write to and tables of tags".into());
    }
    let shipped = serializers::shipped(tables)?;
    let all = serializers::catalog(exe, &shipped);
    let mut by_size: Vec<_> = all.iter().collect();
    by_size.sort_by_key(|(_, one)| std::cmp::Reverse(one.reads));
    let mut text =
        String::from("function\ttags\tdistinct\tfile_types\tparents\tchildren\tfirst_tags\n");
    for (function, one) in by_size {
        let _ = writeln!(
            text,
            "{function:#x}\t{}\t{}\t{}\t{}\t{}\t{}",
            one.reads,
            one.tags.len(),
            kinds(&shipped, one.tags.iter(), 4),
            one.parents,
            one.inside.len(),
            first(&one.tags, 12)
        );
    }
    save(&Path::new(folder).join("serializers.tsv"), &text)?;
    let mut roots: Vec<_> = all
        .iter()
        .filter(|(_, one)| one.parents == 0)
        .map(|(&root, _)| {
            let inside = serializers::tree(&all, root);
            let tags: BTreeSet<String> =
                inside.iter().flat_map(|one| all[one].tags.clone()).collect();
            (root, inside.len(), tags)
        })
        .collect();
    roots.sort_by_key(|(_, _, tags)| std::cmp::Reverse(tags.len()));
    let mut text = String::from("root\tserializers\tdistinct_tags\tfile_types\tfirst_tags\n");
    for (root, inside, tags) in &roots {
        let _ = writeln!(
            text,
            "{root:#x}\t{inside}\t{}\t{}\t{}",
            tags.len(),
            kinds(&shipped, tags.iter(), 5),
            first(tags, 15)
        );
    }
    save(&Path::new(folder).join("serializer-roots.tsv"), &text)?;
    // Functions that only call each other in a circle have no outermost one.
    let below: BTreeSet<u64> =
        roots.iter().flat_map(|(root, ..)| serializers::tree(&all, *root)).collect();
    Ok(format!(
        "{} functions, {} outermost ones, {} in circles below none -> {folder}\n",
        all.len(),
        roots.len(),
        all.len() - below.len()
    ))
}

fn tables(exe: &Exe, options: &Options) -> Result<String, String> {
    let [out, tables @ ..] = &options.values[..] else { return Err(HELP.into()) };
    if tables.is_empty() {
        return Err("wanted: the file to write and tables of tags".into());
    }
    let (found, wanted) = serializers::tables(exe, &serializers::shipped(tables)?);
    let mut text = String::from("table\tentries\treaders\tnames\n");
    for table in &found {
        let readers: Vec<String> =
            table.readers.iter().map(|(reader, _)| format!("{reader:#x}")).collect();
        let names: Vec<&str> = table.entries.iter().map(|(_, name)| name.as_str()).collect();
        let readers = if readers.is_empty() { "-".into() } else { readers.join(",") };
        let _ = writeln!(
            text,
            "{:#x}\t{}\t{readers}\t{}",
            table.entries[0].0,
            names.len(),
            names.join(", ")
        );
    }
    save(Path::new(out), &text)?;
    let held: BTreeSet<&String> =
        found.iter().flat_map(|one| &one.entries).map(|one| &one.1).collect();
    Ok(format!(
        "{wanted} names that no code takes by themselves, {} of them in {} tables, {} in \
                none -> {out}\n",
        held.len(),
        found.len(),
        wanted - held.len()
    ))
}

/// A table of the wanted tags, one line for each place in the code that takes their names.
fn tag(exe: &Exe, options: &Options) -> Result<String, String> {
    let mut wanted = Vec::new();
    for value in &options.values {
        match value.strip_prefix('@') {
            Some(path) => {
                let text =
                    std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
                wanted.extend(
                    text.lines().map(str::trim).filter(|line| !line.is_empty()).map(String::from),
                );
            }
            None => wanted.push(value.clone()),
        }
    }
    let (found, names) = takers::of_names(exe, options.game == "117", &wanted);
    let mut told = String::from("tag\tstring\tsite\tfunction\tregister\tfield\treader\tnote\n");
    for tag in &wanted {
        let Some(addresses) = names.get(tag) else {
            let _ = writeln!(told, "{tag}\t-\t-\t-\t-\t-\t-\tstring not in the exe");
            continue;
        };
        for one in found.iter().filter(|one| one.tag == *tag) {
            let call = one.reader.as_ref().and_then(|own| own.call);
            let _ = writeln!(
                told,
                "{tag}\t{:#x}\t{:#x}\t{:#x}\t{}\t{}\t{}\t{}",
                one.name,
                one.site,
                one.function,
                one.register,
                one.reader.as_ref().and_then(|own| own.field.as_deref()).unwrap_or("-"),
                call.map_or("-".into(), |call| format!("{call:#x}")),
                if one.is_loose { "not handed over in a record" } else { "" }
            );
        }
        if found.iter().all(|one| one.tag != *tag) {
            let all: Vec<String> = addresses.iter().map(|one| format!("{one:#x}")).collect();
            let _ =
                writeln!(told, "{tag}\t{}\t-\t-\t-\t-\t-\tstring present, no lea", all.join(","));
        }
    }
    Ok(told)
}

fn start(text: &str, letters: usize) -> String {
    text.chars().take(letters).collect()
}

fn refs(lines: &mut Lines, address: u64, name: &str) {
    for hit in lines.exe.find(&address.to_le_bytes(), false) {
        lines.add(hit, &format!("data -> {address:#x}"));
    }
    let scanned = code::code_refs(lines.exe, address);
    for (hit, kind) in &scanned {
        lines.add(*hit, format!("{kind} {address:#x} {}", start(name, 60)).trim_end());
    }
    // One line for an instruction, also where several functions own it, and none for one that
    // the scan has found: an older list still names long conditional jumps.
    let seen: BTreeSet<u64> = scanned.iter().map(|own| own.0).collect();
    let hits = carried::of(address).into_iter().map(|own| own.0);
    let hits: BTreeSet<u64> = hits.filter(|own| !seen.contains(own)).collect();
    for hit in hits {
        lines.add(hit, &format!("{CARRIED} {address:#x}"));
    }
}

fn fields(lines: &mut Lines, options: &Options) -> Result<(), String> {
    for value in &options.values {
        let offset = whole(value)?;
        let offset = i32::try_from(offset).map_err(|_| format!("{value}: too far"))?;
        if (-0x80..0x80).contains(&offset) {
            let span = options.span.ok_or(format!(
                "{value}: an offset below 0x80 is everywhere; say where with --in <first> <last>"
            ))?;
            for one in fields::named(lines.exe, offset, span) {
                lines.add(one.address, &format!("{} {}", one.what, field(offset)));
            }
            continue;
        }
        for (hit, kind) in code::field_uses(lines.exe, offset) {
            lines.add(hit, &format!("{kind} {}", field(offset)));
        }
    }
    Ok(())
}

fn floats(lines: &mut Lines, options: &Options) -> Result<(), String> {
    for value in &options.values {
        let parts = lines.exe.whole_function(address(value)?);
        if parts.is_empty() {
            return Err(format!("{value}: not in the code"));
        }
        for (low, high) in parts {
            for (hit, name, target, found) in code::floats(lines.exe, low, high) {
                lines.add(
                    hit,
                    &format!("{name} {target:#x} = {}", found.map(text::short).join(", ")),
                );
            }
        }
    }
    Ok(())
}

fn count(options: &Options) -> Result<Option<usize>, String> {
    options.values.get(1).map(|value| address(value).map(|count| count as usize)).transpose()
}

fn slots(exe: &Exe, options: &Options) -> Result<String, String> {
    let found = code::slots(exe, address(&options.values[0])?, count(options)?);
    let mut told = String::new();
    for (index, (target, jump)) in found.iter().enumerate() {
        let jump = jump.map_or(String::new(), |jump| format!(" -> {jump:#x}"));
        let _ = writeln!(told, "{index:3}  +{:#x}  {target:#x}{jump}", index * 8);
    }
    let _ = writeln!(told, "{} slots", found.len());
    Ok(told)
}

/// The first *most* of the functions, with where a bare jump goes on.
fn listed(exe: &Exe, all: &[u64], most: usize) -> String {
    let one = |own: &u64| match exe.jump(*own) {
        Some(there) => format!("{own:#x} -> {there:#x}"),
        None => format!("{own:#x}"),
    };
    let own: Vec<String> = all.iter().take(most).map(one).collect();
    let more = all.len().saturating_sub(most);
    own.join(", ") + &if more > 0 { format!(" and {more} more") } else { String::new() }
}

/// Tables of functions by their address, or those that a function names.
fn class(exe: &Exe, options: &Options) -> Result<String, String> {
    let all = classes::all(exe);
    let mut told = String::new();
    for value in &options.values {
        let wanted = address(value)?;
        if exe.in_code(wanted) {
            let function = exe.owner(wanted);
            let named: Vec<_> = all
                .iter()
                .filter(|own| own.named.iter().any(|at| exe.owner(*at) == function))
                .collect();
            let _ = writeln!(told, "{function:#x} names {} tables", named.len());
            for table in named.iter().take(options.limit) {
                let slots = listed(exe, &table.slots, 4);
                let _ = writeln!(
                    told,
                    "  {:#x}  {} functions: {slots}",
                    table.address,
                    table.slots.len()
                );
            }
            let is_it = |own: u64| own == function || exe.jump(own) == Some(function);
            let places: Vec<(u64, usize)> = all
                .iter()
                .flat_map(|own| {
                    own.slots.iter().enumerate().map(|(slot, at)| (own.address, slot, *at))
                })
                .filter(|own| is_it(own.2))
                .map(|own| (own.0, own.1))
                .collect();
            let _ = writeln!(told, "  and stands in {} tables", places.len());
            for (table, slot) in places.iter().take(options.limit) {
                let _ = writeln!(told, "  {table:#x}  slot {slot} (+{:#x})", 8 * slot);
            }
            continue;
        }
        // One that lies in the middle of a table means that table.
        let near = all.partition_point(|own| own.address <= wanted);
        let table = near.checked_sub(1).map(|at| &all[at]);
        let is_inside = |own: &&classes::Table| wanted < own.address + 8 * own.slots.len() as u64;
        let table = table.filter(is_inside).ok_or(format!("{value}: no table that code names"))?;
        let slot = (wanted - table.address) / 8;
        let is_first = if slot > 0 { format!(" ({value} is slot {slot})") } else { String::new() };
        let _ = writeln!(told, "{:#x}  {} functions{is_first}", table.address, table.slots.len());
        let mut makers: Vec<u64> = table.named.iter().map(|own| exe.owner(*own)).collect();
        makers.dedup();
        let _ = writeln!(told, "  named by {}", listed(exe, &makers, 8));
        for (slot, own) in table.slots.iter().enumerate().take(options.limit) {
            let _ = writeln!(told, "  {slot:3}  +{:#x}  {}", 8 * slot, listed(exe, &[*own], 1));
        }
        let family = classes::family(&all, table);
        let _ = writeln!(told, "  {} tables like it (same functions of all)", family.len());
        for (other, same) in family.iter().take(options.limit / 3) {
            let makers: Vec<u64> = other.named.iter().map(|own| exe.owner(*own)).collect();
            let (count, makers) = (other.slots.len(), listed(exe, &makers, 2));
            let _ =
                writeln!(told, "    {:#x}  {same} of {count}, named by {makers}", other.address);
        }
    }
    Ok(told)
}

fn differ(exe: &Exe, options: &Options) -> Result<String, String> {
    let all = classes::all(exe);
    let one = |value: &String| {
        let wanted = address(value)?;
        let found = all.iter().find(|own| own.address == wanted);
        found.ok_or(format!(
            "{value}: no table of functions that code names. Wanted: the addresses of two or more of them, as \
             `class <address of a function>` tells the tables that a function is in"
        ))
    };
    let tables = options.values.iter().map(one).collect::<Result<Vec<_>, String>>()?;
    let rows = classes::differing(&tables);
    let mut told = String::new();
    for (slot, own) in &rows {
        let own: Vec<String> = own.iter().map(|own| listed(exe, &[*own], 1)).collect();
        let _ = writeln!(told, "{slot:3}  +{:#x}  {}", 8 * slot, own.join("  "));
    }
    let sizes: Vec<String> = tables.iter().map(|own| own.slots.len().to_string()).collect();
    let _ = writeln!(told, "{} slots differ; the tables have {}", rows.len(), sizes.join(", "));
    Ok(told)
}

/// Where numbers stand as constants, and the code that takes them.
fn number(exe: &Exe, options: &Options) -> Result<String, String> {
    let mut told = String::new();
    let is_wanted = |at: u64| options.span.is_none_or(|(first, last)| (first..last).contains(&at));
    for value in &options.values {
        let wanted = numbers::Wanted::of(value)?;
        let places = wanted.places(exe);
        let uses = leads::uses(exe, &places.iter().map(|own| own.address).collect());
        let uses: Vec<_> = uses.into_iter().filter(|own| is_wanted(own.0)).collect();
        let _ = writeln!(told, "{value}: {} places in the data, {} uses", places.len(), uses.len());
        let mut left = options.limit;
        for own in &places {
            let users: Vec<u64> =
                uses.iter().filter(|one| one.1 == own.address).map(|one| one.0).collect();
            if users.is_empty() {
                continue; // four bytes of something else, mostly
            }
            let kind = if own.is_double { "double" } else { "float" };
            let _ =
                writeln!(told, "  {:#x} {kind} {}, {} uses", own.address, own.value, users.len());
            for at in users.iter().take(left) {
                let _ = writeln!(told, "    {at:#x} in {:#x}", exe.owner(*at));
            }
            left = left.saturating_sub(users.len());
        }
        let held = takers::of_number(exe, wanted.bits(), options.span);
        for (at, function, done) in held.iter().take(left) {
            let _ = writeln!(told, "  {done} by an instruction at {at:#x} in {function:#x}");
        }
        if uses.len() + held.len() > options.limit {
            let _ = writeln!(told, "  not all are shown (--limit)");
        }
    }
    Ok(told)
}

fn bytes(exe: &Exe, options: &Options) -> Result<String, String> {
    let first = address(&options.values[0])?;
    let at = exe.offset(first).ok_or(format!("{first:#x}: not in the file"))?;
    let end = (at + count(options)?.unwrap_or(64)).min(exe.data.len());
    let mut told = String::new();
    for (row, line) in exe.data[at..end].chunks(16).enumerate() {
        let hex: Vec<String> = line.iter().map(|byte| format!("{byte:02x}")).collect();
        let plain: String = line
            .iter()
            .map(|&byte| if (0x20..0x7F).contains(&byte) { char::from(byte) } else { '.' })
            .collect();
        let _ = writeln!(told, "{:#x}  {:47}  {plain}", first + 16 * row as u64, hex.join(" "));
    }
    Ok(told)
}

fn sections(exe: &Exe) -> String {
    let mut told = format!("base {:#x}\n", exe.base);
    for one in &exe.sections {
        let kind = match (one.is_code, one.is_writable) {
            (true, _) => "code",
            (false, true) => "data",
            (false, false) => "read only",
        };
        let _ = writeln!(
            told,
            "{:8}  {:#x} to {:#x}  at {:#x} in the file  {kind}",
            one.name,
            one.start,
            one.start + one.size as u64,
            one.offset
        );
    }
    told
}

#[test]
fn help_and_version_are_standalone_questions() {
    for option in ["--help", "-h", "--version"] {
        let answer = run(vec![option.into()]).unwrap();
        if option == "--version" {
            assert_eq!(answer, format!("anno_research {}\n", env!("CARGO_PKG_VERSION")));
        } else {
            assert_eq!(answer, HELP);
        }
        assert!(run(vec![option.into(), "extra".into()]).is_err());
    }
}

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(told) => {
            print!("{told}");
            ExitCode::SUCCESS
        }
        Err(problem) => {
            // On the same way as the answers, so that it is seen also where the other one is thrown away.
            println!("NO ANSWER: {}", problem.trim_end());
            ExitCode::from(2)
        }
    }
}
