//! What the jobs write into the Output page: amounts, tables, and how an extraction went, in the
//! words of the Python program (app/job_bar.py, `_table` and the reports of
//! app/anno_rda_extract.py).
use std::collections::HashMap;
use std::time::Duration;

use anno_files::extract::islands::{FOLDER, Islands};
use anno_files::extract::sizes::{Amount, Folders};
use anno_files::extract::{Checked, PROFILES, Progress, Report, Whole};
use anno_files::inspect::{Audit, Compared, Differs, Layer, Layers, Named, Sums, Told};

use super::list::thousands;

const SHOWN: usize = 20; // problems of one kind that are named

pub fn size(bytes: u64) -> String {
    let mut own = bytes as f64;
    for unit in ["B", "KiB", "MiB", "GiB"] {
        if own < 1024.0 {
            return if unit == "B" { format!("{bytes} B") } else { format!("{own:.1} {unit}") };
        }
        own /= 1024.0;
    }
    format!("{own:.1} TiB")
}

fn time_left(seconds: u64) -> String {
    let minutes = (seconds as f64 / 60.0).round() as u64;
    match (seconds, minutes) {
        (0..60, _) => format!("{seconds} s left"),
        (_, 0..60) => format!("{minutes} min left"),
        _ => format!("{} h {} min left", minutes / 60, minutes % 60),
    }
}

/// `Extract Bakery · 13 of 18 files · 72 % · 5 s left`
pub fn progress(name: &str, (own, what): (Progress, &str), since: Duration) -> String {
    let mut parts = vec![name.into()];
    parts.push(format!("{} of {} {what}", thousands(own.done), thousands(own.all)));
    let share = (100 * own.done).checked_div(own.all); // None: of nothing
    parts.extend(share.map(|own| format!("{} %", own.min(100))));
    let left = since.as_secs_f64() * (own.all - own.done.min(own.all)) as f64;
    if own.done > 0 && left > 0.0 {
        parts.push(time_left((left / own.done as f64).ceil() as u64));
    }
    parts.join(" · ")
}

/// A table; the columns that *right* names have their text at the right.
pub(super) fn table(heads: &[&str], right: &[usize], rows: &[Vec<String>]) -> Vec<String> {
    let wide = |own: &str| own.chars().count();
    let widths: Vec<usize> = (0..heads.len())
        .map(|at| rows.iter().map(|row| wide(&row[at])).chain([wide(heads[at])]).max().unwrap_or(0))
        .collect();
    let line = |row: &[String]| {
        let cells = row.iter().zip(&widths).enumerate().map(|(at, (text, &wide))| {
            if right.contains(&at) { format!("{text:>wide$}") } else { format!("{text:<wide$}") }
        });
        format!("  {}", cells.collect::<Vec<_>>().join("  "))
    };
    let heads: Vec<String> = heads.iter().map(|own| (*own).into()).collect();
    let rules: Vec<String> = widths.iter().map(|&own| "-".repeat(own)).collect();
    [&heads, &rules].into_iter().chain(rows).map(|own| line(own)).collect()
}

pub fn profiles(game: &str, amounts: &[Amount]) -> Vec<String> {
    let rows = PROFILES.iter().zip(amounts).map(|(own, &(files, bytes))| {
        vec![own.name.into(), thousands(files), size(bytes), own.about.into()]
    });
    let rows: Vec<Vec<String>> = rows.collect();
    let mut lines = vec![format!("profiles for {game}"), String::new()];
    lines.extend(table(&["name", "files", "size", "what"], &[1, 2], &rows));
    lines
}

const BAR: f64 = 28.0;

pub fn folders(
    (game, filters): (&str, &str),
    own: &Folders,
    (depth, most): (usize, usize),
) -> Vec<String> {
    let (files, bytes) = own.all;
    let many = own.folders.len();
    let peak = own.folders.first().map_or(1, |own| own.1.1).max(1) as f64;
    let rows = own.folders.iter().take(most).map(|(name, (files, size_of))| {
        let share = 100.0 * *size_of as f64 / bytes.max(1) as f64;
        let long = (BAR * *size_of as f64 / peak).round().max(1.0) as usize;
        let bar = if *size_of == 0 { String::new() } else { "#".repeat(long) };
        vec![name.clone(), thousands(*files), size(*size_of), format!("{share:4.1}%"), bar]
    });
    let rows: Vec<Vec<String>> = rows.collect();
    let (files, all, many_told) = (thousands(files), size(bytes), thousands(many));
    let mut lines = vec![
        format!("sizes for {game}   [{filters}]"),
        format!("  {files} files, {all} across {many_told} folders at depth {depth}"),
        String::new(),
    ];
    lines.extend(table(&["folder", "files", "size", "share", ""], &[1, 2, 3], &rows));
    if many > most {
        lines.push(format!("  … {} more folders", thousands(many - most)));
    }
    lines.extend([String::new(), "  largest files".into()]);
    lines.extend(
        own.largest.iter().map(|(bytes, name)| format!("    {:>10}  {name}", size(*bytes))),
    );
    lines
}

