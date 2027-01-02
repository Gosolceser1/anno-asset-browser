//! Equal sounds close together are heard as one (Anno 1800).
//!
//! An `Audio` with `Cluster` is not played on each of the objects that have it: as soon as enough of them stand close
//! together and far enough from the ear, the game silences them and plays another recording, the one of its
//! `ClusterEvent`, in their middle. 0x140c42a50 of Anno1800.exe goes each frame through the looped sounds that are near
//! enough to be heard, begins a cluster with each (0x140c3b560) and lets the others join (0x140c42f50):
//!
//! * the same event (0x140c43396), and not nearer to the ear than `ClusteringDistance` (0x140c43445: it goes on with the
//!   next one if ClusteringDistance² > distance²);
//! * with it in the middle, middle = sum of the places / how many, no member is further from the middle than `ClusterRange`
//!   (0x140c43566, 0x140c435b3);
//! * it counts from `ClusterCount` members on (0x140c3b8a8), else its members are heard alone.
//!
//! One that stands already loses the members that the ear comes too near to (0x140c43258); then, while the furthest is
//! further from the middle than the range, that one goes and the middle is found anew (0x140c3bc70). What its members are
//! told it is told too: of each value the middle one, sorted\[(count - 1) >> 1\] (0x140c3c638), and how many they are
//! (0x140c3c7af) and how many of them have a productivity above 0 (0x140c3c7c8).
//!
//! Left out: a middle that moves smoothly (`ClusterSmoothPositioning`), as nothing here walks; and the members do not change
//! from one cluster to another while the camera moves. Each ungrouped member retains its position.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use anno_files::cfg::Node;

use crate::curves::Values;
use crate::index::gather;

type Point = [f64; 3];

/// The parts of an asset that say it.
pub const AUDIO: &str = "audio";
pub const GLOBAL: &str = "globalsoundeventconfig";

/// When equal sounds are heard as one, and as which.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gathers {
    /// Metres from the middle.
    pub range: f64,
    pub count: usize,
    /// One that is nearer to the ear is heard alone.
    pub near: f64,
    /// The sound asset that is played for all of them.
    pub event: i64,
}

impl Gathers {
    /// *own*: what the asset says under `AUDIO`; *usual*: files that hold what counts where it says nothing; *global*: what
    /// the one asset with `GLOBAL` says. None: this sound never gathers.
    pub fn of(own: &Node, usual: &[&Node], global: &Node) -> Result<Option<Self>, String> {
        let mut levels = Vec::new();
        usual.iter().for_each(|file| gather(file, AUDIO, &mut levels));
        levels.push(own);
        let said = |name: &str| {
            let all = levels.iter().rev().map(|one| one.value(name));
            all.into_iter().find(|own| !own.is_empty())
        };
        if said("cluster") != Some("1") {
            return Ok(None);
        }
        let number = |name: &str| {
            let own = said(name).and_then(|own| own.parse::<f64>().ok());
            own.ok_or_else(|| format!("{name} is in no file"))
        };
        let mut links = Vec::new();
        own.child("clusterevent").into_iter().for_each(|own| gather(own, "audiolink", &mut links));
        let Some(event) = links.iter().find_map(|own| own.text.parse().ok()) else {
            return Ok(None);
        };
        let kind = said("soundeventtype").ok_or("SoundEventType is in no file")?.to_lowercase();
        let of_kind = global.child("clusteringdetails").and_then(|own| own.child(&kind));
        let near = of_kind.and_then(|own| own.number("clusteringdistance")).or_else(|| {
            // What holds for a kind that the asset does not name stands where the files describe one of the list.
            let mut all = Vec::new();
            usual.iter().for_each(|file| gather(file, GLOBAL, &mut all));
            let all = all.iter().filter_map(|own| own.child("clusteringdetails"));
            all.rev().find_map(|own| own.number("clusteringdistance"))
        });
        Ok(Some(Self {
            range: number("clusterrange")?,
            count: number("clustercount")? as usize,
            near: near.ok_or("ClusteringDistance is in no file")?,
            event,
        }))
    }
}

fn apart(one: Point, other: Point) -> f64 {
    [0, 1, 2].iter().map(|&axis| (one[axis] - other[axis]).powi(2)).sum()
}

fn middle(all: &[Point]) -> Point {
    let count = all.len().max(1) as f64;
    [0, 1, 2].map(|axis| all.iter().map(|own| own[axis]).sum::<f64>() / count)
}

