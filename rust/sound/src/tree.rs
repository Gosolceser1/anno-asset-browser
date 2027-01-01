//! What an event plays: its actions, containers and sounds as a tree.
//!
//! Only what starts something is followed. What follows the camera (ear.rs) changes while something sounds: its curves
//! stay beside the volume.
//!
//! A container of switches plays what belongs to the state that the game is in, or to the switch that a value turns
//! (Anno1800.exe 0x144a6aa10 with 0x144a1c850 and 0x144a25110, Anno117.exe 0x145088740 with 0x144fde750). Where nobody
//! says anything both play the usual one. Where the container has nothing for it, Anno 1800 falls back on the usual one
//! (0x144a6acc8) and Anno 117 plays nothing (0x145086ea0). What the viewer does not tell, as it does not know it, is
//! noted; the engine of Anno 1800 would be in its state "none" there.
//!
//! What stays at or below the quietest loudness of the banks is not played (0x1449f4830, 0x14505fc60).
use std::collections::HashMap;
use std::sync::Arc;

use crate::around::Situation;
use crate::bank::{
    Added, Bank, By, Change, Cone, Fade, Jump, Object, Placing, Prop, Reach, Source, Steps, Turns,
    Unsaid, What, object,
};
use crate::curves::{Curve, Drives, Filter, Values, sum};
use crate::echo::{Echo, Equaliser};
use crate::filter::{PASSES, Take, Takes, joined};
use crate::limits::{Below, Group, Rank};

/// The number of an action that plays something, in its upper byte.
const PLAYS: u16 = 0x0400;

/// How long something waits before it starts, in seconds, and what is drawn on top of that.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wait {
    pub least: f64,
    pub range: [f64; 2],
}

impl Wait {
    fn of(own: &Object) -> Self {
        Self {
            least: own.props.get(Prop::InitialDelay).unwrap_or(0.0),
            range: own.props.range(Prop::InitialDelay).unwrap_or_default(),
        }
    }
}

/// Where a sound plays, and what the banks say of its sides.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Set {
    pub placing: Placing,
    /// Set by hand, -100 left to 100 right.
    pub across: f64,
    /// The same from -100 behind to 100 in front.
    pub along: f64,
    /// Percent of what is in front that the speaker in the middle has.
    pub centre: f64,
    /// Percent that its place counts.
    pub share: Option<f64>,
    /// By how far it is on the ground of the ear.
    pub width: Option<Curve>,
    pub focus: Option<Curve>,
    pub cone: Option<Cone>,
}

/// One sound. Its ranges are what each start of it draws anew: one for every node above it that has one.
#[derive(Clone, Debug, PartialEq)]
pub struct Voice {
    pub id: u32,
    pub source: Source,
    pub wait: Wait,
    /// 0: for ever.
    pub loops: i64,
    pub loops_range: [i64; 2],
    /// Decibels, without what *live* adds.
    pub volume: f64,
    pub volume_ranges: Vec<[f64; 2]>,
    /// Cents.
    pub pitch: f64,
    pub pitch_ranges: Vec<[f64; 2]>,
    /// What its filters take away.
    pub takes: Takes,
    /// The curves of its volume that follow the camera.
    pub live: Vec<Curve>,
    pub side: Set,
    /// Those that let only so many of them play.
    pub groups: Vec<Group>,
    pub rank: Rank,
    pub below: Below,
    /// The copies of it that go to buses for echoes.
    pub echoes: Vec<Echo>,
}

impl Voice {
    /// Decibels: louder than that it never gets, whatever is drawn and wherever the camera is.
    fn most(&self) -> f64 {
        let drawn: f64 = self.volume_ranges.iter().map(|own| own[0].max(own[1])).sum();
        self.volume + drawn + self.live.iter().map(Curve::most).sum::<f64>()
    }
}

/// A switch that goes by a value of the camera.
#[derive(Clone, Debug, PartialEq)]
pub struct Turned {
    pub id: u32,
    pub wait: Wait,
    pub steps: Steps,
    /// The value where nothing tells it.
    pub value: f64,
    /// Which of the nodes each switch plays.
    pub switches: Vec<(u32, Vec<usize>)>,
    /// What plays for a switch that it does not have.
    pub back: Vec<usize>,
    /// None: it cannot be played.
    pub nodes: Vec<(Option<Item>, Fade)>,
}

impl Turned {
    /// The switch that is on at *value*, and the nodes that play then.
    pub fn at(&self, value: f64) -> (Option<u32>, &[usize]) {
        let on = self.steps.at(value);
        let own = self.switches.iter().rev().find(|own| Some(own.0) == on);
        (on, own.map_or(&self.back, |own| &own.1))
    }
}

/// A container that plays one after another, in order or at random.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub id: u32,
    pub wait: Wait,
    /// Its transition has what the game's values add, without those that follow the camera.
    pub turns: Turns,
    pub live: Vec<Curve>,
    /// Weight and what is played; None: it cannot be played.
    pub choices: Vec<(i64, Option<Item>)>,
}

impl Row {
    pub fn is_random(&self) -> bool {
        self.turns.mode == 0
    }

    /// It plays all of them, not one each time.
    pub fn is_continuous(&self) -> bool {
        self.turns.flags & 8 != 0
    }

    pub fn starts_over(&self) -> bool {
        self.turns.flags & 2 != 0
    }

    pub fn turns_back(&self) -> bool {
        self.turns.flags & 4 != 0
    }

    /// All objects share where it stands.
    pub fn is_global(&self) -> bool {
        self.turns.flags & 16 != 0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Voice(Arc<Voice>),
    Row(Arc<Row>),
    /// Other ones when the camera moves.
    Turned(Arc<Turned>),
    /// All of them together.
    Layer(Wait, Vec<Item>),
    /// Only so many percent of the times.
    Chance(f64, Box<Item>),
    /// After a drawn time between these, in whole milliseconds.
    Late([i64; 2], Box<Item>),
    /// What of it sounds first begins somewhere else than at its start.
    Jumps(Jump, Box<Item>),
}

impl Item {
    /// All sounds in it.
    pub fn voices(&self) -> Vec<&Voice> {
        let mut all = Vec::new();
        self.gather(&mut all);
        all
    }

