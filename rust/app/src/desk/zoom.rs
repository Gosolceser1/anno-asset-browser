//! One picture to look at closely: the wheel zooms, dragging moves, and each colour channel can be
//! seen alone, as the games pack data in them (app/image_view.py).
use std::cell::{Cell, RefCell};

use anno_render::unpacked::Pixels;

use super::icons::sheet;
use super::part::Brush;
use crate::system::*;

const STEP: f64 = 1.25; // one turn of the wheel
const CLOSEST: f64 = 32.0; // pixels of the screen for one of the picture
const LARGER: f64 = 4.0; // a small one is not blown up more than that by itself
const SHARP: f64 = 2.0; // from here on the pixels stay squares
const ALPHA: usize = 3;
pub const HELP: &str = "Wheel: zoom · Drag: move · Double-click: fit · Ctrl+C: copy";
/// What is shown: all, or one of red, green, blue, alpha.
pub const CHANNELS: [(&str, Option<usize>); 5] =
    [("All", None), ("R", Some(0)), ("G", Some(1)), ("B", Some(2)), ("A", Some(ALPHA))];

/// What the buttons under the picture do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Channel(Option<usize>),
    Fit,
    /// One pixel of the screen for each of the game's file.
    One,
}

/// How a picture stands in its room: its scale, and its corner there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    zoom: f64,
    corner: [f64; 2],
    /// All of it, as large as the room is.
    fits: bool,
}

impl Default for Look {
    fn default() -> Self {
        Self { zoom: 1.0, corner: [0.0; 2], fits: true }
    }
}

/// The scale at which all of it is seen.
fn fitted(size: [f64; 2], room: [f64; 2]) -> f64 {
    (room[0] / size[0]).min(room[1] / size[1]).min(LARGER)
}

/// Its corner so that it is in the middle, or leaves no empty edge.
fn kept(corner: f64, long: f64, room: f64) -> f64 {
    if long <= room { (room - long) / 2.0 } else { corner.clamp(room - long, 0.0) }
}

impl Look {
    /// What is at *at* stays there.
    fn zooms(&mut self, at: [f64; 2], by: f64, least: f64) {
        let new = (self.zoom * by).max(least).min(CLOSEST);
        self.corner = [0, 1].map(|own| at[own] - (at[own] - self.corner[own]) * new / self.zoom);
        self.zoom = new;
        self.fits = new <= least;
    }

    fn settles(&mut self, size: [f64; 2], room: [f64; 2]) {
        if self.fits {
            self.zoom = fitted(size, room);
        }
        self.corner = [0, 1].map(|own| kept(self.corner[own], size[own] * self.zoom, room[own]));
    }
}

/// The picture for Windows, as one of the channels shows it.
struct Sheet {
    bitmap: Pointer,
    shows: (Option<usize>, u32),
}

impl Drop for Sheet {
    fn drop(&mut self) {
        DeleteObject(self.bitmap);
    }
}

#[derive(Default)]
pub struct Zoom {
    look: Cell<Look>,
    channel: Cell<Option<usize>>,
    place: Cell<Rect>,
    /// How large the picture is that is held, and how wide the game's file.
    size: Cell<[f64; 2]>,
    source: Cell<f64>,
    held: Cell<Option<[f64; 2]>>,
    sheet: RefCell<Option<Sheet>>,
}

/// Blue, green and red of what is seen; what is see-through shows *back*.
fn seen(own: [u8; 4], channel: Option<usize>, is_solid: bool, back: [u8; 3]) -> [u8; 4] {
    if let Some(channel) = channel {
        let own = own[channel];
        return [own, own, own, 255];
    }
    let share = if is_solid { 255 } else { u32::from(own[ALPHA]) };
    let mixed = |at: usize| {
        let sum = u32::from(own[at]) * share + u32::from(back[at]) * (255 - share);
        ((sum + 127) / 255) as u8
    };
    [mixed(2), mixed(1), mixed(0), 255]
}

fn has_alpha(own: &Pixels) -> bool {
    own.own.iter().any(|own| own[ALPHA] != 255)
}

/// The choices for a picture: alpha only when it says something.
pub fn channels(own: &Pixels) -> &'static [(&'static str, Option<usize>)] {
    &CHANNELS[..if has_alpha(own) { CHANNELS.len() } else { ALPHA + 1 }]
}

impl Zoom {
    /// Another picture. One of the same object keeps the place that is looked at.
    pub fn begins(&self) {
        self.look.take();
        self.channel.take();
        self.another();
    }

