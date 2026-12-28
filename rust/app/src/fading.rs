//! Somebody who comes or goes is half there for a while: their mesh is drawn with holes in a
//! pattern, DitheredClip of each game's own functions.fxh (`dither_pattern` of
//! app/shader_sources.py), and at nightfall they take their time (app/day_fade.py).
//!
//! A part that waits for a state of its object (a sail, a net) comes and goes too. Decals are
//! mixed by it, and meshes have the holes if their effect says so (`fades_by_dither`). In Anno 1800
//! a mesh is mixed too (`mixes`), and only its shadow has holes.
//!
//! In Anno 1800 a COLOR_TRANSFORM also gives a mesh a colour, which its surface is multiplied by.
use std::collections::HashMap;

use anno_files::game::{Game, Which};
use anno_files::material::Material;
use anno_render::looks;

const FUNCTIONS: &str = "data/shaders/include/functions.fxh";
const CUTOUT: &str = "data/shaders/fx/model_cutout.fx";
const SHADOW: &str = "model_footer.fxh";

/// How much of a hole is open while its part is only partly there: `saturate(input.Alpha - 0.5) * 2`, with the numbers of
/// each game's own model_cutout.fx (187 of Anno 1800, 204 of Anno 117).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Closing {
    less: f32,
    times: f32,
}

impl Closing {
    pub fn read(game: &Game) -> Result<Self, String> {
        let text = game.bytes(CUTOUT)?;
        Self::of(&String::from_utf8_lossy(&text))
            .ok_or_else(|| format!("NOT FOUND in {CUTOUT}: how a hole closes with its part"))
    }

    fn of(text: &str) -> Option<Self> {
        let (_, own) = text.split_once("saturate(input.Alpha - ")?;
        let (less, own) = own.split_once(')')?;
        let times = own.trim_start().strip_prefix('*')?.split_once(';')?.0;
        Some(Self { less: less.trim().parse().ok()?, times: times.trim().parse().ok()? })
    }

    /// *there*: how much of the part is there.
    pub fn at(&self, there: f32) -> f32 {
        (there - self.less).clamp(0.0, 1.0) * self.times
    }
}

/// Whether the shadow of what has that *effect* is that of model_footer.fxh: its file includes it.
pub fn has_shadow_of_footer(effect: &str, game: &Game, known: &mut Known) -> bool {
    if let Some(&found) = known.get(effect) {
        return found;
    }
    let text = game.bytes(effect);
    let found = text.is_ok_and(|own| includes(&String::from_utf8_lossy(&own), SHADOW));
    known.insert(effect.to_owned(), found);
    found
}

fn includes(text: &str, name: &str) -> bool {
    text.lines().any(|own| own.trim_start().starts_with("#include") && own.contains(name))
}

/// The weights of x and y on the picture: what is less there than the rest of their sum is a hole.
pub fn pattern(game: &Game) -> Result<[f32; 2], String> {
    let text = game.bytes(FUNCTIONS)?;
    weights(&String::from_utf8_lossy(&text))
        .ok_or_else(|| format!("NOT FOUND in {FUNCTIONS}: the pattern of DitheredClip"))
}

/// `frac(determinant({x, a, y, b}))` is the rest of b x - a y.
fn weights(text: &str) -> Option<[f32; 2]> {
    let own = &text[text.find("void DitheredClip")?..];
    let own = own[own.find('{')? + 1..].split_once('{')?.1.split_once('}')?.0;
    let own: Vec<&str> = own.split(',').map(str::trim).collect();
    let ["screenPos.x", a, "screenPos.y", b] = own[..] else { return None };
    Some([b.parse().ok()?, -a.parse::<f32>().ok()?])
}

/// The effect files that were read, and whether each clips by the alpha of the whole object.
pub type Known = HashMap<String, bool>;

/// Whether what is half there is mixed with what is behind it.
///
/// PROVEN for Anno 1800: 0x141cab7b0 sends a model to the solid passes only while the four bits of its alpha are full
/// (0x141cab849 to 0x141cab857), else to "Transparent Models", where model_common.fxh:634 multiplies by it.
pub fn mixes(game: &Game) -> bool {
    game.which == Which::Anno1800 && !crate::stays("half")
}

