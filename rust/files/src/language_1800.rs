//! In which language Anno 1800 has its texts: the names of its languages, the file of each, and what stands in for a
//! text that is missing. PROVEN; docs/anno1800/engine/data-loading-speed.md, "text language", tells how it was found.
//!
//! What a player picks in the menu of the game is kept in accountdata.a7s, which is not read here: OPEN. So is what a
//! store says (0x1402289f7). Without both the game takes `TextLanguage` of its engine.ini (0x1402288d4).
use crate::game::Game;
use crate::language::{Languages, around, names, target};
use crate::language_117::{asset, down};
use crate::program::Program;

/// `if id > last: that of the object`, twice; `lea r8, [table]`; `mov r8, [r8+rax*8]`
const TABLE: (u64, &str) = (
    0x1_4402_956F,
    "66 41 83 f8 ?? 76 15 44 0f b7 41 20 66 41 83 f8 ?? 76 09 4c 8d 05 ?? ?? ?? ?? eb 0f \
     49 0f bf c0 4c 8d 05 ?? ?? ?? ?? 4d 8b 04 c0",
);
/// `lea rdx, [data/config/gui/texts_%hs.xml]`; `mov rcx, rdi`
const FORM: (u64, &str) = (0x1_4402_959A, "48 8d 15 ?? ?? ?? ?? 48 8b cf");
/// `mov r8d, ebx`; `lea rdx, [TextID %d Added]`
const MISSING: (u64, &str) = (0x1_4402_876B, "44 8b c3 48 8d 15 ?? ?? ?? ??");
/// `lea rdx, [the part of engine.ini]`; `mov rcx, rbx`
const PART: (u64, &str) = (0x1_40A6_FB4E, "48 8d 15 ?? ?? ?? ?? 48 8b cb");
/// `lea r8, [rdi+100h]`; `lea rdx, [TextLanguage]`
const SETTING: (u64, &str) = (0x1_40A6_FB65, "4c 8d 87 00 01 00 00 48 8d 15 ?? ?? ?? ??");
/// `xor edx, edx` before 0x142148b90: a name that is not in the table counts as the first.
const UNKNOWN: (u64, &str) = (0x1_4022_8989, "33 d2 48 8d 4c 24 70 e8");
/// `mov edx, the asset of the languages`; `mov rax, [rcx]`; `call [rax+18h]`; `test rax, rax`; in what asks whether the
/// speech of a language can be had (0x140727d80).
const ASSET: (u64, &str) =
    (0x1_4072_7DAF, "ba ?? ?? ?? ?? 48 8b 01 ff 50 18 48 85 c0 74 22 48 8b c8 e8");

/// The folder of the speech in the language *picked*, by its name, and for a language without a speech of its own that of
/// another: `GlobalConfig/Languages/<name>/AudioLanguage` of the asset of `ASSET` (+0x518 of its values, 40h bytes each).
/// 0x1407281b0 hands that word as it is to the sounds (0x1440213f0, which sets it with 0x144aa00e0), if the archive
/// of that name is there (0x140728380); else the language before stays. Here that is the first one, as at the start.
///
/// The game keeps the language of the speech beside that of the texts (`AudioLanguage` of engine.ini, 0x140a6fb8c). Here the
/// speech goes with the texts.
pub fn speech(
    game: &Game,
    assets: &[u8],
    picked: Option<&str>,
    is_there: impl Fn(&str) -> bool,
) -> Result<String, String> {
    let lost = |what: &str| format!("NOT FOUND: {what}");
    let program = Program::open(&game.exe())?;
    let number = program.located(ASSET.0, ASSET.1).and_then(|own| own.1.get(1..5)?.try_into().ok());
    let number = i32::from_le_bytes(number.ok_or_else(|| lost("the asset of the languages"))?);
    let own = asset(assets, number).ok_or_else(|| lost(&format!("the asset {number}")))?;
    let all = down(&own, &["values", "globalconfig", "languages"]);
    let all = all.ok_or_else(|| lost(&format!("the languages of {number}")))?;
    let names = Languages::read(game)?.names;
    let folder = |name: &str| {
        let own = all.child(&name.to_lowercase())?.value("audiolanguage").to_owned();
        Some(own).filter(|own| !own.is_empty() && is_there(own))
    };
    let found = picked.and_then(folder).or_else(|| folder(names.first()?));
    found.ok_or_else(|| lost("a language with a speech"))
}

pub(crate) fn read(program: &Program) -> Option<Languages> {
    let address = |(at, form): (u64, &str), end| {
        let (at, code) = program.located(at, form)?;
        target(at, &code, end)
    };
    program.located(UNKNOWN.0, UNKNOWN.1)?;
    let (at, code) = program.located(TABLE.0, TABLE.1)?;
    Some(Languages {
        names: names(program, target(at, &code, 39)?, code[4])?,
        file: around(&program.wide_text(address(FORM, 7)?)?, "%hs")?,
        // 0x1440285e0: no English.
        missing: Some(around(&program.wide_text(address(MISSING, 10)?)?, "%d")?),
        setting: Some([program.text(address(PART, 7)?)?, program.text(address(SETTING, 14)?)?]),
        account: None,
        speech: None,
    })
}
