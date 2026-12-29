//! What moves of one object: the second half of "Debug report" (app/package_motion.py and
//! app/anim_debug.py). The sequences of its .cfg and the clips that they play, and what its people
//! play in each state of the .fc, the shown one first. Not here: how the numbers of a step were
//! found, because this program has no numbers of its own for them.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use anno_files::animation::{Animations, named};
use anno_files::cfg::Node;
use anno_files::game::Game;
use anno_files::mounts::Mount;
use anno_files::parts::{Around, Kind, Wish, whole};
use anno_files::people::{Actor, Asked, Found};
use anno_files::sequence::{Play, Sequence, Sequences};

use crate::cast;
use crate::dice::Dice;
use crate::plays::Names;
use crate::shelf::Shelf;

const LISTED: usize = 60; // people, and sequences of the object

/// One .cfg of the object, as it stands there.
#[derive(Default)]
struct Seen {
    /// Its models that are drawn, by their numbers in the file.
    models: BTreeSet<usize>,
    cloths: BTreeSet<usize>,
    /// What moves them.
    sequence: Option<i64>,
}

/// The lines about the .cfg *file*, and how many problems they name. *picked*: the sequence that
/// the player bar plays in place of the object's own.
pub fn report(
    shelf: &Shelf,
    file: &str,
    picked: Option<i64>,
    stops: &dyn Fn() -> bool,
) -> Result<(Vec<String>, usize), String> {
    let game = &shelf.game;
    let read = |file: &str| {
        let own = game.bytes(&game.loaded_cfg(&file.to_lowercase()))?;
        Ok(Node::read(&String::from_utf8_lossy(&own)))
    };
    let root = read(file)?;
    let opening = cast::opening(file, game, &shelf.catalogue);
    let own = Sequences::read(&root);
    let play = Play {
        sequence: picked.or(opening.starts),
        preferred: opening.names.preferred(),
        ..Play::default()
    };
    let plays = own.playing(&play).and_then(|own| own.sequence);
    let why = match plays {
        None => "",
        own if own == picked => "on show",
        own if own == opening.starts => "ordered by the game's files",
        _ => "played",
    };
    let (mut lines, mut problems) = (Vec::new(), Vec::new());
    if let Some(picked) = picked {
        let name = opening.names.of(picked, "");
        let is_there = own.all.iter().any(|own| own.id == picked);
        let end = if is_there { "" } else { "; this file has no such sequence" };
        lines.push(format!("On show, in place of its own: {name}{end}"));
    }
    lines.extend(["".into(), format!("Sequences: {}", own.all.len())]);
    lines.extend(sequences(&own.all, plays, why, &opening.names));
    match Animations::open(game) {
        Ok(animations) => {
            let mut there = seen(game, file, &opening.mounts, &play);
            let top = there.remove(&game.loaded_cfg(&file.to_lowercase())).unwrap_or_default();
            problems.extend(lost(game, &animations, file, &root));
            let played = own.all.iter().find(|one| Some(one.id) == plays);
            problems.extend(played.iter().flat_map(|own| still(&root, own, &top.models)));
            let cfg = (file, &root);
            let many = root.entries("models", "MODEL").count();
            lines.extend([String::new(), format!("Models: {many}")]);
            lines.extend(models(game, &animations, cfg, (played, &top.models), true));
            let cloths: usize = there.values().chain([&top]).map(|own| own.cloths.len()).sum();
            // Its own, as the Python report tells them for each .cfg; those of the others stand at
            // their lines below.
            let own_cloths = top.cloths.len();
            lines.push(format!("Cloths in the wind: {own_cloths} in this .cfg, {cloths} in all"));
            let (told, wrong) = others(game, &animations, &opening.names, &there, (&read, stops));
            lines.extend(told);
            problems.extend(wrong);
        }
        Err(why) => problems.push(format!("NOT FOUND: the animations: {why}")),
    }
    if let Some(people) = opening.people.as_ref().filter(|_| !stops()) {
        let on = |state| people.on(file, &Asked { state, ground: 0.0 }, game);
        // The one that is shown first: whoever asks first draws the numbers for the others too.
        if let Some(shown) = on(None) {
            let others: Vec<String> =
                shown.states.iter().map(|&own| people.state_name(own)).collect();
            lines.extend([String::new(), format!("States of the .fc: {}", others.join(", "))]);
            let rest = shown.states.iter().filter(|own| **own != shown.state);
            let rest: Vec<Found> = rest.filter_map(|&own| on(Some(own))).collect();
            let mut have = BTreeMap::new();
            for found in [shown].iter().chain(&rest) {
                let (told, wrong) = in_state(
                    found,
                    people.state_name(found.state),
                    &opening.names,
                    &mut have,
                    &read,
                );
                lines.extend(told);
                problems.extend(wrong);
            }
        }
    }
    // The same problem of several people is said once, as the Python window does.
    let mut said = BTreeSet::new();
    problems.retain(|own| said.insert(own.clone()));
    let count = problems.len();
    let told = if count == 0 { "none found".into() } else { count.to_string() };
    let mut all = vec![String::new(), format!("Problems of what moves: {told}")];
    all.extend(problems.into_iter().map(|own| format!("  {own}")));
    all.extend(lines);
    Ok((all, count))
}

