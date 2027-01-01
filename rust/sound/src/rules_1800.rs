//! The sounds of the objects of Anno 1800.
//!
//! The lists of an asset name sound assets, whose `WwiseID` is an event; soundbanksinfo.json says which bank has it. The
//! engine picks the lists from what the object does, and the same code starts the sequence that it shows:
//!
//! * `ActiveSounds` go on while it is there (0x140db81c0 at every tick, begun by 0x140db9320, ended by 0x140db9560).
//! * What moves (0x140ddde00) shows its `WalkSequence`, and `VehicleSounds` go on until it stands.
//! * What is destroyed (0x140c14650) plays `DestroySounds` once and shows the sequence death01 (0x140c156f0) on something
//!   that has no sounds of its own.
//! * The value "Productivity" is 100 while it shows work01, else 0; "gp_cmd_ship_motion_speed" is its speed.
//!
//! Its true value is the rate of a factory and the speed of the moment; the viewer has neither, so what works does so
//! fully and what walks does so at its full speed.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use anno_files::catalogue::{sequence_ids, sources};
use anno_files::cfg::{Node, resolved};
use anno_files::game::Game;
use anno_files::language_1800::speech;

use crate::around::{Known, META};
use crate::bank::{Bank, Source, Unsaid};
use crate::bank_135;
use crate::bank_list;
use crate::chance::Numbers;
use crate::code::Code;
use crate::cone;
use crate::crowd::{self, Gathers};
use crate::curves::Values;
use crate::ear::{self, Hearing, Rule, SESSION, Session, Told};
use crate::echo;
use crate::filter;
use crate::happens::What;
use crate::index::{Audio, Index, Said, assets, down, gather, template};
use crate::murmur::Murmurs;
use crate::rules::{Picked, Playing, Rules, Shows, StandsIn};
use crate::side;
use crate::surroundings::{self, Surroundings};

const ROOT: &str = "data/sound/generatedsoundbanks/windows/";
/// Measured on 114 objects over 20 seconds: from a usual place, 12 m high and 21 m away, 19 of 20 stay 3 dB below what
/// fits with this; from 5 m high one in ten is cut off in its loudest moments. Without the buses all is 36 dB lower.
const GAIN: f64 = 6.0;
const BUSES_GIVE: f64 = 36.0;
const ACTIVE: &str = "activesounds";
const MOVING: &str = "vehiclesounds/movementstart";
const DESTROYED: &str = "destroysounds";
/// The part of an asset that says `HasRuinState` (0x142069260: +0x50).
const BODY: &str = "attackable";
/// The part of an asset that says what the screen itself plays.
const SCREEN: &str = "uisoundconfig";
/// A number of a sequence in the table of the engine has so many bytes: the *4 with which the table is read.
const ENTRY: i64 = 4;
/// Banks that are kept.
const KEPT: usize = 3;

/// What the exe holds for `playing`; the sequences by their place in the list of the assets.
struct Emitter {
    death: usize,
    work: usize,
    productivity: u32,
    /// How many buildings share the sound (0x140c50d91 to 0x140c50dce).
    cluster: u32,
    /// How many of them work (0x140c3c7c0).
    at_work: u32,
    speed: u32,
    working: f64,
}

impl Emitter {
    fn read(code: &Code) -> Result<Self, String> {
        let table = code.number(0x140DDDE83, "428b9c80????????488b01ba")?;
        let place =
            |own: i64| usize::try_from((own - table) / ENTRY).map_err(|_| "no such sequence");
        let death = "8b90????????488bcbe8????????4c8b05????????418b88????????ffc9be01000000";
        let productivity = "ba????????488bc8e8????????0fb64b28f6c120";
        let cluster = "ba????????488bcfe8????????90488b";
        let at_work = "ba????????488bcfe8????????488b7308";
        let speed = "ba????????488bcfe8????????f30f10432c488b7308";
        let working = "f30f1035????????eb030f57f6e8????????4885c0741b0f2ef7";
        Ok(Self {
            death: place(code.number(0x140C15A81, death)?)?,
            work: place(code.number(0x140DB82FA, "3b81????????7517488b4b08e8")?)?,
            productivity: code.number(0x140DB8334, productivity)? as u32,
            cluster: code.number(0x140C50DCE, cluster)? as u32,
            at_work: code.number(0x140C3C7C0, at_work)? as u32,
            speed: code.number(0x140DB83C7, speed)? as u32,
            working: code.float(0x140DB830F, working)?,
        })
    }
}

