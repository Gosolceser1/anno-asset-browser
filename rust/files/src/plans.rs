//! How a game shows a building that is planned, being built or upgraded: which colour its plan has, how long the effects
//! last and which edges of its walls are drawn. The looks themselves are in ghost.fx of each game.
//!
//! Anno 1800: a placed plan gets its colour at 0x141066741, by region, from the ColorConfig of the settings. The lines are
//! made at 0x141e39d00 (corners that are one) and 0x141e39480 (edges). Anno 117: 0x142f53861 writes the colour,
//! 0x142509f10 and 0x142509090 make the lines. How long the effects last is in the Mesh of the asset, or usual.
use std::collections::HashMap;

use crate::game::{Game, Which};
use crate::operands::place;
use crate::program::Program;
use crate::wind_pictures::WindPictures;

/// The tags of the two effects in the Mesh of an asset: it is built, it becomes another.
pub const LASTS: [&str; 2] = ["ConstructionEffectDuration", "ChangeGUIDEffectDuration"];

const COLORS: &str = "BlueprintColorPerRegion";
const COLOR: &str = "BlueprintColor";

/// Which edges of the walls are drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Edges {
    /// Corners are one when the square of the way between them is at most that and the cosine between their normals at
    /// least the other.
    pub near: f32,
    pub alike: f32,
    /// Two triangles have an edge between them when their normals are further apart, in radians.
    pub angle: f32,
    /// The materials with these ShaderIDs have no lines.
    pub without: Vec<u32>,
}

/// What does not differ between the buildings of a game.
#[derive(Clone, Debug)]
pub struct Rules {
    pub edges: Edges,
    /// A shipped .dds: cNoiseTex2.
    pub noise: Vec<u8>,
    /// Anno 117 has one colour, Anno 1800 those of `Said`.
    color: Option<u32>,
    /// Anno 1800: the colour of what one holds over a place where it may not stand. How Anno 117
    /// shows that is UNKNOWN.
    pub held: Option<[f32; 4]>,
}

/// What the settings of the game say.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    /// By the name of the region: 0xAARRGGBB.
    colors: HashMap<String, u32>,
    /// Seconds, as in `LASTS`.
    usual: [Option<f64>; 2],
}

/// How one building is shown.
#[derive(Clone, Debug)]
pub struct Plan {
    /// Red, green, blue and how much covers, 0 to 1, as the shader gets them.
    pub color: [f32; 4],
    /// Seconds: it is built, it becomes another.
    pub lasts: [f64; 2],
}

fn color_of(own: u32) -> [f32; 4] {
    [16, 8, 0, 24].map(|shift| f32::from((own >> shift) as u8) / 255.0)
}

/// What stands between `<tag>` and `</tag>`, the first time.
fn inside<'a>(text: &'a str, tag: &str) -> Option<&'a str> {
    let rest = &text[text.find(&format!("<{tag}>"))? + tag.len() + 2..];
    Some(&rest[..rest.find(&format!("</{tag}>"))?])
}

/// The regions in a list of colours that say one for the plan of a building.
fn colors(text: &str) -> Vec<(String, u32)> {
    let mut found = Vec::new();
    let mut rest = inside(text, COLORS).unwrap_or_default();
    while let Some(at) = rest.find('<') {
        let Some(name) = rest[at + 1..].split('>').next() else { break };
        let own = inside(&rest[at..], name).unwrap_or_default();
        let color = inside(own, COLOR).and_then(|own| own.trim().parse::<i64>().ok());
        found.extend(color.map(|color| (name.to_owned(), color as u32)));
        rest = rest.split_at((at + 2 * name.len() + 5 + own.len()).min(rest.len())).1;
    }
    found
}

impl Said {
    /// From the texts of assets.xml, templates.xml and properties.xml.
    pub fn read(which: Which, assets: &[u8], templates: &str, properties: &str) -> Self {
        let start = format!("<{COLORS}>");
        let end = format!("</{COLORS}>");
        let mut found = HashMap::new();
        if which == Which::Anno1800 {
            // What the asset does not say itself it has from its template.
            found.extend(colors(templates));
            let find = |own: &[u8], what: &str| memmem(own, what.as_bytes());
            let own = find(assets, &start).and_then(|at| {
                let until = find(&assets[at..], &end)? + end.len();
                Some(String::from_utf8_lossy(&assets[at..at + until]).into_owned())
            });
            found.extend(own.iter().flat_map(|own| colors(own)));
        }
        let usual = LASTS.map(|tag| Some(inside(properties, tag)?.trim().parse::<f64>().ok()? / 1000.0));
        Self { colors: found, usual }
    }
}

