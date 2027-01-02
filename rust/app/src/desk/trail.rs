//! Back and forward through what was opened, as in a web browser (app/open_history.py).
use anno_files::game::Which;

const KEPT: usize = 50;
/// What was shown this long is a place to go back to; rows only passed by are none.
pub const COUNTS_AFTER_MS: u32 = 1200;

#[derive(Default)]
struct Trail {
    files: Vec<String>,
    at: usize,
    /// The current selection can still be waiting for the visit timer.
    last: String,
    restore: bool,
    closed: bool,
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
    /// Keep the base game separate while an external source is mounted.
    base: Vec<(Which, Trail)>,
}

impl Trails {
    pub fn opens(&mut self, which: Which, file: &str) {
        let own = self.of(which);
        // Branch immediately. The delay applies to adding a Back stop, not to
        // retiring Forward. Following history already moved at to this file.
        if !file.is_empty() && own.files.get(own.at).is_some_and(|here| here != file) {
            own.files.truncate(own.at + 1);
        }
        file.clone_into(&mut own.last);
        own.restore = false;
        own.closed = false;
    }

    /// Park only a real base-game selection, never a scene or a project.
    pub fn leaving(&mut self, which: Which, selected: &str) {
        let own = self.of(which);
        own.restore = !own.closed && own.last == selected;
    }

    /// Closing returns to the start page. Only an explicit Back reopens it.
    pub fn close(&mut self, which: Which) {
        self.counts(which);
        let own = self.of(which);
        own.last.clear();
        own.closed = true;
        own.restore = false;
    }

    /// What was opened last is a place to go back to now.
    pub fn counts(&mut self, which: Which) {
        let own = self.of(which);
        own.visits(&own.last.clone());
    }

    fn of(&mut self, which: Which) -> &mut Trail {
        let at = self.all.iter().position(|own| own.0 == which).unwrap_or_else(|| {
            self.all.push((which, Trail::default()));
            self.all.len() - 1
        });
        &mut self.all[at].1
    }

    pub fn forget(&mut self, which: Which) {
        self.all.retain(|(game, _)| *game != which);
        self.base.retain(|(game, _)| *game != which);
    }

    pub fn change_source(&mut self, which: Which, preview: bool) {
        let previous = std::mem::take(self.of(which));
        let saved = self.base.iter().position(|(game, _)| *game == which);
        match (preview, saved) {
            (true, None) => self.base.push((which, previous)),
            (false, Some(index)) => {
                let mut base = self.base.swap_remove(index).1;
                base.restore = true;
                *self.of(which) = base;
            }
            _ => {} // Discard the previous mod, including its Forward entries.
        }
    }

    pub fn resume(&mut self, which: Which, has: impl FnOnce(&str) -> bool) -> Option<String> {
        let own = self.of(which);
        if !std::mem::take(&mut own.restore) || own.last.is_empty() {
            return None;
        }
        if !has(&own.last) {
            // The underlying installation changed while the preview was open.
            *own = Trail::default();
            return None;
        }
        Some(own.last.clone())
    }

    /// Whether there is something before what is on show, and after it.
    pub fn can(&self, which: Which) -> [bool; 2] {
        let Some((_, own)) = self.all.iter().find(|own| own.0 == which) else {
            return [false; 2];
        };
        let last = &own.last;
        if own.closed {
            return [!own.files.is_empty(), false];
        }
        let is_new = !last.is_empty() && own.files.get(own.at).is_some_and(|own| own != last);
        [is_new || own.beside(false).is_some(), own.beside(true).is_some()]
    }

