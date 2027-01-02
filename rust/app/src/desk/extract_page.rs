//! Where all stands on the Extract page and on that of the messages (_build_extract_tab,
//! _lay_out_extract and _build_output_tab in app/anno_rda_gui.py).
use anno_files::extract::PROFILES;
use anno_files::game::Which;

use super::does::Does;
use super::extract::{
    Act, Asked, DELETES, EXISTING_LABELS, Extract, ISLANDS, MAPS_XML, OWN, PAGE_ALPHA_LABELS,
    STAYS, TRIAL, VERIFIES, folders,
};
use super::fields::Field;
use super::look::Font;
use super::pages::Page;
use super::part::{Kind, Part, Side, inner};
use super::pictures::FORMATS;
use crate::system::Rect;

const EXTRACTS: [(&str, &str); 4] = [
    ("All files", "All game files with patches applied. Very large."),
    ("Files changed by patches", "Files that patches added or replaced."),
    (
        "All Blender assets",
        "All models, textures, props and effects the Blender add-on reads. Large.",
    ),
    ("Custom extraction", "Choose folders, file types or a ready-made profile."),
];
const SWITCHES: [(&str, &str); 7] = [
    ("Open folder when done", "Open the output folder when extraction finishes."),
    ("Preview only", "Count matching files without saving them."),
    ("Verify extracted files", "Compare extracted files with the installed game."),
    ("Unpack .a7m islands", "Extract the contents of island archives."),
    (
        "Delete .dds files after conversion",
        "Remove extracted .dds files after converting textures.",
    ),
    ("Log every file", "List each file in the extraction log."),
    ("Export island XML", "Export island data as XML for Blender. The files can be large."),
];
const SELECTION: &str = "Choose a profile or specify folders (one per line) and file types.";

fn act(own: Act) -> Option<Does> {
    Some(Does::Extract(own))
}

/// Where the fields are that the user writes into.
type Fields = Vec<(Field, Rect)>;

/// How the page stands, besides its settings.
pub struct Stands {
    pub which: Option<Which>,
    pub has_more: bool,
    /// What the page is set to, as a line for a terminal.
    pub command: String,
    pub is_busy: bool,
}