/// Who is there in one state, and what is wrong with them. *have*: the sequences of each .cfg
/// that was looked at.
fn in_state(
    found: &Found,
    state: String,
    names: &Names,
    have: &mut BTreeMap<String, Option<Sequences>>,
    read: &impl Fn(&str) -> Result<Node, String>,
) -> (Vec<String>, Vec<String>) {
    let many = found.actors.len();
    let mut lines = vec![String::new(), format!("People and animals in the state {state}: {many}")];
    let mut problems = Vec::new();
    // What is wrong with several of them is one problem.
    let mut wrong: Vec<(String, String, usize)> = Vec::new();
    if found.waiting > 0 {
        lines.push(format!("  {} wait for ever for another one", found.waiting));
    }
    for (number, actor) in found.actors.iter().enumerate() {
        if number < LISTED {
            lines.extend(person(actor, names));
        }
        let all = match &actor.cfg {
            None => vec!["no model .cfg, not drawn".into()],
            Some(cfg) => {
                let has = have
                    .entry(cfg.clone())
                    .or_insert_with(|| read(cfg).ok().map(|own| Sequences::read(&own)));
                unplayed(actor, cfg, has.as_ref())
            }
        };
        for own in all {
            match wrong.iter_mut().find(|known| known.0 == own) {
                Some(known) => known.2 += 1,
                None => wrong.push((own, called(actor), 1)),
            }
        }
    }
    problems.extend(wrong.into_iter().map(|(what, who, many)| {
        let more = if many > 1 { format!(" and {} more", many - 1) } else { String::new() };
        format!("{state}: {who}{more}: {what}")
    }));
    more(&mut lines, many);
    let skipped = found.skipped.iter();
    lines.extend(skipped.map(|(config, why)| format!("  config {config} skipped: {why}")));
    (lines, problems)
}

/// The object whose .cfg plays the animation *clip*, and its first sequence that does; None: no
/// .cfg near it names it (`_animation_owner_model` of app/anno_asset_browser.py, but only what the
/// files say: that one also guessed by the names of models).
pub fn plays_on(game: &Game, clip: &str) -> Option<(String, Option<i64>)> {
    let folder = clip.rsplit_once('/')?.0;
    let home = format!("{}/", folder.rsplit_once('/').map_or(folder, |own| own.0));
    let animations = Animations::open(game).ok()?;
    let leaf = clip.rsplit('/').next()?.strip_suffix(".rdm")?;
    let mut near: Vec<&str> =
        game.names().filter(|own| own.starts_with(&home) && own.ends_with(".cfg")).collect();
    near.sort_unstable();
    let mut first = None;
    for cfg in near {
        let Ok(bytes) = game.bytes(cfg) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        if !text.to_lowercase().contains(leaf) {
            continue;
        }
        let root = Node::read(&text);
        let models = 0..root.entries("models", "MODEL").count();
        let plays = models.flat_map(|model| {
            let all = animations.of(game, cfg, &root, model).into_iter().enumerate();
            let own = all.filter(|own| own.1.as_ref().is_some_and(|own| own.file == clip));
            own.map(|own| (model, own.0)).collect::<Vec<_>>()
        });
        let plays: Vec<(usize, usize)> = plays.collect();
        if plays.is_empty() {
            continue;
        }
        let has_it = |own: &Sequence| {
            own.clips.iter().any(|own| plays.contains(&(own.model, own.animation)))
        };
        let sequence = Sequences::read(&root).all.iter().find(|own| has_it(own)).map(|own| own.id);
        if sequence.is_some() {
            return Some((cfg.into(), sequence));
        }
        first = first.or_else(|| Some((cfg.to_owned(), None)));
    }
    first
}

