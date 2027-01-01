//! How the sound engine of a game picks what it plays.
//!
//! Each game has its own engine in its exe. Both were read on their own (rules_1800.rs and rules_117.rs name the
//! addresses), and both draw everything from one generator that starts from the clock, and keep in each container what
//! was played. That common part is here; the numbers of a game are not.
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::tree::{Item, Row};

/// The random mode in which each is played once before any comes again.
const SHUFFLE: u8 = 1;

/// What a game's exe holds for this.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbers {
    /// state = state * factor + step; number = state >> shift.
    pub factor: u64,
    pub step: u64,
    pub shift: u32,
    /// From such a number to 0 to 1, and to 0 to 100.
    pub scale: f64,
    pub percent_scale: f64,
    /// What is added before a whole number is cut.
    pub half: f64,
    /// A playlist in which all have this weight has none.
    pub plain_weight: i64,
    /// Seconds between two starts of a container with its own rate, at least.
    pub least_rate: f64,
    /// A container that plays all goes on behind one that cannot be played; else it ends there.
    pub skips_missing: bool,
    /// It picks the next one as one starts, and keeps the place before that pick.
    pub picks_ahead: bool,
}

fn open<T>(own: &Mutex<T>) -> MutexGuard<'_, T> {
    own.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where a container stands.
#[derive(Clone, Debug)]
enum Memory {
    Random(Random),
    Order { goes_back: bool, at: i64 },
}

#[derive(Clone, Debug)]
struct Random {
    /// The weight of all, and of those that may be picked.
    total: i64,
    weight: i64,
    /// How many may be picked.
    items: i64,
    /// How many were not played yet in this pass.
    left: usize,
    /// The last picks, the oldest first.
    avoid: VecDeque<usize>,
    played: HashSet<usize>,
}

type Kept = Arc<Mutex<Memory>>;

/// The running engine of a game: its generator, and what its containers keep between two plays.
pub struct Engine {
    pub numbers: Numbers,
    state: Mutex<u64>,
    /// By container, and by object unless all objects share it.
    kept: Mutex<HashMap<(u32, String), Kept>>,
}

impl Engine {
    /// As the games it starts from the seconds of the clock.
    pub fn new(numbers: Numbers) -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        Self::seeded(numbers, now.as_secs())
    }

    pub fn seeded(numbers: Numbers, seed: u64) -> Self {
        Self { numbers, state: Mutex::new(seed), kept: Mutex::default() }
    }

    /// As if nothing was played yet, so that two runs draw the same.
    #[cfg(test)]
    pub fn begins_again(&self) {
        *open(&self.state) = 1;
        open(&self.kept).clear();
    }

    fn number(&self) -> u64 {
        let mut state = open(&self.state);
        *state = state.wrapping_mul(self.numbers.factor).wrapping_add(self.numbers.step);
        *state >> self.numbers.shift
    }

    /// One of a range; nothing is drawn for an empty one.
    pub fn between(&self, [low, high]: [f64; 2]) -> f64 {
        if low == high {
            low
        } else {
            low + self.number() as f64 * self.numbers.scale * (high - low)
        }
    }

    pub fn whole(&self, [low, high]: [i64; 2]) -> i64 {
        if low == high {
            return low;
        }
        let far = self.number() as f64 * self.numbers.scale * (high - low) as f64;
        low + (far + self.numbers.half) as i64
    }

    /// True on *percent* of the calls.
    pub fn happens(&self, percent: f64) -> bool {
        percent != 0.0 && self.number() as f64 * self.numbers.percent_scale <= percent
    }

    fn kept(&self, row: &Row, owner: &str) -> Kept {
        let owner = if row.is_global() { "" } else { owner };
        let mut all = open(&self.kept);
        let own = all.entry((row.id, owner.to_owned()));
        own.or_insert_with(|| Arc::new(Mutex::new(Memory::of(row)))).clone()
    }
}

impl Memory {
    fn of(row: &Row) -> Self {
        if !row.is_random() {
            return Self::Order { goes_back: false, at: -1 };
        }
        let total = row.choices.iter().map(|own| own.0).sum();
        Self::Random(Random {
            total,
            weight: total,
            items: row.choices.len() as i64,
            left: row.choices.len(),
            avoid: VecDeque::new(),
            played: HashSet::new(),
        })
    }
}

/// One play of a container: which of its sounds comes next.
pub struct Turn {
    engine: Arc<Engine>,
    row: Arc<Row>,
    has_weights: bool,
    pub is_over: bool,
    /// The passes that are left; None: without end.
    passes: Option<i64>,
    memory: Kept,
    /// Where one that goes through all in order goes on the next time.
    keeps: Option<Kept>,
}

