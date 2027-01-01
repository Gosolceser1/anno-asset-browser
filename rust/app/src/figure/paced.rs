//! How much further the walking clip of a street unit runs than its file says (Anno 1800).
//!
//! Read in Anno1800.exe on 2026-12-30 (job 231, read again by `checks` and here): 0x141885310 gives
//! the clip the speed over the ground only while less than 2000 ms of the way are gone or left
//! (0x141885334, 0x14188534b); between them the sequence plays as its file says (0x141885396). With
//! that speed 0x1408f97a0 makes the factor `speed / (SEQUENCE.Speed * UnitScaleFactor)` when it is
//! 1 or more (0x1408f98d4); below that the clip keeps its pace. So the feet and wheels of a cart
//! run faster where it begins and ends its way.
//!
//! NOT built: a cart that hurries or waits because of another one, by more than a fifth, follows its
//! speed in the middle of its way too (0x14188535e, 0x141885367). And below the factor 1 a share of
//! a slower sequence is mixed in (0x1408f9914); here what it did before fades out, as at every other
//! change. NOT read: whether what a cart pulls gets the same factor; in Anno 1800 no cart of a chain
//! pulls anything. Anno 117 asks for no speed over the ground there (0x1424ceffc).
use anno_files::people::Timeline;

/// OURS, seconds: how closely the speed is looked at.
const STEP: f64 = 0.02;
/// Less than that is rounding: places are kept by whole milliseconds.
const LITTLE: f64 = 0.01;

/// By the seconds of a timeline: how many more its clips have run until then.
#[derive(Debug, Default)]
pub struct Paced {
    /// Straight from one mark to the next.
    marks: Vec<[f64; 2]>,
    lead: f64,
    length: f64,
}

/// Of each way that somebody goes in one go, playing one sequence: from when until when, and what.
fn ways(own: &Timeline) -> Vec<[f64; 2]> {
    let ends = own.motion.iter().skip(1).map(|own| own.0).chain([own.length]);
    let mut found: Vec<[f64; 2]> = Vec::new();
    for ((from, _, piece), until) in own.motion.iter().zip(ends) {
        if piece.start == piece.end || until <= *from {
            continue;
        }
        let [from, until] = [*from, until].map(|own| own as f64 / 1000.0);
        match found.last_mut().filter(|own| own[1] == from) {
            Some(last) => last[1] = until,
            None => found.push([from, until]),
        }
    }
    found
}

impl Paced {
    /// *ends*: so many seconds at both ends of a way the clip follows the speed
    /// (`anno_files::cart_traffic::way_ends`). *speed*: that of a sequence in its file. None: its
    /// clips keep their pace.
    pub fn of(own: &Timeline, ends: f64, speed: impl Fn(i64) -> Option<f64>) -> Option<Self> {
        let [lead, length] = [own.lead, own.length].map(|own| own as f64 / 1000.0);
        let mut found = Self { marks: vec![[0.0; 2]], lead, length };
        let mut more = 0.0;
        for [from, until] in ways(own) {
            let steps = ((until - from) / STEP).ceil() as usize;
            let every = (until - from) / steps as f64;
            for step in 0..steps {
                let now = from + step as f64 * every;
                let middle = now + every / 2.0;
                if middle - from >= ends && until - middle >= ends {
                    continue;
                }
                let Some(speed) = own.clip(middle).0.and_then(&speed) else { continue };
                let [a, b] = [now, now + every * 0.999].map(|own_at| own.place(own_at).position);
                let goes = (b[0] - a[0]).hypot(b[2] - a[2]) / (every * 0.999);
                let factor = goes / (speed * own.place(middle).scale[0]);
                if factor.is_finite() && factor > 1.0 + LITTLE {
                    found.marks.push([now, more]);
                    more += (factor - 1.0) * every;
                    found.marks.push([now + every, more]);
                }
            }
        }
        (found.marks.len() > 1).then_some(found)
    }

    fn within(&self, at: f64) -> f64 {
        let after = self.marks.partition_point(|own| own[0] <= at);
        let [from, had] = self.marks[after.saturating_sub(1)];
        match self.marks.get(after) {
            Some([until, more]) if until > &from => {
                had + (more - had) * ((at - from) / (until - from)).clamp(0.0, 1.0)
            }
            _ => had,
        }
    }

