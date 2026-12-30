//! The small hint that comes when the mouse rests on a control (app/tooltip.py).
use std::cell::{Cell, RefCell};
use std::ptr::{null, null_mut};
use std::time::Instant;

use super::checks::Task;
use super::does::{Does, Page};
use super::extract::Act;
use super::look::{Font, Letters, Theme};
use super::part::{Brush, Side};
use super::popup::{class, free_at};
use super::texts::What;
use crate::journal::Log;
use crate::slice_tool;
use crate::system::*;

pub const RESTS_MS: u32 = 500; // passing over a bar shows nothing
pub const NEXT_WITHIN_MS: u128 = 600; // after one hint its neighbour's comes at once
const WRAP: i32 = 340;
/// WS_EX_NOACTIVATE, TOOLWINDOW, TOPMOST. The mouse can rest on it: it stays then, as the hint
/// of the Python window does (app/tooltip.py).
const NOT_ACTIVE: u32 = 0x0800_0000 | 0x80 | 0x8;
/// How often a hint looks whether the mouse that was on it has gone (LEAVE_MS of app/tooltip.py).
const LEAVE_MS: u32 = 150;
const LEFT: usize = 1; // its timer

const DIRECTIONS: &str = "How the parts go apart:
Layers: the floors rise off each other
Floor plans: the upper floors stand beside the house
Outward: away from the largest part, no further than needed
Around: level, away from the upright axis
Every way: away from the middle, down too
Upward: one above the other
Spiral: up a winding stair
Sideways: in a row along the short side
Lengthways: in a row along the long side
Diagonal: up and sideways, like stairs
Laid out: every piece in rows on the ground";

pub const SEARCH: &str =
    "Search by name, GUID or wildcard. Filters as you type; Enter applies now.";
pub const TYPES: &str =
    "Comma-separated extensions to list (empty = every file). Press Enter to apply.";

