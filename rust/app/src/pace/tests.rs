//! Every picture of a movement stays on the screen for as long as the others.
use super::refresh::{Known, Line, Rate, Refresh, last};
use super::*;

/// Two screens as refresh.rs gives them: 159.975 and 59.997 Hz.
fn fast() -> Refresh {
    Refresh::of(159.975, 159.975, 50.0)
}

fn slow() -> Refresh {
    Refresh::of(59.997, 159.975, 50.0)
}

/// Time goes on a little with every look at it, and with every sleep, which ends late. The card
/// draws the pictures one after the other, each from when it is asked for.
struct Made {
    now: f64,
    screen: Option<Refresh>,
    is_awake: bool,
    free: f64,
    asked: usize,
    waited: usize,
}

impl World for Made {
    type Mark = f64;

    fn now(&mut self) -> f64 {
        self.now += 1e-5;
        self.now
    }

    fn sleep(&mut self, seconds: f64) {
        self.now += seconds + 2e-4;
    }

    fn screen(&mut self) -> Option<Refresh> {
        self.screen
    }

    fn awake(&mut self) -> bool {
        self.is_awake
    }

    fn mark(&mut self) -> f64 {
        self.asked += 1;
        self.free
    }

    fn reached(&mut self, mark: f64, _: f64) -> f64 {
        (self.asked, self.waited) = (self.asked - 1, self.waited + 1);
        self.now = self.now.max(mark);
        mark
    }

    fn forget(&mut self, _: f64) {
        self.asked -= 1;
    }
}

struct Viewer {
    pace: Pace<Made>,
    chance: u64,
    ages: Vec<f64>,
}

impl Viewer {
    fn new(screen: Option<Refresh>) -> Self {
        let world = Made { now: 100.0, screen, is_awake: true, free: 0.0, asked: 0, waited: 0 };
        Self { pace: Pace::new(world), chance: 7, ages: Vec::new() }
    }

    /// From 0 to 1, the same ones each time.
    fn chance(&mut self) -> f64 {
        self.chance ^= self.chance << 13;
        self.chance ^= self.chance >> 7;
        self.chance ^= self.chance << 17;
        (self.chance >> 11) as f64 / (1_u64 << 53) as f64
    }

    /// About *middle*, two of three within *spread*.
    fn about(&mut self, middle: f64, spread: f64) -> f64 {
        let own: f64 = (0..12).map(|_| self.chance()).sum::<f64>() - 6.0;
        (middle + spread * own).max(0.0)
    }

    /// When each of so many pictures was there. The program *needs* some seconds for one, the
    /// *card* then its own.
    fn draw(&mut self, times: usize, needs: f64, spread: f64, card: f64) -> Vec<f64> {
        self.ages.clear();
        let mut shown = Vec::new();
        for _ in 0..times {
            let begun = self.pace.world.now;
            self.pace.begin();
            self.pace.world.now += self.about(needs, spread);
            let drawing = self.about(card, spread);
            let world = &mut self.pace.world;
            world.free = world.free.max(world.now) + drawing;
            self.pace.hold();
            let there = self.pace.world.now.max(self.pace.world.free);
            shown.push(there);
            self.ages.push(there - begun);
            self.pace.end();
            let late = 0.0005 * self.chance();
            self.pace.world.now += self.pace.waits(0.002).unwrap() + late;
        }
        shown
    }

    /// For how many refreshes each picture was on the screen.
    fn stays(&self, shown: &[f64]) -> Vec<i64> {
        let screen = self.pace.world.screen.unwrap();
        let seen = |at: &f64| {
            ((screen.after(at - screen.closes) - screen.at) / screen.step).round() as i64
        };
        shown.windows(2).map(|own| seen(&own[1]) - seen(&own[0])).collect()
    }
}

fn a_second(shown: &[f64]) -> f64 {
    (shown.len() - 1) as f64 / (shown[shown.len() - 1] - shown[0])
}

#[test]
fn pictures_that_take_a_little_longer_than_a_refresh_all_stay_for_two() {
    let mut viewer = Viewer::new(Some(fast()));
    viewer.draw(FEW, 0.0065, 0.0005, 0.0);
    let shown = viewer.draw(400, 0.0065, 0.0005, 0.0);
    assert!(viewer.stays(&shown).iter().all(|own| *own == 2));
    let screen = fast();
    for at in &shown {
        let left = at - screen.after(at - screen.closes); // never when Windows may just take one
        assert!((screen.opens..=screen.closes).contains(&left), "{left}");
    }
    assert!(a_second(&shown) > 79.0);
}

