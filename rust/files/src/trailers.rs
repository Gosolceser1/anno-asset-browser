//! What a vehicle pulls: the wagon behind the horse, the cage behind the animal handler (`Trailer`
//! of its asset; both games). The parts are .cfg files of their own. Read again in both exes by
//! `checks`, 2026-12-27; Anno 1800: the fields 0x142114700, which file 0x140dd22b0, where
//! 0x140dd2040 with 0x141c16020 and 0x141c15ba0; Anno 117: 0x142894cf0, 0x1437f75b0, 0x1437f7260,
//! 0x1404eb870.
//!
//! There are `TrailerCount` parts, none where nobody says how many (0x1421146d3, 0x142894c98). The
//! last one is of `TrailerEndPartCfgVariations`, those before it of
//! `TrailerMiddlePartCfgVariations`; without a list for the middle all are ends, without one for
//! the end all are middle ones. Each part hangs with the dummy at its front on the dummy at the
//! back of what is before it, in line with it. What is only for a vehicle that drives, how stiff
//! it follows, is not read.
//!
//! A train of Anno 1800 that carries goods (`UnitType` Train) needs no dummies: the middle of each part is so far behind
//! the middle of the one before as `TrainParameters` says, `UnscaledDistanceFirstToSecond` for the first and
//! `UnscaledDistanceTrailerToTrailer` for the rest. The game multiplies both with `UnitScaleFactor` (0x140ee8150), as it
//! does with the vehicles, and puts the hooks half of it before and behind the middle (0x140c0af10 to 0x140c0af86); here
//! all is as large as its model. Only the behaviour 19 of a unit has them (the cast 0x140c0af01 asks for what 0x140eff800
//! makes for it), `INTERNAL_TransportationTrain`; a parade goes by the boxes of its parts, and is not placed. Read by
//! `shows` and `files`, 2026-12-31.
//!
//! How many wagons such a train has (`TrailerType` TrainDynamic) is not its `TrailerCount`, which the game leaves out
//! (0x140ee2a5f puts -1 there, and 0x140c0abdc then asks the train itself, 0x141881ef0). Its load says it, [`ByLoad`]:
//! a station sends a train with what it has, never less than one number and never more than another, rounded up to whole
//! twenties (0x140dd599e to 0x140dd59e6); the train gets a wagon for every `NewWagonThreshold` of it, one at least and
//! `MaxWagonCount` at most (0x141100815 to 0x141100838; both of the transporter whose `FeedbackType` is TrainTransporter):
//! `wagons = min(MaxWagonCount, max(1, load / max(1, NewWagonThreshold)))`, whole numbers. Nor are they of the lists of the
//! train: they are of the first style of `TrailerStyleToCfgs` of the session (0x140c0ad28 gives the style, 0 for each,
//! 0x140ee43a0 fills the lists; the names of the styles lie at 0x1452d22f0). A file alone has no load: here it is the
//! most that is sent (ours, and told). Job 298 of DeepSeek, read again by files (Opus 5.6, Medium), 2027-01-01.
//!
//! Which variation it is the game draws from the number of the vehicle, by `RelativeProbability`.
//! A file alone has no such number: here it is the likeliest, the first of several (ours, and
//! told).
use std::collections::HashMap;

use crate::cfg::{Node, Place, resolved};
use crate::game::{Game, Which};
use crate::inherited::{self, Assets};
use crate::mounts::{Mount, Mounted, dummies};
use crate::program::Program;
use crate::ships::down;

/// The only kind whose parts hang on dummies.
const COACH: &str = "Coach";
/// The `UnitType` of a train that carries goods.
const TRAIN: &str = "Train";
/// The `TrailerType` whose parts are counted by the load.
const BY_LOAD: &str = "TrainDynamic";
/// The `FeedbackType` of the transporter that is a train (the number 3 at 0x1411007a3).
const TRANSPORTER: &str = "TrainTransporter";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trailer {
    pub count: usize,
    pub kind: String,
    /// The files, each with its weight.
    pub middle: Vec<(String, i64)>,
    pub end: Vec<(String, i64)>,
    /// From middle to middle, of the vehicle and the first part and of two parts. None: nothing says so.
    pub spacing: Option<[f64; 2]>,
    /// What makes the count of a train that carries goods; the count is then that of the full load.
    pub by_load: Option<ByLoad>,
}