/// So many of *all*, and how many more there are.
fn some<T>(what: &str, all: &[T], line: impl Fn(&T) -> String) -> Vec<String> {
    if all.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![String::new(), format!("{} {what}:", thousands(all.len()))];
    lines.extend(all.iter().take(SHOWN).map(|own| format!("  {}", line(own))));
    if all.len() > SHOWN {
        lines.push(format!("  … {} more", thousands(all.len() - SHOWN)));
    }
    lines
}

fn problems(all: &[(String, String)]) -> Vec<String> {
    some("problems", all, problem)
}

/// What is wrong with a file. What is said of a damaged archive begins with its name already.
pub fn problem((name, why): &(String, String)) -> String {
    if why.starts_with(name.as_str()) { why.clone() } else { format!("{name}: {why}") }
}

/// The files inside the maps.
pub fn islands(own: &Islands, is_trial: bool) -> Vec<String> {
    let what = if is_trial { "would unpack" } else { "unpacked" };
    let [files, maps] = [own.files, own.maps].map(thousands);
    let told = format!("{what}  {files} files of {maps} maps, {}, into {FOLDER}", size(own.bytes));
    let xml = (own.xml > 0).then(|| format!("and      {} of them as XML too", thousands(own.xml)));
    [String::new(), told].into_iter().chain(xml).chain(problems(&own.failed)).collect()
}

/// What was written of one archive.
pub fn archive(own: &Whole, is_trial: bool) -> String {
    let what = if is_trial { "to write" } else { "written" };
    let (at, of, name) = (own.at, own.of, own.name);
    format!(
        "  [{at:>2}/{of}] {name:<27} {:>7} {what}  {:>10}",
        thousands(own.files),
        size(own.bytes)
    )
}

pub fn extraction(own: &Report, is_trial: bool) -> Vec<String> {
    let what = if is_trial { "would write" } else { "written" };
    let mut lines = vec![format!("{what}  {} files, {}", thousands(own.written), size(own.bytes))];
    if own.kept > 0 {
        lines.push(format!("kept     {} files that were there", thousands(own.kept)));
    }
    if own.spared > 0 {
        let many = thousands(own.spared);
        lines.push(format!("left     {many} files that were there: the damaged archive could"));
        lines.push("         have newer ones, also of the files that were written now".into());
    }
    if own.undeleted > 0 {
        let many = thousands(own.undeleted);
        lines.push(format!("stay     {many} files that the game has deleted: the damaged"));
        lines.push("         archive could have them again".into());
    }
    if own.deleted > 0 {
        let what = if is_trial { "would go" } else { "removed" };
        let many = thousands(own.deleted);
        lines.push(format!("{what}  {many} files that the game has deleted"));
    }
    let mut types: Vec<_> = own.types.iter().collect();
    types.sort_by_key(|own| std::cmp::Reverse(own.1.1));
    let rows = types.into_iter().map(|(kind, &(files, bytes))| {
        let kind = if kind.is_empty() { "(none)".into() } else { format!(".{kind}") };
        vec![kind, thousands(files), size(bytes)]
    });
    let rows: Vec<Vec<String>> = rows.collect();
    if !rows.is_empty() {
        lines.push(String::new());
        lines.extend(table(&["type", "files", "size"], &[1, 2], &rows));
    }
    lines.extend(problems(&own.failed));
    lines
}

/// The last line of a comparison, as Python ends it. None: it was stopped, so nobody knows.
pub fn clean(is_clean: bool, is_stopped: bool) -> Option<String> {
    (!is_stopped).then(|| format!("  clean: {}", if is_clean { "yes" } else { "no" }))
}

/// How many files should be in the folder, and how many are: *extra* are not of the game.
pub fn counted(own: &Checked, extra: usize) -> String {
    let there = own.expected - own.missing.len() + extra;
    format!("  expected {} files, found {}", thousands(own.expected), thousands(there))
}

