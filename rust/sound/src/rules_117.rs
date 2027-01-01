//! The sounds of the objects of Anno 117.
//!
//! The lists of an asset name sound assets of audio_generated.xml, whose `WwiseID` is an event. All banks are read, those
//! of the language after the others, and tied to each other. Which lists are heard goes with the sequence events
//! (anno_files::people::events), as the same code starts both:
//!
//! * `OBJ_Active` goes on while the object is there (0x14365f390).
//! * A unit that moves shows an event for moving or turning (0x1437f9450), and the same update begins `UNT_MoveStart` and
//!   ends it when the unit stands (0x1437f67a0).
//! * What is destroyed (0x14337e560) plays `OBJ_DestroyOrKill` once and shows GenericDeath or MilitaryDeath (0x14337efd0)
//!   on something else.
//! * The productivity is 100 while it shows a sequence of the event MeshFeedbackWork, else 0 (0x14365ef50); the speed is
//!   that of the unit in percent of its highest.
//!
//! The viewer knows no rate of production, so what works does so fully.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use anno_files::catalogue::sources;
use anno_files::cfg::{Node, resolved};
use anno_files::game::Game;
use anno_files::language_117::speech;
use anno_files::people::{self, Event};
use anno_files::program::Program;

use crate::around::{Known, META, States};
use crate::bank::{Bank, Source, Unsaid};
use crate::bank_172;
use crate::chance::Numbers;
use crate::code::Code;
use crate::ear::{self, Hearing, Rule, SESSION, Session, Told};
use crate::eruption_117;
use crate::filter;
use crate::happens::What;
use crate::index::{Audio, Index, Said, assets, down, gather, template};
use crate::rules::{Picked, Playing, Rules, Shows, StandsIn};

const AUDIO: &str = "data/base/config/export/audio_generated.xml";
const ROOT: &str = "data/sound/generatedsoundbanks/windows/";
/// From a usual place, 12 m high and 21 m away, 19 of 20 objects stay 4 dB below what fits with this; from 5 m high
/// one in ten is cut off in its loudest moments.
const GAIN: f64 = 6.0;
const ACTIVE: &str = "obj_active";
const MOVING: &str = "unitsounds/unt_movestart";
const DESTROYED: &str = "obj_destroyorkill";
/// The part of an asset that says `HasRuinState` (0x14295f310: +0x39).
const BODY: &str = "health";
/// In the asset with the template SoundEmitterConfig: the values that sounds follow.
const PRODUCTIVITY: &str = "bld_productivityrtpc";
const SPEED: &str = "unt_movespeedrtpc";

/// The events behind what an object does.
struct Emitter {
    moving: Vec<Event>,
    dying: Vec<Event>,
    working: Vec<Event>,
    /// Both values are percentages.
    full: f64,
}

impl Emitter {
    fn read(code: &Code, mut events: HashMap<i64, Event>) -> Result<Self, String> {
        // Four times mov ecx, event; mov r8d, event, with a jump behind each pair.
        let pair = "b9????????41b8????????4084ff66440f45c1eb";
        let moving = format!("{pair}56{pair}4184c07415{pair}28{pair}13");
        let moving = code.piece(0x1437FCB44, &moving)?;
        let death = "41bc????????498b0641b001498bceff50104885c07412488bc8e8????????84c0740641bc????????498bb688000000";
        let death = code.piece(0x143380C30, death)?;
        // An event is named by where its entry is in the settings: (entry - first) >> shift.
        let entry = code.number(0x143661D0A, "488bb0????????897c2468483bf3744d")?;
        let first = code.piece(0x14497AB24, "49c1e5??4c03e84d8bbd????????498b85")?;
        let work = (entry - first.long(10)) >> first.byte(3);
        let mut of = |all: &[i64]| all.iter().filter_map(|own| events.remove(own)).collect();
        Ok(Self {
            moving: of(&[1, 7, 22, 28, 47, 53, 68, 74].map(|at| moving.long(at))),
            dying: of(&[2, 37].map(|at| death.long(at))),
            working: of(&[work]),
            full: code.float(0x143661C7B, "c5fa1015????????e9????????c5e857d2e9")?,
        })
    }
}