/// How many wagons a train of Anno 1800 has for what it carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ByLoad {
    /// The least and the most that a station sends.
    pub sent: [i32; 2],
    /// What is sent is a multiple of it, rounded up.
    step: i32,
    threshold: i32,
    most: i32,
}

impl ByLoad {
    /// The wagons behind the engine when its station has *stock*.
    pub fn wagons(&self, stock: i32) -> usize {
        let load =
            (stock.clamp(self.sent[0], self.sent[1]) + self.step - 1) / self.step * self.step;
        usize::try_from((load / self.threshold.max(1)).max(1).min(self.most)).unwrap_or(0)
    }

    fn read(text: &[u8], defaults: &Node, game: &Game) -> Option<Self> {
        let usual = inherited::default(defaults, "defaultvalues", "transporter7");
        let mut assets = Assets::read(text, b"<NewWagonThreshold")?;
        let lines = assets.with_tag();
        let own = lines.iter().find_map(|line| {
            let own = assets.whole(line, &["transporter7"], &HashMap::new())?;
            own.value("feedbacktype").trim().eq_ignore_ascii_case(TRANSPORTER).then_some(own)
        })?;
        let number = |name: &str| {
            let said = [Some(&own), usual].into_iter().flatten().map(|own| own.value(name).trim());
            said.filter(|own| !own.is_empty()).map(str::to_owned).next()?.parse::<i32>().ok()
        };
        // mov ecx,[r14+68h]; at least ..; at most ..; add ..; by 20 (66666667h, sar 3); times 5, then shl ..
        const FORM: &str = "41 8b 4e 68 83 f9 ?? 7d 0b b9 ?? ?? ?? ?? 41 89 4e 68 eb 15 81 f9 ?? ?? ?? ?? 7e 0d \
            41 c7 46 68 ?? ?? ?? ?? b9 ?? ?? ?? ?? 83 c1 ?? b8 67 66 66 66 f7 e9 c1 fa 03 8b c2 c1 e8 1f 03 d0 \
            8d 0c 92 c1 e1 ??";
        let (_, code) = Program::open(&game.exe()).ok()?.located(0x1_40DD_599E, FORM)?;
        let at = |from: usize| Some(i32::from_le_bytes(code.get(from..from + 4)?.try_into().ok()?));
        let step = 5 << code.last()?;
        let is_up = i32::from(*code.get(43)?) + 1 == step;
        let (threshold, most) = (number("newwagonthreshold")?, number("maxwagoncount")?);
        is_up.then_some(Self { sent: [at(10)?, at(22)?], step, threshold, most })
    }
}

/// The wagons of the train that carries goods: the first style of `TrailerStyleToCfgs`.
fn styled(text: &[u8], defaults: &Node, game: &Game) -> Option<Vec<(String, i64)>> {
    const WHERE: &str = "feedbacksessiondescription";
    let program = Program::open(&game.exe()).ok()?;
    let name = program.text(u64::from_le_bytes(program.exactly(0x1_452D_22F0)?))?;
    let weights = inherited::default(defaults, "defaultcontainervalues", WHERE);
    let mut assets = Assets::read(text, b"<TrailerStyleToCfgs>")?;
    let lines = assets.with_tag();
    lines.iter().find_map(|line| {
        let own = assets.whole(line, &[WHERE], &HashMap::new())?;
        let own = down(&own, &["trailerstyletocfgs", &name.to_lowercase()])?;
        let usual = weights.and_then(|own| down(own, &["trailerstyletocfgs", "trailercfgs"]));
        Some(variations(own, "trailercfgs", "trailercfg", usual)).filter(|own| !own.is_empty())
    })
}

