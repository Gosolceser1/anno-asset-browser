//! Puts parts beside each other from the left and from the right, as wide as their text wants,
//! and the bars that are made of them.
use std::rc::Rc;

use crate::clock::{self, Loop};
use crate::opening::Opened;
use crate::plays::{Choice, Plays, Timing};
use crate::slice_tool::SliceTool;

use super::does::Does;
use super::does::Page;
use super::extract::Act;
use super::icons::Icon;
use super::look::{Font, Letters, Theme};
use super::menus::PAGES;
use super::part::{Kind, Part, Side};
use super::status;
use super::texts::What;
use super::tree;
use crate::system::Rect;

/// One line of parts; what is put last stands nearest to the middle.
pub struct Line<'a> {
    pub parts: &'a mut Vec<Part>,
    pub letters: &'a Letters,
    pub left: i32,
    pub right: i32,
    pub top: i32,
}

impl Line<'_> {
    /// How wide a part of that kind is with its *text*. The widths are those of the styles in
    /// the Python window: paddings, and what its frames add.
    pub fn width(&self, kind: Kind, text: &str) -> i32 {
        let (font, more) = match kind {
            Kind::Button | Kind::Open => (Font::Usual, 22),
            Kind::Accent => (Font::Usual, 20),
            Kind::Segment(_) => (Font::Usual, 18),
            Kind::Flat(font) => (font, 16),
            // Windows cuts a text that has no more than its own width.
            Kind::Label(font, ..) => (font, 2),
            Kind::Check(_) | Kind::Radio(_) => (Font::Usual, self.letters.line * 6 / 5 + 6),
            _ => (Font::Usual, 0),
        };
        self.letters.wide(text, font) + more
    }

    /// A choice or a button that has room for so many letters.
    pub fn letters(&self, many: i32, more: i32) -> i32 {
        many * self.letters.wide("0", Font::Usual) + more
    }

    fn wide(&self, text: &str) -> i32 {
        self.letters.wide(text, Font::Usual)
    }

    fn place(&mut self, width: i32, at_right: bool) -> Rect {
        let (left, right) = if at_right {
            self.right -= width;
            (self.right, self.right + width)
        } else {
            self.left += width;
            (self.left - width, self.left)
        };
        Rect { left, top: self.top, right, bottom: self.top + self.letters.high }
    }

    fn add(&mut self, kind: Kind, text: &str, does: Option<Does>, width: i32, at_right: bool) {
        let place = self.place(width, at_right);
        self.parts.push(Part::new(place, kind, text, does));
    }

    pub fn put(&mut self, kind: Kind, text: &str, does: Option<Does>) {
        let width = self.width(kind, text);
        self.add(kind, text, does, width, false);
    }

    pub fn put_wide(&mut self, kind: Kind, text: &str, does: Option<Does>, width: i32) {
        self.add(kind, text, does, width, false);
    }

    pub fn end(&mut self, kind: Kind, text: &str, does: Option<Does>) {
        let width = self.width(kind, text);
        self.add(kind, text, does, width, true);
    }

    pub fn end_wide(&mut self, kind: Kind, text: &str, does: Option<Does>, width: i32) {
        self.add(kind, text, does, width, true);
    }

    /// A thin upright line, with so much free space on both sides.
    pub fn rule(&mut self, before: i32, after: i32, color: u32) {
        let left = self.left + before;
        let (top, bottom) = (self.top + 2, self.top + self.letters.high - 2);
        let place = Rect { left, top, right: left + 1, bottom };
        self.parts.push(Part::new(place, Kind::Fill(color), "", None));
        self.left = left + 1 + after;
    }

    fn segment_width(&self, own: &[(&str, Does, bool)]) -> i32 {
        own.iter().map(|own| self.width(Kind::Segment(own.2), own.0) + 1).sum::<i32>() + 1
    }

    /// Several that belong together, one of which is chosen, in one frame.
    pub fn segments(&mut self, own: &[(&str, Does, bool)], frame: u32) {
        let wide = self.segment_width(own);
        let (top, bottom) = (self.top - 1, self.top + self.letters.high + 1);
        let place = Rect { left: self.left, top, right: self.left + wide, bottom };
        self.parts.push(Part::new(place, Kind::Fill(frame), "", None));
        for (text, does, is_chosen) in own {
            self.left += 1;
            self.put(Kind::Segment(*is_chosen), text, Some(*does));
        }
        self.left += 1;
    }
}

const MOST_NOTES: usize = 12; // in the hint; more would not go on a screen

