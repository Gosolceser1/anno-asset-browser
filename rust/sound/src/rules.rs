//! What differs between the games: where their sounds are, and which of them an object plays.
use std::collections::HashSet;
use std::sync::Arc;

use crate::around::Known;
use crate::bank::{Bank, Source, Unsaid};
use crate::chance::Numbers;
use crate::cone;
use crate::curves::Values;
use crate::ear::Hearing;
use crate::filter;
use crate::happens::What;
use crate::index::Index;
use crate::side;

/// What an object shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shows {
    pub sequence: Option<i64>,
    /// All sequences that it has.
    pub owned: HashSet<i64>,
}

/// What it plays with that.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Playing {
    /// The lists that go on, and those that are played once with every pass of the sequence.
    pub loops: Vec<&'static str>,
    pub once: Vec<&'static str>,
    /// What its sounds follow.
    pub values: Values,
}

pub trait Rules: Send + Sync {
    fn index(&self) -> &Index;
    /// None: not found in the exe, and nothing is left to chance.
    fn numbers(&self) -> Option<Numbers>;
    /// What the sounds hear from the camera. None: not found, and all is as loud as near by.
    fn hearing(&self) -> Option<Hearing>;
    /// What counts for what the banks do not say of a sound. None: not found, and nothing is played.
    fn unsaid(&self) -> Option<Unsaid>;
    /// None: not found, and nothing goes through a filter.
    fn filters(&self) -> Option<filter::Numbers>;
    /// From which side they come. None: not found or not known for that game, and each channel is heard as it is.
    fn sides(&self) -> Option<side::Numbers> {
        None
    }
    /// How much quieter they are beside where they go to. None: as above, and that does not count.
    fn cones(&self) -> Option<cone::Numbers> {
        None
    }
    /// Under which numbers the sounds learn of the region and the time of day. None: not found, and they play as they do
    /// where nobody tells them.
    fn known(&self) -> Option<&Known>;
    /// A container that has nothing for the switch that is on plays its usual one.
    fn falls_back(&self) -> bool;
    /// The lists that are played with what an object shows; the others wait for something to happen.
    fn lists(&self) -> &[&'static str];
    fn playing(&self, cfg: &str, own: &Shows) -> Playing;
    /// The list for something that happens.
    fn happens(&self, what: What) -> &'static str;
    /// What the game tells the sounds of an asset while that happens to it.
    fn values(&self, _guid: i64, _what: What) -> Values {
        Values::default()
    }
    /// Whether a projectile that hits cuts off the sound with which it left.
    fn hit_ends_launch(&self) -> bool;
    /// The banks for an event, a later one before an earlier one.
    fn banks(&self, event: u32) -> Result<Vec<Arc<Bank>>, String>;
    /// The file of a sound that is not in the banks.
    fn file(&self, own: &Source) -> Option<String>;
    /// How much louder it is heard, in decibels: the viewer's choice.
    fn gain(&self) -> f64;
    /// What was not found.
    fn notes(&self) -> Vec<String>;
}
