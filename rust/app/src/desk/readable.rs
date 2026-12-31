//! A file of the game as a text that one can read: app/text_preview.py and app/xml_indent.py.
//! Only what is shown changes; what is extracted is the file itself.
use std::fmt::Write;

const MARK: &[u8] = b"CDATA[";
const SNIFFED: usize = 65_536; // bytes that say whether it is a text
use super::list::thousands;

const LIMIT: usize = 1_500_000; // bytes of a text that are shown
/// The end of a longer one.
pub const CUT: &str = "… The preview stops here. Extract the file to read all of it.";
const STEP: &str = "  ";
const LOOKED_AT: usize = 20_000; // bytes that say whether it stands in from the edge

/// Every `CDATA[<how many><bytes>]` as a number and hexadecimal bytes, and how many there were.
/// One that does not end where its number says is left as it is.
fn blobs_as_hex(raw: &[u8]) -> (Vec<u8>, usize) {
    let (mut found, mut at, mut count) = (Vec::with_capacity(raw.len()), 0, 0);
    while let Some(own) = raw[at..].windows(MARK.len()).position(|own| own == MARK) {
        let start = at + own + MARK.len();
        found.extend(&raw[at..start]);
        at = start;
        let Some(size) = raw.get(start..start + 4) else { continue };
        let size = u32::from_le_bytes([size[0], size[1], size[2], size[3]]) as usize;
        let end = start + 4 + size;
        if raw.get(end) != Some(&b']') {
            continue;
        }
        let mut text = format!("{size} bytes:");
        for own in &raw[start + 4..end] {
            let _ = write!(text, " {own:02x}"); // into a String it always works
        }
        found.extend(text.as_bytes());
        (at, count) = (end, count + 1);
    }
    found.extend(&raw[at..]);
    (found, count)
}

/// The same of a .fc, whose fields are whole numbers of four bytes: how many bytes and the numbers,
/// as the tools for these files write them (app/fc_codec.py). None: one of them is something else.
fn blobs_as_numbers(raw: &[u8]) -> Option<Vec<u8>> {
    let (mut found, mut at) = (Vec::with_capacity(raw.len()), 0);
    while let Some(own) = raw[at..].windows(MARK.len()).position(|own| own == MARK) {
        let start = at + own + MARK.len();
        found.extend(&raw[at..start]);
        let size = u32::from_le_bytes(raw.get(start..start + 4)?.try_into().ok()?) as usize;
        let end = start.checked_add(4)?.checked_add(size)?;
        let numbers = raw.get(start + 4..end).filter(|_| raw.get(end) == Some(&b']'))?;
        let (numbers, []) = numbers.as_chunks::<4>() else { return None };
        found.extend(size.to_string().as_bytes());
        for own in numbers {
            found.extend(format!(" {}", i32::from_le_bytes(*own)).as_bytes());
        }
        at = end;
    }
    found.extend(&raw[at..]);
    Some(found)
}

/// It has no zeros and almost no signs that no text has; of those that lie in fields it is said
/// apart (`blobs_as_hex`).
pub fn looks_like_text(raw: &[u8]) -> bool {
    let (shown, _) = blobs_as_hex(raw);
    let head = &shown[..shown.len().min(SNIFFED)];
    let is_sign = |own: &&u8| **own < 32 && !b"\t\n\r".contains(own);
    let signs = head.iter().filter(is_sign).count();
    !head.is_empty() && !head.contains(&0) && signs * 1000 <= head.len()
}

/// UTF-8 when most of what is no ASCII is that, else the letters of Western Windows.
fn decoded(raw: &[u8]) -> String {
    let raw = raw.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(raw);
    let text = String::from_utf8_lossy(raw);
    let broken = text.matches('\u{FFFD}').count();
    let good = text.chars().filter(|&own| own >= '\u{80}' && own != '\u{FFFD}').count();
    if good >= broken {
        return text.into_owned();
    }
    raw.iter().map(|&own| western(own)).collect()
}