/// The generator is at 0x1472df1d0 and starts from the seconds of the clock; nothing calls what would set it. Most was
/// traced in an older build, 0x4bf0 lower: a random pick is there 0x145005f70, what it avoids 0x155d1ff90, one at a time
/// 0x145004b70 and 0x145004990, all of them 0x1450046a0, whether it is over 0x1450058e0, how often 0x1450038d0, the time
/// between two 0x14500bcd0 and at least 0x145003f40, a range 0x1450762b0, the delay of an action 0x155efe500 and its
/// chance 0x14509b2b0.
fn numbers(code: &Code) -> Result<Numbers, String> {
    // mov rcx, factor; imul rax, rcx; xor edx, edx; inc rax; mov [state], rax; movzx ecx, [r8]; shr rax, shift
    let draw = "48b9????????????????480fafc133d248ffc0488905????????410fb70848c1e8??f7f1";
    let draw = code.piece(0x14500AD42, draw)?;
    let scale = "f20f590d????????f20f59c8660f5af1f30f58b614010000";
    let percent = "f20f590d????????660f2fc80f86????????b801000000488b5c2450";
    // The least time between two is there in milliseconds, beside what makes seconds of them.
    let least = code.float(0x145008B94, "f30f100d????????8b05????????f30f5fc80f57c0")?;
    let seconds = code.double(0x145008BC2, "f20f5915????????f2480f2cca483bc8")?;
    Ok(Numbers {
        factor: draw.wide(2),
        step: 1, // that is what inc does
        shift: draw.byte(33).into(),
        scale: code.double(0x14500BD36, scale)?,
        percent_scale: code.double(0x14509FFB8, percent)?,
        half: code.double(0x145008684, "f20f580d????????f20f2cf10fb7821c010000")?,
        plain_weight: code.number(0x14500B856, "81fd????????7406800f084c8bf7")?,
        least_rate: least * seconds,
        // 0x1450046a0 of the older build picks again when it cannot find one, and at its end keeps the place of the last.
        skips_missing: true,
        picks_ahead: false,
    })
}

/// What counts for a property that no bank gives: the table 0x146baa4e0, four bytes for each number, read at 0x1450394b9.
fn unsaid(code: &Code) -> Result<Unsaid, String> {
    let table = [
        "48895c24084889742410574883ec30488bf94c63ca488d0d????????4533db418bd84c8b97800000",
        "00428b0489",
    ];
    // A gain of nothing has the exponent 0: 0x144fd2a80 takes 127 from it and multiplies with what doubling is in decibels.
    let nothing = "f30f5c05????????f30f5905????????f30f58d0f30f59d3f3410f1111";
    let [lowest, doubling] = code.floats(&code.piece(0x144FD2F9E, nothing)?, [4, 12])?;
    let silent = -f64::from(lowest * doubling);
    Unsaid::read(silent, &bank_172::PROPS, |own| code.entries(0x145039490, &table.concat(), own))
}