/// The places of one sound, and which of them may be heard as one.
pub struct Crowd {
    rule: Gathers,
    places: Vec<Point>,
    groups: Vec<Vec<usize>>,
    /// For the ear that asked last.
    last: Mutex<Option<(Option<Point>, Heard)>>,
}

/// What an ear hears of them.
#[derive(Clone, Debug, PartialEq)]
struct Heard {
    /// Where each group sounds; None: it is silent, and its members are heard alone.
    groups: Vec<Option<Point>>,
    /// Per original object, true when no sounding group contains it.
    alone: Vec<bool>,
}

impl Crowd {
    /// None: there are never enough of them close together.
    pub fn of(rule: Gathers, places: Vec<Point>) -> Option<Self> {
        let mut is_free = vec![true; places.len()];
        let mut groups = Vec::new();
        for first in 0..places.len() {
            if !is_free[first] {
                continue;
            }
            let mut own = vec![first];
            for next in (0..places.len()).filter(|&next| next != first && is_free[next]) {
                own.push(next);
                let all: Vec<Point> = own.iter().map(|&one| places[one]).collect();
                let at = middle(&all);
                if all.iter().any(|one| apart(*one, at) > rule.range.powi(2)) {
                    own.pop();
                }
            }
            if own.len() >= rule.count {
                own.iter().for_each(|&one| is_free[one] = false);
                groups.push(own);
            }
        }
        let last = Mutex::default();
        (!groups.is_empty()).then_some(Self { rule, places, groups, last })
    }

    pub fn groups(&self) -> &[Vec<usize>] {
        &self.groups
    }

    /// Without an *ear* all are far away.
    fn heard(&self, ear: Option<Point>) -> Heard {
        let mut is_alone = vec![true; self.places.len()];
        let mut groups = Vec::new();
        for group in &self.groups {
            let is_far = |one: &usize| {
                ear.is_none_or(|ear| self.rule.near.powi(2) <= apart(self.places[*one], ear))
            };
            let mut own: Vec<usize> = group.iter().copied().filter(is_far).collect();
            let mut at = None;
            while own.len() >= self.rule.count.max(1) {
                let all: Vec<Point> = own.iter().map(|&one| self.places[one]).collect();
                let now = middle(&all);
                let off = all.iter().map(|one| apart(*one, now)).enumerate();
                let (furthest, off) =
                    off.fold((0, -1.0), |most, own| if own.1 > most.1 { own } else { most });
                if off <= self.rule.range.powi(2) {
                    at = Some(now);
                    break;
                }
                own.remove(furthest);
            }
            if at.is_some() {
                own.iter().for_each(|&one| is_alone[one] = false);
            }
            groups.push(at);
        }
        Heard { groups, alone: is_alone }
    }
}

/// Anno 1800 removes only successful cluster members from individual playback.
/// See sound.md, "Cluster members and individual loops".
#[derive(Clone, Copy, Debug)]
pub(crate) enum Source {
    Group(usize),
    Member(usize),
}

#[derive(Clone)]
pub struct Seat {
    pub(crate) crowd: Arc<Crowd>,
    pub(crate) source: Source,
}

impl std::fmt::Debug for Seat {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(to, "Seat({:?})", self.source)
    }
}

impl Seat {
    /// Where it sounds for that *ear*, or from far away without one; None: it is silent.
    pub fn at(&self, ear: Option<Point>) -> Option<Point> {
        let mut last = self.crowd.last.lock().unwrap_or_else(PoisonError::into_inner);
        if last.as_ref().is_none_or(|own| own.0 != ear) {
            *last = Some((ear, self.crowd.heard(ear)));
        }
        let heard = &last.as_ref()?.1;
        match self.source {
            Source::Group(i) => heard.groups[i],
            Source::Member(i) => heard.alone[i].then_some(self.crowd.places[i]),
        }
    }

    /// Where it stands while nobody listens.
    pub fn begins(&self) -> Point {
        let group = match self.source {
            Source::Group(i) => i,
            Source::Member(i) => return self.crowd.places[i],
        };
        let all = self.crowd.groups[group].iter().map(|&own| self.crowd.places[own]);
        middle(&all.collect::<Vec<_>>())
    }
}