/// What is wrong with a file of the folder that the game has too.
fn unlike(own: &Differs) -> String {
    let [wanted, there] = own.sizes.map(|own| thousands(own as usize));
    if wanted == there {
        return format!("other contents, {there} B");
    }
    format!("expected {wanted} B, found {there} B")
}

pub fn checked(own: &Checked) -> Vec<String> {
    let mut lines =
        vec![String::new(), format!("verified  {} files are as in the game", thousands(own.same))];
    lines.extend(some("files are missing", &own.missing, Clone::clone));
    let line = |own: &Differs| format!("{}  {}", own.name, unlike(own));
    lines.extend(some("files differ", &own.different, line));
    lines.extend(problems(&own.unread));
    lines
}

/// Every difference in a line of its own: its kind, the file, and how it differs or why it could
/// not be read.
pub fn differences(own: &Checked, extra: &[String]) -> String {
    let mut text = String::from("kind\tpath\twhy\n");
    let kinds = [("missing", &own.missing[..]), ("extra", extra)];
    for (kind, all) in kinds {
        text.extend(all.iter().map(|own| format!("{kind}\t{own}\t\n")));
    }
    let line = |own: &Differs| format!("different\t{}\t{}\n", own.name, unlike(own));
    text.extend(own.different.iter().map(line));
    text.extend(own.unread.iter().map(|(name, why)| format!("unreadable\t{name}\t{why}\n")));
    text
}

/// What an extracted folder has and the game does not.
pub fn extra(all: &[String]) -> Vec<String> {
    // Pictures that an extraction converted are among them: the game has only the .dds.
    let what =
        "files are not in the game (converted pictures, of an older version, or added by hand)";
    some(what, all, Clone::clone)
}

/// An archive in a table: its name, what is counted in it, and whether it is good.
pub fn archives(all: &[Audit], are_tried: bool) -> Vec<String> {
    let rows = all.iter().map(|own| {
        if own.problem.is_some() {
            let empty = || "-".to_string();
            return vec![own.name.clone(), empty(), empty(), empty(), empty(), "ERROR".into()];
        }
        let good = own.tried - own.wrong.len();
        let tried = if are_tried { format!("{good}/{}", own.tried) } else { "-".into() };
        let result = if own.is_good() { "ok" } else { "FAIL" };
        let (blocks, entries) = (thousands(own.blocks), thousands(own.entries));
        vec![own.name.clone(), blocks, entries, thousands(own.deleted), tried, result.into()]
    });
    let rows: Vec<Vec<String>> = rows.collect();
    let heads = ["archive", "blocks", "entries", "deleted", "sample", "result"];
    let mut lines = table(&heads, &[1, 2, 3, 4], &rows);
    lines.extend(faults(all));
    lines.push(String::new());
    let bad = all.iter().filter(|own| !own.is_good()).count();
    lines.push(match (bad, are_tried) {
        (0, true) => "  all archives read cleanly and every sampled member matched".into(),
        (0, false) => "  all archives read cleanly".into(),
        _ => format!("  {bad} archive(s) need attention"),
    });
    lines.push(totals(all));
    lines
}

fn faults(all: &[Audit]) -> Vec<String> {
    let mut lines = Vec::new();
    for own in all {
        let name = &own.name;
        lines.extend(own.problem.iter().map(|why| format!("  {name}: {why}")));
        lines.extend(own.wrong.iter().map(|why| format!("  {why}")));
        if own.problem.is_none() && own.unexplained() != 0 {
            lines.push(format!("  {name}: {} bytes belong to nothing", own.unexplained()));
        }
    }
    lines
}

fn totals(all: &[Audit]) -> String {
    let sum = |own: fn(&Audit) -> usize| thousands(all.iter().map(own).sum());
    let (entries, deleted) = (sum(|own| own.entries), sum(|own| own.deleted));
    let blocks = sum(|own| own.blocks);
    format!("  {} archives, {blocks} blocks, {entries} entries, {deleted} tombstones", all.len())
}