#[test]
fn quick_pictures_get_every_refresh() {
    for (screen, needs) in [(fast(), 0.002), (slow(), 0.009)] {
        let mut viewer = Viewer::new(Some(screen));
        let shown = viewer.draw(300, needs, 0.0002, 0.0);
        assert!(viewer.stays(&shown).iter().all(|own| *own == 1));
    }
}

#[test]
fn it_follows_the_work_up_soon_and_down_when_it_is_sure() {
    let mut viewer = Viewer::new(Some(fast()));
    for (times, needs, stays) in [(60, 0.002, 1), (12, 0.008, 2), (20, 0.002, 2), (60, 0.002, 1)] {
        viewer.draw(times, needs, 0.0, 0.0);
        assert_eq!(viewer.pace.stays, stays);
    }
}

#[test]
fn what_did_not_fit_is_tried_again_less_and_less_often() {
    let (mut viewer, mut tries, mut before) = (Viewer::new(Some(fast())), Vec::new(), 0);
    for index in 0..3000 {
        // Quick for two refreshes, too slow for one.
        let needs = if viewer.pace.stays == 2 { 0.003 } else { 0.006 };
        viewer.draw(1, needs, 0.0, 0.0);
        if viewer.pace.stays == 1 && before != 1 {
            tries.push(index);
        }
        before = viewer.pace.stays;
    }
    assert!(tries.len() < 9, "{tries:?}");
    assert!(tries[tries.len() - 1] - tries[tries.len() - 2] > 500);
}

#[test]
fn slow_pictures_are_shown_when_they_are_ready_and_a_few_hold_up_no_others() {
    let mut viewer = Viewer::new(Some(slow()));
    let shown = viewer.draw(200, 0.018, 0.0005, 0.0);
    assert_eq!(viewer.pace.stays, 1);
    assert!(a_second(&shown) > 40.0);
    let mut viewer = Viewer::new(Some(fast()));
    let needs = |index: usize| if index % 7 == 3 { 0.048 } else { 0.028 };
    let shown: Vec<f64> =
        (0..500).flat_map(|index| viewer.draw(1, needs(index), 0.002, 0.011)).collect();
    assert!(a_second(&shown[200..]) > 27.0);
}

#[test]
fn a_single_picture_and_one_without_a_known_screen_do_not_wait() {
    let mut viewer = Viewer::new(Some(slow()));
    assert!(!viewer.pace.hold());
    assert!(viewer.pace.world.now - 100.0 < 0.001 && viewer.pace.world.waited == 0);
    let cases = [
        (None, true, true, false),
        (Some(fast()), false, true, false),
        (Some(fast()), true, false, false),
        (Some(fast()), true, true, true),
    ];
    for (screen, is_awake, on, rests) in cases {
        let mut viewer = Viewer::new(screen);
        viewer.pace.world.is_awake = is_awake;
        (viewer.pace.on, viewer.pace.rests) = (on, rests);
        viewer.pace.begin();
        assert!(!viewer.pace.hold());
        assert_eq!((viewer.pace.waits(0.002), viewer.pace.world.waited), (None, 0));
    }
}

#[test]
fn after_a_rest_the_next_picture_comes_at_once() {
    let mut viewer = Viewer::new(Some(fast()));
    viewer.draw(30, 0.008, 0.0, 0.0);
    viewer.pace.world.now += 3.0;
    assert_eq!(viewer.pace.waits(0.002), Some(0.002));
    let mut viewer = Viewer::new(Some(fast()));
    viewer.draw(200, 0.014, 0.0, 0.016);
    assert_eq!(viewer.pace.world.asked, 1);
    viewer.pace.hold(); // a single picture
    assert_eq!(viewer.pace.world.asked, 0);
}

#[test]
fn pictures_that_need_long_are_even_when_they_fill_their_time() {
    for (needs, often, expected) in
        [(0.020, 160.0, 4), (0.028, 60.0, 2), (0.018, 60.0, 1), (0.090, 160.0, 1)]
    {
        assert_eq!(refreshes(needs, 1.0 / often), expected, "{needs}");
    }
}