/// The generator is at 0x1462b82a0 and starts from the seconds of the clock (0x1597f4fb0). A random pick is 0x144a4cb90,
/// what it avoids 0x144a4da40, the next in order 0x144a4cec0, one at a time 0x144a4c240, all of them 0x144a4c4b0, how
/// often 0x144a4b820, the time between two 0x144a4d820 and 0x144a4db60, a range 0x144a14840, the delay of an action
/// 0x144a5f780 and its chance 0x144a906b0.
fn numbers(code: &Code) -> Result<Numbers, String> {
    // mov rcx, factor; imul rax, rcx; xor edx, edx; inc rax; mov [state], rax; movzx ecx, [rdi+10h]; shr rax, shift
    let draw = "48b9????????????????480fafc133d248ffc0488905????????0fb74f1048c1e8??f7f1";
    let draw = code.piece(0x144A4CCEB, draw)?;
    let percent = "f20f590d????????660f2fc80f86????????b801000000eb";
    Ok(Numbers {
        factor: draw.wide(2),
        step: 1, // that is what inc does
        shift: draw.byte(33).into(),
        scale: code.double(0x144A14883, "f20f590d????????f20f59c8f30f1001660f5ac9f30f58c1c3")?,
        percent_scale: code.double(0x144A908A4, percent)?,
        half: code.double(0x144A4B93E, "f20f580d????????f20f2cc10fb78f1c010000")?,
        plain_weight: code.number(0x144A4D6C7, "81fe????????7407808f2501000008")?,
        least_rate: code.float(0x144A4DEED, "f30f5f35????????4c8965180f28cee8")?,
        // 0x144a4c4b0 gives nothing for one that it cannot find: that is the end. It keeps its place before the next pick
        // (0x144a4c610 to 0x144a4c62f).
        skips_missing: false,
        picks_ahead: true,
    })
}

/// What counts for a property that no bank gives: the table 0x145e5ccd0, four bytes for each number, read at 0x144a01a49.
fn unsaid(code: &Code) -> Result<Unsaid, String> {
    let table = [
        "48895c24084889742418574883ec20488bf94863c2488d0d????????4533db418bd84c8b8fa80000",
        "008b0481",
    ];
    // What 0x1449c5540 gives for a gain of -1 and less, and at 0x1449c5a96 the same upwards for 1 and more.
    let least = "f30f1005????????0f283c244883c428c30f2fdf0f838c000000";
    let most = "f30f5cd90f28c30f283c244883c428c3f30f1005????????0f283c244883c428c3";
    let silent = code.float(0x1449C59F0, least)?;
    if code.float(0x1449C5A86, most)? != -silent {
        return Err("silence and its opposite are not the same number".into());
    }
    Unsaid::read(silent, &bank_135::PROPS, |own| code.entries(0x144A01A20, &table.concat(), own))
}

/// How sounds go through their filters: 0x144a9c8c0 makes the frequency, 0x144a8d700 begins and 0x144a89320 goes on.
fn filters(code: &Code) -> Result<filter::Numbers, String> {
    let frequency = [
        "f30f100d????????0f28d00f2fd17316f30f5ccaf30f590d????????f30f580d????????eb6ff30f",
        "1005????????f30f5cc2f30f5905????????f30f5805????????f3480f2cc88bc181e1ffff7f0025",
        "000080ff81c10000803f89442418894c2408f30f104424080f28c8f30f590d????????f30f580d??",
        "??????f30f59c8f30f580d????????f30f594c2418f30f590d????????8b05????????0f57c0f348",
        "0f2ac0f30f5905????????f30f5dc1",
    ];
    let frequency = code.piece(0x144A9C8C0, &frequency.concat())?;
    let at = [4, 24, 32, 42, 54, 62, 111, 119, 131, 145, 167];
    let [bend, each, at_bend, most, grade, first, square, plain, more, hertz, highest] =
        code.floats(&frequency, at)?;
    filter::Numbers {
        least: code.float(0x144A8D72D, "0f2f05????????c6410c00f30f11010fb705")? as f32,
        most,
        bend,
        even: [at_bend + bend * each, each],
        octaves: [grade, first],
        curve: [square, plain, more],
        hertz,
        highest,
        tangent: None,
        steps: code.short(0x144A8D73C, "0fb705????????668941080f96c084c07503")?,
        step: code.whole(0x144A89408, "443935????????440f4235????????663b05")?,
        ends: filter::Ends::Fades,
    }
    .checked()
}