/// The bar with the numbers of what is on show, at the bottom; where it begins. The *notes* are
/// counted at its right and told by the hint (`_format_preview_info_bar` of
/// app/anno_asset_browser.py).
pub fn details(
    parts: &mut Vec<Part>,
    (letters, theme): (&Letters, &Theme),
    (wide, high): (i32, i32),
    (summary, notes, hint): (&str, &[String], &str),
) -> i32 {
    let top = high - letters.line - 9;
    let place = Rect { left: 0, top, right: wide, bottom: high };
    parts.push(Part::new(place, Kind::Fill(theme.bar), "", None));
    let rule = Rect { bottom: top + 1, ..place };
    parts.push(Part::new(rule, Kind::Fill(theme.line), "", None));
    let row = Rect { left: 10, top: top + 5, right: wide - 10, bottom: high - 4 };
    let label = |color, side| Kind::Label(Font::Usual, color, side);
    // Two more: Windows cuts a text that has no more than its own width.
    let wide = |text: &str| if text.is_empty() { 0 } else { letters.wide(text, Font::Usual) + 2 };
    let mut add = |place, kind, text: &str| {
        let mut own = Part::new(place, kind, text, None);
        own.fits(letters);
        parts.push(own);
    };
    // Where there is no room for both, each has at least a half.
    let half = (row.right - row.left) / 2;
    let least = half.max(row.right - row.left - wide(summary) - 12);
    let mut beside = row.right - wide(hint).min(least);
    add(Rect { left: beside, ..row }, label(theme.soft, Side::Right), hint);
    beside -= 12;
    let mut count = None;
    if !notes.is_empty() {
        let word = if notes.len() == 1 { "note" } else { "notes" };
        let text = format!("ⓘ {} {word}", notes.len());
        let place = Rect { left: beside - wide(&text), right: beside, ..row };
        count = Some(Part::new(place, label(theme.warns, Side::Right), text, None));
        beside = place.left - 10;
    }
    add(Rect { right: beside.max(row.left), ..row }, label(theme.soft, Side::Left), summary);
    parts.extend(count.map(|own| own.hinted(told(notes))));
    top
}

fn told(notes: &[String]) -> String {
    let mut all: Vec<&str> = notes.iter().take(MOST_NOTES).map(String::as_str).collect();
    let more = format!("and {} more", notes.len().saturating_sub(MOST_NOTES));
    if notes.len() > MOST_NOTES {
        all.push(&more);
    }
    all.join("\n")
}

/// A bar over the whole width, *high* without the line under it; where it ends.
fn bar(parts: &mut Vec<Part>, wide: i32, top: i32, high: i32, color: u32, line: u32) -> i32 {
    let place = Rect { left: 0, top, right: wide, bottom: top + high };
    parts.push(Part::new(place, Kind::Fill(color), "", None));
    let below = Rect { top: top + high, bottom: top + high + 1, ..place };
    parts.push(Part::new(below, Kind::Fill(line), "", None));
    top + high + 1
}

/// The bar at the very top: menu, pages, the game, and what goes on.
pub fn top(
    parts: &mut Vec<Part>,
    (letters, theme): (&Letters, &Theme),
    wide: i32,
    (page, game, says): (Page, &str, &str),
) -> i32 {
    let below = bar(parts, wide, 0, letters.high + 8, theme.bar, theme.line);
    let mut line = Line { parts, letters, left: 8, right: wide - 8, top: 4 };
    let menu = line.letters(3, 16);
    line.put_wide(Kind::Flat(Font::Usual), "☰", Some(Does::Menu), menu);
    line.rule(6, 8, theme.line);
    line.segments(&PAGES.map(|own| (own.1, Does::Open(own.0), own.0 == page)), theme.line);
    let choice = line.letters(21, 35);
    line.end_wide(Kind::Choice, game, Some(Does::Games), choice);
    let room = line.right - 14 - line.left - 12;
    line.right -= 14;
    let color = if status::is_problem(says) { theme.warns } else { theme.soft };
    let does =
        (says == status::LOST).then_some(Does::Text(super::texts::What::Needs { deep: false }));
    line.end_wide(Kind::Label(Font::Usual, color, Side::Right), says, does, room.max(0));
    line.parts.last_mut().expect("it was just put there").fits(letters);
    below
}

/// What stands beside a model that no .cfg places.
pub const ALONE: &str = "Single model";
const ALONE_HINT: &str = "Not placed by any .cfg. Materials come from its .prp, else from the \
                          texture its own file names.";

/// The text of the object that is on show, and whether it has nothing else.
type Texts = (Option<What>, bool);
/// Whether it has effects and no model, None: it has neither, and "3D" is left out as in the Python
/// window; whether the picture that Blender made of it is on show, None: there is none.
type Views = (Option<bool>, Option<bool>);
type AssetAction = Option<(Kind, String, Option<Does>)>;