/// What it says about what a click there does; "": nothing.
pub fn about(does: Does) -> &'static str {
    match does {
        Does::Menu => "Menu: output folder, extraction, programs, appearance, help (Alt+F).",
        Does::Open(Page::Assets) => "",
        Does::Games => "Game shown. Another folder: ☰ > Games and programs.",
        Does::List => {
            "Show or hide the asset list (Ctrl+B). Closing returns full width to the preview."
        }
        Does::ClearSearch => "Clear the search (Esc).",
        Does::Kinds => "Which kind of file to list.",
        Does::Builds(false) => "Everything that is in the game files.",
        Does::Builds(true) => "What a player can build, in the order of the game's own menu.",
        Does::Outside(super::outside::Act::File) => {
            "A .cfg of a mod or of your own; what it names is looked for beside it and in the game."
        }
        Does::Outside(super::outside::Act::Folder) => {
            "The folder of a mod: its files lie over the game's until you go back."
        }
        Does::Outside(super::outside::Act::Beside) => {
            "One ground, one light: between the buildings of the game that are nearest to it."
        }
        Does::Outside(super::outside::Act::Style) => {
            "What will not work, what stands out and what fits: only the mod's own files are judged."
        }
        Does::Outside(super::outside::Act::Copies) => "The last comparison as text, to send it on.",
        Does::Outside(super::outside::Act::Back) => "Only the files of the game again.",
        Does::Building(super::building::Act::Shown) => {
            "What you choose in the list hangs on the mouse, over the tiles of the game: a click \
             builds it. What stands there is the scene: Save, Undo and Arrange go with it."
        }
        Does::Building(super::building::Act::Done) => {
            "The tiles go; what you built stays, as the scene."
        }
        Does::Plot(super::plot::Act::Clears) => "Take away all that you laid here",
        Does::Plot(super::plot::Act::Done) => "The tiles go; what you laid stays and is kept.",
        Does::Plot(super::plot::Act::Kinds) => "Which module you lay, and how many the game allows",
        Does::BuildsIcons(true) => "With the icons of the game's build menu.",
        Does::BuildsIcons(false) => "As a list of names that open row by row.",
        Does::Regions => "The region whose build menu is shown.",
        Does::Choices(super::filters::FOLDER) => {
            "Choose a detected folder path (including descendants), or type a custom path prefix.\n\
             Type a part of the name, then press ↓ to choose or Enter to use it."
        }
        Does::Choices(super::filters::ARCHIVE) => {
            "Choose a winning archive or type an archive glob such as data*.rda.\n\
             Type a part of the name, then press ↓ to choose."
        }
        Does::Choices(_) => "Type a part of the name, then press ↓ to choose.",
        Does::EndFilter(_) => "Click to show everything again.",
        Does::Paths => "Show archive paths instead of readable asset names.",
        Does::Sections => "Group the list by the sections of the game.",
        Does::Filters => "Narrow large result sets by file extension and archive.",
        Does::Thumbnails => "Show a thumbnail grid of the first 24 images in the current list.",
        Does::Still => "Still picture rendered by Blender.",
        Does::ImageKinds => "Which images to show: only the colors, the normal maps and so on.",
        Does::HideLow => {
            "Models ship in up to 5 detail levels: _lod0 is full detail, _lod1–_lod4 are simpler \
             copies the game uses when zoomed out. Hiding them keeps one row per model; previews \
             always use the best one."
        }
        Does::Info => {
            "What the game says about this object: cost, production, region, and where its goods \
             come from (I)."
        }
        Does::Models => "The model of the object that is on show, or all of it.",
        Does::More => "Open in Blender, export, what Extract saves, show one model, inspect.",
        Does::Play => "Play or pause (Space).",
        Does::Frame(_) => "One step on, and hold there (Right; back: Left).",
        Does::Goto => "Where the animation is; pull it to another moment.",
        Does::Sequences => "What the object plays.",
        Does::States => "What its people and animals do, or what is left of it as a ruin.",
        Does::Ships => {
            "What it can be: a ship or skin built on this hull, or a troop of this soldier."
        }
        Does::Ground => {
            "How high the ground under the object lies. It keeps its own height; its foundation and \
             outer stairs are built for lower ground."
        }
        Does::LevelGround => "The ground at the height of the object again.",
        Does::Explode => {
            "Take the model apart. Where it has several parts, they move apart first, then each \
             opens into its floors or pieces. E opens and closes it."
        }
        Does::Directions => DIRECTIONS,
        Does::Together => "Put the model together again.",
        Does::Turntable => "Turn the model slowly by itself (T). It waits while you drag.",
        Does::Slice => slice_tool::TIP,
        Does::FlipSlice => slice_tool::FLIP_TIP,
        Does::SlicesWith => slice_tool::DIRECTION_TIP,
        Does::Shows => {
            "Play an effect: the model appears as a hologram, is put together piece by piece, or \
             is taken apart. A film camera goes along. Esc skips it."
        }
        Does::Tree(super::tree::Act::Shows) => {
            "List the building, its floors, pieces and small things. Click a row to find it in \
             the picture, double-click to open it alone."
        }
        Does::LightMenu => "How the object is lit.",
        Does::Compares => "The scene saved in Blender, or the object that it was made of.",
        Does::Text(What::Changes) => "What was changed in Blender.",
        Does::SoundMenu => "The sounds that the object makes in the game.",
        Does::LookMenu => "Camera, detail, parts and inspection, with their keys.",
        Does::FullScreen => "Full screen (F11, Esc to leave).",
        Does::Keys => "Mouse and keyboard: turn, move, zoom and the rest (?).",
        Does::Extract(act) => of_extract(act),
        Does::Arrange(super::arrange::Act::LineUp) => {
            "Put all objects in one row, from left to right."
        }
        _ => "",
    }
}

fn of_extract(act: Act) -> &'static str {
    match act {
        Act::Object => {
            "Save this object with its models and textures in the folder of the Extract page."
        }
        Act::Images => "Save the images of the selected object or folder.",
        Act::Selected => "Extract only the files selected in the list.",
        Act::ProfileSizes => "Show the ready-made profiles with their file counts and sizes.",
        Act::FolderSizes => "Show the largest folders and files in the merged archive view.",
        Act::Looks(task) => of_task(task),
        _ => "",
    }
}