/// What ear.rs says of the camera of a session, at 0x14026a280 and 0x140269540. *sessions*: what the assets say by their
/// number, *usual*: what counts where they say nothing.
fn ear(code: &Code, sessions: &HashMap<i64, Node>, usual: &[&Node]) -> Result<Rule, String> {
    let number = ear::asset(code, 0x14026A2B8)?;
    let own = sessions.get(&number).ok_or_else(|| format!("the asset {number} is not there"))?;
    // mov edx, number; the value is in xmm2; call 0x144020180.
    let height = "ba????????488b0d????????0f28d6e8????????488b0d????????0f28d6ba????????e8";
    let height = code.piece(0x140269792, height)?;
    let above = "ba????????0f28d6e8????????f30f107c2424ba????????488b0d";
    let above = code.piece(0x1402697D6, above)?;
    let ear_above = code.number(0x14026985E, "ba????????0f28d7e8????????f30f107f2c")?;
    let angle = "ba????????488b0d????????f30f5e05????????0f28d0e8";
    let told = Told {
        height: [height.long(1) as u32, height.long(31) as u32],
        above: above.long(1) as u32,
        ear: above.long(20) as u32,
        ear_above: ear_above as u32,
        angle: code.number(0x1402698D6, angle)? as u32,
    };
    // It is divided by the milliseconds of a glide and multiplied with the samples of a block.
    let bend = code.float(0x144A04E73, "f30f1005????????0fb705????????660f6ecaf7d8")?;
    let session = Session::of(own, usual)?;
    Ok(Rule { session, told, near: None, bend: ear::bend_by_samples(bend) })
}

/// What murmur.rs says. *sessions* and *usual*: as in `ear`.
fn murmurs(code: &Code, sessions: &HashMap<i64, Node>, usual: &[&Node]) -> Result<Murmurs, String> {
    // mov edx, number; call [rax+18h]; xor r14d, r14d; test rax, rax: the picker asks for the asset.
    let number = code.number(0x140C4AE0A, "ba????????ff50184533f64885c0")?;
    let own = sessions.get(&number).ok_or_else(|| format!("the asset {number} is not there"))?;
    // mov [rbx+20h], metres; mov ecx, 32; call: the grid of the murmur is made. That of the moods has another register.
    let cell = code.number(0x140267419, "c74320????????b920000000e8")?;
    // mulss xmm1, xmm0; comiss xmm1, square metres; jbe.
    let large = code.float(0x140230A2A, "0f2f0d????????0f86????????488b4f40")?;
    Murmurs::of(own, usual, cell as f64, large)
}

/// What surroundings.rs says. *metas* and *sessions*: what the assets say by their number.
fn surroundings(
    code: &Code,
    metas: &HashMap<i64, Node>,
    sessions: &HashMap<i64, Node>,
    audio: &HashMap<i64, Audio>,
) -> Result<Surroundings, String> {
    // mov edx, number; call [rax+18h]; test rax, rax; je; mov rcx, rax; call: who tells the values, and who begins the sound.
    let session = code.number(0x140C46DF0, "ba????????ff50184885c00f84????????488bc8e8")?;
    let meta = code.number(0x1415B3BF9, "ba????????ff50184885c074c3488bc8e8")?;
    let lost = |own: i64| format!("the asset {own} is not there");
    let (meta, session) = (
        metas.get(&meta).ok_or_else(|| lost(meta))?,
        sessions.get(&session).ok_or_else(|| lost(session))?,
    );
    // mulss xmm9, cells; mulss xmm9, metres; addss. Then mulss xmm6, cells; addss xmm6, more; cvttss2si eax, xmm6.
    let numbers = surroundings::Numbers {
        cell: code.float(0x140C46AD2, "f3440f590d????????f3450f58cbf3450f5ccb")?,
        most: code.float(0x140C46D0F, "f30f5935????????f30f5835????????f30f2cc6")?,
        more: code.float(0x140C46D17, "f30f5835????????f30f2cc68d4802")?,
    };
    Surroundings::of(session, meta, numbers, |own| audio.get(&own).map(|own| own.event))
}