impl Page<'_> {
    /// *down*: how far the choices are scrolled when the window is too low for them. How far they
    /// can be comes back with the fields.
    pub fn extract(
        &mut self,
        whole: Rect,
        own: &Extract,
        now: &Stands,
        down: i32,
    ) -> (Fields, i32) {
        let (letters, theme) = (self.letters, self.theme);
        let mut fields = Fields::new();
        let has_more = now.has_more;
        let strip = Rect { bottom: whole.top + letters.high + 10, ..whole };
        self.add(strip, Kind::Fill(theme.panel), "", None);
        let rule = Rect { top: strip.bottom, bottom: strip.bottom + 1, ..whole };
        self.add(rule, Kind::Fill(theme.line), "", None);
        let mut line = self.line(whole.left + 10, whole.right - 10, whole.top + 5);
        line.put(Kind::Label(Font::Usual, theme.soft, Side::Left), "Save to", None);
        line.end(Kind::Button, "Open", act(Act::OpenFolder));
        line.right -= 4;
        line.end(Kind::Button, "Browse…", act(Act::Browse));
        let (left, right) = (line.left + 8, line.right - 6);
        let place = Rect { left, top: line.top, right, bottom: line.top + letters.high };
        self.add(place, Kind::Field, "", None);
        fields.push((Field::SaveTo, place));

        let foot = whole.bottom - letters.high - 14 - if has_more { letters.high + 6 } else { 0 };
        self.add(Rect { top: foot, ..whole }, Kind::Fill(theme.panel), "", None);
        let rule = Rect { top: foot - 1, bottom: foot, ..whole };
        self.add(rule, Kind::Fill(theme.line), "", None);
        fields.extend(self.foot(Rect { top: foot, ..whole }, own, now));

        let body = Rect { top: strip.bottom + 1, bottom: foot - 1, ..whole };
        let [left, right] = Self::columns(body);
        let what = own.what.get();
        let is_own = what == OWN;
        // The bars above and below stand over what is scrolled out of its room.
        let bars = self.parts.len();
        let room = body.bottom - 10;
        let left = if is_own || has_more { left } else { inner(body, 10) };
        // Beside the selection the options have only the room below the choices.
        let is_short = is_own && has_more;
        // What each choice does stands below it, on as many lines as it needs (as the Python
        // window breaks it); what is too high for the window is scrolled.
        let wide = Self::inside(left);
        let wide = wide.right - wide.left - 22 - letters.line / 3;
        let says = |does: &str| letters.lines(does, wide);
        let said: Vec<Vec<String>> = if is_short {
            vec![Vec::new(); EXTRACTS.len()]
        } else {
            EXTRACTS.iter().map(|own| says(own.1)).collect()
        };
        let row = |lines: &Vec<String>| {
            let below = if is_short { 4 } else { lines.len() as i32 * letters.line + 6 };
            letters.line + 6 + below
        };
        let high = self.head_of_card() + 16 + said.iter().map(row).sum::<i32>();
        let card = Rect { bottom: left.top + high, ..left };
        let mut place = Self::inside(self.card(card, "Extraction scope"));
        for (number, ((name, _), lines)) in EXTRACTS.iter().zip(&said).enumerate() {
            let own = Rect { bottom: place.top + letters.line + 4, ..place };
            self.add(own, Kind::Radio(number == what), name, Some(Does::ExtractWhat(number)));
            let left = place.left + 22 + letters.line / 3;
            for (at, text) in lines.iter().enumerate() {
                let top = own.bottom + at as i32 * letters.line;
                let below = Rect { left, top, bottom: top + letters.line, ..place };
                self.label(below, Font::Usual, theme.soft, text);
            }
            place.top += row(lines);
        }
        let below = Rect { top: card.bottom + 12, ..left };
        if has_more {
            self.options(if is_own { below } else { right }, own);
        }
        let end = self.parts[bars..].iter().map(|own| own.place.bottom).max().unwrap_or(0);
        let over = (end - room).max(0);
        let mut choices = self.parts.split_off(bars);
        for own in &mut choices {
            own.place.top -= down.min(over);
            own.place.bottom -= down.min(over);
        }
        if over > 0 {
            let (long, all) = (body.bottom - body.top, body.bottom - body.top + over);
            let place = |own: i32| body.top + (i64::from(own) * long as i64 / all as i64) as i32;
            let (top, bottom) = (place(down.min(over)), place(down.min(over) + long));
            let right = if is_own { left.right + 9 } else { whole.right };
            let thumb = Rect { left: right - letters.scaled(6), top, right, bottom };
            choices.push(Part::new(thumb, Kind::Fill(theme.line), "", None));
        }
        self.parts.splice(0..0, choices);
        if is_own {
            self.selection(right, own, now.which, &mut fields);
        }
        (fields, over)
    }

    /// The buttons at the bottom of the page.
    /// Returns the field with the line for a terminal, where it is shown: one can mark a part
    /// of it, as in the Python window.
    fn foot(&mut self, whole: Rect, own: &Extract, now: &Stands) -> Option<(Field, Rect)> {
        let (letters, theme) = (self.letters, self.theme);
        let mut top = whole.top + 7;
        let mut field = None;
        if now.has_more {
            let mut line = self.line(whole.left + 10, whole.right - 10, top);
            line.end(Kind::Button, "Copy command", act(Act::Copies));
            let (left, right) = (whole.left + 10, line.right - 6);
            let own = Rect { left, top, right, bottom: top + letters.high };
            self.add(own, Kind::Field, "", None);
            field = Some((Field::Command, own));
            top += letters.high + 6;
        }
        let unless_busy = |own| if now.is_busy { None } else { act(own) };
        let mut line = self.line(whole.left + 10, whole.right - 10, top);
        let text = if own.is_on(TRIAL) { "Preview extraction" } else { "Start extraction" };
        line.put(Kind::Accent, text, unless_busy(Act::Start));
        line.left += 6;
        let text = if now.has_more { "Fewer options" } else { "More options" };
        line.put(Kind::Button, text, Some(Does::MoreOptions));
        if now.has_more {
            line.end(Kind::Button, "Folder sizes", unless_busy(Act::FolderSizes));
            line.right -= 6;
            line.end(Kind::Button, "Profile sizes", unless_busy(Act::ProfileSizes));
        } else {
            line.left += 10;
            line.put(Kind::Label(Font::Usual, theme.soft, Side::Left), &own.changed(), None);
        }
        field
    }

    /// A name with a choice beside it.
    fn choice(&mut self, place: Rect, aside: i32, name: &str, (text, does): (&str, Option<Does>)) {
        let own = Rect { bottom: place.top + self.letters.high, ..place };
        self.label(own, Font::Usual, self.theme.soft, name);
        self.add(Rect { left: own.left + aside, ..own }, Kind::Choice, text, does);
    }

    fn options(&mut self, whole: Rect, own: &Extract) {
        let (letters, step) = (self.letters, self.letters.high + 8);
        let inside = Self::inside(whole);
        let room = inside.right - inside.left;
        let measure = self.line(inside.left, inside.right, inside.top);
        let fits =
            |(name, _): &(&str, &str)| measure.width(Kind::Check(false), name) <= room / 2 - 8;
        let columns = if SWITCHES.iter().all(fits) { 2 } else { 1 };
        let rows = SWITCHES.len().div_ceil(columns) as i32;
        let aside = letters.wide("Convert textures", Font::Usual) + 10;
        let alpha = letters.wide("Alpha", Font::Usual) + 6;
        // Keep both drop-downs readable with the longest choice selected.
        let wide = alpha
            + PAGE_ALPHA_LABELS
                .iter()
                .map(|label| letters.wide(label, Font::Usual))
                .max()
                .unwrap_or(0)
            + 35;
        let split = aside + letters.wide(STAYS, Font::Usual) + 35 + 10 + wide > room;
        let high =
            self.head_of_card() + 24 + (2 + i32::from(split)) * step + rows * (letters.line + 10);
        let card = self.card(Rect { bottom: whole.top + high, ..whole }, "More options");
        let mut place = Self::inside(card);
        let existing = act(Act::Asks(Asked::Existing));
        self.choice(
            place,
            aside,
            "Existing files",
            (EXISTING_LABELS[own.existing.get()], existing),
        );
        place.top += step;
        let converts = own.converts.get().checked_sub(1);
        let left = if split { place } else { Rect { right: place.right - wide - 10, ..place } };
        let text = converts.map_or(STAYS, |at| FORMATS[at].0);
        self.choice(left, aside, "Convert textures", (text, act(Act::Asks(Asked::Converts))));
        let right = if split {
            place.top += step;
            place
        } else {
            Rect { left: place.right - wide, ..place }
        };
        let does = converts.and(act(Act::Asks(Asked::PageAlpha)));
        self.choice(
            right,
            if split { aside } else { alpha },
            "Alpha",
            (PAGE_ALPHA_LABELS[own.page_alpha.get()], does),
        );
        place.top += step + 8;
        let cell = room / columns as i32;
        for (number, &(name, hint)) in SWITCHES.iter().enumerate() {
            let (row, column) = ((number / columns) as i32, (number % columns) as i32);
            let (left, top) = (place.left + column * cell, place.top + row * (letters.line + 10));
            let place = Rect { left, top, right: left + cell - 8, bottom: top + letters.line + 6 };
            let does = match number {
                VERIFIES if !own.can_verify() => None,
                MAPS_XML if !own.is_on(ISLANDS) => None,
                DELETES if converts.is_none() || own.is_on(TRIAL) => None,
                _ => act(Act::Switch(number)),
            };
            self.parts
                .push(Part::new(place, Kind::Check(own.is_on(number)), name, does).hinted(hint));
        }
    }

    fn selection(&mut self, whole: Rect, own: &Extract, which: Option<Which>, fields: &mut Fields) {
        let (letters, theme) = (self.letters, self.theme);
        let mut place = Self::inside(self.card(whole, "Custom extraction"));
        let aside = letters.wide("Exclude", Font::Usual) + 10;
        let profile = own.profile.get().checked_sub(1).map(|at| &PROFILES[at]);
        let name = profile.map_or("(none)", |own| own.name);
        self.choice(place, aside, "Profile", (name, act(Act::Asks(Asked::Profile))));
        place.top += letters.high + 6;
        let says =
            profile.map_or(SELECTION.into(), |own| format!("{}: {}", own.name, own.summary()));
        let below = 3 * (letters.high + 6) + 8;
        let least = letters.high + 8; // a box of one line
        // Always there, as in the Python window: in a low window the two boxes give way.
        let says = letters.lines(&says, place.right - place.left);
        for own in says {
            let line = Rect { bottom: place.top + letters.line, ..place };
            self.label(line, Font::Usual, theme.soft, &own);
            place.top += letters.line;
        }
        place.top += 6;
        let mut line = self.line(place.left, place.right, place.top);
        // Without a game there is nothing to add: the word alone says nothing (as in Python).
        if !folders(which).is_empty() {
            line.put(Kind::Label(Font::Usual, theme.soft, Side::Left), "Add", None);
            line.left += 6;
        }
        for (number, (name, _)) in folders(which).iter().enumerate() {
            line.put(Kind::Button, &format!("+ {name}"), act(Act::Adds(number)));
            line.left += 4;
        }
        place.top += letters.high + 8;

        let mut field = |page: &mut Self, own: Field, place: Rect| {
            page.add(place, Kind::Field, "", None);
            fields.push((own, place));
        };
        let free = place.bottom - below - place.top;
        let out = (free / 3).max(least);
        for (name, own, high) in [
            ("Folders", Field::Folders, (free - out).max(least)),
            ("Exclude", Field::LeaveOut, out),
        ] {
            let line = Rect { bottom: place.top + letters.high, ..place };
            self.label(line, Font::Usual, theme.soft, name);
            let bottom = place.top + high - 8;
            field(self, own, Rect { left: place.left + aside, bottom, ..place });
            place.top += high;
        }
        let row = |top: i32| Rect { top, bottom: top + letters.high, ..place };
        let own_row = row(place.top);
        let middle = (own_row.left + aside + own_row.right - aside) / 2;
        self.label(own_row, Font::Usual, theme.soft, "File types");
        let left = own_row.left + aside;
        field(self, Field::Types, Rect { left, right: middle - 5, ..own_row });
        let right = Rect { left: middle + 5, ..own_row };
        self.label(right, Font::Usual, theme.soft, "Exclude");
        field(self, Field::LeaveOutTypes, Rect { left: right.left + aside, ..right });
        let own_row = row(own_row.bottom + 6);
        self.label(own_row, Font::Usual, theme.soft, "Archives");
        let mut line = self.line(own_row.left, own_row.right, own_row.top);
        let is_on = Kind::Check(own.only_changed.get());
        line.end(is_on, "Changed files only", act(Act::OnlyChanged));
        let right = line.right - 10;
        field(self, Field::Archives, Rect { left, right, ..own_row });
        let mut line = self.line(own_row.left, own_row.right, own_row.bottom + 8);
        line.end(Kind::Button, "Clear", act(Act::Clears));
    }

    /// What the jobs wrote: their messages, or the files.
    pub fn output(&mut self, whole: Rect, own: &Extract, summary: &str, is_busy: bool) -> Fields {
        let shows_files = own.shows_files.get();
        let (letters, theme) = (self.letters, self.theme);
        let strip = Rect { bottom: whole.top + letters.high + 8, ..whole };
        self.add(strip, Kind::Fill(theme.panel), "", None);
        let rule = Rect { top: strip.bottom, bottom: strip.bottom + 1, ..whole };
        self.add(rule, Kind::Fill(theme.line), "", None);
        let mut line = self.line(whole.left + 8, whole.right - 8, whole.top + 4);
        let does = |own| Does::Extract(Act::ShowsFiles(own));
        let panes = [("Messages", does(false), !shows_files), ("Files", does(true), shows_files)];
        line.segments(&panes, theme.line);
        line.left += 10;
        line.put(Kind::Button, "Clear", act(Act::ClearsLog));
        line.left += 5;
        line.put(Kind::Button, "Save…", act(Act::SavesLog));
        line.left += 10;
        line.put(Kind::Check(own.wraps_lines.get()), "Wrap lines", act(Act::WrapsLines));
        line.end(Kind::Button, "Next", act(Act::FindsNext));
        let wide = line.letters(22, 14);
        let find = Rect {
            left: line.right - 5 - wide,
            top: line.top,
            right: line.right - 5,
            bottom: line.top + letters.high,
        };
        line.right = find.left - 6;
        line.end(Kind::Label(Font::Usual, theme.soft, Side::Left), "Find", None);
        self.add(find, Kind::Field, "", None);

        let foot = Rect { top: whole.bottom - letters.line - 6, ..whole };
        self.add(foot, Kind::Fill(theme.bar), "", None);
        let rule = Rect { bottom: foot.top + 1, ..foot };
        self.add(rule, Kind::Fill(theme.line), "", None);
        // While a job runs the line is empty, as in the Python window.
        let text = match (summary.is_empty(), is_busy) {
            (false, _) => summary,
            (true, true) => "",
            (true, false) => "Extraction and verification log.",
        };
        self.label(Rect { left: foot.left + 8, ..foot }, Font::Usual, theme.soft, text);
        let own = if shows_files { Field::Files } else { Field::Messages };
        let log = Rect { top: strip.bottom + 1, bottom: foot.top, ..whole };
        self.add(log, Kind::Fill(theme.field), "", None);
        vec![(own, log), (Field::Find, find)]
    }
}

#[cfg(test)]
mod tests {
    use super::super::look::{Letters, THEMES};
    use super::*;

    #[test]
    fn all_extraction_settings_fit_with_larger_text() {
        let options = Extract::new();
        options.existing.set(2);
        options.page_alpha.set(2);
        for larger in [false, true] {
            let letters = Letters::new(96, larger);
            for width in [740, 800, 1064, 1600] {
                let [card, _] = Page::columns(Rect { left: 0, top: 0, right: width, bottom: 900 });
                let mut parts = Vec::new();
                let mut page = Page { parts: &mut parts, letters: &letters, theme: &THEMES[0] };
                page.options(card, &options);
                let mut count = 0;
                for part in &parts {
                    let padding = match part.kind {
                        Kind::Check(_) => {
                            assert!(part.hint.is_some());
                            1 + letters.line * 4 / 5 + letters.line / 3
                        }
                        Kind::Choice => 31,
                        _ => continue,
                    };
                    let room = part.place.right - part.place.left - padding;
                    assert!(
                        letters.wide(&part.text, Font::Usual) <= room,
                        "{width}: {}",
                        part.text
                    );
                    count += 1;
                }
                assert_eq!(count, SWITCHES.len() + 3);
            }
        }
    }
}