/// The files of the *list* of *own*, each with its weight; *usual*: what stands for a weight that is not said.
fn variations(own: &Node, list: &str, file: &str, usual: Option<&Node>) -> Vec<(String, i64)> {
    let usual = usual.map(|own| own.value("relativeprobability"));
    let one = |own: &Node| {
        let file = Some(own.value(file)).filter(|own| !own.is_empty())?;
        let weight = Some(own.value("relativeprobability")).filter(|own| !own.is_empty()).or(usual);
        Some((resolved("", file), weight?.trim().parse().ok()?))
    };
    let items = own.child(list).into_iter().flat_map(|own| &own.children);
    items.filter(|own| own.name == "item").filter_map(one).collect()
}

/// What `TrainParameters` says of *spacing*; what it leaves out is as the properties have it.
fn spacing(text: &[u8], defaults: &Node) -> Option<[f64; 2]> {
    const WHERE: &str = "feedbackparametersglobal";
    let usual = inherited::default(defaults, "defaultvalues", WHERE);
    let usual = usual.and_then(|own| own.child("trainparameters"));
    let mut assets = Assets::read(text, b"<TrainParameters>")?;
    let line = assets.with_tag().into_iter().next()?;
    let own = assets.whole(&line, &[WHERE], &HashMap::new())?;
    let own = own.child("trainparameters");
    let number = |name: &str| {
        let said = [own, usual].into_iter().flatten().map(|own| own.value(name).trim());
        let said = said.filter(|own| !own.is_empty()).map(str::to_owned).next()?;
        said.parse::<f64>().ok().filter(|own| *own > 0.0)
    };
    Some([number("unscaleddistancefirsttosecond")?, number("unscaleddistancetrailertotrailer")?])
}

/// The dummies at the back of what is before and at the front of the part.
fn hooks(which: Which) -> [&'static str; 2] {
    match which {
        Which::Anno1800 => ["joint_back", "joint_front"],
        Which::Anno117 => ["vehicle_back", "trailer_front"],
    }
}

/// For each .cfg what the first asset of assets.xml, the *text*, that shows it pulls.
pub fn read(text: &[u8], game: &Game) -> Option<HashMap<String, Trailer>> {
    let usual = inherited::usual(game, &["trailer"])?;
    let defaults = inherited::defaults(game)?;
    let kind = inherited::default(&defaults, "defaultvalues", "trailer")
        .map(|own| own.value("trailertype"));
    let weights = inherited::default(&defaults, "defaultcontainervalues", "trailer");
    let of = |own: &Node| trailer(own, kind.unwrap_or_default(), weights);
    let spacing = (game.which == Which::Anno1800).then(|| spacing(text, &defaults)).flatten();
    let tags = b"<TrailerEndPartCfgVariations\n<TrailerMiddlePartCfgVariations\n<TrailerCount";
    let mut assets = Assets::read(text, tags)?;
    assets.with_templates(&usual, |own| of(own).count > 0);
    let (mut found, mut trains) = (HashMap::new(), None);
    for line in assets.with_tag() {
        let own = assets.whole(&line, &["trailer"], &usual).as_ref().map(of);
        let Some(mut own) =
            own.filter(|own| own.count > 0 && !(own.middle.is_empty() && own.end.is_empty()))
        else {
            continue;
        };
        let unit = assets.whole(&line, &["trafficfeedbackunit"], &HashMap::new());
        if unit.is_some_and(|own| own.value("unittype").trim().eq_ignore_ascii_case(TRAIN)) {
            own.spacing = spacing;
        }
        if game.which == Which::Anno1800 && own.kind.eq_ignore_ascii_case(BY_LOAD) {
            let (by_load, wagons) = trains.get_or_insert_with(|| {
                (ByLoad::read(text, &defaults, game), styled(text, &defaults, game))
            });
            // NOT FOUND: none of them, `hang` says it.
            own.by_load = *by_load;
            own.count = by_load.map_or(0, |own| own.wagons(own.sent[1]));
            (own.middle, own.end) = (vec![], wagons.clone().unwrap_or_default());
        }
        for file in assets.first(&line, |own| vehicles(own, game)) {
            // The train that carries goods goes before an asset that shows the same engine and that nothing says how to
            // place: 1010186, which comes first in assets.xml.
            let known = found.entry(file).or_insert_with(|| own.clone());
            if own.spacing.is_some() && known.spacing.is_none() {
                known.clone_from(&own);
            }
        }
    }
    Some(found)
}