/// What around.rs says. *metas* and *sessions*: what the assets say by their number.
fn known(
    code: &Code,
    metas: &HashMap<i64, Node>,
    sessions: &HashMap<i64, Node>,
    audio: &HashMap<i64, Audio>,
) -> Result<Known, String> {
    let region = code.number(0x140C4E5F6, "488b01ba????????ff50184885c0747c488bc8e8")?;
    let day = ear::asset(code, 0x1409B1B69)?;
    let lost = |own: i64| format!("the asset {own} is not there");
    let meta = metas.get(&region).ok_or_else(|| lost(region))?;
    let session = sessions.get(&day).ok_or_else(|| lost(day))?;
    Known::of(meta, session, |own| audio.get(&own).map(|own| own.event))
}

type Banks = Vec<(String, Arc<Bank>)>;

pub struct Sounds {
    game: Arc<Game>,
    index: Index,
    /// The sequences in the order of the assets.
    sequences: Vec<(String, i64)>,
    events: HashMap<u32, Vec<String>>,
    /// The folder of the speech; None: no speech is heard.
    language: Option<String>,
    emitter: Option<Emitter>,
    numbers: Option<Numbers>,
    ear: Option<Rule>,
    filters: Option<filter::Numbers>,
    sides: Option<side::Numbers>,
    cones: Option<cone::Numbers>,
    echoes: Option<echo::Numbers>,
    unsaid: Option<Unsaid>,
    highest_rank: Option<f64>,
    known: Option<Known>,
    buses: Option<Arc<Bank>>,
    /// The sounds that belong to no asset that stands somewhere.
    everywhere: Vec<(What, i64)>,
    /// The last ones that were read.
    banks: Mutex<Banks>,
    notes: Vec<String>,
}

/// What one asset says.
struct One {
    audio: Option<Audio>,
    /// What it says of playing with others of its kind.
    gathers: Option<Node>,
    global: Option<Node>,
    said: Said,
    files: Vec<String>,
    session: Option<Node>,
    meta: Option<Node>,
    screen: Option<Node>,
}

fn one(node: &Node) -> One {
    let nothing = Node::default();
    let values = node.find("values").unwrap_or(&nothing);
    let text = |path: &[&str]| down(values, path).map_or("", |own| &own.text[..]);
    let audio = text(&["wwisestandard", "wwiseid"]).parse().ok().map(|event| Audio {
        name: text(&["standard", "name"]).to_owned(),
        event,
        is_looped: text(&["audio", "islooping"]) == "1",
    });
    let mut files = Vec::new();
    values.child("object").into_iter().for_each(|own| gather(own, "filename", &mut files));
    let files = files.iter().map(|own| resolved("", &own.text));
    let files = files.filter(|own| own.ends_with(".cfg")).collect();
    let [session, meta, screen, global] =
        [SESSION, META, SCREEN, crowd::GLOBAL].map(|own| values.child(own).cloned());
    let gathers = values.child(crowd::AUDIO).filter(|own| own.value("cluster") == "1").cloned();
    One { audio, gathers, global, said: Said::of(values, BODY), files, session, meta, screen }
}

/// What the build mode plays whatever is in hand. The program asks two assets for it by their numbers, which stand in
/// it: when something is turned (0x140b42b40), when it is put away and nothing else is taken (0x140b42fd0), and when a
/// building that stands is copied (0x14028269a, which has the asset from 0x14076eb50). Read 2026-12-30.
fn everywhere(
    code: &Code,
    sessions: &HashMap<i64, Node>,
    screens: &HashMap<i64, Node>,
) -> Result<Vec<(What, i64)>, String> {
    let turned = "ba????????488b01ff50184885c0742a488bc8e8????????4885c0741d8b903c030000";
    let left = "ba????????488b01ff50184885c07435488bc8e8????????4885c07428488b0d????????4885c9";
    let copied = "ba????????488b01ff50184885c0740c488bc84883c428e9";
    let of = |at, piece: &str, all: &HashMap<i64, Node>, name: &str| {
        let asset = code.number(at, piece)?;
        let own = all.get(&asset).ok_or_else(|| format!("the asset {asset} is not there"))?;
        own.value(name).parse::<i64>().map_err(|_| format!("{asset} says no {name}"))
    };
    Ok(vec![
        (What::Turned, of(0x140B42B65, turned, screens, "buildmoderotatesound")?),
        (What::Left, of(0x140B42FFB, left, screens, "constructionmodeend")?),
        (What::Copied, of(0x14076EB5B, copied, sessions, "pipettepick")?),
    ])
}

