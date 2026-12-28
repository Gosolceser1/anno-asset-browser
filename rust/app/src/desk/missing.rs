//! What of one object could not be found, read or placed: "Debug report" of the Python window
//! (app/package_debug.py). It asks the same reader as the picture, so it names what is really
//! missing there. What moves of it: motions.rs.
use std::collections::{BTreeMap, BTreeSet};

use anno_files::cfg::Node;
use anno_files::game::Game;
use anno_files::material::{Alpha, Material};
use anno_files::mounts::Mount;
use anno_files::parts::{Around, Kind, LeftOut, Parts, Unseen, Wish, whole};
use anno_files::rdm;
use anno_files::sequence::{Play, Sequences};
use anno_files::unshipped;

use super::{census, condition};
use crate::dice::Dice;

const SECTIONS: [(&str, &str); 10] = [
    ("Models", "MODEL"),
    ("Clothes", "CLOTH"),
    ("Files", "FILE"),
    ("PropContainers", "PROPCONTAINER"),
    ("Decals", "DECAL"),
    ("Particles", "PARTICLE"),
    ("Lights", "LIGHT"),
    ("Sequences", "SEQUENCE"),
    ("Animations", "ANIMATION"),
    ("InstancingModels", "INSTANCINGMODEL"),
];
const LISTED: usize = 20;
/// So many of the entries that are left out are named: `_grouped_lines(…, 12)` of
/// app/package_debug.py.
const NAMED: usize = 12;

/// Why an entry is left out, in the words of the report.
fn why(own: Unseen) -> &'static str {
    match own {
        Unseen::Waits => "waits for a state that does not play, or its colour hides it",
        Unseen::Other => "belongs to another look of the object",
        Unseen::PutAway => "other sequences move it, and none that plays does",
        Unseen::Hangs => "hangs on a model that is not drawn",
        Unseen::TakenIn => "a sail that is taken in",
        Unseen::Off => "off while this plays, or its model is not drawn",
        Unseen::Unread => "leaves out a value whose usual one was NOT FOUND in the game's program",
        Unseen::Collapsed => "fell down when the object became a ruin",
        Unseen::NotRolled => "the dice of its container chose another prop, or none",
    }
}

/// Those of *all* that *fits* takes, each once and with how often it stands there: several people
/// can bring the same entry ("Hidden by the playing sequence" and "Skipped/limited entries" of
/// app/package_debug.py name theirs so).
fn named(all: &[LeftOut], fits: impl Fn(Unseen) -> bool) -> Vec<String> {
    let (mut many, mut rows): (BTreeMap<String, usize>, Vec<String>) = Default::default();
    for own in all.iter().filter(|own| fits(own.why)) {
        let name = if own.name.is_empty() { "(no name)" } else { own.name.as_str() };
        let (kind, cfg, why) = (&own.kind, base(&own.cfg), why(own.why));
        let row = format!("{kind} {name} ({cfg}, entry {}): {why}", own.entry);
        let count = many.entry(row.clone()).or_default();
        *count += 1;
        if *count == 1 {
            rows.push(row);
        }
    }
    let counted = |own: String| match many[&own] {
        1 => own,
        count => format!("{own} ×{count}"),
    };
    rows.into_iter().map(counted).collect()
}

/// What is missing only while another of its sequences plays.
fn in_others(
    game: &Game,
    cfg: &str,
    root: &Node,
    found: &Parts,
    random: &dyn Fn() -> u32,
    stops: &dyn Fn() -> bool,
) -> Vec<String> {
    let mut known: BTreeSet<String> = found.missing.iter().cloned().collect();
    known.extend(found.all.iter().map(|own| own.mesh.clone()));
    let mut lines = Vec::new();
    for one in Sequences::read(root).all.into_iter().take_while(|_| !stops()) {
        let play = Play { sequence: Some(one.id), ..Play::default() };
        let own =
            whole(cfg, &Around::default(), &Wish { play, variant: 0, ground: 0.0, random }, game);
        let meshes = own.all.iter().map(|own| (&own.mesh, false));
        for (name, is_missing) in own.missing.iter().map(|own| (own, true)).chain(meshes) {
            if !name.is_empty()
                && known.insert(name.clone())
                && (is_missing || game.bytes(name).is_err())
            {
                lines.push(format!("{name} (while the sequence {} plays)", one.id));
            }
        }
    }
    lines
}

