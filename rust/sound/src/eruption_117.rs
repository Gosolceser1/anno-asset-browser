//! What Anno 117 plays while its volcano erupts.
//!
//! PROVEN (Anno117.exe, read 2026-12-27). An asset `VolcanoPhase` names a state of the sounds (`PhaseAudioState`, read at
//! 0x142bd0d36 to +0x224) and the shakes of the camera that begin with it (`StartCameraShakes`). The update of the
//! volcano (0x142d2fd70) tells that state to all sounds, in the group that `VolcanoEruptionBalancing` names
//! (`PhaseAudioStateGroup`, 0x142bc91a7 to +0x68; told at 0x142d35b1b). While a shake lasts, the camera plays the
//! `ShakeAudio` of its config (0x142a86d2f to +0x3c; begun after 0x143537512, ended at 0x143159062). The banks have
//! another recording of that rumble for the state of the eruption. It is heard everywhere: it has no place.
//!
//! The show of the viewer has the phase in which rocks fall (`TriggerRockFall`).
//!
//! NOT TOLD: how far the phase is, how far away the volcano, and how much ash there is.
use anno_files::cfg::Node;

use crate::around::States;
use crate::index::{down, gather};

/// What one asset says of it.
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    /// A phase in which rocks fall: its state, and its shakes.
    Phase { state: i64, shakes: Vec<i64> },
    /// The group of the states, for each region that has a volcano.
    Groups(Vec<i64>),
    /// A shake of the camera with a sound of its own.
    Shake(i64),
}

const SHAKE: &str = "camerashakeconfig";
const AUDIO: &str = "shakeaudio";

fn number(node: &Node, path: &[&str]) -> Option<i64> {
    down(node, path)?.text.trim().parse().ok()
}

fn numbers(node: &Node, name: &str) -> Vec<i64> {
    let mut found = Vec::new();
    gather(node, name, &mut found);
    found.iter().filter_map(|own| own.text.trim().parse().ok()).collect()
}

impl Said {
    pub fn of(values: &Node) -> Option<Self> {
        if let Some(own) = values.child("volcanophase") {
            let state = number(own, &["phaseaudiostate"])?;
            let shakes = own.child("startcamerashakes").map_or(vec![], |own| numbers(own, SHAKE));
            return (number(own, &["triggerrockfall"]) == Some(1))
                .then_some(Self::Phase { state, shakes });
        }
        if let Some(own) = values.child("volcanoeruptionbalancing") {
            return Some(Self::Groups(numbers(own, "phaseaudiostategroup")));
        }
        number(values, &[SHAKE, AUDIO]).map(Self::Shake)
    }
}

/// The sound of the eruption, and the state that all sounds are told. *said*: each asset with its number. *in_banks*:
/// under which number the banks know an asset.
pub fn of(
    said: &[(i64, Said)],
    templates: &Node,
    in_banks: impl Fn(i64) -> Option<u32>,
) -> Result<(i64, States), String> {
    let phase = said.iter().find_map(|own| match &own.1 {
        Said::Phase { state, shakes } => Some((*state, shakes)),
        _ => None,
    });
    let (state, shakes) = phase.ok_or("no phase of a volcano throws rocks")?;
    let group = said.iter().find_map(|own| match &own.1 {
        Said::Groups(all) => all.first().copied(),
        _ => None,
    });
    let group = group.ok_or("the group of its states is not named")?;
    let first = shakes.first().ok_or("no shake begins with it")?;
    let own = said.iter().find_map(|own| match own.1 {
        Said::Shake(sound) if own.0 == *first => Some(sound),
        _ => None,
    });
    // What the asset does not say itself its template does.
    let usual = || {
        let mut found = Vec::new();
        gather(templates, SHAKE, &mut found);
        found.into_iter().find_map(|own| number(own, &[AUDIO]))
    };
    let sound = own.or_else(usual).ok_or("its shakes have no sound")?;
    let told = |own: i64| in_banks(own).ok_or_else(|| format!("{own} has no number in the banks"));
    Ok((sound, States::from([(told(group)?, told(state)?)])))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(text: &str) -> Option<Said> {
        Said::of(Node::read(&format!("<Values>{text}</Values>")).child("values").unwrap())
    }

    #[test]
    fn the_phase_with_the_rocks_tells_its_state_and_its_rumble() {
        let phase = |rocks: &str| {
            let shakes = "<Item><CameraShakeConfig>5</CameraShakeConfig><Delay>1</Delay></Item>";
            said(&format!(
                "<VolcanoPhase><PhaseAudioState>3</PhaseAudioState>{rocks}<StartCameraShakes>{shakes}\
                 </StartCameraShakes></VolcanoPhase>"
            ))
        };
        assert_eq!(phase(""), None);
        let phase = phase("<TriggerRockFall>1</TriggerRockFall>").unwrap();
        let groups = said(
            "<VolcanoEruptionBalancing><ConfigPerRegion><Item><PhaseAudioStateGroup>4</PhaseAudioStateGroup></Item>\
             </ConfigPerRegion></VolcanoEruptionBalancing>",
        );
        assert_eq!(said("<CameraShakeConfig><Duration>1</Duration></CameraShakeConfig>"), None);
        let mut all = vec![(1, phase), (2, groups.unwrap())];
        let templates = Node::read(
            "<Templates><Template><Properties><CameraShakeConfig><ShakeAudio>7</ShakeAudio></CameraShakeConfig>\
             </Properties></Template></Templates>",
        );
        let in_banks = |own: i64| (own < 5).then_some(own as u32 + 100);
        let of = |all: &[(i64, Said)]| of(all, &templates, in_banks);
        assert_eq!(of(&all), Ok((7, States::from([(104, 103)]))));
        // A shake that says its own sound.
        all.push((
            5,
            said("<CameraShakeConfig><ShakeAudio>9</ShakeAudio></CameraShakeConfig>").unwrap(),
        ));
        assert_eq!(of(&all).unwrap().0, 9);
        assert!(of(&all[1..]).is_err());
    }
}