/// The signs of Western Windows (code page 1252) where they are not those of Unicode: dashes,
/// curly quotes, the euro. The five it leaves free are told as not readable.
const SIGNS: [char; 32] = [
    '\u{20AC}', '\u{FFFD}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{FFFD}', '\u{017D}', '\u{FFFD}',
    '\u{FFFD}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{FFFD}', '\u{017E}', '\u{0178}',
];

fn western(own: u8) -> char {
    match own {
        0x80..=0x9F => SIGNS[usize::from(own - 0x80)],
        _ => char::from(own),
    }
}

/// It is XML in which no tag stands in from the edge.
fn needs_indent(text: &str) -> bool {
    let lines = text.char_indices().take_while(|own| own.0 < LOOKED_AT);
    let mut stands_in = false;
    let mut is_after_line = None; // whether only spaces came after a new line, and some
    for (_, own) in lines {
        is_after_line = match (own, is_after_line) {
            ('\n', _) => Some(false),
            (' ' | '\t', Some(_)) => Some(true),
            ('<', Some(true)) => {
                stands_in = true;
                break;
            }
            _ => None,
        };
    }
    text.trim_start().starts_with('<') && !stands_in
}

/// Comments, tags, and what is between them, without what is only space.
fn pieces(text: &str) -> Vec<&str> {
    let (mut found, mut left) = (Vec::new(), text);
    while !left.is_empty() {
        let long = if let Some(inside) = left.strip_prefix("<!--") {
            inside.find("-->").map(|own| own + 7) // behind the "<!--", or `<!-->` ends itself
        } else if left.starts_with("<![CDATA[") {
            left.find("]]>").map(|own| own + 3)
        } else {
            None
        };
        let long = long.unwrap_or_else(|| match left.strip_prefix('<') {
            Some(inside) => match inside.find(['<', '>']) {
                Some(at) if inside.as_bytes()[at] == b'>' => at + 2,
                _ => 1,
            },
            None => left.find('<').unwrap_or(left.len()),
        });
        let (own, rest) = left.split_at(long);
        if !own.trim().is_empty() {
            found.push(own);
        }
        left = rest;
    }
    found
}

fn indented(text: &str) -> String {
    let (all, mut lines, mut depth, mut at) = (pieces(text), Vec::new(), 0_usize, 0);
    while at < all.len() {
        let own = all[at];
        let is_open = own.starts_with('<')
            && own.len() > 1
            && own.ends_with('>')
            && !["</", "<?", "<!"].iter().any(|begin| own.starts_with(begin))
            && !own.ends_with("/>");
        if !is_open {
            if own.starts_with("</") {
                depth = depth.saturating_sub(1);
            }
            let own = if own.starts_with('<') { own } else { own.trim_matches(['\r', '\n']) };
            lines.push(format!("{}{own}", STEP.repeat(depth)));
            at += 1;
            continue;
        }
        let name = own[1..own.len() - 1].split_whitespace().next().unwrap_or_default();
        let ends = |own: &&str| *own == "</>" || **own == format!("</{name}>");
        // <a></a> and <a>value</a> stay on one line; the games also end one with </>.
        let long = (1..3).find(|&long| {
            let has_value = long == 1 || all.get(at + 1).is_some_and(|own| !own.starts_with('<'));
            !name.is_empty() && all.get(at + long).is_some_and(|own| ends(own) && has_value)
        });
        let next = at + long.map_or(1, |long| long + 1);
        lines.push(format!("{}{}", STEP.repeat(depth), all[at..next].concat()));
        depth += usize::from(long.is_none());
        at = next;
    }
    lines.join("\n")
}