/// How sounds go through their filters, at 0x1450657c0. It works on four steps at once, so that each number is there four
/// times. How many steps there are, and how long one is, protected code writes again at the start; what stands there
/// before that is taken.
fn filters(code: &Code) -> Result<filter::Numbers, String> {
    let head = [
        "660f6f35????????0f29bc2470010000660f6f3d????????440f29842460010000440f298c245001",
        "0000f3440f100d????????440f29942440010000440f299c2430010000440f29a424200100006644",
        "0f6f25????????440f29ac241001000066440f6f2d????????440f29b4240001000066440f6f35??",
        "??????440f29bc24f000000066440f6f3d????????488945b048894db80f1f840000000000440fb7",
        "10f30f1005????????4c8955e0",
    ];
    let head = code.piece(0x145065873, &head.concat())?;
    let steps = [
        "660f6f05????????0f57e48b05????????410f28eb410f59e9f3480f2ae0410f58ea0f5cc50f28dd",
        "0fc21d????????010f592d????????0f5905????????0f582d????????410f58c60f54eb660f5bd0",
        "660f6f05????????660f6fca410f54d7410f54cc66410ffec80f59c10f58c60f28f30f59c10f28cc",
        "f30f590d????????0f58c70fc6c9000f59c2660f6f15????????0f5905????????0f55f00f56f541",
        "0f28e80f5df1f30f100d????????f30f5ecc0fc6c9000f59f10f28c60f59c60f59c60f59d00f28c8",
        "660f6f05????????0f59ce0f58d60f59ce0f59c10f28d90f59de0f58d0660f6f05????????0f59de",
        "0f59c30f59de0f58d0410f28c00f59de660f6f35????????0f591d????????",
    ];
    let steps = code.piece(0x145065AE0, &steps.concat())?;
    let [plain, more, first, least] = code.floats(&head, [4, 20, 119, 165])?;
    let at = [4, 51, 58, 65, 84, 124, 142, 149, 204, 233, 267];
    let [most, each, grade, at_0, square, highest, third, hertz, fifth, seventh, ninth] =
        code.floats(&steps, at)?;
    let count = "0fb735????????48c1e102488978c8897424508d5e0383e3fc";
    filter::Numbers {
        least,
        most,
        bend: code.float_at(&steps, 43..48)?,
        even: [at_0, -each],
        octaves: [grade, first],
        curve: [square, plain, more],
        hertz,
        highest,
        tangent: Some([third, fifth, seventh, ninth]),
        steps: code.short(0x145065808, count)?,
        step: code.whole(0x145068629, "390d????????4c8d8c2488000000c7442428010000004c8d442440")?,
        ends: filter::Ends::GivesWay,
    }
    .checked()
}

/// What ear.rs says of the camera of a session, at 0x142d0efd0 and 0x142d0e130. *sessions*: what the assets say by their
/// number, *usual*: what counts where they say nothing.
fn ear(code: &Code, sessions: &HashMap<i64, Node>, usual: &[&Node]) -> Result<Rule, String> {
    let number = ear::asset(code, 0x142D0F0C4)?;
    let own = sessions.get(&number).ok_or_else(|| format!("the asset {number} is not there"))?;
    // mov edx, number; the value is in xmm2; call 0x1445a5090.
    let height = "ba????????c5f828d6e8????????488b0d????????ba????????c5f828d6e8????????c5fa1007";
    let height = code.piece(0x142D0E44F, height)?;
    let above = "ba????????488b0d????????c5f96ec0c4c1796ecf";
    let told = Told {
        height: [height.long(1) as u32, height.long(22) as u32],
        above: code.number(0x142D0E4A9, above)? as u32,
        ear: code.number(0x142D0E4E6, "ba????????c5f828d6e8????????c5fa1045d7")? as u32,
        ear_above: code.number(0x142D0E529, above)? as u32,
        angle: code.number(0x142D0E5CB, "ba????????e8????????c5fb1045d7")? as u32,
    };
    let near = code.float(0x142D0F352, "c5fa1005????????c5f82fc1c578289c24")?;
    // The part of a glide's time in which it comes near by e.
    let bend = code.float(0x1563FE4E0, "f30f5915????????0f5bc0f3480f2ac8")?;
    let session = Session::of(own, usual)?;
    Ok(Rule { session, told, near: Some(near), bend: ear::bend_by_part(bend) })
}

/// What around.rs says. *metas* and *sessions*: what the assets say by their number, *numbers*: those of the banks.
fn known(
    code: &Code,
    metas: &HashMap<i64, Node>,
    sessions: &HashMap<i64, Node>,
    numbers: &HashMap<i64, u32>,
) -> Result<Known, String> {
    let region = code.number(0x143263101, "488b01ba????????ff50184885c0740d488bc8e8")?;
    let day = code.number(0x1434B8DB1, "ba????????ff50184885c00f84????????488bc8e8")?;
    let lost = |own: i64| format!("the asset {own} is not there");
    let meta = metas.get(&region).ok_or_else(|| lost(region))?;
    let session = sessions.get(&day).ok_or_else(|| lost(day))?;
    Known::of(meta, session, |own| numbers.get(&own).copied())
}

