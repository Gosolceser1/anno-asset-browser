//! The build menu as the game lays it out: a row of icons for the tiers, under it what stands in
//! the one that is open, and of a chain its small graph, the raw goods at the left and the last
//! building at the right. The rows of `build_menu` are the source; where each thing goes is ours.
use super::build_menu::{Branch, What};
use super::chain::Counted;
use crate::system::Rect;

/// What the layout has to know of the window, in its pixels.
#[derive(Clone, Copy)]
pub struct Sizes {
    pub wide: i32,
    /// One icon with its frame, and the free space beside it.
    pub tile: i32,
    pub gap: i32,
    /// A line of text, and a button with text.
    pub line: i32,
    pub button: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Is {
    /// A way to look at the region: a button with its name; whether it is the open one.
    Way(usize, bool),
    /// The icon of that row; whether it is open.
    Icon(usize, bool),
    /// The name of what is under it.
    Name(String),
    /// The button that shows all of the open chain in the picture.
    Shows,
    /// What is said of the chain, with less weight.
    Note,
    /// That one of its switches.
    Switch(usize),
    /// On the icon of that row: which one of `Counted::many` it has.
    Many(usize),
    /// A piece of a line of the graph.
    Line,
}

pub struct Piece {
    pub place: Rect,
    pub is: Is,
}

/// The rows directly under that one.
fn under(all: &[Branch], at: usize) -> impl Iterator<Item = usize> {
    let ends = all[at].ends;
    let next = move |own: &usize| Some(all[*own].ends).filter(|own| *own < ends);
    std::iter::successors(Some(at + 1).filter(|own| *own < ends), next)
}

/// What is open, from the way to look at the region on: down to *stands*, or without it the first
/// tier, as the game begins.
fn path(all: &[Branch], stands: Option<usize>) -> Vec<usize> {
    let stands = stands.filter(|own| *own < all.len()).unwrap_or(0);
    let is_above = |own: &usize| (*own..all[*own].ends).contains(&stands);
    let mut own: Vec<usize> = (0..=stands).filter(is_above).collect();
    if let [way] = own[..] {
        let first = under(all, way).next();
        own.extend(first.filter(|own| all[*own].is == What::Category));
    }
    own
}

/// The chain whose graph is seen.
pub fn chain(all: &[Branch], stands: Option<usize>) -> Option<usize> {
    if all.is_empty() {
        return None;
    }
    path(all, stands).into_iter().find(|own| all[*own].is == What::Chain)
}

/// What the button says that shows the open chain.
pub const SHOWS: &str = "Show this chain on the ground";

struct Laid<'a> {
    all: &'a [Branch],
    sizes: Sizes,
    top: i32,
    pieces: Vec<Piece>,
}