    /// How many seconds more until the second *at*, over all rounds.
    fn until(&self, at: f64) -> f64 {
        let round = self.length - self.lead;
        if at < self.length || round <= 0.0 {
            return self.within(at.max(0.0));
        }
        let rounds = ((at - self.lead) / round).floor();
        let all = self.within(self.length) - self.within(self.lead);
        rounds * all + self.within(self.lead + (at - self.lead).rem_euclid(round))
    }

    /// How long a clip has run at the second *now* that has played for so many seconds.
    pub fn run(&self, now: f64, played: f64) -> f64 {
        played + self.until(now) - self.until(now - played)
    }
}

#[cfg(test)]
mod tests {
    use anno_files::people::Step;

    use super::*;

    fn cart() -> Timeline {
        let steps = [
            Step::Stands { seconds: 3.0, sequence: Some(1000) },
            Step::Goes { to: [7.0, 0.0, 0.0], speed: 0.7, sequence: Some(2000) },
            Step::Stands { seconds: 2.0, sequence: Some(1000) },
            Step::Goes { to: [0.0; 3], speed: 0.7, sequence: Some(2000) },
        ];
        Timeline::of_steps([0.0; 3], 0.0, &steps).unwrap().sized(0.5)
    }

    #[test]
    fn a_clip_runs_ahead_at_both_ends_of_a_way() {
        // 0.7 tiles a second against 0.9 * 0.5: 1.5556 times as fast, for 2 s at each end.
        let own = Paced::of(&cart(), 2.0, |id| (id == 2000).then_some(0.9)).unwrap();
        let end = 2.0 * (0.7 / 0.45 - 1.0);
        let near = |one: f64, other: f64| assert!((one - other).abs() < 0.01, "{one} {other}");
        near(own.run(2.0, 2.0), 2.0);
        near(own.run(5.0, 2.0), 2.0 + end);
        near(own.run(10.0, 7.0), 7.0 + end);
        near(own.run(13.0, 10.0), 10.0 + 2.0 * end);
        // Who stands does not run ahead, and the next rounds are as the first.
        near(own.run(14.0, 1.0), 1.0);
        near(own.run(17.0, 2.0), 2.0 + end);
        for round in 1..4 {
            near(own.run(25.0 * f64::from(round) + 10.0, 7.0), 7.0 + end);
        }
    }

    /// By how much the clips of those who go through the chains run faster.
    #[test]
    #[ignore = "needs the installed game: ANNO_1800"]
    fn how_far_carts_run_ahead() {
        use anno_files::cfg::Node;
        use anno_files::sequence::Sequences;
        let folder = std::env::var("ANNO_1800").unwrap();
        let shelf = crate::shelf::Shelf::read(folder.as_ref()).unwrap();
        let game = &shelf.game;
        let ends = anno_files::cart_traffic::way_ends(game).unwrap();
        let chains = anno_files::whole_chain::Chains::read(game).unwrap();
        let mut all = std::collections::BTreeMap::<String, Vec<f64>>::new();
        for own in chains.all() {
            let added = Default::default();
            let whole = crate::chain_scene::with_carts(&shelf, &chains, own.guid, added);
            for (cart, _) in whole.map(|own| own.goes).unwrap_or_default() {
                let cfg = cart.cfg.unwrap();
                let text = game.bytes(&game.loaded_cfg(&cfg)).unwrap();
                let every = Sequences::read(&Node::read(&String::from_utf8_lossy(&text))).all;
                let speed = |id| Some(every.iter().find(|own| own.id == id)?.speed);
                let most = Paced::of(&cart.timeline, ends, speed).map_or(1.0, |own| {
                    let rise =
                        |two: &[[f64; 2]; 2]| (two[1][1] - two[0][1]) / (two[1][0] - two[0][0]);
                    1.0 + own.marks[1..].as_chunks::<2>().0.iter().map(rise).fold(0.0, f64::max)
                });
                all.entry(cfg).or_default().push(most);
            }
        }
        for (cfg, mut most) in all {
            most.sort_by(f64::total_cmp);
            let (least, last) = (most[0], most[most.len() - 1]);
            println!("PACED {cfg}: {} carts, {least:.3} to {last:.3} times as fast", most.len());
            assert!(last < 4.0, "{cfg}");
        }
    }

    #[test]
    fn a_clip_keeps_its_pace_for_who_goes_as_slow_as_its_file_says() {
        assert!(Paced::of(&cart(), 2.0, |_| Some(1.4)).is_none());
    }
}
