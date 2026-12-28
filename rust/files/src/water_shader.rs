//! The numbers of the water on models, out of the shipped shader of each game (model_water.fx).
use crate::game::{Game, Which};
use crate::shadow::{find, words};

type Wanted = (&'static str, usize, &'static str, usize); // name, shader, words around it, which number of them

const SHADERS: [&str; 2] = ["data/shaders/fx/model_water.fx", "data/shaders/include/functions_water.fxh"];
const NOISE_1800: &str = "cWaterTexScale * # + cTimer . x * # ) . g * # )";
const NOISE_117: &str = "cWaterTexScale ) * # + cTimer . x * # ) . g * # )";
const SHINE: &str = "sunOrMoonColor = float3 ( # , # , # )";
const ROUGH: &str = "minRough = RemapClamp ( viewDist , # , # , # , # )";
const SUM: &str = "incomingLight = # * cLightBuffer [ 0 ] . LgtDiffuse * shadow + # * GetAmbientLightDiffuse";

/// What both have, each in its own words.
const BOTH: [Wanted; 10] = [
    ("SPEED", 0, "BASE_WATER_SPEED #", 0),
    ("NO_FLOW", 0, "flowVectorTS - = ToFloat2 ( # / # )", 0),
    ("NO_FLOW_OF", 0, "flowVectorTS - = ToFloat2 ( # / # )", 1),
    ("DEEPEST", 0, "scenePositionWS . y ) , 0.0 , # )", 0),
    ("BENDS", 0, "refract ( camToVertex , refractNormal , # )", 0),
    ("BENT", 0, "distortionFactor * # * depthFade", 0),
    ("BESIDE", 0, "dist = ToFloat2 ( # ) / depthSize", 0),
    ("BESIDES", 0, "coverage / # )", 0),
    ("FOAM_MANY", 0, "foamIntensity * # )", 0),
    ("GLOSS_MOST", 0, "min ( gloss , # )", 0),
];
const ONLY_1800: [Wanted; 20] = [
    ("FLOW_TIMES", 0, "FRAC_INTERVAL = #", 0),
    ("FLOW_LATER", 0, "FRAC_INTERVAL + # )", 0),
    ("FLOW_SHARE", 0, "FlowAlphaA = 1 - # * abs ( ta - # )", 0),
    ("FOAM_TILES", 0, NOISE_1800, 0),
    ("FOAM_RUNS", 0, NOISE_1800, 1),
    ("FOAM_NOISE", 0, NOISE_1800, 2),
    ("FOAM_WIDE", 0, "input . PositionWS . xz * cWaterTexScale * # * float2", 0),
    ("NIGHT_BODY", 0, "cDiffuseColor . rgb * max ( cDayNight . x , # )", 0),
    ("NIGHT_MIRROR", 0, "reflected * = max ( cDayNight . x , # )", 0),
    ("FLATTER", 0, "specNormalWS0 . y * = #", 0),
    ("SHARP_POWER", 0, "expLerpFactor = pow ( gloss , # )", 0),
    ("SHARP", 0, "specExponent0 = lerp ( 1.0 , # , expLerpFactor )", 0),
    ("WIDE", 0, "specExponent1 = lerp ( 1.0 , # , expLerpFactor )", 0),
    ("STRONG_POWER", 0, "intensLerpFactor = pow ( gloss , # )", 0),
    ("SHARP_STRONG", 0, "specIntensity0 = lerp ( 0.0 , # , intensLerpFactor )", 0),
    ("WIDE_STRONG", 0, "specIntensity1 = lerp ( 0.0 , # , intensLerpFactor )", 0),
    ("SHINE_R", 0, SHINE, 0),
    ("SHINE_G", 0, SHINE, 1),
    ("SHINE_B", 0, SHINE, 2),
    ("FRESNEL_POWER", 0, "fresnelPower = #", 0),
];
const ONLY_117: [Wanted; 20] = [
    ("FLOW_TIMES", 1, "FRAC_INTERVAL = #", 0),
    ("FLOW_LATER", 1, "FRAC_INTERVAL + # )", 0),
    ("FLOW_SHARE", 1, "FlowAlphaA = 1 - # * abs ( ta - # )", 0),
    ("FOAM_TILES", 0, NOISE_117, 0),
    ("FOAM_RUNS", 0, NOISE_117, 1),
    ("FOAM_NOISE", 0, NOISE_117, 2),
    ("FRESNEL_LEAST", 0, "fresnel0 = #", 0),
    ("BODY_POWER", 0, "cDiffuseColor ) . rgb , # / # )", 0),
    ("BODY_POWER_OF", 0, "cDiffuseColor ) . rgb , # / # )", 1),
    ("ABSORBS_LEAST", 0, "absorpCol = max ( absorpCol , # )", 0),
    ("FARTHEST", 0, "scenePositionWS . xyz - positionWS ) , # )", 0),
    ("PHASE", 0, "inscatterPhase = # * INVPI", 0),
    ("INSCATTERS", 0, "inscatter = # * incomingLight", 0),
    ("SUN_IN", 0, SUM, 0),
    ("SKY_IN", 0, SUM, 1),
    ("ROUGH_NEAR", 0, ROUGH, 0),
    ("ROUGH_FAR", 0, ROUGH, 1),
    ("ROUGH_LEAST", 0, ROUGH, 2),
    ("ROUGH_MOST", 0, ROUGH, 3),
    ("THINNEST", 0, "clip ( finalAlpha - # )", 0),
];

