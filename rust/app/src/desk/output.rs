//! What a building of a scene brings: how much it makes a minute, how well it works, and what holds
//! it back. Nothing is counted here: `of` is the one place where those who count it give it.
use anno_files::scene::Stand;

use super::piece::{Line, Shown};
use crate::naming::clicked::Fact;

const UNKNOWN: &str = "not counted yet";

/// None: not counted yet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Output {
    /// How much of its good it makes in a minute, at that productivity.
    pub a_minute: Option<f64>,
    /// 100: as the building makes it alone, with all it needs.
    pub percent: Option<f64>,
    /// In words; "": nothing holds it back.
    pub held_back: Option<String>,
}

/// Of the building *at* that place in the list of the scene.
pub fn of(_stands: &[Stand], _at: usize) -> Output {
    Output::default()
}

impl Output {
    pub fn lines(&self) -> Vec<Line> {
        let known = |own: Option<String>| own.unwrap_or_else(|| UNKNOWN.into());
        let number = |own: f64| {
            let text = format!("{own:.2}");
            text.trim_end_matches('0').trim_end_matches('.').to_owned()
        };
        let held = self.held_back.clone();
        let held = held.map(|own| if own.is_empty() { "nothing".into() } else { own });
        [
            ("Goods a minute", known(self.a_minute.map(number))),
            ("Productivity", known(self.percent.map(|own| format!("{} %", number(own))))),
            ("Held back by", known(held)),
        ]
        .map(|(label, text)| Line::Fact(Fact { label, text, copies: String::new() }))
        .into()
    }
}

/// The card of a building that was clicked while the user builds.
pub fn card(called: &str, stands: &[Stand], own: &Stand) -> Option<Shown> {
    let at = stands.iter().position(|one| one == own)?;
    let top = of(stands, at).lines();
    let within = format!("Building {} of {}", at + 1, stands.len());
    Some(Shown { title: called.into(), within, top, sections: Vec::new() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(own: &Output) -> Vec<String> {
        let text = |own: Line| match own {
            Line::Fact(own) => own.text,
            _ => String::new(),
        };
        own.lines().into_iter().map(text).collect()
    }

    #[test]
    fn what_nobody_counted_is_said_so() {
        assert_eq!(texts(&Output::default()), [UNKNOWN; 3]);
        let own =
            Output { a_minute: Some(0.5), percent: Some(100.0), held_back: Some(String::new()) };
        assert_eq!(texts(&own), ["0.5", "100 %", "nothing"]);
    }

    #[test]
    fn the_card_is_of_a_building_that_still_stands() {
        let of = |x: f64| Stand { cfg: "a.cfg".into(), x, ..Stand::default() };
        let all = [of(0.0), of(5.0)];
        assert_eq!(card("Farm", &all, &all[1]).unwrap().within, "Building 2 of 2");
        assert_eq!(card("Farm", &all[..1], &all[1]), None);
    }
}
