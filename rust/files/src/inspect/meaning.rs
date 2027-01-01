//! What is different between two versions of a file of the games' XML kinds (.cfg, .ifo, .fc, .prp and others), part by
//! part: what was stored in another order, or with other blanks, is no change.
//!
//! Told apart are a stamp, which no one sees in the game, and a number that was only rounded. Which those are is OURS.
use super::settings::{Both, Change, elements};
use crate::patch::tree::{TOP, Tree};

/// A part with this name says which version of a tool or of a form wrote the file.
pub const STAMPS: [&str; 1] = ["VersionNumber"];
/// Two numbers are the same when they differ by less than this share: after the sixth digit.
const FINE: f64 = 1e-6;

/// The changes of a file, apart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Meaning {
    pub real: Vec<Change>,
    /// So many parts that are only a stamp, and so many numbers that were only rounded.
    pub stamps: usize,
    pub rounded: usize,
}

/// Two values of as many numbers, where each is the other one but for the last digits.
fn is_rounded(old: &str, new: &str) -> bool {
    let apart = |own: &str| {
        let all = own.split([' ', ',', ';']).filter(|own| !own.is_empty());
        all.map(|own| own.parse::<f64>().ok().filter(|own| own.is_finite()))
            .collect::<Option<Vec<f64>>>()
    };
    let (Some(old), Some(new)) = (apart(old), apart(new)) else { return false };
    let is_same = |(old, new): (&f64, &f64)| {
        old == new || (old - new).abs() < old.abs().max(new.abs()) * FINE
    };
    !old.is_empty() && old.len() == new.len() && old.iter().zip(&new).all(is_same)
}

fn is_stamp(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    STAMPS.contains(&name.split('[').next().unwrap_or(name))
}

/// Stands for a blank in the name of a part while the file is read.
const BLANK: char = '\u{a0}';

/// Anno 117 has headings in its .cfg files with a blank in their name, `<DepthBias [ModelDecal]>`: no attribute, which
/// would have a value.
fn in_one(tag: &[u8]) -> Vec<u8> {
    let own = tag.trim_ascii_end();
    if own.contains(&b'=') || !own.contains(&b' ') {
        return tag.to_vec();
    }
    String::from_utf8_lossy(own).replace(' ', &BLANK.to_string()).into_bytes()
}

/// Both games also write `</>`, which ends the part that is open. Each end gets the name of its part here, so that the
/// reader takes it. None: an end that is not the one of the open part.
fn with_ends(text: &[u8]) -> Option<Vec<u8>> {
    let find = |at: usize, what: &[u8]| {
        text[at..].windows(what.len()).position(|own| own == what).map(|own| at + own + what.len())
    };
    let mut found = Vec::with_capacity(text.len() * 5 / 4);
    let mut open: Vec<Vec<u8>> = Vec::new();
    let mut at = 0;
    while let Some(next) = text[at..].iter().position(|own| *own == b'<') {
        found.extend_from_slice(&text[at..at + next]);
        at += next;
        let own = &text[at..];
        // What is no part is passed by as it stands.
        let apart: [(&[u8], &[u8]); 4] =
            [(b"<!--", b"-->"), (b"<![CDATA[", b"]]>"), (b"<?", b"?>"), (b"<!", b">")];
        let end = match apart.iter().find(|(begin, _)| own.starts_with(begin)) {
            Some((begin, end)) => find(at + begin.len(), end)?,
            None => find(at, b">")?,
        };
        let tag = &text[at..end];
        if tag.starts_with(b"</") {
            let (own, name) = (in_one(&tag[2..tag.len() - 1]), open.pop()?);
            if !own.is_empty() && own.trim_ascii() != name {
                return None;
            }
            found.extend_from_slice(&[b"</", &name[..], b">"].concat());
        } else if tag.starts_with(b"<!") || tag.starts_with(b"<?") {
            found.extend_from_slice(tag);
        } else {
            let is_whole = tag.ends_with(b"/>");
            let inside = &tag[1..tag.len() - 1 - usize::from(is_whole)];
            let inside = in_one(inside);
            if !is_whole {
                open.push(inside.split(u8::is_ascii_whitespace).next()?.to_vec());
            }
            let end: &[u8] = if is_whole { b"/>" } else { b">" };
            found.extend_from_slice(&[b"<", &inside[..], end].concat());
        }
        at = end;
    }
    found.extend_from_slice(&text[at..]);
    Some(found)
}

fn read(own: &[u8]) -> Option<Tree> {
    let own = own.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(own).trim_ascii_start();
    // A file may have several parts on top: so there is one above them.
    let tree = Tree::read([b"<File>", &with_ends(own)?[..], b"</File>"].concat()).ok()?;
    let root = tree.first(TOP)?;
    (own.starts_with(b"<") && !elements(&tree, root).is_empty()).then_some(tree)
}

