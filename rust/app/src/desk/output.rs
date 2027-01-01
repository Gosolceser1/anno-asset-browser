//! What a building of a scene brings: how much it makes a minute, how well it works, and what holds
//! it back. The free ground of a lumberjack, hunter or beekeeper is counted by `shared_ground`; of all
//! others nothing is known yet, and that is said.
use std::collections::HashSet;

use anno_files::placement::Placement;
use anno_files::scene::Stand;
use anno_files::shared_ground::{self, Stands};
use anno_files::whole_chain::Works;
use anno_files::work_area::Areas;

use super::piece::{Line, Shown};
use crate::naming::clicked::Fact;

const UNKNOWN: &str = "not counted yet";

/// None: not counted yet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Output {
    /// The goods that it makes, and how much of each in a minute: at that productivity, or at
    /// 100 % where that is not known. Empty: it makes none by itself.
    pub makes: Option<Vec<(String, f64)>>,
    /// 100: as the building makes it alone, with all it needs.
    pub percent: Option<f64>,
    /// In words; "": nothing holds it back.
    pub held_back: Option<String>,
}

/// Of the building *at* that place of *all*, by the free ground around it. *streets*: their tiles.
/// Only the ground is counted: not the goods it needs, its workers or items.
pub fn of(
    areas: &Areas,
    by: &Placement,
    all: &[Stands],
    streets: &HashSet<[i64; 2]>,
    at: usize,
) -> Output {
    let Some(own) = shared_ground::worked(areas, by, all, streets, at) else {
        return Output::default();
    };
    Output {
        makes: None,
        percent: Some(100.0 * own.productivity),
        held_back: Some(shared_ground::held_back(&own)),
    }
}

impl Output {
    /// With the goods of its asset: 60 / seconds * amount * productivity (1: 100 %), as both games
    /// count them (`anno_files::whole_chain`). Not counted: what items, a silo or a tractor barn
    /// add.
    pub fn with(self, works: Option<&Works>) -> Self {
        let part = self.percent.map_or(1.0, |own| own / 100.0);
        let makes = works.and_then(|own| {
            let Some(seconds) = own.seconds.filter(|own| *own > 0.0) else {
                return own.makes.is_empty().then(Vec::new);
            };
            let one = |own: &anno_files::whole_chain::Ware| {
                Some((own.product.name.clone(), 60.0 / seconds * own.amount? * part))
            };
            own.makes.iter().map(one).collect()
        });
        Self { makes, ..self }
    }

    pub fn lines(&self) -> Vec<Line> {
        let known = |own: Option<String>| own.unwrap_or_else(|| UNKNOWN.into());
        let number = |own: f64| {
            let text = format!("{own:.2}");
            text.trim_end_matches('0').trim_end_matches('.').to_owned()
        };
        let goods = |all: &Vec<(String, f64)>| {
            let all: Vec<_> =
                all.iter().map(|(name, many)| format!("{} {name}", number(*many))).collect();
            match (all.is_empty(), self.percent) {
                (true, _) => "none by itself".into(),
                (_, Some(_)) => all.join(", "),
                (_, None) => format!("{} at 100 %", all.join(", ")),
            }
        };
        let held = self.held_back.clone();
        let held = held.map(|own| if own.is_empty() { "nothing".into() } else { own });
        [
            ("Goods a minute", known(self.makes.as_ref().map(goods))),
            ("Productivity", known(self.percent.map(|own| format!("{} %", number(own))))),
            ("Held back by", known(held)),
        ]
        .map(|(label, text)| Line::Fact(Fact { label, text, copies: String::new() }))
        .into()
    }
}

/// The card of a building that was clicked while the user builds.
pub fn card(called: &str, stands: &[Stand], own: &Stand, output: &Output) -> Option<Shown> {
    let at = stands.iter().position(|one| one == own)?;
    let top = output.lines();
    let within = format!("Building {} of {}", at + 1, stands.len());
    Some(Shown { title: called.into(), within, top, sections: Vec::new() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::build_menu::Named;
    use anno_files::whole_chain::Ware;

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
        let ware = |name: &str, amount| Ware {
            product: Named { name: name.into(), ..Named::default() },
            amount: Some(amount),
        };
        let works = Works { makes: vec![ware("Wood", 1.0)], seconds: Some(15.0), takes: vec![] };
        let half = Output { percent: Some(50.0), held_back: Some("a wall".into()), makes: None };
        assert_eq!(texts(&half.with(Some(&works))), ["2 Wood", "50 %", "a wall"]);
        let own = Output::default();
        assert_eq!(texts(&own.clone().with(Some(&works))), ["4 Wood at 100 %", UNKNOWN, UNKNOWN]);
        let nothing = own.clone().with(Some(&Works::default()));
        assert_eq!(texts(&nothing)[0], "none by itself");
        assert_eq!(own.clone().with(None), own);
    }

    #[test]
    fn the_card_is_of_a_building_that_still_stands() {
        let of = |x: f64| Stand { cfg: "a.cfg".into(), x, ..Stand::default() };
        let all = [of(0.0), of(5.0)];
        assert_eq!(
            card("Farm", &all, &all[1], &Output::default()).unwrap().within,
            "Building 2 of 2"
        );
        assert_eq!(card("Farm", &all[..1], &all[1], &Output::default()), None);
    }
}
