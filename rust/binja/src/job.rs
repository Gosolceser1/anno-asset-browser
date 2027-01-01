//! A job: which exe, which question, what is told with it, and where the answer goes.
use crate::core::*;
use crate::view::{Exe, Func, text};
use crate::{changes, classes, code, names, state, types, values};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The questions as the program shows them.
pub const USAGE: &str = "\
bn [game=117|1800] [wait=SECONDS] [out=FILE] [background] QUESTION ...

An ADDRESS is a 0x number or the name of a function. SPANS are 0x1-0x2,0x3 (functions that start there).
Options are given as name=value. Without game= the only open exe is asked.

  views                          the open files (asks nothing else)
  status                         the file, its analysis and the free memory
  sections                       sections and segments, and those whose label does not fit
  skipped                        functions that the analysis left out, with the reason
  count                          how many functions have names, and of what kind
  show ADDRESS                   go there in the window

  text ADDRESS... [level=rust|hlil|mlil|ssa|llil|disasm] [find=WORDS] [around=0]
                                 a function, whole; with find only the lines that have the words
  find WORDS in=SPANS|all [level=disasm]
                                 lines with the words in many functions
  together WORDS... in=SPANS|all functions whose instructions have all of the words, each at any place
  refs ADDRESS...                code and data that refer to it, and tables that hold it
  pointers ADDRESS...            jumps, calls and stored pointers found in the bytes, where refs shows nothing
  callers ADDRESS [depth=1]      who calls it, as a tree
  callees ADDRESS [depth=1]      whom it calls, as a tree
  functions in=SPANS|all         start, size, name and type
  switch CASES in=SPANS|all      functions that choose between so many cases by a table of jumps

  args ADDRESS [only=N]          what every call hands over
  value ADDRESS                  where the values of the instruction there come from, and when it runs
  field OFFSET... in=SPANS|all|of=ADDRESS [depth=1] [writes=1]
                                 reads and writes at an offset; of= looks around one function
  flag MASK in=SPANS|all [at=OFFSET]
                                 where the bits are set
  typed STRUCTURE [OFFSET...]    who uses a field, in code that has the structure as a type
  strings WORDS [exact=1]        texts with the words, and the functions that use them
  texts ADDRESS                  the texts that a function uses
  names WORDS                    functions and data with the words in the name

  table ADDRESS...               the functions of a table and its class
  tables ADDRESS...              the tables that hold a function
  classes WORDS                  classes by the names in the exe, with their tables
  through TABLE...               calls that the functions of a table make through their own object

  settings [WORDS]               settings of Binary Ninja

These change the database. Without `apply` they only say what they would do.
  save [least=18]                save, or make the database next to the exe; gives up when memory gets short
  name FILE [apply]              names from a table: address, name
  name-from-texts [apply]        names from the functions' own names in the exe
  name-from-classes [apply]      names of table functions from the class
  types FILE [apply]             structures of a C header; a function called at_ADDRESS there gives that one its type
  comment ADDRESS WORDS [apply]
  label SECTION [apply]          mark a section that can be written as data
  set KEY JSON [apply]           a setting of Binary Ninja
  continue [apply]               let a held analysis go on";

pub fn folder() -> PathBuf {
    std::env::temp_dir().join("anno-rda-extract").join("bn")
}

/// One entry of the queue: the number of the job, the folder with the exes, `background` where it is one, then the
/// words of the question.
pub fn written(id: &str, game: &str, tools: &Path, background: bool, words: &[String]) -> String {
    let tools = tools.display();
    let mut lines = format!("id {id}\ngame {game}\ntools {tools}\n");
    if background {
        lines.push_str("background\n");
    }
    for word in words {
        lines.push_str(&format!("word {}\n", word.replace('\\', "\\\\").replace('\n', "\\n")));
    }
    lines
}