/// The bar of the object: its name, and what can be done with it.
pub fn object(
    parts: &mut Vec<Part>,
    (letters, theme): (&Letters, &Theme),
    (wide, top): (i32, i32),
    (name, file, icon): (&str, &str, Option<Rc<Icon>>),
    // The last one: what "Extract" saves.
    ((is_listed, has_info, has_images), only_images): ((bool, bool, bool), bool),
    ((text, is_only_text), (plays_only_effects, still)): (Texts, Views),
    // The one model on show, or the object that a lone model belongs to.
    (of, history): (AssetAction, [bool; 2]),
) -> i32 {
    let below = bar(parts, wide, top, letters.high + 10, theme.panel, theme.line);
    let mut line = Line { parts, letters, left: 8, right: wide - 8, top: top + 5 };
    let open = |is_open| if is_open { Kind::Open } else { Kind::Button };
    line.put(open(is_listed), "Asset list", Some(Does::List));
    line.rule(8, 8, theme.line);
    if icon.is_some() {
        line.put_wide(Kind::Fill(theme.panel), "", None, ICON + 5);
        line.parts.last_mut().expect("it was just put there").icon = icon;
    }
    let still = still.map(|on| on && text.is_none());
    let has_images = has_images && text.is_none() && still != Some(true);
    let has_model = !has_images && text.is_none() && still != Some(true);
    let model = if has_model { Does::ResetCamera } else { Does::Model };
    let mut all = if is_only_text {
        Vec::new()
    } else {
        let live = plays_only_effects.or(still.map(|_| false));
        let name = live.map(|own| if own { "3D (effects)" } else { "3D" });
        let mut all: Vec<_> = name.map(|name| (name, model, has_model)).into_iter().collect();
        all.push(("Images", Does::Images, has_images));
        if let Some(selected) = still {
            all.push(("Blender render", Does::Still, selected));
        }
        all
    };
    // Opened from the menu More; it is there only while it is on show.
    all.extend(text.filter(|_| !is_only_text).map(|own| (own.title(), Does::Text(own), true)));
    let (text, act) =
        if only_images { ("Export images", Act::Images) } else { ("Extract", Act::Object) };
    let controls = line.width(Kind::Accent, text)
        + line.width(Kind::Button, "Asset ▾")
        + line.width(open(has_info), "Info")
        + 10;
    let room = line.right - controls - line.left - line.segment_width(&all) - 10;
    let label = Kind::Label(Font::Bold, theme.text, Side::Left);
    let title = line.width(label, name);
    let extra = of.as_ref().map_or(0, |(_, name, _)| {
        let available = room - title.min(room / 2) - 6;
        (line.wide(name) + 35).min(line.letters(34, 35)).min(available.max(0))
    });
    let width = title.min((room - extra - 6).max(0));
    line.put_wide(label, name, None, width);
    line.parts.last_mut().expect("it was just put there").hint = Some(file.into());
    line.left += 10;
    if !all.is_empty() {
        let start = line.parts.len();
        line.segments(&all, theme.line);
        if let Some(button) = line.parts[start..].iter_mut().find(|part| part.does == Some(model)) {
            button.hint = Some(
                if has_model {
                    "Reset the 3D camera (F)."
                } else {
                    "Return to 3D to rotate, zoom and play animations."
                }
                .into(),
            );
        }
    }
    if let Some((kind, name, does)) = of {
        line.left += 6;
        line.put_wide(kind, &name, does, extra);
        if name == ALONE {
            line.parts.last_mut().expect("it was just put there").hint = Some(ALONE_HINT.into());
        }
    }
    line.end(Kind::Accent, text, Some(Does::Extract(act)));
    line.right -= 5;
    line.end(Kind::Button, "Asset ▾", Some(Does::More));
    line.right -= 5;
    line.end(open(has_info), "Info", Some(Does::Info));
    let actions = [("Forward", true, history[1]), ("Back", false, history[0])];
    let required: i32 = actions.iter().map(|(text, ..)| line.width(Kind::Button, text) + 5).sum();
    if line.right - line.left >= required {
        for (text, forward, enabled) in actions {
            line.right -= 5;
            line.end(Kind::Button, text, enabled.then_some(Does::Neighbour(forward)));
        }
    }
    below
}

/// How large the picture of the object is beside its name.
pub const ICON: i32 = 28;

/// How the sequence runs, for the end of the hint on the time (`_animation_label` in
/// app/mesh_viewer.py): " · sequence 3000 at 1.50x · scale 2.00 · looped". "": what plays is no
/// sequence of the object.
pub fn timed(own: &Timing) -> String {
    let Some(sequence) = own.sequence else { return String::new() };
    let mut text = format!(" · sequence {sequence}");
    if own.speed != 1.0 {
        text += &format!(" at {:.2}x", own.speed);
    }
    if own.scale != 1.0 {
        text += &format!(" · scale {:.2}", own.scale);
    }
    text + if own.is_looped { " · looped" } else { " · once" }
}

/// What the player bar shows.
pub struct Playing<'a> {
    pub rests: bool,
    /// There is something to play and to stop: the button for it is there.
    pub moves: bool,
    /// The exploded view, when it is on.
    pub opened: Option<Opened>,
    /// What cuts it open, when that is on.
    pub sliced: Option<SliceTool>,
    /// The slider of the ground's height is wanted.
    pub has_ground: bool,
    pub plays: &'a Plays,
    /// How fast, in percent.
    pub pace: u32,
    /// Of a scene saved in Blender whose object is known: that is on show, not the object.
    pub is_edited: Option<bool>,
    /// A scene of several objects is on show: it can be arranged.
    pub is_scene: bool,
}

impl Playing<'_> {
    /// Where the loop is, and how fast, when that is not as usual.
    pub fn time(&self, own: &Loop) -> String {
        let text = own.text(clock::shown());
        if self.pace == 100 {
            return text;
        }
        format!("{text} · {}x", f64::from(self.pace) / 100.0)
    }
}