/// The animations in the .cfg *file* whose clip the game does not have.
fn lost(game: &Game, animations: &Animations, file: &str, root: &Node) -> Vec<String> {
    let mut found = Vec::new();
    for (number, model) in root.entries("models", "MODEL").enumerate() {
        let clips = animations.of(game, file, root, number);
        for (clip, name) in clips.iter().zip(named(root, number)) {
            // The files of the game leave some names empty: such a clip is none, and nothing is lost.
            if name.trim().is_empty() {
                continue;
            }
            let model = model_of(model);
            found.extend(match clip {
                None => Some(format!("model {number} {model}: clip {name} says too little")),
                Some(own) if own.file.is_empty() => {
                    Some(format!("model {number} {model}: clip {name} is not in the archives"))
                }
                Some(_) => None,
            });
        }
    }
    found
}

fn model_of(node: &Node) -> &str {
    node.value("filename").rsplit(['/', '\\']).next().unwrap_or_default()
}

/// What each model has, which of its clips the sequence *played* begins with, and whether it is
/// *drawn*. Without *has_all* only those that have animations.
fn models(
    game: &Game,
    animations: &Animations,
    (file, root): (&str, &Node),
    (played, drawn): (Option<&Sequence>, &BTreeSet<usize>),
    has_all: bool,
) -> Vec<String> {
    let mut lines = Vec::new();
    let all = root.entries("models", "MODEL").enumerate();
    let all: Vec<_> = all.filter(|own| has_all || !named(root, own.0).is_empty()).collect();
    for &(number, model) in all.iter().take(LISTED) {
        let clips = animations.of(game, file, root, number);
        let first = played.and_then(|own| own.clips.iter().find(|own| own.model == number));
        let plays = first.map_or_else(
            || "none (still)".to_owned(),
            |own| match clips.get(own.animation) {
                Some(Some(clip)) if !clip.file.is_empty() => {
                    clip.file.rsplit('/').next().unwrap_or_default().to_owned()
                }
                _ => format!("clip {} MISSING", own.animation),
            },
        );
        let (name, many) = (model_of(model), clips.len());
        let end = if drawn.contains(&number) { "" } else { ", not drawn" };
        lines.push(format!("  model {number} {name}: {many} animation(s), plays {plays}{end}"));
    }
    more(&mut lines, all.len());
    lines
}

/// The models that are *drawn* and have animations, while the sequence *played* has none of them.
fn still(root: &Node, played: &Sequence, drawn: &BTreeSet<usize>) -> Vec<String> {
    let models = root.entries("models", "MODEL").enumerate();
    let models = models.filter(|own| drawn.contains(&own.0));
    let told = models.filter_map(|(number, model)| {
        let many = named(root, number).len();
        let is_still = many > 0 && played.clips.iter().all(|own| own.model != number);
        is_still.then(|| {
            format!(
                "model {number} {}: has {many} animation(s) but sequence {} plays none of them \
                 (stands still)",
                model_of(model),
                played.id
            )
        })
    });
    told.collect()
}

/// The .cfg files whose parts stand in the object *file*, each once, as the game loads it.
fn seen(game: &Game, file: &str, mounts: &[Mount], play: &Play) -> BTreeMap<String, Seen> {
    let dice = Dice::of(file);
    let random = &|| dice.roll();
    let wish = Wish { play: play.clone(), variant: 0, ground: 0.0, random };
    let around = Around { mounts, ..Around::default() };
    let mut all: BTreeMap<String, Seen> = BTreeMap::new();
    for part in whole(file, &around, &wish, game).all {
        let own = all.entry(game.loaded_cfg(&part.cfg.to_lowercase())).or_default();
        match part.kind {
            Kind::Model => {
                own.models.insert(part.entry);
                own.sequence = own.sequence.or(part.sequence);
            }
            Kind::Cloth => {
                own.cloths.insert(part.entry);
            }
            Kind::Decal | Kind::Prop => {}
        }
    }
    all
}