pub struct Sounds {
    index: Index,
    emitter: Option<Emitter>,
    /// The numbers that the banks have for productivity and speed.
    productivity: Option<u32>,
    speed: Option<u32>,
    numbers: Option<Numbers>,
    ear: Option<Rule>,
    /// How sounds go through their filters; None: not found.
    filters: Option<filter::Numbers>,
    unsaid: Option<Unsaid>,
    known: Option<Known>,
    eruption: Option<(i64, States)>,
    banks: Vec<Arc<Bank>>,
    /// The folder of the speech.
    language: String,
    notes: Vec<String>,
}

/// What one asset says.
struct One {
    said: Said,
    files: Vec<String>,
    /// The assets of the values.
    values: [Option<i64>; 2],
    config: Option<Node>,
    session: Option<Node>,
    meta: Option<Node>,
    erupts: Option<eruption_117::Said>,
}

fn one(node: &Node) -> One {
    let nothing = Node::default();
    let values = node.find("values").unwrap_or(&nothing);
    let mut files = Vec::new();
    ["filename", "cfg"].iter().for_each(|name| gather(values, name, &mut files));
    let files = files.iter().map(|own| resolved("", &own.text));
    let config = |name| down(values, &["soundemitterconfig", name])?.text.parse().ok();
    One {
        said: Said { walking: None, ..Said::of(values, BODY) },
        files: files.filter(|own| own.ends_with(".cfg")).collect(),
        values: [config(PRODUCTIVITY), config(SPEED)],
        config: down(values, &["globalconfig", "sequenceevents"]).cloned(),
        session: values.child(SESSION).cloned(),
        meta: values.child(META).cloned(),
        erupts: eruption_117::Said::of(values),
    }
}

/// The assets name the files under data/, the game reads their copies under shared/.
fn both(file: &str) -> Vec<String> {
    let other = |from: &str, to: &str| Some(format!("{to}{}", file.strip_prefix(from)?));
    let other = other("data/", "shared/").or_else(|| other("shared/", "data/"));
    [file.to_owned()].into_iter().chain(other).collect()
}

/// The banks to read: one of the *language* takes the place of one of all languages with its name.
fn bank_names<'a>(names: impl Iterator<Item = &'a str>, language: &str) -> Vec<String> {
    let inside = names.filter_map(|own| own.strip_prefix(ROOT).filter(|own| own.ends_with(".bnk")));
    let mut own: Vec<(bool, String)> = Vec::new();
    for name in inside {
        match name.split_once('/') {
            None => own.push((false, name.to_owned())),
            Some((folder, _)) if folder == language => own.push((true, name.to_owned())),
            Some(_) => {}
        }
    }
    let leaf = |own: &str| own.rsplit('/').next().unwrap_or(own).to_owned();
    let spoken: HashSet<String> = own.iter().filter(|own| own.0).map(|own| leaf(&own.1)).collect();
    own.retain(|own| own.0 || !spoken.contains(&own.1));
    own.sort();
    own.into_iter().map(|own| own.1).collect()
}

/// The sounds, and under which numbers the banks know all else that the game tells them.
type Audios = (HashMap<i64, Audio>, HashMap<i64, u32>);

