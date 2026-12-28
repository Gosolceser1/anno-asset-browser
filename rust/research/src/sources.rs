//! The texts that our Rust code holds, and what each is handed to (the half of tools/audits/crosscheck_code.py that
//! the cross-check needs). Tests and comments are left out.
use std::path::Path;

pub struct Literal {
    pub text: String,
    pub place: String,
    /// The function or macro whose arguments it is among; empty: none.
    pub call: String,
}

fn is_word(own: char) -> bool {
    own.is_alphanumeric() || own == '_'
}

/// The number of `#` and where the text begins, if a raw text begins at *at*: r"..", br#".."#.
fn raw(code: &[char], at: usize) -> Option<(usize, usize)> {
    if at > 0 && is_word(code[at - 1]) && code[at - 1] != 'b' {
        return None;
    }
    let marks = code[at + 1..].iter().take_while(|&&own| own == '#').count();
    (code[at] == 'r' && code.get(at + 1 + marks) == Some(&'"')).then_some((marks, at + 2 + marks))
}

/// A text from *at*, behind its first mark: what it says and where it ends.
fn told(code: &[char], mut at: usize) -> (String, usize) {
    let mut text = String::new();
    while at < code.len() && code[at] != '"' {
        if code[at] == '\\' {
            at += 1;
            match code.get(at) {
                // A line that goes on in the next one.
                Some('\n' | '\r') => {
                    while code.get(at + 1).is_some_and(|own| own.is_whitespace()) {
                        at += 1;
                    }
                }
                Some('n') => text.push('\n'),
                Some('t') => text.push('\t'),
                Some(own) => text.push(*own),
                None => {}
            }
        } else {
            text.push(code[at]);
        }
        at += 1;
    }
    (text, at + 1)
}

/// The texts of a *file* whose code this is.
pub fn literals(file: &str, code: &str) -> Vec<Literal> {
    let code = code.split("\nmod tests {").next().unwrap_or("");
    let code: Vec<char> = code.chars().collect();
    let (mut found, mut calls, mut word) = (Vec::new(), Vec::<String>::new(), String::new());
    let (mut at, mut counted, mut line) = (0, 0, 1);
    while at < code.len() {
        line += code[counted..at].iter().filter(|&&own| own == '\n').count();
        counted = at;
        let is_next = |own: char| code.get(at + 1) == Some(&own);
        let mut holds = |text: String| {
            let call = calls.last().cloned().unwrap_or_default();
            found.push(Literal { text, place: format!("{file}:{line}"), call });
        };
        match code[at] {
            '/' if is_next('/') => {
                while at < code.len() && code[at] != '\n' {
                    at += 1;
                }
                continue;
            }
            '/' if is_next('*') => {
                at += 2;
                while at + 1 < code.len() && !(code[at] == '*' && code[at + 1] == '/') {
                    at += 1;
                }
                at += 2;
                continue;
            }
            'r' if raw(&code, at).is_some() => {
                let (marks, first) = raw(&code, at).unwrap_or_default();
                let is_end = |end: &usize| {
                    code[*end] == '"'
                        && code[end + 1..].iter().take(marks).filter(|&&own| own == '#').count()
                            == marks
                };
                let end = (first..code.len()).find(is_end).unwrap_or(code.len());
                holds(code[first..end].iter().collect());
                at = end + 1 + marks;
                continue;
            }
            '"' => {
                let (text, end) = told(&code, at + 1);
                holds(text);
                at = end;
                continue;
            }
            // A letter, and no lifetime.
            '\'' if is_next('\\') || code.get(at + 2) == Some(&'\'') => {
                let from = at + if is_next('\\') { 3 } else { 2 };
                at = (from..code.len()).find(|&end| code[end] == '\'').unwrap_or(code.len()) + 1;
                continue;
            }
            own if is_word(own) => {
                if at == 0 || !is_word(code[at - 1]) {
                    word.clear();
                }
                word.push(own);
            }
            '(' => calls.push(std::mem::take(&mut word)),
            // The names of a list are for the function that takes the list.
            '[' => calls.push(calls.last().cloned().unwrap_or_default()),
            '{' => calls.push(String::new()),
            ')' | ']' | '}' => {
                calls.pop();
                word.clear();
            }
            '!' => {}
            _ => word.clear(),
        }
        at += 1;
    }
    found
}

/// All of the Rust code below *folder*, without the crates that are *left_out*.
pub fn all(folder: &Path, left_out: &[&str]) -> Result<Vec<Literal>, String> {
    fn goes(
        folder: &Path,
        root: &Path,
        left_out: &[&str],
        found: &mut Vec<Literal>,
    ) -> Result<(), String> {
        let told = |error: std::io::Error| format!("{}: {error}", folder.display());
        let mut all: Vec<_> =
            std::fs::read_dir(folder).map_err(told)?.flatten().map(|own| own.path()).collect();
        all.sort();
        for path in all {
            let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            if path.is_dir() {
                if name != "target" && !left_out.contains(&name.as_str()) {
                    goes(&path, root, left_out, found)?;
                }
            } else if name.ends_with(".rs") {
                let code = std::fs::read_to_string(&path)
                    .map_err(|why| format!("{}: {why}", path.display()))?;
                let short =
                    path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
                found.extend(literals(&short, &code.replace("\r\n", "\n")));
            }
        }
        Ok(())
    }
    let mut found = Vec::new();
    goes(folder, folder, left_out, &mut found)?;
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_knows_what_it_is_handed_to() {
        let code = "fn a<'b>() {\n    // \"no\"\n    let c = node.value(\"one\");\n    any(&[\"two\", 'x', \"th\\\"ree\"], f(1));\n    \
                    let d = (\"four\", r#\"fi\"ve\"#);\n    if x == '\"' { say!(\"six\") }\n}\nmod tests {\n    \"seven\"\n}";
        let own = literals("a.rs", code);
        let own: Vec<_> = own
            .iter()
            .map(|own| (own.text.as_str(), own.call.as_str(), own.place.as_str()))
            .collect();
        assert_eq!(
            own,
            [
                ("one", "value", "a.rs:3"),
                ("two", "any", "a.rs:4"),
                ("th\"ree", "any", "a.rs:4"),
                ("four", "", "a.rs:5"),
                ("fi\"ve", "", "a.rs:5"),
                ("six", "say", "a.rs:6"),
            ]
        );
    }
}