    /// Its pixels are others now.
    pub fn another(&self) {
        self.held.take();
        self.sheet.take();
    }

    /// Opaque pictures have no A button. Reset on arrival so even a copy
    /// before the next layout uses All. Other channel choices remain valid.
    pub fn loaded(&self, pixels: Option<&Pixels>) {
        self.another();
        if self.channel.get() == Some(ALPHA) && pixels.is_some_and(|own| !has_alpha(own)) {
            self.channel.take();
        }
    }

    pub fn channel(&self) -> Option<usize> {
        self.channel.get()
    }

    /// It stands there from now on; *source*: how wide the game's file is. What it is, in words.
    pub fn stands(&self, own: &Pixels, source: [u32; 2], place: Rect) -> String {
        let size = [own.across, own.down].map(|own| own.max(1) as f64);
        self.place.set(place);
        let before = self.size.replace(size);
        let mut look = self.look.get();
        if !look.fits && before != size && before[0] > 0.0 {
            look.zoom *= before[0] / size[0]; // the same place of another picture
        }
        look.settles(size, self.room());
        self.look.set(look);
        self.source.set(f64::from(source[0].max(1)));
        let percent = 100.0 * look.zoom * size[0] / self.source.get();
        format!("{} × {} · {percent:.0} %", source[0], source[1])
    }

    fn room(&self) -> [f64; 2] {
        let Rect { left, top, right, bottom } = self.place.get();
        [f64::from((right - left).max(1)), f64::from((bottom - top).max(1))]
    }

    fn zooms(&self, at: [f64; 2], by: f64) {
        let mut look = self.look.get();
        look.zooms(at, by, fitted(self.size.get(), self.room()).min(1.0));
        self.look.set(look);
    }

    pub fn does(&self, act: Act) {
        match act {
            Act::Channel(own) => self.channel.set(own),
            Act::Fit => self.look.set(Look { fits: true, ..self.look.get() }),
            Act::One => {
                let to = self.source.get() / self.size.get()[0].max(1.0);
                self.zooms(self.room().map(|own| own / 2.0), to / self.look.get().zoom);
            }
        }
    }

    fn inside(&self, x: i32, y: i32) -> [f64; 2] {
        let place = self.place.get();
        [f64::from(x - place.left), f64::from(y - place.top)]
    }

    pub fn turns_wheel(&self, x: i32, y: i32, lines: isize) {
        let notches = lines as f64 / f64::from(super::wheel::LINES);
        self.zooms(self.inside(x, y), STEP.powf(notches));
    }

    /// The mouse takes it, moves it, and lets it go.
    pub fn takes(&self, x: i32, y: i32) {
        let (at, corner) = (self.inside(x, y), self.look.get().corner);
        self.held.set(Some([at[0] - corner[0], at[1] - corner[1]]));
    }

    /// False: it is not held.
    pub fn drags(&self, x: i32, y: i32) -> bool {
        let Some(held) = self.held.get() else { return false };
        let (at, mut look) = (self.inside(x, y), self.look.get());
        look.corner = [at[0] - held[0], at[1] - held[1]];
        look.settles(self.size.get(), self.room());
        self.look.set(look);
        true
    }

    pub fn is_held(&self) -> bool {
        self.held.get().is_some()
    }

    pub fn is_let_go(&self) -> bool {
        self.held.take().is_some()
    }

