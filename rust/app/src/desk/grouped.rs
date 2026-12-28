//! The problems of a log, each kind once with how often it came: tools/dev/debug_summary.py.
const MOST: usize = 20; // kinds that are listed
const NAMED: usize = 3; // objects of each kind

/// What the log says since the program was started last.
pub fn last_run(log: &str) -> &str {
    log.rfind("\n=== ").map_or(log, |at| &log[at + 1..])
}

/// One problem without its time and its numbers, so that the same ones are alike, and the object
/// that it is about.
fn kind(line: &str) -> Option<(String, Option<&str>)> {
    let (_, told) = line.split_once(' ').filter(|own| own.0.contains(':'))?;
    let told = told.trim_start();
    if !["ERROR", "WARN"].iter().any(|own| told.starts_with(own)) {
        return None;
    }
    let (told, object) = match told.rsplit_once(" (asset ") {
        Some((told, object)) => (told, Some(object.trim_end().trim_end_matches(')'))),
        None => (told, None),
    };
    // Python writes where an error came from in the same line.
    let told = told.split_once(" | ").map_or(told, |own| own.0);
    let mut found = String::new();
    let mut is_number = false;
    // A number in a name belongs to it: harbor_06. One that stands alone does not.
    let mut before = ' ';
    for own in told.chars() {
        let stands_alone = !is_number && !before.is_alphanumeric() && before != '_';
        let begins = own.is_ascii_digit() && stands_alone;
        is_number = begins || is_number && (own.is_ascii_digit() || own == '.');
        if begins {
            found.push('N');
        } else if !is_number {
            found.push(own);
        }
        before = own;
    }
    Some((found.split_whitespace().collect::<Vec<_>>().join(" "), object))
}

/// The lines about the problems in this *log*, the most frequent first.
pub fn grouped(log: &str) -> Vec<String> {
    let mut kinds: Vec<(usize, String, Vec<&str>)> = Vec::new();
    for (own, object) in log.lines().filter_map(kind) {
        let at = kinds.iter().position(|known| known.1 == own).unwrap_or_else(|| {
            kinds.push((0, own, Vec::new()));
            kinds.len() - 1
        });
        let (many, _, objects) = &mut kinds[at];
        *many += 1;
        objects.extend(object.filter(|own| objects.len() < NAMED && !objects.contains(own)));
    }
    kinds.sort_by_key(|own| std::cmp::Reverse(own.0));
    let mut lines = Vec::new();
    for (many, own, objects) in kinds.iter().take(MOST) {
        lines.push(format!("{many:>6} x {own}"));
        lines.extend((!objects.is_empty()).then(|| format!("         of {}", objects.join(", "))));
    }
    if kinds.len() > MOST {
        lines.push(format!("  … {} more", kinds.len() - MOST));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_problem_is_counted() {
        let log = "=== a run ===\n\
            10:00:00.001 WARN  a gun: NOT DRAWN: harbor_06.cfg (asset a.cfg)\n\
            10:00:00.002 WARN  a picture took 12.5 ms\n\
            10:00:01.000 WARN  a gun: NOT DRAWN: harbor_06.cfg (asset b.cfg)\n\
            10:00:01.500 WARN  a picture took 99 ms\n\
            10:00:02.000 WARN  a picture took 7 ms\n\
            10:00:02.500 INFO  all is well\n";
        assert_eq!(
            grouped(log),
            [
                "     3 x WARN a picture took N ms",
                "     2 x WARN a gun: NOT DRAWN: harbor_06.cfg",
                "         of a.cfg, b.cfg"
            ]
        );
    }

    #[test]
    fn the_last_run_alone() {
        let log = "=== one ===\n10:00:00.001 WARN  a\n=== two ===\n10:00:00.001 WARN  b\n";
        assert_eq!(grouped(last_run(log)), ["     1 x WARN b"]);
        assert_eq!(grouped(last_run("10:00:00.001 WARN  a")), ["     1 x WARN a"]);
    }
}