fn unwritten(line: &str) -> String {
    let mut own = String::new();
    let mut letters = line.chars();
    while let Some(letter) = letters.next() {
        own.push(match letter {
            '\\' => match letters.next() {
                Some('n') => '\n',
                Some(other) => other,
                None => '\\',
            },
            other => other,
        });
    }
    own
}

/// What a question gets: the exe, the words behind it, and the task that the window shows.
pub struct Ask {
    pub exe: Exe,
    pub plain: Vec<String>,
    options: BTreeMap<String, String>,
    pub apply: bool,
    task: *mut Task,
}

pub type Answer = Result<String, String>;

pub fn number(words: &str) -> Result<u64, String> {
    let read = match words.strip_prefix("0x") {
        Some(hexadecimal) => u64::from_str_radix(hexadecimal, 16),
        None => words.parse(),
    };
    read.map_err(|_| format!("{words}: not a number"))
}

impl Ask {
    pub fn option(&self, name: &str) -> Option<&str> {
        self.options.get(name).map(String::as_str)
    }

    pub fn count(&self, name: &str, otherwise: u64) -> Result<u64, String> {
        self.option(name).map_or(Ok(otherwise), number)
    }

    pub fn first(&self, what: &str) -> Result<&str, String> {
        self.plain.first().map(String::as_str).ok_or_else(|| format!("{what} is missing"))
    }

    /// The words behind the question, which must be there.
    pub fn each(&self, what: &str) -> Result<&[String], String> {
        self.first(what)?;
        Ok(&self.plain)
    }

    pub fn address(&self, words: &str) -> Result<u64, String> {
        number(words).or_else(|_| self.function(words).map(|one| one.start()))
    }

    pub fn function(&self, words: &str) -> Result<Func, String> {
        if let Ok(at) = number(words) {
            return self.exe.holding(at).ok_or_else(|| format!("no function has {at:#x}"));
        }
        let mut found: Vec<Func> =
            self.exe.functions().into_iter().filter(|one| one.name() == words).collect();
        match found.len() {
            1 => Ok(found.remove(0)),
            count => Err(format!("{words}: {count} functions have this name")),
        }
    }

    pub fn tell(&self, words: &str) -> Result<(), String> {
        // SAFETY: the task is alive as long as the job (`run` frees it at the end), and the text outlives the call.
        unsafe {
            BNSetBackgroundTaskProgressText(self.task, text(words).as_ptr());
            if BNIsBackgroundTaskCancelled(self.task) {
                Err("stopped in Binary Ninja".to_string())
            } else {
                Ok(())
            }
        }
    }

    /// The functions that `in=` or `all` names. A question about all of them is never asked by accident: Binary
    /// Ninja keeps what it makes for each, and memory runs out.
    pub fn functions(&self) -> Result<Vec<Func>, String> {
        let words = match (self.option("in"), self.option("all")) {
            (Some(words), _) => words,
            (None, Some(_)) => return Ok(self.exe.functions()),
            _ => return Err("say in=SPANS or all".to_string()),
        };
        let mut spans = Vec::new();
        for part in words.split(',') {
            let (first, last) =
                part.split_once('-').map_or((part, None), |(first, last)| (first, Some(last)));
            let first = number(first)?;
            spans.push((first, last.map_or(Ok(first + 1), number)?));
        }
        let mut found = self.exe.functions();
        found.retain(|one| spans.iter().any(|&(first, last)| (first..last).contains(&one.start())));
        Ok(found)
    }

    /// Ask about each function, with the progress in the window. It can be stopped there.
    pub fn over(
        &self,
        functions: &[Func],
        mut ask: impl FnMut(&Func) -> Result<(), String>,
    ) -> Result<(), String> {
        for (at, function) in functions.iter().enumerate() {
            if at % 256 == 0 {
                self.tell(&format!("{at} of {} functions", functions.len()))?;
                let free = state::memory().0;
                if free < 3.0 {
                    return Err(format!(
                        "stopped at {at} of {} functions: {free:.1} GB free",
                        functions.len()
                    ));
                }
            }
            ask(function)?;
        }
        Ok(())
    }
}