fn of_task(task: Task) -> &'static str {
    match task {
        Task::Order => "Show archive load order and live/deleted counts from the game index.",
        Task::Index => "Compare layered load order against the game index path by path.",
        Task::InAssets => "Search for this on the Assets page.",
        Task::Named => "Has every .cfg of an extracted folder the files it names?",
        Task::Budget => "Audit the 32-byte descriptor chain and byte budget across archives.",
        Task::WritesSums => "Create _checksums.sha1 in an extracted folder.",
        Task::VerifiesSums => "Verify an extracted folder against its _checksums.sha1 file.",
        Task::Opens(Log::Everything) => "Open logs/debug.log.",
        Task::Opens(Log::LastObject) => {
            "The last opened object's trace: problems first, then every step."
        }
        Task::ReportsFolder => "Saved reports.",
        Task::CacheFolder => "The local index and preview cache.",
        Task::ClearsCaches => {
            "Clear archive indexes, material maps, converted previews and the pictures of the \
             start screen. They are rebuilt when needed."
        }
        Task::LooksAgain => "Look for Blender and the converters again.",
        _ => "",
    }
}

/// The hints of a small window that has its own: the card, the panel of a scene.
#[derive(Default)]
pub struct Resting {
    hint: RefCell<Option<Box<Hint>>>,
    gone: Cell<Option<Instant>>,
    /// What the mouse is over, by a number of that window.
    over: Cell<Option<usize>>,
}

impl Resting {
    /// The timer of that window that brings the hint.
    pub const TIMER: usize = 0x7E57;

    /// The mouse is over that now.
    pub fn moves(&self, window: Pointer, over: Option<usize>) {
        let (keeps, is_gone) = match &*self.hint.borrow() {
            Some(own) => (own.keeps(), !own.is_seen()),
            None => (false, false),
        };
        // The mouse went from the control onto its hint: both stay.
        if over.is_none() && keeps {
            return;
        }
        if self.over.replace(over) == over && !is_gone {
            return;
        }
        self.ends(window);
        if over.is_some() {
            let is_next =
                self.gone.get().is_some_and(|own| own.elapsed().as_millis() < NEXT_WITHIN_MS);
            unsafe { SetTimer(window, Self::TIMER, if is_next { 1 } else { RESTS_MS }, null()) };
        }
    }

    /// Put it away; it comes again when the mouse goes to something else.
    pub fn ends(&self, window: Pointer) {
        unsafe { KillTimer(window, Self::TIMER) };
        if self.hint.take().is_some() {
            self.gone.set(Some(Instant::now()));
        }
    }

    /// The timer has come: what the mouse is over.
    pub fn rested(&self, window: Pointer) -> Option<usize> {
        unsafe { KillTimer(window, Self::TIMER) };
        self.over.get()
    }

    /// Show *text* for that *place* in the window.
    pub fn shows(
        &self,
        window: Pointer,
        text: &str,
        (theme, letters): (&'static Theme, Letters),
        place: Rect,
    ) {
        if !text.is_empty() {
            let own = Hint::show(window, text, theme, letters, on_screen(window, place));
            self.hint.replace(Some(own));
        }
    }
}

/// Where that *place* in a window is on the screen.
pub fn on_screen(window: Pointer, place: Rect) -> Rect {
    let mut from = Point { x: place.left, y: place.top };
    let mut to = Point { x: place.right, y: place.bottom };
    unsafe {
        ClientToScreen(window, &mut from);
        ClientToScreen(window, &mut to);
    }
    Rect { left: from.x, top: from.y, right: to.x, bottom: to.y }
}

/// Whether the mouse is in that part of the screen.
fn holds_mouse(place: &Rect) -> bool {
    let mut at = Point { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut at) };
    (place.left..place.right).contains(&at.x) && (place.top..place.bottom).contains(&at.y)
}

#[link(name = "user32")]
unsafe extern "system" {
    fn IsWindowVisible(window: Pointer) -> i32;
}

pub struct Hint {
    window: Pointer,
    lines: Vec<String>,
    theme: &'static Theme,
    letters: Letters,
    /// Where its control is on the screen.
    of: Rect,
    /// The mouse has been on the hint itself.
    was_on: Cell<bool>,
}

