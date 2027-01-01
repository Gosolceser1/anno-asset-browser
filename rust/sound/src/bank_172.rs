//! The objects in the banks of Anno 117. The head of each node is read forwards. The fields of a container are found
//! from its list of children, which has to name exactly the objects that call it their parent; those can lie in other
//! banks, so that `link` runs once all are loaded.
use std::collections::HashMap;

use crate::bank::{
    Bank, By, ByState, Change, Jump, Node, Numbered, Object, Prop, Props, Reach, Source, Turns,
    What, added, attenuation, blend, curves, kinds, place, silence, skip_bus, skip_changed, turns,
};
use crate::bytes::Reader;
use crate::curves::{Curve, Drives, Filter, Pass};

const fn named(number: u8, prop: Prop, whole: bool) -> Numbered {
    Numbered { number, prop, whole }
}

/// "Motion Source" in the XML files beside the banks (LibId 26804226).
const MOTION: u32 = 0x0199_0002;

/// AkPropID_168 of wwiser.
pub(crate) const PROPS: [Numbered; 16] = [
    named(0x00, Prop::Volume, false),
    named(0x01, Prop::Pitch, false),
    named(0x02, Prop::Filter(Filter::Own(Pass::Low)), false),
    named(0x03, Prop::Filter(Filter::Own(Pass::High)), false),
    named(0x04, Prop::BusVolume, false),
    named(0x05, Prop::MakeupGain, false),
    named(0x0d, Prop::OutputBusVolume, false),
    named(0x0e, Prop::Filter(Filter::Bus(Pass::High)), false),
    named(0x0f, Prop::Filter(Filter::Bus(Pass::Low)), false),
    named(0x10, Prop::Shelf, false),
    named(0x24, Prop::InitialDelay, false),
    named(0x38, Prop::Stretch, false),
    named(0x3a, Prop::Delay, true),
    named(0x3c, Prop::Probability, false),
    named(0x4a, Prop::Loop, true),
    named(0x4b, Prop::Attenuation, true),
];

/// What the curves by distance are for: the loudness of the sound itself, two sends, two filters and the shelf. 0x144fd5b40
/// takes the filters at 0x144fd5c37 and 0x144fd5c62.
const BY_DISTANCE: [Drives; 24] = {
    let mut own = [Drives::Other; 24];
    own[0] = Drives::Volume;
    own[3] = Drives::Filter(Filter::Far(Pass::Low));
    own[4] = Drives::Filter(Filter::Far(Pass::High));
    own[5] = Drives::Shelf;
    own
};

/// What a curve or a state changes with that number: the volumes and the pitch keep the numbers of the properties.
/// 0x37: 0x14500bcd0 (Anno117.exe) adds its curve to the time between two sounds, in seconds * 1000.
fn drives(number: u32) -> Drives {
    match number {
        0 | 4 | 5 | 0x0d => Drives::Volume,
        1 => Drives::Pitch,
        2 => Drives::Filter(Filter::Own(Pass::Low)),
        3 => Drives::Filter(Filter::Own(Pass::High)),
        0x0e => Drives::Filter(Filter::Bus(Pass::High)),
        0x0f => Drives::Filter(Filter::Bus(Pass::Low)),
        0x10 => Drives::Shelf,
        0x37 => Drives::Transition,
        _ => Drives::Other,
    }
}

fn own_curves(from: &mut Reader) -> Result<Vec<Curve>, String> {
    curves(from, drives)
}

/// PROVEN by length: with these fields all 111,722 sounds and containers in the six banks end on their last byte.
fn node(from: &mut Reader) -> Result<Node, String> {
    from.skip(1)?;
    let effects = from.u8()?;
    if effects > 0 {
        from.skip(1 + 6 * usize::from(effects))?;
    }
    from.skip(1)?;
    if from.u8()? != 0 {
        return Err("it has metadata, whose size is not known".into());
    }
    let (bus, parent) = (from.u32()?, from.u32()?);
    from.skip(1)?;
    let props = Props::read(from, &PROPS)?;
    let (placing, _) = place(from)?;
    from.skip(6)?; // how many may play: which of them goes is not known in this game
    let reach = Reach::of(placing.as_ref(), &props);
    let states = states(from)?;
    Ok(Node {
        props,
        parent,
        bus,
        reach,
        placing,
        states,
        curves: own_curves(from)?,
        ..Node::default()
    })
}

