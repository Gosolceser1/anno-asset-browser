//! Suggest a documented search without changing which command is executed.

/// One mistyped, missing or extra letter, or a swapped adjacent pair.
fn close(left: &[u8], right: &[u8]) -> bool {
    let common = left.iter().zip(right).take_while(|(a, b)| a == b).count();
    let (left, right) = (&left[common..], &right[common..]);
    match (left, right) {
        ([], []) => true,
        ([_, rest @ ..], other) if rest == other => true,
        (other, [_, rest @ ..]) if rest == other => true,
        ([_, a @ ..], [_, b @ ..]) if a == b => true,
        ([a, b, x @ ..], [c, d, y @ ..]) => a == d && b == c && x == y,
        _ => false,
    }
}

pub fn hint(word: &str) -> Option<String> {
    let mut names = std::collections::BTreeSet::new();
    let lower = word.to_ascii_lowercase();
    for line in super::HELP.lines() {
        let Some(example) = line.trim_start().strip_prefix("anno_research ") else {
            continue;
        };
        let Some(name) = example.split_ascii_whitespace().nth(1) else {
            continue;
        };
        if name == word {
            return None;
        }
        if close(lower.as_bytes(), name.as_bytes()) {
            names.insert(name);
        }
    }
    if names.is_empty() {
        return None;
    }
    let choices = names.into_iter().collect::<Vec<_>>().join(" or ");
    Some(format!("{word}: unknown search. Did you mean {choices}?"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_names_from_help_once() {
        for typo in ["ashort", "shrt", "shart", "shrot", "SHORT"] {
            assert_eq!(hint(typo), Some(format!("{typo}: unknown search. Did you mean short?")));
        }
        assert_eq!(hint("assset").unwrap(), "assset: unknown search. Did you mean asset?");
    }

    #[test]
    fn exact_names_take_priority_and_unrelated_words_get_no_guess() {
        for word in ["field", "fields", "text", "texts", "unknown", "🌋"] {
            assert_eq!(hint(word), None);
        }
    }
}