/// The files of a vehicle: one of the streets has a tag of its own for it.
fn vehicles(asset: &Node, game: &Game) -> Vec<String> {
    let own = down(asset, &["values", "trafficfeedbackunit"]).map(|own| own.value("cfgpath"));
    let own =
        own.filter(|own| !own.is_empty()).map(|own| resolved("", own)).filter(|own| game.has(own));
    let mut all = inherited::files(asset, game);
    all.extend(own);
    all
}

fn trailer(own: &Node, kind: &str, weights: Option<&Node>) -> Trailer {
    let list =
        |name: &str| variations(own, name, "cfgvariation", weights.and_then(|own| own.child(name)));
    let said = own.value("trailertype").trim();
    Trailer {
        count: own.value("trailercount").trim().parse().unwrap_or(0),
        kind: if said.is_empty() { kind } else { said }.trim().to_owned(),
        middle: list("trailermiddlepartcfgvariations"),
        end: list("trailerendpartcfgvariations"),
        spacing: None,
        by_load: None,
    }
}

impl Trailer {
    /// The files that the part number *at* can be.
    fn choices(&self, at: usize) -> &[(String, i64)] {
        let is_end = self.middle.is_empty() || !self.end.is_empty() && at + 1 == self.count;
        if is_end { &self.end } else { &self.middle }
    }
}

/// The likeliest one, the first of several; None: none can come.
fn likeliest(all: &[(String, i64)]) -> Option<&str> {
    let most = all.iter().map(|own| own.1).max().filter(|own| *own > 0)?;
    all.iter().find(|own| own.1 == most).map(|own| own.0.as_str())
}

/// Anno 1800: hooks on the wrong side change it. The least x that the front of a part has then, and the most that the
/// back has: 0x141c16020, two numbers behind these instructions, read 2026-12-27. None: NOT FOUND.
fn sides(game: &Game) -> Option<[f64; 2]> {
    let program = Program::open(&game.exe()).ok()?;
    let number = |at, form| {
        let (at, code) = program.located(at, form)?;
        let way =
            code.windows(4).position(|own| own[..2] == [0x0F, 0x10] || own[..2] == [0x0F, 0x5D])?
                + 3;
        let step = i32::from_le_bytes(code.get(way..way + 4)?.try_into().ok()?);
        let place = (at + way as u64 + 4).checked_add_signed(step.into())?;
        Some(f64::from(f32::from_le_bytes(program.exactly(place)?)))
    };
    Some([
        number(0x1_41C1_6046, "f3 0f 10 05 ?? ?? ?? ?? 0f 57 d3 f3 0f 5f c2 f3 0f 11 41 0c")?,
        number(0x1_41C1_6067, "f3 0f 5d 05 ?? ?? ?? ?? f3 0f 11 41 04")?,
    ])
}

/// The x of the *back* and of the *front* as they count: on the right *sides* of what they belong to.
fn mended([back, front]: [f64; 2], [least, most]: [f64; 2]) -> [f64; 2] {
    [
        if back >= 0.0 { most.min(-back) } else { back },
        if front <= 0.0 { least.max(-front) } else { front },
    ]
}

/// Where a part stands whose front has the x *front* behind something at *before* whose back is at *back*, x and z each.
/// All look along x. The z of the front never counts (0x141c16031, 0x1437f7451).
fn behind(before: [f64; 2], back: [f64; 2], front: f64) -> [f64; 2] {
    [before[0] + back[0] - front, before[1] + back[1]]
}

