//! What the graphics card is told of the parts in Anno 117, which poses them itself (render/src/poses.rs): 0x142527ac0.
//!
//! The processor still poses what something else asks for: joints on which another part, a lamp or an effect is, and cloth.
use std::collections::HashSet;
use std::ops::Range;

use anno_files::frames::{Frames, Packed};
use anno_files::skeleton::{Layer, Rule};
use anno_render::matrix::{Matrix, times};
use anno_render::poses::{Blend, Orders};

use super::{Figure, GONE, Member, UNMOVED, sized};

/// The frames and joints of all parts.
pub struct OnCard {
    pub frames: Frames,
    pub joints: Vec<Packed>,
    /// Where those of each part begin.
    first_joint: Vec<u32>,
    /// Those that the processor poses as well.
    kept: Vec<bool>,
}

impl OnCard {
    /// None: a part follows a rule that the card does not know.
    pub fn of(figure: &Figure) -> Option<Self> {
        let members = &figure.members;
        if members.iter().any(|own| own.skeleton.is_some() && !own.rule.is_live()) {
            return None;
        }
        let hosts = members.iter().filter_map(|own| Some(own.hangs.as_ref()?.host));
        // Who steps the cloth has to know where it is.
        let cloths = figure.cloths.iter().filter_map(|own| *figure.among.get(own.0)?);
        let hosts: HashSet<usize> = hosts.chain(cloths).collect();
        let hooks: Vec<usize> = figure
            .lamps
            .iter()
            .chain(&figure.effects)
            .filter_map(|own| figure.bone_of(own.as_ref()?))
            .collect();
        let is_hooked = |own: &Member| {
            hooks.iter().any(|bone| (own.first..own.first + own.bones).contains(bone))
        };
        let kept = |(at, own): (usize, &Member)| hosts.contains(&at) || is_hooked(own);
        let kept = members.iter().enumerate().map(kept).collect();
        let (mut frames, mut joints, mut first_joint) = (Frames::default(), Vec::new(), Vec::new());
        for own in members {
            first_joint.push(joints.len() as u32);
            joints.extend(own.skeleton.iter().flat_map(|own| own.packed()));
            let moves = own.by_sequence.iter().map(|own| &own.1).chain(&own.moves);
            moves.flat_map(|own| &own.clips).for_each(|own| frames.add(&own.clip));
        }
        Some(Self { frames, joints, first_joint, kept })
    }
}

/// What a share of the parts gives: the orders, and the matrices of the parts that are kept.
type Found = (Orders, Vec<(usize, Matrix)>);

impl Figure {
    /// The orders for all parts, for bones from *first* on, and the matrices of the kept ones by their bones. As
    /// `pose_each`, in the viewer's space.
    pub fn orders(
        &self,
        card: &OnCard,
        seconds: impl Fn(usize) -> f64 + Sync,
        first: usize,
    ) -> Found {
        let shares = self.shares();
        let seconds = &seconds;
        let mut found = std::thread::scope(|scope| {
            let (last, others) = shares.split_last()?;
            let one = |own: &Range<usize>| {
                let own = own.clone();
                scope.spawn(move || self.orders_of_some(card, own, seconds, first))
            };
            let others: Vec<_> = others.iter().map(one).collect();
            let last = self.orders_of_some(card, last.clone(), seconds, first);
            let mut all: Vec<Found> =
                others.into_iter().filter_map(|own| own.join().ok()).collect();
            all.push(last);
            Some(all)
        })
        .unwrap_or_default()
        .into_iter();
        let mut all = found.next().unwrap_or_default();
        for (orders, kept) in found {
            all.0.joins(orders);
            all.1.extend(kept);
        }
        all
    }

    fn orders_of_some(
        &self,
        card: &OnCard,
        members: Range<usize>,
        seconds: impl Fn(usize) -> f64,
        first: usize,
    ) -> Found {
        let begin = members.start;
        let numbers = members.clone();
        let members = &self.members[members];
        let begins = self.begins(members, &seconds, true);
        let nows: Vec<f64> = members.iter().map(|own| seconds(own.root)).collect();
        let plays: Vec<_> =
            members.iter().zip(&nows).map(|(own, &now)| self.played(own, now, true)).collect();
        let pose = |(number, (own, played)): (usize, (&Member, &super::Played))| {
            card.kept[number].then(|| own.pose(&played.plays)).flatten()
        };
        let poses: Vec<Option<Vec<Matrix>>> =
            numbers.clone().zip(members.iter().zip(&plays)).map(pose).collect();
        let mut stands = vec![None; members.len()];
        let whole = self.whole_size();
        let (mut orders, mut kept) = (Orders::default(), Vec::new());
        for (at, (own, played)) in members.iter().zip(&plays).enumerate() {
            let place = self.stand(begin, at, &poses, (&begins, &nows), &mut stands, 0);
            let size = if own.role.is_none() { whole } else { 1.0 };
            // place x (size x pose) = (place x size) x pose: all of it goes into the matrix of the object.
            let sized_place = sized(&times(&place, &sized(&UNMOVED, played.scale)), size);
            let world = if played.is_shut { GONE } else { sized_place };
            if let Some(pose) = &poses[at] {
                let all = pose.iter().enumerate();
                let there = |(bone, pose)| (own.first + bone, self.stands_at(&times(&world, pose)));
                kept.extend(all.map(there));
            }
            let is_seen = world[..12].iter().any(|&own| own != 0.0);
            let at_seconds = played.plays[0].1;
            let flight = own.flight.as_ref().filter(|_| is_seen).map(|own| own.pose(at_seconds));
            if let Some(flight) = flight {
                // Pieces that fly are ours, not the game's: each stands for itself.
                for (bone, pose) in flight.iter().take(own.bones).enumerate() {
                    let still = Blend {
                        first_result: (first + own.first + bone) as u32,
                        ..Blend::default()
                    };
                    self.order(&mut orders, still, &times(&world, pose));
                }
                continue;
            }
            let clips = if is_seen { own.layers(&played.plays) } else { Vec::new() };
            let blend = Blend {
                clips: clips.len() as u32,
                first_joint: card.first_joint[begin + at],
                joints: if own.skeleton.is_some() || own.bones > 1 { own.bones as u32 } else { 0 },
                first_result: (first + own.first) as u32,
                first_sample: orders.curves.len() as u32,
                ..Blend::default()
            };
            for Layer { clip, bound, seconds, share } in clips {
                let place = card.frames.of(clip);
                let frame = place.map_or(0.0, |own| own.at(seconds, clip));
                for joint in 0..own.bones {
                    let track = place.zip(bound.track(joint));
                    let key = track.map(|(own, track)| own.first + track as u32 * own.frames);
                    let is_unturned = own.rule == Rule::LIVE_117;
                    orders.curve(key.ok_or(is_unturned), frame, share as f32);
                }
            }
            self.order(&mut orders, blend, &world);
        }
        (orders, kept)
    }

    fn order(&self, orders: &mut Orders, blend: Blend, world: &Matrix) {
        orders.blends.push(Blend { object: orders.worlds.len() as u32, ..blend });
        orders.worlds.push(self.stands_at(world).map(|own| own as f32));
    }
}