/// What the other .cfg files in the object play and can play, and what is wrong there.
fn others(
    game: &Game,
    animations: &Animations,
    names: &Names,
    there: &BTreeMap<String, Seen>,
    (read, stops): (&impl Fn(&str) -> Result<Node, String>, &dyn Fn() -> bool),
) -> (Vec<String>, Vec<String>) {
    let mut lines = vec![String::new(), format!("Other .cfg files in it: {}", there.len())];
    let mut problems = Vec::new();
    for (number, (cfg, seen)) in there.iter().enumerate().take_while(|_| !stops()) {
        let base = cfg.rsplit('/').next().unwrap_or(cfg);
        let Ok(root) = read(cfg) else {
            problems.push(format!("{base}: it cannot be read"));
            continue;
        };
        let own = Sequences::read(&root).all;
        let played = own.iter().find(|own| Some(own.id) == seen.sequence);
        let wrong = lost(game, animations, cfg, &root).into_iter();
        let still = played.iter().flat_map(|own| still(&root, own, &seen.models));
        problems.extend(wrong.chain(still).map(|own| format!("{base}: {own}")));
        if number < LISTED {
            let plays = played.map_or("nothing".into(), |own| names.of(own.id, ""));
            let (many, cloths) = (own.len(), seen.cloths.len());
            lines.push(format!("  {base}: plays {plays}, {many} sequence(s), {cloths} cloth(s)"));
            let mut more = sequences(&own, seen.sequence, "played", names);
            more.extend(models(game, animations, (cfg, &root), (played, &seen.models), false));
            lines.extend(more.into_iter().map(|own| format!("  {own}")));
        }
    }
    more(&mut lines, there.len());
    (lines, problems)
}

/// A line for each; the one that *plays* says *why*.
fn sequences(all: &[Sequence], plays: Option<i64>, why: &str, names: &Names) -> Vec<String> {
    let mark = |own: &Sequence| {
        if plays == Some(own.id) { format!(" <- {why}") } else { String::new() }
    };
    let one = |own: &Sequence| format!("  {}{}", sequence(own, names), mark(own));
    let mut lines: Vec<String> = all.iter().take(LISTED).map(one).collect();
    more(&mut lines, all.len());
    lines
}

fn more(lines: &mut Vec<String>, all: usize) {
    if all > LISTED {
        lines.push(format!("  … {} more", all - LISTED));
    }
}

fn sequence(own: &Sequence, names: &Names) -> String {
    let bits: Vec<String> = own.raised.iter().map(|own| own.bits.to_string()).collect();
    let bits = if bits.is_empty() { "none".into() } else { bits.join(" ") };
    // Its length is that of its own timeline, which runs at its speed.
    let lasts = own.length / own.speed;
    let lasts = if own.speed == 1.0 { String::new() } else { format!(" (takes {lasts:.2} s)") };
    format!(
        "{}: {} x{}, {:.2} s{lasts}, clips {}, effects {}, sounds {}, condition bits {bits}",
        names.of(own.id, ""),
        if own.is_looped { "loop" } else { "once" },
        own.speed,
        own.length,
        own.clips.len(),
        own.effects.len(),
        own.sounds.len(),
    )
}

fn called(own: &Actor) -> String {
    format!("actor {} (config {} #{})", own.guid, own.config, own.index)
}

/// Who it is, and what they play when.
fn person(own: &Actor, names: &Names) -> Vec<String> {
    let file = own.cfg.as_deref().and_then(|own| own.rsplit('/').next()).unwrap_or("(no CFG)");
    let dummy = if own.dummy.is_empty() { "origin" } else { &own.dummy };
    let timeline = &own.timeline;
    let seconds = |own: i64| own as f64 / 1000.0;
    let mut first = format!("  {} {file} at {dummy}", called(own));
    let _ = write!(first, ", repeats after {:.2} s", seconds(timeline.length - timeline.lead));
    if !timeline.is_ever_seen() {
        first += ", never seen";
    }
    let mut lines = vec![first];
    let ends = timeline.clips.iter().skip(1).map(|own| own.at).chain([timeline.length]);
    let plays = timeline.clips.iter().zip(ends).map(|(clip, end)| {
        (clip.at, end, clip.sequence.map_or("nothing".into(), |own| names.of(own, "")))
    });
    let moves = timeline.movements().into_iter();
    let moves = moves.map(|(at, end, walks)| (at, end, if walks { "walks" } else { "turns" }));
    let mut rows: Vec<_> = plays.chain(moves.map(|own| (own.0, own.1, own.2.into()))).collect();
    rows.sort_by_key(|own| own.0);
    lines.extend(rows.into_iter().map(|(at, end, what)| {
        let hidden = if timeline.opacity(seconds(at)) > 0.0 { "" } else { " hidden" };
        format!("    {:7.2} {:6.2}s {what}{hidden}", seconds(at), seconds(end - at))
    }));
    lines
}

