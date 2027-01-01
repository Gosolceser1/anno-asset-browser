//! Math by its name: the C library's functions in an exe have no names, so each is called with fixed numbers and known by
//! what it gives back. What is found is kept in a file beside the exe's other ones, with the numbers that showed it.
//! The constants of math have names here too.
use std::collections::{BTreeMap, HashMap};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

use crate::exe::Exe;
use crate::text::short;

static MATH: OnceLock<Math> = OnceLock::new();
const FORM: &str = "2"; // goes up when functions are tried another way: what is kept is asked anew then
const NEAR: f64 = 4e-6; // how far a result may be off, as a share of it: one of theirs is rounded another way
/// What a function is called with first: what each of them takes. Outside of that the C library's ask for the running
/// game, which ends the trial.
const ONES: [f32; 5] = [0.3, 0.7, 1.0, 0.55, 0.12];
const PAIRS: [[f32; 2]; 4] = [[1.0, 0.5], [2.5, 3.0], [5.5, 2.0], [0.3, 1.2]];
/// Then, for the one that it seems to be, with more of what that one takes.
const ABOVE: &[f32] = &[2.5, 10.75, 9.0];
const BELOW: &[f32] = &[-0.7];
const ALL: &[f32] = &[2.5, -0.7, -2.3, 10.75];
const SIGNS: &[[f32; 2]] = &[[-7.0, TAU], [0.3, -1.2], [0.0, 1.0]];

