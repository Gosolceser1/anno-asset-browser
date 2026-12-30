//! What `style` measured of a mod, in words for its author: what will not work, what stands out
//! beside the game's own buildings, and what fits. Each line says the number of the mod, that of
//! the game, and what to do.
use std::collections::BTreeSet;

use crate::catalogue::Catalogue;
use crate::game::Game;
use crate::mod_check::Checked;
use crate::neighbours::among;
use crate::regions::Regions;
use crate::style::{Compared, Odd, Sheets, compared};

/// With so many of the game's buildings, of any kind, one is compared: the nearest. Our own choice.
const COMPARED: usize = 120;
/// A rule by which more than so many of a hundred of the game's own stand out is weak. Our own.
const WEAK: usize = 10;
/// So many files are named in one line.
const NAMED: usize = 3;

/// One object of a mod.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    pub cfg: String,
    /// With what it was compared, and what was not.
    pub about: Vec<String>,
    pub broken: Vec<String>,
    pub stands_out: Vec<String>,
    pub fits: Vec<String>,
}

impl Report {
    /// As text, the three groups in their order.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![self.cfg.clone()];
        lines.extend(self.about.iter().map(|own| format!("    {own}")));
        let groups = [
            ("WILL NOT WORK", &self.broken),
            ("STANDS OUT", &self.stands_out),
            ("FITS", &self.fits),
        ];
        for (title, all) in groups {
            let count = if all.is_empty() { "nothing".into() } else { all.len().to_string() };
            lines.push(format!("  {title}: {count}"));
            lines.extend(all.iter().map(|own| format!("    {own}")));
        }
        lines
    }
}

fn named(all: &[String]) -> String {
    let last = |own: &String| own.rsplit('/').next().unwrap_or(own).to_owned();
    let first: Vec<String> = all.iter().take(NAMED).map(last).collect();
    let more = all.len().saturating_sub(NAMED);
    let more = if more > 0 { format!(" and {more} more") } else { String::new() };
    first.join(", ") + &more
}

/// What an author can do about it.
fn advice(own: &Odd) -> String {
    let what = own.what.as_str();
    let usual = &own.usual;
    if what.starts_with("the shader") {
        "Take a ShaderID that a material of the game has.".into()
    } else if what.starts_with("format of") {
        format!("Save the picture as {usual}, as the game does.")
    } else if what.starts_with("sizes of") {
        "Save the picture with all its smaller sizes (mipmaps); without them it flickers from afar."
            .into()
    } else if what.starts_with("vertices of") {
        format!("Export the mesh with what the game's have: {usual}.")
    } else if what.starts_with("detail of") && own.value.starts_with("one") {
        "Add simpler meshes for afar, as the game names them: _lod1, _lod2 and so on.".into()
    } else {
        format!("The game's usually: {usual}.")
    }
}

fn line(own: &Odd) -> String {
    let [count, all] = own.count;
    format!("{}: {} ({count} of {all})", own.what, own.value)
}

/// The *own* numbers in words.
fn sorted(own: &Compared, mut report: Report) -> Report {
    for one in &own.odd {
        let (what, of) = (line(one), one.of);
        if one.value.starts_with("unknown") {
            let files = named(&one.files);
            report.broken.push(format!("{what}: in {files}. {}", advice(one)));
        } else if one.is_nowhere() || one.is_rare() {
            let much = if one.is_nowhere() {
                format!("none of {of} buildings of the game has it")
            } else {
                format!("only {} of {of} buildings of the game have as much of it", one.as_much)
            };
            let weak = if one.alarms * 100 > of * WEAK { ", a weak sign" } else { "" };
            report.stands_out.push(format!(
                "{what}: {much}. {} In {}. ({} of the game's own stand out here, too{weak}.)",
                advice(one),
                named(&one.files),
                one.alarms
            ));
        } else if one.of > one.as_much || one.value != one.usual {
            report.fits.push(format!("{what}: {} of {of} buildings as much", one.as_much));
        } else {
            report.fits.push(format!("{what}: as all {of} buildings of the game"));
        }
    }
    if !own.has_ground {
        report.about.push(
            "it takes no ground, as people, vehicles and props do. If it is a building: add an \
             .ifo file with the tiles that it takes (BuildBlocker)"
                .into(),
        );
        return report;
    }
    for (state, count) in &own.states {
        report.stands_out.push(format!(
            "it plays nothing for sequence {state}: {count} of {} buildings of its kind do. Add a \
             SEQUENCE with this SequenceID.",
            own.kind
        ));
    }
    if !own.glows && own.glowing * 2 > own.kind {
        report.stands_out.push(format!(
            "nothing of it glows at night: {} of {} buildings of its kind do. Give a material \
             NIGHT_GLOW_ENABLED and a cNightGlowMap.",
            own.glowing, own.kind
        ));
    }
    report
}

