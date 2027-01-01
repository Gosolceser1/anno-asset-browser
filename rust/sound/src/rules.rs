//! What differs between the games: where their sounds are, and which of them an object plays.
use std::collections::HashSet;
use std::sync::Arc;

use crate::around::{Known, States};
use crate::bank::{Bank, Source, Unsaid};
use crate::chance::Numbers;
use crate::cone;
use crate::crowd;
use crate::curves::Values;
use crate::ear::Hearing;
use crate::echo;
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

/// What a show of the viewer plays for something for which an asset has no sound. The game would be silent: this is the
/// viewer's own choice, among the sounds of the same game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StandsIn {
    Silence,
    /// What most objects of the game have for it.
    Usual,
    /// These, all together; and what the asset has for that other thing.
    These(&'static [Picked], Option<What>),
}

/// A sound of the game that the viewer took for something else.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Picked {
    pub sound: i64,
    /// So many decibels more than the game plays it.
    pub louder: f64,
    /// Of all that it begins only this recording.
    pub only: Option<u32>,
}

impl Picked {
    pub const fn new(sound: i64, louder: f64) -> Self {
        Self { sound, louder, only: None }
    }

    pub const fn only(self, recording: u32) -> Self {
        Self { only: Some(recording), ..self }
    }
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
    /// How copies of them become echoes. None: as above, and there are none.
    fn echoes(&self) -> Option<echo::Numbers> {
        None
    }
    /// The highest rank of a sound (`limits`). None: which of too many sounds goes is not known for that game, or not found,
    /// and there is no limit.
    fn highest_rank(&self) -> Option<f64> {
        None
    }
    /// Under which numbers the sounds learn of the region and the time of day. None: not found, and they play as they do
    /// where nobody tells them.
    fn known(&self) -> Option<&Known>;
    /// A container that has nothing for the switch that is on plays its usual one.
    fn falls_back(&self) -> bool;
    /// An action that jumps goes to a share of the length of the sound: proven in the exe of that game.
    fn jumps(&self) -> bool;
    /// The lists that are played with what an object shows; the others wait for something to happen.
    fn lists(&self) -> &[&'static str];
    fn playing(&self, cfg: &str, own: &Shows) -> Playing;
    /// The lists for something that happens to an asset, what counts most first: the first that has a sound is played.
    fn happens(&self, guid: i64, what: What) -> &'static [&'static str];
    /// The sound that is played for that whatever asset it happens to. None: the lists of the asset say it.
    fn everywhere(&self, _what: What) -> Option<i64> {
        None
    }
    /// What a show of the viewer plays for that when no list of the asset has a sound.
    fn stands_in(&self, what: What) -> StandsIn;
    /// What the game tells the sounds of an asset while that happens to it.
    fn values(&self, _guid: i64, _what: What) -> Values {
        Values::default()
    }
    /// What one sound is told that stands for several objects whose sounds are told these.
    fn together(&self, all: &[&Values]) -> Values {
        crowd::told(all)
    }
    /// The sound with which a volcano erupts, and what all sounds are told while it does. None: the game has none, or it is
    /// not found.
    fn eruption(&self) -> Option<&(i64, States)> {
        None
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