#[test]
fn the_window_may_move_to_another_screen() {
    let mut viewer = Viewer::new(Some(fast()));
    viewer.draw(60, 0.007, 0.0, 0.0);
    assert_eq!(viewer.pace.stays, 2);
    viewer.pace.world.screen = Some(slow());
    viewer.draw(MANY + 2, 0.007, 0.0, 0.0);
    let shown = viewer.draw(100, 0.007, 0.0, 0.0);
    assert!(viewer.stays(&shown).iter().all(|own| *own == 1));
}

#[test]
fn work_that_is_too_long_one_after_the_other_goes_side_by_side() {
    for (screen, program, card, now) in [
        (fast(), 0.008, 0.009, 79.0),
        (fast(), 0.014, 0.016, 52.0),
        (slow(), 0.012, 0.014, 59.0),
        (slow(), 0.022, 0.025, 29.0),
    ] {
        let mut viewer = Viewer::new(Some(screen));
        viewer.draw(120, program, 0.0, card);
        let often = a_second(&viewer.draw(300, program, 0.0, card));
        assert!(viewer.pace.ahead && often > now, "{often} {now}");
        assert!(viewer.pace.world.asked <= 1);
    }
    // The program alone or the card alone gains nothing by it.
    for (program, card) in [(0.02, 0.0002), (0.0003, 0.02)] {
        let mut viewer = Viewer::new(Some(fast()));
        viewer.draw(300, program, 0.0, card);
        assert!(!viewer.pace.ahead);
    }
}

#[test]
fn it_is_never_more_than_one_picture_ahead_and_goes_back() {
    let mut viewer = Viewer::new(Some(fast()));
    viewer.draw(220, 0.004, 0.0, 0.022);
    viewer.draw(100, 0.004, 0.0, 0.022);
    assert!(viewer.pace.ahead);
    let oldest = viewer.ages.iter().copied().fold(0.0, f64::max);
    assert!(oldest < 2.0 * 0.022 + 0.004 + 0.003, "{oldest}");
    viewer.draw(400, 0.001, 0.0, 0.002);
    assert_eq!((viewer.pace.ahead, viewer.pace.stays), (false, 1));
}

#[test]
fn the_next_refresh_and_when_a_picture_has_to_come() {
    let screen = Refresh { step: 0.01, at: 5.0, opens: 0.0, wants: 0.0, closes: 0.0 };
    for (moment, expected) in [(5.0, 5.0), (5.001, 5.01), (4.991, 5.0), (9.9951, 10.0)] {
        assert!((screen.after(moment) - expected).abs() < 1e-7);
    }
    for often in [160.0, 159.94] {
        let own = Refresh::of(often, 160.0, 5.0);
        assert!(-1.0 / 160.0 < own.opens && own.opens < own.wants && own.closes < 0.0);
    }
    let own = Refresh::of(60.0, 160.0, 5.0);
    assert!(0.0 < own.opens && own.opens < own.wants && own.closes < 0.5 / 60.0);
}

#[test]
fn the_last_refresh_comes_from_the_line_that_is_drawn() {
    let rate = Rate { often: 160.0, high: 2160, lines: 2332 };
    let step = 1.0 / rate.often;
    // The refreshes are at 100 + n steps; the answer is that of the middle of the time it takes.
    let ask = |known: Option<Known>, later: f64, takes: f64| {
        let middle = 100.0 + later * step;
        let line = (2160 + (later.fract() * 2332.0) as u32) % 2332;
        let own = Line { blank: u8::from(line >= 2160), line, ..Line::default() };
        last(known, &own, &rate, middle - takes / 2.0, middle + takes / 2.0)
    };
    let wrong = |own: Option<Known>| {
        let many = (own.unwrap().at - 100.0) / step;
        (many - many.round()).abs() * step
    };
    let mut known = None;
    for later in [0.2, 1.3, 2.45, 3.8, 4.6, 7.9] {
        known = ask(known, later, 2e-5);
        assert!(wrong(known) < 2e-5);
    }
    assert_eq!(ask(known, 9.5, 0.003), known); // Windows took long: the one before is better
    assert_eq!(ask(known, 9.02, 2e-5), known); // between two pictures
    assert_eq!(ask(None, 9.02, 2e-5), None);
}

#[test]
fn a_kept_word_gives_the_same_way_again() {
    for own in [VSync::Off, VSync::Driver, VSync::Even] {
        assert_eq!(VSync::of(Some(own.word())), own);
    }
    assert_eq!(VSync::of(None), VSync::Even);
}
