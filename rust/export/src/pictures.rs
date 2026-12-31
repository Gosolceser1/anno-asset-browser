//! The textures of the games as glTF wants them.
//!
//! The games keep the gloss in the alpha of the normal map, the glow in its blue, and the shade in the alpha of the
//! metal map (anno_files::surface). glTF wants: colour; a normal with all three numbers; shade, roughness and metal in
//! one picture; the light that comes out.
use std::collections::HashMap;

use anno_files::game::Game;
use anno_files::png;
use anno_render::dds::Dds;
use anno_render::unpacked::Pixels;

use crate::any;
use crate::glb::Glb;
use crate::owned;

const FUNCTIONS: &str = "data/shaders/include/functions.fxh";
const LIGHTING: &str = "data/shaders/include/functions_pbr_lighting.fxh";
const COMMON: &str = "data/shaders/include/model_common.fxh";
const GLOW_RULE: &str = "FixBC7GlowArtifacts";
const FULL: f64 = 255.0;

/// A logo on a mesh.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Logo {
    pub picture: String,
    pub is_inverted: bool,
    /// Where it lies: a name in `Pictures::places`.
    pub places: String,
}

/// What is made of which textures. Equal ones are written once.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Wanted {
    /// *over*: what of the material's colour is above 1, for which glTF has no room. As bits, to be compared.
    Color {
        diffuse: String,
        has_alpha: bool,
        over: [u64; 3],
    },
    Normal {
        normal: String,
    },
    /// *gloss*: what the gloss is multiplied by, and what it is without a normal map. As bits, to be compared.
    /// *is_red*: in place of a normal map *normal* is `Material::gloss`.
    Rough {
        is_red: bool,
        normal: Option<String>,
        metal: Option<String>,
        gloss: [u64; 2],
    },
    Glow {
        normal: String,
        diffuse: Option<String>,
    },
    /// As the game has it, for a rule of the game that is worked out in Blender.
    Plain {
        file: String,
    },
    /// The colour with that of its owner in it: by the red of the *mask*, and by the *logo* of a cloth.
    /// *dyes*: these instead of the owner's, one for each part of the mask (`dyed`).
    /// *shade*: what the rest is multiplied by. As bits, to be compared.
    Owned {
        diffuse: String,
        has_alpha: bool,
        mask: Option<String>,
        logo: Option<Logo>,
        shade: [u64; 3],
        dyes: Vec<[u64; 3]>,
        over: [u64; 3],
    },
    /// A shade of its own.
    Shade {
        shade: String,
    },
}

pub struct Pictures<'a> {
    game: &'a Game,
    /// No side of a picture is longer.
    side: u32,
    /// Below this a glow is made weaker: it is only what packing left (functions.fxh). None: it was not found.
    faint: Option<f64>,
    /// The game calculates with no surface that is smoother than this (functions_pbr_lighting.fxh).
    least_rough: f64,
    /// The grey that the shaders take where the diffuse texture is turned off (model_common.fxh).
    pub plain: f64,
    /// The triangles of the meshes with a logo (`owned::triangles`).
    pub places: HashMap<String, Vec<[[f64; 4]; 3]>>,
    made: HashMap<Wanted, Option<usize>>,
    /// The last ones, for what the next picture of the same material needs.
    kept: Vec<(String, Option<std::rc::Rc<Pixels>>)>,
    pub problems: Vec<String>,
}

/// So many unpacked textures are kept: those of one material.
const KEPT: usize = 4;

impl<'a> Pictures<'a> {
    pub fn new(game: &'a Game, side: u32) -> Self {
        let text = game.bytes(FUNCTIONS).map(|own| String::from_utf8_lossy(&own).into_owned());
        let faint = text.ok().and_then(|text| faint(&text));
        let light = game.bytes(LIGHTING).map(|own| String::from_utf8_lossy(&own).into_owned());
        let least_rough = light.ok().and_then(|text| least_rough(&text));
        let common = game.bytes(COMMON).map(|own| String::from_utf8_lossy(&own).into_owned());
        let grey = common.ok().and_then(|text| plain(&text));
        let mut own = Self {
            game,
            side,
            faint,
            least_rough: least_rough.unwrap_or(0.0),
            plain: grey.unwrap_or(1.0),
            places: HashMap::new(),
            made: HashMap::new(),
            kept: Vec::new(),
            problems: Vec::new(),
        };
        if least_rough.is_none() {
            own.problems.push(format!("NOT FOUND: the least roughness in {LIGHTING}; none is set"));
        }
        if grey.is_none() {
            own.problems
                .push(format!("NOT FOUND: the grey without a texture in {COMMON}; it is white"));
        }
        if faint.is_none() {
            own.problems.push(format!(
                "NOT FOUND: the limit of {GLOW_RULE} in {FUNCTIONS}; faint glow stays"
            ));
        }
        own
    }

