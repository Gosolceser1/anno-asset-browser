//! How the window looks: the colours of its three themes (THEMES in app/anno_rda_gui.py), its
//! letters, and the sizes that come from them. Paddings are the same pixels on every screen, as in
//! the Python window; only the letters and the least height of a button grow with the scale.
use std::ptr::null_mut;

use crate::system::*;

/// A colour as the web writes it, in the order that Windows wants.
pub(super) const fn rgb(color: u32) -> u32 {
    (color & 0xFF) << 16 | color & 0xFF00 | color >> 16
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    pub title: &'static str,
    pub back: u32,
    pub bar: u32,
    pub panel: u32,
    pub button: u32,
    pub field: u32,
    pub text: u32,
    pub soft: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub accent_near: u32,
    pub chosen: u32,
    pub line: u32,
    pub near: u32,
    pub off_back: u32,
    pub off: u32,
    /// The rows of the list: of a section its letters and what is behind them, one with a name
    /// from the game, a file under it, and a file that the game's data does not name.
    pub section: [u32; 2],
    pub named: u32,
    pub member: u32,
    pub plain: u32,
    /// Something is wrong.
    pub warns: u32,
    pub fails: u32,
    /// All is well.
    pub fine: u32,
}

pub const THEMES: [Theme; 3] = [
    Theme {
        name: "dark",
        title: "Dark",
        back: rgb(0x1c2026),
        bar: rgb(0x222427),
        panel: rgb(0x242930),
        button: rgb(0x2b3038),
        field: rgb(0x171c23),
        text: rgb(0xdce2e9),
        soft: rgb(0xa4aebc),
        accent: rgb(0x2f6198),
        on_accent: rgb(0xffffff),
        accent_near: rgb(0x3a72ae),
        chosen: rgb(0x304d6c),
        line: rgb(0x373e48),
        near: rgb(0x41454d),
        off_back: rgb(0x1e2329),
        off: rgb(0x747e8c),
        section: [rgb(0xb9c4d0), rgb(0x1f262e)],
        named: rgb(0xe6edf3),
        member: rgb(0x7fb2d9),
        plain: rgb(0x8b96a3),
        warns: rgb(0xd8a45c),
        fails: rgb(0xe07070),
        fine: rgb(0x5fb978),
    },
    Theme {
        name: "light",
        title: "Light",
        back: rgb(0xe9ecf0),
        bar: rgb(0xe4e7eb),
        panel: rgb(0xf6f7f9),
        button: rgb(0xe1e5ea),
        field: rgb(0xffffff),
        text: rgb(0x1d2228),
        soft: rgb(0x56606d),
        accent: rgb(0x2563a8),
        on_accent: rgb(0xffffff),
        accent_near: rgb(0x2f70b8),
        chosen: rgb(0xcadff6),
        line: rgb(0xc9cfd7),
        near: rgb(0xdde3ea),
        off_back: rgb(0xeef1f5),
        off: rgb(0x8a94a0),
        section: [rgb(0x44505d), rgb(0xeef1f5)],
        named: rgb(0x1d2228),
        member: rgb(0x1f5c99),
        plain: rgb(0x5e6977),
        warns: rgb(0x8c580d),
        fails: rgb(0xb83232),
        fine: rgb(0x1e7a3d),
    },
    Theme {
        name: "contrast",
        title: "High contrast",
        back: rgb(0x000000),
        bar: rgb(0x0b0b0b),
        panel: rgb(0x0b0b0b),
        button: rgb(0x161616),
        field: rgb(0x000000),
        text: rgb(0xffffff),
        soft: rgb(0xe6e6e6),
        accent: rgb(0xffbf00),
        on_accent: rgb(0x000000),
        accent_near: rgb(0xffd24d),
        chosen: rgb(0x806000),
        line: rgb(0x666666),
        near: rgb(0x222222),
        off_back: rgb(0x111111),
        off: rgb(0x888888),
        section: [rgb(0xffbf00), rgb(0x1a1a1a)],
        named: rgb(0xffffff),
        member: rgb(0x66ccff),
        plain: rgb(0xcccccc),
        warns: rgb(0xffbf00),
        fails: rgb(0xff5f5f),
        fine: rgb(0x5fff87),
    },
];

/// *share* of the colour *other* in the colour *one*.
pub fn blend(one: u32, other: u32, share: f32) -> u32 {
    [0, 8, 16].into_iter().fold(0, |found, shift| {
        let [a, b] = [one, other].map(|own| (own >> shift & 0xFF) as f32);
        found | ((a + (b - a) * share).round() as u32) << shift
    })
}