const LINE_ROOM: i32 = 220; // pixels that the time line needs to stay in the one row
const GAP: i32 = 10;
const STEP: &str = "⏭";
const SLIDER: i32 = 110;

/// The bar under the picture: what plays, and the menus. Where it begins. In two rows when one is
/// too short, as app/bar_rows.py has it: then what plays is in a row of its own.
pub fn player(
    parts: &mut Vec<Part>,
    (letters, theme): (&Letters, &Theme),
    (wide, bottom): (i32, i32),
    own: &Playing,
) -> i32 {
    let above = bottom - letters.high - 9;
    let back = parts.len();
    let place = Rect { left: 0, top: above, right: wide, bottom };
    parts.push(Part::new(place, Kind::Fill(theme.bar), "", None));
    parts.push(Part::new(place, Kind::Fill(theme.line), "", None));
    let mut line = Line { parts, letters, left: 8, right: wide - 8, top: above + 5 };
    let (from, right) = (line.parts.len(), line.right);
    let more = compares(own);
    tools(&mut line, theme, own, (None, &more[..]));
    // Where they do not fit, those of a scene go into the upper row.
    let rises = !more.is_empty() && line.right < line.left;
    let (beside, above_them) = more.split_at(if rises { 0 } else { more.len() });
    if rises {
        line.parts.truncate(from);
        line.right = right;
        tools(&mut line, theme, own, (None, beside));
    }
    // In a narrow window what slices stands in the upper row, else among the tools: where it fits
    // beside them they are laid once more, with it.
    let is_beside = own.sliced.is_none() || line.right - wide_of_slices(&line) >= line.left;
    if is_beside && own.sliced.is_some() {
        line.parts.truncate(from);
        line.right = right;
        tools(&mut line, theme, own, (own.sliced, beside));
    }
    let small = line.letters(3, 16);
    let time =
        own.plays.loops.map(|its| (its, line.letters(20, 0).max(line.wide(&own.time(&its)))));
    let time =
        time.map(|(its, most)| (its, if own.pace == 100 { line.letters(13, 0) } else { most }));
    let boxes = boxes(&line, own.plays);
    let end = line.right;
    let picks: i32 = boxes.iter().map(|own| own.wide(&line)).sum();
    // With the button for one step.
    let timed = time.map_or(0, |(_, wide)| small + wide + LINE_ROOM);
    let (mut top, mut has_own_row) = (above, false);
    let mut first =
        Line { left: line.left, right: line.right, top: line.top, letters, parts: line.parts };
    if rises || !is_beside || first.left + small + timed + picks + 3 * GAP > first.right {
        let least: i32 = boxes.iter().map(|own| own.wide(&first) - own.width + own.least).sum();
        has_own_row = least > end - GAP - 8;
        top = above - (letters.high + 5) * if has_own_row { 2 } else { 1 };
        first = Line { left: 8, right: wide - 8, top: top + 5, letters, parts: first.parts };
    }
    if !is_beside {
        slices(&mut first, theme, own.sliced);
    }
    ends(&mut first, above_them);
    // Only where something plays, as `_add_play_button` in app/mesh_viewer.py.
    if own.moves {
        let sign = if own.rests { "▶" } else { "⏸" };
        first.put_wide(Kind::Flat(Font::Sign), sign, Some(Does::Play), small);
    }
    if time.is_some() {
        first.put_wide(Kind::Flat(Font::Sign), STEP, Some(Does::Frame(true)), small);
    }
    if top == above {
        first.right -= picks + if picks > 0 { GAP } else { 0 };
    }
    let next = first.right;
    if let Some((its, wide)) = time {
        let label = Kind::Label(Font::Usual, theme.text, Side::Right);
        first.right -= GAP;
        first.end_wide(label, &own.time(&its), Some(Does::Time), wide);
        first.right -= GAP;
        let (at, long) = (its.share(clock::shown()), first.right - first.left - 8);
        first.left += 8;
        first.put_wide(Kind::Position(at), "", Some(Does::Goto), long);
    }
    let mut line =
        Line { left: next, right: end - GAP, top: above + 5, letters, parts: first.parts };
    if top != above {
        line.left = 8;
    }
    if has_own_row {
        (line.top, line.right) = (line.top - letters.high - 5, wide - 8);
    }
    show_boxes(&mut line, theme, boxes);
    line.parts[back].place.top = top;
    line.parts[back + 1].place = Rect { left: 0, top, right: wide, bottom: top + 1 };
    top
}