/// What a cluster is told whose members are told these *all*.
pub fn told(all: &[&Values]) -> Values {
    let mut known: HashMap<u32, Vec<f64>> = HashMap::new();
    for (number, value) in all.iter().flat_map(|own| own.iter()) {
        known.entry(*number).or_default().push(*value);
    }
    let middle = known.into_iter().map(|(number, mut own)| {
        own.sort_by(f64::total_cmp);
        (number, own[(own.len() - 1) >> 1])
    });
    middle.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULE: Gathers = Gathers { range: 8.0, count: 2, near: 7.0, event: 5 };

    fn crowd(places: &[f64]) -> Option<Crowd> {
        Crowd::of(RULE, places.iter().map(|&own| [own, 0.0, 0.0]).collect())
    }

    #[test]
    fn those_close_together_are_one() {
        assert!(crowd(&[0.0]).is_none() && crowd(&[0.0, 17.0]).is_none());
        assert_eq!(crowd(&[0.0, 16.0]).unwrap().groups(), [[0, 1]]);
        // The third would be 9 from the middle; the two behind are a cluster of their own.
        assert_eq!(crowd(&[0.0, 9.0, 18.0, 26.0]).unwrap().groups(), [[0, 1], [2, 3]]);
    }

    #[test]
    fn one_near_the_ear_is_heard_alone() {
        let own = Arc::new(crowd(&[0.0, 4.0, 8.0, 60.0]).unwrap());
        let seats = [
            Source::Group(0),
            Source::Member(0),
            Source::Member(1),
            Source::Member(2),
            Source::Member(3),
        ]
        .map(|source| Seat { crowd: own.clone(), source });
        let at = |x, y| seats.each_ref().map(|seat| seat.at(Some([x, y, 0.])).map(|p| p[0]));
        assert_eq!(at(4., 50.), [Some(4.), None, None, None, Some(60.)]);
        assert_eq!(at(-4., 0.), [Some(6.), Some(0.), None, None, Some(60.)]);
        assert_eq!(at(-2., 0.), [None, Some(0.), Some(4.), Some(8.), Some(60.)]);
        // Just as far counts as far. Members are silenced again after rejoining.
        assert_eq!(at(-7., 0.), [Some(4.), None, None, None, Some(60.)]);
        assert_eq!(seats[0].at(None), Some([4., 0., 0.]));
        assert_eq!(seats[4].at(None), Some([60., 0., 0.]));
        assert_eq!(seats[0].begins(), [4.0, 0.0, 0.0]);
        assert_eq!(seats[2].begins(), [4.0, 0.0, 0.0]);
    }

    #[test]
    fn a_cluster_is_told_the_middle_of_what_its_members_are_told() {
        let all: [Values; 4] =
            [[(1, 0.0)], [(1, 100.0)], [(1, 50.0)], [(2, 3.0)]].map(Values::from);
        let own = told(&all.iter().collect::<Vec<_>>());
        assert_eq!((own[&1], own[&2]), (50.0, 3.0));
        assert_eq!(told(&[&all[0], &all[1]])[&1], 0.0);
    }

    #[test]
    fn the_files_say_who_gathers() {
        let usual = Node::read(
            "<A><Audio><Kill>0</Kill></Audio><DefaultContainerValues><GlobalSoundEventConfig><ClusteringDetails>
             <ClusteringDistance>8</ClusteringDistance></ClusteringDetails></GlobalSoundEventConfig>
             </DefaultContainerValues><DefaultValues><Audio><ClusterRange>5</ClusterRange><ClusterCount>4</ClusterCount>
             <SoundEventType>Default</SoundEventType></Audio></DefaultValues></A>",
        );
        let global = Node::read(
            "<G><ClusteringDetails><Default><ClusteringDistance>7</ClusteringDistance></Default></ClusteringDetails></G>",
        );
        let global = global.child("g").unwrap_or(&global);
        let of = |text: &str| {
            let own = Node::read(&format!("<Audio>{text}</Audio>"));
            Gathers::of(own.child("audio").unwrap_or(&own), &[&usual], global)
        };
        let link = "<ClusterEvent><Values><AudioLink><AudioLink>9</AudioLink></AudioLink></Values></ClusterEvent>";
        assert_eq!(of(link), Ok(None));
        assert_eq!(of("<Cluster>1</Cluster>"), Ok(None));
        let own = of(&format!("<Cluster>1</Cluster>{link}")).unwrap().unwrap();
        assert_eq!(own, Gathers { range: 5.0, count: 4, near: 7.0, event: 9 });
        let herd = "<Cluster>1</Cluster><ClusterCount>2</ClusterCount><SoundEventType>SmallHerd</SoundEventType>";
        let own = of(&format!("{herd}{link}")).unwrap().unwrap();
        assert_eq!((own.count, own.near), (2, 8.0));
    }
}