type OfOne = (&'static str, fn(f64) -> f64);
type OfTwo = (&'static str, fn(f64, f64) -> f64);
const OF_ONE: [OfOne; 19] = [
    ("sqrt", f64::sqrt),
    ("sin", f64::sin),
    ("cos", f64::cos),
    ("tan", f64::tan),
    ("asin", f64::asin),
    ("acos", f64::acos),
    ("atan", f64::atan),
    ("exp", f64::exp),
    ("exp2", f64::exp2),
    ("log", f64::ln),
    ("log10", f64::log10),
    ("log2", f64::log2),
    ("sinh", f64::sinh),
    ("cosh", f64::cosh),
    ("tanh", f64::tanh),
    ("floor", f64::floor),
    ("ceil", f64::ceil),
    ("round", f64::round),
    ("trunc", f64::trunc),
];
const OF_TWO: [OfTwo; 4] = [
    ("atan2", f64::atan2), // y, x
    ("fmod", |one, two| one % two),
    ("pow", f64::powf),
    ("hypot", f64::hypot),
];

/// `(2π)` and the like for a number that is exactly that one; a number that says it by itself gets none.
pub fn constant(value: f32) -> Option<&'static str> {
    let all = [
        (TAU, "2π"),
        (PI, "π"),
        (FRAC_PI_2, "π/2"),
        (FRAC_PI_4, "π/4"),
        (PI / 180.0, "π/180"),
        (180.0 / PI, "180/π"),
        (1.0 / PI, "1/π"),
        (1.0 / TAU, "1/2π"),
        (1.0 / 60.0, "1/60"),
        (1.0 / 1000.0, "1/1000"),
        (1.0 / 255.0, "1/255"),
        (std::f32::consts::SQRT_2, "√2"),
    ];
    all.iter().find(|own| own.0.to_bits() == value.abs().to_bits()).map(|own| own.1)
}

/// A number with its name behind: `6.28318548 (2π)`.
pub fn told(value: f32) -> String {
    let sign = if value < 0.0 { "-" } else { "" };
    constant(value).map_or(short(value), |own| format!("{} ({sign}{own})", short(value)))
}

fn is_near(own: f64, theirs: f64) -> bool {
    own.is_nan() && theirs.is_nan() || own == theirs || (own - theirs).abs() <= NEAR * own.abs()
}

/// What a function is that gives such numbers back: its name and two of the numbers that show it. *call*: with two numbers.
pub fn known(call: &mut dyn FnMut(f64, f64) -> f64) -> Option<(&'static str, String)> {
    let mut proof = String::new();
    let mut is_one = |own: fn(f64) -> f64, x: f32| {
        let back = call(x.into(), 0.123);
        let _ = write!(proof, "{} gives {}, ", short(x), short(back as f32));
        is_near(own(x.into()), back)
    };
    // Each is called once more for each name; they are few, and it is over in no time.
    for (name, own) in OF_ONE {
        let more = match name {
            "sqrt" | "log" | "log2" | "log10" => ABOVE,
            "asin" | "acos" => BELOW,
            _ => ALL,
        };
        if ONES.iter().all(|x| is_one(own, *x)) && more.iter().all(|x| is_one(own, *x)) {
            return Some((name, last(&proof, ONES.len() + more.len())));
        }
    }
    proof.clear();
    let mut is_two = |own: fn(f64, f64) -> f64, [x, y]: [f32; 2]| {
        let back = call(x.into(), y.into());
        let _ = write!(proof, "({}; {}) gives {}, ", short(x), short(y), short(back as f32));
        is_near(own(x.into(), y.into()), back)
    };
    for (name, own) in OF_TWO {
        let more = if name == "pow" { &[] } else { SIGNS };
        if PAIRS.iter().all(|own_| is_two(own, *own_)) && more.iter().all(|own_| is_two(own, *own_))
        {
            return Some((name, last(&proof, PAIRS.len() + more.len())));
        }
    }
    None
}

/// The last *many* of the calls.
fn last(proof: &str, many: usize) -> String {
    let all: Vec<&str> = proof.trim_end_matches(", ").split(", ").collect();
    all[all.len().saturating_sub(many)..].join(", ")
}

/// What is known of an exe's functions: a name, or that it is none of these.
pub struct Math {
    file: PathBuf,
    exe: PathBuf,
    build: String,
    /// Whether the exe's code may be called to find out.
    runs: bool,
    all: Mutex<BTreeMap<u64, (String, String)>>,
}

/// *file*: where it is kept. *runs*: false: only what stands there already.
pub fn load(exe: &Exe, path: &Path, file: PathBuf, runs: bool) {
    let build = format!("{FORM} {}", crate::map::build(exe));
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let mut lines = text.lines();
    let is_ours = lines.next().is_some_and(|own| own.strip_prefix("math\t") == Some(&build));
    let line = |own: &str| {
        let mut own = own.split('\t');
        let at = u64::from_str_radix(own.next()?, 16).ok()?;
        Some((at, (own.next()?.to_string(), own.next()?.to_string())))
    };
    let all = if is_ours { lines.filter_map(line).collect() } else { BTreeMap::new() };
    let _ = MATH.set(Math { file, exe: path.into(), build, runs, all: Mutex::new(all) });
}

/// For a test: these names and no others.
#[cfg(test)]
pub fn given(names: &[(u64, &str)]) {
    let all = names.iter().map(|own| (own.0, (own.1.to_string(), String::new()))).collect();
    let (file, exe, build) = (PathBuf::new(), PathBuf::new(), String::new());
    let _ = MATH.set(Math { file, exe, build, runs: false, all: Mutex::new(all) });
}

/// The names of those of the functions that are math.
pub fn names(wanted: &[u64]) -> HashMap<u64, String> {
    let Some(own) = MATH.get() else { return HashMap::new() };
    let Ok(mut all) = own.all.lock() else { return HashMap::new() };
    let mut left: Vec<u64> = wanted.iter().copied().filter(|one| !all.contains_key(one)).collect();
    left.sort_unstable();
    left.dedup();
    if own.runs && !left.is_empty() {
        while !left.is_empty() {
            let Some(found) = own.tried(&left) else { break };
            // The one behind the last that answered ended the program that tried it.
            let many = found.len();
            all.extend(found);
            if many < left.len() {
                all.insert(left[many], ("-".into(), String::new()));
            }
            left.drain(..(many + 1).min(left.len()));
        }
        own.keep(&all);
    }
    let name = |at: &u64| Some((*at, all.get(at).filter(|own| own.0 != "-")?.0.clone()));
    wanted.iter().filter_map(name).collect()
}

impl Math {
    /// In a program of its own, as some of them end it.
    fn tried(&self, left: &[u64]) -> Option<Vec<(u64, (String, String))>> {
        let mut command = Command::new(std::env::current_exe().ok()?);
        command.args(["1800", "tries", "--exe"]).arg(&self.exe);
        command.args(left.iter().map(|own| format!("{own:#x}")));
        let text = String::from_utf8(command.output().ok()?.stdout).ok()?;
        let line = |own: &str| {
            let mut own = own.strip_prefix("TRIED\t")?.split('\t');
            let at = crate::address(own.next()?).ok()?;
            Some((at, (own.next()?.to_string(), own.next()?.to_string())))
        };
        Some(text.lines().filter_map(line).collect())
    }

    fn keep(&self, all: &BTreeMap<u64, (String, String)>) {
        let mut text = format!("math\t{}\n", self.build);
        for (at, (name, proof)) in all {
            let _ = writeln!(text, "{at:x}\t{name}\t{proof}");
        }
        let part = self.file.with_extension(format!("{}.part", std::process::id()));
        let kept = std::fs::write(&part, text).and_then(|()| std::fs::rename(&part, &self.file));
        if let Err(why) = kept {
            eprintln!("{}: {why}", self.file.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each name is found by its own numbers and by no other's.
    #[test]
    fn a_function_is_known_by_what_it_gives() {
        for (name, own) in OF_ONE {
            let found = known(&mut |one, _| f64::from(own(one) as f32));
            assert_eq!(found.map(|own| own.0), Some(name));
        }
        for (name, own) in OF_TWO {
            let found = known(&mut |one, two| f64::from(own(one, two) as f32));
            assert_eq!(found.map(|own| own.0), Some(name));
        }
        assert!(known(&mut |one, _| one * 2.0).is_none());
        assert!(known(&mut |one, two| two.atan2(one)).is_none());
    }

    #[test]
    fn a_constant_has_its_number_first() {
        assert_eq!(told(TAU), "6.28318548 (2π)");
        assert_eq!(told(-PI), "-3.14159274 (-π)");
        assert_eq!(told(0.5), "0.5");
    }
}