/// The menus, and what takes the model apart, from the right to the left: the order of the Python
/// window (app/mesh_viewer.py). *sliced* and what comes *last*: only where there is room for it.
fn tools(
    line: &mut Line,
    theme: &Theme,
    own: &Playing,
    (sliced, last): (Option<SliceTool>, &[(&str, Does)]),
) {
    let flat = Kind::Flat(Font::Usual);
    let small = line.letters(3, 16);
    line.end_wide(flat, "?", Some(Does::Keys), small);
    line.right -= 4;
    line.end_wide(flat, "⛶", Some(Does::FullScreen), small);
    for (text, does) in
        [("View ▾", Does::LookMenu), ("Lighting ▾", Does::LightMenu), ("Sound ▾", Does::SoundMenu)]
    {
        line.right -= 4;
        line.end(flat, text, Some(does));
    }
    slices(line, theme, sliced);
    if let Some(opened) = own.opened {
        for (text, does, many) in [
            ("Parts", Does::Tree(tree::Act::Shows), 6),
            ("Shows ▾", Does::Shows, 7),
            (if opened.turns { "Stop" } else { "Spin" }, Does::Turntable, 5),
        ] {
            line.right -= 4;
            let own = line.letters(many, 16);
            line.end_wide(flat, text, Some(does), own);
        }
        line.right -= 4;
        let choice = line.letters(11, 35);
        line.end_wide(Kind::Choice, opened.direction.name(), Some(Does::Directions), choice);
        line.right -= 2;
        let share = line.letters(6, 16);
        let percent = format!("{:.0} %", opened.amount * 100.0);
        line.end_wide(flat, &percent, Some(Does::Together), share);
        line.right -= 2;
        line.end_wide(Kind::Slider(opened.amount as f32), "", Some(Does::Explode), 110);
        line.right -= 2;
        line.end(Kind::Label(Font::Usual, theme.soft, Side::Left), "Explode", None);
    }
    if own.has_ground {
        let room = last.iter().map(|own| line.width(flat, own.0) + 4).sum();
        ground(line, theme, own.plays, room);
    }
    ends(line, last);
}

/// What belongs to a scene, saved in Blender or put together here.
fn compares(own: &Playing) -> Vec<(&'static str, Does)> {
    let mut found = Vec::new();
    if let Some(is_edited) = own.is_edited {
        let text = if is_edited { "Edited ⇄ Original" } else { "Original ⇄ Edited" };
        found.extend([("Changes", Does::Text(What::Changes)), (text, Does::Compares)]);
    }
    if own.is_scene {
        found.push(("Arrange…", Does::Scene(super::scenes::Act::Arrange)));
    }
    found
}

/// These buttons, from the right to the left.
fn ends(line: &mut Line, all: &[(&str, Does)]) {
    for &(text, does) in all {
        line.right -= 4;
        line.end(Kind::Flat(Font::Usual), text, Some(does));
    }
}

/// How high the ground under the object lies. It is put away when there is no room for it and for
/// what comes after it, which is so wide.
fn ground(line: &mut Line, theme: &Theme, plays: &Plays, after: i32) {
    let Some(reach) = plays.ground else { return };
    let button = line.letters(5, 16);
    if line.right - button - SLIDER - line.wide("Ground") - 10 - after < line.left {
        return;
    }
    line.right -= 4;
    let height = plays.picks.height();
    let text = if plays.picks.ground == 0 { "0.0".into() } else { format!("{height:+.1}") };
    line.end_wide(Kind::Flat(Font::Usual), &text, Some(Does::LevelGround), button);
    line.right -= 2;
    let at = Kind::Slider(reach.share(height) as f32);
    line.end_wide(at, "", Some(Does::Ground), SLIDER);
    line.right -= 2;
    line.end(Kind::Label(Font::Usual, theme.soft, Side::Left), "Ground", None);
}

/// How much room `slices` takes.
fn wide_of_slices(line: &Line) -> i32 {
    line.letters(11, 35) + line.letters(5, 16) + SLIDER + line.wide("Slice") + 10
}

/// What cuts the model open.
fn slices(line: &mut Line, theme: &Theme, sliced: Option<SliceTool>) {
    let Some(own) = sliced else { return };
    line.right -= 4;
    let choice = line.letters(11, 35);
    line.end_wide(Kind::Choice, own.with.name(), Some(Does::SlicesWith), choice);
    line.right -= 2;
    let flip = line.letters(5, 16);
    line.end_wide(Kind::Flat(Font::Usual), "Flip", Some(Does::FlipSlice), flip);
    line.right -= 2;
    line.end_wide(Kind::Slider(own.cut.amount() as f32), "", Some(Does::Slice), SLIDER);
    line.right -= 2;
    line.end(Kind::Label(Font::Usual, theme.soft, Side::Left), "Slice", None);
}

/// A choice of the player bar.
struct Choose {
    name: &'static str,
    shown: String,
    does: Does,
    width: i32,
    /// It gives way down to this.
    least: i32,
}

impl Choose {
    /// With its name and what is free around it.
    fn wide(&self, line: &Line) -> i32 {
        line.wide(self.name) + self.width + 18
    }
}

/// The one of `looks` that is the ruin; no state has that number.
pub const RUIN: i64 = i64::MIN;

/// What the box of states has to choose from: those of its people, and the ruin where the game has one.
pub fn looks(plays: &Plays) -> Vec<Choice> {
    let mut all = plays.states.clone();
    if plays.has_ruin {
        if all.is_empty() {
            all.push(Choice { id: plays.state, text: "Intact".into() });
        }
        all.push(Choice { id: RUIN, text: AS_RUIN.into() });
    }
    all
}