/// Which letters.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Font {
    Usual,
    /// The name of the object, and that of a card.
    Bold,
    Heading,
    /// The title of the start page.
    Title,
    /// The usual ones, underlined.
    Link,
    /// What is typed into the box of Ctrl+K.
    Large,
    /// The card in the picture.
    Card,
    /// Signs such as that of a pause: the usual letters have a coloured one for it.
    Sign,
    /// All letters equally wide.
    Fixed,
    /// What the card does, underlined.
    CardLink,
}

const FONTS: [(Font, f64, i32, &str); 10] = [
    (Font::Usual, 9.0, 400, "Segoe UI"),
    (Font::Bold, 10.0, 700, "Segoe UI"),
    (Font::Heading, 9.0, 700, "Segoe UI"),
    (Font::Title, 11.0, 700, "Segoe UI"),
    (Font::Link, 9.0, 400, "Segoe UI"),
    (Font::Large, 12.0, 400, "Segoe UI"),
    (Font::Card, 10.0, 400, "Segoe UI"),
    (Font::Sign, 9.0, 400, "Segoe UI Symbol"),
    (Font::Fixed, 9.0, 400, "Consolas"),
    (Font::CardLink, 10.0, 400, "Segoe UI"),
];
const LARGER: f64 = 1.18;
const LEAST_HIGH: i32 = 24; // of a button at 100 %: WCAG 2.2 (2.5.8)

/// The letters, and the sizes that come from them.
pub struct Letters {
    fonts: [Pointer; FONTS.len()],
    /// How high a line of text is.
    pub line: i32,
    /// How high a button is.
    pub high: i32,
    dpi: i32,
    /// How much larger the letters are than usual.
    share: f64,
    /// A device to measure with.
    device: Pointer,
}

impl Letters {
    pub fn new(dpi: i32, is_larger: bool) -> Self {
        let share = if is_larger { LARGER } else { 1.0 };
        let fonts = FONTS.map(|(font, points, weight, name)| {
            let line = u32::from(matches!(font, Font::Link | Font::CardLink));
            let high = -((points * share).round() * f64::from(dpi) / 72.0).round() as i32;
            let name = wide(name);
            // SAFETY: the name ends with a 0 and lives through the call.
            unsafe { CreateFontW(high, 0, 0, 0, weight, 0, line, 0, 1, 0, 0, 5, 0, name.as_ptr()) }
        });
        let device = CreateCompatibleDC(null_mut());
        let mut own = Self { fonts, line: 0, high: 0, dpi, share, device };
        own.line = own.size("A", Font::Usual).1;
        own.high = (own.line + 8).max(LEAST_HIGH * dpi / 96 + 1);
        own
    }

    pub fn font(&self, font: Font) -> Pointer {
        self.fonts[font as usize]
    }

    fn size(&self, text: &str, font: Font) -> (i32, i32) {
        let (letters, mut size) = (wide(text), Point::default());
        // SAFETY: the call reads as many letters as it is told, all but the 0 at the end, and
        // writes one SIZE.
        unsafe {
            SelectObject(self.device, self.font(font));
            let many = letters.len() as i32 - 1;
            GetTextExtentPoint32W(self.device, letters.as_ptr(), many, &mut size);
        }
        (size.x, size.y)
    }

    pub fn wide(&self, text: &str, font: Font) -> i32 {
        self.size(text, font).0
    }

    /// The height of a line in that font.
    pub fn line_of(&self, font: Font) -> i32 {
        self.size("A", font).1
    }

    /// Pixels at 100 %, on this screen.
    pub fn scaled(&self, pixels: i32) -> i32 {
        pixels * self.dpi / 96
    }

    /// How large the letters of that font are, in points.
    pub fn points_of(&self, font: Font) -> i32 {
        (FONTS[font as usize].1 * self.share).round() as i32
    }

    /// So many points in pixels.
    pub fn points(&self, points: f32) -> i32 {
        (points * self.dpi as f32 / 72.0).round() as i32
    }

    /// `cut`, with "…" in the middle: names differ at their end.
    pub fn cut_middle(&self, text: &str, room: i32) -> String {
        let letters: Vec<char> = text.chars().collect();
        let short = |many: usize| -> String {
            let (first, last) = (many.div_ceil(2), many / 2);
            letters[..first].iter().chain(&['…']).chain(&letters[letters.len() - last..]).collect()
        };
        if self.wide(text, Font::Usual) <= room {
            return text.into();
        }
        let own = (0..letters.len()).rev().map(short);
        own.into_iter().find(|own| self.wide(own, Font::Usual) <= room).unwrap_or_default()
    }