impl Laid<'_> {
    fn puts(&mut self, place: Rect, is: Is) {
        self.pieces.push(Piece { place, is });
    }

    fn name(&mut self, own: &str) {
        let Sizes { wide, line, gap, .. } = self.sizes;
        self.top += gap;
        let place = Rect { left: 0, top: self.top, right: wide, bottom: self.top + line };
        self.puts(place, Is::Name(own.into()));
        self.top += line + gap;
    }

    fn ways(&mut self, open: usize, measures: impl Fn(&str) -> i32) {
        let Sizes { wide, gap, button, .. } = self.sizes;
        let all = self.all;
        let ways = (0..all.len()).filter(|own| all[*own].is == What::Title);
        let mut left = 0;
        for at in ways {
            let own = measures(&self.all[at].name).min(wide);
            if left > 0 && left + own > wide {
                left = 0;
                self.top += button + gap;
            }
            let (top, bottom) = (self.top, self.top + button);
            self.puts(Rect { left, top, right: left + own, bottom }, Is::Way(at, at == open));
            left += own + gap;
        }
        self.top += button + gap;
    }

    /// What is said of the chain, and its switches beside and below each other.
    fn says(&mut self, own: &Counted, [buttons, measures]: [&dyn Fn(&str) -> i32; 2]) {
        let Sizes { wide, line, gap, button, .. } = self.sizes;
        if own.note.is_empty() {
            return;
        }
        let (top, bottom) = (self.top, self.top + line);
        self.puts(Rect { left: 0, top, right: wide, bottom }, Is::Note);
        self.top = bottom + gap;
        let (mut left, high) = (0, line + 6);
        for (number, one) in own.switches.iter().enumerate() {
            // The box stands before the text.
            let own = (measures(one.name) + high).min(wide);
            if left > 0 && left + own > wide {
                left = 0;
                self.top += high + gap;
            }
            let (top, bottom) = (self.top, self.top + high);
            self.puts(Rect { left, top, right: left + own, bottom }, Is::Switch(number));
            left += own + 3 * gap;
        }
        if !own.switches.is_empty() {
            self.top += high + gap;
        }
        if own.shows.is_some() {
            let (top, bottom) = (self.top, self.top + button);
            let right = buttons(SHOWS).min(wide);
            self.puts(Rect { left: 0, top, right, bottom }, Is::Shows);
            self.top = bottom + gap;
        }
    }

    /// How many of each, in the lower right corner of its icon.
    fn counts(&mut self, own: &Counted, measures: impl Fn(&str) -> i32) {
        for number in 0..self.pieces.len() {
            let Is::Icon(at, _) = self.pieces[number].is else { continue };
            let place = self.pieces[number].place;
            if let Some(one) = own.many.iter().position(|own| own.0 == at) {
                let room = (place.right - place.left - 2, place.bottom - place.top - 2);
                let wide = (measures(&own.many[one].1) + 4).min(room.0);
                let (right, bottom) = (place.right - 1, place.bottom - 1);
                let top = bottom - self.sizes.line.min(room.1);
                self.puts(Rect { left: right - wide, top, right, bottom }, Is::Many(one));
            }
        }
    }

    /// The icons of what stands under that row, beside and below each other.
    fn icons(&mut self, of: usize, open: Option<usize>) {
        let Sizes { wide, tile, gap, .. } = self.sizes;
        let across = ((wide + gap) / (tile + gap)).max(1);
        let all: Vec<usize> = under(self.all, of).collect();
        for (number, &at) in all.iter().enumerate() {
            let (down, beside) = (number as i32 / across, number as i32 % across);
            let (left, top) = (beside * (tile + gap), self.top + down * (tile + gap));
            let place = Rect { left, top, right: left + tile, bottom: top + tile };
            self.puts(place, Is::Icon(at, open == Some(at)));
        }
        self.top += (all.len() as i32 + across - 1) / across * (tile + gap);
    }

    /// The graph of that step and of all who deliver to it; its own icon is at the right.
    fn graph(&mut self, last: usize, open: Option<usize>) {
        let Sizes { wide, tile, gap, .. } = self.sizes;
        let first = self.all[last].depth;
        let steps = last..self.all[last].ends;
        let many = steps.map(|own| self.all[own].depth - first).max().unwrap_or(0) as i32 + 1;
        // Long chains stand closer, and longer ones have smaller icons.
        let least = tile / 4;
        let tile = tile.min((wide - (many - 1) * least) / many).max(1);
        let room = if many > 1 { (wide - many * tile) / (many - 1) } else { 0 };
        let across = tile + room.min(tile * 3 / 4);
        let mut rows = 0;
        self.step(last, open, (many - 1) * across, (tile, across), &mut rows);
        self.top += rows * (tile + gap);
    }

    /// Where the middle of its icon is; *rows*: so many lines of the graph are taken.
    fn step(
        &mut self,
        at: usize,
        open: Option<usize>,
        left: i32,
        (tile, across): (i32, i32),
        rows: &mut i32,
    ) -> i32 {
        let from: Vec<usize> = under(self.all, at).collect();
        let mut middles = Vec::new();
        for own in &from {
            middles.push(self.step(*own, open, left - across, (tile, across), rows));
        }
        let middle = match (middles.first(), middles.last()) {
            (Some(first), Some(last)) => (first + last) / 2,
            _ => {
                *rows += 1;
                self.top + (*rows - 1) * (tile + self.sizes.gap) + tile / 2
            }
        };
        let top = middle - tile / 2;
        let place = Rect { left, top, right: left + tile, bottom: top + tile };
        self.puts(place, Is::Icon(at, open == Some(at)));
        if let (Some(&first), Some(&last)) = (middles.first(), middles.last()) {
            let (begins, thick) = (left - across + tile, 2);
            let bend = (begins + left) / 2;
            let flat = |left, right, middle| Rect {
                left,
                top: middle - thick / 2,
                right,
                bottom: middle - thick / 2 + thick,
            };
            for own in middles {
                self.puts(flat(begins, bend, own), Is::Line);
            }
            let (top, bottom) = (first - thick / 2, last - thick / 2 + thick);
            self.puts(Rect { left: bend, top, right: bend + thick, bottom }, Is::Line);
            self.puts(flat(bend, left, middle), Is::Line);
            // The head of the arrow.
            for back in 1..=(tile / 9).min((left - bend) / 2) {
                let x = left - back;
                let own = Rect { left: x, top: middle - back, right: x + 1, bottom: middle + back };
                self.puts(own, Is::Line);
            }
        }
        middle
    }
}