/// Where every byte of the archives belongs.
pub fn budget(all: &[Audit]) -> Vec<String> {
    let rows = all.iter().map(|own| {
        let result = if own.is_good() { "ok" } else { "FAIL" };
        let counts = [own.blocks, own.entries + own.deleted].map(thousands);
        let [blocks, entries] = counts;
        let rest = own.unexplained();
        let sign = if rest < 0 { '-' } else { '+' };
        let rest = format!("{sign}{}", thousands(rest.unsigned_abs() as usize));
        let name = own.name.clone();
        vec![name, blocks, entries, size(own.files), size(own.lists), rest, result.into()]
    });
    let rows: Vec<Vec<String>> = rows.collect();
    let heads = ["archive", "blocks", "entries", "data", "dirs", "delta", "result"];
    let mut lines = table(&heads, &[1, 2, 3, 4, 5], &rows);
    lines.extend(faults(all));
    let good = all.iter().filter(|own| own.is_good()).count();
    lines.push(String::new());
    if good < all.len() {
        lines.push(format!("  {} archive(s) failed the chain audit", all.len() - good));
    }
    lines.push(format!(
        "  {good}/{} descriptor chains close (header + data + directories + 32-byte descriptors \
         = file size)",
        all.len()
    ));
    lines
}

/// The archives as the game lays them on each other: the last one that has a file counts.
/// *list*: the game's own list that gives the order, and the archives that it does not name.
pub fn order(game: &str, folder: &str, all: &[Audit], list: (&str, &[String])) -> Vec<String> {
    let (place, unnamed) = list;
    let rows = all.iter().enumerate().map(|(at, own)| {
        let counts = [own.blocks, own.entries, own.deleted].map(thousands);
        let listed = if unnamed.contains(&own.name) { "no" } else { "yes" };
        let mut row = vec![at.to_string(), own.name.clone(), listed.into(), size(own.size)];
        row.extend(counts);
        row
    });
    let rows: Vec<Vec<String>> = rows.collect();
    let mut lines = vec![game.to_string(), format!("  install  {folder}")];
    lines.extend([format!("  order    {place}"), String::new()]);
    let heads = ["#", "archive", "listed", "size", "blocks", "entries", "deleted"];
    lines.extend(table(&heads, &[0, 3, 4, 5, 6], &rows));
    lines.extend(faults(all));
    let bytes = size(all.iter().map(|own| own.size).sum());
    lines.extend([String::new(), format!("{}, {bytes}", totals(all))]);
    lines
}

/// What the game is made of. *told* is what its own list of files says.
pub fn info(
    game: &str,
    folder: &str,
    all: &[Audit],
    told: &Result<Told, String>,
    free: Option<u64>,
) -> Vec<String> {
    let bytes = size(all.iter().map(|own| own.size).sum());
    let mut lines = vec![game.to_string(), format!("  install      {folder}")];
    lines.push(format!("  archives     {}  ({bytes})", thousands(all.len())));
    match told {
        Ok(own) => {
            lines.push(format!("  its list     {}", own.place.display()));
            lines.push(format!("  names there  {} archives", thousands(own.archives)));
            if !own.unnamed.is_empty() {
                lines.push(format!("  not named    {}  (read last)", own.unnamed.join(", ")));
            }
            let [live, deleted, inside, nested] =
                [own.live, own.deleted, own.in_blocks, own.nested].map(thousands);
            lines.push(format!("  files there  {live}, and {deleted} that are taken away"));
            lines.push(format!("               {inside} of them lie in blocks of many files"));
            lines.push(format!("               {nested} of them lie inside of another file"));
            lines.push(format!("  unpacked     {}", size(own.bytes)));
        }
        Err(why) => lines.push(format!("  its list     {why}")),
    }
    lines.extend(free.map(|own| format!("  free there   {}", size(own))));
    lines.extend(faults(all));
    lines
}

pub fn compared(own: &Compared) -> Vec<String> {
    let [new, gone] = [&own.new, &own.gone].map(|own| thousands(own.len()));
    let changed = thousands(own.changed.len());
    let same = thousands(own.same);
    let mut lines =
        vec![format!("  new {new}   gone {gone}   changed {changed}   the same {same}")];
    lines.extend(some("files are new", &own.new, Clone::clone));
    lines.extend(some("files are gone", &own.gone, Clone::clone));
    let line = |own: &Differs| {
        let [one, next] = own.sizes.map(|own| thousands(own as usize));
        let why = if one == next { "content" } else { "size" };
        format!("{}  {one} B vs {next} B ({why})", own.name)
    };
    lines.extend(some("files are changed", &own.changed, line));
    lines.extend(problems(&own.unread));
    lines.extend(clean(own.is_clean(), own.is_stopped));
    lines
}

