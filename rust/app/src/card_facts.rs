//! What the card says of an object besides what the game says: its .ifo (the build area, the box
//! the game keeps it in, the points for fire, damage or walkers), the files that go with its .cfg,
//! its sequences and effects. app/ifo_facts.py, app/object_files.py, `build_area` of
//! app/part_facts.py.
use anno_files::cfg::Node;
use anno_files::game::Game;
use anno_files::markers::{BUILDS, Marker, Markers};
use anno_files::sequence::Sequences;

use crate::naming::clicked::Fact;

const BOX: &str = "BoundingBox";
const POINT: &str = "Dummy";
const MOST_KINDS: usize = 3; // of points named in the line; a click copies them all
const LEAST_OUT: f64 = 0.05; // tiles: less than this out of the box is not worth a word
const BESIDE: [&str; 4] = [".ifo", ".fc", ".cf7", ".bfg"];
const MOST_NUMBERS: usize = 4; // named in the line; a click copies them all

/// The lines for the sections "Model" and "Files".
#[derive(Clone, Debug, Default)]
pub struct CardFacts {
    pub shape: Vec<Fact>,
    pub files: Vec<Fact>,
}

/// *value* with so many digits that count, without zeros at its end.
fn rounded(value: f64, digits: i32) -> String {
    let before = if value == 0.0 { 1 } else { value.abs().log10().floor() as i32 + 1 };
    let text = format!("{:.*}", (digits - before).max(0) as usize, value);
    let is_whole = !text.contains('.');
    let text = if is_whole { &text } else { text.trim_end_matches('0').trim_end_matches('.') };
    if text == "-0" { "0".into() } else { text.into() }
}

/// The ground that a building takes: around all that keeps others from building there.
fn area(own: &Markers) -> Option<Fact> {
    let across = |axis: usize| {
        let along = || own.of_kind(BUILDS).flatten().map(|own| own[axis]);
        let (low, high) = (along().reduce(f64::min)?, along().reduce(f64::max)?);
        Some(rounded(high - low, 4))
    };
    let text = format!("{} × {} tiles", across(0)?, across(1)?);
    Some(Fact { label: "Build area", text, copies: own.path.clone() })
}

/// The box of the .ifo, and whether the model with those *ends* stays in it. *side*: -1 where
/// the view shows x turned round.
fn bounds(own: &Marker, ends: [[f64; 3]; 2], side: f64) -> Fact {
    let [wide, high, deep] = own.half.map(|half| rounded(2.0 * half, 3));
    let mut text = format!("{wide} × {deep}, {high} high");
    if own.turn[..3] == [0.0; 3] {
        let out = (0..3).map(|axis| {
            let middle = if axis == 0 { side * own.place[0] } else { own.place[axis] };
            let [low, high] = [ends[0][axis], ends[1][axis]];
            (middle - own.half[axis] - low).max(high - middle - own.half[axis])
        });
        let out = out.fold(f64::NEG_INFINITY, f64::max);
        text += &if out > LEAST_OUT {
            format!("; the model is {} outside", rounded(out, 2))
        } else {
            "; the model fits".into()
        };
    }
    Fact::new("Bounding box", text)
}

/// "FireDummy_103" is a "fire", "transporter_spawn" a "transporter spawn".
fn kind_of(name: &str) -> String {
    let without = name.trim_end_matches(|own: char| own.is_ascii_digit());
    let is_numbered = without.len() < name.len();
    let blank = |own: char| own == '_' || own.is_whitespace();
    let mut rest = if is_numbered { without.trim_end_matches(blank) } else { name };
    let mut short = String::new();
    while let Some(at) = rest.to_ascii_lowercase().find("dummy") {
        let (before, behind) = (&rest[..at], &rest[at + "dummy".len()..]);
        short += before.strip_suffix('_').unwrap_or(before);
        short.push(' ');
        rest = behind.strip_prefix('_').unwrap_or(behind);
    }
    short += rest;
    let mut found = String::new();
    let mut last = ' ';
    for letter in short.chars() {
        if last.is_ascii_lowercase() && letter.is_ascii_uppercase() {
            found.push(' ');
        }
        found.push(if letter == '_' { ' ' } else { letter });
        last = letter;
    }
    let found = found.trim().to_lowercase();
    if found.is_empty() { name.into() } else { found }
}

/// "4 fire, 3 damage impact, 3 riot and 9 more".
fn points(own: &Markers) -> Option<Fact> {
    let points: Vec<&Marker> = own.boxes.iter().filter(|own| own.kind == POINT).collect();
    let mut kinds: Vec<(usize, String)> = Vec::new();
    for own in &points {
        let kind = kind_of(&own.name);
        match kinds.iter_mut().find(|own| own.1 == kind) {
            Some(known) => known.0 += 1,
            None => kinds.push((1, kind)),
        }
    }
    kinds.sort_by_key(|own| std::cmp::Reverse(own.0));
    let shown = kinds.iter().take(MOST_KINDS).map(|(many, name)| format!("{many} {name}"));
    let mut text = shown.collect::<Vec<_>>().join(", ");
    let more: usize = kinds.iter().skip(MOST_KINDS).map(|own| own.0).sum();
    if more > 0 {
        text += &format!(" and {more} more");
    }
    let line = |own: &&Marker| {
        let [x, y, z] = own.place.map(|own| rounded(own, 6));
        format!("{}\t{x}, {y}, {z}", own.name)
    };
    let copies = points.iter().map(line).collect::<Vec<_>>().join("\n");
    (!points.is_empty()).then_some(Fact { label: "Points in .ifo", text, copies })
}