/// Is the file at *path* one of the folder *tools*, where the exes of this project lie? Nothing else is ever asked.
fn inside(path: &str, tools: &Path) -> bool {
    let whole = |path: &Path| std::fs::canonicalize(path).ok();
    match (whole(Path::new(path)), whole(tools)) {
        (Some(file), Some(tools)) => file.parent() == Some(&tools),
        _ => false,
    }
}

fn choose(views: &[*mut View], game: &str, tools: &Path) -> Result<Exe, String> {
    let all: Vec<Exe> =
        views.iter().map(|&raw| Exe { raw }).filter(|one| one.kind() != "Raw").collect();
    let own: Vec<&Exe> = all
        .iter()
        .filter(|one| {
            inside(&one.path(), tools) && (game.is_empty() || one.game() == format!("Anno{game}"))
        })
        .collect();
    match own.as_slice() {
        [one] => Ok(**one),
        [] => Err(format!(
            "NOT OPEN: no exe of {}{}. Open: {}",
            tools.display(),
            if game.is_empty() { String::new() } else { format!(" for {game}") },
            all.iter().map(Exe::path).collect::<Vec<_>>().join(", ")
        )),
        several => Err(format!("{} are open: say game=117 or game=1800", several.len())),
    }
}

fn answer(
    views: &[*mut View],
    game: &str,
    tools: &str,
    words: &[String],
    task: *mut Task,
) -> Answer {
    let (question, rest) = words.split_first().ok_or("no question")?;
    if question == "views" {
        let open = views.iter().map(|&raw| Exe { raw });
        return Ok(open
            .map(|one| format!("{}\t{}", one.kind(), one.path()))
            .collect::<Vec<_>>()
            .join("\n"));
    }
    if tools.is_empty() {
        return Err(
            "bn.exe is older than anno_binja.dll: take both from the same build".to_string()
        );
    }
    let mut ask = Ask {
        exe: choose(views, game, Path::new(tools))?,
        plain: Vec::new(),
        options: BTreeMap::new(),
        apply: false,
        task,
    };
    const OPTIONS: [&str; 13] = [
        "level", "find", "around", "in", "depth", "only", "of", "writes", "at", "exact", "least",
        "limit", "all",
    ];
    for word in rest {
        match word.split_once('=') {
            Some((name, value)) if OPTIONS.contains(&name) => {
                ask.options.insert(name.to_string(), value.to_string());
            }
            _ if word == "all" => {
                ask.options.insert(word.clone(), String::new());
            }
            _ if word == "apply" => ask.apply = true,
            _ => ask.plain.push(word.clone()),
        }
    }
    let ask = &ask;
    match question.as_str() {
        "status" => state::status(ask),
        "sections" => state::sections(ask),
        "skipped" => state::skipped(ask),
        "count" => state::count(ask),
        "show" => state::show(ask),
        "settings" => state::settings(ask),
        "text" => code::text(ask),
        "find" => code::find(ask),
        "together" => code::together(ask),
        "typed" => types::typed(ask),
        "types" => types::types(ask),
        "refs" => code::refs(ask),
        "pointers" => code::pointers(ask),
        "callers" => code::callers(ask),
        "callees" => code::callees(ask),
        "functions" => code::functions(ask),
        "switch" => code::switch(ask),
        "args" => values::args(ask),
        "value" => values::value(ask),
        "field" => values::field(ask),
        "flag" => values::flag(ask),
        "strings" => names::strings(ask),
        "texts" => names::texts(ask),
        "names" => names::names(ask),
        "table" => classes::table(ask),
        "tables" => classes::tables(ask),
        "classes" => classes::classes(ask),
        "through" => classes::through(ask),
        "save" => changes::save(ask),
        "name" => changes::name(ask),
        "name-from-texts" => changes::name_from_texts(ask),
        "name-from-classes" => changes::name_from_classes(ask),
        "comment" => changes::comment(ask),
        "label" => changes::label(ask),
        "set" => changes::set(ask),
        "continue" => changes::go_on(ask),
        other => Err(format!("{other}: no such question\n\n{USAGE}")),
    }
}

