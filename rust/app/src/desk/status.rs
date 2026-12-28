//! The short messages at the top right: a sentence that goes away by itself
//! (app/status_line.py), with the errors of Windows in plain words (app/plain_error.py).
pub const SHOWN_MS: u32 = 8000;
/// A click on this one lists them.
pub const LOST: &str = "Some parts are missing. Click to see which";

const DENIED: &str = "Windows does not allow access to {it}. Choose another folder, or close the \
                      program that uses it.";
const MISSING: &str = "{it} was not found.";
const FULL: &str = "The disk is full. Free some space or choose another drive.";
const IN_USE: &str = "Another program is using {it}. Close it and try again.";
const NAME: &str = "{it} is not a name Windows accepts.";
const LONG: &str = "The path is too long for Windows. Choose a folder with a shorter path.";
/// What Rust writes behind an error of Windows.
const NUMBER: &str = " (os error ";
const PROBLEMS: [&str; 8] = [
    "could not",
    "did not",
    "was not",
    "failed",
    "missing",
    "not found",
    "no longer",
    "stopped with an error",
];
const WORK: [&str; 4] = ["loading", "decoding", "indexing", "reading"];

fn form(number: u32) -> Option<&'static str> {
    Some(match number {
        5 => DENIED,
        2 | 3 => MISSING,
        39 | 112 => FULL,
        32 | 33 => IN_USE,
        123 => NAME,
        206 => LONG,
        _ => return None,
    })
}

/// *text* with the error of Windows in it reworded: what happened, and what to do.
pub fn plain(text: &str) -> String {
    let Some((before, after)) = text.split_once(NUMBER) else { return text.into() };
    let Some((number, after)) = after.split_once(')') else { return text.into() };
    let Some(form) = number.parse().ok().and_then(form) else {
        // One without words of its own keeps its number, said as the Python window says it.
        return format!("{before} (error {number}){after}");
    };
    // "…: C:\a.txt: Access is denied."
    let said = before.rsplit_once(": ").map_or("", |own| own.0);
    let (first, last) = said.rsplit_once(": ").unwrap_or(("", said));
    let is_path = last.contains(['/', '\\']);
    let (first, it) = if is_path { (first, last) } else { (said, "the file") };
    let own = form.replace("{it}", it);
    let own = own[..1].to_uppercase() + &own[1..];
    let first = if first.is_empty() { String::new() } else { format!("{first}: ") };
    first + &own + after
}

/// The same in each line of a longer *text*.
pub fn every_line_plain(text: &str) -> String {
    text.split('\n').map(plain).collect::<Vec<_>>().join("\n")
}

/// *text* with a large first letter, unless its first word has its own spelling (".cfg", "rdm4").
pub fn sentence(text: &str) -> String {
    let text = text.trim();
    let word = text.split(' ').next().unwrap_or_default().trim_end_matches([',', ':', ';', '…']);
    let mut letters = text.chars();
    match letters.next() {
        Some(first) if word.chars().all(char::is_alphabetic) => {
            first.to_uppercase().chain(letters).collect()
        }
        _ => text.into(),
    }
}

/// Whether *text* says what is going on now: only the next message takes its place.
pub fn lasts(text: &str) -> bool {
    let small = text.to_lowercase();
    text.ends_with('…') || WORK.iter().any(|own| small.starts_with(own))
}

/// Whether *text* says that an object is being opened.
pub fn opens(text: &str) -> bool {
    text.starts_with("Opening ") && text.ends_with('…')
}

/// Whether *text* says that something is wrong.
pub fn is_problem(text: &str) -> bool {
    let small = text.to_lowercase();
    let is_end = |own: Option<char>| own.is_none_or(|own| !own.is_alphanumeric());
    PROBLEMS.iter().any(|own| {
        small.match_indices(own).any(|(at, own)| {
            is_end(small[..at].chars().next_back())
                && is_end(small[at + own.len()..].chars().next())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_of_windows_is_told_in_plain_words() {
        let own = plain("not saved: C:/a/b.txt: Access is denied. (os error 5)");
        assert_eq!(own, format!("not saved: {}", DENIED.replace("{it}", "C:/a/b.txt")));
        let own = plain("C:\\a.txt: The system cannot find the file. (os error 2)");
        assert_eq!(own, "C:\\a.txt was not found.");
        assert_eq!(plain("Another one. (os error 32)"), IN_USE.replace("{it}", "the file"));
        assert_eq!(plain("x: something else (os error 995)"), "x: something else (error 995)");
    }

    #[test]
    fn a_message_is_a_sentence_and_says_what_it_is() {
        assert_eq!(sentence("command copied "), "Command copied");
        assert_eq!(sentence("rdm4 is there"), "rdm4 is there");
        assert_eq!(sentence(".cfg only"), ".cfg only");
        assert!(lasts("Opening Bakery…") && lasts("Loading 3 of 4") && !lasts("Copied"));
        assert!(opens("Opening Bakery…") && !opens("Opening Bakery") && !opens("Loading…"));
        assert!(is_problem("The log was not saved") && is_problem("Not found: x"));
        assert!(!is_problem("nothing is dismissing it") && !is_problem("Copied"));
    }
}
