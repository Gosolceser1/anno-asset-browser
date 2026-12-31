//! What a game tells all its sounds of the place and the time: the region of the camera and the time of day, as states
//! that switch and quieten sounds, and as values that their curves follow.
//!
//! The region: Anno1800.exe 0x140c4e320 with the asset at 0x140c4e5f6, Anno117.exe 0x143262fc0 with that at 0x143263101;
//! its `MetaSoundConfig` names a state for each region. The time of day: 0x1409b1b00 with the asset at 0x1409b1b69 and
//! 0x1434b8d40 with that at 0x1434b8db1; its `SessionSoundConfig` names one for each part of the day, and the two values
//! for how far that part is and how much daylight there is (anno_files::clock).
use std::collections::HashMap;

use anno_files::cfg::Node;
use anno_files::clock::{Part, Period};

use crate::curves::Values;
use crate::index::down;

/// The part of an asset that names the states of the regions.
pub const META: &str = "metasoundconfig";

/// The state that each group is in, both by their numbers in the banks.
pub type States = HashMap<u32, u32>;

/// Where and when an object is seen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Around {
    /// As the maps of the game name it; None: not known.
    pub region: Option<String>,
    pub period: Option<Period>,
}

/// All that the sounds of an object go by.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Situation {
    pub values: Values,
    pub states: States,
}

/// The numbers with which one game tells it.
#[derive(Clone, Debug, PartialEq)]
pub struct Known {
    region: u32,
    /// By the name of the region in small letters.
    regions: HashMap<String, u32>,
    period: u32,
    /// In the order of `Part`.
    periods: [u32; 4],
    progress: u32,
    daylight: u32,
}

impl Known {
    /// *meta* and *session*: what the two assets say. *number*: under which number the banks know an asset.
    pub fn of(
        meta: &Node,
        session: &Node,
        number: impl Fn(i64) -> Option<u32>,
    ) -> Result<Self, String> {
        let of = |node: &Node, path: &[&str]| {
            let own = down(node, path).and_then(|own| own.text.parse().ok());
            let own = own.ok_or_else(|| format!("{} is not named", path.join("/")))?;
            number(own).ok_or_else(|| format!("{own} ({}) has no number", path.join("/")))
        };
        let regions = meta.child("stregionconfig").into_iter().flat_map(|own| &own.children);
        let regions = regions
            .map(|own| Ok((own.name.clone(), of(own, &["state"])?)))
            .collect::<Result<HashMap<_, _>, String>>()?;
        if regions.is_empty() {
            return Err("no region has a state".into());
        }
        let period = |name: &str| of(session, &["daytimeperiodmapping", name, "statechoice"]);
        Ok(Self {
            region: of(meta, &["stregiongroup"])?,
            regions,
            period: of(session, &["daytimeperiod_stategroup"])?,
            periods: [period("sunrise")?, period("day")?, period("sunset")?, period("night")?],
            progress: of(session, &["daytimeprogressrtpc"])?,
            daylight: of(session, &["daylightpercentagertpc"])?,
        })
    }

    /// The regions that it names, in small letters.
    #[cfg(test)]
    pub(crate) fn names(&self) -> Vec<String> {
        let mut all: Vec<_> = self.regions.keys().cloned().collect();
        all.sort_unstable();
        all
    }

    /// Add what the game tells there and then.
    pub fn tells(&self, around: &Around, own: &mut Situation) {
        let region = around.region.as_ref().and_then(|own| self.regions.get(&own.to_lowercase()));
        own.states.extend(region.map(|own| (self.region, *own)));
        if let Some(Period { part, progress, daylight }) = around.period {
            let place = match part {
                Part::Sunrise => 0,
                Part::Day => 1,
                Part::Sunset => 2,
                Part::Night => 3,
            };
            own.states.insert(self.period, self.periods[place]);
            own.values.extend([(self.progress, progress), (self.daylight, daylight)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const META: &str =
        "<MetaSoundConfig><STRegionConfig><North><State>1</State></North><South><State>2</State>
        </South></STRegionConfig><STRegionGroup>3</STRegionGroup></MetaSoundConfig>";
    const SESSION: &str = "<SessionSoundConfig><DaytimePeriod_StateGroup>4</DaytimePeriod_StateGroup>
        <DaytimePeriodMapping><Sunrise><StateChoice>5</StateChoice></Sunrise><Day><StateChoice>6</StateChoice></Day>
        <Sunset><StateChoice>7</StateChoice></Sunset><Night><StateChoice>8</StateChoice></Night></DaytimePeriodMapping>
        <DaytimeProgressRTPC>9</DaytimeProgressRTPC><DaylightPercentageRTPC>10</DaylightPercentageRTPC>
        </SessionSoundConfig>";

    fn read(text: &str) -> Node {
        Node::read(text).children[0].clone()
    }

    #[test]
    fn the_place_and_the_time_are_told() {
        let number = |own: i64| Some(100 + own as u32);
        let own = Known::of(&read(META), &read(SESSION), number).unwrap();
        let period = Period { part: Part::Sunset, progress: 0.25, daylight: 0.75 };
        let around = Around { region: Some("South".into()), period: Some(period) };
        let mut told = Situation::default();
        own.tells(&around, &mut told);
        assert_eq!(told.states, HashMap::from([(103, 102), (104, 107)]));
        assert_eq!(told.values, HashMap::from([(109, 0.25), (110, 0.75)]));
        // Of what is not known nothing is told.
        let mut told = Situation::default();
        own.tells(&Around { region: Some("West".into()), period: None }, &mut told);
        assert_eq!(told, Situation::default());
    }

    #[test]
    fn one_that_is_missing_is_named() {
        let own = Known::of(&read(META), &read(SESSION), |own| (own != 7).then_some(1));
        assert_eq!(own.unwrap_err(), "7 (daytimeperiodmapping/sunset/statechoice) has no number");
        let own = Known::of(&read("<A/>"), &read(SESSION), |_| Some(1));
        assert!(own.is_err());
    }
}
