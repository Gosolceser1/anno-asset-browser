//! Where all stands on the pages that have no picture: the start page and Tools, as the Python
//! window has them (_show_message in app/anno_asset_browser.py and _build_tools_tab in
//! app/anno_rda_gui.py). The Extract page: extract_page.rs.
use std::rc::Rc;

use super::bars::Line;
use super::blender::Programs;
use super::checks::Task;
use super::does::Does;
use super::extract::Act;
use super::fields::Field;
use super::icons::Icon;
use super::look::{Font, Letters, Theme};
use super::part::{AROUND_TILE, Kind, Part, Side, inner};
use crate::blender::TOOLS;
use crate::journal::Log;
use crate::system::Rect;

/// What the pages have in common.
pub struct Page<'a> {
    pub parts: &'a mut Vec<Part>,
    pub letters: &'a Letters,
    pub theme: &'a Theme,
}

pub const TILE: [i32; 2] = [144, 90]; // the picture of a tile at 100 %
pub const TILE_ICON: i32 = 48;
pub const TILES: usize = 4;
/// A title, and what stands under it: a name, its picture and what a click does.
pub type Row = (String, Vec<(String, Option<Rc<Icon>>, Does)>);

const CLEAR: &str = "Clear";
const WRAP: i32 = 560;
const BAR: i32 = 280; // how wide the bar of what is read is, at 100 %

