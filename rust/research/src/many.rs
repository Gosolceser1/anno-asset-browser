//! Many questions in one start of the tool: values from a file's lines, several answers at once, each answer into a file
//! of its own with one line that tells what is in it.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use crate::decode::Code;
use crate::exe::Exe;
use crate::flow;
use crate::notes::{self, Notes};

/// The *values*, with the first word of each line of a file in place of `@<file>`.
pub fn values(values: Vec<String>) -> Result<Vec<String>, String> {
    let mut all = Vec::new();
    for own in values {
        let Some(file) = own.strip_prefix('@') else {
            all.push(own);
            continue;
        };
        let text = std::fs::read_to_string(file).map_err(|why| format!("{file}: {why}"))?;
        let words = text.lines().filter_map(|own| own.split_whitespace().next());
        all.extend(words.filter(|own| !own.starts_with('#')).map(str::to_owned));
    }
    Ok(all)
}

/// What is asked, and where the answers go.
pub struct Asked<'a> {
    pub game: &'a str,
    pub what: &'a str,
    pub values: &'a [String],
    /// A folder; none: all answers behind one another.
    pub out: Option<&'a Path>,
    pub at_once: usize,
}

/// The answers of *one* to all values. One that fails says so in its place; only when all fail, the whole does.
pub fn told(
    asked: &Asked,
    one: impl Fn(&str) -> Result<String, String> + Sync,
    head: impl Fn(&str, &str) -> String,
) -> Result<String, String> {
    // Who is done takes the next: one long function does not hold up those behind it.
    let (next, found) = (AtomicUsize::new(0), Mutex::new(BTreeMap::new()));
    thread::scope(|scope| {
        for _ in 0..asked.at_once.min(asked.values.len()) {
            scope.spawn(|| {
                while let Some((at, own)) = {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    asked.values.get(at).map(|own| (at, own))
                } {
                    let answer = one(own);
                    found.lock().expect("the answers").insert(at, answer);
                }
            });
        }
    });
    let answers: Vec<Result<String, String>> =
        found.into_inner().expect("the answers").into_values().collect();
    if let Some(Err(why)) = answers.iter().all(Result::is_err).then(|| answers.first()).flatten() {
        return Err(why.clone());
    }
    if let Some(folder) = asked.out {
        std::fs::create_dir_all(folder).map_err(|why| format!("{}: {why}", folder.display()))?;
    }
    let mut told = String::new();
    for (value, answer) in asked.values.iter().zip(answers) {
        match (answer, asked.out) {
            (Err(why), _) => {
                let _ = writeln!(told, "{value}: {why}");
            }
            (Ok(answer), None) => told += &answer,
            (Ok(answer), Some(folder)) => {
                let plain = |own: char| if own.is_ascii_alphanumeric() { own } else { '_' };
                let name: String = value.chars().map(plain).collect();
                let file = folder.join(format!("{}_{}_{name}.txt", asked.game, asked.what));
                std::fs::write(&file, &answer)
                    .map_err(|why| format!("{}: {why}", file.display()))?;
                let count = answer.lines().count();
                let head = head(value, &answer);
                let _ = writeln!(told, "{value}: {head}{count} lines in {}", file.display());
            }
        }
    }
    Ok(told)
}

/// What there is of the function around *address*: size, name, how many calls and texts.
pub fn function(exe: &Exe, address: u64, notes: &Notes) -> String {
    let start = exe.owner(address);
    let size: u64 = exe.whole_function(start).iter().map(|own| own.1 - own.0).sum();
    let code = flow::instructions(exe, start);
    let is_call =
        |own: &Code| own.map == 0 && (own.opcode == 0xE8 || own.opcode == 0xFF && own.reg & 7 == 2);
    let calls = code.iter().filter(|own| is_call(&own.1)).count();
    let texts: BTreeSet<String> = notes::texts(exe, &code).into_iter().collect();
    let name = notes.of(start).map(str::to_owned).or_else(|| notes::names_itself(exe, start));
    let name = name.map_or(String::new(), |own| format!("{own}; "));
    format!("{start:#x}, {size} bytes, {calls} calls, {} texts; {name}", texts.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_that_fails_does_not_stop_the_others() {
        let values = ["a", "bad", "c"].map(String::from);
        let asked = Asked { game: "1800", what: "short", values: &values, out: None, at_once: 2 };
        let one =
            |own: &str| if own == "bad" { Err("no code".into()) } else { Ok(format!("{own}\n")) };
        let none = |_: &str, _: &str| String::new();
        assert_eq!(told(&asked, one, none).unwrap(), "a\nbad: no code\nc\n");
        assert!(told(&asked, |_| Err("nothing".into()), none).is_err());
    }
}