/// The lines about the object *cfg* of the *game*, and whether nothing is wrong. *play*, *mounts*: what it plays and
/// what its asset puts on it.
pub fn report(
    game: &Game,
    cfg: &str,
    (play, mounts): (Play, &[Mount]),
    // Whether somebody pressed Stop: then the rest is left out.
    stops: &dyn Fn() -> bool,
) -> Result<(Vec<String>, bool), String> {
    let bytes = game.bytes(cfg)?;
    let root = Node::read(&String::from_utf8_lossy(&bytes));
    let dice = Dice::of(cfg);
    let random = &|| dice.roll();
    let wish = Wish { play, variant: 0, ground: 0.0, random };
    let before = game.stand_ins();
    let mut found = whole(cfg, &Around { mounts, ..Around::default() }, &wish, game);
    found.missing.extend(in_others(game, cfg, &root, &found, random, stops));
    let sections: Vec<String> = SECTIONS
        .iter()
        .map(|own| (own.0, root.entries(&own.0.to_lowercase(), own.1).count()))
        .filter(|own| own.1 > 0)
        .map(|own| format!("{}={}", own.0, own.1))
        .collect();
    let mut unread = BTreeSet::new();
    let mut about = census::lines(game, &found.all, stops, &mut unread);
    about.extend(condition::lines(game, &found.all, stops, &mut unread));
    let reads = |mesh: &str| game.bytes(mesh).is_ok();
    let (mut lines, is_good) = told(cfg, &sections.join(", "), &found, reads, unread);
    if let Some(own) = drawn(game, &found).told() {
        let at = lines.iter().position(|own| own.starts_with("Placed: "));
        lines.insert(at.map_or(lines.len(), |own| own + 1), format!("Of these drawn {own}"));
    }
    lines.extend(taken_for(&found, &game.stand_ins(), &before));
    if !game.unread().is_empty() {
        lines.extend([
            String::new(),
            "Archives that cannot be read: what is missing can be in them".into(),
        ]);
        lines.extend(game.unread().iter().map(|own| format!("  {}", own.why)));
    }
    lines.push(String::new());
    lines.extend(about);
    Ok((lines, is_good))
}

/// How many of its parts have all their surfaces.
fn drawn(game: &Game, found: &Parts) -> unshipped::Drawn {
    let mut own = unshipped::Drawn::default();
    for part in &found.all {
        let lacks = unshipped::Drawn::lacks(&part.materials);
        let bytes = game.bytes(&part.mesh).ok().filter(|_| lacks && !part.mesh.is_empty());
        let mesh = bytes.and_then(|own| rdm::read(&own, false).ok());
        own.adds(&part.materials, mesh.as_ref().map(|own| own.meshes.as_slice()));
    }
    own
}

/// The files that stand in for one that is not shipped under its name. *before*: those that were known already;
/// they are named only where the object draws them.
fn taken_for(found: &Parts, all: &[(String, String)], before: &[(String, String)]) -> Vec<String> {
    let meshes: BTreeSet<&str> = found.all.iter().map(|own| own.mesh.as_str()).collect();
    let is_of_it =
        |own: &&(String, String)| !before.contains(own) || meshes.contains(own.1.as_str());
    let own: Vec<_> = all.iter().filter(is_of_it).collect();
    if own.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![
        String::new(),
        format!("Taken in place of a file that is not shipped: {}", own.len()),
        "  (found by the rules of this program; not proven that the game takes the same)".into(),
    ];
    lines.extend(own.iter().take(LISTED).map(|own| format!("  {} -> {}", own.0, own.1)));
    if own.len() > LISTED {
        lines.push(format!("  … {} more", own.len() - LISTED));
    }
    lines
}

/// It is drawn in one colour because no file names a picture for it. Water and glass have none by
/// design (`_NO_DIFFUSE_SHADERS` of app/debug_tools.py), and some switch theirs off.
fn is_bare(own: &Material) -> bool {
    let has_none = own.diffuse.is_none() && own.missing.is_empty();
    let is_clear =
        ["/model_water.fx", "/model_glass.fx"].iter().any(|name| own.effect.ends_with(name));
    has_none && !own.is_plain && !is_clear && own.alpha != Alpha::Cut
}

/// What the materials of an object lack.
#[derive(Default)]
struct Lacks {
    /// Each picture that is not shipped, with the first material that names it.
    pictures: BTreeMap<String, String>,
    others: BTreeSet<String>,
    /// The materials without a colour because of that.
    unseen: BTreeSet<String>,
}