/// Whether all these *materials* can be half shown. A few effects stand for thousands of parts: each is read once.
pub fn can(materials: &[Material], game: &Game, known: &mut Known) -> bool {
    if mixes(game) {
        // What a prop does with its alpha was not looked up: it comes and goes at once.
        return !materials.iter().any(|own| own.effect.contains("/prop_"));
    }
    let mut has_holes = |own: &Material| {
        if game.which != Which::Anno117 || own.effect.is_empty() {
            return false;
        }
        if let Some(&found) = known.get(&own.effect) {
            return found;
        }
        let text = game.bytes(&own.effect);
        let found = text.is_ok_and(|own| says(&String::from_utf8_lossy(&own)));
        known.insert(own.effect.clone(), found);
        found
    };
    materials.iter().all(|own| looks::is_decal(own) || has_holes(own))
}

/// Whether the text of an effect clips by the alpha of the whole object.
fn says(text: &str) -> bool {
    text.lines().any(|own| {
        let words = own.trim_start().strip_prefix('#').map(str::split_whitespace);
        words.is_some_and(|own| own.take(2).eq(["define", "ENABLE_USE_ALPHA_DITHERING"]))
    })
}

/// How much of somebody the time of the day lets out, and since when it changes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Coming {
    share: Option<f64>,
    is_out: bool,
    last: f64,
}

impl Coming {
    /// It is the second *now* of the clock; they are out or not, and take so many *seconds*.
    pub fn step(&mut self, now: f64, is_out: bool, seconds: f64) {
        let whole = f64::from(u8::from(is_out));
        self.share = Some(match self.share {
            _ if seconds <= 0.0 => whole,
            None => whole,
            Some(share) if is_out == self.is_out => {
                let way = (now - self.last) / seconds;
                if is_out { (share + way).min(1.0) } else { (share - way).max(0.0) }
            }
            Some(share) => share,
        });
        (self.is_out, self.last) = (is_out, now);
    }

    /// None: it was not asked yet.
    pub fn share(&self) -> Option<f64> {
        self.share
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pattern_is_read_from_the_shader() {
        let text = "void DitheredClip(float2 screenPos, float alpha, bool invert)\n{\n
            float2x2 m = { screenPos.x, 0.5, screenPos.y, 0.25 };";
        assert_eq!(weights(text), Some([0.25, -0.5]));
        assert_eq!(weights("void DitheredClip() { m = { a, 1, b, 2 }; }"), None);
    }

    #[test]
    fn a_hole_closes_as_the_shader_says() {
        let own = Closing::of("\t\tfloat alpha = saturate(input.Alpha - 0.5) * 2;").unwrap();
        assert_eq!([0.0, 0.5, 0.75, 1.0].map(|there| own.at(there)), [0.0, 0.0, 0.5, 1.0]);
        assert_eq!(Closing::of("float alpha = input.Alpha;"), None);
    }

    #[test]
    fn an_effect_has_the_shadow_that_it_includes() {
        assert!(includes("x\n#include \"../include/model_footer.fxh\"", SHADOW));
        assert!(!includes("// model_footer.fxh\n#include \"model_header.fxh\"", SHADOW));
    }

    /// Of both games: the numbers of the holes, and which effects of Anno 1800 have that shadow.
    #[test]
    #[ignore = "needs the games"]
    fn both_games_say_how_a_hole_closes() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            assert_eq!(Closing::read(&game), Ok(Closing { less: 0.5, times: 2.0 }), "{folder}");
            if game.which == Which::Anno1800 {
                let mut known = Known::default();
                let mut has = |own: &str| {
                    has_shadow_of_footer(&format!("data/shaders/fx/{own}.fx"), &game, &mut known)
                };
                let all = ["pbr", "decal", "glass", "icon", "lowpoly", "vertex_anim", "water"];
                assert!(all.iter().all(|own| has(&format!("model_{own}"))));
                assert!(!["cloth", "model_cutout", "prop_plant"].into_iter().any(has));
            }
        }
    }

    #[test]
    fn an_effect_says_that_it_has_holes() {
        assert!(says("x\n # define ENABLE_USE_ALPHA_DITHERING 1\n"));
        assert!(!says("// #define ENABLE_USE_ALPHA_DITHERING\n#define ENABLE_USE_ALPHA 1"));
    }

    #[test]
    fn they_leave_and_turn_back_on_the_way() {
        let mut own = Coming::default();
        let mut at = |now, is_out| {
            own.step(now, is_out, 4.0);
            own.share().unwrap()
        };
        assert_eq!([at(0.0, true), at(1.0, false), at(3.0, false)], [1.0, 1.0, 0.5]);
        assert_eq!([at(3.0, true), at(4.0, true), at(9.0, true)], [0.5, 0.75, 1.0]);
    }
}
