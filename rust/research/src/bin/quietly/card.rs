//! Whether a command that asks for the turn of a build draws on the graphics card. Then it waits
//! as a picture does: beside
//! the user's program a test of shaders is as much in the way as a viewer (it was, 2026-12-27,
//! 19:08).
use std::ffi::OsString;
use std::path::Path;

/// The packages whose tests open a window for the card. In all of them only tests marked
/// `#[ignore]` do it: a usual test
/// run of theirs stays a build.
const DRAWS: [&str; 3] = ["anno_app", "anno_render", "anno_screen"];
/// The viewer, and the test programs of those packages, by how their files begin.
const VIEWER: &str = "anno_asset_browser";
const WITH_IGNORED: [&str; 2] = ["--ignored", "--include-ignored"];
/// These end the viewer before it has a window.
const TALKS: [&str; 5] = ["--extract", "--ask", "--help", "-h", "--version"];
/// Between these stand commands of their own.
const ENDS: [char; 6] = [';', '&', '|', '\n', '(', ')'];

/// The name of a program without its folder and its ending.
fn name_of(word: &str) -> &str {
    let own = word.rsplit(['/', '\\']).next().unwrap_or(word);
    own.strip_suffix(".exe").unwrap_or(own)
}

/// What cargo is told with *names*: `-p x`, `-px` and `--package=x`.
fn told<'a>(words: &[&'a str], names: [&str; 2]) -> Vec<&'a str> {
    let mut found = Vec::new();
    for (at, word) in words.iter().enumerate() {
        if names.contains(word) {
            found.extend(words.get(at + 1).copied());
        } else if let Some(own) = word.strip_prefix(names[1]).and_then(|own| own.strip_prefix('='))
        {
            found.push(own);
        } else if !word.starts_with("--") {
            found.extend(word.strip_prefix(names[0]).filter(|own| !own.is_empty()));
        }
    }
    found
}

/// *here*: the package of the folder it is started in, None is all of them.
fn cargo(words: &[&str], here: Option<&str>) -> bool {
    let has = |word: &str| words.contains(&word);
    let draws = |own: &str| DRAWS.contains(&own);
    let packages = told(words, ["-p", "--package"]);
    let is_all = has("--workspace") || has("--all") || packages.is_empty() && here.is_none();
    let is_one = is_all
        || packages.iter().any(|own| draws(own))
        || packages.is_empty() && here.is_some_and(draws);
    if has("run") || has("bench") {
        return is_one && !TALKS.iter().any(|own| has(own));
    }
    (has("test") || has("t"))
        && is_one
        && !has("--no-run")
        && WITH_IGNORED.iter().any(|own| has(own))
}

/// One command without what a shell does around it.
fn draws(words: &[&str], here: Option<&str>) -> bool {
    let is_program = |own: &&str| !own.is_empty() && !own.contains('=');
    let Some(at) = words.iter().position(is_program) else { return false };
    let (name, words) = (name_of(words[at]), &words[at + 1..]);
    let has = |all: &[&str]| all.iter().any(|own| words.contains(own));
    let is_test = |own: &&str| name.strip_prefix(*own).is_some_and(|own| own.starts_with('-'));
    match name {
        "cargo" => cargo(words, here),
        // Copies of the viewer have a name of their own behind it.
        _ if DRAWS.iter().any(|own| is_test(&own)) => has(&WITH_IGNORED),
        _ if name.starts_with(VIEWER) => !has(&TALKS),
        _ => false,
    }
}

/// The commands in a *text* for a shell, each as its words. What stands in quotes is one word.
fn commands(text: &str) -> Vec<Vec<String>> {
    let (mut all, mut word) = (vec![Vec::new()], String::new());
    let (mut quote, mut is_note) = (None, false);
    let mut letters = text.chars().peekable();
    while let Some(own) = letters.next() {
        let is_new = word.is_empty() && quote.is_none();
        match own {
            '\n' if is_note => is_note = false,
            _ if is_note => continue,
            '#' if is_new => is_note = true,
            '\\' if letters.next_if(|own| ['\n', '\r'].contains(own)).is_some() => {
                letters.next_if_eq(&'\n');
            }
            _ if quote == Some(own) => quote = None,
            '"' | '\'' if quote.is_none() => quote = Some(own),
            _ if quote.is_some() || !own.is_whitespace() && !ENDS.contains(&own) => word.push(own),
            _ => {}
        }
        let ends = quote.is_none() && (own.is_whitespace() || ENDS.contains(&own));
        if ends && !word.is_empty() {
            all.last_mut().unwrap().push(std::mem::take(&mut word));
        }
        if quote.is_none() && ENDS.contains(&own) {
            all.push(Vec::new());
        }
    }
    all.last_mut().unwrap().push(word);
    all
}