impl Turn {
    pub fn new(engine: &Arc<Engine>, row: &Arc<Row>, owner: &str) -> Self {
        let plain = engine.numbers.plain_weight;
        let mut own = Self {
            engine: engine.clone(),
            row: row.clone(),
            has_weights: row.choices.iter().any(|own| own.0 != plain),
            is_over: row.choices.is_empty(),
            passes: None,
            memory: engine.kept(row, owner),
            keeps: None,
        };
        if !row.is_continuous() {
            return own;
        }
        if row.turns.loops != 0 {
            let more = engine.whole(row.turns.loops_range.map(i64::from));
            own.passes = Some((i64::from(row.turns.loops) + more).max(1));
        }
        if row.is_random() || row.starts_over() {
            own.memory = Arc::new(Mutex::new(Memory::of(row)));
        } else {
            let now = open(&own.memory).clone();
            own.keeps = Some(std::mem::replace(&mut own.memory, Arc::new(Mutex::new(now))));
        }
        own
    }

    pub fn is_endless(&self) -> bool {
        !self.is_over && self.passes.is_none() && self.row.is_continuous()
    }

    /// Whether there is another pass; one of those that are left is used up.
    fn another(&mut self) -> bool {
        self.passes.as_mut().is_none_or(|left| {
            *left -= 1;
            *left > 0
        })
    }
}

impl Iterator for Turn {
    type Item = Item;

    /// What plays now; None: it is over.
    fn next(&mut self) -> Option<Item> {
        if self.is_over {
            return None;
        }
        let found = self.next_playable();
        if found.is_none() || !self.row.is_continuous() {
            self.is_over = true;
            if self.engine.numbers.skips_missing {
                self.keep(); // it went on past the end
            }
        } else if self.row.choices.len() == 1 {
            self.is_over = !self.another();
        } else {
            self.keep();
            self.is_over = self.pass_is_over() && self.passes.is_some_and(|left| left <= 1);
        }
        self.row.choices[found?].1.clone()
    }
}

impl Turn {
    fn can_play(&self, number: usize) -> bool {
        self.row.choices[number].1.is_some()
    }

    fn next_playable(&mut self) -> Option<usize> {
        let count = self.row.choices.len();
        if count == 1 {
            return self.can_play(0).then_some(0);
        }
        let mut number = self.pick()?;
        if self.can_play(number) {
            return Some(number);
        }
        if self.row.is_continuous() && !self.engine.numbers.skips_missing {
            return None;
        }
        let turns = &self.row.turns;
        let walks =
            self.row.is_random() && !self.row.is_continuous() && turns.random_mode != SHUFFLE;
        for _ in 1..count {
            if walks {
                number = (number + 1) % count;
                let memory = self.memory.clone();
                let Memory::Random(own) = &mut *open(&memory) else { return None };
                if self.row.turns.avoid_repeat > 0 && own.avoid.contains(&number) {
                    continue;
                }
                own.block(&self.row, number, 0);
            } else {
                number = self.pick()?;
            }
            if self.can_play(number) {
                return Some(number);
            }
        }
        None
    }

    fn pick(&mut self) -> Option<usize> {
        let memory = self.memory.clone();
        match &mut *open(&memory) {
            Memory::Random(own) => self.pick_random(own),
            Memory::Order { goes_back, at } => self.pick_in_order(goes_back, at),
        }
    }

    fn pick_in_order(&mut self, goes_back: &mut bool, at: &mut i64) -> Option<usize> {
        let count = self.row.choices.len() as i64;
        if !*goes_back {
            if *at + 1 != count {
                *at += 1;
            } else if self.row.turns_back() {
                *goes_back = true;
                *at -= 1;
            } else {
                *at = 0;
                return self.another().then_some(0);
            }
        } else if *at != 0 {
            *at -= 1;
        } else {
            *goes_back = false;
            *at = 1;
            return self.another().then_some(1);
        }
        usize::try_from(*at).ok()
    }

    /// One that is not reset goes on here the next time.
    fn keep(&self) {
        let Some(keeps) = &self.keeps else { return };
        let mut now = open(&self.memory).clone();
        if let Memory::Order { goes_back, at } = &mut now {
            if !self.row.turns_back() {
                if *at >= self.row.choices.len() as i64 - 1 {
                    *at = -1;
                }
            } else if *goes_back && *at == 0 {
                // The step after the first one on the way back is to the second.
                *goes_back = false;
                *at = if self.engine.numbers.picks_ahead { 0 } else { -1 };
            }
        }
        *open(keeps) = now;
    }

    fn pass_is_over(&self) -> bool {
        match &*open(&self.memory) {
            Memory::Random(own) => own.left == 0,
            Memory::Order { goes_back, at } if self.row.turns_back() => *goes_back && *at == 0,
            Memory::Order { at, .. } => *at + 1 >= self.row.choices.len() as i64,
        }
    }