impl Hint {
    /// Shows *text* under the control *of* the screen, above it when there is no space.
    pub fn show(
        owner: Pointer,
        text: &str,
        theme: &'static Theme,
        letters: Letters,
        of: Rect,
    ) -> Box<Self> {
        let lines = letters.lines(text, WRAP);
        let most = lines.iter().map(|own| letters.wide(own, Font::Usual)).max().unwrap_or(0);
        let across = most + 2 * 9 + 2;
        let high = lines.len() as i32 * letters.line + 2 * 6 + 2;
        let room = free_at(of.left, of.top);
        let x = (of.left + 18).min(room.right - across - 12).max(room.left + 8);
        let mut y = of.bottom + 6;
        if y + high + 12 > room.bottom {
            y = (of.top - high - 6).max(room.top + 8);
        }
        let was_on = Cell::new(false);
        let mut own = Box::new(Self { window: null_mut(), lines, theme, letters, of, was_on });
        let (class, none) = (class("AnnoHint", answers), null_mut());
        unsafe {
            let (class, module) = (class.as_ptr(), GetModuleHandleW(null()));
            let style = 0x8000_0000; // WS_POPUP
            own.window = CreateWindowExW(
                NOT_ACTIVE,
                class,
                null(),
                style,
                x,
                y,
                across,
                high,
                owner,
                none,
                module,
                none,
            );
            SetWindowLongPtrW(own.window, USER_DATA, &raw const *own as isize);
            ShowWindow(own.window, 4); // SW_SHOWNOACTIVATE
            SetTimer(own.window, LEFT, LEAVE_MS, null());
        }
        own
    }

    fn place(&self) -> Rect {
        let mut place = Rect::default();
        unsafe { GetWindowRect(self.window, &mut place) };
        place
    }

    /// It has not put itself away.
    pub fn is_seen(&self) -> bool {
        unsafe { IsWindowVisible(self.window) != 0 }
    }

    /// The mouse is on it: who shows it leaves it there.
    pub fn keeps(&self) -> bool {
        self.is_seen() && holds_mouse(&self.place())
    }

    /// Every `LEAVE_MS`: once the mouse was on it and is now neither on it nor on its control,
    /// it goes. As long as the mouse was only on the control, the window of that decides.
    fn looks(&self) {
        if holds_mouse(&self.place()) {
            self.was_on.set(true);
        } else if self.was_on.get() && !holds_mouse(&self.of) {
            self.goes();
        }
    }

    fn goes(&self) {
        unsafe {
            KillTimer(self.window, LEFT);
            ShowWindow(self.window, 0); // SW_HIDE
        }
    }

    fn draw(&self, device: Pointer, whole: Rect) {
        let brush = Brush { device, theme: self.theme, letters: &self.letters };
        brush.frame(whole, self.theme.line, self.theme.panel);
        for (number, line) in self.lines.iter().enumerate() {
            let top = 7 + number as i32 * self.letters.line;
            let place = Rect { left: 10, top, right: whole.right, bottom: top + self.letters.line };
            brush.text(line, place, Font::Usual, self.theme.text, Side::Left);
        }
    }
}

impl Drop for Hint {
    fn drop(&mut self) {
        unsafe {
            SetWindowLongPtrW(self.window, USER_DATA, 0);
            DestroyWindow(self.window);
        }
    }
}

unsafe extern "system" fn answers(window: Pointer, kind: u32, word: usize, long: isize) -> isize {
    unsafe {
        let hint = (GetWindowLongPtrW(window, USER_DATA) as *const Hint).as_ref();
        match (kind, hint) {
            (PAINT, Some(hint)) => paints(window, |device, whole| hint.draw(device, whole)),
            (PAINT_BACKGROUND, _) => return 1,
            (TIMER, Some(hint)) if word == LEFT => hint.looks(),
            // A click on it puts it away and does nothing else.
            (LEFT_DOWN | RIGHT_DOWN, Some(hint)) => hint.goes(),
            _ => return DefWindowProcW(window, kind, word, long),
        }
    }
    0
}
