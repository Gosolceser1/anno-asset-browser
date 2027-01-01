//! The places of a game's exe that our docs explain in tables, as one list: address, what the code there does, what our
//! program uses it for, what finds it again after an update, who confirmed it and where the long note stands. It is made
//! from the docs each time and never written by hand: what a row lacks is told in it, and is mended in the doc.
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use crate::exe::{Exe, number};
use crate::map;
use crate::notes::{DIGITS, game, without_addresses};
use crate::said;

const HEAD: &str = "address\tkind\tname\twhat the code does\twhat we use it for\tfinds it again\tconfirmed\tits section signed\tbuild\tthe long note\t\
     also in\tlacks";
const DAY: usize = 10; // letters of 2026-12-31
/// From here on the code of Anno 117 is harder to read and more often read wrong: such a row says so (AGENTS.md, 6).
pub const PROTECTED: u64 = 0x1_478E_D000;
const LONGEST: usize = 240; // letters of a cell; the whole of it stands in the doc
const HEADING: usize = 70; // letters of a heading
const DAYS: u64 = 86_400; // seconds

/// What a column of a table in a doc holds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Column {
    Address,
    Does,
    Use,
    Finds,
    Other,
}

/// What a table's own heading says of a column. One that is for two things counts for the first.
fn column(title: &str) -> Column {
    let title = title.to_lowercase();
    let has = |all: &[&str]| all.iter().any(|own| title.contains(own));
    if has(&["addr", "place"]) {
        Column::Address
    } else if has(&["does", "meaning", "what it is", "what the code", "what code"]) {
        Column::Does
    } else if has(&["viewer", "our program", "ours", "use"]) {
        Column::Use
    } else if has(&["find", "pattern"]) {
        Column::Finds
    } else {
        Column::Other
    }
}

/// The cells of a line of a table.
fn cells(line: &str) -> Vec<String> {
    let line = line.trim().trim_start_matches('|').replace("\\|", "\u{1}");
    let line = line.strip_suffix('|').unwrap_or(&line);
    line.split('|').map(|own| own.trim().replace('\u{1}', "|").replace('\t', " ")).collect()
}

fn is_line_below_heads(cells: &[String]) -> bool {
    cells.iter().all(|own| own.contains('-') && own.chars().all(|own| "-: ".contains(own)))
}

fn addresses(cell: &str) -> Vec<u64> {
    let mut found: Vec<u64> = Vec::new();
    for (at, _) in cell.match_indices("0x14") {
        let digits: String = cell[at + 2..].chars().take_while(char::is_ascii_hexdigit).collect();
        if let Ok(own) = u64::from_str_radix(&digits, 16)
            && digits.len() == DIGITS
            && !found.contains(&own)
        {
            found.push(own);
        }
    }
    found
}

/// Whether bytes of instructions stand in the text, in `.
fn has_bytes(text: &str) -> bool {
    text.split('`').skip(1).step_by(2).any(|own| {
        let plain: String = own.chars().filter(|own| !own.is_whitespace()).collect();
        plain.len() >= 8 && plain.chars().all(|own| own.is_ascii_hexdigit() || own == '?')
    })
}

/// The first day that is written in the text.
fn day(text: &str) -> Option<&str> {
    text.match_indices("20").map(|own| own.0).filter_map(|at| text.get(at..at + DAY)).find(|own| {
        own.bytes().enumerate().all(|(at, own)| match at {
            4 | 7 => own == b'-',
            _ => own.is_ascii_digit(),
        })
    })
}

