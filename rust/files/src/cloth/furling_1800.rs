//! How a sail of Anno 1800 is taken in and let out: the formula and its numbers.
//!
//! PROVEN in Anno1800.exe, 2026-12-28: 0x141c91530 makes the matrix that a cloth is drawn with, in
//! each picture. f is how much of the sail is out, E the thousandths of a second since it began.
//! * Taken in (0x141c91b42): u = max(0, 1 - E / 3000) 4 pi, and f goes to
//!   0.995 (sin u + u) / 4 pi + 0.005. It rests
//!   at 750 and 2250 and goes fastest halfway between.
//! * Let out (0x141c91bcc): t = min(E / 1200, 1), and f goes to 0.995 t t + 0.005.
//! * It goes there by 0.3 of the way in each picture, whatever its time.
//! * Taken in as far as 0.0050001191 it is gone.
//! * The matrix (0x141c92530) keeps a point along the line of the two marked corners, and brings it
//!   nearer to that line through the origin of the mesh by the root of f.
//!
//! LEFT OUT: it is drawn less solid below f = 0.05 (0x141c91c2a), the last moment before it is
//! gone.
use crate::operands::loads;
use crate::program::Program;

/// The numbers, each from the instruction that loads it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Numbers {
    /// Thousandths of a second.
    takes_in: f64,
    lets_out: f64,
    /// The sine's way.
    hauls: f64,
    least: f64,
    span: f64,
    /// The shares of a picture: of the last f, and of the new one.
    keeps: f64,
    adds: f64,
    gone: f64,
}

impl Numbers {
    fn read(program: &Program) -> Option<Self> {
        let code = "f30f5e15????????0f57ff410f28c0f30f5cc2f30f5ff8f30f593d????????0f28c7e8????????\
                    f30f108bd00000000f28d0f30f101d????????f30f58d7f30f590d????????f30f1005????????\
                    f30f5e15????????f30f5915????????f30f58d3f30f5915????????";
        let ends = [8, 31, 58, 70, 78, 94, 106];
        let [takes_in, hauls, least, keeps, gone, span, adds] =
            loads(program, 0x1_41C9_1B42, code, ends)?;
        let [lets_out] = loads(program, 0x1_41C9_1BCC, "f30f5e15????????f30f1083d0000000", [8])?;
        Some(Self { takes_in, lets_out, hauls, least, span, keeps, adds, gone })
    }
}

/// A sail on its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Furling {
    numbers: Numbers,
    /// The way between its two marked corners, as long as one.
    way: [f64; 3],
    /// It is taken in after so many seconds; None: it is let out at once.
    after: Option<f64>,
    seconds: f64,
    out: f64,
}

impl Furling {
    /// None: NOT FOUND, a number; then the sail is there or not.
    pub fn new(ends: [[f32; 3]; 2], after: Option<f64>, program: &Program) -> Option<Self> {
        let numbers = Numbers::read(program)?;
        let [a, b] = ends.map(|own| own.map(f64::from));
        let way: [f64; 3] = std::array::from_fn(|axis| b[axis] - a[axis]);
        let long = way.iter().map(|own| own * own).sum::<f64>().sqrt();
        let way = (long > 0.0).then(|| way.map(|own| own / long))?;
        let out = if after.is_some() { 1.0 } else { numbers.least };
        Some(Self { numbers, way, after, seconds: 0.0, out })
    }

    /// The next picture, so many *seconds* later.
    pub fn step(&mut self, seconds: f64) {
        self.seconds += seconds;
        let own = &self.numbers;
        let since = 1000.0 * (self.seconds - self.after.unwrap_or(0.0));
        if since < 0.0 || self.is_gone() {
            return;
        }
        let share = if self.after.is_some() {
            let left = (1.0 - since / own.takes_in).max(0.0) * own.hauls;
            (left.sin() + left) / own.hauls
        } else {
            (since / own.lets_out).min(1.0).powi(2)
        };
        self.out = (own.span * share + own.least) * own.adds + self.out * own.keeps;
    }

    /// It is taken in and no longer drawn.
    pub fn is_gone(&self) -> bool {
        self.after.is_some() && self.out <= self.numbers.gone
    }

    /// Where the axes of its mesh go, a row for each; None: it is all out.
    pub fn folds(&self) -> Option<[[f64; 3]; 3]> {
        let thin = if self.is_gone() { 0.0 } else { self.out.max(0.0).sqrt() };
        let along = if self.is_gone() { 0.0 } else { 1.0 };
        let row = |own: usize| {
            std::array::from_fn(|axis| {
                let same = if own == axis { thin } else { 0.0 };
                same + (along - thin) * self.way[own] * self.way[axis]
            })
        };
        (thin < 1.0).then(|| std::array::from_fn(row))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers of the test, near those of the game.
    fn sail(after: Option<f64>) -> Furling {
        let numbers = Numbers {
            takes_in: 3000.0,
            lets_out: 1200.0,
            hauls: 4.0 * std::f64::consts::PI,
            least: 0.005,
            span: 0.995,
            keeps: 0.7,
            adds: 0.3,
            gone: 0.005_000_1,
        };
        let out = if after.is_some() { 1.0 } else { 0.005 };
        Furling { numbers, way: [1.0, 0.0, 0.0], after, seconds: 0.0, out }
    }

    #[test]
    fn a_sail_waits_and_rests_twice_on_its_way_in() {
        let mut own = sail(Some(5.0));
        let mut all = Vec::new();
        while !own.is_gone() && all.len() < 1000 {
            own.step(1.0 / 60.0);
            all.push(own.out);
        }
        assert!(own.folds().unwrap().iter().flatten().all(|own| *own == 0.0));
        let at = |seconds: f64| all[(seconds * 60.0) as usize - 1];
        assert_eq!(at(4.9), 1.0);
        // The pictures lag a little behind the seconds of the formula.
        let fast = |from: f64| at(from - 0.1) - at(from + 0.1);
        for rests in [5.8, 7.3] {
            assert!(fast(rests) < 0.1 * fast(6.55), "{rests}: {} {}", fast(rests), fast(6.55));
        }
        assert!(all.windows(2).all(|own| own[1] <= own[0] + 1e-9));
        assert!((8.0..9.0).contains(&(all.len() as f64 / 60.0)), "{}", all.len());
    }

    #[test]
    fn a_sail_goes_out_and_keeps_its_length() {
        let mut own = sail(None);
        own.step(0.01);
        let [along, up, _] = own.folds().unwrap();
        assert!((along[0] - 1.0).abs() < 1e-12 && up[1] < 0.1);
        (0..240).for_each(|_| own.step(1.0 / 60.0));
        assert!(own.out > 0.999_999 && !own.is_gone());
    }

    #[test]
    #[ignore = "needs the installed Anno 1800: ANNO_1800"]
    fn the_numbers_are_read() {
        let folder = std::path::PathBuf::from(std::env::var("ANNO_1800").unwrap());
        let game = crate::game::Game::open(&folder).unwrap();
        let own = Numbers::read(&Program::open(&game.exe()).unwrap()).unwrap();
        assert_eq!((own.takes_in, own.lets_out), (3000.0, 1200.0));
        let near = |own: f64, other: f64| (own - other).abs() < 1e-6;
        assert!(near(own.keeps, 0.7) && near(own.adds, 0.3) && near(own.span, 0.995), "{own:?}");
        assert!(near(own.least, 0.005) && own.gone > own.least, "{own:?}");
        assert!(near(own.hauls, 4.0 * std::f64::consts::PI), "{own:?}");
    }
}
