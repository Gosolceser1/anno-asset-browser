//! Of a function in short only the lines that one value is made of, or what is made of it. It goes by the names in the
//! lines (`t1`, `v2`, `r3`, `s_40`): what goes through memory of an object is not followed, and that is said.
use std::collections::BTreeSet;
use std::fmt::Write as _;

#[derive(Clone, Copy)]
pub enum Way {
    /// What the line at this address is made of.
    To(u64),
    /// What is made of what the line at this address names.
    From(u64),
}

/// A line of the short form: where it stands, and what it gives names to.
struct Line<'a> {
    text: &'a str,
    at: u64,
    /// The names that it gives, each with those that it is made of.
    gives: Vec<(String, BTreeSet<String>)>,
    /// Those that it mentions besides.
    says: BTreeSet<String>,
}

fn is_name(own: &str) -> bool {
    let digits = |own: &str| !own.is_empty() && own.bytes().all(|own| own.is_ascii_digit());
    let hex = |own: &str| !own.is_empty() && own.bytes().all(|own| own.is_ascii_hexdigit());
    own.strip_prefix(['t', 'v', 'r', 'f']).is_some_and(digits)
        || own.strip_prefix("s_").or_else(|| own.strip_prefix("home_")).is_some_and(hex)
}

fn names(text: &str) -> BTreeSet<String> {
    text.split(|own: char| !own.is_ascii_alphanumeric() && own != '_')
        .filter(|own| is_name(own))
        .map(str::to_owned)
        .collect()
}

/// Apart at the commas outside of brackets.
fn apart(text: &str) -> Vec<&str> {
    let (mut all, mut deep, mut from) = (Vec::new(), 0, 0);
    for (at, own) in text.char_indices() {
        match own {
            '(' | '[' | '{' => deep += 1,
            ')' | ']' | '}' => deep -= 1,
            ',' if deep == 0 => {
                all.push(text[from..at].trim());
                from = at + 1;
            }
            _ => {}
        }
    }
    all.push(text[from..].trim());
    all
}

/// `v1, v2 = a, b`: each name with what it is made of. None: no names are given there.
fn given(text: &str) -> Option<Vec<(String, BTreeSet<String>)>> {
    let (left, right) = text.split_once(" = ")?;
    let left: Vec<&str> = left.split(',').map(str::trim).collect();
    if !left.iter().all(|own| is_name(own)) {
        return None;
    }
    let right_all = apart(right);
    let is_paired = right_all.len() == left.len();
    let of = |at: usize| if is_paired { names(right_all[at]) } else { names(right) };
    Some(left.iter().enumerate().map(|(at, own)| ((*own).to_owned(), of(at))).collect())
}

fn read(told: &str) -> Vec<Line<'_>> {
    let mut lines: Vec<Line> = Vec::new();
    for text in told.lines() {
        let own = text.strip_prefix("0x").and_then(|own| own.split_once("  "));
        let (at, rest) = match own {
            Some((at, rest)) => match u64::from_str_radix(at, 16) {
                Ok(at) => (at, rest),
                Err(_) => continue,
            },
            // What a jump hands on stands below it.
            None if text.starts_with("    ") && !lines.is_empty() => {
                (lines.last().map_or(0, |own| own.at), text)
            }
            None => continue,
        };
        let rest = rest.split("   ; ").next().unwrap_or(rest);
        let (plain, handed) = rest.split_once(" with ").unwrap_or((rest, ""));
        let mut gives = given(plain.trim()).unwrap_or_default();
        let says = if gives.is_empty() { names(plain) } else { BTreeSet::new() };
        gives.extend(given(handed).unwrap_or_default());
        lines.push(Line { text, at, gives, says });
    }
    lines
}

/// The lines of *told* (`short`) that the *way* leads to.
pub fn told(told: &str, way: Way) -> Result<String, String> {
    let (Way::To(place) | Way::From(place)) = way;
    let lines = read(told);
    let at = lines.iter().map(|own| own.at).find(|own| *own >= place);
    let at = at.ok_or_else(|| format!("{place:#x}: no line of this function"))?;
    let here = || lines.iter().filter(|own| own.at == at);
    let mut kept: BTreeSet<usize> = (0..lines.len()).filter(|own| lines[*own].at == at).collect();
    let mut wanted: BTreeSet<String> = match way {
        Way::To(_) => here()
            .flat_map(|own| own.says.iter().chain(own.gives.iter().flat_map(|own| &own.1)))
            .cloned()
            .collect(),
        Way::From(_) => here().flat_map(|own| own.gives.iter().map(|own| own.0.clone())).collect(),
    };
    if matches!(way, Way::From(_)) && wanted.is_empty() {
        return Err(format!("{at:#x}: that line gives nothing a name"));
    }
    loop {
        let before = (kept.len(), wanted.len());
        for (index, line) in lines.iter().enumerate() {
            for (name, of) in &line.gives {
                let is_it = match way {
                    Way::To(_) => wanted.contains(name),
                    Way::From(_) => !of.is_disjoint(&wanted),
                };
                if is_it {
                    kept.insert(index);
                    match way {
                        Way::To(_) => wanted.extend(of.iter().cloned()),
                        Way::From(_) => wanted.extend([name.clone()]),
                    }
                }
            }
            if matches!(way, Way::From(_)) && !line.says.is_disjoint(&wanted) {
                kept.insert(index);
            }
        }
        if before == (kept.len(), wanted.len()) {
            break;
        }
    }
    let what = if matches!(way, Way::To(_)) { "is made of" } else { "leads to" };
    let head = told.lines().next().unwrap_or_default();
    let mut text = format!(
        "{head}\nwhat {at:#x} {what}: {} of {} lines. What goes through the memory of an object, and under which \
         conditions a line runs, is not followed here\n",
        kept.len(),
        lines.len()
    );
    for own in kept {
        let _ = writeln!(text, "{}", lines[own].text);
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "function 0x10, 9 bytes in 1 parts\n\
        0x10  t1 = arg1 + 2\n\
        0x12  t2 = t1 * f[arg2 + 4]\n\
        0x14  r3 = 0x140(t1, 7)   ; notes: t2 is nothing here\n\
        0x16  if t2 > 0 goto 0x20 with v4, v5 = max(t1, 3), r3\n\
        0x20:\n\
        0x22  f[arg1] = v5\n";

    fn places(way: Way) -> Vec<String> {
        let all = super::told(TEXT, way).unwrap();
        all.lines().skip(2).map(|own| own.split("  ").next().unwrap().to_owned()).collect()
    }

    #[test]
    fn only_what_a_value_is_made_of_is_told() {
        assert_eq!(places(Way::To(0x12)), ["0x10", "0x12"]);
        assert_eq!(places(Way::To(0x22)), ["0x10", "0x14", "0x16", "0x22"]);
        assert_eq!(places(Way::From(0x14)), ["0x14", "0x16", "0x22"]);
        assert_eq!(places(Way::From(0x12)), ["0x12", "0x16"]);
        assert!(super::told(TEXT, Way::From(0x22)).is_err());
    }
}