/// Who confirmed it and when, as `files (Opus 5.6, Medium), 2026-12-31` or `confirmed 2026-12-31 by files (...)` says it.
fn signed(text: &str) -> Option<String> {
    // The name with the model and how hard it thinks in brackets behind it: `files (Opus 5.6, Medium)`.
    let name = |upto: &str| {
        let from = upto.rfind('(')?;
        let who = upto[..from].trim_end().rsplit([' ', '*', '.', ':', '(', '\n']).next()?;
        let (model, effort) = upto[from..].trim_matches(['(', ')']).split_once(", ")?;
        let is_word = |own: &str| !own.is_empty() && own.chars().all(char::is_alphabetic);
        let is_signature = is_word(who)
            && is_word(effort)
            && model.contains(|own: char| own.is_ascii_digit())
            && model.starts_with(char::is_uppercase);
        is_signature.then(|| format!("{who} {}", &upto[from..]))
    };
    let mut found: Option<(String, String)> = None;
    let mut take = |when: &str, who: Option<String>| {
        let is_later = found.as_ref().is_none_or(|own| {
            let is_better = who.is_some() && own.1 == "not signed";
            *when > *own.0 || (*when == *own.0 && is_better)
        });
        if is_later {
            found = Some((when.to_owned(), who.unwrap_or_else(|| "not signed".into())));
        }
    };
    for (at, own) in text.match_indices("), 20") {
        if let (Some(when), Some(who)) =
            (day(&text[at..(at + own.len() + DAY).min(text.len())]), name(&text[..=at]))
        {
            take(when, Some(who));
        }
    }
    let low = text.to_ascii_lowercase();
    for (at, own) in low.match_indices("confirmed ") {
        let rest = &text[at + own.len()..];
        let Some(when) = day(rest).filter(|own| rest.starts_with(own)) else { continue };
        let who = rest[DAY..].strip_prefix(" by ").and_then(|own| name(&own[..=own.find(')')?]));
        take(when, who);
    }
    found.map(|own| format!("{}, {}", own.0, own.1))
}

/// A row of a table, as it stands in a doc.
#[derive(Clone, Debug, Default)]
struct Row {
    does: String,
    used: String,
    finds: String,
    /// Who confirmed this very place.
    signed: Option<String>,
    /// Who signed the entry that it stands in: that the entry was read, not that this place was.
    section: Option<String>,
    place: String,
}

impl Row {
    fn lacks(&self) -> Vec<&'static str> {
        let mut all = Vec::new();
        for (own, what) in [(&self.does, "what it does"), (&self.used, "what we use it for")] {
            if own.trim_matches(['-', '—', '?', ' ']).is_empty() {
                all.push(what);
            }
        }
        if self.finds.is_empty() {
            all.push("what finds it again");
        }
        match &self.signed {
            None => all.push("confirmed for this place"),
            Some(own) if own.ends_with("not signed") => all.push("who confirmed it"),
            Some(_) => {}
        }
        all
    }
}

#[derive(Default)]
struct Found {
    rows: BTreeMap<u64, Vec<Row>>,
    /// Rows of tables of which nothing says whose game they are.
    of_no_game: usize,
}

/// The first sentence, or as much of it as a list bears.
fn short(text: &str) -> String {
    let end = text.match_indices(['.', ';']).map(|own| own.0).find(|&at| {
        at > LONGEST / 4
            && text[at + 1..].starts_with(' ')
            && text[..at].matches('`').count() % 2 == 0
    });
    let own = &text[..end.map_or(text.len(), |at| at + 1)];
    match own.char_indices().nth(LONGEST) {
        Some((at, _)) => format!("{}...", own[..at].trim_end()),
        None => own.to_owned(),
    }
}

/// The lines of a doc, with nothing for those that are quoted code: a # there is no heading, a | no table.
fn lines_of(text: &str) -> Vec<&str> {
    let mut fence: Option<&str> = None;
    let one = |line| {
        let own = str::trim_start(line);
        let mark = ["```", "~~~"].into_iter().find(|mark| own.starts_with(mark));
        match (fence, mark) {
            (None, None) => return line,
            (None, Some(_)) => fence = mark,
            (Some(_), _) if fence == mark => fence = None,
            _ => {}
        }
        ""
    };
    text.lines().map(one).collect()
}

/// Where the entries of a doc begin: at each heading that is not below the entry before it, and is not that of a table,
/// which belongs to what stands before it. A job is always one of its own.
fn entries(lines: &[&str]) -> Vec<usize> {
    let (mut found, mut depth) = (Vec::new(), usize::MAX);
    for (at, line) in lines.iter().enumerate().filter(|own| own.1.starts_with('#')) {
        let own = line.bytes().take_while(|own| *own == b'#').count();
        let words = line[own..].trim_start().to_lowercase();
        let of_job = words.strip_prefix("job ").unwrap_or_default();
        let is_job = of_job.starts_with(|own: char| own.is_ascii_digit());
        let is_title = found.is_empty();
        if is_job || own <= depth && (is_title || !words.contains("table")) {
            found.push(at);
            // Below a title each part is an entry.
            depth = if is_title || own == 1 { own + 1 } else { own };
        }
    }
    found
}

