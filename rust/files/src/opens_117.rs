//! Anno 117: the sequences that an object opens with.
//!
//! Anno117.exe, decoded in docs/shared/fixes/animation-and-feedback.md (job 111): the
//! FeedbackController asks the event MeshFeedbackIdle for what does not work, and the next one,
//! MeshFeedbackWork, for what does (0x143725c53). Of the choices of that event it takes one that the
//! .cfg has, else its default (0x14497a740). When it has neither, the object goes on with what its
//! asset says in Mesh/DefaultSequence. A variant 0 is never played (0x14375ea10). Who has no
//! FeedbackController, neither in its asset nor in its template, has only that.
//!
//! UNKNOWN: the code that sets Mesh/DefaultSequence (0x150091830) and the one that makes the number of
//! a sequence of its names (0x1547fdb80) are protected; the numbers are those that the reader
//! 0x14375d410 takes apart again.
use std::collections::HashMap;

use crate::cfg::Node;
use crate::game::Game;
use crate::parts::gather;
use crate::people::{Event, SequenceNames, events, events_called, idle_event};

/// The parts of a sequence as the settings name them.
const PARTS: [&str; 3] = ["sequenceaction", "sequenceinfo", "sequencevariant"];

/// What an asset, its template or properties.xml says of how its object opens.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Own {
    /// The action, the info and the variant in Mesh/DefaultSequence; None: it does not say that part.
    parts: [Option<String>; 3],
    /// Whether it has a Mesh: a skin has none.
    is_object: bool,
    /// Whether it has a FeedbackController.
    is_fed: bool,
}

impl Own {
    pub fn of(values: Option<&Node>) -> Self {
        let mesh = values.and_then(|own| own.child("mesh"));
        let node = mesh.and_then(|own| own.child("defaultsequence"));
        let part = |name| node.map(|own| own.value(name)).filter(|own| !own.is_empty());
        let is_fed = values.is_some_and(|own| own.child("feedbackcontroller").is_some());
        let parts = PARTS.map(|name| part(name).map(str::to_owned));
        Self { parts, is_object: mesh.is_some(), is_fed }
    }

    /// It with what only *above* says.
    pub fn fill(&mut self, above: &Self) {
        for (own, above) in self.parts.iter_mut().zip(&above.parts) {
            if own.is_none() {
                own.clone_from(above);
            }
        }
        self.is_object |= above.is_object;
        self.is_fed |= above.is_fed;
    }

    /// How much it has to say of a file that several assets name: a building more than the empty slot that shows it
    /// too. None: nothing.
    pub fn weight(&self) -> Option<bool> {
        self.is_object.then_some(self.is_fed)
    }
}

/// What the templates say, by their names.
pub fn of_templates(node: &Node, found: &mut HashMap<String, Own>) {
    for one in &node.children {
        if one.name == "template" {
            found.insert(one.value("name").into(), Own::of(one.child("properties")));
        } else {
            of_templates(one, found);
        }
    }
}

/// What assets.xml says of the sequence events.
fn told(assets: &[u8]) -> Result<Node, String> {
    let (from, until) = (&b"<SequenceEvents>"[..], &b"</SequenceEvents>"[..]);
    let find = |own: &[u8], what: &[u8]| own.windows(what.len()).position(|part| part == what);
    let config = find(assets, from).and_then(|at| {
        let end = at + find(&assets[at..], until)? + until.len();
        Some(Node::read(&String::from_utf8_lossy(&assets[at..end])))
    });
    config.ok_or_else(|| "NOT FOUND: SequenceEvents in assets.xml".into())
}

/// The events of a building's cart: standing empty, going empty, standing with a load, going with
/// one. The game reads them by these names (0x143989c90); the empty ones are 30 and 28 of the list
/// for the code (0x143d5ec17, 0x143d5ec3e, read 2026-12-29), those with a load follow each.
const CARTS: [&str; 4] = [
    "CitylifeLogisticIdleEmpty",
    "CitylifeLogisticWalkEmpty",
    "CitylifeLogisticIdleFull",
    "CitylifeLogisticWalkFull",
];

/// What a cart plays, in the order of `CARTS`. *assets*, *properties*: those files.
pub(crate) fn carts(game: &Game, assets: &[u8], properties: &str) -> Result<[i64; 4], String> {
    let config = told(assets)?;
    let config = config.find("sequenceevents").unwrap_or(&config);
    let all = events_called(game, config, &Node::read(properties), CARTS)?;
    let mut found = [0; 4];
    for ((own, event), name) in found.iter_mut().zip(all).zip(CARTS) {
        let first = event.choices.first().map(|own| own.0).or(event.usual);
        *own = first.ok_or_else(|| format!("NOT FOUND: a sequence of {name}"))?;
    }
    Ok(found)
}