#[derive(Clone, Debug, PartialEq)]
pub struct WaterShader {
    /// By the names that the viewer's shader has for them.
    numbers: Vec<(&'static str, f64)>,
}

impl WaterShader {
    /// Err: what was NOT FOUND; no water is drawn then.
    pub fn read(game: &Game) -> Result<Self, String> {
        let own = if game.which == Which::Anno1800 { &ONLY_1800 } else { &ONLY_117 };
        let mut texts: [Vec<String>; 2] = Default::default();
        for (text, name) in texts.iter_mut().zip(SHADERS) {
            if game.has(name) {
                *text = words(&String::from_utf8_lossy(&game.bytes(name)?));
            }
        }
        let one = |&(name, shader, pattern, number): &Wanted| {
            let found = find(&texts[shader], pattern).map(|own| (name, own[number]));
            found.ok_or_else(|| format!("{name} in {}", SHADERS[shader]))
        };
        Ok(Self { numbers: BOTH.iter().chain(own).map(one).collect::<Result<_, _>>()? })
    }

    pub fn number(&self, name: &str) -> Option<f64> {
        self.numbers.iter().find(|own| own.0 == name).map(|own| own.1)
    }

    /// For the viewer's shader, which has the water of both games: *own* gives its numbers, and what only the other game
    /// has is 0 and never asked. None: they were NOT FOUND, and the shader draws no water.
    pub fn text(own: Option<&Self>) -> String {
        let mut names: Vec<&str> = BOTH.iter().chain(&ONLY_1800).chain(&ONLY_117).map(|own| own.0).collect();
        names.sort_unstable();
        names.dedup();
        let one = |name: &str| {
            let own = own.and_then(|own| own.number(name)).unwrap_or(0.0);
            format!("const float WATER_{name} = {own:?};\n")
        };
        let all: String = names.into_iter().map(one).collect();
        format!("const bool WATER_IS_KNOWN = {};\n{all}", own.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_not_found_is_told_to_the_shader() {
        let own = WaterShader { numbers: vec![("SPEED", 0.1)] };
        let text = WaterShader::text(Some(&own));
        assert!(text.contains("WATER_IS_KNOWN = true") && text.contains("WATER_SPEED = 0.1;"));
        assert_eq!(text.matches("float WATER_SPEED ").count(), 1);
        assert_eq!(text.matches("float WATER_FLOW_TIMES ").count(), 1);
        assert!(WaterShader::text(None).contains("WATER_IS_KNOWN = false"));
    }

    /// The numbers that were typed in scene.frag until 2026-12-27.
    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn the_games_say_what_their_water_looks_like() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let own = WaterShader::read(&game).unwrap();
            println!("{:?}: {:?}", game.which, own.numbers);
            let is = |all: &[(&str, f64)]| {
                all.iter().for_each(|&(name, value)| assert_eq!(own.number(name), Some(value), "{name}"));
            };
            is(&[("SPEED", 0.1), ("NO_FLOW_OF", 255.0), ("DEEPEST", 10.0), ("BENDS", 0.9), ("BENT", 0.25)]);
            is(&[("BESIDE", 5.5), ("BESIDES", 8.0), ("FOAM_MANY", 3.0), ("GLOSS_MOST", 0.85)]);
            is(&[("FLOW_TIMES", 10.0), ("FLOW_LATER", 0.5), ("FLOW_SHARE", 2.0), ("FOAM_RUNS", 0.01)]);
            match game.which {
                Which::Anno1800 => is(&[("SHARP", 65536.0), ("WIDE_STRONG", 0.3), ("FRESNEL_POWER", 2.0)]),
                Which::Anno117 => is(&[("ROUGH_FAR", 20.0), ("BODY_POWER_OF", 2.2), ("THINNEST", 0.01)]),
            }
        }
    }
}