/// The sequences that they are to play and that their *cfg* has not.
fn unplayed(own: &Actor, cfg: &str, has: Option<&Sequences>) -> Vec<String> {
    let cfg = cfg.rsplit('/').next().unwrap_or(cfg);
    let Some(has) = has else { return vec![format!("{cfg} cannot be read")] };
    let is_there = |id: &i64| has.all.iter().any(|own| own.id == *id);
    let lost = own.timeline.sequences().into_iter().filter(|own| !is_there(own));
    lost.map(|id| format!("{cfg} has no sequence {id}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sequence_is_one_line() {
        let text = "<Config><Sequences><Config><ConfigType>SEQUENCE</ConfigType>\
            <SequenceID>1000</SequenceID><Looped>1</Looped></Config></Sequences></Config>";
        let own = Sequences::read(&Node::read(text));
        assert_eq!(
            sequence(&own.all[0], &Names::default()),
            "Sequence 1000: loop x1, 0.00 s, clips 0, effects 0, sounds 0, condition bits none"
        );
        let slow = Sequence { length: 7.25, speed: 0.2, ..own.all[0].clone() };
        let told = sequence(&slow, &Names::default());
        assert!(told.contains("loop x0.2, 7.25 s (takes 36.25 s), clips 0"));
        let told = |plays| sequences(&own.all, plays, "played", &Names::default());
        assert!(told(Some(1000))[0].ends_with("none <- played"));
        assert!(told(Some(7))[0].ends_with("none"));
    }

    /// How many files have a sequence whose timeline does not run at the speed of the clock.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn each_sequence_takes_as_long_as_its_speed_says() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let (mut files, mut other, mut choices) = (0, 0, 0);
            for cfg in game.names().filter(|own| own.ends_with(".cfg")) {
                let Ok(bytes) = game.bytes(cfg) else { continue };
                let all = Sequences::read(&Node::read(&String::from_utf8_lossy(&bytes))).all;
                files += usize::from(!all.is_empty());
                let differs = |own: &&Sequence| own.length > 0.0 && own.speed != 1.0;
                let slow: Vec<_> = all.iter().filter(differs).collect();
                other += usize::from(!slow.is_empty());
                choices += usize::from(!slow.is_empty() && all.len() > 1);
                for own in slow {
                    println!("SPEED {cfg}|{}", sequence(own, &Names::default()));
                }
            }
            println!("{:?}: {files} files, {other} at a speed, {choices} to pick", game.which);
            assert!(files > 0);
        }
    }

    #[test]
    fn only_a_model_that_is_drawn_stands_still() {
        let model = |name: &str| {
            format!(
                "<Config><ConfigType>MODEL</ConfigType><FileName>{name}</FileName><Animations>\
                 <Config><ConfigType>ANIMATION</ConfigType><FileName>a.rdm</FileName></Config>\
                 </Animations></Config>"
            )
        };
        let text = format!(
            "<Config><Models>{}{}</Models><Sequences><Config><ConfigType>SEQUENCE</ConfigType>\
             <SequenceID>5</SequenceID></Config></Sequences></Config>",
            model("wheel.rdm"),
            model("spare.rdm")
        );
        let root = Node::read(&text);
        let own = Sequences::read(&root);
        let of = |drawn: &[usize]| still(&root, &own.all[0], &drawn.iter().copied().collect());
        assert!(of(&[]).is_empty());
        assert_eq!(of(&[0]).len(), 1);
        assert!(of(&[0])[0].starts_with("model 0 wheel.rdm: has 1 animation(s) but sequence 5"));
    }
}