/// The text of the *file* with these bytes, and what was changed so that it can be read; "": nothing.
pub fn readable(file: &str, raw: &[u8]) -> (String, String) {
    let mut notes = Vec::new();
    let is_fc = file.to_ascii_lowercase().ends_with(".fc");
    let numbers = if is_fc { blobs_as_numbers(raw) } else { None };
    let (mut shown, blobs) = match numbers.filter(|own| own != raw) {
        Some(own) => {
            notes.push("CDATA fields shown as whole numbers".into());
            (own, 0)
        }
        None => blobs_as_hex(raw),
    };
    if blobs > 0 {
        notes.push(format!("{blobs} binary CDATA fields shown as size and hex bytes"));
    }
    let is_cut = shown.len() > LIMIT;
    if is_cut {
        // Written out as numbers or hex it is longer than the file: the two do not compare then.
        let is_as_filed = shown.len() == raw.len();
        shown.truncate(LIMIT);
        let (kept, file) = (thousands(LIMIT), thousands(raw.len()));
        notes.push(if is_as_filed {
            format!("only its beginning: {kept} bytes; the file has {file}")
        } else {
            format!("only its beginning: {kept} bytes of the text as it is shown here")
        });
    }
    let mut text = decoded(&shown).replace("\r\n", "\n").replace('\r', "\n").replace('\0', " ");
    if needs_indent(&text) {
        text = indented(&text);
    }
    if is_cut {
        text += "\n\n";
        text += CUT;
    }
    (text, notes.join("   |   "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_that_ends_in_an_open_tag_is_shown_too() {
        assert_eq!(indented("<a>\n<b>").lines().count(), 2);
        assert!(indented("<a><b>").contains("<b>"));
    }

    #[test]
    fn a_text_of_western_windows_keeps_its_dashes_and_quotes() {
        // "\u{93}" would be an invisible sign: the byte 0x93 is an opening quote there.
        assert_eq!(
            decoded(b"\x93caf\xE9\x94 \x96 5\x80"),
            "\u{201C}caf\u{E9}\u{201D} \u{2013} 5\u{20AC}"
        );
    }

    #[test]
    fn a_remark_does_not_end_in_its_own_beginning() {
        assert_eq!(
            pieces("<a><!--> b <c> --><d/></a>"),
            ["<a>", "<!--> b <c> -->", "<d/>", "</a>"]
        );
        assert_eq!(pieces("<!-- a --><b/>"), ["<!-- a -->", "<b/>"]);
    }

    #[test]
    fn a_field_and_its_value_stay_on_one_line() {
        let text = "<A><B>1</B><C></C><D/><E><F>x</></E></A>";
        let wanted = "<A>\n  <B>1</B>\n  <C></C>\n  <D/>\n  <E>\n    <F>x</>\n  </E>\n</A>";
        assert_eq!(readable("a.cfg", text.as_bytes()), (wanted.into(), String::new()));
        assert_eq!(readable("a.cfg", wanted.as_bytes()).0, wanted); // it stands in already
    }

    #[test]
    fn bytes_are_told_in_hex() {
        let raw = b"<a>CDATA[\x02\0\0\0\x01\xff]</a>";
        let (text, note) = readable("a.fc", raw); // not whole numbers
        assert_eq!(text, "<a>CDATA[2 bytes: 01 ff]</a>");
        assert!(note.starts_with("1 binary"));
        assert_eq!(blobs_as_hex(b"CDATA[\x09\0\0\0a]").1, 0); // it does not end there
        assert_eq!(blobs_as_hex(b"CDATA[\x09").1, 0);
    }

    #[test]
    fn a_fc_has_numbers() {
        let raw = b"<a>CDATA[\x08\0\0\0\x05\0\0\0\xff\xff\xff\xff]</a>";
        assert_eq!(readable("a.fc", raw).0, "<a>CDATA[8 5 -1]</a>");
        assert!(readable("a.rdp", raw).0.contains("8 bytes:"));
    }

    #[test]
    fn a_text_is_known_by_its_bytes() {
        assert!(looks_like_text(b"<a>1</a>\r\n") && looks_like_text(b"\xa9 2019"));
        assert!(looks_like_text(b"<a>CDATA[\x02\0\0\0\x01\xff]</a>"));
        assert!(!looks_like_text(b"DDS \x7c\0\0\0") && !looks_like_text(b""));
        assert!(!looks_like_text(b"abc\x01\x02"));
    }

    #[test]
    fn letters_of_windows_are_read_too() {
        assert_eq!(decoded(b"\xa9 2019"), "© 2019");
        assert_eq!(decoded("\u{feff}ä".as_bytes()), "ä");
    }
}
