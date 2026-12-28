//! Which letters of a text have which colour: XML as the games write it, and the list of what an
//! object needs (`_xml_syntax_spans` and `_format_dependency_text` of app/anno_asset_browser.py).
use std::ops::Range;

/// What a piece of a text is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Paint {
    Tag,
    Attribute,
    Quoted,
    Value,
    Comment,
    Raw,
    Declaration,
    Entity,
    Sign,
    Heading,
    About,
    Detail,
    Problem,
}

/// Bytes of the text, and what they are.
pub type Span = (Range<usize>, Paint);

/// Each with its colour on a dark and on a light ground, as the web writes them.
pub const PAINTS: [(Paint, [u32; 2]); 13] = [
    (Paint::Tag, [0x89dceb, 0x0550ae]),
    (Paint::Attribute, [0xa6e3a1, 0x116329]),
    (Paint::Quoted, [0xf9e2af, 0x953800]),
    (Paint::Value, [0xcba6f7, 0x6639ba]),
    (Paint::Comment, [0x7f849c, 0x6e7781]),
    (Paint::Raw, [0x94e2d5, 0x0550ae]),
    (Paint::Declaration, [0xf38ba8, 0xcf222e]),
    (Paint::Entity, [0xfab387, 0x953800]),
    (Paint::Sign, [0xbac2de, 0x57606a]),
    (Paint::Heading, [0xe6ebf0, 0x1d2731]),
    (Paint::About, [0x9fb3c8, 0x4a5968]),
    (Paint::Detail, [0x8593a3, 0x5d6b7a]),
    (Paint::Problem, [0xf38ba8, 0xb42336]),
];

const LONGEST_ENTITY: usize = 32;

/// The spans so far. One that goes on where the last of its kind ended is the same one.
#[derive(Default)]
struct Spans(Vec<Span>);

impl Spans {
    fn add(&mut self, from: usize, to: usize, paint: Paint) {
        match self.0.last_mut() {
            _ if to <= from => {}
            Some((own, known)) if own.end == from && *known == paint => own.end = to,
            _ => self.0.push((from..to, paint)),
        }
    }
}

/// Where the *end* is behind *from*, with it; else the end of the text.
fn behind(text: &str, from: usize, end: &str) -> usize {
    text[from..].find(end).map_or(text.len(), |at| from + at + end.len())
}

/// Where `>` closes what begins at *from*, None: nothing does. Quotes and brackets hide it.
fn closes(text: &[u8], from: usize, has_brackets: bool) -> Option<usize> {
    let (mut quote, mut depth) = (None, 0);
    for (at, &own) in text.iter().enumerate().skip(from) {
        match (quote, own) {
            (Some(open), _) if own == open => quote = None,
            (Some(_), _) => {}
            (None, b'"' | b'\'') => quote = Some(own),
            (None, b'[') if has_brackets => depth += 1,
            (None, b']') if depth > 0 => depth -= 1,
            (None, b'>') if depth == 0 => return Some(at),
            _ => {}
        }
    }
    None
}

/// The first byte from *at* on, before *end*, that is not *own*.
fn past(text: &[u8], at: usize, end: usize, own: impl Fn(u8) -> bool) -> usize {
    (at..end).find(|&at| !own(text[at])).unwrap_or(end)
}

fn is_space(own: u8) -> bool {
    own.is_ascii_whitespace()
}

fn is_name(own: u8) -> bool {
    !is_space(own) && !b"/>?=".contains(&own)
}

/// What stands between `<` and the `>` at *end*.
fn tag(found: &mut Spans, text: &[u8], from: usize, end: usize) {
    found.add(from, from + 1, Paint::Sign);
    let begins = if text[from + 1] == b'/' { from + 2 } else { from + 1 };
    found.add(from + 1, begins, Paint::Sign);
    let mut at = past(text, begins, end, is_name);
    found.add(begins, at, Paint::Tag);
    while at < end {
        if is_space(text[at]) {
            at += 1;
        } else if !is_name(text[at]) {
            found.add(at, at + 1, Paint::Sign);
            at += 1;
        } else {
            let name = at;
            at = past(text, at, end, is_name);
            found.add(name, at, Paint::Attribute);
            let equals = past(text, at, end, is_space);
            if equals == end || text[equals] != b'=' {
                continue;
            }
            found.add(equals, equals + 1, Paint::Sign);
            let value = past(text, equals + 1, end, is_space);
            at = match text.get(value) {
                Some(&quote @ (b'"' | b'\'')) if value < end => {
                    (past(text, value + 1, end, |own| own != quote) + 1).min(end)
                }
                _ => past(text, value, end, |own| !is_space(own) && !b"/>".contains(&own)),
            };
            found.add(value, at, Paint::Quoted);
        }
    }
    found.add(end, end + 1, Paint::Sign);
}