    fn pick_random(&mut self, own: &mut Random) -> Option<usize> {
        let shuffles = self.row.turns.random_mode == SHUFFLE;
        let count = self.row.choices.len();
        let weight = |number: usize| self.row.choices[number].0;
        if own.left == 0 {
            let blocked: i64 = own.avoid.iter().map(|&number| weight(number)).sum();
            if !self.another() {
                return None;
            }
            own.left = count;
            own.played.clear();
            own.items = (count - own.avoid.len()) as i64;
            if shuffles {
                own.weight = own.total - blocked;
            }
        }
        let size = if self.has_weights { own.weight } else { own.items };
        if size <= 0 {
            return None;
        }
        let weight = |number: usize| self.row.choices[number].0;
        let mut ticket = (self.engine.number() % size as u64) as i64;
        let number = (0..count).find(|&number| {
            if shuffles && own.played.contains(&number) || own.avoid.contains(&number) {
                return false;
            }
            ticket -= if self.has_weights { weight(number) } else { 1 };
            ticket < 0
        })?;
        if own.played.insert(number) || shuffles {
            own.left -= 1;
        }
        own.block(&self.row, number, usize::from(shuffles));
        Some(number)
    }
}

impl Random {
    /// Keep that one from being picked again too soon.
    fn block(&mut self, row: &Row, number: usize, at_least: usize) {
        let avoid = usize::from(row.turns.avoid_repeat).max(at_least);
        if avoid == 0 {
            return;
        }
        self.items -= 1;
        self.weight -= row.choices[number].0;
        self.avoid.push_back(number);
        if self.avoid.len() <= avoid.min(row.choices.len() - 1) {
            return;
        }
        let Some(oldest) = self.avoid.pop_front() else { return };
        if at_least > 0 && self.played.contains(&oldest) {
            return; // it comes in the next pass
        }
        self.items += 1;
        self.weight += row.choices[oldest].0;
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::bank::{Source, Turns};
    use crate::tree::{Voice, Wait};

    /// Those of no game.
    pub fn numbers() -> Numbers {
        Numbers {
            factor: 0x5851_f42d_4c95_7f2d,
            step: 1,
            shift: 33,
            scale: 1.0 / f64::from(0x7fff_ffff),
            percent_scale: 100.0 / f64::from(0x7fff_ffff),
            half: 0.5,
            plain_weight: 50_000,
            least_rate: 0.01,
            skips_missing: true,
            picks_ahead: false,
        }
    }

    pub fn voice(id: u32) -> Item {
        Item::Voice(Arc::new(Voice {
            id,
            source: Source { media: id, ..Source::default() },
            wait: Wait::default(),
            loops: 1,
            loops_range: [0; 2],
            volume: 0.0,
            volume_ranges: vec![],
            pitch: 0.0,
            pitch_ranges: vec![],
            takes: Default::default(),
            live: vec![],
            side: crate::tree::Set::default(),
            groups: vec![],
            rank: Default::default(),
            below: Default::default(),
            echoes: vec![],
        }))
    }

    pub fn row(mode: u8, flags: u8, loops: u16, count: u32) -> Row {
        let turns = Turns {
            loops,
            loops_range: [0; 2],
            transition: 0.0,
            transition_range: [0.0; 2],
            avoid_repeat: 1,
            transition_mode: 0,
            random_mode: 0,
            mode,
            flags,
            playlist: vec![],
        };
        let choices = (0..count).map(|id| (50_000, Some(voice(id)))).collect();
        Row { id: 9, wait: Wait::default(), turns, live: vec![], choices }
    }

    fn played(engine: &Arc<Engine>, row: &Arc<Row>, most: usize) -> Vec<u32> {
        let mut turn = Turn::new(engine, row, "one");
        let all = std::iter::from_fn(|| turn.next()).take(most);
        all.map(|own| own.voices()[0].id).collect()
    }

    #[test]
    fn in_order_it_goes_on_where_it_was() {
        let engine = Arc::new(Engine::seeded(numbers(), 1));
        let single = Arc::new(row(1, 0, 1, 3));
        let all: Vec<_> = (0..4).flat_map(|_| played(&engine, &single, 9)).collect();
        assert_eq!(all, [0, 1, 2, 0]);
        let twice = Arc::new(row(1, 8 | 2, 2, 3));
        assert_eq!(played(&engine, &twice, 9), [0, 1, 2, 0, 1, 2]);
        let back = Arc::new(row(1, 8 | 4 | 2, 1, 3));
        assert_eq!(played(&engine, &back, 9), [0, 1, 2, 1, 0]);
    }

    #[test]
    fn at_random_none_comes_twice_in_a_row() {
        let engine = Arc::new(Engine::seeded(numbers(), 7));
        let own = Arc::new(row(0, 8, 0, 4));
        let all = played(&engine, &own, 200);
        assert!(all.windows(2).all(|two| two[0] != two[1]));
        assert!((0..4).all(|id| all.iter().filter(|&&own| own == id).count() > 20));
        let mut shuffled = row(0, 8, 0, 4);
        shuffled.turns.random_mode = SHUFFLE;
        for pass in played(&engine, &Arc::new(shuffled), 40).chunks(4) {
            assert_eq!(pass.iter().collect::<HashSet<_>>().len(), 4);
        }
    }

    #[test]
    fn nothing_that_can_be_played_is_an_end() {
        let engine = Arc::new(Engine::seeded(numbers(), 7));
        let mut own = row(0, 8, 0, 3);
        own.choices.iter_mut().for_each(|own| own.1 = None);
        assert!(played(&engine, &Arc::new(own), 9).is_empty());
    }
}