/// What those events show, by their *numbers* in the exe: their choices, then their default.
pub(crate) fn shown<const N: usize>(
    game: &Game,
    assets: &[u8],
    properties: &str,
    numbers: [i64; N],
) -> Result<[Vec<i64>; N], String> {
    let config = told(assets)?;
    let config = config.find("sequenceevents").unwrap_or(&config);
    let all = events(game, config, &Node::read(properties))?;
    let mut found = [const { Vec::new() }; N];
    for (own, number) in found.iter_mut().zip(numbers) {
        let event = all.get(&number);
        let event = event.ok_or_else(|| format!("NOT FOUND: the sequence event {number}"))?;
        own.extend(event.choices.iter().map(|own| own.0).chain(event.usual));
    }
    Ok(found)
}

/// What all objects of the game have in common.
#[derive(Debug, Default)]
pub struct Opens {
    work: Event,
    idle: Event,
    /// Mesh/DefaultSequence of properties.xml.
    usual: [Option<String>; 3],
    names: SequenceNames,
}

impl Opens {
    /// *assets*, *properties*: assets.xml and properties.xml.
    pub fn read(game: &Game, assets: &[u8], properties: &str) -> Result<Self, String> {
        let config = told(assets)?;
        let config = config.find("sequenceevents").unwrap_or(&config);
        let properties = Node::read(properties);
        let (mut all, number) = (events(game, config, &properties)?, idle_event(game)?);
        let mut event = |number: i64| {
            all.remove(&number).ok_or_else(|| format!("NOT FOUND: the sequence event {number}"))
        };
        let (idle, work) = (event(number)?, event(number + 1)?);
        // What a new object has, and under it what an entry has that leaves out a part.
        let mut usual = Own::default();
        for name in ["defaultvalues", "defaultcontainervalues"] {
            let mut found = Vec::new();
            gather(&properties, name, &mut found);
            for one in found {
                usual.fill(&Own::of(Some(one)));
            }
        }
        Ok(Self { work, idle, usual: usual.parts, names: SequenceNames::read(game)? })
    }

    /// Mesh/DefaultSequence of an object of which its asset says *own*.
    fn start(&self, own: &Own) -> Option<i64> {
        let part = |at: usize| own.parts[at].as_deref().or(self.usual[at].as_deref()).unwrap_or("");
        self.names.number([part(0), part(1), part(2)])
    }

    /// The same for a file that no asset names: most are moving parts of a building, which play what that plays.
    pub fn of_part(&self) -> Vec<i64> {
        let work = self.work.choices.iter().map(|own| own.0);
        work.chain(self.start(&Own::default())).collect()
    }

    /// The numbers of the sequences that an object plays of itself, the best first. *own*: what its asset says.
    /// That every building is shown at work is the viewer's choice: it has no workers to count.
    pub fn of(&self, own: &Own) -> Vec<i64> {
        let start = self.start(own);
        if !own.is_fed {
            // One without that sequence, as the volcano, is shown at work too: the viewer's choice.
            return start.into_iter().chain(self.work.choices.iter().map(|own| own.0)).collect();
        }
        let event = |event: &Event| {
            let choices: Vec<i64> = event.choices.iter().map(|own| own.0).collect();
            choices.into_iter().chain(event.usual)
        };
        let mut found: Vec<i64> = event(&self.work).collect();
        found.extend(start);
        found.extend(event(&self.idle));
        let mut seen = std::collections::HashSet::new();
        found.retain(|number| seen.insert(*number));
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_asset_says_only_what_is_other_than_usual() {
        let text = "<A><Values><Mesh><DefaultSequence><SequenceAction>Work</SequenceAction></DefaultSequence>\
            </Mesh></Values></A>";
        let mut found = Own::of(Node::read(text).find("values"));
        assert_eq!(
            found,
            Own { parts: [Some("Work".into()), None, None], is_object: true, is_fed: false }
        );
        assert_eq!(found.weight(), Some(false));
        let all = |own: [&str; 3]| own.map(|own| Some(own.into()));
        found.fill(&Own { parts: all(["A", "B", "1"]), is_object: false, is_fed: true });
        assert_eq!((&found.parts, found.weight()), (&all(["Work", "B", "1"]), Some(true)));
        assert_eq!((Own::of(None), Own::default().weight()), (Own::default(), None));
    }

    #[test]
    fn work_comes_before_what_the_asset_says_and_idle_last() {
        let event = |all: &[i64], usual| Event {
            choices: all.iter().map(|&own| (own, 100.0)).collect(),
            usual,
        };
        let opens =
            Opens { work: event(&[9], Some(3)), idle: event(&[5, 9], None), ..Opens::default() };
        assert_eq!(opens.of(&Own { is_fed: true, ..Own::default() }), [9, 3, 5]);
        assert_eq!((opens.of(&Own::default()), opens.of_part()), (vec![9], vec![9]));
    }
}