/// Puts what the vehicle *cfg* pulls behind it.
pub fn hang(cfg: &str, own: &Trailer, game: &Game, found: &mut Mounted) {
    let is_coach = own.kind.eq_ignore_ascii_case(COACH);
    if !is_coach && own.spacing.is_none() {
        found.notes.push(format!("{} parts of a {} are not placed", own.count, own.kind));
        return;
    }
    if let Some(by_load) = own.by_load {
        let [least, most] = by_load.sent.map(|own| by_load.wagons(own));
        found
            .told
            .push(format!("wagons: {least} to {most} by what it carries, here with all it can"));
    } else if own.kind.eq_ignore_ascii_case(BY_LOAD) {
        found.notes.push("how many wagons it has for its load is NOT FOUND".to_owned());
    }
    let hooks = hooks(game.which);
    let hook = |cfg: &str, number: usize| {
        let all = dummies(cfg, game);
        let own = all
            .iter()
            .find(|own| own.0.eq_ignore_ascii_case(hooks[number]))
            .map(|own| own.1.position);
        // Without the dummy it is as far off as the vehicle is large: 1, as nothing makes it larger here.
        let side = if number == 0 { -1.0 } else { 1.0 };
        own.map_or([side, 0.0], |own| [own[0], own[2]])
    };
    let (mut before, mut at) = (cfg.to_owned(), [0.0; 2]);
    for number in 0..own.count {
        let choices = own.choices(number);
        let Some(file) = likeliest(choices).filter(|own| game.has(own)) else {
            found.notes.push(format!("no model for part {} behind it", number + 1));
            return;
        };
        let (mut back, mut front) = match own.spacing.filter(|_| !is_coach) {
            Some([first, rest]) => {
                let half = if number == 0 { first } else { rest } / 2.0;
                ([-half, 0.0], [half, 0.0])
            }
            None => (hook(&before, 0), hook(file, 1)),
        };
        if game.which == Which::Anno1800 && (back[0] >= 0.0 || front[0] <= 0.0) {
            let Some(sides) = sides(game) else {
                found.notes.push(format!(
                    "{file}: hooks on the wrong side, what the game does then is NOT FOUND"
                ));
                return;
            };
            [back[0], front[0]] = mended([back[0], front[0]], sides);
        }
        at = behind(at, back, front[0]);
        if choices.len() > 1 {
            found.told.push(format!("behind it: one of {}, the game draws which", choices.len()));
        }
        let place = Place { position: [at[0], 0.0, at[1]], ..Place::default() };
        let label = format!("part {} that it pulls", number + 1);
        found.all.push(Mount { cfg: file.to_owned(), place, joint: None, label });
        before = file.to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue;
    use crate::mounts::Mounts;

    fn node(count: &str, lists: &[(&str, &[&str])]) -> Node {
        let list = |own: &(&str, &[&str])| {
            let item = |own: &&str| format!("<Item><CfgVariation>data/{own}</CfgVariation></Item>");
            let items: String = own.1.iter().map(item).collect();
            format!("<Trailer{0}PartCfgVariations>{items}</Trailer{0}PartCfgVariations>", own.0)
        };
        Node::read(&format!("{count}{}", lists.iter().map(list).collect::<String>()))
    }

    #[test]
    fn the_last_part_is_the_end() {
        let weight = "<RelativeProbability>10</RelativeProbability>";
        let usual = Node::read(&format!(
            "<TrailerMiddlePartCfgVariations>{weight}</TrailerMiddlePartCfgVariations>\
             <TrailerEndPartCfgVariations>{weight}</TrailerEndPartCfgVariations>"
        ));
        let of = |lists: &[(&str, &[&str])]| {
            let own =
                trailer(&node("<TrailerCount>3</TrailerCount>", lists), "Coach", Some(&usual));
            assert_eq!(own.kind, "Coach");
            (0..own.count)
                .map(|at| likeliest(own.choices(at)).map(String::from))
                .collect::<Vec<_>>()
        };
        let file = |own: &str| Some(format!("data/{own}"));
        assert_eq!(
            of(&[("Middle", &["m"]), ("End", &["e", "f"])]),
            [file("m"), file("m"), file("e")]
        );
        assert_eq!(of(&[("End", &["e"])]), [file("e"), file("e"), file("e")]);
        assert_eq!(of(&[("Middle", &["m"])]), [file("m"), file("m"), file("m")]);
        // Nobody says how many: none.
        assert_eq!(trailer(&node("", &[("End", &["e"])]), "Coach", Some(&usual)).count, 0);
        assert_eq!(likeliest(&[("a".into(), 1), ("b".into(), 5), ("c".into(), 5)]), Some("b"));
        assert_eq!(likeliest(&[("a".into(), 0)]), None);
    }

    #[test]
    fn more_wagons_for_more_load() {
        let own = ByLoad { sent: [60, 200], step: 20, threshold: 20, most: 10 };
        let of = |own: ByLoad| [0, 60, 61, 80, 81, 181, 900].map(|stock| own.wagons(stock));
        assert_eq!(of(own), [3, 3, 4, 4, 5, 10, 10]);
        assert_eq!(of(ByLoad { most: 4, ..own }), [3, 3, 4, 4, 4, 4, 4]);
        assert_eq!(of(ByLoad { threshold: 500, ..own }), [1; 7]);
    }

    #[test]
    fn one_behind_the_other() {
        let first = behind([0.0; 2], [-2.0, 0.1], 0.5);
        assert_eq!(first, [-2.5, 0.1]);
        assert_eq!(behind(first, [-1.0, 0.0], 0.5), [-4.0, 0.1]);
    }

    #[test]
    fn hooks_on_the_wrong_side_change_it() {
        let of = |back, front| mended([back, front], [0.1, -0.1]);
        assert_eq!(of(-2.0, 0.5), [-2.0, 0.5]);
        assert_eq!(of(2.0, -0.5), [-2.0, 0.5]);
        assert_eq!(of(0.0, 0.0), [-0.1, 0.1]);
    }

    /// Every vehicle that pulls something, and what is behind it.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn the_wagons_of_the_games() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let all =
                read(&game.bytes(catalogue::sources(game.which).assets).unwrap(), &game).unwrap();
            let begun = std::time::Instant::now();
            let mounts = Mounts::read(&game).unwrap();
            println!("READ {:?}: all that is mounted in {:?}", game.which, begun.elapsed());
            let mut files: Vec<_> = all.iter().collect();
            files.sort_unstable_by_key(|own| own.0);
            let mut none = 0;
            for (file, own) in files {
                let found = mounts.on(file, None, &game);
                let at: Vec<_> = found
                    .all
                    .iter()
                    .map(|own| (own.cfg.rsplit('/').next(), own.place.position))
                    .collect();
                let has = |cfg: &str, hook: usize| {
                    dummies(cfg, &game)
                        .iter()
                        .any(|own| own.0.eq_ignore_ascii_case(hooks(game.which)[hook]))
                };
                let hooked = (has(file, 0), found.all.iter().all(|own| has(&own.cfg, 1)));
                println!(
                    "PULLS {file}: {} {at:?}, dummies {hooked:?}, {:?} {:?}",
                    own.kind, found.told, found.notes
                );
                none += usize::from(found.all.is_empty());
            }
            if game.which == Which::Anno1800 {
                let [least, most] = sides(&game).unwrap();
                println!("SIDES {least} {most}");
                assert!(least > 0.0 && most == -least);
            }
            // The train of the oil: all wagons of a full load, each as far behind the one before as the data says.
            if game.which == Which::Anno1800 {
                let train = &all["data/graphics/vehicle/railway_01/railway_01.cfg"];
                let found =
                    mounts.on("data/graphics/vehicle/railway_01/railway_01.cfg", None, &game);
                let [first, rest] = train.spacing.unwrap();
                let wagons = found.all.iter().filter(|own| own.label.ends_with("that it pulls"));
                let at: Vec<_> = wagons.map(|own| own.place.position).collect();
                let wanted = |own: usize| [-first - own as f64 * rest, 0.0, 0.0];
                assert!(train.count > 0);
                assert_eq!(at, (0..train.count).map(wanted).collect::<Vec<_>>());
            }
            println!("PULLS {:?}: {} files, {none} show nothing", game.which, all.len());
            assert!(!all.is_empty());
        }
    }
}
