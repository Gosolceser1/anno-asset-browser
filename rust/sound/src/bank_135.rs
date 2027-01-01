//! The objects in the banks of Anno 1800. Each is read whole and has to end on its last byte, so that a wrong width
//! shows as an error and not as a wrong sound.
use crate::bank::{
    By, ByState, Change, Crowd, Fade, Jump, Node, Numbered, Object, Prop, Props, Reach, Source,
    What, added, attenuation, blend, curves, effect, kinds, place, silence, skip_changed, turns,
};
use crate::bytes::Reader;
use crate::curves::{Curve, Drives, Filter, Pass};

const fn named(number: u8, prop: Prop, whole: bool) -> Numbered {
    Numbered { number, prop, whole }
}

/// AkPropID_128 of wwiser.
pub(crate) const PROPS: [Numbered; 24] = [
    named(0x00, Prop::Volume, false),
    named(0x02, Prop::Pitch, false),
    named(0x03, Prop::Filter(Filter::Own(Pass::Low)), false),
    named(0x04, Prop::Filter(Filter::Own(Pass::High)), false),
    named(0x05, Prop::BusVolume, false),
    named(0x06, Prop::MakeupGain, false),
    named(0x07, Prop::Rank, false),
    named(0x08, Prop::RankAfar, false),
    // 0x1449fe480 looks for these three.
    named(0x0c, Prop::Across, false),
    named(0x0d, Prop::Along, false),
    named(0x0e, Prop::Centre, false),
    named(0x0f, Prop::Delay, true),
    named(0x11, Prop::Probability, false),
    // 0x1449f3ad0 takes these four for the buses for echoes.
    named(0x13, Prop::Send(0), false),
    named(0x14, Prop::Send(1), false),
    named(0x15, Prop::Send(2), false),
    named(0x16, Prop::Send(3), false),
    named(0x18, Prop::OutputBusVolume, false),
    named(0x19, Prop::Filter(Filter::Bus(Pass::High)), false),
    named(0x1a, Prop::Filter(Filter::Bus(Pass::Low)), false),
    named(0x3a, Prop::Loop, true),
    named(0x3b, Prop::InitialDelay, false),
    named(0x46, Prop::Attenuation, true),
    named(0x47, Prop::Share, false),
];

/// What the curves by distance are for: the loudness of the sound itself, two kinds of copies, two
/// filters, spread and focus. The first kind of copies is for buses that the game itself names; the second one is `echo`.
/// 0x144a2d620 takes the filters at 0x144a2d6aa and 0x144a2d6cb.
const BY_DISTANCE: [Drives; 7] = [
    Drives::Volume,
    Drives::Other,
    Drives::FarSend,
    Drives::Filter(Filter::Far(Pass::Low)),
    Drives::Filter(Filter::Far(Pass::High)),
    Drives::Width,
    Drives::Focus,
];

/// What a curve or a state changes with that number: 0x144f79ed0 gives the property. 5 is the volume of a bus, 7 the
/// gain that makes up for something.
fn drives(number: u32) -> Drives {
    match number {
        0 | 5 | 7 => Drives::Volume,
        2 => Drives::Pitch,
        3 => Drives::Filter(Filter::Own(Pass::Low)),
        4 => Drives::Filter(Filter::Own(Pass::High)),
        15 => Drives::Transition,
        39..=42 => Drives::Send((number - 39) as u8),
        0x2c => Drives::Filter(Filter::Bus(Pass::High)),
        0x2d => Drives::Filter(Filter::Bus(Pass::Low)),
        _ => Drives::Other,
    }
}

fn own_curves(from: &mut Reader) -> Result<Vec<Curve>, String> {
    curves(from, drives)
}

fn node(from: &mut Reader) -> Result<Node, String> {
    from.skip(1)?;
    let effects = from.u8()?;
    if effects > 0 {
        from.skip(1 + 7 * usize::from(effects))?;
    }
    from.skip(1)?;
    let (bus, parent) = (from.u32()?, from.u32()?);
    let rank = from.u8()?;
    let props = Props::read(from, &PROPS)?;
    let (placing, sends) = place(from)?;
    let crowd = Crowd::of_node(from, rank)?;
    let reach = Reach::of(placing.as_ref(), &props);
    let states = states(from)?;
    let curves = own_curves(from)?;
    let effects = Vec::new();
    Ok(Node { props, parent, bus, reach, placing, states, curves, crowd, sends, effects })
}