fn read_audio(game: &Game) -> Result<Audios, String> {
    let raw = game.bytes(AUDIO)?;
    let read = |node: &Node| {
        let text = |path: &[&str]| down(node, path).map_or("", |own| &own.text[..]).to_owned();
        let event = text(&["values", "wwisestandard", "wwiseid"]).parse().ok()?;
        let is_looped = text(&["values", "audio", "islooping"]) == "1";
        Some(Audio { name: text(&["values", "standard", "name"]), event, is_looped })
    };
    let all = assets(&raw, &["<WwiseStandard>"], read);
    let (mut audio, mut numbers) = (HashMap::new(), HashMap::new());
    for (entry, own) in all.ok_or_else(|| format!("{AUDIO}: not readable"))? {
        let Some(own) = own.flatten() else { continue };
        match &template(&raw, &entry)[..] {
            "Audio" => _ = audio.insert(entry.guid, own),
            _ => _ = numbers.insert(entry.guid, own.event),
        }
    }
    Ok((audio, numbers))
}

fn read_banks(game: &Game, language: &str) -> Result<(Vec<Bank>, usize), String> {
    let read = |name: &String| Bank::read(game.bytes(&format!("{ROOT}{name}"))?, name);
    let mut banks =
        bank_names(game.names(), language).iter().map(read).collect::<Result<Vec<_>, _>>()?;
    let lost = bank_172::link(&mut banks).len();
    if banks.is_empty() { Err(format!("no sound banks in {ROOT}")) } else { Ok((banks, lost)) }
}

impl Sounds {
    pub fn read(game: &Game) -> Result<Self, String> {
        let from = sources(game.which);
        let text =
            |name: &str| game.bytes(name).map(|own| String::from_utf8_lossy(&own).into_owned());
        let stopped = || "stopped with an error".to_owned();
        let (raw, audio, banks) = std::thread::scope(|scope| {
            let audio = scope.spawn(|| read_audio(game));
            let has = |folder: &str| {
                let folder = format!("{ROOT}{folder}/");
                game.names().any(|own| own.starts_with(&folder))
            };
            let raw = game.bytes(from.assets);
            // The banks can be read only when their language is known, which assets.xml says.
            let banks = raw.as_ref().map_err(String::clone).and_then(|raw| {
                let picked = anno_files::language::taken(game);
                let picked = picked.as_ref().and_then(|own| own.0.of_speech(&own.1));
                let language = speech(game, raw, picked, has)?;
                read_banks(game, &language).map(|own| (own, language))
            });
            (raw, audio.join().unwrap_or_else(|_| Err(stopped())), banks)
        });
        let (raw, (audio, in_banks), ((banks, lost), language)) = (raw?, audio?, banks?);
        let tags = [
            "<SoundEmitter>",
            "<HasRuinState>",
            "<Cfg>",
            "<CFG>",
            "<Filename>",
            "<FileName>",
            "<SoundEmitterConfig>",
            "<SequenceEvents>",
            "<SessionSoundConfig>",
            "<MetaSoundConfig>",
            "<VolcanoPhase>",
            "<VolcanoEruptionBalancing>",
            "<CameraShakeConfig>",
        ];
        let all =
            assets(&raw, &tags, one).ok_or_else(|| format!("{}: not readable", from.assets))?;
        let mut index = Index { audio, body: BODY, ..Index::default() };
        let (mut config, mut named) = (None, [None; 2]);
        let (mut sessions, mut metas) = (HashMap::new(), HashMap::new());
        let mut erupts = Vec::new();
        for (entry, own) in all {
            if entry.base != anno_files::assets::NO_BASE {
                index.base.insert(entry.guid, entry.base);
            }
            index.template_of.insert(entry.guid, template(&raw, &entry));
            let Some(own) = own else { continue };
            index.said.insert(entry.guid, own.said);
            config = own.config.or(config);
            sessions.extend(own.session.map(|own| (entry.guid, own)));
            metas.extend(own.meta.map(|own| (entry.guid, own)));
            erupts.extend(own.erupts.map(|own| (entry.guid, own)));
            named = [0, 1].map(|at| own.values[at].or(named[at]));
            for file in own.files.iter().flat_map(|own| both(own)) {
                let known = index.shown.entry(file).or_default();
                if !known.contains(&entry.guid) {
                    known.push(entry.guid);
                }
            }
        }
        let (templates, properties) = (text(from.templates)?, text(from.properties)?);
        index.spells(&templates);
        index.spells(&String::from_utf8_lossy(&raw));
        let (templates, usual) = (Node::read(&templates), Node::read(&properties));
        index.inherits(&templates, &usual, &["defaultvalues"]);
        let code = Code { program: Program::open(&game.exe())? };
        let mut notes = Vec::new();
        if lost > 0 {
            notes.push(format!("{lost} containers of the sound banks lead to nothing"));
        }
        let mut told = |what: &str, why: String| notes.push(format!("NOT FOUND: {what}: {why}"));
        let events = config.ok_or("no SequenceEvents".to_owned());
        let events = events.and_then(|own| people::events(game, &own, &usual));
        let emitter = events.and_then(|own| Emitter::read(&code, own));
        let emitter = emitter.map_err(|why| told("which sounds go with a sequence", why)).ok();
        let numbers = numbers(&code).map_err(|why| told("how sounds are picked", why)).ok();
        let ear = ear(&code, &sessions, &[&usual, &templates]);
        let ear = ear.map_err(|why| told("where the camera hears from", why)).ok();
        let filters = filters(&code).map_err(|why| told("how sounds are filtered", why)).ok();
        let unsaid =
            unsaid(&code).map_err(|why| told("what counts where the banks say nothing", why)).ok();
        let known = known(&code, &metas, &sessions, &in_banks);
        let known =
            known.map_err(|why| told("how sounds learn of the place and the time", why)).ok();
        let eruption = eruption_117::of(&erupts, &templates, |own| in_banks.get(&own).copied());
        let eruption = eruption.map_err(|why| told("what a volcano sounds like", why)).ok();
        let hushed = |own: Bank| match unsaid {
            Some(unsaid) => own.with_silence(unsaid.silent),
            None => own, // nothing plays then
        };
        let banks = banks.into_iter().map(|own| Arc::new(hushed(own))).collect();
        let [productivity, speed] = named.map(|own| in_banks.get(&own?).copied());
        Ok(Self {
            index,
            emitter,
            productivity,
            speed,
            numbers,
            ear,
            filters,
            unsaid,
            known,
            eruption,
            banks,
            language,
            notes,
        })
    }
}

