//! The pictures that the wind of plants reads: noise (cNoiseTex2) and, in Anno 117, its gusts (cWindTex). Their paths are
//! what each exe hands to its loader of textures: 0x141e66650 in Anno 1800, 0x1425634e0 in Anno 117.
use crate::game::{Game, Which};
use crate::operands::place;
use crate::program::Program;
use crate::shadow::{find, words};
use crate::shadow_parts::{Noise, bytes_of};

#[derive(Clone, Debug)]
pub struct WindPictures {
    /// A shipped .dds file.
    pub noise: Vec<u8>,
    /// Only Anno 117 has it: brightness alone.
    pub gust: Option<Noise>,
}

/// Where a path is taken, and how far into that code its distance ends.
type Taken = (u64, &'static str, usize);

const NOISE_1800: Taken = (0x1_41E6_679A, "488d15????????488d4d00e8????????9048c7459807000000", 7);
const NOISE_117: Taken = (0x1_4256_36FA, "41b82b000000488d15????????488d4d2fe8", 13);
const GUST_117: Taken = (0x1_4256_3BBA, "41b830000000488d15????????488d4d2fe8", 13);

impl WindPictures {
    /// Err: what was NOT FOUND.
    pub fn read(game: &Game) -> Result<Self, String> {
        let program = Program::open(&game.exe())?;
        let picture = |(address, code, end): Taken| {
            let (at, code) =
                program.located(address, code).ok_or("the path of a wind picture in the exe")?;
            let path = place(at, &code, end, end).and_then(|own| program.wide_text(own));
            let path = path.ok_or("the path of a wind picture")?;
            game.bytes(&game.pick(&path).ok_or_else(|| path.clone())?)
        };
        Ok(match game.which {
            Which::Anno1800 => Self { noise: picture(NOISE_1800)?, gust: None },
            Which::Anno117 => {
                let gust =
                    bytes_of(&picture(GUST_117)?).ok_or("the form of the picture of gusts")?;
                Self { noise: picture(NOISE_117)?, gust: Some(gust) }
            }
        })
    }
}

const WIND_117: &str = "data/shaders/include/functions_wind.fxh";

/// From that distance on the plants of Anno 117 have no wind, and up to that all of it (GetWindDistanceFactor).
pub fn fades_between(game: &Game) -> Result<[f64; 2], String> {
    let text = game.bytes(WIND_117)?;
    between(&String::from_utf8_lossy(&text))
        .ok_or_else(|| format!("the wind by distance in {WIND_117}"))
}

fn between(text: &str) -> Option<[f64; 2]> {
    find(&words(text), "return LinearStep ( # , # , distanceToCam )")?.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_distances_come_from_the_line_that_counts() {
        let text =
            "const float easeEndDistance = 120;\n\treturn LinearStep(100, 30, distanceToCam);";
        assert_eq!(between(text), Some([100.0, 30.0]));
        assert_eq!(between("return 1;"), None);
    }
}