/// What states of the game change; how much, an object of its own says for each.
fn states(from: &mut Reader) -> Result<Vec<ByState>, String> {
    skip_changed(from)?;
    let one = |from: &mut Reader| {
        let group = from.u32()?;
        from.skip(1)?;
        let states = 0..from.var()?;
        let change = |_| Ok((from.u32()?, Change::By(from.u32()?)));
        Ok(ByState { group, changes: states.map(change).collect::<Result<_, String>>()? })
    };
    (0..from.var()?).map(|_| one(from)).collect()
}

/// None: a type that says nothing about what is played.
pub(crate) fn object(kind: u8, from: &mut Reader) -> Result<Option<Object>, String> {
    let own = match kind {
        kinds::STATE => Node::default().with(What::State(added(from, drives)?)),
        kinds::SOUND => sound(from)?,
        kinds::ACTION => {
            let (kind, target) = (from.u16()?, from.u32()?);
            from.skip(1)?;
            let props = Props::read(from, &PROPS)?;
            let jump = Jump::read(kind, from)?;
            from.skips_rest(); // what else that kind of action has
            Node { props, ..Node::default() }.with(What::Action { kind, target, jump })
        }
        kinds::EVENT => {
            let actions = (0..from.var()?).map(|_| from.u32()).collect::<Result<_, _>>()?;
            Node::default().with(What::Event(actions))
        }
        kinds::RANDOM => {
            let node = node(from)?;
            let mut turns = turns(from)?;
            from.list(Reader::u32)?;
            let items = 0..from.u16()?;
            let one = |_| Ok::<_, String>((from.u32()?, from.i32()?));
            turns.playlist = items.map(one).collect::<Result<_, _>>()?;
            node.with(What::Random(turns))
        }
        kinds::SWITCH => {
            let node = node(from)?;
            let by = Some(By::of(from.u8()?, from.u32()?));
            let usual = Some(from.u32()?);
            let looks_again = from.u8()? != 0;
            from.list(Reader::u32)?;
            let switches = from.list(|own| Ok((own.u32()?, own.list(Reader::u32)?)))?;
            let fades = from.list(|own| {
                let id = own.u32()?;
                let (flags, goes) = (own.u8()?, own.u8()?);
                let [out, comes] = [own.i32()?, own.i32()?].map(|own| f64::from(own) / 1000.0);
                // The first bit counts only for an event that starts again with the same switch on.
                let out = if goes & 7 == 1 { out } else { 0.0 };
                Ok((id, Fade { stays: flags & 2 != 0, out, comes }))
            })?;
            let fades = looks_again.then_some(fades);
            node.with(What::Switch { by, usual, switches, fades })
        }
        kinds::MIXER => {
            let node = node(from)?;
            from.list(Reader::u32)?;
            node.with(What::Mixer)
        }
        kinds::BLEND => {
            let node = node(from)?;
            node.with(blend(from, own_curves)?)
        }
        kinds::BUS | kinds::ECHOES => bus(from)?,
        own if kinds::EFFECTS.contains(&own) => {
            let own = effect(from)?;
            from.skips_rest(); // the values that change it, and what those do
            Node::default().with(own)
        }
        kinds::ATTENUATION => {
            let own = attenuation(from, &BY_DISTANCE)?;
            Node { curves: own_curves(from)?, ..Node::default() }.with(own)
        }
        _ => return Ok(None),
    };
    if from.is_at_end() { Ok(Some(own)) } else { Err(format!("read only {} bytes of it", from.at)) }
}

fn sound(from: &mut Reader) -> Result<Object, String> {
    let (plugin, stream, media) = (from.u32()?, from.u8()?, from.u32()?);
    from.skip(4)?;
    let is_speech = from.u8()? & 1 != 0;
    let silence = silence(from, plugin)?;
    let source = Source { plugin, stream, media, silence, is_speech, ..Source::default() };
    Ok(node(from)?.with(What::Sound(source)))
}

/// A mixing bus. Only the topmost names a device.
fn bus(from: &mut Reader) -> Result<Object, String> {
    let parent = from.u32()?;
    if parent == 0 {
        from.skip(4)?;
    }
    let props = Props::one_value(from, &PROPS)?;
    let (sends, crowd, count) = crate::bank::bus(from)?;
    let mut effects = Vec::new();
    if count > 0 {
        let left_out = from.u8()?;
        for _ in 0..count {
            let (place, id) = (from.u8()?, from.u32()?);
            from.skip(2)?;
            if left_out & 1 << (place & 7) == 0 {
                effects.push(id);
            }
        }
    }
    from.skip(6)?;
    let curves = own_curves(from)?;
    let states = states(from)?;
    let own = Node { props, parent, curves, states, crowd, sends, effects, ..Node::default() };
    Ok(own.with(What::Bus))
}