impl Rules for Sounds {
    fn index(&self) -> &Index {
        &self.index
    }

    fn numbers(&self) -> Option<Numbers> {
        self.numbers
    }

    fn hearing(&self) -> Option<Hearing> {
        let settings = || self.banks.iter().map(|own| &own.settings);
        let usual = settings().flat_map(|own| &own.values).map(|own| (*own.0, *own.1)).collect();
        Some(Hearing::new(self.ear?, usual, settings().find_map(|own| own.quietest)))
    }

    fn unsaid(&self) -> Option<Unsaid> {
        self.unsaid
    }

    fn filters(&self) -> Option<filter::Numbers> {
        self.filters
    }

    fn known(&self) -> Option<&Known> {
        self.known.as_ref()
    }

    fn eruption(&self) -> Option<&(i64, States)> {
        self.eruption.as_ref()
    }

    /// 0x145086ea0 finds nothing, and nothing plays.
    fn falls_back(&self) -> bool {
        false
    }

    /// NOT PROVEN: its records are those of Anno 1800, but what carries the jump out was not found in the readable part of
    /// this exe. Until then its sounds begin at their start, and the action is noted as not played.
    fn jumps(&self) -> bool {
        false
    }

    /// UNKNOWN there: its launch is played to its end.
    fn hit_ends_launch(&self) -> bool {
        false
    }