/// None: one of the two does not read as XML.
pub fn meaning(old: &[u8], new: &[u8]) -> Option<Meaning> {
    let (old, new) = (read(old)?, read(new)?);
    let mut both = Both::of_files(&old, &new);
    both.goes(old.first(TOP)?, new.first(TOP)?, "");
    let mut found = Meaning::default();
    for mut own in both.changes {
        let whole = |text: &mut String| *text = text.replace(BLANK, " ");
        whole(&mut own.path);
        [&mut own.old, &mut own.new].into_iter().flatten().for_each(whole);
        match (&own.old, &own.new) {
            _ if is_stamp(&own.path) => found.stamps += 1,
            (Some(old), Some(new)) if is_rounded(old, new) => found.rounded += 1,
            _ => found.real.push(own),
        }
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(old: &str, new: &str) -> Vec<String> {
        let found = meaning(old.as_bytes(), new.as_bytes()).unwrap();
        let text = |own: &Option<String>| own.clone().unwrap_or("none".into());
        let all = found.real.iter();
        let all = all.map(|own| format!("{}: {} -> {}", own.path, text(&own.old), text(&own.new)));
        let mut all: Vec<String> = all.collect();
        all.extend(
            (found.stamps + found.rounded > 0)
                .then(|| format!("{} stamps, {} rounded", found.stamps, found.rounded)),
        );
        all
    }

    #[test]
    fn a_change_is_a_path_with_what_was_and_what_is() {
        let of = |inside: &str| format!("<Config>\r\n  <Materials>{inside}</Materials></Config>");
        let (one, two) = (
            "<Config><Name>wall</Name><PUDDLES>0</PUDDLES></Config>",
            "<Config><Name>roof</Name><A>1</A></Config>",
        );
        let wet = one.replace(">0<", ">1<");
        // The order is no change, and a part that changed is found by its name.
        assert!(told(&of(&format!("{one}{two}")), &of(&format!("{two}\n{one}"))).is_empty());
        assert_eq!(
            told(&of(&format!("{one}{two}")), &of(&format!("{two}{wet}"))),
            ["/Config/Materials/Config \"wall\"/PUDDLES: 0 -> 1"]
        );
        // One that got another name is still the one that was there.
        assert_eq!(
            told(&of(one), &of(&one.replace("wall", "door"))),
            ["/Config/Materials/Config/Name: wall -> door"]
        );
        // Without names of their own those that are left are taken in order.
        let (a, b, c) = ("<P><x>1</x></P>", "<P><x>2</x></P>", "<P><x>3</x></P>");
        assert_eq!(
            told(&format!("<I>{a}{b}</I>"), &format!("<I>{c}{b}</I>")),
            ["/I/P[1]/x: 1 -> 3"]
        );
        assert_eq!(
            told(&format!("<I>{a}{b}</I>"), &format!("<I>{a}{b}{c}</I>")),
            [format!("/I/P[3]: none -> {c}")]
        );
    }

    #[test]
    fn an_end_without_a_name_ends_what_is_open() {
        let own = b"<?xml version=\"1.0\"?><a k=\"1\"><!-- </> --><b>1</><c/><d>2</d></>";
        let all = "<?xml version=\"1.0\"?><a k=\"1\"><!-- </> --><b>1</b><c/><d>2</d></a>";
        assert_eq!(String::from_utf8(with_ends(own).unwrap()).unwrap(), all);
        assert!(told("<a><b>1</></>", "<a>\n  <b>1</b>\n</a>").is_empty());
        assert_eq!(told("<a><b>1</></>", "<a><b>2</b></a>"), ["/a/b: 1 -> 2"]);
        let wrong: [&[u8]; 3] = [b"<a></></>", b"<a", b"<a><b></a></b>"];
        assert!(wrong.iter().all(|own| with_ends(own).is_none()));
    }

    #[test]
    fn a_heading_with_a_blank_in_its_name_is_a_part() {
        let old = "<C><Bias [Decal]></Bias [Decal]><x>0</x></C>";
        let new = "<C><Bias [Decal]></Bias [Decal]><Tiling [Common]></Tiling [Common]><x>1</x></C>";
        assert_eq!(told(old, new), ["/C/x: 0 -> 1", "/C/Tiling [Common]: none -> "]);
        assert_eq!(in_one(b"Item k=\"a b\""), b"Item k=\"a b\"");
    }

    #[test]
    fn a_stamp_and_a_rounded_number_are_told_apart() {
        let of = |version: u32, x: &str| {
            format!("<Info><VersionNumber>{version}</VersionNumber><x>{x}</x></Info>")
        };
        assert_eq!(told(&of(3, "0.32812083"), &of(4, "0.32812080")), ["1 stamps, 1 rounded"]);
        assert_eq!(told(&of(3, "0.32812"), &of(3, "0.32813")), ["/Info/x: 0.32812 -> 0.32813"]);
        assert!(is_rounded("0", "-0.0") && is_rounded("1;2.0000001", "1;2"));
        assert!(!is_rounded("0", "0.0000001") && !is_rounded("1;2", "1") && !is_rounded("a", "b"));
        assert!(meaning(b"id = 1", b"id = 2").is_none());
        assert!(meaning(b"<a>", b"<a></a>").is_none());
    }
}