    /// *text*, with "…" where it does not fit into so many pixels.
    pub fn cut(&self, text: &str, room: i32) -> String {
        self.cut_in(text, room, Font::Usual)
    }

    /// The same in that font.
    pub fn cut_in(&self, text: &str, room: i32, font: Font) -> String {
        if self.wide(text, font) <= room {
            return text.into();
        }
        let letters: Vec<char> = text.chars().collect();
        let short = |many: usize| -> String { letters[..many].iter().chain(&['…']).collect() };
        // The longest that fits; without a letter it is taken as it is.
        let (mut fits, mut over) = (0, letters.len());
        while over - fits > 1 {
            let many = (fits + over) / 2;
            if self.wide(&short(many), font) <= room {
                fits = many;
            } else {
                over = many;
            }
        }
        short(fits)
    }

    /// The same letters once more: each window has its own.
    pub fn again(&self) -> Self {
        Self::new(self.dpi, self.share > 1.0)
    }

    /// The lines of *text* that are at most so wide.
    pub fn lines(&self, text: &str, room: i32) -> Vec<String> {
        self.lines_in(text, room, Font::Usual)
    }

    /// The same in that font. A line that ends in *text* ends here too.
    pub fn lines_in(&self, text: &str, room: i32, font: Font) -> Vec<String> {
        text.lines().flat_map(|own| self.wrapped(own, room, font)).collect()
    }

    fn wrapped(&self, text: &str, room: i32, font: Font) -> Vec<String> {
        let has_room = |own: &str| self.wide(own, font) <= room;
        let mut found: Vec<String> = Vec::new();
        for word in text.split_whitespace() {
            let longer = found.last().map(|own| format!("{own} {word}"));
            match longer.filter(|own| has_room(own)) {
                Some(longer) => *found.last_mut().expect("it has one") = longer,
                None => found.extend(cut(word, has_room)),
            }
        }
        found
    }
}

/// A *word* that has no room in a line, in pieces that have: Chinese and Japanese are written without spaces. No piece
/// begins with a comma or a full stop.
fn cut(word: &str, has_room: impl Fn(&str) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    let mut line = String::new();
    for letter in word.chars() {
        line.push(letter);
        if has_room(&line) {
            continue;
        }
        line.pop();
        let mut next = String::from(letter);
        if !letter.is_alphanumeric()
            && line.chars().nth(1).is_some()
            && let Some(before) = line.pop()
        {
            next.insert(0, before);
        }
        if !line.is_empty() {
            found.push(line);
        }
        line = next;
    }
    if !line.is_empty() {
        found.push(line);
    }
    found
}

impl Drop for Letters {
    fn drop(&mut self) {
        DeleteDC(self.device); // it holds one of the fonts
        for own in self.fonts {
            DeleteObject(own);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonts_stand_in_their_order() {
        for (at, own) in FONTS.iter().enumerate() {
            assert_eq!(own.0 as usize, at);
        }
    }

    #[test]
    fn a_word_without_room_is_cut() {
        let cut_at = |word: &str, most: usize| cut(word, |own| own.chars().count() <= most);
        assert_eq!(cut_at("Theatre", 9), ["Theatre"]);
        assert_eq!(cut_at("每一座城市都需要", 3), ["每一座", "城市都", "需要"]);
        assert_eq!(cut_at("每一座，城市。", 3), ["每一", "座，城", "市。"]);
        assert_eq!(cut_at("abc", 0), ["a", "b", "c"]); // no room at all: it still ends
        assert!(cut_at("", 3).is_empty());
    }

    #[test]
    fn colours_are_turned_and_mixed() {
        assert_eq!(rgb(0x12_34_56), 0x56_34_12);
        assert_eq!(blend(0x00_00_00, 0xFF_80_10, 0.5), 0x80_40_08);
    }

    #[test]
    fn a_long_text_is_cut_and_wrapped_to_its_room() {
        let own = Letters::new(144, false);
        assert_eq!(own.high, 37); // as in the Python window at 150 %
        let room = own.wide("Heavy Wea…", Font::Usual);
        assert_eq!(own.cut("Heavy Weapons Factory", room), "Heavy Wea…");
        let lines = own.lines("Heavy Weapons Factory", own.wide("Heavy Weapons", Font::Usual));
        assert_eq!(lines, ["Heavy Weapons", "Factory"]);
    }
}