    /// Whether the colour of an owner is known.
    pub fn has_owner(&mut self) -> bool {
        let problem = self
            .game
            .owner_color()
            .err()
            .map(|why| format!("NOT FOUND, no colour of an owner: {why}"));
        if let Some(problem) = problem.as_ref().filter(|&own| !self.problems.contains(own)) {
            self.problems.push(problem.clone());
        }
        problem.is_none()
    }

    pub fn count(&self) -> usize {
        self.made.values().flatten().count()
    }

    fn pixels(&mut self, name: &str) -> Option<std::rc::Rc<Pixels>> {
        if let Some((_, own)) = self.kept.iter().find(|own| own.0 == name) {
            return own.clone();
        }
        let small = |bytes: Vec<u8>| {
            // The maps of heights are grey.
            let other = || Some(any::any(&bytes, self.side as usize)?.1);
            Pixels::read(&bytes, self.side).or_else(other)
        };
        let read = self.game.bytes(name).map(small);
        let own = match read {
            Ok(Some(own)) => Some(std::rc::Rc::new(own)),
            Ok(None) => {
                self.problems.push(format!("{name}: a picture of a kind that is not known here"));
                None
            }
            Err(why) => {
                self.problems.push(format!("{name}: {why}"));
                None
            }
        };
        if self.kept.len() == KEPT {
            self.kept.remove(0);
        }
        self.kept.push((name.to_owned(), own.clone()));
        own
    }

    /// How wide and how high that picture is in the file.
    pub fn size(&mut self, name: &str) -> Option<[f64; 2]> {
        self.pixels(name).map(|own| [own.across as f64, own.down as f64])
    }

    /// How many times that picture is halved in the file, against that of the game.
    pub fn less(&mut self, name: &str) -> u32 {
        let bytes = self.game.bytes(name).ok();
        let first = bytes.and_then(|own| Dds::read(&own)?.levels.first().map(|own| own.0));
        let own = self.pixels(name).map(|own| own.across as u32);
        let halved = |(first, own): (u32, u32)| (first / own.max(1)).max(1).ilog2();
        first.zip(own).map_or(0, halved)
    }

    /// How many variations a *palette* has; None: it cannot be read.
    pub fn variations(&mut self, palette: &str) -> Option<usize> {
        self.pixels(palette).map(|own| own.across.max(1))
    }

    /// The colours of one variation of a *palette*, one for each of the *parts* of its mask: a
    /// column is a variation, a row a part (app/src/dyes.rs). *roll* chooses it.
    pub fn of_palette(&mut self, palette: &str, parts: u8, roll: u32) -> Option<Vec<[f64; 3]>> {
        let own = self.pixels(palette)?;
        let column = roll as usize % own.across.max(1);
        let rows = 0..usize::from(parts).min(own.down).min(2);
        let color = |row: usize| {
            let [red, green, blue, _] = own.own[row * own.across + column];
            [red, green, blue].map(|own| f64::from(own) / FULL)
        };
        Some(rows.map(color).collect())
    }

    /// The number of the texture in the file; None: a texture that it needs cannot be read.
    pub fn of(&mut self, wanted: &Wanted, glb: &mut Glb) -> Option<usize> {
        if let Some(&own) = self.made.get(wanted) {
            return own;
        }
        let own = self.make(wanted).map(|(name, png)| glb.picture(&name, &png));
        self.made.insert(wanted.clone(), own);
        own
    }