/// What states of the game change, and how much.
fn states(from: &mut Reader) -> Result<Vec<ByState>, String> {
    skip_changed(from)?;
    let one = |from: &mut Reader| {
        let group = from.u32()?;
        from.skip(5)?;
        let states = 0..from.var()?;
        let change = |_| Ok((from.u32()?, Change::Of(added(from, drives)?)));
        Ok(ByState { group, changes: states.map(change).collect::<Result<_, String>>()? })
    };
    (0..from.var()?).map(|_| one(from)).collect()
}

/// None: a type that says nothing about what is played.
pub(crate) fn object(kind: u8, from: &mut Reader) -> Result<Option<Object>, String> {
    Ok(Some(match kind {
        kinds::SOUND => sound(from)?,
        kinds::ACTION => {
            let (kind, target) = (from.u16()?, from.u32()?);
            from.skip(1)?;
            let props = Props::read(from, &PROPS)?;
            let jump = Jump::read(kind, from)?;
            Node { props, ..Node::default() }.with(What::Action { kind, target, jump })
        }
        kinds::EVENT => {
            from.skip(7)?;
            let actions = (0..from.var()?).map(|_| from.u32()).collect::<Result<_, _>>()?;
            Node::default().with(What::Event(actions))
        }
        kinds::RANDOM => node(from)?.with(What::Random(unlinked())),
        kinds::SWITCH => node(from)?.with(What::Switch {
            by: None,
            usual: None,
            switches: Vec::new(),
            fades: None,
        }),
        kinds::MIXER => node(from)?.with(What::Mixer),
        kinds::BLEND => {
            let node = node(from)?;
            node.with(blend(from, own_curves)?)
        }
        kinds::BUS => whole(bus(from)?, from)?,
        kinds::ATTENUATION => {
            from.skip(1)?;
            let own = attenuation(from, &BY_DISTANCE)?;
            let own = Node { curves: own_curves(from)?, ..Node::default() }.with(own);
            whole(own, from)?
        }
        _ => return Ok(None),
    }))
}

/// *own*, if it was read up to its last byte.
fn whole(own: Object, from: &Reader) -> Result<Object, String> {
    if from.is_at_end() { Ok(own) } else { Err(format!("read only {} bytes of it", from.at)) }
}

/// A mixing bus. Only the topmost names a device.
fn bus(from: &mut Reader) -> Result<Object, String> {
    let parent = from.u32()?;
    if parent == 0 {
        from.skip(4)?;
    }
    let props = Props::one_value(from, &PROPS)?;
    skip_bus(from, 6, 1)?;
    let curves = own_curves(from)?;
    let states = states(from)?;
    Ok(Node { props, parent, curves, states, ..Node::default() }.with(What::Bus))
}

fn sound(from: &mut Reader) -> Result<Object, String> {
    let (plugin, stream, media) = (from.u32()?, from.u8()?, from.u32()?);
    from.skip(8)?;
    let is_speech = from.u8()? & 1 != 0;
    let silence = silence(from, plugin)?;
    let source = Source { plugin, stream, media, silence, is_speech, is_motion: plugin == MOTION };
    Ok(node(from)?.with(What::Sound(source)))
}

/// A container whose list was not found: it plays nothing.
fn unlinked() -> Turns {
    Turns {
        loops: 1,
        loops_range: [0; 2],
        transition: 0.0,
        transition_range: [0.0; 2],
        avoid_repeat: 0,
        transition_mode: 0,
        random_mode: 0,
        mode: 0,
        flags: 0,
        playlist: Vec::new(),
    }
}