/// Each file once, where it stands first, with how often it is named: a second .cfg that names it
/// makes it no second file.
fn once(all: &[(String, String)]) -> Vec<(&(String, String), usize)> {
    let (mut found, mut places) = (Vec::<(&(String, String), usize)>::new(), HashMap::new());
    for own in all {
        let place = *places.entry(&own.0).or_insert(found.len());
        match found.get_mut(place) {
            Some(one) => one.1 += 1,
            None => found.push((own, 1)),
        }
    }
    found
}

pub fn named(own: &Named) -> Vec<String> {
    let names: usize = own.kinds.values().sum();
    let (cfgs, props, names) = (thousands(own.cfgs), thousands(own.props), thousands(names));
    let kinds = own.kinds.iter().map(|own| format!("{} {}", own.0, thousands(*own.1)));
    let [ifo, fc] = own.beside.map(thousands);
    let mut lines = vec![
        format!("  .cfg files {cfgs}   props {props}   names of files {names}"),
        format!("  of each kind: {}", kinds.collect::<Vec<_>>().join(", ")),
        format!("  with an .ifo beside them: {ifo}, with an .fc: {fc}"),
    ];
    let line = |((name, from), many): &(&(String, String), usize)| {
        let many = if *many > 1 { format!(" ×{many}") } else { String::new() };
        format!("{name}{many}   (from {from})")
    };
    lines.extend(some("files are missing in this folder", &once(&own.missing), line));
    // As the Python report explains them (cmd_blendercheck of app/anno_rda_extract.py).
    let absent = "names are absent from the shipped game too (dev, dummy or source-only names; \
                  extraction cannot provide them)";
    lines.extend(some(absent, &once(&own.absent), line));
    lines.extend(problems(&own.unread));
    if own.is_clean() {
        lines.push("  Every file that the game ships for them is there".into());
    }
    lines
}

pub fn sums_written(own: &Sums, list: &str) -> Vec<String> {
    if own.is_stopped {
        return vec!["stopped; no list was written".into()];
    }
    let mut lines =
        vec![format!("hashed {} files  {}", thousands(own.files), size(own.bytes)), list.into()];
    lines.extend(problems(&own.unread));
    lines
}

pub fn sums(own: &Sums) -> Vec<String> {
    let (listed, same) = (thousands(own.listed), thousands(own.files));
    let mut lines = vec![format!("  listed {listed} files, {same} are as listed")];
    lines.extend(some("files are missing", &own.missing, Clone::clone));
    lines.extend(some("files are not listed", &own.extra, Clone::clone));
    lines.extend(some("files are changed", &own.changed, Clone::clone));
    lines.extend(problems(&own.unread));
    lines.extend(clean(own.is_clean(), own.is_stopped));
    lines
}

/// The files with *text* in their names, and what each archive has of them.
pub fn found(text: &str, all: &[Layers], most: usize) -> Vec<String> {
    let mut lines = vec![format!("{} match(es) for '{text}'   [everything]", thousands(all.len()))];
    if all.len() > most {
        lines.push(format!("  showing the first {most}"));
    }
    lines.push(String::new());
    if all.is_empty() {
        lines.push("  nothing matched; try a shorter part or a pattern like *island*".into());
    }
    let size_of = |own: &Layer, gone: &str| own.entry.map_or(gone.into(), |own| size(own.2));
    for (name, layers) in all.iter().take(most) {
        lines.push(format!("  {name}"));
        let last = layers.iter().rev().take(1);
        lines.extend(
            last.map(|own| format!("    final    {:<10} {}", size_of(own, "deleted"), own.archive)),
        );
        lines.extend(
            layers
                .iter()
                .map(|own| format!("    {:>10}  {}", size_of(own, "tombstone"), own.archive)),
        );
    }
    lines
}

/// The date and the time (UTC) of so many seconds since 1970 (days to civil, H. Hinnant).
fn date(seconds: u64) -> String {
    if seconds == 0 {
        return "-".into();
    }
    let (days, rest) = ((seconds / 86400) as i64 + 719_468, seconds % 86400);
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year + year / 4 - year / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 { shifted + 3 } else { shifted - 9 };
    let year = year + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02}", rest / 3600, rest % 3600 / 60)
}

