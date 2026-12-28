//! Names a misspelled search may have meant: "bakrey" -> Bakery (app/near_names.py).
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap};

const ALIKE: f64 = 0.72; // one wrong or swapped letter in six is 0.83
const SHORTEST: usize = 4; // letters; shorter words are like too many others
const CLOSE: f64 = 0.06; // how far behind the best guess another one may be, per word
const MOST: usize = 12; // words that one searched word may have meant
const GUESSES: usize = 3;

fn words(text: &str) -> BTreeSet<String> {
    let is_part = |own: char| own.is_alphanumeric() || own == '_';
    let own = text.to_lowercase();
    own.split(|own| !is_part(own)).filter(|own| !own.is_empty()).map(String::from).collect()
}

/// How many letters stand in both in the same order: those of the longest piece that both have,
/// and those before and after it (Ratcliff and Obershelp, as Python's difflib counts them).
fn shared(a: &[char], b: &[char]) -> usize {
    let (mut at, mut long) = ((0, 0), 0);
    let mut before = vec![0; b.len() + 1];
    for (i, letter) in a.iter().enumerate() {
        let mut row = vec![0; b.len() + 1];
        for (j, other) in b.iter().enumerate() {
            if letter == other {
                row[j + 1] = before[j] + 1;
                if row[j + 1] > long {
                    long = row[j + 1];
                    at = (i + 1 - long, j + 1 - long);
                }
            }
        }
        before = row;
    }
    if long == 0 {
        return 0;
    }
    long + shared(&a[..at.0], &b[..at.1]) + shared(&a[at.0 + long..], &b[at.1 + long..])
}

/// 1: the same word, 0: nothing alike.
fn alike(one: &str, other: &str) -> f64 {
    let [a, b] = [one, other].map(|own| own.chars().collect::<Vec<_>>());
    2.0 * shared(&a, &b) as f64 / (a.len() + b.len()).max(1) as f64
}

/// The likeliest of *names* first. Every word of *query* must be in the name or look like one
/// of its words.
pub fn near<'a>(query: &str, names: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let wanted = words(query);
    let of: HashMap<&str, BTreeSet<String>> = names.map(|own| (own, words(own))).collect();
    let known: BTreeSet<&String> = of.values().flatten().collect();
    let mut likeness: Vec<HashMap<&str, f64>> = Vec::new();
    for word in &wanted {
        let mut likely: HashMap<&str, f64> = HashMap::new();
        if word.chars().count() >= SHORTEST {
            let own = known.iter().map(|own| (own.as_str(), alike(own, word)));
            let mut own: Vec<_> = own.filter(|own| own.1 >= ALIKE).collect();
            own.sort_by(|a, b| b.1.total_cmp(&a.1).then(b.0.cmp(a.0)));
            likely.extend(own.into_iter().take(MOST));
        }
        let holding = known.iter().filter(|own| own.contains(word.as_str()));
        likely.extend(holding.map(|own| (own.as_str(), 1.0)));
        if likely.is_empty() {
            return Vec::new();
        }
        likeness.push(likely);
    }
    let mut found: Vec<(f64, &str)> = Vec::new();
    for (name, words) in &of {
        let best = |own: &HashMap<&str, f64>| {
            words.iter().filter_map(|word| own.get(word.as_str())).fold(0.0, |a: f64, b| a.max(*b))
        };
        let all: Vec<f64> = likeness.iter().map(best).collect();
        if !all.is_empty() && all.iter().all(|own| *own > 0.0) {
            found.push((all.iter().sum(), name));
        }
    }
    let order = |a: &(f64, &str), b: &(f64, &str)| -> Ordering {
        let long = |own: &str| own.chars().count();
        b.0.total_cmp(&a.0).then(long(a.1).cmp(&long(b.1))).then(a.1.cmp(b.1))
    };
    found.sort_by(order);
    let least = found.first().map_or(0.0, |own| own.0 - CLOSE * wanted.len() as f64);
    found.into_iter().take(GUESSES).filter(|own| own.0 >= least).map(|own| own.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_misspelled_name_is_found() {
        let names = ["Bakery", "Brewery", "Bank", "Steel Works"];
        assert_eq!(near("bakrey", names.into_iter()), ["Bakery"]);
        assert_eq!(near("stel work", names.into_iter()), ["Steel Works"]);
        assert!(near("zzzzz", names.into_iter()).is_empty());
    }

    #[test]
    fn likeness_is_that_of_difflib() {
        assert!((alike("bakery", "bakrey") - 10.0 / 12.0).abs() < 1e-9);
        assert!((alike("abcd", "bcde") - 0.75).abs() < 1e-9);
    }
}