    fn gather<'a>(&'a self, all: &mut Vec<&'a Voice>) {
        match self {
            Self::Voice(own) => all.push(own),
            Self::Row(own) => {
                own.choices.iter().filter_map(|own| own.1.as_ref()).for_each(|own| own.gather(all));
            }
            Self::Turned(own) => {
                own.nodes.iter().filter_map(|own| own.0.as_ref()).for_each(|own| own.gather(all));
            }
            Self::Layer(_, own) => own.iter().for_each(|own| own.gather(all)),
            Self::Chance(_, own) | Self::Late(_, own) | Self::Jumps(_, own) => own.gather(all),
        }
    }

    /// Of all that is in it only that recording, when and how often it would come; None: it is not in it.
    pub fn only(&self, recording: u32) -> Option<Self> {
        match self {
            Self::Voice(own) => (own.source.media == recording).then(|| self.clone()),
            Self::Row(row) => {
                let mut row = (**row).clone();
                // The others go whole: what cannot be played would be drawn all the same, and then all is silent.
                let has = |(weight, own): (i64, Option<Self>)| {
                    Some((weight, Some(own?.only(recording)?)))
                };
                row.choices = row.choices.into_iter().filter_map(has).collect();
                (!row.choices.is_empty()).then(|| Self::Row(row.into()))
            }
            Self::Turned(own) => {
                let mut own = (**own).clone();
                for (node, _) in &mut own.nodes {
                    *node = node.take().and_then(|own| own.only(recording));
                }
                own.nodes.iter().any(|own| own.0.is_some()).then(|| Self::Turned(own.into()))
            }
            Self::Layer(wait, own) => {
                let own: Vec<_> = own.iter().filter_map(|own| own.only(recording)).collect();
                (!own.is_empty()).then_some(Self::Layer(*wait, own))
            }
            Self::Chance(share, own) => Some(Self::Chance(*share, own.only(recording)?.into())),
            Self::Late(wait, own) => Some(Self::Late(*wait, own.only(recording)?.into())),
            Self::Jumps(to, own) => Some(Self::Jumps(*to, own.only(recording)?.into())),
        }
    }

    /// Whether anything of it is left to chance.
    pub fn draws(&self) -> bool {
        let varies = |own: &Wait| own.range[0] != own.range[1];
        match self {
            Self::Voice(own) => {
                varies(&own.wait)
                    || !own.volume_ranges.is_empty()
                    || !own.pitch_ranges.is_empty()
                    || own.loops_range != [0; 2]
            }
            Self::Layer(wait, own) => varies(wait) || own.iter().any(Self::draws),
            Self::Turned(own) => {
                let mut nodes = own.nodes.iter().filter_map(|own| own.0.as_ref());
                varies(&own.wait) || nodes.any(Self::draws)
            }
            _ => true,
        }
    }

    fn is_silent(&self, quietest: f64) -> bool {
        self.voices().iter().all(|own| own.most() <= quietest)
    }
}

/// What an event starts, and after how many seconds each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Playback {
    pub items: Vec<(f64, Item)>,
    /// What was not followed.
    pub notes: Vec<String>,
}

impl Playback {
    pub fn voices(&self) -> Vec<&Voice> {
        self.items.iter().flat_map(|own| own.1.voices()).collect()
    }
}

#[cfg(test)]
impl Object {
    fn parameters(&self) -> Vec<u32> {
        let mut all: Vec<_> = self.curves.iter().map(|own| own.parameter).collect();
        if let What::Blend { curves, .. } = &self.what {
            all.extend(curves.iter().flat_map(|own| &own.1).map(|own| own.parameter));
        }
        all
    }
}

struct Tree<'a> {
    banks: &'a [&'a Bank],
    told: Situation,
    /// The groups of switches that go by a value.
    follows: HashMap<u32, &'a Steps>,
    /// Decibels: what never gets louder is left out.
    quietest: f64,
    /// Of several values for a filter the highest counts.
    is_highest: bool,
    rule: Rule<'a>,
    /// Where what the running action starts jumps to, by the node.
    jumps: Vec<(u32, Jump)>,
    notes: Vec<String>,
}

/// What a game gives beside its banks.
#[derive(Clone, Copy, Debug)]
pub struct Rule<'a> {
    /// The numbers of the values that follow the camera.
    pub live: &'a [u32],
    /// A container without an entry for the switch that is on plays the usual one.
    pub falls_back: bool,
    /// An action that jumps goes to a share of the length: known for this game.
    pub jumps: bool,
    /// What counts for what the banks do not say.
    pub unsaid: Unsaid,
    /// None: there are no limits.
    pub highest_rank: Option<f64>,
}

/// What the event *id* plays. *told*: what the game tells about the object, the place and the time; the other values
/// have what the banks give them.
pub fn playback(banks: &[&Bank], id: u32, told: &Situation, rule: Rule) -> Playback {
    let settings = || banks.iter().map(|own| &own.settings);
    let usual = settings().flat_map(|own| &own.values).map(|(number, own)| (*number, own.value));
    let mut values: Values = usual.collect();
    values.extend(&told.values);
    let told = Situation { values, states: told.states.clone() };
    let follows = settings().flat_map(|own| &own.follows).map(|own| (*own.0, own.1)).collect();
    let quietest = settings().find_map(|own| own.quietest).unwrap_or(f64::NEG_INFINITY);
    let is_highest = settings().any(|own| own.is_highest);
    let mut tree =
        Tree { banks, told, follows, quietest, is_highest, rule, jumps: vec![], notes: vec![] };
    let Some(What::Event(actions)) = object(banks, id).map(|own| &own.what) else {
        return Playback {
            items: vec![],
            notes: vec![format!("event {id} not in the loaded banks")],
        };
    };
    let mut items = Vec::new();
    for (at, &action) in actions.iter().enumerate() {
        // Only what plays already can jump: the actions behind this one.
        tree.jumps = actions[at + 1..].iter().filter_map(|&own| tree.jump(own)).collect();
        items.extend(tree.action(action));
    }
    Playback { items, notes: tree.notes }
}

impl<'a> Tree<'a> {
    /// Once is enough.
    fn notes(&mut self, own: String) {
        if !self.notes.contains(&own) {
            self.notes.push(own);
        }
    }

    /// Whether that value follows the camera.
    fn is_live(&self, own: &Steps) -> bool {
        self.rule.live.contains(&own.parameter)
    }

