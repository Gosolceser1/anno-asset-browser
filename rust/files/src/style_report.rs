//! What `style` measured of a mod, in words for its author: what will not work, what stands out
//! beside the game's own buildings, and what fits. Each line says the number of the mod, that of
//! the game, and what to do.
use std::collections::BTreeSet;

use crate::catalogue::Catalogue;
use crate::game::Game;
use crate::mod_check::Checked;
use crate::neighbours::among;
use crate::people::unmet;
use crate::regions::Regions;
use crate::style::{Compared, Odd, Sheets, compared};
use crate::style_looks::{Looks, MEASURES, Painted, Unpack};
use crate::style_shape::{self, Among, Shaped, Shapes};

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

/// The pictures of a mod in words.
fn painted(all: &[Painted], report: &mut Report) {
    /// What to do with too little and with too much of each of `MEASURES`.
    const ADVICE: [[&str; 2]; 6] = [
        ["Make it brighter", "Make it darker"],
        ["Give it more contrast", "Give it less contrast"],
        ["Give it stronger colours", "Give it weaker colours"],
        [
            "Make it shinier: a brighter alpha of the normal map",
            "Make it duller: a darker alpha of the normal map",
        ],
        [
            "Make it more of a metal: more red in the metal map",
            "Make it less of a metal: less red in the metal map",
        ],
        ["Make its normal map stronger", "Make its normal map weaker"],
    ];
    /// The one of them where a number of the material can do it, too.
    const SHINE: usize = 3;
    for own in all {
        let file = named(std::slice::from_ref(&own.file));
        let mut fits = Vec::new();
        for (at, one) in own.measures.iter().enumerate() {
            let (name, advice) = (MEASURES[at], ADVICE[at]);
            let Some(one) = one else { continue };
            let [least, middle, most] = one.kin;
            let says = format!("{name} {:.0} (theirs {least:.0} to {most:.0})", one.own);
            if !one.is_outside() {
                fits.push(says);
                continue;
            }
            let or = if own.scales_gloss && at == SHINE {
                ", or another cGlossinessFactor in its material"
            } else {
                ""
            };
            let weak = if one.alarms * 100 > own.of * WEAK { ", a weak sign" } else { "" };
            report.stands_out.push(format!(
                "{file}: {name} {:.1}, theirs {least:.1} to {most:.1}, the middle {middle:.1}. {}{or}. \
                 The nearest of the game, to use or to compare: {}. ({} of {} \
                 pictures of the game stand out like this, too{weak}.)",
                one.own,
                advice[usize::from(one.own > most)],
                own.nearest,
                one.alarms,
                own.of
            ));
        }
        if !fits.is_empty() {
            let fits = fits.join(", ");
            report.fits.push(format!("{file}: {fits}; most like it in the game: {}", own.nearest));
        }
    }
}

/// The form of a mod in words.
fn shaped(own: &Shaped, report: &mut Report) {
    let round = |own: f64| if own < 10.0 { format!("{own:.2}") } else { format!("{own:.0}") };
    let mut tells = |what: &str, one: &Among, advice: [&str; 2]| {
        let [least, middle, most] = one.usual.map(round);
        let says = format!("{what}: {} (usual {least} to {most})", round(one.own));
        match one.is_more() {
            None => report.fits.push(says),
            Some(is_more) => report.stands_out.push(format!(
                "{says}, {} than {} of {} of the game's, the middle is {middle}. {}.",
                if is_more { "more" } else { "less" },
                if is_more { one.less } else { one.more },
                one.of,
                advice[usize::from(is_more)]
            )),
        }
    };
    for (at, one) in &own.measures {
        let (what, advice) = style_shape::MEASURES[*at];
        tells(what, one, advice);
    }
    for (file, one) in &own.pixels {
        let what = format!("{}: pixels on a tile of surface", named(std::slice::from_ref(file)));
        tells(
            &what,
            one,
            [
                "It looks blurred beside the game's: use a larger picture or repeat it more often",
                "It is sharper than the game's: use a smaller picture or repeat it less often",
            ],
        );
    }
}