/// Each whole object of the mods that lie over *game*, compared with the game's own buildings.
/// *checked*: what `mod_check` said of the same mods.
pub fn reports(game: &Game, checked: &Checked) -> Result<Vec<Report>, String> {
    let catalogue = Catalogue::read(game)?;
    let (regions, _) = Regions::open(game)?;
    let of = |own: i64| regions.of(own).into_iter().map(String::from).collect::<Vec<_>>();
    let mut sheets = Sheets::default();
    let mut found = Vec::new();
    for cfg in &checked.wholes {
        let near = |is_kind| among(game, &catalogue, &of, cfg, COMPARED, is_kind);
        let mut report = Report { cfg: cfg.clone(), ..Report::default() };
        let near = near(false).map(|all| (all, near(true).unwrap_or_default()));
        let (all, kind) = match near {
            Ok(own) => own,
            Err(why) => {
                report.about.push(format!("NOT COMPARED: {why}"));
                found.push(report);
                continue;
            }
        };
        let names = |own: &[crate::neighbours::Near]| -> Vec<String> {
            own.iter().map(|own| own.cfg.clone()).collect()
        };
        let own = compared(game, cfg, (&names(&all), &names(&kind)), &mut sheets);
        report.about.push(format!(
            "{} of its {} .cfg files are the mod's own: only these are judged",
            own.own, own.all
        ));
        report.about.push(format!(
            "compared with the {} nearest buildings of the game of its region, {} of its kind",
            own.buildings, own.kind
        ));
        if let Some(first) = kind.first().or(all.first()) {
            report.about.push(format!("the nearest: {}: {}", first.name, first.why));
        }
        found.push(sorted(&own, report));
    }
    Ok(found)
}

/// The whole answer: what holds for the mod as one, and then each object.
pub fn lines(game: &Game, checked: &Checked) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    let missing: BTreeSet<String> = checked
        .missing
        .iter()
        .map(|own| format!("{} is named by {} and is nowhere", own.name, named(&own.by)))
        .chain(checked.unmade.iter().map(|own| format!("{} is there, {} is not", own.0, own.1)))
        .chain(checked.models.iter().map(|own| format!("{}: {}", own.0, own.1)))
        .collect();
    if !missing.is_empty() {
        lines.push(format!("WILL NOT WORK, the mod as a whole: {}", missing.len()));
        lines.extend(missing.into_iter().map(|own| format!("    {own}")));
        lines.push(String::new());
    }
    for own in reports(game, checked)? {
        lines.extend(own.lines());
        lines.push(String::new());
    }
    lines.push(
        "Not measured: colours, brightness, sharpness of the pictures, triangles, height, the \
         pitch of roofs, meshes beyond the ground they take, and points that people need. No \
         program can measure the design itself or taste."
            .into(),
    );
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn odd(what: &str, value: &str, has: usize, as_much: usize) -> Odd {
        Odd {
            what: what.into(),
            value: value.into(),
            count: [2, 3],
            files: vec!["data/a/b.dds".into()],
            of: 100,
            has,
            as_much,
            usual: "BC7".into(),
            alarms: 20,
        }
    }

    #[test]
    fn each_goes_into_its_group() {
        let own = Compared {
            kind: 20,
            has_ground: true,
            glowing: 15,
            states: vec![(5, 19)],
            odd: vec![
                odd("the shader of a material", "unknown: 7", 0, 0),
                odd("format of the colour for x.fx", "BC1 (DXT1)", 0, 0),
                odd("detail of a mesh", "one level", 90, 3),
                odd("format of the metal for x.fx", "BC7", 100, 100),
            ],
            ..Compared::default()
        };
        let own = sorted(&own, Report::default());
        assert_eq!([own.broken.len(), own.stands_out.len(), own.fits.len()], [1, 4, 1]);
        assert!(own.stands_out[0].contains("none of 100") && own.stands_out[0].contains("as BC7"));
        assert!(own.stands_out[1].contains("only 3 of 100") && own.stands_out[1].contains("_lod1"));
        assert!(own.stands_out[1].contains("weak sign") && own.stands_out[2].contains("19 of 20"));
        let unit =
            sorted(&Compared { glowing: 9, kind: 9, ..Compared::default() }, Report::default());
        assert!(unit.stands_out.is_empty() && unit.about[0].contains("no ground"));
        assert!(own.lines().contains(&"  WILL NOT WORK: 1".to_string()));
    }

    #[test]
    #[ignore = "needs the games, and mods in ANNO_STYLE_1800 and ANNO_STYLE_117"]
    fn mods_are_told_what_differs() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let which = if folder.contains("117") { "ANNO_STYLE_117" } else { "ANNO_STYLE_1800" };
            for with in std::env::var(which).unwrap().split(';') {
                let folder = std::path::Path::new(folder);
                let game = Game::open_with(folder, &[with.into()]).unwrap();
                let start = std::time::Instant::now();
                let lines = lines(&game, &crate::mod_check::checked(&game)).unwrap();
                println!("== {} ms\n{}", start.elapsed().as_millis(), lines.join("\n"));
            }
        }
    }
}
