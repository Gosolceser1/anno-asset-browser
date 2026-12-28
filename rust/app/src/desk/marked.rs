//! The objects looked at last, and those that the user starred, per game, as the settings keep
//! them (app/recent_assets.py, app/favorite_assets.py): `file>name|file>name`.
const LAST: usize = 8;

/// A file and the name that it had in the list.
pub type Marked = (String, String);

pub fn listed(kept: &str) -> Vec<Marked> {
    let pairs = kept.split('|').filter_map(|own| own.split_once('>'));
    pairs.map(|own| (own.0.into(), own.1.into())).collect()
}

fn kept(all: &[Marked]) -> String {
    let own = |(file, name): &Marked| format!("{file}>{}", name.replace(['|', '>', '\n'], " "));
    all.iter().map(own).collect::<Vec<_>>().join("|")
}

pub fn holds(all: &[Marked], file: &str) -> bool {
    all.iter().any(|own| own.0.eq_ignore_ascii_case(file))
}

/// *file* first. An object is listed once, also when its name changed.
pub fn looked_at(before: &str, file: &str, name: &str) -> String {
    let mut all = listed(before);
    all.retain(|own| !own.0.eq_ignore_ascii_case(file));
    all.insert(0, (file.into(), name.into()));
    all.truncate(LAST);
    kept(&all)
}

/// Add *file*, or take it out: by name, as they are shown; and whether it is one now.
pub fn starred(before: &str, file: &str, name: &str) -> (String, bool) {
    let mut all = listed(before);
    let is_new = !holds(&all, file);
    all.retain(|own| !own.0.eq_ignore_ascii_case(file));
    if is_new {
        all.push((file.into(), name.into()));
    }
    all.sort_by_key(|own| (own.1.to_lowercase(), own.0.to_lowercase()));
    (kept(&all), is_new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_object_comes_first_and_once() {
        let all = looked_at("a.cfg>A|b.cfg>B", "B.cfg", "New|name");
        assert_eq!(all, "B.cfg>New name|a.cfg>A");
        let many = (0..20).fold(String::new(), |all, own| looked_at(&all, &own.to_string(), "x"));
        assert_eq!(listed(&many).len(), LAST);
    }

    #[test]
    fn a_star_is_given_and_taken() {
        let (all, is_one) = starred("b.cfg>Barn", "a.cfg", "alley");
        assert_eq!((all.as_str(), is_one), ("a.cfg>alley|b.cfg>Barn", true));
        assert_eq!(starred(&all, "A.CFG", "alley"), ("b.cfg>Barn".into(), false));
    }
}
