//! Where the window stands and how large it is, for the next time: fit_geometry of
//! app/anno_rda_gui.py.
use std::ptr::null_mut;

use crate::system::*;

const LEAST: [i32; 2] = [1100, 720];
const FREE: i32 = 80; // so that no edge spills to another screen
const SIDE: i32 = 24;
const FOOT: i32 = 48;

/// "1520x960+200+40", as it was written.
fn read(text: &str) -> Option<[i32; 4]> {
    let (wide, rest) = text.split_once('x')?;
    let (high, rest) = rest.split_once('+')?;
    let (left, top) = rest.split_once('+')?;
    let [Ok(wide), Ok(high), Ok(left), Ok(top)] = [wide, high, left, top].map(str::parse) else {
        return None;
    };
    Some([wide, high, left, top])
}

/// The size and the corner in the *free* place of the screen, near to those of the last time.
/// None: that was as large as the screen, or is none.
fn fitted(text: &str, free: Rect) -> Option<[i32; 4]> {
    let room = [free.right - free.left, free.bottom - free.top];
    let [wide, high, left, top] = read(text)?;
    if wide > room[0] - FREE || high > room[1] - FREE {
        return None;
    }
    let wide = wide.max(LEAST[0].min(room[0] - FREE));
    let high = high.max(LEAST[1].min(room[1] - FREE));
    let left = free.left + (left - free.left).max(8).min((room[0] - wide - SIDE).max(8));
    let top = free.top + (top - free.top).max(0).min((room[1] - high - FOOT).max(0));
    Some([wide, high, left, top])
}

/// Of the window as it is now; it must not fill the screen.
pub fn written(window: Pointer) -> String {
    let mut own = Rect::default();
    unsafe { GetWindowRect(window, &mut own) };
    let Rect { left, top, right, bottom } = own;
    format!("{}x{}+{left}+{top}", right - left, bottom - top)
}

/// Where it stood the last time; *text* "" is a new window: in the middle of the main screen.
pub fn puts(window: Pointer, text: &str) {
    let mut free = Rect::default();
    unsafe {
        SystemParametersInfoW(0x30, 0, (&raw mut free).cast(), 0); // SPI_GETWORKAREA
        let mut own = Rect::default();
        GetWindowRect(window, &mut own);
        let room = [free.right - free.left, free.bottom - free.top];
        let usual = [own.right - own.left, own.bottom - own.top];
        let [wide, high] = [0, 1].map(|at| usual[at].min(room[at] - FREE));
        let middle = [free.left + (room[0] - wide) / 2, free.top + (room[1] - high) / 2];
        let to = fitted(text, free).unwrap_or([wide, high, middle[0], middle[1]]);
        SetWindowPos(window, null_mut(), to[2], to[3], to[0], to[1], NO_ACTIVATE_NO_ORDER);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stands_where_it_stood_but_on_the_screen() {
        let free = Rect { left: 0, top: 0, right: 3840, bottom: 2088 };
        assert_eq!(fitted("1600x1000+300+200", free), Some([1600, 1000, 300, 200]));
        assert_eq!(fitted("1600x1000+3500+-90", free), Some([1600, 1000, 2216, 0]));
        assert_eq!(fitted("300x200+-900+50", free), Some([1100, 720, 8, 50]));
        assert_eq!(fitted("3840x2088+0+0", free), None);
        assert_eq!([fitted("", free), fitted("1x2", free)], [None, None]);
    }
}