// Measure the same padded widths that Line::put will use, including the gaps.
fn button_rows<const N: usize>(room: i32, mut used: i32, widths: [i32; N]) -> [i32; N] {
    let mut row = 0;
    widths.map(|width| {
        if used > 0 && used + width > room {
            row += 1;
            used = 0;
        }
        used += width + 5;
        row
    })
}
/// A line of a card: a name, what it does, the button for it, and what that does.
type Tool = (&'static str, &'static str, &'static str, Task);
/// A button that is only there with "More tools".
type More = (&'static str, Task);
const CHECKS: [Tool; 4] = [
    ("Game files", "Check for unreadable archives.", "Verify", Task::Game),
    ("Patch changes", "Save a visual HTML report.", "Report…", Task::Patched),
    ("Extracted files", "Compare with installed files.", "Verify…", Task::Folder),
    ("Extracted folders", "Compare folder contents.", "Compare…", Task::Folders),
];
const REPAIRS: [Tool; 2] = [
    ("App diagnostics", "Check tools, games, 3D and sound.", "Run", Task::Program),
    ("Diagnostic report", "Save app settings and activity.", "Save", Task::Report),
];
const MORE_CHECKS: [More; 4] = [
    ("Missing Blender files…", Task::Named),
    ("Audit descriptors", Task::Budget),
    ("Write checksums…", Task::WritesSums),
    ("Verify checksums…", Task::VerifiesSums),
];
const MORE_REPAIRS: [More; 5] = [
    ("Open debug log", Task::Opens(Log::Everything)),
    ("Open last asset log", Task::Opens(Log::LastObject)),
    ("Open reports folder", Task::ReportsFolder),
    ("Open cache folder", Task::CacheFolder),
    ("Clear caches", Task::ClearsCaches),
];

fn look(own: Task) -> Option<Does> {
    Some(Does::Extract(Act::Looks(own)))
}

/// How the page Tools stands.
pub struct Tools {
    pub has_more: bool,
    pub tries_files: bool,
    /// A job runs: another one cannot begin.
    pub is_busy: bool,
    pub usual: [&'static str; 3],
    pub programs: Programs,
}

impl Tools {
    /// What the button for *own* does; None: nothing now.
    fn does(&self, own: Task) -> Option<Does> {
        match own {
            // "Diagnostics" is there during a job too: then one wants to see the log.
            own if own.is_free() => look(own),
            _ if self.is_busy => None,
            own => look(own),
        }
    }
}

impl Page<'_> {
    pub(super) fn add(&mut self, place: Rect, kind: Kind, text: &str, does: Option<Does>) {
        self.parts.push(Part::new(place, kind, text, does));
    }

    pub(super) fn label(&mut self, place: Rect, font: Font, color: u32, text: &str) {
        self.add(place, Kind::Label(font, color, Side::Left), text, None);
    }

    pub(super) fn line(&mut self, left: i32, right: i32, top: i32) -> Line<'_> {
        Line { parts: self.parts, letters: self.letters, left, right, top }
    }

    /// The page before anything is open: a title, what to do, the one button for that or several
    /// choices under each other, and what was open lately. Where it ends.
    pub fn start(
        &mut self,
        whole: Rect,
        (title, detail): (&str, &str),
        buttons: &[(Kind, String, Does)],
        rows: &[Row],
    ) -> i32 {
        let (letters, theme) = (self.letters, self.theme);
        let lines = letters.lines(detail, letters.scaled(WRAP));
        let (heading, line) = (letters.line_of(Font::Title), letters.line);
        let [across, down] = TILE.map(|own| letters.scaled(own) + 2 * AROUND_TILE);
        let down = down + line + 4;
        let mut high = 24 + heading + 6 + lines.len() as i32 * line;
        if !buttons.is_empty() {
            high += 12 + buttons.len() as i32 * (letters.high + 2);
        }
        if !rows.is_empty() {
            high += 18 + rows.len() as i32 * (8 + line + 4 + down);
        }
        let mut top = ((whole.top + whole.bottom - high) / 2 + 12).max(whole.top);
        let centered = |font, color| Kind::Label(font, color, Side::Middle);
        self.add(
            Rect { top, bottom: top + heading, ..whole },
            centered(Font::Title, theme.text),
            title,
            None,
        );
        top += heading + 6;
        for own in lines {
            let place = Rect { top, bottom: top + line, ..whole };
            self.add(place, centered(Font::Usual, theme.soft), &own, None);
            top += line;
        }
        let middle = (whole.left + whole.right) / 2;
        let wide = buttons.iter().map(|own| letters.wide(&own.1, Font::Usual) + 20).max();
        top += if buttons.is_empty() { 0 } else { 12 };
        for (kind, text, does) in buttons {
            let left = middle - wide.unwrap_or(0) / 2;
            let right = left + wide.unwrap_or(0);
            let place = Rect { left, top, right, bottom: top + letters.high };
            self.add(place, *kind, text, Some(*does));
            top += letters.high + 2;
        }
        let most = rows.iter().map(|own| own.1.len()).max().unwrap_or(0);
        let left = middle - most as i32 * (across + 8) / 2;
        top += 18;
        for (title, tiles) in rows {
            top += 8;
            let place = Rect { left, top, right: whole.right, bottom: top + line };
            self.label(place, Font::Usual, theme.soft, title);
            if tiles.iter().any(|own| matches!(own.2, Does::Recent(_))) {
                let left = left + letters.wide(title, Font::Usual) + 12;
                let up = top - (letters.high - line) / 2;
                let right = left + letters.wide(CLEAR, Font::Usual) + 20;
                let place = Rect { left, top: up, right, bottom: up + letters.high };
                let clear = Part::new(place, Kind::Button, CLEAR, Some(Does::ClearRecent));
                self.parts.push(clear.hinted("Clear history and keep favorites"));
            }
            top += line + 4;
            let mut left = left;
            for (name, icon, does) in tiles {
                let place = Rect { left, top, right: left + across, bottom: top + down };
                let short = letters.cut_middle(name, across - 2 * AROUND_TILE);
                let mut own = Part::new(place, Kind::Tile, short.as_str(), Some(*does));
                own.icon.clone_from(icon);
                own.hint = (short != *name).then(|| name.as_str().into());
                self.parts.push(own);
                left += across + 8;
            }
            top += down;
        }
        top
    }

    /// The page while an object is read, and from *step* on how far that is.
    pub fn waits(&mut self, whole: Rect, title: &str, step: Option<&(String, f64)>) {
        let Some((words, share)) = step else {
            self.start(whole, (title, ""), &[], &[]);
            return;
        };
        let top = self.start(whole, (title, words), &[], &[]) - 6;
        let (middle, half) = ((whole.left + whole.right) / 2, self.letters.scaled(BAR) / 2);
        let bottom = top + self.letters.scaled(4);
        let bar = Rect { left: middle - half, top, right: middle + half, bottom };
        self.add(bar, Kind::Fill(self.theme.line), "", None);
        let right = bar.left + (f64::from(2 * half) * share).round() as i32;
        self.add(Rect { right, ..bar }, Kind::Fill(self.theme.accent), "", None);
    }

    /// A card with its title; what is inside begins at the place that this gives.
    pub(super) fn card(&mut self, place: Rect, title: &str) -> Rect {
        let theme = self.theme;
        self.add(place, Kind::Fill(theme.line), "", None);
        self.add(inner(place, 1), Kind::Fill(theme.panel), "", None);
        let head = place.top + 13 + self.letters.line_of(Font::Heading);
        let name = Rect { left: place.left + 11, bottom: head, ..place };
        self.label(name, Font::Heading, theme.text, title);
        let rule = Rect { top: head, bottom: head + 1, ..place };
        self.add(rule, Kind::Fill(theme.line), "", None);
        Rect { top: head + 1, ..place }
    }

    /// What is inside a card that begins at that place.
    pub(super) fn inside(place: Rect) -> Rect {
        Rect { left: place.left + 11, top: place.top + 8, right: place.right - 11, ..place }
    }

    /// Two columns of the same width.
    pub(super) fn columns(whole: Rect) -> [Rect; 2] {
        let whole = inner(whole, 10);
        let middle = (whole.left + whole.right) / 2;
        [Rect { right: middle - 6, ..whole }, Rect { left: middle + 6, ..whole }]
    }

    pub(super) fn head_of_card(&self) -> i32 {
        14 + self.letters.line_of(Font::Heading)
    }

    fn field(&mut self, place: Rect, text: &str) {
        let theme = self.theme;
        self.add(place, Kind::Field, "", None);
        self.label(Rect { left: place.left + 7, ..place }, Font::Usual, theme.text, text);
    }

    /// A card that has one line for each of these tools, and buttons for those that few need;
    /// where it ends.
    fn tools_card(
        &mut self,
        whole: Rect,
        title: &str,
        tools: &[Tool],
        more: &[More],
        now: &Tools,
        last: Option<(&str, bool, Option<Does>)>,
    ) -> i32 {
        let (letters, theme) = (self.letters, self.theme);
        let row = 2 * letters.line + 10;
        let rows = (more.len() as i32 + 1) / 2 * (letters.high + 6);
        let below = if last.is_some() { letters.line + 10 } else { 0 };
        let high = self.head_of_card() + 17 + tools.len() as i32 * row + rows + below;
        let card = self.card(Rect { bottom: whole.top + high, ..whole }, title);
        let mut place = Self::inside(card);
        let wide = |own: &Tool| letters.wide(own.2, Font::Usual) + 22;
        let button = tools.iter().map(wide).max().unwrap_or(0);
        for &(name, does, text, own) in tools {
            let middle = place.top + 5 + letters.line;
            let upper = Rect { top: place.top + 5, bottom: middle, ..place };
            let lower = Rect { top: middle, bottom: middle + letters.line, ..place };
            self.label(upper, Font::Usual, theme.text, name);
            self.label(lower, Font::Usual, theme.soft, does);
            let top = place.top + (row - letters.high) / 2;
            let left = place.right - button;
            let button = Rect { left, top, right: place.right, bottom: top + letters.high };
            let key = match own {
                Task::Game => " (F7)",
                Task::Patched => " (F8)",
                _ => "",
            };
            let hint = format!("{name}: {}{key}", text.trim_end_matches('…').to_lowercase());
            let own = Part::new(button, Kind::Button, text, now.does(own));
            self.parts.push(own.hinted(hint));
            place.top += row;
        }
        let half = (place.right - place.left) / 2;
        for (number, &(name, does)) in more.iter().enumerate() {
            let (row, column) = (number as i32 / 2, number as i32 % 2);
            let left = place.left + column * (half + 4);
            let top = place.top + 3 + row * (letters.high + 6);
            let own = Rect { left, top, right: left + half - 4, bottom: top + letters.high };
            self.add(own, Kind::Button, name, now.does(does));
        }
        if let Some((text, is_on, does)) = last {
            let top = place.top + 3 + rows + 2;
            let own = Rect { top, bottom: top + letters.line + 6, ..place };
            self.add(own, Kind::Check(is_on), text, does);
        }
        whole.top + high
    }

    /// The page Tools, *down* pixels scrolled when it is higher than the window, and how far that
    /// can go (app/scroll_page.py).
    pub fn scrolled_tools(
        &mut self,
        whole: Rect,
        now: &Tools,
        down: i32,
    ) -> (Vec<(Field, Rect)>, i32) {
        let (letters, theme) = (self.letters, self.theme);
        let mut parts = Vec::new();
        let mut fields = Page { parts: &mut parts, letters, theme }.tools(whole, now);
        // The first two are at the foot of the page.
        let end = parts.iter().skip(2).map(|own| own.place.bottom).max().unwrap_or(0);
        let mut over = (end + letters.high + 28 - whole.bottom).max(0);
        let bar = Rect { left: whole.right - letters.scaled(8), ..whole };
        if over > 0 && now.has_more {
            // The scrollbar may push another button onto the next row.
            parts.clear();
            Page { parts: &mut parts, letters, theme }
                .tools(Rect { right: bar.left, ..whole }, now);
            let end = parts.iter().skip(2).map(|own| own.place.bottom).max().unwrap_or(0);
            over = (end + letters.high + 28 - whole.bottom).max(0);
        }
        let down = down.min(over);
        if over > 0 {
            parts.clear();
            let top = whole.top - down;
            let sheet = Rect { top, bottom: whole.bottom - down + over, right: bar.left, ..whole };
            fields = Page { parts: &mut parts, letters, theme }.tools(sheet, now);
            fields.retain(|own| own.1.top >= whole.top && own.1.bottom <= whole.bottom);
            let room = whole.bottom - whole.top;
            let place = |own: i32| {
                whole.top + (i64::from(own) * i64::from(room) / i64::from(room + over)) as i32
            };
            let thumb = Rect { top: place(down), bottom: place(down + room), ..bar };
            parts.push(Part::new(thumb, Kind::Fill(theme.line), "", None));
        }
        // What is scrolled out of its room is under the bars.
        self.parts.splice(0..0, parts);
        (fields, over)
    }

    fn tools(&mut self, whole: Rect, now: &Tools) -> Vec<(Field, Rect)> {
        let has_more = now.has_more;
        let (letters, theme) = (self.letters, self.theme);
        let foot = whole.bottom - 10 - letters.high;
        let rule = Rect {
            left: whole.left + 10,
            top: foot - 9,
            right: whole.right - 10,
            bottom: foot - 8,
        };
        self.add(rule, Kind::Fill(theme.line), "", None);
        let text = if has_more { "Fewer tools" } else { "More tools" };
        self.line(whole.left + 10, whole.right, foot).put(
            Kind::Button,
            text,
            Some(Does::MoreTools),
        );
        let [left, right] = Self::columns(Rect { bottom: foot - 9, ..whole });
        let step = letters.high + 8;
        let high = self.head_of_card() + 17 + TOOLS.len() as i32 * step + letters.line + 18 + step;
        let card = self.card(Rect { bottom: left.top + high, ..left }, "Blender and converters");
        let mut place = Self::inside(card);
        let aside = TOOLS.iter().map(|own| letters.wide(own.0, Font::Usual)).max().unwrap_or(0);
        for (tool, (name, ..)) in TOOLS.iter().enumerate() {
            let own = Rect { bottom: place.top + letters.high, ..place };
            self.label(own, Font::Usual, theme.text, name);
            let mut line = self.line(place.left, place.right, place.top);
            let (text, state) = now.programs.line(tool);
            line.end(Kind::Button, "Locate…", look(Task::Locates(tool)));
            line.right -= 8;
            let color = if state == "Ready" { theme.fine } else { theme.soft };
            line.end(Kind::Label(Font::Heading, color, Side::Right), state, None);
            let at = now.programs.places[tool].as_ref();
            let at = at.map_or("Not found".into(), |own| own.display().to_string());
            line.parts.last_mut().expect("it was just put there").hint = Some(at.into());
            let own = Rect { left: own.left + aside + 10, right: line.right - 8, ..own };
            self.label(own, Font::Usual, theme.soft, &text);
            place.top += step;
        }
        place.top += 10;
        let own = Rect { bottom: place.top + letters.line, ..place };
        let (text, color) = now.programs.addon(theme);
        self.label(own, Font::Usual, color, &text);
        let mut line = self.line(place.left, place.right, own.bottom + 8);
        let unless_busy = |own| if now.is_busy { None } else { look(own) };
        line.put(Kind::Accent, "Set up add-on", unless_busy(Task::SetsUpAddon));
        line.left += 6;
        line.put(Kind::Button, "Rescan tools", look(Task::LooksAgain));
        line.end(Kind::Button, "Launch Blender", unless_busy(Task::LaunchesBlender));
        let more = |own: &'static [More]| if has_more { own } else { &[] };
        // As in the Python window it is the last line inside "File verification".
        let text = "Read sample files during verification";
        let samples = has_more.then(|| (text, now.tries_files, look(Task::Samples)));
        let checks = more(&MORE_CHECKS);
        let end = self.tools_card(right, "File verification", &CHECKS, checks, now, samples);
        let below = Rect { top: end + 12, ..right };
        let repairs = more(&MORE_REPAIRS);
        self.tools_card(below, "Diagnostics", &REPAIRS, repairs, now, None);
        if !has_more {
            return Vec::new();
        }
        self.archives(Rect { top: left.top + high + 12, ..left }, now)
    }

    fn archives(&mut self, whole: Rect, now: &Tools) -> Vec<(Field, Rect)> {
        let (letters, theme) = (self.letters, self.theme);
        let step = letters.high + 8;
        let unless_busy = |own| if now.is_busy { None } else { Some(Does::Extract(own)) };
        let actions = [
            ("Load order", unless_busy(Act::Looks(Task::Order))),
            ("Profile sizes", unless_busy(Act::ProfileSizes)),
            ("Folder sizes", unless_busy(Act::FolderSizes)),
            ("Check index", unless_busy(Act::Looks(Task::Index))),
        ];
        let search = [
            ("Find in Assets", Task::InAssets),
            ("Find patch changes", Task::InPatches),
            ("Find", Task::File),
        ];
        let aside =
            letters.wide("File layers", Font::Usual).max(letters.wide("Find a file", Font::Usual))
                + 8;
        let inner = Self::inside(whole);
        let room = inner.right - inner.left;
        let measure = self.line(inner.left, inner.right, inner.top);
        let button = |name: &str| measure.width(Kind::Button, name);
        let rows = button_rows(room, 0, actions.each_ref().map(|(name, _)| button(name)));
        let preset = Kind::Label(Font::Usual, theme.soft, Side::Left);
        let presets =
            button_rows(room, measure.width(preset, "Presets:") + 6, now.usual.map(button));
        // Keep room to type a filename. Move the secondary searches together.
        let search_width = search.iter().map(|(name, _)| button(name) + 5).sum::<i32>();
        let split = aside + measure.letters(12, 0) + search_width > room;
        let secondary = button_rows(room, 0, [button(search[0].0), button(search[1].0)]);
        let search_rows = if split { 1 + secondary[1] } else { 0 };
        let extra = rows[3] + presets[2] + search_rows;
        let high = self.head_of_card() + 27 + (4 + extra) * step;
        let card = self.card(Rect { bottom: whole.top + high, ..whole }, "Archives");
        let mut place = Self::inside(card);
        let mut line = self.line(place.left, place.right, place.top);
        for ((name, does), row) in actions.into_iter().zip(rows) {
            if line.top != place.top + row * step {
                line.top = place.top + row * step;
                line.left = place.left;
            }
            line.put(Kind::Button, name, does);
            line.left += 5;
        }
        place.top = line.top + step + 6;
        let mut fields = Vec::new();
        for (field, name, buttons) in [
            (Field::FindFile, "Find a file", &search[..]),
            (Field::Layers, "File layers", &[("Show", Task::Layers)][..]),
        ] {
            let own = Rect { bottom: place.top + letters.high, ..place };
            self.label(own, Font::Usual, theme.soft, name);
            let mut line = self.line(place.left, place.right, place.top);
            let stacked = split && field == Field::FindFile;
            for (index, &(button, own)) in buttons.iter().enumerate() {
                let row = if stacked && own != Task::File { 1 + secondary[index] } else { 0 };
                if line.top != place.top + row * step {
                    line.top = place.top + row * step;
                    line.right = place.right;
                }
                let does = if own == Task::InAssets { look(own) } else { now.does(own) };
                line.end(Kind::Button, button, does);
                line.right -= 5;
            }
            let right = line.right;
            let own = Rect { left: own.left + aside, right, ..own };
            self.field(own, "");
            fields.push((field, own));
            place.top += if stacked { (1 + search_rows) * step } else { step };
        }
        let mut line = self.line(place.left, place.right, place.top);
        line.put(preset, "Presets:", None);
        line.left += 6;
        for (at, name) in now.usual.into_iter().enumerate() {
            if line.top != place.top + presets[at] * step {
                line.top = place.top + presets[at] * step;
                line.left = place.left;
            }
            line.put(Kind::Button, name, look(Task::Usual(at)));
            line.left += 5;
        }
        fields
    }
}

#[cfg(test)]
mod tests {
    use super::super::{checks, look::THEMES};
    use super::*;
    use anno_files::game::Which;

    #[test]
    fn archive_buttons_leave_space_for_file_names() {
        for larger in [false, true] {
            let letters = Letters::new(96, larger);
            for game in [Which::Anno117, Which::Anno1800] {
                let now = Tools {
                    has_more: true,
                    is_busy: false,
                    tries_files: false,
                    usual: checks::usual(Some(game)).map(|item| item.0),
                    programs: Programs::default(),
                };
                for width in [740, 800, 1024, 1600] {
                    let [card, _] =
                        Page::columns(Rect { left: 0, top: 0, right: width - 8, bottom: 900 });
                    let mut parts = Vec::new();
                    let mut page = Page { parts: &mut parts, letters: &letters, theme: &THEMES[0] };
                    let fields = page.archives(card, &now);
                    assert_eq!(fields.len(), 2);
                    for (_, field) in fields {
                        assert!(field.right - field.left >= 12 * letters.wide("0", Font::Usual));
                    }
                    let controls: Vec<_> = parts
                        .iter()
                        .filter(|p| matches!(p.kind, Kind::Button | Kind::Field))
                        .collect();
                    assert_eq!(controls.len(), 13);
                    for (at, part) in controls.iter().enumerate() {
                        let a = part.place;
                        assert!(a.left >= card.left && a.right <= card.right);
                        for other in &controls[..at] {
                            let b = other.place;
                            assert!(
                                a.right <= b.left
                                    || b.right <= a.left
                                    || a.top >= b.bottom
                                    || b.top >= a.bottom,
                                "{} overlaps {}",
                                part.text,
                                other.text
                            );
                        }
                    }
                }
            }
        }
    }
}