/// Answer one job. An error, also one of this program, is an answer too: Binary Ninja must go on.
///
/// # Safety
/// Each of the *views* is one of Binary Ninja's, and the caller owns a reference of it until this returns.
pub unsafe fn run(views: &[*mut View], job: &str) {
    let (mut id, mut game, mut tools, mut words) = ("", "", "", Vec::new());
    for line in job.lines() {
        match line.split_once(' ') {
            Some(("id", rest)) => id = rest,
            Some(("game", rest)) => game = rest,
            Some(("tools", rest)) => tools = rest,
            Some(("word", rest)) => words.push(unwritten(rest)),
            _ => {}
        }
    }
    // The id becomes the name of a file.
    if id.is_empty() || !id.chars().all(|letter| letter.is_ascii_alphanumeric() || letter == '-') {
        return;
    }
    // SAFETY: nothing of ours is handed over but a text that ends with a 0, if any; the answer is
    // freed below.
    let version = unsafe { BNGetCurrentCoreABIVersion() };
    let said = if version != INTERFACE {
        Err(format!(
            "this Binary Ninja has interface {version}, these questions were written for {INTERFACE}"
        ))
    } else {
        let title = text(&format!("Anno: {}", words.join(" ")));
        // SAFETY: the title ends with a 0 and outlives the call; the task is freed below.
        let task = unsafe { BNBeginBackgroundTask(title.as_ptr(), true) };
        let said = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            answer(views, game, tools, &words, task)
        }))
        .unwrap_or_else(|error| {
            let words = error.downcast_ref::<String>().cloned();
            let words = words.or_else(|| error.downcast_ref::<&str>().map(|one| one.to_string()));
            Err(format!("an error in anno_binja: {}", words.unwrap_or_default()))
        });
        // SAFETY: the task of above; the job that used it has ended, also when it panicked.
        unsafe {
            BNFinishBackgroundTask(task);
            BNFreeBackgroundTask(task);
        }
        said
    };
    let folder = folder().join("answers");
    let _ = std::fs::create_dir_all(&folder);
    let half = folder.join(format!("{id}.half"));
    let whole = match said {
        Ok(words) => format!("OK\n{words}\n"),
        Err(words) => format!("ERROR\n{words}\n"),
    };
    // Renamed when it is whole, so that nobody reads a half answer.
    if std::fs::write(&half, whole).is_ok() {
        let _ = std::fs::rename(&half, folder.join(format!("{id}.txt")));
    }
}

#[cfg(test)]
mod tests {
    use super::{inside, number, unwritten, written};
    use std::path::Path;

    #[test]
    fn a_word_comes_back_as_it_was() {
        for word in ["C:\\new\\table.tsv", "two\nlines", "\\", "0x1-0x2"] {
            let job = written("a-1", "117", Path::new("C:/the tools"), true, &[word.to_string()]);
            let line = job.lines().find_map(|line| line.strip_prefix("word ")).unwrap();
            assert_eq!(unwritten(line), word);
            assert!(job.lines().any(|line| line == "background"));
            assert!(job.lines().any(|line| line == "tools C:/the tools"));
        }
    }

    #[test]
    fn numbers_are_decimal_or_hexadecimal() {
        assert_eq!(number("0x140001000"), Ok(0x1_4000_1000));
        assert_eq!(number("25"), Ok(25));
        assert!(number("sub_140001000").is_err());
    }

    #[test]
    fn other_folders_are_refused() {
        let own = std::env::current_exe().unwrap();
        let (own, here) = (own.to_str().unwrap(), own.parent().unwrap());
        assert!(inside(own, here));
        assert!(!inside(own, here.parent().unwrap()), "only the folder itself");
        assert!(!inside("C:/Windows/explorer.exe", here));
        assert!(!inside("not/there.exe", here));
        assert!(!inside(own, Path::new("not/there")));
    }
}