/// Give the containers of *banks* what they play; the numbers of those whose list was not found.
pub fn link(banks: &mut [Bank]) -> Vec<u32> {
    let mut order = Vec::new();
    let mut owners: HashMap<u32, usize> = HashMap::new();
    for (number, bank) in banks.iter().enumerate() {
        for own in &bank.objects {
            if owners.insert(own.id, number).is_none() {
                order.push(own.id);
            }
        }
    }
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for &id in &order {
        let own = banks[owners[&id]].get(id).filter(|own| owners.contains_key(&own.parent));
        if let Some(own) = own {
            children.entry(own.parent).or_default().push(id);
        }
    }
    children.values_mut().for_each(|own| own.sort_unstable());
    let by_order: HashMap<u32, usize> =
        order.iter().enumerate().map(|(at, id)| (*id, at)).collect();
    let mut lost = Vec::new();
    for id in order {
        let bank = &mut banks[owners[&id]];
        let Some(own) = bank.get(id) else { continue };
        let named = children.get(&id).map_or(&[][..], Vec::as_slice);
        let found = match &own.what {
            What::Random(_) => random(bank.body(own), named).map(What::Random),
            What::Switch { .. } => switch(bank.body(own), named),
            What::Blend { curves, .. } => {
                let mut children = named.to_vec();
                children.sort_by_key(|id| by_order[id]);
                Some(What::Blend { children, curves: curves.clone() })
            }
            _ => continue,
        };
        match (found, bank.get_mut(id)) {
            (Some(what), Some(own)) => own.what = what,
            _ => lost.push(id),
        }
    }
    lost
}

fn long(body: &[u8], at: usize) -> Option<u32> {
    body.get(at..at + 4)?.try_into().ok().map(u32::from_le_bytes)
}

/// Whether the list at *at* names exactly *named*, which is sorted.
fn lists(body: &[u8], at: usize, named: &[u32]) -> bool {
    if long(body, at) != Some(named.len() as u32) {
        return false;
    }
    let mut own: Vec<u32> = (1..=named.len()).filter_map(|own| long(body, at + 4 * own)).collect();
    own.sort_unstable();
    own == named
}

/// What stands before the list of children, and after it a playlist up to the end.
fn random(body: &[u8], named: &[u32]) -> Option<Turns> {
    const BEFORE: usize = 24;
    let last = body.len().checked_sub(2)?;
    for items in 0..=last / 8 {
        let playlist = last - 8 * items;
        let mut after = Reader::new(&body[playlist..]);
        if usize::from(after.u16().ok()?) != items {
            continue;
        }
        let Some(list) = playlist.checked_sub(4 + 4 * named.len()) else { continue };
        if list < BEFORE + 4 || !lists(body, list, named) {
            continue;
        }
        let mut own = turns(&mut Reader::new(&body[list - BEFORE..])).ok()?;
        let one = |_| Some((after.u32().ok()?, after.i32().ok()?));
        own.playlist = (0..items).map(one).collect::<Option<_>>()?;
        return Some(own);
    }
    None
}

/// What stands before the list of children: who turns it, the usual one, and whether it looks again while it plays; and
/// after it the switches.
fn switch(body: &[u8], named: &[u32]) -> Option<What> {
    let last = body.len().checked_sub(4 + 4 * named.len())?;
    (10..=last).filter(|&list| lists(body, list, named)).find_map(|list| {
        let by = Some(By::of(*body.get(list - 10)?, long(body, list - 9)?));
        let usual = long(body, list - 5);
        let mut after = Reader::new(&body[list + 4 + 4 * named.len()..]);
        let mut switches = Vec::new();
        for _ in 0..after.u32().ok()? {
            let (id, count) = (after.u32().ok()?, after.u32().ok()?);
            if count as usize > named.len() {
                return None;
            }
            let nodes = (0..count).map(|_| after.u32().ok()).collect::<Option<_>>()?;
            switches.push((id, nodes));
        }
        Some(What::Switch { by, usual, switches, fades: None })
    })
}
