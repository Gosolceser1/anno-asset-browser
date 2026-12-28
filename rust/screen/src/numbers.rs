//! What is made of the times, after PresentMon (Intel, MIT license): pictures a second as they
//! were shown, the slowest 1 of 100, how long until a picture is seen, and how much too early or
//! too late the movement in it is. All times are seconds of the performance counter.

use std::fmt::Write;

const SOON: f64 = 0.25; // a picture that is not seen by then was never shown

/// The gaps between pictures on the screen, in ms.
pub struct Seen(pub Vec<f64>);

impl Seen {
    /// Of the changes since that second.
    pub fn since(shown: &[f64], at: f64) -> Seen {
        let times = &shown[shown.partition_point(|&one| one <= at)..];
        Seen(times.windows(2).map(|two| 1e3 * (two[1] - two[0])).collect())
    }

    pub fn rate(&self) -> f64 {
        let all: f64 = self.0.iter().sum();
        if all > 0.0 { 1e3 * self.0.len() as f64 / all } else { 0.0 }
    }

    /// Pictures a second at the slowest 1 of 100.
    pub fn worst(&self) -> f64 {
        share(&self.0, 0.99).map_or(0.0, |gap| 1e3 / gap.max(1e-6))
    }
}

/// The value that this share of all does not go over.
pub fn share(values: &[f64], share: f64) -> Option<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let place = (share * sorted.len() as f64).ceil() as usize;
    sorted.get(place.saturating_sub(1)).copied()
}

/// One picture of the program: when it was given away and shown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Picture {
    pub given: f64,
    pub shown: Option<f64>,
    /// ms from the picture before that was seen: as given away, and on the screen.
    pub apart: Option<(f64, f64)>,
}

impl Picture {
    /// ms until it was seen.
    fn until(&self) -> Option<f64> {
        self.shown.map(|shown| 1e3 * (shown - self.given))
    }

    /// By how many ms the movement in it is too late, less than 0 for too early.
    fn off(&self) -> Option<f64> {
        self.apart.map(|(given, shown)| shown - given)
    }
}

/// Each picture is seen at the first change of the screen after it was given away; of several
/// before one change only the last is seen.
pub fn pictures(given: &[f64], shown: &[f64]) -> Vec<Picture> {
    let mut before: Option<(f64, f64)> = None;
    let mut found = Vec::with_capacity(given.len());
    for (number, &at) in given.iter().enumerate() {
        let next = given.get(number + 1).copied().unwrap_or(f64::INFINITY);
        let seen = shown.get(shown.partition_point(|&one| one <= at)).copied();
        let seen = seen.filter(|&one| one < next && one - at <= SOON);
        let apart = seen
            .zip(before)
            .map(|(seen, (given, shown))| (1e3 * (at - given), 1e3 * (seen - shown)));
        found.push(Picture { given: at, shown: seen, apart });
        before = seen.map(|seen| (at, seen)).or(before);
    }
    found
}

/// The lines that sum it up.
pub fn told(pictures: &[Picture], changes: usize) -> Vec<String> {
    let seen = pictures.iter().filter(|one| one.shown.is_some()).count();
    let many = pictures.len();
    let mut said =
        vec![format!("the screen changed {changes} times, {seen} of {many} pictures were seen")];
    let gaps = pictures.iter().filter_map(|one| one.apart.map(|two| two.1)).collect::<Vec<_>>();
    let until = pictures.iter().filter_map(Picture::until).collect::<Vec<_>>();
    let off = pictures.iter().filter_map(|one| one.off().map(f64::abs)).collect::<Vec<_>>();
    for (values, words) in [
        (gaps, "ms from one picture to the next, on the screen"),
        (until, "ms until a picture is on the screen"),
        (off, "ms that the movement in it is too early or too late"),
    ] {
        if let (Some(middle), Some(late), Some(most)) =
            (share(&values, 0.5), share(&values, 0.99), share(&values, 1.0))
        {
            said.push(format!(
                "  {words}: middle {middle:.1}, 1 of 100 over {late:.1}, most {most:.1}"
            ));
        }
    }
    said
}

/// How evenly the screen changed at these seconds: how many times came after another time than the
/// usual one, by more than half of it.
pub fn even(shown: &[f64]) -> String {
    let gaps = Seen::since(shown, f64::NEG_INFINITY).0;
    let (Some(usual), Some(most)) = (share(&gaps, 0.5), share(&gaps, 1.0)) else {
        return "nothing moved".into();
    };
    let others = gaps.iter().filter(|own| (**own - usual).abs() > 0.5 * usual).count();
    let part = 100.0 * others as f64 / gaps.len() as f64;
    let many = gaps.len();
    format!("usually {usual:.2} ms; {others} of {many} others ({part:.1} %), the longest {most:.1}")
}

/// All pictures as a table, an empty field for what is not known.
pub fn table(pictures: &[Picture]) -> String {
    let field = |value: Option<f64>| value.map_or(String::new(), |one| format!("{one:.6}"));
    let mut text = String::from("given,shown,until_ms,apart_ms,gap_ms,off_ms\n");
    for one in pictures {
        let (apart, gap) = (one.apart.map(|two| two.0), one.apart.map(|two| two.1));
        let _ = writeln!(
            text,
            "{:.6},{},{},{},{},{}",
            one.given,
            field(one.shown),
            field(one.until()),
            field(apart),
            field(gap),
            field(one.off())
        );
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_that_comes_late_is_counted() {
        let told = even(&[0.0, 0.01, 0.02, 0.04, 0.05]);
        assert_eq!(told, "usually 10.00 ms; 1 of 4 others (25.0 %), the longest 20.0");
        assert_eq!(even(&[1.0]), "nothing moved");
    }

    #[test]
    fn the_rate_is_that_of_the_time_and_the_worst_that_of_the_longest() {
        let mut times = (0..100).map(|at| f64::from(at) * 0.01).collect::<Vec<_>>();
        let even = Seen::since(&times, -1.0);
        assert!((even.rate() - 100.0).abs() < 0.01 && (even.worst() - 100.0).abs() < 0.01);
        times.push(1.19);
        times.push(1.39);
        let late = Seen::since(&times, -1.0);
        assert!((late.worst() - 5.0).abs() < 0.01 && late.rate() < 75.0);
        assert_eq!(Seen::since(&times, 5.0).rate(), 0.0);
        assert_eq!(Seen::since(&[], 0.0).worst(), 0.0);
    }

    #[test]
    fn of_two_pictures_before_one_change_the_last_is_seen() {
        let found = pictures(&[1.0, 1.004, 1.02, 9.0], &[0.9, 1.006, 1.031]);
        assert_eq!(found[0].shown, None);
        assert_eq!(found[1].shown, Some(1.006));
        assert_eq!(found[1].apart, None);
        let (given, shown) = found[2].apart.unwrap();
        assert!((given - 16.0).abs() < 1e-6 && (shown - 25.0).abs() < 1e-6);
        assert!((found[2].off().unwrap() - 9.0).abs() < 1e-6);
        assert_eq!(found[3].shown, None);
        assert!(told(&found, 3)[0].contains("2 of 4"));
        assert_eq!(table(&found).lines().count(), 5);
    }
}
