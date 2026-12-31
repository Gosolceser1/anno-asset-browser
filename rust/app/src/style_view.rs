//! What the style check found of a building, as colours on it (`Sees::Judges`): its report says which picture stands
//! out, and here one sees where that picture is.
use std::sync::Arc;

use anno_files::game::Which;
use anno_files::style_looks;
use anno_files::style_marks::{Mark, Marks};
use anno_files::style_report::{self, With};
use anno_render::renderer::Verdict;
use anno_render::unpacked::Pixels;

use crate::desk::caches;
use crate::model::Model;
use crate::shelf::Shelf;
use crate::window::say;
use crate::wishes::Sees;

/// Of the *objects* that are shown. It takes seconds, and minutes where the game was not measured before: not for the
/// window's own thread. Then what there is to tell: which was not compared and why,
/// and what went wrong with the file of what was measured.
pub fn marks(shelf: &Shelf, objects: &[String]) -> Result<(Arc<Marks>, Vec<String>), String> {
    let unpack =
        |file: &[u8]| Pixels::read(file, style_looks::SIDE).map(|own| (own.across, own.own));
    let own = if shelf.game.which == Which::Anno117 { "style-117.list" } else { "style-1800.list" };
    let kept = caches::folder().map(|folder| folder.join(own));
    let with = With { unpack: &unpack, kept: kept.as_deref() };
    let (reports, unkept) = style_report::judged(&shelf.game, objects, with)?;
    let mut all = Marks::default();
    reports.iter().for_each(|own| all.takes(&own.marks));
    let not = reports.iter().filter(|own| own.marks == Marks::default());
    let not = not.flat_map(|own| own.about.iter().map(|why| format!("{}: {why}", own.cfg)));
    Ok((Arc::new(all), not.chain(unkept).collect()))
}

/// `--check` with `--sees sharpness` or `brightness`: judged before the first picture, and told how much was found.
pub fn told(shelf: Option<&Shelf>, model: &mut Model) -> Result<(), String> {
    let by = crate::told("--sees").take_while(|own| !own.starts_with("--")).find_map(|own| {
        match Sees::named(&own) {
            Some(Sees::Judges(own)) => own,
            _ => None,
        }
    });
    let (Some(shelf), Some(by)) = (shelf, by) else { return Ok(()) };
    let (own, tells) = marks(shelf, std::slice::from_ref(&model.path))?;
    let count = |mark| own.count(by, mark);
    say(&format!(
        "{by:?}: {} pictures fit, {} have too little, {} too much",
        count(Mark::Fits),
        count(Mark::TooLittle),
        count(Mark::TooMuch)
    ));
    tells.iter().for_each(|why| say(why));
    model.marks = Some(own);
    Ok(())
}

/// As the renderer knows it.
pub fn verdict(own: Option<Mark>) -> Verdict {
    match own {
        None => Verdict::None,
        Some(Mark::Fits) => Verdict::Fits,
        Some(Mark::TooLittle) => Verdict::TooLittle,
        Some(Mark::TooMuch) => Verdict::TooMuch,
    }
}