/// Who confirmed the *address* in the words of its entry: a sentence that names it has the mark or the signature.
fn named(words: &[&str], address: u64) -> Option<String> {
    let name = format!("{address:#x}");
    let with_it = words.iter().filter(|own| own.contains(&name));
    with_it
        .flat_map(|own| own.split(". "))
        .filter(|own| own.contains(&name))
        .filter_map(signed)
        .max()
}

/// The name of a doc with the beginning of the heading, to look for there.
fn place(name: &str, heading: &str) -> String {
    let own: String = heading.trim_start_matches('#').trim().chars().take(HEADING).collect();
    format!("docs/{name}: {}", own.trim_end().replace('\t', " "))
}

/// The rows of a doc. *name*: its path from the folder docs on.
fn of_doc(name: &str, text: &str, is_117: bool, found: &mut Found) {
    let of_path = game(&name.to_lowercase());
    let lines = lines_of(text);
    let entries = entries(&lines);
    let (mut of_heading, mut section) = (None, None);
    let mut heads: Option<Vec<Column>> = None;
    for (at, line) in lines.iter().enumerate() {
        if line.starts_with('#') {
            of_heading = game(line).or(of_heading);
            heads = None;
            if entries.contains(&at) {
                section = None;
            }
            continue;
        }
        if !line.trim_start().starts_with('|') {
            heads = None;
            continue;
        }
        let cells = cells(line);
        let Some(columns) = &heads else {
            heads = Some(cells.iter().map(|own| column(own)).collect());
            continue;
        };
        if is_line_below_heads(&cells) || columns.first() != Some(&Column::Address) {
            continue;
        }
        let all = cells.first().map(|own| addresses(own)).unwrap_or_default();
        if all.is_empty() {
            continue;
        }
        match of_path.or_else(|| game(&without_addresses(line))).or(of_heading) {
            Some(own) if own == is_117 => {}
            Some(_) => continue,
            None => {
                found.of_no_game += 1;
                continue;
            }
        }
        let (heading, words, of_section) = section.get_or_insert_with(|| {
            let next = entries.partition_point(|own| *own < at);
            let from = next.checked_sub(1).map_or(0, |own| entries[own]);
            let end = entries.get(next).copied().unwrap_or(lines.len());
            let words = lines[from..end].iter().filter(|own| !own.trim_start().starts_with('|'));
            let words: Vec<&str> = words.copied().collect();
            // Else the day of its heading, which is the day it was written.
            let own = signed(&words.join("\n"));
            let own = own.or_else(|| day(lines[from]).map(|own| format!("{own}, not signed")));
            (lines[from], words, own)
        });
        let cell = |which: Column| {
            let own = columns.iter().zip(&cells).filter(|own| *own.0 == which);
            own.map(|own| own.1.as_str())
                .filter(|own| !own.is_empty())
                .collect::<Vec<_>>()
                .join("; ")
        };
        let mut finds = cell(Column::Finds);
        if finds.is_empty() && has_bytes(line) {
            finds = "the bytes beside it in the long note".into();
        }
        let row = Row {
            does: cell(Column::Does),
            used: cell(Column::Use),
            finds,
            signed: signed(line),
            section: of_section.clone(),
            place: place(name, heading),
        };
        for own in all {
            let mut row = row.clone();
            row.signed = row.signed.or_else(|| named(words, own));
            found.rows.entry(own).or_default().push(row);
        }
    }
}

/// The day on which the exe was linked, as docs write one.
fn linked(exe: &Exe) -> String {
    let at = number(&exe.data, 0x3C).map_or(0, |own| u32::from_le_bytes(own) as usize);
    let when = number(&exe.data, at + 8).map_or(0, u32::from_le_bytes);
    // Days since 1970 as a day of the calendar: eras of 400 years that begin in March.
    let days = u64::from(when) / DAYS + 719_468;
    let (era, of_era) = (days / 146_097, days % 146_097);
    let years = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * years + years / 4 - years / 100);
    let month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    format!("{:04}-{month:02}-{day:02}", era * 400 + years + u64::from(month <= 2))
}