/// Where *what* is in *text* first.
pub(crate) fn memmem(text: &[u8], what: &[u8]) -> Option<usize> {
    let first = *what.first()?;
    let mut from = 0;
    loop {
        from += text.get(from..)?.iter().position(|&own| own == first)?;
        if text[from..].starts_with(what) {
            return Some(from);
        }
        from += 1;
    }
}

/// Where a number is taken, and how many bytes of that code belong to its instruction.
type Taken = (u64, &'static str, usize);

struct Code {
    near: Taken,
    alike: Taken,
    angle: Taken,
    /// The materials without lines.
    without: (u64, &'static str),
}

const OF_1800: Code = Code {
    near: (0x1_41E3_9F0C, "f3440f1015????????f30f1035????????448b4c2468", 9),
    alike: (0x1_41E3_9F15, "f30f1035????????448b4c2468", 8),
    angle: (0x1_41E3_9655, "f30f1005????????e8????????0f28f04c8b5db0498b1b", 8),
    without: (0x1_41E3_9567, "8d41??83f8??0f86????????83f9??"),
};
const OF_117: Code = Code {
    near: (0x1_4250_A125, "c57a1025????????c57a1005????????8b5c2478", 8),
    alike: (0x1_4250_A12D, "c57a1005????????8b5c2478", 8),
    angle: (0x1_4250_9455, "c5fa1005????????e8????????", 8),
    without: (0x1_4250_9128, "83f904????????????8d41??83f8??0f86????????83f9??"),
};
/// Anno 117: the colour of a placed plan.
const COLOR_117: (u64, &str, usize) = (0x1_42F5_3869, "c745b4????????", 3);
/// Anno 1800: 0x140b33f90 colours what one holds by what may be done with it; this loads the four numbers of its first
/// kind, forbidden: red, green, blue and how much covers.
const HELD_1800: Taken = (0x1_40B3_40E8, "0f2805????????bb02000000eb46f30f1005", 7);

/// Such a colour as the engine keeps it, 0xAARRGGBB: each number times 255, what is behind the point cut off
/// (0x141067530).
fn packed([red, green, blue, covers]: [f32; 4]) -> u32 {
    [covers, red, green, blue].iter().fold(0, |all, own| all << 8 | u32::from((own * 255.0) as u8))
}

fn held(program: &Program) -> Option<[f32; 4]> {
    let (address, code, end) = HELD_1800;
    let (at, code) = program.located(address, code)?;
    let raw: [u8; 16] = program.exactly(place(at, &code, end, end)?)?;
    let own = [0, 4, 8, 12].map(|at| f32::from_le_bytes([raw[at], raw[at + 1], raw[at + 2], raw[at + 3]]));
    own.iter().all(|own| (0.0..=1.0).contains(own)).then(|| color_of(packed(own)))
}

fn edges(program: &Program, which: Which) -> Result<Edges, String> {
    let own = match which {
        Which::Anno1800 => &OF_1800,
        Which::Anno117 => &OF_117,
    };
    let number = |(address, code, end): Taken| {
        let (at, code) = program.located(address, code)?;
        let from = place(at, &code, end, end)?;
        Some(f32::from_le_bytes(program.exactly(from)?)).filter(|own| own.is_finite() && *own > 0.0)
    };
    let told = |own: Taken, what: &str| number(own).ok_or(format!("{what} in the exe"));
    let (address, code) = own.without;
    let (_, code) = program.located(address, code).ok_or("the materials without lines in the exe")?;
    // lea eax,[rcx-first]; cmp eax,more; jbe; cmp ecx,last
    let one = |at: usize| u32::from(code[at]);
    let from = |at: usize| u32::from(code[at].wrapping_neg());
    let mut without = match which {
        Which::Anno1800 => (from(2)..=from(2) + one(5)).chain([one(14)]).collect::<Vec<_>>(),
        Which::Anno117 => [one(2)].into_iter().chain(from(11)..=from(11) + one(14)).chain([one(23)]).collect(),
    };
    without.sort_unstable();
    Ok(Edges {
        near: told(own.near, "how near corners of a plan are one")?,
        alike: told(own.alike, "how alike the normals of such corners are")?,
        angle: told(own.angle, "how sharp an edge of a plan is")?,
        without,
    })
}

impl Rules {
    /// Err: what was NOT FOUND.
    pub fn read(game: &Game) -> Result<Self, String> {
        let program = Program::open(&game.exe())?;
        let edges = edges(&program, game.which)?;
        let color = match game.which {
            Which::Anno1800 => None,
            Which::Anno117 => {
                let (address, code, at) = COLOR_117;
                let found = program.located(address, code).ok_or("the colour of a plan in the exe")?;
                found.1.get(at..at + 4).and_then(|own| Some(u32::from_le_bytes(own.try_into().ok()?)))
            }
        };
        let held = match game.which {
            Which::Anno1800 => Some(held(&program).ok_or("the colour of what may not stand there in the exe")?),
            Which::Anno117 => None,
        };
        Ok(Self { edges, noise: WindPictures::read(game)?.noise, color, held })
    }

    /// The building in that *region*; *own*: what its asset says of `LASTS`, in seconds.
    pub fn plan(&self, said: &Said, region: Option<&str>, own: [Option<f64>; 2]) -> Result<Plan, String> {
        let of_region = || said.colors.get(region?).copied();
        let color = self.color.or_else(of_region);
        let color = color.ok_or_else(|| format!("the colour of a plan in the region {region:?}"))?;
        let lasts = [0, 1].map(|at| own[at].or(said.usual[at]));
        let [Some(built), Some(upgraded)] = lasts else {
            return Err("how long the effects of a building last".into());
        };
        Ok(Plan { color: color_of(color), lasts: [built, upgraded] })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATES: &str = "<A><BlueprintColorPerRegion><Meta><BlueprintColor>1713274088</BlueprintColor>\
        <ConsoleDecalColor>5</ConsoleDecalColor></Meta> <Arctic><BlueprintColor>1713274088</BlueprintColor></Arctic>\
        </BlueprintColorPerRegion></A>";
    const ASSETS: &[u8] = b"<x><BlueprintColorPerRegion> <Meta><ConsoleBlueprintColor>7</ConsoleBlueprintColor></Meta>\
        <Arctic>\n<BlueprintColor>-937526040</BlueprintColor></Arctic></BlueprintColorPerRegion>";

    #[test]
    fn a_region_has_its_own_colour_or_that_of_the_template() {
        let properties = "<ConstructionEffectDuration>600</ConstructionEffectDuration>\
            <ChangeGUIDEffectDuration>850</ChangeGUIDEffectDuration>";
        let said = Said::read(Which::Anno1800, ASSETS, TEMPLATES, properties);
        assert_eq!(said.colors.get("Meta"), Some(&0x661E_7CE8));
        assert_eq!(said.colors.get("Arctic"), Some(&0xC81E_7CE8));
        assert_eq!(said.usual, [Some(0.6), Some(0.85)]);
        assert_eq!(color_of(0x6633_00FF), [0.2, 0.0, 1.0, 0.4]);
        assert!(Said::read(Which::Anno117, ASSETS, TEMPLATES, properties).colors.is_empty());
    }

    #[test]
    fn a_colour_loses_what_is_behind_the_point() {
        assert_eq!(packed([1.0, 0.25, 0.5, 0.999]), 0xFEFF_3F7F);
        assert_eq!(color_of(packed([1.0, 0.0, 0.0, 1.0])), [1.0, 0.0, 0.0, 1.0]);
    }

    /// `ANNO_GAMES`: folders with a game, `;` between them.
    #[test]
    #[ignore = "needs the games"]
    fn the_rules_of_the_games() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(std::path::Path::new(folder)).unwrap();
            let own = Rules::read(&game).unwrap();
            let without = match game.which {
                Which::Anno1800 => vec![4, 5, 6, 7, 17],
                Which::Anno117 => vec![4, 5, 6, 7, 26],
            };
            assert_eq!(own.edges.without, without);
            let near = (own.edges.near - 4e-6).abs() < 1e-9;
            assert!(near && own.edges.alike == 0.95 && (own.edges.angle - 1.047_197_6).abs() < 1e-6);
            assert_eq!(own.color, (game.which == Which::Anno117).then_some(u32::MAX));
            let red = [1.0, 63.0 / 255.0, 63.0 / 255.0, 1.0];
            assert_eq!(own.held, (game.which == Which::Anno1800).then_some(red));
        }
    }
}