pub const AS_RUIN: &str = "Ruined";

/// What the object plays.
fn boxes(line: &Line, plays: &Plays) -> Vec<Choose> {
    let picked = plays.picks.sequence;
    let ship = plays.picks.ship.or(plays.ships.first().map(|own| own.id));
    let looks = looks(plays);
    let look = if plays.picks.is_ruin { RUIN } else { plays.state };
    let own = [
        ("Animation", &plays.sequences, picked, GAME_DEFAULT, Does::Sequences),
        ("State", &looks, Some(look), "", Does::States),
        (if plays.are_troops { "Troop" } else { "Ship" }, &plays.ships, ship, "", Does::Ships),
    ];
    let own = own.into_iter().filter(|own| !own.1.is_empty());
    let choose = |(name, all, shown, usual, does): (_, &Vec<Choice>, Option<i64>, &str, _)| {
        let longest = all.iter().map(|own| line.wide(&own.text)).max().unwrap_or(0);
        let width = longest.max(line.wide(usual)) + 35;
        let shown = all.iter().find(|own| Some(own.id) == shown);
        let shown = shown.map_or(usual, |own| &own.text).to_owned();
        let width = width.min(line.letters(34, 35));
        Choose { name, shown, does, width, least: width.min(line.letters(14, 35)) }
    };
    own.map(choose).collect()
}

fn show_boxes(line: &mut Line, theme: &Theme, boxes: Vec<Choose>) {
    // They give way before a menu is cut off.
    let label = Kind::Label(Font::Usual, theme.soft, Side::Left);
    let whole: i32 = boxes.iter().map(|own| own.wide(line)).sum();
    let many = boxes.len().max(1) as i32;
    let over = (whole - (line.right - line.left)).max(0);
    for own in boxes {
        line.put(label, own.name, None);
        line.left += 4;
        let width = (own.width - (over + many - 1) / many).max(own.least);
        line.put_wide(Kind::Choice, &own.shown, Some(own.does), width);
        line.left += 14;
    }
}

/// What the choice of an animation is called while nothing was picked.
pub const GAME_DEFAULT: &str = "Game default";

/// The least size of the window on a screen with so much *free* room and so many dots per inch: what
/// the bars need with letters of that size, but never more than the screen has.
pub fn least_size(free: &Rect, dpi: i32) -> [i32; 2] {
    let room = [free.right - free.left, free.bottom - free.top];
    let needs = [(800, 1080), (520, 680)];
    std::array::from_fn(|at| {
        let (least, most) = needs[at];
        room[at].clamp(least, most * dpi.max(96) / 96)
    })
}

#[cfg(test)]
mod tests {
    use super::super::look::THEMES;
    use super::*;

    #[test]
    fn asset_views_select_one_tab_and_only_the_active_3d_tab_resets_the_camera() {
        for (dpi, wide) in [(96, 1080), (144, 1286)] {
            let letters = Letters::new(dpi, true);
            for (asset, effects) in [("Anno 1800 Hospital", false), ("Anno 117 effects", true)] {
                let live = if effects { "3D (effects)" } else { "3D" };
                let source = What::Source;
                for (images, still, text, active) in [
                    (false, None, None, live),
                    (false, Some(true), None, "Blender render"),
                    (true, Some(false), None, "Images"),
                    (false, Some(false), Some(source), source.title()),
                    (false, Some(false), None, live),
                ] {
                    let mut parts = Vec::new();
                    object(
                        &mut parts,
                        (&letters, &THEMES[0]),
                        (wide, 0),
                        (&asset.repeat(15), "object.cfg", None),
                        ((true, true, images), false),
                        ((text, false), (Some(effects), still)),
                        (None, [true, true]),
                    );
                    let selected: Vec<_> = parts
                        .iter()
                        .filter(|p| p.kind == Kind::Segment(true))
                        .map(|p| p.text.as_str())
                        .collect();
                    assert_eq!(selected, [active]);
                    assert!(!parts.iter().any(|p| p.text == "Live 3D"));
                    let button = parts.iter().find(|p| p.text == live).unwrap();
                    let action = if active == live { Does::ResetCamera } else { Does::Model };
                    assert_eq!(button.does, Some(action));
                    assert!(button.hint.is_some());
                    let mut places: Vec<_> =
                        parts.iter().filter(|p| !p.text.is_empty()).map(|p| p.place).collect();
                    places.sort_by_key(|p| p.left);
                    assert!(places.iter().all(|p| p.left < p.right && p.right <= wide));
                    assert!(places.windows(2).all(|p| p[0].right <= p[1].left));
                }
            }
        }
    }

