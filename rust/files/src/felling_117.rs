//! How Anno 117 fells the trees of a work area (`work_area`) and lets new ones grow. Read in its exe on 2026-12-29
//! (docs/anno117/engine/runtime/ANNO117-OBJECT-CONDITION-BITS.md, "Job 135"); found again by the bytes below. All
//! times are thousandths of a second of the game's clock. Anno 1800 does it otherwise.
//!
//! With C = `FactoryBase/CycleTime` and R = the whole part of `InfluenceRadius` of the building, D = `Tree/GrowTime` and
//! m = `Tree/StartScale` of the trees of the region:
//! - Whenever a production begins (0x14371fa40, "OnProductionStart": bit 1 of +0x1c of the area at 0x14371fe87), one
//!   more sets off (0x1433c5be6, 0x14372a870), no more than 32 at once. It is a time that runs, nobody has to walk.
//! - They go to any tile that is for a tree and to which no other goes (0x14372aa20). The way takes
//!   whole(R / 0.3 * 1000) + 15000, whichever tile it is (0x14372ae98 to 0x14372aead).
//! - A tree that was felled less than D ago is left alone (0x142ccc8f0). Any other is felled in the moment in which
//!   they come (0x142ccbfc0): it is gone at once, and a stump stands in its place, asset 99373 (0x142ccc2b1).
//! - D / 5 later the stump is taken away and a tree of m of its size put there (0x142d6e050). From D on it can be felled
//!   again. Whether it is seen to grow until then is NOT FOUND: what draws it lies in protected code (0x14a366210).
use crate::game::{Game, Which};
use crate::operands::{loads, written};
use crate::program::Program;

const WAY: (u64, &str) =
    (0x1_4372_AE98, "c5fa5e0d????????c5f25905????????c4e1fa2cc04805????????49894520");
const PART: (u64, &str) =
    (0x1_42D6_E064, "48b8????????????????8b328b6a0449f7e9498b0648d1fa488bca48c1e93f");
const STUMP: (u64, &str) = (0x1_42CC_C2B1, "ba????????4c8b0141ff50184885c0");

/// The numbers of the exe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Felling {
    /// Tiles a second, a second in the clock's own steps, and what every way takes beside.
    way: [f64; 3],
    /// The stump stands for one of so many parts of `GrowTime`.
    parts: f64,
    /// The asset with the looks of a stump.
    pub stump: i64,
}

impl Felling {
    /// None: another game, or not found in the exe.
    pub fn read(game: &Game) -> Option<Self> {
        if game.which != Which::Anno117 {
            return None;
        }
        let program = Program::open(&game.exe()).ok()?;
        let [speed, second] = loads(&program, WAY.0, WAY.1, [8, 16])?;
        let [beside] = written(&program, WAY.0, WAY.1, [23])?;
        let [stump] = written(&program, STUMP.0, STUMP.1, [1])?;
        // The exe divides by a whole number as it multiplies with 2^65 over it and leaves 65 bits away.
        let (_, code) = program.located(PART.0, PART.1)?;
        let over = u64::from_le_bytes(*code.get(2..)?.first_chunk()?);
        let parts = (2_f64.powi(65) / over as f64).round();
        let own = Self {
            way: [speed, second, f64::from(i32::from_le_bytes(beside))],
            parts,
            stump: i32::from_le_bytes(stump).into(),
        };
        (speed > 0.0 && parts > 1.0).then_some(own)
    }

    /// How long they go to a tree, for the radius of the asset, in numbers as short as those of the exe.
    pub fn way(&self, radius: f64) -> f64 {
        let [speed, second, beside] = self.way;
        f64::from((radius.trunc() as f32 / speed as f32 * second as f32).trunc()) + beside
    }

    /// How long a stump stands, for the `GrowTime` of the trees.
    pub fn stump_stands(&self, grows: f64) -> f64 {
        (grows / self.parts).trunc()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs the installed game: ANNO_117"]
    fn the_exe_says_how_a_tree_is_felled() {
        let game = Game::open(std::env::var("ANNO_117").unwrap().as_ref()).unwrap();
        let own = Felling::read(&game).unwrap();
        println!("{own:?}; a way of 8 tiles takes {}", own.way(8.0));
        assert_eq!((own.stump, own.stump_stands(1_800_000.0)), (99_373, 360_000.0));
        assert!(own.way(8.0) > 40_000.0 && own.way(9.0) > own.way(8.0));
    }
}