    /// *is_solid*: alpha is data, so all shows the colours without it.
    pub fn draw(&self, on: &Brush, own: &Pixels, is_solid: bool) {
        let (back, channel) = (on.theme.field, self.channel.get());
        let mut sheet_of = self.sheet.borrow_mut();
        if sheet_of.as_ref().is_none_or(|own| own.shows != (channel, back)) {
            let colors = [0, 8, 16].map(|shift| (back >> shift) as u8);
            let pixels: Vec<u8> =
                own.own.iter().flat_map(|own| seen(*own, channel, is_solid, colors)).collect();
            *sheet_of = sheet(&pixels, [own.across as i32, own.down as i32])
                .map(|bitmap| Sheet { bitmap, shows: (channel, back) });
        }
        let Some(sheet) = &*sheet_of else { return };
        let (place, look, room) = (self.place.get(), self.look.get(), self.room());
        // Only what is seen of it, whole pixels of the picture at its edges.
        let size = self.size.get();
        let first = [0, 1].map(|own| (-look.corner[own] / look.zoom).max(0.0).floor());
        let last = [0, 1]
            .map(|own| (((room[own] - look.corner[own]) / look.zoom).floor() + 1.0).min(size[own]));
        let to = |own: usize, at: f64| (look.corner[own] + at * look.zoom).round() as i32;
        let from = first.map(|own| own as i32);
        let many = [0, 1].map(|own| (last[own] - first[own]) as i32);
        let (left, top) = (to(0, first[0]), to(1, first[1]));
        let (wide, high) = (to(0, last[0]) - left, to(1, last[1]) - top);
        {
            SaveDC(on.device);
            IntersectClipRect(on.device, place.left, place.top, place.right, place.bottom);
            let device = CreateCompatibleDC(on.device);
            let before = SelectObject(device, sheet.bitmap);
            // COLORONCOLOR leaves squares, HALFTONE takes the middle of what falls together.
            SetStretchBltMode(on.device, if look.zoom >= SHARP { 3 } else { 4 });
            StretchBlt(
                on.device,
                place.left + left,
                place.top + top,
                wide.max(1),
                high.max(1),
                device,
                from[0],
                from[1],
                many[0],
                many[1],
                0x00CC_0020, // SRCCOPY
            );
            SelectObject(device, before);
            DeleteDC(device);
            RestoreDC(on.device, -1);
        }
    }

    /// For the clipboard: the whole picture as it is chosen, the lowest row first. What is
    /// see-through stays so: the clipboard puts it on white for programs that do not know that.
    pub fn copied(&self, own: &Pixels, is_solid: bool) -> Vec<[u8; 4]> {
        let channel = self.channel.get();
        let rows = own.own.chunks_exact(own.across.max(1)).rev();
        rows.flatten()
            .map(|&own| {
                if channel.is_none() && !is_solid {
                    return own;
                }
                let [blue, green, red, _] = seen(own, channel, is_solid, [255; 3]);
                [red, green, blue, 255]
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_one_is_not_blown_up_without_end_and_a_large_one_fits() {
        assert_eq!(fitted([64.0, 64.0], [1000.0, 900.0]), 4.0);
        assert_eq!(fitted([2048.0, 1024.0], [1024.0, 1024.0]), 0.5);
    }

    #[test]
    fn what_is_under_the_mouse_stays_there() {
        let mut own = Look { zoom: 0.5, corner: [10.0, 20.0], fits: true };
        let under = |own: &Look| [0, 1].map(|at| ([110.0, 220.0][at] - own.corner[at]) / own.zoom);
        let before = under(&own);
        own.zooms([110.0, 220.0], 2.0, 0.5);
        assert_eq!((own.zoom, own.fits, under(&own)), (1.0, false, before));
        own.zooms([110.0, 220.0], 1e9, 0.5);
        assert_eq!(own.zoom, CLOSEST);
        own.zooms([0.0; 2], 1e-9, 0.5);
        assert!(own.zoom == 0.5 && own.fits);
    }

    #[test]
    fn it_leaves_no_empty_edge() {
        assert_eq!(kept(33.0, 100.0, 300.0), 100.0);
        assert_eq!([kept(5.0, 500.0, 300.0), kept(-900.0, 500.0, 300.0)], [0.0, -200.0]);
    }

    #[test]
    fn a_copy_stays_see_through_but_for_a_channel_and_numbers() {
        let own = Pixels { across: 1, down: 2, own: vec![[200, 100, 0, 0], [1, 2, 3, 128]] };
        let zoom = Zoom::default();
        assert_eq!(zoom.copied(&own, false), [[1, 2, 3, 128], [200, 100, 0, 0]]);
        assert_eq!(zoom.copied(&own, true), [[1, 2, 3, 255], [200, 100, 0, 255]]);
        zoom.channel.set(Some(ALPHA));
        assert_eq!(zoom.copied(&own, false), [[128, 128, 128, 255], [0, 0, 0, 255]]);
    }

    #[test]
    fn a_channel_is_grey_and_alpha_shows_what_is_behind() {
        let own = [200, 100, 0, 0];
        assert_eq!(seen(own, Some(1), false, [9; 3]), [100, 100, 100, 255]);
        assert_eq!(seen(own, None, false, [1, 2, 3]), [3, 2, 1, 255]);
        assert_eq!(seen(own, None, true, [1, 2, 3]), [0, 100, 200, 255]);
    }
}