/// What stands between two tags.
fn value(found: &mut Spans, text: &[u8], mut at: usize, end: usize) {
    while at < end {
        if is_space(text[at]) {
            at += 1;
            continue;
        }
        let last = end.min(at + LONGEST_ENTITY);
        if text[at] == b'&'
            && let Some(own) = text[at..last].iter().position(|&own| own == b';')
        {
            found.add(at, at + own + 1, Paint::Entity);
            at += own + 1;
            continue;
        }
        let from = at;
        at = past(text, at + 1, end, |own| !is_space(own) && own != b'&');
        found.add(from, at, Paint::Value);
    }
}

pub fn xml(text: &str) -> Vec<Span> {
    let (mut found, bytes, mut at) = (Spans::default(), text.as_bytes(), 0);
    let whole = [
        ("<!--", "-->", Paint::Comment),
        ("<![CDATA[", "]]>", Paint::Raw),
        ("<?", "?>", Paint::Declaration),
    ];
    while at < bytes.len() {
        let own = bytes[at..].iter().position(|&own| own == b'<');
        let next = own.map_or(bytes.len(), |own| at + own);
        if next > at {
            value(&mut found, bytes, at, next);
            at = next;
            continue;
        }
        let from = at;
        if let Some((begin, end, paint)) = whole.iter().find(|own| text[at..].starts_with(own.0)) {
            at = behind(text, at + begin.len(), end);
            found.add(from, at, *paint);
        } else if text[at..].starts_with("<!") {
            at = closes(bytes, at + 2, true).map_or(bytes.len(), |own| own + 1);
            found.add(from, at, Paint::Declaration);
        } else if let Some(end) = closes(bytes, at + 1, false) {
            tag(&mut found, bytes, at, end);
            at = end + 1;
        } else {
            found.add(at, bytes.len(), Paint::Sign);
            break;
        }
    }
    found.0
}

const TITLES: [&str; 5] = [
    "Dependency summary",
    "Resolved entries",
    "Unresolved /",
    "Placed parts",
    "Assets of the game",
];
const DETAILS: [&str; 7] =
    ["Archive:", "Requested:", "Target:", "File:", "Owner CFG:", "Position:", "Rotation XYZW:"];

/// The list of what an object needs: each line has one colour.
pub fn needs(text: &str) -> Vec<Span> {
    let (mut found, mut from) = (Vec::new(), 0);
    for line in text.split('\n') {
        let own = line.trim();
        let is_one_of = |all: &[&str]| all.iter().any(|begin| own.starts_with(begin));
        let paint = if is_one_of(&TITLES) {
            Some(Paint::Heading)
        } else if own.contains("MISSING") {
            Some(Paint::Problem)
        } else if is_one_of(&["Scope:", "Resolved files:"]) {
            Some(Paint::About)
        } else if is_one_of(&DETAILS) {
            Some(Paint::Detail)
        } else {
            None
        };
        found.extend(paint.map(|paint| (from..from + line.len(), paint)));
        from += line.len() + 1;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(text: &str) -> Vec<(&str, Paint)> {
        xml(text).into_iter().map(|(own, paint)| (&text[own], paint)).collect()
    }

    #[test]
    fn a_tag_its_attributes_and_its_value() {
        use Paint::*;
        let wanted = [
            ("<", Sign),
            ("a", Tag),
            ("b", Attribute),
            ("=", Sign),
            ("\"x > y\"", Quoted),
            (">", Sign),
            ("1", Value),
            ("&lt;", Entity),
            ("2", Value),
            ("</", Sign),
            ("a", Tag),
            (">", Sign),
        ];
        assert_eq!(told("<a b=\"x > y\"> 1&lt;2</a>"), wanted);
    }

    #[test]
    fn what_never_ends_is_no_trouble() {
        assert_eq!(told("<!-- a"), [("<!-- a", Paint::Comment)]);
        assert_eq!(told("<a b='"), [("<a b='", Paint::Sign)]);
        assert_eq!(told("<!A [<b>]>ä"), [("<!A [<b>]>", Paint::Declaration), ("ä", Paint::Value)]);
        assert_eq!(told("<>")[0], ("<>", Paint::Sign));
        assert_eq!(told("<a b=>").last(), Some(&("=>", Paint::Sign)));
    }

    #[test]
    fn lines_of_the_list_have_one_colour_each() {
        let text = "Scope: a\n  Outcome:   MISSING\nplain";
        let own = needs(text).into_iter().map(|(own, paint)| (&text[own], paint));
        let wanted = [("Scope: a", Paint::About), ("  Outcome:   MISSING", Paint::Problem)];
        assert_eq!(own.collect::<Vec<_>>(), wanted);
    }
}