/// A name of a function or a class that the text has in `.
fn name(text: &str) -> &str {
    let is_name = |own: &&str| {
        own.contains("::") && own.chars().all(|own| own.is_alphanumeric() || "_:~<>".contains(own))
    };
    text.split('`').skip(1).step_by(2).find(is_name).unwrap_or("")
}

/// What is at an address. Nothing of the exe's code is read for it.
fn kind(exe: &Exe, address: u64) -> String {
    if !(exe.base..exe.end).contains(&address) {
        return "no place of this exe".into();
    }
    if !exe.in_code(address) {
        return "data".into();
    }
    match exe.function(address).first() {
        Some(own) if own.0 == address => "function".into(),
        Some(own) => format!("in {:#x}", own.0),
        None => "code".into(),
    }
}

/// Writes the register of one game to *to*, and says how many rows lack what.
pub fn write(exe: &Exe, project: &Path, is_117: bool, to: &Path) -> Result<String, String> {
    let docs = project.join("docs");
    let mut found = Found::default();
    for path in said::newest(&docs, &[".md"], &["names", "plans"]) {
        let Ok(bytes) = std::fs::read(&path) else { continue };
        let name = path.strip_prefix(&docs).unwrap_or(&path).to_string_lossy().replace('\\', "/");
        of_doc(&name, &String::from_utf8_lossy(&bytes), is_117, &mut found);
    }
    let (linked, build) = (linked(exe), map::build(exe));
    let mut text = format!(
        "# Made by `anno_research {} register` from the tables of the docs; never by hand. The exe: linked {linked}, \
         {build}\n{HEAD}\n",
        if is_117 { "117" } else { "1800" }
    );
    let (mut lacking, mut whole) = (BTreeMap::<&str, usize>::new(), 0);
    for (address, rows) in &mut found.rows {
        // The one that says most; of equals the one that was confirmed last.
        rows.sort_by(|one, two| {
            (one.lacks().len(), &two.signed, &two.section).cmp(&(
                two.lacks().len(),
                &one.signed,
                &one.section,
            ))
        });
        let own = &rows[0];
        let mut lacks = own.lacks();
        // What was confirmed before this exe was linked was read in another one.
        let is_of_this = own.signed.as_deref().is_some_and(|own| own[..DAY] >= *linked);
        if own.signed.is_some() && !is_of_this {
            lacks.push("confirmed in an older exe");
        }
        whole += usize::from(lacks.is_empty());
        lacks.iter().for_each(|own| *lacking.entry(own).or_default() += 1);
        let mut also: Vec<&str> = rows[1..].iter().map(|own| own.place.as_str()).collect();
        also.retain(|one| *one != own.place);
        also.dedup();
        let _ = writeln!(
            text,
            "{address:#x}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            if is_117 && *address >= PROTECTED {
                "(protected part)".into()
            } else {
                kind(exe, *address)
            },
            name(&own.does),
            short(&own.does),
            short(&own.used),
            short(&own.finds),
            own.signed.as_deref().unwrap_or(""),
            own.section.as_deref().unwrap_or(""),
            if is_of_this { linked.as_str() } else { "" },
            own.place,
            also.join("; "),
            lacks.join(", ")
        );
    }
    std::fs::write(to, text).map_err(|why| format!("{}: {why}", to.display()))?;
    let mut told = format!("{} places, {whole} of them lack nothing\n", found.rows.len());
    for (what, many) in lacking {
        let _ = writeln!(told, "{many} lack: {what}");
    }
    if found.of_no_game > 0 {
        let _ = writeln!(
            told,
            "{} rows left out: nothing says of which game they are",
            found.of_no_game
        );
    }
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = "# Anno 1800\n## How a door opens\nRead by files (Opus 5.6, Medium), 2026-12-31.\n\
        | Address · bytes | What code does | Viewer use | Finds again |\n|---|---|---|---|\n\
        | `0x140001000` | `Door::Open` turns it \\| or not | `door.rs` | `48 8b 05 11` |\n\
        | `0x140002000`, `0x140003000` `8b 41 18 c3` | waits | | |\n\
        ## Anno 117\n| Address | What it does |\n|---|---|\n| 0x140004000 | confirmed 2026-12-30: closes |\n";

    #[test]
    fn the_tables_of_a_doc() {
        let mut found = Found::default();
        of_doc("shared/doors.md", DOC, false, &mut found);
        let all: Vec<u64> = found.rows.keys().copied().collect();
        assert_eq!(all, [0x1_4000_1000, 0x1_4000_2000, 0x1_4000_3000]);
        let own = &found.rows[&0x1_4000_1000][0];
        assert_eq!(name(&own.does), "Door::Open");
        assert!(own.does.contains("it | or"), "{own:?}");
        // The signature is that of the entry, and says nothing of this place.
        assert_eq!(own.lacks(), ["confirmed for this place"]);
        assert_eq!(own.place, "docs/shared/doors.md: How a door opens");
        assert_eq!(own.signed, None);
        assert_eq!(own.section.as_deref(), Some("2026-12-31, files (Opus 5.6, Medium)"));
        let lacks = found.rows[&0x1_4000_3000][0].lacks();
        assert_eq!(lacks, ["what we use it for", "confirmed for this place"]);
        let mut found = Found::default();
        of_doc("shared/doors.md", DOC, true, &mut found);
        assert_eq!(found.rows.len(), 1);
        let own = &found.rows[&0x1_4000_4000][0];
        assert_eq!(own.signed.as_deref(), Some("2026-12-30, not signed"));
        assert!(own.lacks().contains(&"who confirmed it"));
        // A smaller heading belongs to the entry, whose day counts.
        let doc = "# Anno 117\n## Job 7 (2026-12-28)\n## Table\n| Address | What it does |\n|---|---|\n| 0x140005000 | a |\n";
        let mut found = Found::default();
        of_doc("shared/doors.md", doc, true, &mut found);
        let own = &found.rows[&0x1_4000_5000][0];
        assert_eq!((&own.signed, own.section.as_deref()), (&None, Some("2026-12-28, not signed")));
        assert_eq!(own.place, "docs/shared/doors.md: Job 7 (2026-12-28)");
    }

    /// One mark for one place confirms that one; quoted code has no headings; a job begins below any heading.
    #[test]
    fn a_mark_is_for_the_place_that_it_names() {
        let doc = "# Anno 117\n## Job 7\nOf two. 0x140001000 confirmed 2026-12-30 by files (Opus 5.6, Medium). \
            And 0x140002000 waits.\n```text\n#endif\n| 0x140009000 | a |\n```\n| Address | What it does |\n|---|---|\n\
            | 0x140001000 | a |\n| 0x140002000 | b |\n# Left over\nmain (Fable 5.2, Max), 2026-12-31\n## Job 8\n\
            | Address | What it does |\n|---|---|\n| 0x140003000 | c |\n";
        let mut found = Found::default();
        of_doc("shared/doors.md", doc, true, &mut found);
        let all: Vec<_> = found.rows.iter().map(|own| (*own.0, own.1[0].clone())).collect();
        assert_eq!(all.len(), 3);
        assert_eq!(all[0].1.signed.as_deref(), Some("2026-12-30, files (Opus 5.6, Medium)"));
        assert_eq!(all[1].1.signed, None);
        assert!(all[1].1.place.ends_with("Job 7"), "{:?}", all[1].1.place);
        assert!(all[2].1.place.ends_with("Job 8") && all[2].1.section.is_none(), "{:?}", all[2].1);
    }

    #[test]
    fn a_later_word_counts() {
        let text = "confirmed 2026-12-27, later confirmed 2026-12-31 by checks (Opus 5.6, Medium)";
        assert_eq!(signed(text).as_deref(), Some("2026-12-31, checks (Opus 5.6, Medium)"));
        assert_eq!(signed("read on 2026-12-31"), None);
        assert_eq!(signed("done by hand (+0x50 set, reset), 2026-12-31"), None);
        let text = "checked (main (Fable 5.2, Max), 2026-12-30)";
        assert_eq!(signed(text).as_deref(), Some("2026-12-30, main (Fable 5.2, Max)"));
    }
}