    /// The switch that is on; None: nobody says which.
    fn turned(&mut self, by: Option<By>) -> Option<u32> {
        match by? {
            By::State(group) => {
                let own = self.told.states.get(&group).copied();
                if own.is_none() {
                    self.notes(format!(
                        "the state of {group} is not told here: the usual one plays"
                    ));
                }
                own
            }
            By::Object(group) => {
                let own = *self.follows.get(&group)?;
                if self.is_live(own) {
                    self.notes(format!("switch {group} does not follow the camera here"));
                }
                own.at(self.told.values.get(&own.parameter).copied().unwrap_or(0.0))
            }
        }
    }

    /// What the states that the game is in add to *nodes*, with the group of each. Anno 1800 has that in objects of their
    /// own.
    fn stated(&mut self, nodes: &[&'a Object]) -> Vec<(u32, Added)> {
        let mut all = Vec::new();
        for own in nodes.iter().flat_map(|own| &own.states) {
            let state = self.told.states.get(&own.group);
            let of_group = |more: &Added| (own.group, *more);
            match own.changes.iter().find(|one| Some(&one.0) == state).map(|own| &own.1) {
                None => {}
                Some(Change::Of(own)) => all.extend(own.iter().map(of_group)),
                Some(Change::By(id)) => match object(self.banks, *id).map(|own| &own.what) {
                    Some(What::State(own)) => all.extend(own.iter().map(of_group)),
                    _ => self.notes(format!("what the state {id} changes is not in the banks")),
                },
            }
        }
        all
    }

    /// The node that the action *id* makes jump at once, and where to.
    fn jump(&self, id: u32) -> Option<(u32, Jump)> {
        let own = object(self.banks, id)?;
        let What::Action { target, jump: Some(jump), .. } = own.what else { return None };
        let is_now = own.props.get(Prop::Delay).unwrap_or(0.0) == 0.0;
        (self.rule.jumps && jump.is_share && is_now).then_some((target, jump))
    }

    fn action(&mut self, id: u32) -> Option<(f64, Item)> {
        let own = object(self.banks, id);
        let Some((own, What::Action { kind, target, .. })) = own.map(|own| (own, &own.what)) else {
            self.notes.push(format!("action {id} missing"));
            return None;
        };
        if self.jump(id).is_some() {
            return None; // the action before it has it
        }
        if kind & 0xff00 != PLAYS {
            self.notes.push(format!("action type {kind:#06x} not played"));
            return None;
        }
        let wait = own.props.get(Prop::Delay).unwrap_or(0.0) / 1000.0;
        let mut item = self.item(*target, &[], false)?;
        let percent = own.props.get(Prop::Probability).unwrap_or(self.rule.unsaid.chance);
        if percent < 100.0 {
            item = Item::Chance(percent, Box::new(item));
        }
        let range = own.props.range(Prop::Delay).unwrap_or_default().map(|own| own as i64);
        if range != [0; 2] {
            item = Item::Late(range, Box::new(item));
        }
        Some((wait, item))
    }

    /// None: nothing of it plays. *seen*: what it lies in. *faded*: also what the curves make silent, as a container
    /// picks that like any other.
    fn item(&mut self, id: u32, seen: &[u32], faded: bool) -> Option<Item> {
        let own = self.node(id, seen, faded)?;
        let to = self.jumps.iter().rev().find(|own| own.0 == id).map(|own| own.1);
        Some(match to {
            Some(to) => Item::Jumps(to, own.into()),
            None => own,
        })
    }

    fn node(&mut self, id: u32, seen: &[u32], faded: bool) -> Option<Item> {
        let Some(own) = object(self.banks, id) else {
            self.notes.push(format!("node {id} not in the loaded banks"));
            return None;
        };
        if seen.contains(&id) {
            self.notes.push(format!("node {id} loops back on itself"));
            return None;
        }
        let seen = [seen, &[id]].concat();
        match &own.what {
            What::Sound(source) => {
                #[cfg(test)]
                self.tells_silence(own, *source);
                if let Some(why) = source.is_no_sound() {
                    self.notes(format!("{id} {why}"));
                    return None;
                }
                let own = self.voice(own, *source);
                (faded || own.most() > self.quietest).then(|| Item::Voice(Arc::new(own)))
            }
            What::Random(turns) => {
                let choice = |&(child, weight): &(u32, i32)| {
                    (i64::from(weight), self.item(child, &seen, true))
                };
                let choices: Vec<_> = turns.playlist.iter().map(choice).collect();
                let is_silent = |own: &Item| own.is_silent(self.quietest);
                if !faded && choices.iter().all(|own| own.1.as_ref().is_none_or(is_silent)) {
                    return None;
                }
                let curves = own.curves.iter().filter(|own| own.drives == Drives::Transition);
                let (live, fixed) = self.split(curves);
                let more = 1000.0 * sum(fixed, Drives::Transition, &self.told.values);
                let turns = Turns { transition: turns.transition + more, ..turns.clone() };
                let live = live.into_iter().cloned().collect();
                Some(Item::Row(Arc::new(Row { id, wait: Wait::of(own), turns, live, choices })))
            }
            What::Blend { children, .. } => Some(self.layer(own, children, &seen)),
            What::Switch { by: Some(By::Object(group)), usual, switches, fades: Some(fades) }
                if self.follows.get(group).is_some_and(|own| self.is_live(own)) =>
            {
                let steps = self.follows[group].clone();
                let mut ids: Vec<u32> = switches.iter().flat_map(|own| own.1.clone()).collect();
                ids.sort_unstable();
                ids.dedup();
                let at = |own: &u32| ids.binary_search(own).ok();
                let switches: Vec<(u32, Vec<usize>)> = switches
                    .iter()
                    .map(|own| (own.0, own.1.iter().filter_map(at).collect()))
                    .collect();
                let back = switches.iter().rev().find(|own| Some(own.0) == *usual);
                let back = back.filter(|_| self.rule.falls_back);
                let back = back.map_or_else(Vec::new, |own| own.1.clone());
                let fade = |id: u32| fades.iter().find(|own| own.0 == id).map(|own| own.1);
                let nodes: Vec<_> = ids
                    .iter()
                    .map(|&id| (self.item(id, &seen, false), fade(id).unwrap_or_default()))
                    .collect();
                if nodes.iter().all(|own| own.0.is_none()) {
                    return None;
                }
                let value = self.told.values.get(&steps.parameter).copied().unwrap_or(0.0);
                let wait = Wait::of(own);
                Some(Item::Turned(Arc::new(Turned {
                    id,
                    wait,
                    steps,
                    value,
                    switches,
                    back,
                    nodes,
                })))
            }
            What::Switch { by, usual, switches, .. } => {
                let nodes = |wanted: Option<u32>| {
                    let own = switches.iter().rev().find(|own| Some(own.0) == wanted);
                    own.map(|own| &own.1[..])
                };
                let turned = self.turned(*by).or(*usual);
                let back = nodes(*usual).filter(|_| self.rule.falls_back);
                let nodes = nodes(turned).or(back).unwrap_or_default();
                if nodes.is_empty() {
                    let turned = turned.map_or("nothing".into(), |own| own.to_string());
                    self.notes(format!("switch {id}: {turned} plays nothing"));
                }
                Some(self.layer(own, nodes, &seen))
            }
            _ => {
                self.notes.push(format!("node {id} is of a kind that is not played"));
                None
            }
        }
    }

    fn layer(&mut self, own: &Object, children: &[u32], seen: &[u32]) -> Item {
        let items = children.iter().filter_map(|&child| self.item(child, seen, false)).collect();
        Item::Layer(Wait::of(own), items)
    }

    fn above(&self, own: &'a Object) -> Vec<&'a Object> {
        let mut all = vec![own];
        while let Some(next) = object(self.banks, all[all.len() - 1].parent)
            && !all.iter().any(|own| own.id == next.id)
        {
            all.push(next);
        }
        all
    }

    /// Those of *curves* that follow the camera, and the others.
    fn split<'b>(
        &self,
        curves: impl IntoIterator<Item = &'b Curve>,
    ) -> (Vec<&'b Curve>, Vec<&'b Curve>) {
        curves.into_iter().partition(|own| self.rule.live.contains(&own.parameter))
    }

    fn voice(&mut self, own: &'a Object, source: Source) -> Voice {
        let above = self.above(own);
        let added = |props: &[Prop]| -> f64 {
            let of =
                |own: &&Object| props.iter().filter_map(|&prop| own.props.get(prop)).sum::<f64>();
            above.iter().map(of).sum()
        };
        let ranges = |props: &[Prop]| {
            let of = |own: &&'a Object| {
                props.iter().filter_map(|&prop| own.props.range(prop)).collect::<Vec<_>>()
            };
            above.iter().flat_map(of).collect()
        };
        // The nearest that has a bus of its own; what those above it say of their way to theirs does not count
        // (Anno1800.exe 0x144a140a9 to 0x144a140d2 and 0x144a1412f, Anno117.exe 0x14507b1cd and 0x14507b31c).
        let nearest = above.iter().position(|own| own.bus != 0);
        let buses = nearest.map_or(vec![], |own| self.buses(above[own].bus));
        let of_bus = |own: &&Object| {
            VOLUMES_OF_BUS.iter().filter_map(|&prop| own.props.get(prop)).sum::<f64>()
        };
        let nodes = [&above[..], &buses].concat();
        let stated = self.stated(&nodes);
        let stated = |of| -> f64 {
            stated.iter().map(|own| own.1).filter(|own| own.0 == of).map(|own| own.1).sum()
        };
        let mut curves: Vec<_> = (0..above.len()).flat_map(|own| acting(&above, own)).collect();
        let pitch = sum(curves.iter().copied(), Drives::Pitch, &self.told.values);
        curves.extend(buses.iter().flat_map(|own| &own.curves));
        let (by_distance, cone) = self.by_distance(&above);
        let has_shelf = nodes.iter().any(|own| own.props.get(Prop::Shelf).is_some())
            || curves.iter().copied().chain(&by_distance).any(|own| own.drives == Drives::Shelf);
        if has_shelf {
            self.notes(format!("the high tones of {} are not lifted: how is NOT FOUND", own.id));
        }
        let (live, fixed) = self.split(curves.iter().copied().filter(|own| own.is_loudness()));
        let add = |of| sum(fixed.iter().copied(), of, &self.told.values);
        let to_bus = nearest.and_then(|own| above[own].props.get(Prop::OutputBusVolume));
        let alone = added(&[Prop::Volume, Prop::MakeupGain]);
        let volume = alone
            + to_bus.unwrap_or(0.0)
            + buses.iter().map(of_bus).sum::<f64>()
            + stated(Drives::Volume)
            + add(Drives::Volume)
            + add(Drives::Fade);
        let live = live.into_iter().chain(by_distance.iter().filter(|own| own.is_loudness()));
        let live = live.cloned().collect();
        let echoes = self.echoes(&above, &buses, &by_distance, volume);
        let far = |of| by_distance.iter().find(|own| own.drives == Drives::Filter(of)).cloned();
        let curves_to_bus = nearest.map_or(vec![], |own| acting(&above, own));
        let to_bus = nearest.map(|own| above[own]);
        let to_bus = [0, 1].map(|at| Take {
            far: far(Filter::Far(PASSES[at])),
            beside: cone.map_or(0.0, |own| own.takes[at]),
            ..self.take(Filter::Bus(PASSES[at]), to_bus.as_slice(), &curves_to_bus)
        });
        let of_buses = buses.iter().map(|&bus| {
            let curves: Vec<_> = bus.curves.iter().collect();
            PASSES.map(|pass| self.take(Filter::Bus(pass), &[bus], &curves))
        });
        let ways = std::iter::once(to_bus).chain(of_buses);
        let ways = ways.filter(|own| !own.iter().all(Take::is_nothing)).collect();
        let takes = Takes {
            own: PASSES.map(|pass| self.take(Filter::Own(pass), &nodes, &curves)),
            ranges: PASSES.map(|pass| ranges(&[Prop::Filter(Filter::Own(pass))])),
            ways,
            is_highest: self.is_highest,
        };
        let whole = |own: f64| own as i64;
        let loops = own.props.get(Prop::Loop).map_or(self.rule.unsaid.loops, whole);
        let (groups, rank) = match self.ranked(&above, &by_distance) {
            Some(rank) => ([groups(&above), groups(&buses)].concat(), rank),
            None => Default::default(),
        };
        let below = above.iter().find_map(|own| own.crowd.below);
        let below = below.or(above.last().map(|own| own.crowd.usual_below)).unwrap_or_default();
        Voice {
            id: own.id,
            source,
            wait: Wait::of(own),
            loops,
            loops_range: own.props.range(Prop::Loop).unwrap_or_default().map(whole),
            volume,
            volume_ranges: ranges(&[Prop::Volume, Prop::MakeupGain]),
            pitch: added(&[Prop::Pitch]) + stated(Drives::Pitch) + pitch,
            pitch_ranges: ranges(&[Prop::Pitch]),
            takes,
            live,
            side: Set { cone, ..self.set(&above, &by_distance) },
            groups,
            rank,
            below: Below::of(below, loops == 0),
            echoes,
        }
    }