/// The same of each of them. What the shell works out itself (`$X`) is not known.
fn is_in(text: &str, here: Option<&str>) -> bool {
    commands(text).iter().any(|own| {
        let words: Vec<&str> = own.iter().map(String::as_str).collect();
        draws(&words, here)
    })
}

/// The package whose folder this is.
fn package(folder: &Path) -> Option<String> {
    let text = std::fs::read_to_string(folder.join("Cargo.toml")).ok()?;
    let own = text.split("[package]").nth(1)?;
    let name =
        own.lines().find_map(|own| own.trim().strip_prefix("name")?.trim().strip_prefix('='))?;
    Some(name.trim().trim_matches('"').to_owned())
}

/// Whether that command does; a script, and what stands behind the `-c` of a shell, is read.
pub fn uses(command: &[OsString]) -> bool {
    let words: Vec<_> = command.iter().map(|own| own.to_string_lossy()).collect();
    let words: Vec<&str> = words.iter().map(|own| &**own).collect();
    let here = std::env::current_dir().ok().and_then(|own| package(&own));
    let here = here.as_deref();
    let script = |own: &&&str| own.ends_with(".sh");
    let read = |own: &str| std::fs::read_to_string(own).is_ok_and(|own| is_in(&own, here));
    let is_shell = words.first().is_some_and(|own| ["bash", "sh"].contains(&name_of(own)));
    let line = words
        .iter()
        .position(|own| own.starts_with('-') && own.ends_with('c'))
        .filter(|_| is_shell);
    draws(&words, here)
        || line.and_then(|at| words.get(at + 1)).is_some_and(|own| is_in(own, here))
        || words.iter().take(2).filter(script).any(|own| read(own))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_drawn(line: &str) -> bool {
        draws(&line.split(' ').collect::<Vec<_>>(), None)
    }

    #[test]
    fn tests_that_draw_are_told_from_builds() {
        for own in [
            "cargo test --offline -p anno_app card_test -- --ignored --nocapture",
            "cargo test --package=anno_render -- --include-ignored",
            "cargo.exe test -panno_app -- --ignored",
            "cargo test --workspace -- --ignored",
            "cargo test -- --ignored",
            "cargo run -p anno_app -- --check a.cfg",
            "C:/x/target/quick/deps/anno_app-0123.exe --ignored photographs",
            "C:\\x\\anno_asset_browser_new.exe --check a.cfg --short",
        ] {
            assert!(is_drawn(own), "{own}");
        }
        for own in [
            "cargo build --release -p anno_app",
            "cargo test -p anno_app",
            "cargo test --no-run -p anno_app -- --ignored",
            "cargo test -p anno_files -- --ignored",
            "cargo run -p anno_research -- both about x",
            "C:/x/anno_app-0123.exe",
            "anno_asset_browser.exe --extract a b",
            "anno_research.exe 117 code 0x1",
            "",
        ] {
            assert!(!is_drawn(own), "{own}");
        }
    }

    #[test]
    fn the_folder_says_which_package_is_meant() {
        let words = ["test", "--", "--ignored"];
        assert!(cargo(&words, Some("anno_render")) && !cargo(&words, Some("anno_files")));
        assert_eq!(
            package(Path::new(env!("CARGO_MANIFEST_DIR"))).as_deref(),
            Some("anno_research")
        );
        assert_eq!(package(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..")), None);
    }

    #[test]
    fn a_line_for_a_shell_is_looked_through() {
        let all = |line: &str| uses(&["bash", "-lc", line].map(OsString::from));
        assert!(all("cd rust && ANNO_GAMES=\"a;b\" cargo test -p anno_app \\\n -- --ignored"));
        assert!(all("cargo build; \"C:/x/anno_asset_browser.exe\" --check a.cfg"));
        assert!(all("timeout 60 \"C:/a b/anno_asset_browser.exe\" --check a.cfg".split_at(11).1));
        assert!(!all("echo \"a; cargo test -p anno_app -- --ignored\""));
        assert!(!all("# cargo test -p anno_app -- --ignored\ncargo build -p anno_app"));
    }
}