    #[test]
    fn what_the_details_bar_cuts_is_told_by_its_hint() {
        let letters = Letters::new(96, false);
        let summary = "120,000 triangles · 14 textured materials";
        let hint = "Drag: turn · Wheel: zoom";
        let lay = |wide, notes: &[String]| {
            let mut parts = Vec::new();
            details(&mut parts, (&letters, &THEMES[0]), (wide, 1000), (summary, notes, hint));
            parts.retain(|own| matches!(own.kind, Kind::Label(..)));
            parts.sort_by_key(|own| own.place.left);
            assert!(parts.windows(2).all(|own| own[0].place.right <= own[1].place.left));
            parts
        };
        let all = lay(1900, &[]);
        assert_eq!([&*all[0].text, &*all[1].text], [summary, hint]);
        assert!(all.iter().all(|own| own.hint.is_none()));
        let all = lay(240, &[]);
        assert!(all.iter().all(|own| own.text.ends_with('…')));
        assert_eq!(all[0].hint.as_deref(), Some(summary));
        assert_eq!(all[1].hint.as_deref(), Some(hint));
        let notes: Vec<String> = (0..14).map(|own| format!("NOT FOUND: {own}")).collect();
        assert_eq!(lay(1900, &notes[..1])[1].text, "ⓘ 1 note");
        let all = lay(1900, &notes);
        assert_eq!(all[1].text, "ⓘ 14 notes");
        let told = all[1].hint.as_deref().unwrap();
        assert_eq!((told.lines().count(), told.lines().last()), (13, Some("and 2 more")));
    }

    #[test]
    fn a_long_message_at_the_top_is_told_by_its_hint() {
        let letters = Letters::new(96, false);
        let says = "The archive cannot be read: ".repeat(12);
        let of = |wide| {
            let mut parts = Vec::new();
            top(&mut parts, (&letters, &THEMES[0]), wide, (Page::Assets, "Anno 117", &says));
            parts.pop().expect("the message is the last of them")
        };
        assert_eq!(of(1000).hint.as_deref(), Some(says.as_str()));
        assert!(of(1000).text.ends_with('…'));
        assert!(of(9000).hint.is_none());
    }

    #[test]
    fn the_tools_stand_in_the_order_of_python() {
        let plays = Plays::default();
        let own = Playing {
            rests: false,
            moves: true,
            opened: Some(Opened::default()),
            sliced: Some(SliceTool::default()),
            has_ground: true,
            plays: &plays,
            pace: 100,
            is_edited: Some(true),
            is_scene: true,
        };
        let letters = Letters::new(96, false);
        for (wide, is_beside) in [(3000, true), (1100, false)] {
            let mut parts = Vec::new();
            player(&mut parts, (&letters, &THEMES[0]), (wide, 1000), &own);
            parts.sort_by_key(|own| (own.place.top, own.place.left));
            let at = |does: Does| parts.iter().position(|own| own.does == Some(does)).unwrap();
            let arrange = Does::Scene(crate::desk::scenes::Act::Arrange);
            let mut order = vec![arrange, Does::Compares, Does::Text(What::Changes), Does::Explode];
            order.extend([Does::Shows, Does::Tree(tree::Act::Shows), Does::SoundMenu]);
            order.extend([Does::LightMenu, Does::LookMenu, Does::FullScreen, Does::Keys]);
            let order: Vec<_> = order.into_iter().map(at).collect();
            assert!(order.is_sorted(), "{wide}: {order:?}");
            // Between them where there is room, else in the row above.
            let slice = at(Does::Slice);
            let is_between =
                at(Does::Tree(tree::Act::Shows)) < slice && slice < at(Does::SoundMenu);
            assert_eq!(is_between, is_beside);
            assert_eq!(slice < at(arrange), !is_beside);
        }
    }

    #[test]
    fn the_window_never_needs_more_than_its_screen_has() {
        let screen = |right, bottom| Rect { right, bottom, ..Rect::default() };
        // A large screen: what the bars need, by the size of the letters.
        assert_eq!(least_size(&screen(3840, 2112), 96), [1080, 680]);
        assert_eq!(least_size(&screen(3840, 2112), 144), [1620, 1020]);
        // A smaller one with large letters: all of it, not more.
        assert_eq!(least_size(&screen(1920, 1140), 192), [1920, 1140]);
        // One that says nothing.
        assert_eq!(least_size(&screen(0, 0), 96), [800, 520]);
    }

    #[test]
    fn everything_stays_in_the_narrowest_window() {
        let choice = |id, text: &str| Choice { id, text: text.into() };
        let plays = Plays {
            sequences: vec![choice(1, "Work Neutral 1 (default) · 13.3 s"), choice(2, "Idle")],
            loops: Some(Loop { length: 125.0, lead: 0.0 }),
            ..Plays::default()
        };
        for (dpi, wide) in [(96, 1080), (144, 1620), (144, 1286), (192, 2160)] {
            let letters = Letters::new(dpi, false);
            for (is_open, is_cut) in [(false, false), (true, false), (false, true), (true, true)] {
                let own = Playing {
                    rests: false,
                    moves: true,
                    opened: is_open.then(Opened::default),
                    sliced: is_cut.then(SliceTool::default),
                    has_ground: true,
                    plays: &plays,
                    pace: 100,
                    is_edited: Some(true),
                    is_scene: true,
                };
                let mut parts = Vec::new();
                player(&mut parts, (&letters, &THEMES[0]), (wide, 1000), &own);
                let mut places: Vec<_> = parts[2..].iter().map(|own| own.place).collect();
                places.sort_by_key(|own| (own.top, own.left));
                let told = format!("{dpi} dpi, {wide} wide, open {is_open}, cut {is_cut}");
                let is_in = |own: &Rect| own.left >= 8 && own.right <= wide - 8;
                assert!(places.iter().all(is_in), "{told}");
                assert!(places.iter().all(|own| own.left < own.right), "{told}");
                let is_apart =
                    |own: &[Rect]| own[0].top != own[1].top || own[0].right <= own[1].left;
                assert!(places.windows(2).all(is_apart), "{told}");
            }
        }
    }