    fn make(&mut self, wanted: &Wanted) -> Option<(String, Vec<u8>)> {
        let (name, kind, picture) = match wanted {
            Wanted::Color { diffuse, has_alpha, over } => {
                let own = brighter(self.pixels(diffuse)?, over.map(f64::from_bits));
                let has_alpha = *has_alpha && own.own.iter().any(|pixel| pixel[3] < u8::MAX);
                let png =
                    if has_alpha { written(&own, |pixel| pixel) } else { written(&own, colors) };
                (diffuse, "color", png)
            }
            Wanted::Owned { diffuse, has_alpha, mask, logo, shade, dyes, over } => {
                let own = self.pixels(diffuse)?;
                let mut dyes: Vec<[f64; 3]> =
                    dyes.iter().map(|own| own.map(f64::from_bits)).collect();
                let kind = if dyes.is_empty() { "owned" } else { "dyed" };
                if dyes.is_empty() {
                    dyes.push(self.game.owner_color().ok()?);
                }
                let mask = mask.as_ref().and_then(|name| self.pixels(name));
                let logo = logo.as_ref().and_then(|own_logo| {
                    let picture = self.pixels(&own_logo.picture)?;
                    let all = self.places.get(&own_logo.places)?;
                    let size = [own.across, own.down];
                    let (found, is_clear) =
                        owned::shares(size, all, &picture, own_logo.is_inverted);
                    if !is_clear {
                        let what =
                            "its logo is on a picture that is used twice, and not right there";
                        self.problems.push(format!("{}: {what}", own_logo.places));
                    }
                    Some(found)
                });
                let [shade, over] = [shade, over].map(|own| own.map(f64::from_bits));
                let light: [f64; 256] = std::array::from_fn(|own| seen(own as f64 / FULL));
                let one = |at: usize| {
                    let [red, green, blue, alpha] = own.own[at];
                    let (masked, dye) = mask.as_ref().map_or((0.0, dyes[0]), |mask| {
                        let [u, v] = [at % own.across, at / own.across].map(|own| own as f64 + 0.5);
                        dyed(mask.between(u / own.across as f64, v / own.down as f64), &dyes)
                    });
                    let share =
                        1.0 - (1.0 - masked) * (1.0 - logo.as_ref().map_or(0.0, |own| own[at]));
                    let parts = [red, green, blue];
                    let [red, green, blue] = std::array::from_fn(|part| {
                        let by = shade[part] + (dye[part] - shade[part]) * share;
                        let by = by * over[part];
                        (FULL * stored((light[usize::from(parts[part])] * by).min(1.0))).round()
                            as u8
                    });
                    [red, green, blue, alpha]
                };
                let all: Vec<[u8; 4]> = (0..own.own.len()).map(one).collect();
                let has_alpha = *has_alpha && all.iter().any(|pixel| pixel[3] < u8::MAX);
                let all = Pixels { across: own.across, down: own.down, own: all };
                let png =
                    if has_alpha { written(&all, |pixel| pixel) } else { written(&all, colors) };
                (diffuse, kind, png)
            }
            Wanted::Normal { normal } => {
                let own = self.pixels(normal)?;
                let heights = heights();
                // The green of the games counts down the picture, that of glTF up.
                let whole = |[x, y, ..]: [u8; 4]| {
                    [x, u8::MAX - y, heights[usize::from(x) << 8 | usize::from(y)]]
                };
                (normal, "normal", written(&own, whole))
            }
            Wanted::Rough { normal, metal, gloss, is_red } => {
                let place_of_gloss = if *is_red { 0 } else { 3 };
                let [factor, bare] = gloss.map(f64::from_bits);
                let normals = normal.as_ref().and_then(|name| self.pixels(name));
                let metals = metal.as_ref().and_then(|name| self.pixels(name));
                let rough = |gloss: f64| (FULL * self.rough(gloss * factor)).round() as u8;
                let by_alpha: [u8; 256] = std::array::from_fn(|own| rough(own as f64 / FULL));
                let without = rough(bare);
                // The larger one says how large it is; of the other the pixel at the same place is taken.
                let larger = [&normals, &metals]
                    .into_iter()
                    .flatten()
                    .max_by_key(|own| own.across * own.down)?;
                let (across, down) = (larger.across, larger.down);
                let at = |own: &Pixels, place: usize| {
                    let (x, y) =
                        (place % across * own.across / across, place / across * own.down / down);
                    own.own[y * own.across + x]
                };
                let one = |place: usize| {
                    let rough = normals.as_ref().map_or(without, |own| {
                        by_alpha[usize::from(at(own, place)[place_of_gloss])]
                    });
                    let [metal, _, _, shade] =
                        metals.as_ref().map_or([0, 0, 0, u8::MAX], |own| at(own, place));
                    [shade, rough, metal]
                };
                let found: Vec<[u8; 3]> = (0..across * down).map(one).collect();
                let png = png::packed(found.as_flattened(), across, 3);
                (metal.as_ref().or(normal.as_ref())?, "shade_rough_metal", png)
            }
            Wanted::Glow { normal, diffuse } => {
                let own = self.pixels(normal)?;
                let glow: [f64; 256] = std::array::from_fn(|own| self.glow(own as f64 / FULL));
                if own.own.iter().all(|pixel| glow[usize::from(pixel[2])] <= 0.5 / FULL) {
                    return None;
                }
                let color = diffuse.as_ref().and_then(|name| self.pixels(name));
                let one = |place: usize| {
                    let light = glow[usize::from(own.own[place][2])];
                    let color = color.as_ref().map_or([u8::MAX; 3], |color| {
                        let (x, y) =
                            (place % own.across * color.across, place / own.across * color.down);
                        colors(color.own[y / own.down * color.across + x / own.across])
                    });
                    color.map(|part| {
                        (FULL * stored(seen(f64::from(part) / FULL) * light)).round() as u8
                    })
                };
                let found: Vec<[u8; 3]> = (0..own.own.len()).map(one).collect();
                (normal, "glow", png::packed(found.as_flattened(), own.across, 3))
            }
            Wanted::Plain { file } => (file, "plain", written(&*self.pixels(file)?, |pixel| pixel)),
            Wanted::Shade { shade } => {
                (shade, "shade", written(&*self.pixels(shade)?, |[red, ..]| [red; 3]))
            }
        };
        let name = name.rsplit('/').next().unwrap_or(name);
        let name = name.rsplit_once('.').map_or(name, |own| own.0);
        Some((format!("{name}_{kind}"), picture?))
    }