/// Each once, in the order in which it comes first.
fn once(all: impl Iterator<Item = String>) -> Vec<String> {
    all.fold(Vec::new(), |mut found, own| {
        if !found.contains(&own) {
            found.push(own);
        }
        found
    })
}

/// The effects that are named in *node*, however deep.
fn effects(node: &Node, found: &mut Vec<String>) {
    for own in &node.children {
        if own.name == "filename" && own.text.to_ascii_lowercase().ends_with(".rdp") {
            found.push(own.text.trim().replace('\\', "/"));
        }
        effects(own, found);
    }
}

fn first_of(all: &[String], shown: usize, name: impl Fn(&String) -> String) -> String {
    let own = all.iter().take(shown).map(name).collect::<Vec<_>>().join(", ");
    let more = all.len().saturating_sub(shown);
    if more > 0 { format!("{own} and {more} more") } else { own }
}

/// What goes with the *cfg*, as a modder has to copy it too.
fn files(cfg: &str, game: &Game) -> Vec<Fact> {
    // Anno 117 has the .cfg twice, with its other files beside the one or the other.
    let source = cfg.strip_prefix("shared/").map(|own| format!("data/{own}"));
    let source = source.filter(|own| game.has(own));
    let names = [Some(cfg.to_owned()), source, Some(game.loaded_cfg(cfg))];
    let names = once(names.into_iter().flatten());
    let stems: Vec<_> = names.iter().filter_map(|own| own.strip_suffix(".cfg")).collect();
    let beside = BESIDE.iter().flat_map(|ending| {
        stems.iter().map(move |stem| (format!("{stem}{ending}"), (*ending).to_owned()))
    });
    let (beside, endings): (Vec<_>, Vec<_>) = beside.filter(|own| game.has(&own.0)).unzip();
    let root = game.bytes(cfg).unwrap_or_default();
    let root = Node::read(&String::from_utf8_lossy(&root));
    let numbers = once(Sequences::read(&root).all.iter().map(|own| own.id.to_string()));
    let mut played = Vec::new();
    effects(&root, &mut played);
    let played = once(played.into_iter());
    let all = std::iter::once(cfg.to_owned()).chain(beside).collect::<Vec<_>>();
    let base = |own: &String| own.rsplit('/').next().unwrap_or(own).to_owned();
    let found = [
        ("Goes with", once(endings.into_iter()).join(", "), all),
        ("Sequences", first_of(&numbers, MOST_NUMBERS, String::clone), numbers),
        ("Effects", first_of(&played, 1, base), played),
    ];
    let line =
        |(label, text, all): (_, _, Vec<String>)| Fact { label, text, copies: all.join("\n") };
    found.into_iter().map(line).filter(|own: &Fact| !own.text.is_empty()).collect()
}

impl CardFacts {
    /// Of the object in *cfg*, whose model has those *ends*.
    pub fn of(
        cfg: &str,
        markers: &Markers,
        ends: [[f64; 3]; 2],
        mirrored: bool,
        game: &Game,
    ) -> Self {
        let side = if mirrored { -1.0 } else { 1.0 };
        let kept = markers.boxes.iter().find(|own| own.kind == BOX);
        let kept = kept.map(|own| bounds(own, ends, side));
        let shape = [area(markers), kept, points(markers)].into_iter().flatten().collect();
        Self { shape, files: files(&cfg.to_lowercase(), game) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marker(kind: &'static str, name: &str) -> Marker {
        let (place, half) = ([1.0, 2.0, 0.0], [2.0, 2.0, 1.5]);
        Marker { kind, name: name.into(), place, turn: [0.0, 0.0, 0.0, 1.0], half }
    }

    #[test]
    fn numbers_have_the_digits_that_count() {
        let own = [(12.0, 3), (12.34, 3), (0.12345, 2), (0.0, 3), (1234.5, 3)];
        assert_eq!(own.map(|own| rounded(own.0, own.1)), ["12", "12.3", "0.12", "0", "1234"]);
    }

    #[test]
    fn points_are_counted_by_their_kind() {
        let names =
            ["FireDummy_103", "transporter_spawn", "FireDummy_2", "dummy_7", "DamageImpact1"];
        let kinds = names.map(kind_of);
        assert_eq!(kinds, ["fire", "transporter spawn", "fire", "dummy_7", "damage impact"]);
        let boxes = names.map(|own| marker(POINT, own)).to_vec();
        let own = points(&Markers { boxes, ..Markers::default() }).unwrap();
        assert_eq!(own.text, "2 fire, 1 transporter spawn, 1 dummy_7 and 1 more");
        assert!(own.copies.starts_with("FireDummy_103\t1, 2, 0\n"));
    }

    #[test]
    fn the_box_is_compared_with_the_model() {
        let own = marker(BOX, "");
        let ends = [[-3.0, 0.0, -1.5], [1.0, 4.0, 1.5]];
        assert_eq!(bounds(&own, ends, -1.0).text, "4 × 3, 4 high; the model fits");
        let more = [ends[0], [1.0, 4.5, 1.5]];
        assert!(bounds(&own, more, -1.0).text.ends_with("the model is 0.5 outside"));
    }

    #[test]
    fn the_area_is_around_all_outlines() {
        let outlines =
            vec![(BUILDS, vec![[0.0, 0.0], [2.0, 1.0]]), (BUILDS, vec![[-1.0, 0.5], [0.0, 3.0]])];
        let own = Markers { outlines, ..Markers::default() };
        assert_eq!(area(&own).unwrap().text, "3 × 3 tiles");
        assert!(area(&Markers::default()).is_none());
    }
}