/// All pieces from the left upper corner on, and how high they are together. *stands*: the row that
/// was chosen last; *counted*: what is said of the open chain; *measures*: how wide a button with
/// that text is, and a text alone.
pub fn lay(
    all: &[Branch],
    stands: Option<usize>,
    sizes: Sizes,
    counted: &Counted,
    [measures, letters]: [&dyn Fn(&str) -> i32; 2],
) -> (Vec<Piece>, i32) {
    let mut laid = Laid { all, sizes, top: 0, pieces: Vec::new() };
    if all.is_empty() {
        return (laid.pieces, 0);
    }
    let path = path(all, stands);
    laid.ways(path[0], measures);
    for (deep, &at) in path.iter().enumerate() {
        let open = path.get(deep + 1).copied();
        match all[at].is {
            What::Title => laid.icons(at, open),
            What::Category => {
                laid.name(&all[at].name);
                laid.icons(at, open);
            }
            What::Chain => {
                laid.name(&all[at].name);
                laid.says(counted, [measures, letters]);
                let open = path.last().copied().filter(|own| *own != at);
                let steps: Vec<usize> = under(all, at).collect();
                let (last, help): (Vec<_>, Vec<_>) =
                    steps.into_iter().partition(|own| all[*own].is != What::Helper);
                last.into_iter().for_each(|own| laid.graph(own, open));
                laid.counts(counted, letters);
                if !help.is_empty() {
                    laid.name("Helps the chain");
                    help.into_iter().for_each(|own| laid.graph(own, open));
                }
                break;
            }
            What::Building | What::Helper => break,
        }
    }
    let high = laid.top;
    (laid.pieces, high)
}

#[cfg(test)]
mod tests {
    use super::super::build_menu::tests::small;
    use super::super::chain::{Adds, Switch};
    use super::*;

    const SIZES: Sizes = Sizes { wide: 200, tile: 40, gap: 4, line: 15, button: 24 };

    fn told(all: &[Branch], stands: Option<usize>) -> Vec<String> {
        let wide = |own: &str| own.len() as i32 * 8;
        let (pieces, _) = lay(all, stands, SIZES, &Counted::default(), [&wide; 2]);
        let of = |own: &Piece| match &own.is {
            Is::Way(at, is_open) | Is::Icon(at, is_open) => {
                Some(format!("{}{}", if *is_open { "*" } else { "" }, all[*at].name))
            }
            Is::Name(own) => Some(format!("[{own}]")),
            Is::Line | Is::Note | Is::Shows | Is::Switch(_) | Is::Many(_) => None,
        };
        pieces.iter().filter_map(of).collect()
    }

    fn at(all: &[Branch], name: &str) -> usize {
        all.iter().position(|own| own.name == name).unwrap()
    }