    /// How rough a surface with that *gloss* is.
    pub fn rough(&self, gloss: f64) -> f64 {
        (1.0 - gloss.clamp(0.0, 1.0)).max(self.least_rough)
    }

    fn glow(&self, own: f64) -> f64 {
        match self.faint {
            Some(faint) if own < faint => (own / faint).powi(2) * faint,
            _ => own,
        }
    }
}

/// The number in `#else //DIFFUSE_ENABLED ... diffuse = float4(0.5, 0.5, 0.5, 1);`.
fn plain(text: &str) -> Option<f64> {
    let (_, rule) = text.split_once("#else //DIFFUSE_ENABLED")?;
    let rule: String = rule.split_once("#endif")?.0.split_whitespace().collect();
    let (_, own) = rule.split_once("iffuse=float4(")?;
    let own: Vec<f64> =
        own.split_once(')')?.0.split(',').filter_map(|own| own.parse().ok()).collect();
    matches!(own[..], [red, green, blue, _] if red == green && red == blue).then(|| own[0])
}

/// The number in `float D_GGX(...) { roughness = max(0.01, roughness);`.
fn least_rough(text: &str) -> Option<f64> {
    let (_, rule) = text.split_once("float D_GGX(")?;
    let rule: String = rule.split_once('}')?.0.split_whitespace().collect();
    let (_, own) = rule.split_once("roughness=max(")?;
    own.split_once(",roughness)")?.0.trim_end_matches('f').parse().ok()
}

/// `const float threshold = ...` of the rule in the shipped shaders.
fn faint(text: &str) -> Option<f64> {
    let (_, rule) = text.split_once(&format!("float {GLOW_RULE}("))?;
    let (rule, _) = rule.split_once('}')?;
    let (_, own) = rule.split_once("threshold")?;
    let own = own.trim_start().strip_prefix('=')?.split(';').next()?.trim();
    own.trim_end_matches('f').parse().ok().filter(|&own: &f64| own > 0.0)
}

/// How much a place is dyed, and with which of the *dyes*: of two parts the larger one counts, as in
/// model_common.fxh of Anno 117 (MULTI_DYE_CHANNEL_COUNT).
fn dyed([red, green, ..]: [f64; 4], dyes: &[[f64; 3]]) -> (f64, [f64; 3]) {
    match dyes {
        [first, _, ..] if red > green => (red, *first),
        [_, second, ..] => (green, *second),
        [only] => (red, *only),
        [] => (0.0, [1.0; 3]),
    }
}

