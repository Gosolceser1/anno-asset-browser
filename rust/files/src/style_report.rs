//! What `style` measured of a mod, in words for its author: what will not work, what stands out
//! beside the game's own buildings, and what fits. Each line says the number of the mod, that of
//! the game, and what to do.
use std::collections::BTreeSet;
use std::path::Path;

use crate::catalogue::{Catalogue, sources};
use crate::game::Game;
use crate::mod_check::Checked;
use crate::neighbours::{Near, Town};
use crate::people::unmet;
use crate::regions::Regions;
use crate::style::{Compared, Odd, Sheet, Sheets, compared};
use crate::style_kept;
use crate::style_looks::{self, Looks, MEASURES, Painted, TOLD, Unpack};
use crate::style_shape::{self, Among, CLEAR, PLAIN, SHARP, Shape, Shaped, Shapes};

/// With so many of the game's buildings, of any kind, one is compared: the nearest. Our own choice.
const COMPARED: usize = 120;
/// A rule by which more than so many of a hundred of the game's own stand out says nothing: what it
/// finds is told and not blamed. Our own choice.
const WEAK: usize = 10;
/// The form is compared with those of its kind where there are so many. Our own.
const FORMS: usize = 40;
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
    /// All .cfg files of the object.
    pub files: BTreeSet<String>,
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
        } else if one.is_nowhere()
            // The games have many ways to pack a corner, and rare ones do no harm.
            || one.is_rare() && !one.what.starts_with("vertices of") && one.alarms * 100 <= of * WEAK
        {
            let much = if one.is_nowhere() {
                format!("none of {of} buildings of the game has it")
            } else {
                format!("only {} of {of} buildings of the game have as much of it", one.as_much)
            };
            report.stands_out.push(format!(
                "{what}: {much}. {} In {}. ({} of the game's own stand out here, too.)",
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
        ["", ""], // `TOLD`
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
            let is_weak = at == TOLD || one.alarms * 100 > own.of * WEAK;
            let Some(is_more) = one.is_more().filter(|_| !is_weak) else {
                fits.push(format!("{name} {:.0} (theirs {least:.0} to {most:.0})", one.own));
                continue;
            };
            let or = if own.scales_gloss && at == SHINE {
                ", or another cGlossinessFactor in its material"
            } else {
                ""
            };
            report.stands_out.push(format!(
                "{file}: {name} {:.1}, theirs {least:.1} to {most:.1}, the middle {middle:.1}. {}{or}. \
                 The nearest of the game, to use or to compare: {}. ({} of {} \
                 pictures of the game stand out like this, too.)",
                one.own,
                advice[usize::from(is_more)],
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
    let mut tells = |what: &str, one: &Among, is_more: Option<bool>, advice: [&str; 2]| {
        let [least, middle, most] = one.usual.map(round);
        let says = format!("{what}: {} (usual {least} to {most})", round(one.own));
        // Beyond what is usual, and not by so much that it stands out.
        let is_near = is_more.is_none() && one.is_more([1.0; 2]).is_some();
        match is_more {
            None if is_near => {
                report.fits.push(format!("{says}: beyond what is usual, and no fault"))
            }
            None => report.fits.push(says),
            // What does no harm has no advice.
            Some(is_more) if advice[usize::from(is_more)].is_empty() => {
                report.fits.push(format!("{says}: that does no harm"));
            }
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
        tells(what, one, one.is_more([CLEAR; 2]), advice);
    }
    for (file, one) in &own.pixels {
        let what = format!("{}: pixels on a tile of surface", named(std::slice::from_ref(file)));
        // Such a picture gives only its colour: no pattern of it could look blurred.
        let is_more = one.is_more(SHARP).filter(|_| one.own >= PLAIN);
        tells(
            &what,
            one,
            is_more,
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
    if !game.has(&file) || game.is_modded(cfg) && !game.is_modded(&file) {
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

/// How a picture is read, and the file for what was measured of the game (`style_kept`).
#[derive(Clone, Copy)]
pub struct With<'a> {
    pub unpack: Unpack<'a>,
    pub kept: Option<&'a Path>,
}

type Kept = (Vec<(String, Sheet)>, Vec<(String, Shape)>, style_looks::Kept);

/// The objects *all* of the mods that lie over *game*, compared with the game's own buildings as they
/// are without any mod. One of the game itself is judged as if a mod had brought it: that shows how far
/// this can be trusted. Then what went wrong with the file of `With`.
pub fn judged(
    game: &Game,
    all: &[String],
    with: With,
) -> Result<(Vec<Report>, Option<String>), String> {
    let catalogue = Catalogue::read(game)?;
    let (regions, _) = Regions::open(game)?;
    let of = |own: i64| regions.of(own).into_iter().map(String::from).collect::<Vec<_>>();
    let bare = Game::open(&game.folder)?;
    let stamps = style_kept::stamps(&bare);
    let stamps = stamps.as_deref();
    let is_other = game.is_modded(sources(game.which).assets);
    let its = if is_other { Some(Catalogue::read(&bare)?) } else { None };
    let town =
        Town::new((game, &catalogue), Some((&bare, its.as_ref().unwrap_or(&catalogue))), &of);
    let kept: Option<Kept> = with.kept.and_then(|own| style_kept::read(own, stamps));
    let kept = kept.unwrap_or_default();
    let mut sheets = [Sheets::new(game, Vec::new()), Sheets::new(&bare, kept.0)];
    let mut shapes = [Shapes::new(game, Vec::new()), Shapes::new(&bare, kept.1)];
    let mut looks = [
        Looks::new(game, with.unpack, style_looks::Kept::default()),
        Looks::new(&bare, with.unpack, kept.2),
    ];
    let [its_sheets, sheets] = &mut sheets;
    let [its_shapes, shapes] = &mut shapes;
    let [its_looks, looks] = &mut looks;
    let count = [sheets.count(), shapes.count(), looks.count()];
    let mut found = Vec::new();
    for cfg in all {
        let is_mods = game.is_modded(cfg);
        let near = |is_kind| town.among(cfg, COMPARED, is_kind);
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
        let names =
            |own: &[Near]| -> Vec<String> { own.iter().map(|own| own.cfg.clone()).collect() };
        let own = compared(cfg, (&names(&all), &names(&kind)), its_sheets, sheets);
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
        report.files = own.files;
        // The files say what is painted, and what stands there says it of the props, too.
        let mut its = its_sheets.paints(std::slice::from_ref(cfg), is_mods);
        its.extend(its_shapes.paints(std::slice::from_ref(cfg), is_mods));
        let mut games = BTreeSet::new();
        if !its.is_empty() {
            games = sheets.paints(&names(&all), false);
            games.extend(shapes.paints(&names(&all), false));
            // Nothing is compared with itself.
            let known: BTreeSet<&String> = its.iter().map(|own| &own.diffuse).collect();
            games.retain(|own| !known.contains(&own.diffuse));
        }
        let (judged, left_out) = its_looks.judged(&its, &games, looks);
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
        // A field is lower than a house: with enough of its own kind it is compared with those.
        let kin = if kind.len() >= FORMS { &kind } else { &all };
        if let Some(own) = its_shapes.judged(cfg, (&names(kin), &names(&all)), shapes) {
            report.about.push(format!(
                "its form is measured as it stands, with the pieces of the game on it, and \
                 compared with {} {}: usual is what 90 of 100 of them have",
                kin.len(),
                if kind.len() >= FORMS { "of its kind" } else { "of any kind" }
            ));
            shaped(&own, &mut report);
        }
        // Kept for the objects that follow: they are compared without these, too.
        let failed = [&its_sheets.failed, &its_looks.failed, &its_shapes.failed];
        let failed = failed.into_iter().chain([&sheets.failed, &looks.failed, &shapes.failed]);
        for own in failed.flatten().collect::<BTreeSet<_>>() {
            report.about.push(format!("NOT MEASURED: {own}: this program itself failed at it"));
        }
        found.push(report);
    }
    let is_new = count != [sheets.count(), shapes.count(), looks.count()];
    let unkept = with.kept.filter(|_| is_new).and_then(|own| {
        let all: Kept = (sheets.kept(), shapes.kept(), looks.kept());
        style_kept::write(own, (&bare, stamps), &all).err()
    });
    Ok((found, unkept))
}

/// What to do about a file that is missing, where its name alone does not say it.
fn help(name: &str) -> &'static str {
    let is_grass = name.ends_with(".prp") && name.contains("_decal_detail");
    if is_grass {
        ". No file says this name: the game makes it for a decal with HasDetails, whose grass it is. Add \
         the file, or switch HasDetails off"
    } else {
        ""
    }
}

/// What *checked* found missing in the files of this object.
fn lacks(checked: &Checked, own: &mut Report) {
    let missing =
        checked.missing.iter().filter(|one| one.by.iter().any(|by| own.files.contains(by)));
    let missing = missing.map(|one| format!("{} is nowhere", one.name));
    let models = checked.models.iter().filter(|one| own.files.contains(&one.0));
    let models = models.map(|one| format!("{}: {}", named(std::slice::from_ref(&one.0)), one.1));
    own.broken.extend(missing.chain(models).collect::<BTreeSet<_>>());
}

/// To be called when the program begins: what is kept for the next report belongs to this program, and
/// an update can put another file at its place while it runs.
pub fn begins() {
    let _ = style_kept::program();
}

/// The whole answer: what holds for the mod as one, and then each object.
/// *checked*: what `mod_check` said of the same mods.
pub fn lines(game: &Game, checked: &Checked, with: With) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    let missing: BTreeSet<String> = checked
        .missing
        .iter()
        .map(|own| {
            let help = help(&own.name);
            format!("{} is named by {} and is nowhere{help}", own.name, named(&own.by))
        })
        .chain(checked.unmade.iter().map(|own| format!("{} is there, {} is not", own.0, own.1)))
        .chain(checked.models.iter().map(|own| format!("{}: {}", own.0, own.1)))
        .collect();
    if !missing.is_empty() {
        lines.push(format!("WILL NOT WORK, the mod as a whole: {}", missing.len()));
        lines.extend(missing.into_iter().map(|own| format!("    {own}")));
        lines.push(String::new());
    }
    let (all, unkept) = judged(game, &checked.wholes, with)?;
    if let Some(why) = unkept {
        lines.push(format!("The next report will take as long: nothing could be kept. {why}"));
        lines.push(String::new());
    }
    for mut own in all {
        lacks(checked, &mut own);
        lines.extend(own.lines());
        lines.push(String::new());
    }
    lines.push(
        "Most of the games' own buildings have one or two lines under STANDS OUT as well, and large ones \
         more: a single one is a hint and no fault."
            .into(),
    );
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
    use crate::mod_check::Missing;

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
            alarms: 10,
        }
    }

    #[test]
    fn an_object_says_what_its_own_files_lack() {
        let missing = |name: &str, by: &str| Missing {
            name: name.into(),
            by: vec![by.into()],
            game_has: None,
        };
        let checked = Checked {
            missing: vec![
                missing("m/a_decal_detail01.prp", "m/part.cfg"),
                missing("m/x.rdm", "m/b.cfg"),
            ],
            models: vec![("m/a.cfg".into(), "a model: no mesh".into())],
            ..Checked::default()
        };
        let files = ["m/a.cfg", "m/part.cfg"].map(String::from).into();
        let mut own = Report { files, ..Report::default() };
        lacks(&checked, &mut own);
        assert_eq!(own.broken, ["a.cfg: a model: no mesh", "m/a_decal_detail01.prp is nowhere"]);
        assert!(
            help("m/a_decal_detail01.prp").contains("HasDetails") && help("m/x.prp").is_empty()
        );
    }

    #[test]
    fn a_form_is_told_in_words() {
        let one = |own| Among { own, less: 98, more: 1, of: 99, usual: [1.0, 4.0, 12.5] };
        let own = Shaped {
            measures: vec![(3, one(20.0)), (5, one(5.0))],
            pixels: [("a/b.dds", 100.0), ("a/plain.dds", 1.0), ("a/c.dds", 5000.0)]
                .map(|(name, own)| {
                    (name.into(), Among { usual: [300.0, 700.0, 2600.0], ..one(own) })
                })
                .into(),
        };
        let mut report = Report::default();
        shaped(&own, &mut report);
        assert!(report.fits.iter().filter(|own| own.ends_with("and no fault")).count() == 2);
        // One that gives only its colour, and one that is not even twice as sharp as usual.
        assert_eq!(report.fits.len(), 3, "{:#?}", report.fits);
        assert_eq!(report.fits[0], "slope of its roofs in degrees: 5.00 (usual 1.00 to 12)");
        let mut low = Report::default();
        shaped(&Shaped { measures: vec![(3, one(0.1))], pixels: Vec::new() }, &mut low);
        assert!(low.stands_out.is_empty() && low.fits[0].ends_with("that does no harm"));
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
        assert!(own.stands_out[2].contains("19 of 20"));
        // By what more of the game's own do, nobody is blamed.
        let weak = Odd { alarms: 11, ..odd("detail of a mesh", "one level", 90, 3) };
        let weak = sorted(&Compared { odd: vec![weak], ..Compared::default() }, Report::default());
        assert!(weak.stands_out.is_empty() && weak.fits.len() == 1);
        let unit =
            sorted(&Compared { glowing: 9, kind: 9, ..Compared::default() }, Report::default());
        assert!(unit.stands_out.is_empty() && unit.about[0].contains("no ground"));
        assert!(own.lines().contains(&"  WILL NOT WORK: 1".to_string()));
    }
}