impl Lacks {
    /// *whose*: the mesh and the name of the material *own*.
    fn takes(&mut self, whose: &str, own: &Material) {
        for lost in &own.missing {
            if let Some(file) = unshipped::picture(lost) {
                self.pictures.entry(file).or_insert_with(|| whose.to_owned());
            } else {
                self.others.insert(format!("{whose}: {lost}"));
            }
        }
        self.unseen.extend(unshipped::is_unseen(own).then(|| whose.to_owned()));
    }

    fn pictures(&self) -> Vec<String> {
        self.pictures.iter().map(|(file, whose)| format!("{file} ({whose})")).collect()
    }

    fn about(&self) -> String {
        let costs = unshipped::unseen(self.unseen.len()).map(|own| format!(". {own}"));
        let costs = costs.unwrap_or_default();
        format!("its files name them; nothing is taken in their place{costs}")
    }
}

/// The name of a file without its folders.
fn base(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Why a part with that matrix has no valid place, and where it stands (the reason and position of
/// a "placement anomaly" in app/package_debug.py); None: it has one.
fn misplaced(own: &[f64; 16]) -> Option<String> {
    let at = format!("at [{:.4}, {:.4}, {:.4}]", own[12], own[13], own[14]);
    if own.iter().any(|own| !own.is_finite()) {
        Some(format!("its place is not a number, {at}"))
    } else if own[..3].iter().all(|&own| own == 0.0) {
        Some(format!("its size is zero, {at}"))
    } else {
        None
    }
}

fn told(
    cfg: &str,
    sections: &str,
    found: &Parts,
    reads: impl Fn(&str) -> bool,
    unread: BTreeSet<String>,
) -> (Vec<String>, bool) {
    let meshes: BTreeSet<&str> =
        found.all.iter().map(|own| own.mesh.as_str()).filter(|own| !own.is_empty()).collect();
    let mut missing: BTreeMap<String, usize> = BTreeMap::new();
    for own in &found.missing {
        *missing.entry(own.clone()).or_default() += 1;
    }
    for own in meshes.iter().filter(|own| !reads(own)) {
        missing.insert(format!("{own} (it cannot be read)"), 1);
    }
    let numbered = found.all.iter().zip(1..);
    let misplaced: Vec<String> = numbered
        .filter_map(|(own, number)| {
            let why = misplaced(&own.place.matrix())?;
            let (mesh, cfg) = (base(&own.mesh), base(&own.cfg));
            Some(format!("#{number} {mesh} ({cfg}, entry {}): {why}", own.entry))
        })
        .collect();
    let (mut lacks, mut shaders) = (Lacks::default(), BTreeSet::new());
    let mut bare = BTreeSet::new();
    for part in &found.all {
        for own in part.materials.iter() {
            let base = part.mesh.rsplit('/').next().unwrap_or("");
            lacks.takes(&format!("{base} {}", own.name), own);
            shaders.extend(own.shader.filter(|_| own.effect.is_empty()));
            bare.extend(is_bare(own).then(|| format!("{base} {}", own.name)));
        }
    }
    let shaders: Vec<String> = shaders.iter().map(|own| own.to_string()).collect();
    let problems: Vec<String> = [
        (missing.len(), "missing"),
        (unread.len(), "that cannot be read"),
        (misplaced.len(), "without a valid place"),
        (found.unread_lamps, "light(s) that cannot be read"),
        (shaders.len(), "shader(s) that the game does not name"),
        (lacks.pictures.len(), "picture(s) that the game does not ship"),
        (lacks.others.len(), "thing(s) not found for a material"),
    ]
    .iter()
    .filter(|own| own.0 > 0)
    .map(|own| format!("{} {}", own.0, own.1))
    .collect();
    let is_good = problems.is_empty();
    let verdict = if is_good {
        "OK: every part was found; what follows is only for information".into()
    } else {
        format!("NEEDS A LOOK: {}", problems.join(", "))
    };
    let many = |kind: Kind| found.all.iter().filter(|own| own.kind == kind).count();
    let mut lines = vec![
        verdict,
        String::new(),
        format!("CFG: {cfg}"),
        format!("In this .cfg alone: {sections}"),
        format!(
            "Placed: {} (models {}, cloth {}, decals {}, props {}), different meshes: {}",
            found.all.len(),
            many(Kind::Model),
            many(Kind::Cloth),
            many(Kind::Decal),
            many(Kind::Prop),
            meshes.len()
        ),
        format!("Smoke, fire and other effects: {}", found.effects.len()),
        format!(
            "Lights, with those of the files in it: {}",
            found.lamps.len() + found.unread_lamps
        ),
        format!("Waiting for a state that does not play: {}", found.hidden),
        format!("Effects that are off now: {}", found.quiet),
    ];
    if found.unread_lamps > 0 {
        // A named problem, as a scan of the lights that failed is one in the Python report.
        lines.push(format!(
            "Lights that cannot be read: {} (they leave out a value whose usual one was NOT FOUND \
             in the program of the game; they are not drawn)",
            found.unread_lamps
        ));
    }
    let missing: Vec<String> = missing
        .into_iter()
        .map(|(own, many)| if many > 1 { format!("{own} ×{many}") } else { own })
        .collect();
    let unread: Vec<String> = unread.into_iter().collect();
    let (pictures, about_them) = (lacks.pictures(), lacks.about());
    let others: Vec<String> = lacks.others.into_iter().collect();
    let bare: Vec<String> = bare.into_iter().collect();
    // What the head only counts, by name.
    let hidden = named(&found.left_out, |own| {
        !matches!(own, Unseen::Off | Unseen::Unread | Unseen::NotRolled)
    });
    let unrolled = named(&found.left_out, |own| own == Unseen::NotRolled);
    let off = named(&found.left_out, |own| own == Unseen::Off);
    let unlit = named(&found.left_out, |own| own == Unseen::Unread);
    let known: Vec<String> =
        found.not_drawn.iter().cloned().collect::<BTreeSet<_>>().into_iter().collect();
    let shown_elsewhere = "the game shows these in another state, look or sequence; no fault";
    let lists = [
        ("Missing", "named by the game's files and not in its archives", &missing),
        ("Cannot be read", "they are in the archives; damaged, or new to this program", &unread),
        ("Without a valid place", "", &misplaced),
        ("Shaders without a name", "drawn with the usual one", &shaders),
        ("Pictures that the game does not ship", about_them.as_str(), &pictures),
        ("Not found for a material", "it is drawn without", &others),
        ("Materials without a picture", "their files name none: drawn in one colour", &bare),
    ];
    let names = [
        ("Hidden while this plays, by name", shown_elsewhere, &hidden),
        (
            "Props that the dice left out, by name",
            "of several the game shows one or none, chosen anew for each object it places; no fault",
            &unrolled,
        ),
        ("Effects that are off, by name", "no fault", &off),
        ("Lights that cannot be read, by name", "they are not drawn", &unlit),
        ("Known and not drawn yet", "read, and left out for the reason given", &known),
    ];
    let limited = lists.map(|own| (own, LISTED)).into_iter().chain(names.map(|own| (own, NAMED)));
    for ((title, about, own), most) in limited {
        if own.is_empty() {
            continue;
        }
        lines.extend([String::new(), format!("{title}: {}", own.len())]);
        if !about.is_empty() {
            lines.push(format!("  ({about})"));
        }
        lines.extend(own.iter().take(most).map(|own| format!("  {own}")));
        if own.len() > most {
            lines.push(format!("  … {} more", own.len() - most));
        }
    }
    (lines, is_good)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_without_a_place_says_why_and_where() {
        let mut own = [0.0; 16];
        (own[0], own[5], own[10], own[15]) = (1.0, 1.0, 1.0, 1.0);
        assert_eq!(misplaced(&own), None);
        (own[0], own[12], own[14]) = (0.0, 1.5, -2.0);
        let flat = misplaced(&own).unwrap();
        assert_eq!(flat, "its size is zero, at [1.5000, 0.0000, -2.0000]");
        own[13] = f64::NAN;
        assert!(misplaced(&own).unwrap().starts_with("its place is not a number, at [1.5000, NaN"));
        assert_eq!(base("data/a/wheel.rdm"), "wheel.rdm");
    }

    #[test]
    fn what_is_left_out_is_named_once() {
        let one = |kind: &str, name: &str, why| LeftOut {
            kind: kind.into(),
            cfg: "data/a/house.cfg".into(),
            entry: 3,
            name: name.into(),
            why,
        };
        let all = [
            one("MODEL", "data/a/flag.rdm", Unseen::Waits),
            one("PARTICLE", "smoke", Unseen::Off),
            one("MODEL", "data/a/flag.rdm", Unseen::Waits),
            one("LIGHT", "", Unseen::Unread),
            one("PROP", "data/a/sack.prp", Unseen::NotRolled),
        ];
        let found = Parts { left_out: all.to_vec(), ..Parts::default() };
        let (lines, _) = told("data/a/house.cfg", "", &found, |_| true, BTreeSet::new());
        let at = lines.iter().position(|own| own == "Props that the dice left out, by name: 1");
        assert!(lines[at.unwrap() + 2].starts_with("  PROP data/a/sack.prp (house.cfg, entry 3)"));
        assert!(lines.contains(&"Hidden while this plays, by name: 1".to_owned()));
        let hidden = named(&all, |own| own == Unseen::Waits);
        let waits = "waits for a state that does not play, or its colour hides it";
        assert_eq!(hidden, [format!("MODEL data/a/flag.rdm (house.cfg, entry 3): {waits} ×2")]);
        let off = named(&all, |own| own == Unseen::Off);
        assert_eq!(off.len(), 1);
        assert!(off[0].starts_with("PARTICLE smoke (house.cfg, entry 3): off while this plays"));
        let unlit = named(&all, |own| own == Unseen::Unread);
        assert!(unlit[0].starts_with("LIGHT (no name) (house.cfg, entry 3): leaves out a value"));
    }

    #[test]
    fn stand_ins_are_named() {
        let pair = |own: &str| (format!("{own}.max"), format!("{own}_lod1.rdm"));
        let lines = taken_for(&Parts::default(), &[pair("a"), pair("b")], &[pair("a")]);
        assert_eq!(lines.last().unwrap(), "  b.max -> b_lod1.rdm");
        assert_eq!(lines.len(), 4);
        assert!(taken_for(&Parts::default(), &[pair("a")], &[pair("a")]).is_empty());
    }

    #[test]
    fn water_and_what_lost_its_picture_are_not_bare() {
        let of = |effect: &str| Material { effect: effect.into(), ..Material::default() };
        assert!(is_bare(&of("data/shaders/fx/model_pbr.fx")));
        assert!(!is_bare(&of("data/shaders/fx/model_water.fx")));
        let lost = Material { missing: vec!["a.dds".into()], ..of("model_pbr.fx") };
        assert!(!is_bare(&lost)); // that one is among the textures that are not shipped
        assert!(!is_bare(&Material { diffuse: Some("a.dds".into()), ..Material::default() }));
    }

    #[test]
    fn a_picture_that_is_not_shipped_counts_once() {
        let zeros = anno_files::zeros::Zeros { diffuse: true, ..Default::default() };
        let of = |missing: &[&str]| Material {
            missing: missing.iter().map(|own| own.to_string()).collect(),
            zeros,
            ..Material::default()
        };
        let mut lacks = Lacks::default();
        lacks.takes("wall.rdm stone", &of(&["data/a/b_diff.psd"]));
        lacks.takes("wall.rdm roof", &of(&["data\\A\\b_diff.psd", "the sheen"]));
        assert_eq!(lacks.pictures(), ["data/a/b_diff.psd (wall.rdm stone)"]);
        assert_eq!(lacks.others, BTreeSet::from(["wall.rdm roof: the sheen".to_owned()]));
        assert!(
            lacks
                .about()
                .ends_with("2 materials have no colour without them: their parts are not drawn")
        );
        assert!(!Lacks::default().about().contains("not drawn"));
    }

    #[test]
    fn what_is_missing_comes_first() {
        let none = BTreeSet::new;
        let (lines, is_good) = told("a.cfg", "Models=1", &Parts::default(), |_| true, none());
        assert!(is_good && lines[0].starts_with("OK"));
        let broken = BTreeSet::from(["c.dds (wall.rdm stone)".to_owned()]);
        let (lines, is_good) = told("a.cfg", "Models=1", &Parts::default(), |_| true, broken);
        assert!(!is_good);
        assert_eq!(lines[0], "NEEDS A LOOK: 1 that cannot be read");
        assert!(lines.contains(&"  c.dds (wall.rdm stone)".to_string()));
        let found = Parts { missing: vec!["b.prp".into(), "b.prp".into()], ..Parts::default() };
        let (lines, is_good) = told("a.cfg", "Models=1", &found, |_| true, none());
        assert!(!is_good);
        assert_eq!(lines[0], "NEEDS A LOOK: 1 missing");
        assert!(lines.contains(&"  b.prp ×2".to_string()));
        let found = Parts { unread_lamps: 2, ..Parts::default() };
        let (lines, is_good) = told("a.cfg", "Models=1", &found, |_| true, none());
        assert!(!is_good);
        assert_eq!(lines[0], "NEEDS A LOOK: 2 light(s) that cannot be read");
        assert!(lines.iter().any(|own| own.starts_with("Lights that cannot be read: 2 (")));
    }
}