/// The picture with the light *over* 1 in it; what gets brighter than white is white.
fn brighter(own: std::rc::Rc<Pixels>, over: [f64; 3]) -> std::rc::Rc<Pixels> {
    if over == [1.0; 3] {
        return own;
    }
    let by: [[u8; 256]; 3] = over.map(|over| {
        std::array::from_fn(|own| {
            (FULL * stored((seen(own as f64 / FULL) * over).min(1.0))).round() as u8
        })
    });
    let one = |&[red, green, blue, alpha]: &[u8; 4]| {
        [by[0][usize::from(red)], by[1][usize::from(green)], by[2][usize::from(blue)], alpha]
    };
    let all = own.own.iter().map(one).collect();
    std::rc::Rc::new(Pixels { across: own.across, down: own.down, own: all })
}

fn colors([red, green, blue, _]: [u8; 4]) -> [u8; 3] {
    [red, green, blue]
}

fn written<const N: usize>(own: &Pixels, one: impl Fn([u8; 4]) -> [u8; N]) -> Option<Vec<u8>> {
    let found: Vec<[u8; N]> = own.own.iter().map(|&pixel| one(pixel)).collect();
    png::packed(found.as_flattened(), own.across, N)
}

/// The third number of a normal for each pair of the other two.
fn heights() -> Vec<u8> {
    let part = |own: usize| own as f64 * 2.0 / FULL - 1.0;
    let one = |pair: usize| {
        let (x, y) = (part(pair >> 8), part(pair & 255));
        (((1.0 - x * x - y * y).max(0.0).sqrt() + 1.0) * FULL / 2.0).round() as u8
    };
    (0..1 << 16).map(one).collect()
}

/// The light of a stored colour, as the sRGB standard (IEC 61966-2-1) defines it: glTF pictures are stored so.
fn seen(own: f64) -> f64 {
    if own <= 0.04045 { own / 12.92 } else { ((own + 0.055) / 1.055).powf(2.4) }
}

/// The way back.
fn stored(own: f64) -> f64 {
    if own <= 0.003_130_8 { own * 12.92 } else { 1.055 * own.powf(1.0 / 2.4) - 0.055 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normals_stand_up_and_colours_come_back() {
        let own = heights();
        assert_eq!(own[128 << 8 | 128], 255);
        assert_eq!(own[255 << 8 | 128], 128);
        for color in 0..=255 {
            let color = f64::from(color) / FULL;
            assert!((stored(seen(color)) - color).abs() < 1e-6);
        }
    }

    #[test]
    fn a_dye_goes_by_the_larger_part_of_its_mask() {
        let (red, blue) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        assert_eq!(dyed([0.7, 0.2, 0.0, 1.0], &[red, blue]), (0.7, red));
        assert_eq!(dyed([0.2, 0.7, 0.0, 1.0], &[red, blue]), (0.7, blue));
        assert_eq!(dyed([0.2, 0.7, 0.0, 1.0], &[red]), (0.2, red));
    }

    #[test]
    fn a_colour_over_one_is_in_the_picture() {
        let own = std::rc::Rc::new(Pixels { across: 1, down: 1, own: vec![[100, 0, 250, 7]] });
        let found = brighter(own.clone(), [2.0, 2.0, 2.0]);
        let light = seen(f64::from(found.own[0][0]) / FULL) / seen(100.0 / FULL);
        assert!((light - 2.0).abs() < 0.03, "{light}");
        assert_eq!(found.own[0][1..], [0, 255, 7]);
        assert_eq!(brighter(own.clone(), [1.0; 3]).own, own.own);
    }

    #[test]
    fn the_limit_is_read() {
        let text = "float FixBC7GlowArtifacts(float glow)\n{\n\tconst float threshold = 0.25;\n if (glow < threshold) {} }";
        assert_eq!(faint(text), Some(0.25));
        assert_eq!(faint("float Other(float glow) { threshold = 1; }"), None);
        let text = "float D_GGX(float ndh, float roughness)
{
	roughness = max(0.01, roughness);
}";
        assert_eq!(least_rough(text), Some(0.01));
        let text = "#ifdef DIFFUSE_ENABLED\n#else //DIFFUSE_ENABLED\n psBase.Diffuse = float4(0.5, 0.5, 0.5, 1);\n#endif";
        assert_eq!((plain(text), plain("diffuse = float4(0.5, 0.5, 0.5, 1);")), (Some(0.5), None));
        assert_eq!(least_rough("float Other() { roughness = max(0.01, roughness); }"), None);
    }
}