    /// The file before what is on show, or the one after it.
    pub fn goes(&mut self, which: Which, is_next: bool) -> Option<String> {
        let own = self.of(which);
        if own.closed {
            if is_next {
                return None;
            }
            own.last.clone_from(own.files.get(own.at)?);
            own.closed = false;
            return Some(own.last.clone());
        }
        if !is_next {
            own.visits(&own.last.clone());
        }
        own.at = own.beside(is_next)?;
        own.last.clone_from(&own.files[own.at]);
        Some(own.last.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_switch_resumes_the_selected_asset_but_never_reopens_a_closed_one() {
        let mut history = Trails::default();
        for game in [Which::Anno1800, Which::Anno117] {
            history.opens(game, "first");
            history.counts(game);
            history.opens(game, "last");
            history.leaving(game, "last");
        }
        for game in [Which::Anno1800, Which::Anno117] {
            assert_eq!(history.resume(game, |_| true).as_deref(), Some("last"));
            assert_eq!(history.goes(game, false).as_deref(), Some("first"));
            history.close(game);
            history.leaving(game, "first");
            assert!(history.resume(game, |_| true).is_none());
            history.change_source(game, true);
            history.change_source(game, false);
            assert!(history.resume(game, |_| true).is_none());
            assert_eq!(history.can(game), [true, false]);
            assert_eq!(history.goes(game, true), None);
            assert_eq!(history.goes(game, false).as_deref(), Some("first"));
            assert_eq!(history.goes(game, true).as_deref(), Some("last"));
            history.leaving(game, "scene");
            assert!(history.resume(game, |_| true).is_none());
            history.leaving(game, "last");
            history.opens(game, "override");
            assert!(history.resume(game, |_| true).is_none());
        }
    }

    #[test]
    fn it_goes_back_and_forward_and_a_new_one_ends_what_lay_ahead() {
        let (mut own, game) = (Trails::default(), Which::Anno1800);
        for file in ["a", "b", "c"] {
            own.opens(game, file);
            own.counts(game);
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
    fn choosing_a_new_asset_after_back_retires_forward_before_the_timer() {
        for game in [Which::Anno1800, Which::Anno117] {
            let mut trail = Trails::default();
            for file in ["a", "b"] {
                trail.opens(game, file);
                trail.counts(game);
            }
            for _ in 0..3 {
                for (next, expected) in [(false, "a"), (true, "b")] {
                    let file = trail.goes(game, next).unwrap();
                    assert_eq!(file, expected);
                    trail.opens(game, &file);
                    trail.counts(game);
                }
            }
            assert_eq!(trail.goes(game, false).as_deref(), Some("a"));
            trail.opens(game, "d");
            assert_eq!(trail.can(game), [true, false]);
            assert_eq!(trail.goes(game, true), None);
            assert_eq!(trail.goes(game, false).as_deref(), Some("a"));
            assert_eq!(trail.goes(game, true).as_deref(), Some("d"));
        }
    }

    #[test]
    fn closing_a_replaced_preview_restores_only_that_games_valid_base_history() {
        let mut trail = Trails::default();
        let games = [Which::Anno1800, Which::Anno117];
        for game in games {
            for file in ["a", "b"] {
                trail.opens(game, file);
                trail.counts(game);
            }
            trail.goes(game, false);
            for file in ["a", "mod-only"] {
                trail.change_source(game, true);
                assert_eq!(trail.can(game), [false; 2]);
                trail.opens(game, file);
                trail.counts(game);
            }
        }
        for game in games {
            trail.change_source(game, false);
            assert_eq!(trail.resume(game, |file| file == "a").as_deref(), Some("a"));
            assert_eq!(trail.resume(game, |_| true), None);
            assert_eq!(trail.goes(game, true).as_deref(), Some("b"));
            trail.change_source(game, true);
            trail.change_source(game, false);
            assert_eq!(trail.resume(game, |_| false), None);
            assert_eq!(trail.can(game), [false; 2]);
            trail.change_source(game, true);
            trail.forget(game);
            trail.change_source(game, false);
            assert_eq!(trail.resume(game, |_| true), None);
        }
    }

    #[test]
    fn a_parked_selection_survives_another_game_but_not_an_explicit_selection() {
        for (a, b) in [(Which::Anno117, Which::Anno1800), (Which::Anno1800, Which::Anno117)] {
            let mut trail = Trails::default();
            trail.opens(a, "base");
            trail.change_source(a, true);
            trail.opens(a, "preview");
            trail.change_source(a, false);
            trail.opens(b, "other");
            assert_eq!(trail.resume(b, |_| true), None);
            assert_eq!(trail.resume(a, |_| true).as_deref(), Some("base"));
            trail.change_source(a, true);
            trail.change_source(a, false);
            trail.opens(a, "new");
            assert_eq!(trail.resume(a, |_| true), None);
        }
    }

    #[test]
    fn it_keeps_only_so_many() {
        let mut own = Trail::default();
        (0..KEPT + 9).for_each(|number| own.visits(&number.to_string()));
        assert_eq!((own.files.len(), own.at, own.files[0].as_str()), (KEPT, KEPT - 1, "9"));
    }
}
