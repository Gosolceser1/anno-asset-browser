//! How a sound of a show is played: once, for a while, or cut off by its hit. For the window and for
//! the check that only counts them.
use std::collections::HashMap;
use std::sync::Arc;

use anno_sound::ear::Stands;
use anno_sound::happens::{GoesOn, Told as Shot, What};
use anno_sound::library::{Event, Library};
use anno_sound::mixer::Mixer;
use anno_sound::slowed::Runs;

use crate::heard;

/// The places of what flies, by its number. In Anno 1800 an object that moves takes its sounds along: it tells the part of
/// it that makes them (0x140c10251), and that one renews their place (0x140db8571). In Anno 117 that part does the same when
/// it is told (0x14366160c), but whether a move tells it stands in protected code: there it is our choice.
#[derive(Default)]
pub struct Flying(HashMap<usize, Stands>);

impl Flying {
    /// Where the sound of this plays.
    fn place(&mut self, noise: &heard::Noise) -> Stands {
        let own = Stands::from(noise.place);
        match noise.what {
            What::Launch => _ = self.0.insert(noise.number, own.clone()),
            What::Impact => _ = self.0.remove(&noise.number),
            _ => {}
        }
        own
    }

    pub fn moves(&self, all: &[(usize, [f64; 3])]) {
        for (number, to) in all {
            if let Some(own) = self.0.get(number) {
                own.moves(*to);
            }
        }
    }
}

/// What a player is told for something of a show that has those sounds.
pub fn shots(
    library: &Arc<Library>,
    found: &[Event],
    noise: &heard::Noise,
    flying: &mut Flying,
) -> Vec<Shot> {
    let place = flying.place(noise);
    let mut shots: Vec<Shot> = Vec::new();
    if noise.what == What::Impact {
        shots.push(Shot::Ends(noise.number, noise.at)); // of what its flight sounds like
    }
    if noise.what == What::Implodes {
        let once = found.iter().filter(|own| !own.is_looped);
        let how = (noise.loud, noise.lasts);
        let makes = once.filter_map(|own| library.makes_backwards(own, place.clone(), how));
        return makes.map(|own| Shot::Once(own, noise.at)).collect();
    }
    shots.extend(found.iter().map(|own| {
        let makes = library.makes_so_loud(own, "", place.clone(), noise.loud);
        let is_cut = noise.what == What::Launch && library.rules().hit_ends_launch();
        match own.is_looped {
            true => Shot::Begins(noise.number, makes, noise.at),
            false if is_cut => Shot::Flies(noise.number, makes, noise.at),
            false => Shot::Once(makes, noise.at),
        }
    }));
    shots
}

/// What plays these for as long as a show wants them. What the game plays once comes again and
/// again, and a second time half its length later, so that nobody hears where it begins. *runs*: the time of the show.
pub fn lasting(
    library: &Arc<Library>,
    found: &[Event],
    place: &Stands,
    runs: &Runs,
) -> Option<GoesOn> {
    let (all, once): (Vec<&Event>, Vec<&Event>) = found.iter().partition(|own| own.is_looped);
    let makes = |own: &&Event| library.makes(own, "", place.clone());
    let mut mixer = Mixer::new(all.iter().map(|own| makes(own)(0.0)).collect(), library.ears());
    for (number, own) in once.iter().enumerate() {
        let makes = makes(own);
        let half = 0.5 * makes(0.0).end().unwrap_or(0.0);
        mixer.start(2 * number, makes.clone(), true, 0.0);
        mixer.start(2 * number + 1, makes, true, half);
    }
    (!found.is_empty()).then(|| GoesOn::new(mixer, runs))
}