fn hushed(bank: Bank, unsaid: Option<Unsaid>) -> Bank {
    match unsaid {
        Some(own) => bank.with_silence(own.silent),
        None => bank, // nothing plays then
    }
}

impl Sounds {
    pub fn read(game: Arc<Game>) -> Result<Self, String> {
        let from = sources(game.which);
        let text =
            |name: &str| game.bytes(name).map(|own| String::from_utf8_lossy(&own).into_owned());
        let list = format!("{ROOT}soundbanksinfo.json");
        let (raw, events) = std::thread::scope(|scope| {
            let events = scope.spawn(|| bank_list::read(&game.bytes(&list).ok()?));
            (game.bytes(from.assets), events.join().ok().flatten())
        });
        // The init.bnk beside the bank of the buses is of an older build and not in that list.
        let bank_list::Banks { mut events, buses, spoken } =
            events.ok_or_else(|| format!("{list}: not readable"))?;
        let raw = raw?;
        let tags = [
            "<SoundEmitter>",
            "<HasRuinState>",
            "<WwiseStandard>",
            "<Walking>",
            "<Filename>",
            "<SessionSoundConfig>",
            "<MetaSoundConfig>",
            "<UISoundConfig>",
            "<GlobalSoundEventConfig>",
            "<AmbientMoodProvider>",
        ];
        let all =
            assets(&raw, &tags, one).ok_or_else(|| format!("{}: not readable", from.assets))?;
        let mut index = Index { body: BODY, ..Index::default() };
        let (mut sessions, mut metas) = (HashMap::new(), HashMap::new());
        let mut screens = HashMap::new();
        let (mut gathers, mut global) = (Vec::new(), None);
        for (entry, own) in all {
            if entry.base != anno_files::assets::NO_BASE {
                index.base.insert(entry.guid, entry.base);
            }
            let name = template(&raw, &entry);
            if !name.is_empty() {
                index.template_of.insert(entry.guid, name);
            }
            let Some(own) = own else { continue };
            index.audio.extend(own.audio.map(|own| (entry.guid, own)));
            sessions.extend(own.session.map(|own| (entry.guid, own)));
            gathers.extend(own.gathers.map(|own| (entry.guid, own)));
            global = own.global.or(global);
            metas.extend(own.meta.map(|own| (entry.guid, own)));
            screens.extend(own.screen.map(|own| (entry.guid, own)));
            index.said.insert(entry.guid, own.said);
            for file in own.files {
                let known = index.shown.entry(file).or_default();
                if !known.contains(&entry.guid) {
                    known.push(entry.guid);
                }
            }
        }
        let (templates, properties) = (text(from.templates)?, text(from.properties)?);
        index.spells(&templates);
        index.spells(&properties);
        let blocks = ["defaultcontainervalues", "defaultvalues"];
        let (templates, properties) = (Node::read(&templates), Node::read(&properties));
        index.inherits(&templates, &properties, &blocks);
        let code = Code { program: anno_files::program::Program::open(&game.exe())? };
        let mut notes = Vec::new();
        let mut told = |what: &str, why: String| notes.push(format!("NOT FOUND: {what}: {why}"));
        let has = |folder: &str| spoken.iter().any(|own| own.0 == folder);
        let picked = anno_files::language::taken(&game);
        let picked = picked.as_ref().and_then(|own| own.0.of_speech(&own.1));
        let language = speech(&game, &raw, picked, has);
        let language = language.map_err(|why| told("the language of the speech", why)).ok();
        for (_, bank, own) in spoken.iter().filter(|own| Some(&own.0) == language.as_ref()) {
            own.iter().for_each(|id| events.entry(*id).or_default().push(bank.clone()));
        }
        let global = global.unwrap_or_default();
        for (guid, own) in gathers {
            match Gathers::of(&own, &[&properties], &global) {
                Ok(own) => index.gathers.extend(own.map(|own| (guid, own))),
                Err(why) => told(&format!("when several of the sound {guid} are one"), why),
            }
        }
        let murmurs = murmurs(&code, &sessions, &[&properties]);
        let murmurs = murmurs.map_err(|why| told("what people murmur", why)).ok();
        index.murmurs = murmurs.map(Arc::new);
        let places = surroundings(&code, &metas, &sessions, &index.audio);
        let places = places.map_err(|why| told("the noise of a place", why)).ok();
        index.surroundings = places.map(Arc::new);
        let emitter =
            Emitter::read(&code).map_err(|why| told("which sounds go with a sequence", why));
        let numbers = numbers(&code).map_err(|why| told("how sounds are picked", why));
        let ear = ear(&code, &sessions, &[&properties, &templates]);
        let ear = ear.map_err(|why| told("where the camera hears from", why)).ok();
        let filters = filters(&code).map_err(|why| told("how sounds are filtered", why)).ok();
        let sides = side::Numbers::read(&code);
        let sides = sides.map_err(|why| told("from which side sounds come", why)).ok();
        let cones = cone::Numbers::read(&code);
        let cones = cones.map_err(|why| told("where sounds go to", why)).ok();
        let echoes = echo::Numbers::read(&code);
        let echoes = echoes.map_err(|why| told("how echoes are made", why)).ok();
        let unsaid =
            unsaid(&code).map_err(|why| told("what counts where the banks say nothing", why)).ok();
        // movss xmm7, highest; xorps xmm8, xmm8; movss xmm1, [rax]; movss xmm0, [rax+4]: between that and zero every rank is held.
        let highest = "f30f103d????????450f57c0f30f1008f30f104004";
        let highest_rank = code.float(0x1449FA90A, highest);
        let highest_rank =
            highest_rank.map_err(|why| told("which of too many sounds go", why)).ok();
        let known = known(&code, &metas, &sessions, &index.audio);
        let known =
            known.map_err(|why| told("how sounds learn of the place and the time", why)).ok();
        let everywhere = everywhere(&code, &sessions, &screens);
        let everywhere = everywhere.map_err(|why| told("what turning and copying sound like", why));
        let buses = buses
            .ok_or_else(|| format!("{list} has none"))
            .and_then(|name| Bank::read(game.bytes(&format!("{ROOT}{name}"))?, &name));
        let buses =
            buses.map(|own| hushed(own, unsaid)).map_err(|why| told("the mixing buses", why));
        let (emitter, numbers, buses) = (emitter.ok(), numbers.ok(), buses.ok().map(Arc::new));
        let sequences = sequence_ids(&raw);
        let banks = Mutex::default();
        Ok(Self {
            game,
            index,
            sequences,
            events,
            language,
            emitter,
            numbers,
            ear,
            filters,
            sides,
            cones,
            echoes,
            unsaid,
            highest_rank,
            known,
            buses,
            everywhere: everywhere.unwrap_or_default(),
            banks,
            notes,
        })
    }