    #[test]
    fn a_soldier_has_troops_and_a_hull_has_ships() {
        let choice = |id, text: &str| Choice { id, text: text.into() };
        let ships = vec![choice(1, "One (1)"), choice(2, "Two (2)")];
        for (are_troops, name) in [(true, "Troop"), (false, "Ship")] {
            let plays = Plays { ships: ships.clone(), are_troops, ..Plays::default() };
            let letters = Letters::new(96, false);
            let mut parts = Vec::new();
            let line = Line { parts: &mut parts, letters: &letters, left: 8, right: 900, top: 4 };
            let own = boxes(&line, &plays);
            assert_eq!(own.iter().map(|own| own.name).collect::<Vec<_>>(), [name]);
        }
    }

    #[test]
    fn nothing_in_the_player_bar_lies_over_another_part() {
        let choice = |id, text: &str| Choice { id, text: text.into() };
        let plays = Plays {
            sequences: vec![choice(1, "Work Neutral 1 (default) · 13.3 s"), choice(2, "Idle")],
            states: vec![choice(0, "Default"), choice(1, "LowProductivity")],
            loops: Some(Loop { length: 125.0, lead: 0.0 }),
            ..Plays::default()
        };
        let none = Plays::default();
        let letters = Letters::new(96, false);
        for (wide, plays, rows) in [(1900, &plays, 1), (900, &plays, 2), (900, &none, 1)] {
            for (opened, sliced) in [
                (None, None),
                (Some(Opened::default()), None),
                (None, Some(SliceTool::default())),
                (Some(Opened::default()), Some(SliceTool::default())),
            ] {
                let is_exploded = opened.is_some() || sliced.is_some();
                let mut parts = Vec::new();
                let (rests, moves, pace, is_edited) = (false, true, 50, None);
                let has_ground = true;
                let is_scene = false;
                let own = Playing {
                    rests,
                    moves,
                    opened,
                    sliced,
                    has_ground,
                    plays,
                    pace,
                    is_edited,
                    is_scene,
                };
                let top = player(&mut parts, (&letters, &THEMES[0]), (wide, 1000), &own);
                let is_two = top < 1000 - letters.high - 9;
                assert!(is_two == (rows == 2) || is_exploded, "{wide} {top}");
                let mut places: Vec<_> = parts[2..].iter().map(|own| own.place).collect();
                places.sort_by_key(|own| (own.top, own.left));
                for pair in places.windows(2) {
                    let is_apart = pair[0].top != pair[1].top || pair[0].right <= pair[1].left;
                    assert!(
                        is_apart,
                        "{wide} {is_exploded}: {:?}",
                        pair.iter().map(|own| (own.left, own.right, own.top)).collect::<Vec<_>>()
                    );
                }
                assert!(places.iter().all(|own| own.left >= 8 && own.right <= wide - 8));
                assert_eq!(
                    parts.iter().any(|own| own.does == Some(Does::Goto)),
                    plays.loops.is_some()
                );
                let steps = parts.iter().filter(|own| own.does == Some(Does::Frame(true)));
                assert_eq!(steps.count(), usize::from(plays.loops.is_some()));
            }
        }
    }
    #[test]
    fn the_hint_ends_with_how_the_sequence_runs() {
        let own = Timing { sequence: Some(3000), speed: 1.5, scale: 2.0, is_looped: true };
        assert_eq!(timed(&own), " · sequence 3000 at 1.50x · scale 2.00 · looped");
        let plain = Timing { sequence: Some(1000), speed: 1.0, scale: 1.0, is_looped: false };
        assert_eq!(timed(&plain), " · sequence 1000 · once");
        assert_eq!(timed(&Timing { sequence: None, ..own }), "");
    }

    #[test]
    fn the_play_button_is_there_only_where_something_plays() {
        let (plays, letters) = (Plays::default(), Letters::new(96, false));
        let buttons = |moves: bool| {
            let own = Playing {
                rests: false,
                moves,
                opened: None,
                sliced: None,
                has_ground: false,
                plays: &plays,
                pace: 100,
                is_edited: None,
                is_scene: false,
            };
            let mut parts = Vec::new();
            player(&mut parts, (&letters, &THEMES[0]), (1600, 1000), &own);
            // Nothing of it has a length here, so there is no step either.
            assert!(!parts.iter().any(|own| own.does == Some(Does::Frame(true))));
            parts.iter().filter(|own| matches!(own.does, Some(Does::Play))).count()
        };
        assert_eq!((buttons(true), buttons(false)), (1, 0));
    }
}
