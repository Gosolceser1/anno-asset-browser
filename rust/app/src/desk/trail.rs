//! Back and forward through what was opened, as in a web browser (app/open_history.py).
use anno_files::game::Which;

const KEPT: usize = 50;
/// What was shown this long is a place to go back to; rows only passed by are none.
pub const COUNTS_AFTER_MS: u32 = 1200;

#[derive(Default)]
struct Trail {
    files: Vec<String>,
    at: usize,
}

impl Trail {
    /// *file* is on show. A new one ends what lay ahead.
    fn visits(&mut self, file: &str) {
        if file.is_empty() || self.files.get(self.at).is_some_and(|own| own == file) {
            return;
        }
        self.files.truncate(self.at + 1);
        self.files.push(file.into());
        let many = self.files.len().saturating_sub(KEPT);
        self.files.drain(..many);
        self.at = self.files.len() - 1;
    }

    fn beside(&self, is_next: bool) -> Option<usize> {
        let at = if is_next { self.at + 1 } else { self.at.checked_sub(1)? };
        (at < self.files.len()).then_some(at)
    }
}

/// Each game has its own.
#[derive(Default)]
pub struct Trails {
    all: Vec<(Which, Trail)>,
    /// What was opened last, also when that was a moment ago.
    last: Option<(Which, String)>,
}

impl Trails {
    pub fn opens(&mut self, which: Which, file: &str) {
        self.last = Some((which, file.into()));
    }

    /// What was opened last is a place to go back to now.
    pub fn counts(&mut self) {
        if let Some((which, file)) = self.last.clone() {
            self.of(which).visits(&file);
        }
    }

    fn of(&mut self, which: Which) -> &mut Trail {
        let at = self.all.iter().position(|own| own.0 == which).unwrap_or_else(|| {
            self.all.push((which, Trail::default()));
            self.all.len() - 1
        });
        &mut self.all[at].1
    }

    fn last_of(&self, which: Which) -> &str {
        self.last.as_ref().filter(|own| own.0 == which).map_or("", |own| &own.1)
    }

    /// Whether there is something before what is on show, and after it.
    pub fn can(&self, which: Which) -> [bool; 2] {
        let Some((_, own)) = self.all.iter().find(|own| own.0 == which) else {
            return [false; 2];
        };
        let last = self.last_of(which);
        let is_new = !last.is_empty() && own.files.get(own.at).is_some_and(|own| own != last);
        [is_new || own.beside(false).is_some(), own.beside(true).is_some()]
    }

    /// The file before what is on show, or the one after it.
    pub fn goes(&mut self, which: Which, is_next: bool) -> Option<String> {
        let last = self.last_of(which).to_owned();
        let own = self.of(which);
        if !is_next {
            own.visits(&last);
        }
        own.at = own.beside(is_next)?;
        Some(own.files[own.at].clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_back_and_forward_and_a_new_one_ends_what_lay_ahead() {
        let (mut own, game) = (Trails::default(), Which::Anno1800);
        for file in ["a", "b", "c"] {
            own.opens(game, file);
            own.counts();
        }
        let goes = |own: &mut Trails, is_next| {
            let file = own.goes(game, is_next)?;
            own.opens(game, &file);
            Some(file)
        };
        assert_eq!(goes(&mut own, false).as_deref(), Some("b"));
        assert_eq!(goes(&mut own, false).as_deref(), Some("a"));
        assert_eq!(goes(&mut own, false), None);
        assert_eq!(goes(&mut own, true).as_deref(), Some("b"));
        assert_eq!(own.can(game), [true, true]);
        own.opens(game, "d");
        assert_eq!(goes(&mut own, false).as_deref(), Some("b"), "also from what was just opened");
        assert_eq!(goes(&mut own, true).as_deref(), Some("d"));
        assert_eq!(goes(&mut own, true), None);
        assert_eq!(own.can(Which::Anno117), [false, false]);
    }

    #[test]
    fn it_keeps_only_so_many() {
        let mut own = Trail::default();
        (0..KEPT + 9).for_each(|number| own.visits(&number.to_string()));
        assert_eq!((own.files.len(), own.at, own.files[0].as_str()), (KEPT, KEPT - 1, "9"));
    }
}
