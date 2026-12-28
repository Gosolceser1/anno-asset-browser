//! --turns <degrees a second>: the camera goes round the object by itself, and the program tells every two seconds how
//! evenly it handed its pictures over. Nothing else looks at the screen then, so Windows treats the window as always.
use std::fmt::Write;
use std::sync::LazyLock;

const EVERY: f64 = 2.0; // seconds

/// Radians a second; None: the word was not given.
pub fn turns() -> Option<f64> {
    static OWN: LazyLock<Option<f64>> = LazyLock::new(|| {
        crate::told("--turns").next().and_then(|own| own.parse::<f64>().ok()).map(f64::to_radians)
    });
    *OWN
}

/// When a picture was handed over, in seconds.
pub struct Moment {
    /// It was given to the driver.
    pub given: f64,
    /// The driver came back.
    pub back: f64,
}

#[derive(Default)]
pub struct Told {
    before: Option<f64>,
    between: Vec<f64>,
    taken: Vec<f64>,
}

impl Told {
    /// One more. *step*: seconds of a refresh. What there is to say.
    pub fn takes(&mut self, own: &Moment, step: Option<f64>, how: &str) -> Option<String> {
        self.between.extend(self.before.replace(own.back).map(|before| own.back - before));
        self.taken.push(own.back - own.given);
        let all: f64 = self.between.iter().sum();
        if all < EVERY {
            return None;
        }
        let told = told(&mut self.between, step);
        let most = self.taken.iter().copied().fold(0.0, f64::max) * 1000.0;
        let mut said =
            format!("{how}: {:.1} pictures a second, {told}", self.between.len() as f64 / all);
        let _ = write!(said, "; the driver took up to {most:.1} ms");
        (self.between, self.taken) = Default::default();
        Some(said)
    }
}

/// How long the pictures stayed, counted in refreshes where *step* is known.
fn told(between: &mut [f64], step: Option<f64>) -> String {
    between.sort_unstable_by(f64::total_cmp);
    let (middle, longest) = (between[between.len() / 2], between[between.len() - 1]);
    let mut said =
        format!("half within {:.1} ms, the longest {:.1}", middle * 1000.0, longest * 1000.0);
    if let Some(step) = step {
        let count = |own: &f64| (own / step).round() as usize;
        let mut many = std::collections::BTreeMap::new();
        between.iter().for_each(|own| *many.entry(count(own)).or_insert(0) += 1);
        let list: Vec<_> = many.iter().map(|(own, many)| format!("{own}x{many}")).collect();
        let _ = write!(said, "; refreshes {}", list.join(" "));
    }
    said
}

#[test]
fn it_tells_how_many_refreshes_the_pictures_stayed() {
    let said = told(&mut [0.0125, 0.0124, 0.0188, 0.0126], Some(0.00625));
    assert_eq!(said, "half within 12.6 ms, the longest 18.8; refreshes 2x3 3x1");
}