    /// The numbers of these events in the table of 0x143662160 (0x14366375c), read again 2026-12-27. `BuildGameObject`
    /// tells 3 (0x143151c62), 0x143606df6 tells 4, `EnterRuinState` tells 51 when weapons did it, else 19 for one's own
    /// (0x1437b0de7). What has no `HasRuinState` (0x14372eee9) is destroyed instead. INFERRED: which list that tells,
    /// by its name; it stands in protected code. An incident that takes hold of a building tells what its
    /// `IncidentSoundEmitter` says (+0x4a, 0x143738206; called at 0x143734b82, and at its end at 0x14373521e):
    /// `BLDIncidentFire` is 16, `BLDIncidentTremor` 64 (0x1439fba7b).
    fn happens(&self, guid: i64, what: What) -> &'static [&'static str] {
        match what {
            What::Launch => &["projectilesounds/obj_projectilelaunch"],
            What::Impact => &["projectilesounds/obj_projectileimpact"],
            // No asset of this game has such a list.
            What::Volley => &[],
            What::Built => &["constructionsounds/bld_build"],
            What::Upgraded => &["constructionsounds/bld_upgrade"],
            // A ruin without a sound is silent in the game. In a show the whole house falls, so ours is that of one
            // destroyed.
            What::Ruined if self.index.has_ruin(guid) => &["obj_ruinedowned", DESTROYED],
            What::Shot if self.index.has_ruin(guid) => &["obj_ruinedbycombat", DESTROYED],
            What::Ruined | What::Shot => &[DESTROYED],
            // `OnRuinStateEnded` tells 20 (0x1437b17c0), for which the table takes +0x5A8 (0x1436625d5). What has no
            // ruin is never repaired in the game; in a show it stands again, and ours is that of one built.
            What::Repaired if self.index.has_ruin(guid) => {
                &["obj_repaired", "constructionsounds/bld_build"]
            }
            What::Repaired => &["constructionsounds/bld_build"],
            // 0x14337ff3d tells 50 then (bit 5 of 37FB0h, which one building alone has: 0x142fe0508), and for 50
            // 0x14366258e takes the list at +0x40, into which the reader puts `OBJ_SelfDestroy` (0x142844d83; job 217,
            // confirmed 2026-12-30). INFERRED: that the protected code between them hands on the building itself.
            // Whoever tells this leaves out more than one, as in Anno 1800.
            What::Removed => &["obj_selfdestroy"],
            // The table has this list (21), but no asset fills it.
            What::Explodes => &["incidentsounds/bld_explosiononeshot"],
            What::Burns => &["incidentsounds/bld_incidentfire"],
            What::Shakes => &["incidentsounds/bld_incidenttremor"],
            What::Erupts => &[], // no asset's: `eruption`
            What::Moves => &[MOVING],
            What::Implodes | What::Plays => &[],
            What::Lands | What::Knocks | What::Blows | What::Pulls => &[],
            // The build mode asks the same table: 1, 2, 30 and 15 (0x143509a41), and 23 for a corner of a street
            // (0x14354500f). What tells 14, 31 and 22 is NOT FOUND: it stands in protected code; the lists are named so.
            What::Refused => &["constructionsounds/bld_buildfail"],
            What::MoveBegun => &["constructionsounds/bld_movestart"],
            What::Moved => &["constructionsounds/bld_movesuccess"],
            What::GivenBack => &[], // there is no such list
            What::Turned => &["constructionsounds/bld_rotate"],
            What::Copied => &["constructionsounds/bld_copy"],
            What::Left => &["constructionsounds/bld_cancel"],
            What::WayBegun => &["constructionstreetsounds/bld_streetwaypointadd"],
            What::WayGivenUp => &["constructionstreetsounds/bld_streetwaypointcancel"],
            What::Selected => &["obj_select"],
        }
    }

    /// Ours, picked by their length and their tones (sound.md, "The shows that were silent").
    fn stands_in(&self, what: What) -> StandsIn {
        // No sound of this game is a storm. evt_env_loc_sea_start: the open sea roars most like one; and of evt_ux_2d_
        // notification_banner_volcano_phase_p3_winter_start the gust that howls (WINDGust_GustHowl_007), without its gong.
        const SEA: i64 = 36677;
        const GUST: Picked = Picked::new(151885, 7.0).only(436686908);
        const BLOWS: &[Picked] = &[Picked::new(SEA, 3.0), GUST];
        const LANDS: &[Picked] = &[Picked::new(149828, -3.0)]; // evt_env_spot_rockfall_impact
        const KNOCKS: &[Picked] = &[Picked::new(50105, 0.0)]; // evt_ux_3d_construction_farm_module_self_destroy_tp_start
        // evt_ee_pro_portal_lp over the sea.
        const PULLS: &[Picked] = &[Picked::new(185343, 8.0), Picked::new(SEA, 2.0)];
        // Of evt_env_spt_volcano_explosion the bang with which it begins (NATDVolc_VolcanoEruptionDirectStereo_v2): the rest
        // are its echo and a second bang after five and eight seconds, when the show is over.
        const BANG: &[Picked] = &[Picked::new(147816, 8.0).only(987780395)];
        match what {
            What::Lands => StandsIn::These(LANDS, None),
            What::Knocks => StandsIn::These(KNOCKS, None),
            What::Blows => StandsIn::These(BLOWS, None),
            What::Pulls => StandsIn::These(PULLS, None),
            // The bang, and the walls that fall.
            What::Explodes => StandsIn::These(BANG, Some(What::Shot)),
            What::Implodes => StandsIn::These(&[], Some(What::Explodes)),
            What::Launch
            | What::Impact
            | What::Volley
            | What::Erupts
            | What::Moves
            | What::Plays
            | What::Refused
            | What::MoveBegun
            | What::Moved
            | What::GivenBack
            | What::Turned
            | What::Copied
            | What::Left
            | What::WayBegun
            | What::WayGivenUp
            | What::Selected => StandsIn::Silence,
            _ => StandsIn::Usual,
        }
    }

    fn lists(&self) -> &[&'static str] {
        &[ACTIVE, MOVING, DESTROYED]
    }

    fn playing(&self, _cfg: &str, own: &Shows) -> Playing {
        let still = Playing { loops: vec![ACTIVE], ..Playing::default() };
        let Some(emitter) = &self.emitter else { return still };
        let shows = |event: &Event| {
            own.sequence.is_some_and(|sequence| event.shown_by(&own.owned).contains(&sequence))
        };
        let has = |event: &Event| event.choices.iter().any(|one| Some(one.0) == own.sequence);
        if emitter.dying.iter().any(has) {
            return Playing { once: vec![DESTROYED], ..Playing::default() };
        }
        let moves = emitter.moving.iter().any(shows);
        let amount = |is_on: bool| if is_on { emitter.full } else { 0.0 };
        let working = amount(emitter.working.iter().any(shows));
        let values = [(self.productivity, working), (self.speed, amount(moves))];
        let values = values.into_iter().filter_map(|(id, own)| Some((id?, own))).collect();
        Playing { loops: if moves { vec![ACTIVE, MOVING] } else { vec![ACTIVE] }, values, ..still }
    }

    fn banks(&self, _event: u32) -> Result<Vec<Arc<Bank>>, String> {
        Ok(self.banks.clone())
    }

    fn file(&self, own: &Source) -> Option<String> {
        let folder = if own.is_speech { format!("{}/", self.language) } else { String::new() };
        Some(format!("{ROOT}media/{folder}{}.wem", own.media))
    }

    fn gain(&self) -> f64 {
        GAIN
    }

    fn notes(&self) -> Vec<String> {
        self.notes.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_banks_of_the_language_come_last() {
        let names = ["b.bnk", "de_de/c.bnk", "en_us/a.bnk", "a.bnk", "media/x.wem", "c.bnk"];
        let names: Vec<String> = names.iter().map(|own| format!("{ROOT}{own}")).collect();
        let own = bank_names(names.iter().map(String::as_str), "en_us");
        assert_eq!(own, ["b.bnk", "c.bnk", "en_us/a.bnk"]);
    }

    #[test]
    fn a_file_has_two_names() {
        assert_eq!(both("data/a.cfg"), ["data/a.cfg", "shared/a.cfg"]);
        assert_eq!(both("shared/a.cfg"), ["shared/a.cfg", "data/a.cfg"]);
        assert_eq!(both("x.cfg"), ["x.cfg"]);
    }
}