    /// The copies that go to buses for echoes (`echo`): what the nearest node *above* with sends of its own says, or the
    /// topmost, and what each of its *buses* says. *volume*: that of the sound with all of these.
    fn echoes(
        &mut self,
        above: &[&'a Object],
        buses: &[&'a Object],
        by_distance: &[Curve],
        volume: f64,
    ) -> Vec<Echo> {
        let mut all = Vec::new();
        let own = above.iter().position(|own| own.sends.is_own).or(above.len().checked_sub(1));
        if let Some(at) = own {
            let curves: Vec<_> = (0..above.len()).flat_map(|own| acting(above, own)).collect();
            let far = by_distance.iter().filter(|own| own.drives == Drives::FarSend);
            let (fixed, mut live) = self.loudness(above, &curves, &LOUD);
            live.extend(far.cloned());
            all.extend(self.sent(above[at], &acting(above, at), fixed - volume, &live, false));
        }
        let Some(nearest) = above.iter().position(|own| own.bus != 0) else { return all };
        for at in (0..buses.len()).filter(|&own| buses[own].sends.buses != [0; 4]) {
            let (through, last) = (&buses[..at], buses[at]);
            let nodes = [above, &buses[..=at]].concat();
            let mut curves: Vec<_> = (0..above.len()).flat_map(|own| acting(above, own)).collect();
            curves.extend(buses[..=at].iter().flat_map(|own| &own.curves));
            let (mut fixed, mut live) = self.loudness(&nodes, &curves, &[]);
            let said = |own: &Object, of: &[Prop]| -> f64 {
                of.iter().filter_map(|&prop| own.props.get(prop)).sum()
            };
            fixed += above.iter().map(|own| said(own, &LOUD)).sum::<f64>();
            fixed += said(above[nearest], &[Prop::OutputBusVolume]);
            fixed += through.iter().map(|own| said(own, &VOLUMES_OF_BUS)).sum::<f64>();
            // What it gives on to the next bus does not count for what it sends (0x144a83010).
            fixed += said(last, &[Prop::Volume, Prop::BusVolume, Prop::MakeupGain]);
            live.extend(by_distance.iter().filter(|own| own.is_loudness()).cloned());
            let curves: Vec<_> = last.curves.iter().collect();
            all.extend(self.sent(last, &curves, fixed - volume, &live, true));
        }
        all
    }

    /// Decibels of *props*, states and *curves* of *nodes*, and those of the curves that follow the camera.
    fn loudness(
        &mut self,
        nodes: &[&'a Object],
        curves: &[&Curve],
        props: &[Prop],
    ) -> (f64, Vec<Curve>) {
        let of = |own: &&Object| props.iter().filter_map(|&of| own.props.get(of)).sum::<f64>();
        let said: f64 = nodes.iter().map(of).sum();
        let stated = self.stated(nodes).into_iter().map(|own| own.1);
        let stated: f64 = stated.filter(|own| own.0 == Drives::Volume).map(|own| own.1).sum();
        let (live, fixed) = self.split(curves.iter().copied().filter(|own| own.is_loudness()));
        let add = |of| sum(fixed.iter().copied(), of, &self.told.values);
        let fixed = said + stated + add(Drives::Volume) + add(Drives::Fade);
        (fixed, live.into_iter().cloned().collect())
    }

    /// The copies that *node* sends. *curves*: its own; *more* and *live*: how loud it is, as in `Echo`.
    fn sent(
        &mut self,
        node: &'a Object,
        curves: &[&Curve],
        more: f64,
        live: &[Curve],
        is_of_bus: bool,
    ) -> Vec<Echo> {
        let mut all = Vec::new();
        for (slot, bus) in (0..).zip(node.sends.buses).filter(|own| own.1 != 0) {
            let of = Drives::Send(slot);
            let stated = self.stated(&[node]).into_iter().map(|own| own.1);
            let stated: f64 = stated.filter(|own| own.0 == of).map(|own| own.1).sum();
            let (own, fixed) = self.split(curves.iter().copied().filter(|own| own.drives == of));
            let fixed = sum(fixed, of, &self.told.values);
            let send = node.props.get(Prop::Send(slot)).unwrap_or(0.0) + stated + fixed;
            let Some(effects) = self.effects(bus) else { continue };
            let buses = self.buses(bus);
            let on: Vec<_> = buses.iter().flat_map(|own| &own.curves).collect();
            let (loud, more_live) = self.loudness(&buses, &on, &VOLUMES_OF_BUS);
            let own = own.into_iter().cloned();
            let live = live.iter().cloned().chain(own).chain(more_live).collect();
            let more = more + loud;
            all.push(Echo { bus, effects, is_of_bus, slot, send, more, live });
        }
        all
    }

    /// What the bus for echoes with that number does to all that it gets. None: it cannot be played, and that was told.
    fn effects(&mut self, bus: u32) -> Option<Vec<Equaliser>> {
        let Some(own) = object(self.banks, bus) else {
            self.notes(format!("the echoes of {bus} are not in the loaded banks"));
            return None;
        };
        let of = |id: &u32| match object(self.banks, *id).map(|own| &own.what) {
            Some(What::Effect(own)) => *own,
            _ => None,
        };
        let all: Option<Vec<_>> = own.effects.iter().map(of).collect();
        if all.is_none() {
            self.notes(format!("the echoes of {bus} are not played: how is NOT FOUND"));
        }
        all
    }

    /// The nearest node with a rank of its own says it, or the topmost (Anno1800.exe 0x1449ff220). None: not known.
    fn ranked(&self, above: &[&Object], by_distance: &[Curve]) -> Option<Rank> {
        let highest = self.rule.highest_rank?;
        let own = above.iter().find(|own| own.crowd.has_rank).or(above.last())?;
        let of = |prop, at: usize| own.props.get(prop).or(self.rule.unsaid.ranks[at]);
        // The distance at which the curve for how loud it is ends.
        let loud = by_distance.iter().find(|own| own.drives == Drives::Volume);
        let reach = loud.and_then(|own| own.points.last()).map(|own| own.0);
        let afar = if own.crowd.by_distance { of(Prop::RankAfar, 1)? } else { 0.0 };
        Some(Rank { own: of(Prop::Rank, 0)?, afar, reach, highest })
    }

    /// Where it plays. The nearest node that says so says all of it (Anno1800.exe 0x1449ff010), the topmost where none does.
    fn set(&self, above: &[&'a Object], by_distance: &[Curve]) -> Set {
        let own = above.iter().find(|own| own.placing.is_some()).or(above.last());
        let of = |prop| own.and_then(|own| own.props.get(prop));
        let curve = |drives| by_distance.iter().find(|own| own.drives == drives).cloned();
        Set {
            placing: own.and_then(|own| own.placing.clone()).unwrap_or_default(),
            across: of(Prop::Across).unwrap_or(0.0),
            along: of(Prop::Along).unwrap_or(0.0),
            centre: of(Prop::Centre).unwrap_or(0.0),
            share: of(Prop::Share).or(self.rule.unsaid.share),
            width: curve(Drives::Width),
            focus: curve(Drives::Focus),
            cone: None,
        }
    }

    /// What *nodes*, the states in them and those *curves* say of one filter. Where the highest counts, every node,
    /// every curve and every group of states is a value of its own (Anno117.exe 0x14503693b, 0x145035460, 0x145036ac0).
    fn take(&mut self, of: Filter, nodes: &[&'a Object], curves: &[&Curve]) -> Take {
        let mut groups = HashMap::new();
        for (group, (what, more)) in self.stated(nodes) {
            if what == Drives::Filter(of) {
                *groups.entry(group).or_insert(0.0) += more;
            }
        }
        let curves = curves.iter().copied().filter(|own| own.drives == Drives::Filter(of));
        let (live, fixed) = self.split(curves);
        let value = |own: &Curve| self.told.values.get(&own.parameter).copied().unwrap_or(0.0);
        let fixed = fixed.into_iter().map(|own| own.at(value(own)));
        let nodes = nodes.iter().filter_map(|own| own.props.get(Prop::Filter(of)));
        let fixed = joined(self.is_highest, nodes.chain(fixed).chain(groups.into_values()));
        Take { fixed, live: live.into_iter().cloned().collect(), ..Take::default() }
    }

    /// Note which parameter makes a sound silent, with its value and what its curve adds there.
    #[cfg(test)]
    fn tells_silence(&mut self, own: &'a Object, source: Source) {
        if self.voice(own, source).most() > self.quietest {
            return;
        }
        let above = self.above(own);
        let names = above
            .iter()
            .map(|own| own.parameters())
            .fold(Vec::new(), |all, own| [all, own].concat());
        for name in names {
            let value = self.told.values.get(&name).copied();
            let is_to_blame = |value: f64| {
                let mut told = self.told.clone();
                told.values.insert(name, value);
                let (follows, notes) = (self.follows.clone(), Vec::new());
                let mut tree = Tree { told, follows, notes, jumps: vec![], ..*self };
                tree.voice(own, source).most() > self.quietest
            };
            let tried = [0.0, 0.5, 1.0, 5.0, 12.0, 25.0, 50.0, 75.0, 100.0];
            let heard = tried.into_iter().find(|&own| is_to_blame(own));
            self.notes(format!("BLAME parameter {name} = {value:?}, heard with {heard:?}"));
        }
    }

    /// The mixing bus with that number and those above it.
    fn buses(&self, id: u32) -> Vec<&'a Object> {
        let own = object(self.banks, id).map_or(vec![], |own| self.above(own));
        own.into_iter().take_while(|own| own.what == What::Bus).collect()
    }

    /// What a distance does to it: the nearest node that has a place of its own says so.
    fn by_distance(&mut self, above: &[&'a Object]) -> (Vec<Curve>, Option<Cone>) {
        let node = above.iter().find(|own| own.reach != Reach::Inherited);
        let Some((node, Reach::By(id))) = node.map(|own| (own, own.reach)) else {
            return Default::default();
        };
        if let Some(What::Attenuation(own, cone)) = object(self.banks, id).map(|own| &own.what) {
            // Of the same node (Anno117.exe 0x14503633b), and only with such curves (0x144fd6b15, 0x144fd6b27).
            let stretch = node.props.get(Prop::Stretch).or(self.rule.unsaid.stretch);
            let mut curves = own.clone();
            for point in curves.iter_mut().flat_map(|own| &mut own.points) {
                point.0 *= stretch.unwrap_or(1.0);
            }
            return (curves, *cone);
        }
        self.notes(format!("the curves by distance {id} are not in the loaded banks"));
        Default::default()
    }
}

/// The limits of those *above* a sound, or of its buses, up to one that stands alone (Anno1800.exe 0x144a14cc0, a bus
/// 0x144a29920).
fn groups(above: &[&Object]) -> Vec<Group> {
    let last = above.iter().position(|own| own.crowd.alone).map_or(above.len(), |own| own + 1);
    above[..last].iter().filter_map(|own| Group::of(own.id, &own.crowd)).collect()
}

/// What a node says of how loud its sounds are.
const LOUD: [Prop; 2] = [Prop::Volume, Prop::MakeupGain];

/// What makes all that plays into a bus louder.
const VOLUMES_OF_BUS: [Prop; 4] =
    [Prop::Volume, Prop::BusVolume, Prop::MakeupGain, Prop::OutputBusVolume];

/// The curves of one of the nodes *above*, and those that a layer above it has for it.
fn acting<'a>(above: &[&'a Object], number: usize) -> Vec<&'a Curve> {
    let own = above[number];
    let mut all: Vec<&Curve> = own.curves.iter().collect();
    if let Some(What::Blend { curves, .. }) = above.get(number + 1).map(|own| &own.what) {
        all.extend(curves.iter().filter(|one| one.0 == own.id).flat_map(|one| &one.1));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bank::{ByState, Node, Props, Settings};
    use crate::curves::{Pass, Usual};

    const EVENT: u32 = 1;
    const UNSAID: Unsaid = Unsaid {
        chance: 100.0,
        loops: 1,
        silent: -99.0,
        share: None,
        stretch: None,
        ranks: [None; 2],
    };
    const SWITCH: u32 = 3;
    const GROUP: u32 = 50;

    fn made(id: u32, what: What) -> Object {
        Object { id, ..Node::default().with(what) }
    }

    fn sound(id: u32) -> Object {
        made(id, What::Sound(Source { media: id, ..Source::default() }))
    }

    fn event(target: u32) -> [Object; 2] {
        [
            made(EVENT, What::Event(vec![2])),
            made(2, What::Action { kind: PLAYS, target, jump: None }),
        ]
    }

    #[test]
    fn what_only_shakes_the_gamepad_is_no_sound() {
        let of = |is_motion| {
            let own = What::Sound(Source { media: SWITCH, is_motion, ..Source::default() });
            let all = event(SWITCH).into_iter().chain([made(SWITCH, own)]).collect();
            plays(&Bank::made(all, Settings::default()), &told(None, None), false)
        };
        assert_eq!((of(false), of(true)), ((vec![SWITCH], 0), (vec![], 1)));
    }

    /// 10 plays the sound 100 and is the usual one, 20 plays 200.
    fn switched(by: By, settings: Settings) -> Bank {
        let switches = vec![(10, vec![100]), (20, vec![200])];
        let own =
            made(SWITCH, What::Switch { by: Some(by), usual: Some(10), switches, fades: None });
        let all = event(SWITCH).into_iter().chain([own, sound(100), sound(200)]).collect();
        Bank::made(all, settings)
    }

    fn told(state: Option<u32>, value: Option<f64>) -> Situation {
        Situation {
            values: value.map(|own| (7, own)).into_iter().collect(),
            states: state.map(|own| (GROUP, own)).into_iter().collect(),
        }
    }

    fn plays(bank: &Bank, told: &Situation, falls_back: bool) -> (Vec<u32>, usize) {
        let own = playback(
            &[bank],
            EVENT,
            told,
            Rule { live: &[], falls_back, jumps: true, unsaid: UNSAID, highest_rank: None },
        );
        (own.voices().iter().map(|own| own.id).collect(), own.notes.len())
    }

    /// In a layer, in a row within it, and later: the other recordings go, and a row keeps no empty choice.
    #[test]
    fn one_recording_of_many() {
        let bank =
            Bank::made(event(100).into_iter().chain([sound(100)]).collect(), Settings::default());
        let own = playback(
            &[&bank],
            EVENT,
            &told(None, None),
            Rule { live: &[], falls_back: false, jumps: true, unsaid: UNSAID, highest_rank: None },
        );
        let voice = |media| {
            let own = own.voices()[0].clone();
            Item::Voice(Arc::new(Voice { source: Source { media, ..own.source }, ..own }))
        };
        let turns = Turns {
            loops: 1,
            loops_range: [0; 2],
            transition: 0.0,
            transition_range: [0.0; 2],
            avoid_repeat: 0,
            transition_mode: 0,
            random_mode: 0,
            mode: 0,
            flags: 0,
            playlist: vec![],
        };
        let row = |choices| {
            Item::Row(Arc::new(Row {
                id: 9,
                wait: Wait::default(),
                turns: turns.clone(),
                live: vec![],
                choices,
            }))
        };
        let both = row(vec![(1, Some(voice(100))), (2, Some(voice(200))), (3, None)]);
        let late = Item::Late([5, 6], Box::new(voice(300)));
        let all = Item::Layer(Wait::default(), vec![voice(100), both, late.clone()]);
        let of = |own| Some(Item::Layer(Wait::default(), vec![own]));
        assert_eq!(all.only(200), of(row(vec![(2, Some(voice(200)))])));
        assert_eq!(all.only(300), of(late));
        assert_eq!(all.only(400), None);
    }

    #[test]
    fn a_state_chooses() {
        let bank = switched(By::State(GROUP), Settings::default());
        assert_eq!(plays(&bank, &told(Some(20), None), false), (vec![200], 0));
        // Nobody told it: the usual one, and that is noted.
        assert_eq!(plays(&bank, &told(None, None), false), (vec![100], 1));
        // The container has nothing for it: only Anno 1800 takes the usual one.
        assert_eq!(plays(&bank, &told(Some(30), None), true), (vec![100], 0));
        assert_eq!(plays(&bank, &told(Some(30), None), false), (vec![], 1));
    }

    #[test]
    fn a_switch_follows_its_value() {
        let steps = Steps { parameter: 7, steps: vec![(0.0, 10), (0.9, 20)] };
        let settings = Settings {
            values: HashMap::from([(7, Usual { value: 1.0, ..Usual::default() })]),
            follows: HashMap::from([(GROUP, steps)]),
            ..Settings::default()
        };
        let bank = switched(By::Object(GROUP), settings);
        assert_eq!(plays(&bank, &told(None, Some(0.89)), false).0, [100]);
        assert_eq!(plays(&bank, &told(None, Some(0.9)), false).0, [200]);
        assert_eq!(plays(&bank, &told(None, None), false).0, [200]); // the value of the bank
        // It follows nothing: the usual one.
        let bank = switched(By::Object(GROUP), Settings::default());
        assert_eq!(plays(&bank, &told(None, Some(1.0)), false).0, [100]);
    }

    #[test]
    fn a_state_adds_and_what_stays_too_quiet_is_left_out() {
        let of = |state, own| (state, Change::Of(vec![(Drives::Volume, own)]));
        let changes = vec![of(10, -6.0), of(20, -108.0), (30, Change::By(5)), (40, Change::By(6))];
        let own = Object { states: vec![ByState { group: GROUP, changes }], ..sound(100) };
        let more = made(5, What::State(vec![(Drives::Volume, 3.0), (Drives::Pitch, 100.0)]));
        let all = event(100).into_iter().chain([own, more]).collect();
        let bank = Bank::made(all, Settings { quietest: Some(-50.0), ..Settings::default() });
        let of = |state| {
            playback(
                &[&bank],
                EVENT,
                &told(state, None),
                Rule {
                    live: &[],
                    falls_back: false,
                    jumps: true,
                    unsaid: UNSAID,
                    highest_rank: None,
                },
            )
        };
        let loud = |state| of(state).voices().first().map(|own| (own.volume, own.pitch));
        assert_eq!(loud(None), Some((0.0, 0.0)));
        assert_eq!(loud(Some(10)), Some((-6.0, 0.0)));
        assert_eq!(loud(Some(20)), None);
        assert_eq!(loud(Some(30)), Some((3.0, 100.0)));
        assert_eq!((loud(Some(40)), of(Some(40)).notes.len()), (Some((0.0, 0.0)), 1));
    }

    /// The sound 100 lies in 7, which has the bus 8, and that in 9, whose way to the bus 11 does not
    /// count; 8 lies in the bus 10.
    #[test]
    fn a_sound_goes_through_the_filters_of_all_above_it() {
        const OWN: Prop = Prop::Filter(Filter::Own(Pass::Low));
        const HIGH: Prop = Prop::Filter(Filter::Own(Pass::High));
        const WAY: Prop = Prop::Filter(Filter::Bus(Pass::Low));
        const AWAY: u32 = 0;
        const VALUE: u32 = 7;
        let curve = |parameter, drives, own| Curve {
            parameter,
            drives,
            scaling: 0,
            silent: -99.0,
            points: vec![(0.0, 0.0, 4), (100.0, own, 4)],
        };
        let node = |id, parent, bus, props: &[(Prop, f64)], what| {
            let props = Props::made(props, &[(HIGH, [0.0, 4.0])]);
            Object { id, ..Node { props, parent, bus, ..Node::default() }.with(what) }
        };
        let own = What::Sound(Source { media: 100, ..Source::default() });
        let more = What::State(vec![(Drives::Filter(Filter::Own(Pass::Low)), 3.0)]);
        let far = [(Pass::Low, 80.0), (Pass::High, 20.0)];
        let far = far.map(|(pass, own)| curve(AWAY, Drives::Filter(Filter::Far(pass)), own));
        let cone = Cone { angles: [90.0, 180.0], outside: -6.0, takes: [50.0, 0.0] };
        let all = [
            Object {
                curves: vec![curve(AWAY, Drives::Filter(Filter::Own(Pass::Low)), 40.0)],
                states: vec![ByState { group: GROUP, changes: vec![(10, Change::By(5))] }],
                ..node(100, 7, 0, &[(OWN, 10.0), (WAY, 99.0)], own)
            },
            Object {
                reach: Reach::By(12),
                curves: vec![curve(VALUE, Drives::Filter(Filter::Bus(Pass::Low)), 50.0)],
                ..node(7, 9, 8, &[(OWN, 20.0), (WAY, 5.0)], What::Mixer)
            },
            node(8, 10, 0, &[(OWN, 1.0), (HIGH, 2.0)], What::Bus),
            node(9, 0, 11, &[(OWN, 0.5), (WAY, 60.0)], What::Mixer),
            Object {
                curves: vec![curve(AWAY, Drives::Filter(Filter::Bus(Pass::High)), 30.0)],
                ..node(10, 0, 0, &[(HIGH, 7.0)], What::Bus)
            },
            node(11, 0, 0, &[(OWN, 88.0)], What::Bus),
            made(5, more),
            made(12, What::Attenuation(far.into(), Some(cone))),
        ];
        let takes = |is_highest| {
            let all = event(100).into_iter().chain(all.clone()).collect();
            let bank = Bank::made(all, Settings { is_highest, ..Settings::default() });
            let rule = Rule {
                live: &[AWAY],
                falls_back: false,
                jumps: true,
                unsaid: UNSAID,
                highest_rank: None,
            };
            let own = playback(&[&bank], EVENT, &told(Some(10), Some(20.0)), rule);
            assert!(own.notes.is_empty(), "{:?}", own.notes);
            own.voices()[0].takes.clone()
        };
        let away = |own| Values::from([(AWAY, own)]);
        let own = takes(false);
        // The sum of all nodes, the buses and the state; on its way to the bus the larger of what
        // the nearest says and what the distance does; one more pair for the bus 10.
        assert_eq!(own.at([0.0; 2], 0.0, &away(0.0)), [34.5, 9.0, 15.0, 0.0, 0.0, 0.0]);
        assert_eq!(own.at([0.0, 3.0], 0.0, &away(50.0)), [54.5, 12.0, 40.0, 10.0, 0.0, 15.0]);
        // Beside the way that it goes, half of what its cone takes there.
        assert_eq!(own.at([0.0; 2], 0.5, &away(0.0)), [34.5, 9.0, 25.0, 0.0, 0.0, 0.0]);
        assert_eq!(own.ranges, [vec![], vec![[0.0, 4.0]; 3]]);
        let own = takes(true);
        assert_eq!(own.at([0.0; 2], 0.0, &away(0.0)), [20.0, 7.0, 10.0, 0.0, 0.0, 0.0]);
        assert_eq!(own.at([0.0, 3.0], 0.0, &away(75.0)), [30.0, 10.0, 60.0, 15.0, 0.0, 22.5]);
    }

    #[test]
    fn a_stretched_curve_ends_further_away() {
        const AWAY: u32 = 0;
        let ends = |own: &[(Prop, f64)], stretch| {
            let points = vec![(0.0, 0.0, 4), (100.0, -40.0, 4)];
            let far = Curve {
                parameter: AWAY,
                drives: Drives::Volume,
                scaling: 0,
                points,
                silent: -99.0,
            };
            let props = Props::made(own, &[]);
            let near = Object { parent: 7, ..sound(100) };
            let above = Object {
                id: 7,
                ..Node { props, reach: Reach::By(12), ..Node::default() }.with(What::Mixer)
            };
            let all = event(100).into_iter().chain([
                near,
                above,
                made(12, What::Attenuation(vec![far], None)),
            ]);
            let bank = Bank::made(all.collect(), Settings::default());
            let rule = Rule {
                live: &[AWAY],
                falls_back: false,
                jumps: true,
                unsaid: Unsaid { stretch, ..UNSAID },
                highest_rank: None,
            };
            let own = playback(&[&bank], EVENT, &told(None, None), rule);
            own.voices()[0]
                .live
                .iter()
                .flat_map(|own| &own.points)
                .map(|own| own.0)
                .fold(0.0, f64::max)
        };
        assert_eq!(ends(&[], Some(1.0)), 100.0);
        assert_eq!(ends(&[(Prop::Stretch, 2.5)], Some(1.0)), 250.0);
        assert_eq!(ends(&[], None), 100.0);
    }
}