/// The places that the people of the object are sent to, and that its .fc does not have.
fn peopled(cfg: &str, game: &Game, report: &mut Report) {
    let file = format!("{}.fc", cfg.strip_suffix(".cfg").unwrap_or(cfg));
    if !game.is_modded(&file) {
        return;
    }
    let short = named(std::slice::from_ref(&file));
    match game.bytes(&file).ok().and_then(|own| unmet(&own, game.which)) {
        None => report.broken.push(format!("{short}: it cannot be read, so nobody is there")),
        Some(own) if own.is_empty() => {
            report.fits.push(format!("{short}: all places that its people are sent to are there"));
        }
        Some(own) => report.stands_out.push(format!(
            "{short}: people are sent to {}, and there is no such place or way in it. Add it \
             under DummyRoot or SplineData, or take another name.",
            own.join(", ")
        )),
    }
}

/// Each whole object of the mods that lie over *game*, compared with the game's own buildings.
/// *checked*: what `mod_check` said of the same mods. *unpack*: how a picture is read.
pub fn reports(game: &Game, checked: &Checked, unpack: Unpack) -> Result<Vec<Report>, String> {
    let catalogue = Catalogue::read(game)?;
    let (regions, _) = Regions::open(game)?;
    let of = |own: i64| regions.of(own).into_iter().map(String::from).collect::<Vec<_>>();
    let mut sheets = Sheets::default();
    let mut looks = Looks::new(unpack);
    let mut shapes = Shapes::default();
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
        let mut report = sorted(&own, report);
        // The files say what is painted, and what stands there says it of the props, too.
        let mut its = sheets.paints(std::slice::from_ref(cfg), true, game);
        its.extend(shapes.paints(std::slice::from_ref(cfg), true, game));
        let mut games = BTreeSet::new();
        if !its.is_empty() {
            games = sheets.paints(&names(&all), false, game);
            games.extend(shapes.paints(&names(&all), false, game));
        }
        let (judged, left_out) = looks.judged(&its, &games, game);
        if !judged.is_empty() {
            report.about.push(
                "each material is compared by its pictures with the 40 of these buildings that \
                 are most like it in hue and pattern, by numbers from 0 to 100"
                    .into(),
            );
        }
        for (file, why) in left_out {
            report.about.push(format!("NOT COMPARED: {}: {why}", named(&[file])));
        }
        painted(&judged, &mut report);
        peopled(cfg, game, &mut report);
        if let Some(own) = shapes.judged(cfg, &names(&all), game) {
            report.about.push(
                "its form is measured as it stands, with the pieces of the game on it: usual is \
                 what 90 of 100 of these buildings have"
                    .into(),
            );
            shaped(&own, &mut report);
        }
        // Kept for the objects that follow: they are compared without these, too.
        for own in [&sheets.failed, &looks.failed, &shapes.failed].into_iter().flatten() {
            report.about.push(format!("NOT MEASURED: {own}: this program itself failed at it"));
        }
        found.push(report);
    }
    Ok(found)
}

/// The whole answer: what holds for the mod as one, and then each object.
pub fn lines(game: &Game, checked: &Checked, unpack: Unpack) -> Result<Vec<String>, String> {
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
    for own in reports(game, checked, unpack)? {
        lines.extend(own.lines());
        lines.push(String::new());
    }
    lines.push(
        "Not measured: whether it reads well from the camera of the game, its design itself, and \
         taste. No program can."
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
    fn a_form_is_told_in_words() {
        let one = |own| Among { own, less: 98, more: 1, of: 99, usual: [1.0, 4.0, 12.5] };
        let own = Shaped {
            measures: vec![(3, one(20.0)), (5, one(5.0))],
            pixels: vec![("a/b.dds".into(), one(0.5))],
        };
        let mut report = Report::default();
        shaped(&own, &mut report);
        assert_eq!(report.fits, ["slope of its roofs in degrees: 5.00 (usual 1.00 to 12)"]);
        assert!(report.stands_out[0].contains("20 (usual 1.00 to 12), more than 98 of 99"));
        assert!(report.stands_out[0].ends_with("the middle is 4.00. Make it lower."));
        assert!(
            report.stands_out[1].starts_with("b.dds: pixels")
                && report.stands_out[1].contains("blurred")
        );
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
}