    #[test]
    fn it_begins_with_the_first_tier() {
        let all = small();
        let own = ["*By tier", "*Farmers", "[Farmers]", "Road", "Bread", "Harbour"];
        assert_eq!(told(&all, None), own);
        assert_eq!(told(&all, Some(0)), own);
        assert_eq!(told(&all, Some(99)), own);
        assert!(told(&[], None).is_empty());
    }

    #[test]
    fn what_is_chosen_stays_open_with_all_above_it() {
        let all = small();
        let own = told(&all, Some(at(&all, "Pier")));
        assert_eq!(own[5..], ["*Harbour", "[Harbour]", "*Pier"]);
        let own = told(&all, Some(at(&all, "Mill")));
        let chain = ["[Bread]", "Farm", "*Mill", "Bakery", "[Helps the chain]", "Silo"];
        assert_eq!(own[4..][..1], ["*Bread"]);
        assert_eq!(own[6..], chain);
    }

    #[test]
    fn a_chain_goes_from_left_to_right_and_has_room() {
        let all = small();
        for wide in [200, 90, 700] {
            let sizes = Sizes { wide, ..SIZES };
            let adds = |adds, name| Switch { adds, name, is_on: false, hint: String::new() };
            let counted = Counted {
                note: "How many".into(),
                switches: vec![adds(Adds::Module, "Barn"), adds(Adds::Power, "Power")],
                many: vec![(at(&all, "Mill"), "0.5".into(), String::new())],
                shows: Some(1),
                ..Counted::default()
            };
            assert_eq!(chain(&all, Some(at(&all, "Mill"))), Some(at(&all, "Bread")));
            let stands = Some(at(&all, "Bread"));
            let (pieces, high) = lay(&all, stands, sizes, &counted, [&|_| 50; 2]);
            let of = |is: Is| pieces.iter().find(|own| own.is == is).unwrap().place;
            let (note, first, second) = (of(Is::Note), of(Is::Switch(0)), of(Is::Switch(1)));
            assert!(note.bottom <= first.top);
            assert!(first.right <= second.left || first.bottom <= second.top);
            let place = |name: &str| {
                let is_it =
                    |own: &&Piece| matches!(own.is, Is::Icon(at, _) if all[at].name == name);
                pieces.iter().find(is_it).unwrap().place
            };
            let [farm, mill, bakery] = ["Farm", "Mill", "Bakery"].map(place);
            let many = of(Is::Many(0));
            assert!(many.left >= mill.left && many.right <= mill.right);
            assert!(many.top >= mill.top && many.bottom <= mill.bottom);
            let shows = of(Is::Shows);
            assert!(second.bottom <= shows.top && shows.bottom <= farm.top);
            assert!(farm.right < mill.left && mill.right < bakery.left);
            assert!(farm.top == mill.top && mill.top == bakery.top);
            assert!(place("Silo").top > bakery.bottom);
            for own in &pieces {
                assert!(own.place.left >= 0 && own.place.right <= wide, "{:?}", own.is);
                assert!(own.place.top >= 0 && own.place.bottom <= high, "{:?}", own.is);
            }
        }
    }

    #[test]
    fn two_who_deliver_stand_below_each_other() {
        let of = |depth, ends, name: &str, is| Branch {
            depth,
            ends,
            name: name.into(),
            is,
            ..Branch::default()
        };
        let all = [
            of(0, 5, "By tier", What::Title),
            of(1, 5, "Sails", What::Chain),
            of(2, 5, "Sailmaker", What::Building),
            of(3, 4, "Sheep", What::Building),
            of(3, 5, "Hemp", What::Building),
        ];
        let (pieces, _) = lay(&all, Some(1), SIZES, &Counted::default(), [&|_| 50; 2]);
        let place =
            |own: usize| pieces.iter().rfind(|of| of.is == Is::Icon(own, false)).unwrap().place;
        let [last, sheep, hemp] = [2, 3, 4].map(place);
        assert_eq!((sheep.left, sheep.bottom < hemp.top), (hemp.left, true));
        assert_eq!(last.top, (sheep.top + hemp.top) / 2);
    }
}