    fn bank(&self, name: &str) -> Result<Arc<Bank>, String> {
        let mut banks = self.banks.lock().unwrap_or_else(PoisonError::into_inner);
        let known = banks.iter().position(|own| own.0 == name).map(|at| banks.remove(at));
        let own = match known {
            Some(own) => own.1,
            None => {
                let own = Bank::read(self.game.bytes(&format!("{ROOT}{name}"))?, name)?;
                Arc::new(hushed(own, self.unsaid))
            }
        };
        banks.push((name.to_owned(), own.clone()));
        if banks.len() > KEPT {
            banks.remove(0);
        }
        Ok(own)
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
        let own = &self.buses.as_ref()?.settings;
        Some(Hearing::new(self.ear?, own.values.clone(), own.quietest))
    }

    fn unsaid(&self) -> Option<Unsaid> {
        self.unsaid
    }

    fn highest_rank(&self) -> Option<f64> {
        self.highest_rank
    }

    fn filters(&self) -> Option<filter::Numbers> {
        self.filters
    }

    fn sides(&self) -> Option<side::Numbers> {
        self.sides
    }

    fn cones(&self) -> Option<cone::Numbers> {
        self.cones
    }

    fn echoes(&self) -> Option<echo::Numbers> {
        self.echoes
    }

    fn known(&self) -> Option<&Known> {
        self.known.as_ref()
    }

    /// 0x144a6acc8.
    fn falls_back(&self) -> bool {
        true
    }