pub fn layers(name: &str, all: &[Layer]) -> Vec<String> {
    let rows = all.iter().enumerate().map(|(at, own)| {
        let (state, rest) = match own.entry {
            None => ("tombstone", [(); 4].map(|()| String::new())),
            Some((at, stored, bytes, time)) => {
                let [at, stored, bytes] = [at, stored, bytes].map(|own| thousands(own as usize));
                ("live", [at, stored, bytes, date(time)])
            }
        };
        let mut row = vec![at.to_string(), own.archive.clone(), state.into()];
        row.extend(rest);
        row
    });
    let rows: Vec<Vec<String>> = rows.collect();
    let mut lines = vec![name.to_string(), String::new()];
    let heads = ["#", "archive", "state", "offset", "stored", "size", "made (UTC)"];
    lines.extend(table(&heads, &[0, 3, 4, 5], &rows));
    lines.push(String::new());
    lines.extend(all.last().map(|own| match own.entry {
        None => format!("  final: deleted by {}", own.archive),
        Some(entry) => format!("  final: {} from {}", size(entry.2), own.archive),
    }));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_file_stands_once() {
        let own = |name: &str| (name.to_owned(), "x.cfg".to_owned());
        let other = ("a.prp".to_owned(), "y.cfg".to_owned());
        let missing = vec![own("a.prp"), own("b.prp"), other];
        let lines = named(&Named { missing, ..Named::default() });
        assert_eq!(lines[4], "2 files are missing in this folder:");
        assert_eq!(lines[5], "  a.prp ×2   (from x.cfg)");
        assert_eq!(lines[6], "  b.prp   (from x.cfg)");
    }

    #[test]
    fn how_far_it_is_stands_in_one_line() {
        let own = Progress { done: 13, all: 18, bytes: 5 };
        let line = progress("Extract Bakery", (own, "files"), Duration::from_secs(13));
        assert_eq!(line, "Extract Bakery · 13 of 18 files · 72 % · 5 s left");
        assert_eq!(time_left(150), "3 min left");
        assert_eq!(time_left(7260), "2 h 1 min left");
        assert_eq!([size(5), size(1536), size(3 << 30)], ["5 B", "1.5 KiB", "3.0 GiB"]);
    }

    fn differs(name: &str, sizes: [u64; 2]) -> Differs {
        Differs { name: name.into(), sizes }
    }

    #[test]
    fn an_extracted_folder_tells_its_counts_and_both_sizes() {
        let different = vec![differs("a.x", [1200, 5]), differs("b.x", [7, 7])];
        let own = Checked {
            expected: 1500,
            missing: vec!["c.x".into()],
            different,
            ..Checked::default()
        };
        assert_eq!(counted(&own, 3), "  expected 1,500 files, found 1,502");
        let lines = checked(&own);
        assert!(lines.contains(&"  a.x  expected 1,200 B, found 5 B".into()), "{lines:?}");
        assert!(lines.contains(&"  b.x  other contents, 7 B".into()), "{lines:?}");
        let text = differences(&own, &["d.x".into()]);
        assert!(text.contains("\ndifferent\ta.x\texpected 1,200 B, found 5 B\n"), "{text}");
        assert!(text.contains("missing\tc.x\t\nextra\td.x\t\n"), "{text}");
    }

    #[test]
    fn a_comparison_ends_with_clean_or_not() {
        let last = |own: Vec<String>| own.last().cloned().unwrap();
        assert_eq!(last(compared(&Compared::default())), "  clean: yes");
        let changed = vec![differs("a.x", [1200, 5]), differs("b.x", [7, 7])];
        let lines = compared(&Compared { changed, ..Compared::default() });
        assert!(lines.contains(&"  a.x  1,200 B vs 5 B (size)".into()), "{lines:?}");
        assert!(lines.contains(&"  b.x  7 B vs 7 B (content)".into()), "{lines:?}");
        assert_eq!(last(lines), "  clean: no");
        let own = Sums { listed: 1300, files: 1299, extra: vec!["e.x".into()], ..Sums::default() };
        let lines = sums(&own);
        assert_eq!(lines[0], "  listed 1,300 files, 1,299 are as listed");
        assert_eq!(last(lines), "  clean: no");
        let lines = sums(&Sums { is_stopped: true, ..Sums::default() });
        assert!(!lines.iter().any(|own| own.contains("clean")), "{lines:?}"); // nobody knows
    }

    #[test]
    fn a_time_has_its_date() {
        let all = [0, 951_782_400, 1_735_689_599].map(date);
        assert_eq!(all, ["-", "2000-02-29 00:00", "2024-12-31 23:59"]);
    }

    #[test]
    fn a_table_has_its_numbers_at_the_right() {
        let rows = [vec!["a".into(), "1,000".into()], vec!["long".into(), "2".into()]];
        let lines = table(&["name", "files"], &[1], &rows);
        assert_eq!(lines, ["  name  files", "  ----  -----", "  a     1,000", "  long      2"]);
    }
}