    /// 0x144a60810 hands the number on, kept from 0 to 1, when the first byte of the record is set (`test byte [+3Ch],1`);
    /// 0x144a54070 makes the sample of it: share * milliseconds * samples in a second * 0.001. The milliseconds are those
    /// of one round when the sound never ends (`w[+2a0]` is 0), else of all its rounds.
    fn jumps(&self) -> bool {
        true
    }

    /// `OnImpact` stops the list of the launch at once (0x140d8e553, 0 ms: 0x14401f7f7), then it plays that of the hit.
    fn hit_ends_launch(&self) -> bool {
        true
    }

    /// The numbers of these events in the table of 0x140db97c0 (0x140dba4cc), read again 2026-12-27: 9, 10 and 11 of a
    /// projectile. `BuildGameObject` tells 3 (0x1408c5323), 0x140c1bac4 tells 4, `DeactivateToRuinState` tells 22
    /// (0x140cf075a), and what has no `HasRuinState` (0x140cf02bc) is destroyed instead, which tells 7 (0x140c14892).
    /// `CIncidentExplosion::OnBuildingAdded` tells 24 (0x140ac3dfb). A fire tells 19 when it takes hold (0x140ac179d,
    /// told at 0x140aba9c6) and stops it when it is out (0x140abb9ed).
    fn happens(&self, guid: i64, what: What) -> &'static [&'static str] {
        match what {
            What::Launch => &["projectilesounds/projectilelaunch"],
            What::Impact => &["projectilesounds/projectileimpact"],
            What::Volley => &["projectilesounds/projectilevolley"],
            What::Built => &["constructionsounds/buildsuccessful"],
            What::Upgraded => &["constructionsounds/buildupgrade"],
            // A ruin without a sound is silent in the game. In a show the whole house falls, so ours is that of one
            // destroyed.
            What::Ruined | What::Shot if self.index.has_ruin(guid) => {
                &["buildingruined", DESTROYED]
            }
            What::Ruined | What::Shot => &[DESTROYED],
            // `ActivateFromRuinState` tells 23 (0x140cf1604), for which the table takes +0x2C8 (0x140dba24f). What
            // has no ruin is never repaired in the game; in a show it stands again, and ours is that of one built.
            What::Repaired if self.index.has_ruin(guid) => {
                &["buildingrepaired", "constructionsounds/buildsuccessful"]
            }
            What::Repaired => &["constructionsounds/buildsuccessful"],
            // One building alone: 0x14027ef72 hands 37FF0h to 0x140c16b80, whose bit 5 lets 0x140c14892 play event 7.
            // With more than one at [r15+0E8h] it is 37FD0h, without that bit: whoever tells this leaves those out.
            What::Removed => &[DESTROYED],
            What::Explodes => &["incidentsounds/explosiononeshots"],
            What::Burns => &["incidentsounds/infectedfire"],
            // The ground of this game never shakes.
            What::Shakes => &[],
            What::Erupts => &[], // it has no volcano
            What::Moves => &[MOVING],
            What::Implodes | What::Plays => &[],
            What::Lands | What::Knocks | What::Blows | What::Pulls => &[],
            // The build mode asks the same table: 1, 2, 17 and 18, and 26 and 25 for a corner of a street and its end
            // (0x140b42c9e: 25, one more unless it is taken back). Confirmed 2026-12-30.
            What::Refused => &["constructionsounds/buildfailed"],
            What::MoveBegun => &["constructionsounds/buildmovestart"],
            What::Moved => &["constructionsounds/buildmovesuccess"],
            What::GivenBack => &["constructionsounds/buildmoveend"],
            What::WayBegun => &["constructionstreetsounds/buildaddwaypoint"],
            What::WayGivenUp => &["constructionstreetsounds/buildcancelwaypoint"],
            What::Selected => &["selectionsounds"],
            What::Turned | What::Copied | What::Left => &[], // no asset's: `everywhere`
        }
    }

    fn everywhere(&self, what: What) -> Option<i64> {
        self.everywhere.iter().find(|own| own.0 == what).map(|own| own.1)
    }

    /// Ours, picked by their length and their tones (sound.md, "The shows that were silent").
    fn stands_in(&self, what: What) -> StandsIn {
        const STORM: i64 = 202355; // exp_storm, of the expeditions
        const RUMBLE: i64 = 276957; // bld_mining_cable_pulley_lp: even, and most of it below 120 hertz
        const DEBRIS: i64 = 279014; // env_spot_storyisl_ruins_DebrisExterior_os: stones that trickle
        // aui_bld_place_public and _ornamental: a house is put down, and something small.
        const LANDS: &[Picked] = &[Picked::new(214786, 3.0)];
        const KNOCKS: &[Picked] = &[Picked::new(214785, 6.0)];
        const BLOWS: &[Picked] = &[Picked::new(STORM, 10.0)];
        const PULLS: &[Picked] = &[Picked::new(STORM, 6.0), Picked::new(RUMBLE, -4.0)];
        const SHAKES: &[Picked] = &[Picked::new(RUMBLE, 0.0), Picked::new(DEBRIS, 8.0)];
        match what {
            What::Lands => StandsIn::These(LANDS, None),
            What::Knocks => StandsIn::These(KNOCKS, None),
            What::Blows => StandsIn::These(BLOWS, None),
            What::Pulls => StandsIn::These(PULLS, None),
            What::Shakes => StandsIn::These(SHAKES, None),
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

    /// The speed of what moves (0x140db83bb, told at 0x140db83cf): here it always goes at its full one.
    fn values(&self, guid: i64, what: What) -> Values {
        let speed = self.index.walking(guid).map(|own| own.1);
        match (&self.emitter, speed, what) {
            (Some(emitter), Some(speed), What::Moves) => [(emitter.speed, speed)].into(),
            _ => Values::default(),
        }
    }

    fn lists(&self) -> &[&'static str] {
        &[ACTIVE, MOVING, DESTROYED]
    }

    fn playing(&self, cfg: &str, own: &Shows) -> Playing {
        let still = Playing { loops: vec![ACTIVE], ..Playing::default() };
        let Some(emitter) = &self.emitter else { return still };
        let is = |place: usize| {
            own.sequence.is_some() && self.sequences.get(place).map(|own| own.1) == own.sequence
        };
        if is(emitter.death) {
            return Playing { once: vec![DESTROYED], ..Playing::default() };
        }
        let working = if is(emitter.work) { emitter.working } else { 0.0 };
        // What is shown here stands alone.
        let values = [(emitter.productivity, working), (emitter.cluster, 1.0)].into();
        let mut playing = Playing { values, ..still };
        let mut all = self.index.assets_of(cfg).iter();
        if let Some((name, speed)) = all.find_map(|&own| self.index.walking(own)) {
            // Of two with one name the last counts.
            let walks = self.sequences.iter().rev().find(|own| own.0 == name).map(|own| own.1);
            let moves = walks.is_some() && walks == own.sequence;
            playing.values.insert(emitter.speed, if moves { speed } else { 0.0 });
            if moves {
                playing.loops.push(MOVING);
            }
        }
        playing
    }

    /// Beside that how many they are and how many of them work (0x140c3c7af, 0x140c3c7c8).
    fn together(&self, all: &[&Values]) -> Values {
        let mut told = crowd::told(all);
        if let Some(emitter) = &self.emitter {
            let works =
                |own: &&&Values| own.get(&emitter.productivity).is_some_and(|own| *own > 0.0);
            let at_work = all.iter().filter(works).count();
            told.extend([(emitter.cluster, all.len() as f64), (emitter.at_work, at_work as f64)]);
        }
        told
    }

    fn banks(&self, event: u32) -> Result<Vec<Arc<Bank>>, String> {
        let name = self.events.get(&event).and_then(|own| own.first());
        let own = self.bank(name.ok_or_else(|| format!("the event {event} is in no bank"))?)?;
        Ok([own].into_iter().chain(self.buses.clone()).collect())
    }

    fn file(&self, own: &Source) -> Option<String> {
        // 0x14401b400 puts the folder of the language before the name.
        let folder = match &self.language {
            Some(language) if own.is_speech => format!("{language}/"),
            None if own.is_speech => return None,
            _ => String::new(),
        };
        (own.stream != 0).then(|| format!("{ROOT}{folder}{}.wem", own.media))
    }

    fn gain(&self) -> f64 {
        if self.buses.is_some() { GAIN } else { GAIN + BUSES_GIVE }
    }

    fn notes(&self) -> Vec<String> {
        self.notes.clone()
    }
}
