//! The dust that both games start at the foot of an object as it is planned and as it is built:
//! once, with the effect of building it, for the object and not for its parts (Anno 1800
//! 0x141cc4080, Anno 117 0x1424d2030: what starts an effect of an object; here the kind 2, being
//! built). Which file, how large and how it is turned, the game says; `planned` says when.
use anno_effects::shape::Way;
use anno_files::cfg::Node;
use anno_files::daylight::Hour;
use anno_files::game::{Game, Which};
use anno_files::program::Program;
use anno_render::gl::Gl;
use anno_render::matrix::Matrix;
use anno_render::particles::{Particles, Stands};
use anno_sound::happens::What;

use crate::explosions::{Blows, Kind};
use crate::flung::Flights;
use crate::model::is_mirrored;
use crate::noises::Moment;
use crate::shipped::placed;

/// Where an instruction is, its bytes, and where its distance to what it reads ends.
type Taken = (u64, &'static str, usize);

struct Code {
    /// So many times as long as wide a building has the dust of a long one.
    long: Taken,
    /// Half of the angle by which that is turned (the engine makes a quaternion of it).
    half_turn: Taken,
    /// The names of the two files: for a long building, and for all others.
    files: [Taken; 2],
}

/// The comparison (1.3), the turn (-0.785398) and the two paths in 0x141cc4080.
const OF_1800: Code = Code {
    long: (0x1_41CC_43CF, "0f28c2f30f101d????????f30f59c30f2fc87310", 11),
    half_turn: (0x1_41CC_444B, "f30f1005????????e8????????440f28e8", 8),
    files: [
        (0x1_41CC_454A, "488d15????????488d4da0e8????????9048895c243033db", 7),
        (0x1_41CC_458D, "488d15????????488d4da0e8????????9048895c2430", 7),
    ],
};
/// The same in 0x1424d2030.
const OF_117: Code = Code {
    long: (0x1_424D_23BC, "c5fa101d????????c5ea59c3c5fb114c2460", 8),
    half_turn: (0x1_424D_2581, "c5fa1005????????e8????????c57828c0", 8),
    files: [
        (0x1_424D_26A5, "41b83a000000488d15????????488d4c2440", 13),
        (0x1_424D_2411, "41b835000000488d15????????488d4c2440c5f877", 13),
    ],
};

/// What the exe of a game says of it.
#[derive(Debug, PartialEq)]
struct Rules {
    long: f64,
    turn: f64,
    files: [String; 2],
}

impl Rules {
    fn read(game: &Game) -> Result<Self, String> {
        let program = Program::open(&game.exe())?;
        let own = match game.which {
            Which::Anno1800 => &OF_1800,
            Which::Anno117 => &OF_117,
        };
        let place = |(address, code, end): Taken| {
            let (at, found) = program.located(address, code)?;
            let away = i32::from_le_bytes(found.get(end - 4..end)?.try_into().ok()?);
            (at + end as u64).checked_add_signed(away.into())
        };
        let number = |own: Taken, what: &str| {
            let found = place(own).and_then(|at| program.exactly(at)).map(f32::from_le_bytes);
            let found = found.filter(|own| own.is_finite()).map(f64::from);
            found.ok_or_else(|| format!("NOT FOUND in the exe: {what}"))
        };
        let file = |own: Taken| {
            let found = place(own).and_then(|at| program.wide_text(at));
            found.ok_or("NOT FOUND in the exe: the file of the dust of building")
        };
        Ok(Self {
            long: number(own.long, "how long a building has the dust of a long one")?,
            turn: 2.0 * number(own.half_turn, "how the dust of a long building is turned")?,
            files: [file(own.files[0])?, file(own.files[1])?],
        })
    }

    /// The file for a building of that size, and by how much it is turned about the upright.
    fn of(&self, [x, _, z]: Way) -> (&str, f64) {
        if x < self.long * z && z < self.long * x {
            return (&self.files[1], 0.0);
        }
        (&self.files[0], if x > z { self.turn } else { 0.0 })
    }
}

/// The size of the solid part of an object and its radius, as both readers of the first part of
/// a .cfg take them (1800 0x141cc5e30, 117 0x1424d4c90): MeshExtent, or Extent when one of its
/// three is missing; MeshRadius, or the length of that size when it is missing.
pub fn measures(root: &Node) -> (Way, f64) {
    // Its own, not those of what it is made of.
    let main = root.find("config").unwrap_or(root);
    let number = |name: &str| main.child(name)?.text.trim().parse::<f64>().ok();
    let all = |name: &str| {
        let [x, y, z] = ["x", "y", "z"].map(|axis| number(&format!("{name}.{axis}")));
        Some([x?, y?, z?])
    };
    let size = all("meshextent").or_else(|| all("extent")).unwrap_or_default();
    let long = size.iter().map(|own| own * own).sum::<f64>().sqrt();
    (size, number("meshradius").unwrap_or(long))
}

/// By how much the engine makes what it starts at an object larger: its radius, when that is
/// over 0 (building: 1800 0x141cc43a2, 117 0x1424d2385; falling: 0x141cc45f5, 0x1424d2815).
pub fn larger(radius: f64) -> f64 {
    if radius > 0.0 { radius } else { 1.0 }
}

/// That of one object, and when it has begun.
pub struct SiteDust {
    kind: Kind,
    /// How many times as large as its file, and how it is turned beside the object.
    large: f64,
    turn: f64,
    /// Since when, and where.
    began: Vec<(f64, Matrix)>,
    /// When the show began that plans or builds it.
    show: f64,
}

impl SiteDust {
    /// That of the object with the file *cfg*. Err: what is missing.
    pub fn read(game: &Game, cfg: &str) -> Result<Self, String> {
        let text = String::from_utf8_lossy(&game.bytes(&game.loaded_cfg(cfg))?).into_owned();
        let (size, radius) = measures(&Node::read(&text));
        let rules = Rules::read(game)?;
        let (file, turn) = rules.of(size);
        let [x, _, z] = size;
        let large = larger(radius);
        crate::journal::tells(&format!(
            "the dust of building, for {x:.2} by {z:.2}: {file}, {large:.2} times as large, \
             turned by {:.0} degrees",
            turn.to_degrees()
        ));
        // Where the viewer has x the other way round, a turn goes the other way too.
        let turn = if is_mirrored(game.which) { -turn } else { turn };
        Ok(Self { kind: Kind::read(file, game)?, large, turn, began: Vec::new(), show: 0.0 })
    }

    /// The smoke in the *file* that rises where the object *cfg* goes (1800 0x141cc45f5, 117
    /// 0x1424d2815: as large as its radius, turned as it is). `anno_files::collapse`.
    pub fn of_going(game: &Game, cfg: &str, file: &str) -> Result<Self, String> {
        let text = String::from_utf8_lossy(&game.bytes(&game.loaded_cfg(cfg))?).into_owned();
        let large = larger(measures(&Node::read(&text)).1);
        let kind = Kind::read(file, game)?;
        Ok(Self { kind, large, turn: 0.0, began: Vec::new(), show: 0.0 })
    }

    /// The object is set down at the second *now* where that says (x, y, z and its turn).
    pub fn falls(&mut self, [x, y, z, turn]: [f64; 4], now: f64) {
        self.began.push((now, placed([x, y, z], self.large, turn + self.turn, 1.0)));
    }

    /// It goes on in a scene whose clock is so many seconds ahead of the one before.
    pub fn goes_on(&mut self, shift: f64) {
        self.began.iter_mut().for_each(|own| own.0 += shift);
    }

    /// Bring it to the card.
    pub fn add(&mut self, gl: &Gl, to: (&mut Particles, &mut Flights)) {
        self.kind.add(gl, to);
    }

    /// A show of it begins, or ends before its time: what was in the air is gone.
    pub fn begins(&mut self, now: f64) {
        self.began.clear();
        self.show = now;
    }

    /// The engine starts it in the same step as the sound of being built, for a plan too: what
    /// is heard of the show says when.
    pub fn comes_with(&mut self, heard: &[(Moment, f64)]) {
        // OURS: so too when a show ends with what it wrecked whole again.
        let is_it = |what| matches!(what, What::Built | What::Repaired);
        let built = heard.iter().filter(|own| is_it(own.0.what));
        let matrix = placed([0.0; 3], self.large, self.turn, 1.0);
        self.began.extend(built.map(|own| (self.show + own.0.at, matrix)));
    }

    /// Whether some is in the air at the second *now*, or is still to come.
    pub fn is_seen(&self, now: f64) -> bool {
        self.began.iter().any(|own| now - own.0 < self.kind.lasts())
    }

    /// What is seen of it at the second *now*, in that light and wind.
    pub fn now(&mut self, now: f64, around: (&Hour, Blows)) -> Vec<Stands> {
        let kind = &mut self.kind;
        self.began.iter().flat_map(|own| kind.struck(around, &own.1, now - own.0)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_building_has_the_dust_of_long_ones_along_its_side() {
        let files = ["long".to_string(), "square".to_string()];
        let own = Rules { long: 1.5, turn: 0.5, files };
        assert_eq!(own.of([2.0, 9.0, 2.0]), ("square", 0.0));
        assert_eq!(own.of([2.9, 9.0, 2.0]), ("square", 0.0));
        assert_eq!(own.of([3.0, 0.0, 2.0]), ("long", 0.5));
        assert_eq!(own.of([2.0, 0.0, 3.0]), ("long", 0.0));
        // As in the engine, what has no size is as long as it is wide or longer.
        assert_eq!(own.of([0.0; 3]), ("long", 0.0));
    }

    #[test]
    fn a_missing_size_is_taken_from_the_box() {
        let read = |text: &str| measures(&Node::read(&format!("<Config>{text}</Config>")));
        let extent = "<Extent.x>2</Extent.x><Extent.y>3</Extent.y><Extent.z>6</Extent.z>";
        assert_eq!(read(extent), ([2.0, 3.0, 6.0], 7.0));
        let mesh = "<MeshExtent.x>1</MeshExtent.x><MeshExtent.y>2</MeshExtent.y>";
        assert_eq!(read(&format!("{extent}{mesh}")), ([2.0, 3.0, 6.0], 7.0));
        let whole = format!("{extent}{mesh}<MeshExtent.z>2</MeshExtent.z>");
        assert_eq!(read(&whole), ([1.0, 2.0, 2.0], 3.0));
        assert_eq!(read(&format!("{whole}<MeshRadius>0</MeshRadius>")).1, 0.0);
        assert_eq!((larger(0.0), larger(2.5)), (1.0, 2.5));
    }

    /// `ANNO_GAMES`: folders with a game, `;` between them.
    #[test]
    #[ignore = "needs the games"]
    fn the_exe_of_each_game_says_which_dust() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(std::path::Path::new(folder)).unwrap();
            let own = Rules::read(&game).unwrap();
            assert!((own.long - 1.3).abs() < 1e-6, "{}", own.long);
            assert!((own.turn + std::f64::consts::FRAC_PI_2).abs() < 1e-6, "{}", own.turn);
            let at = match game.which {
                Which::Anno1800 => "data/graphics/effects/feedback/",
                Which::Anno117 => "data/base/graphics/engine/feedback/",
            };
            let names = ["construct_dust_rect.cfg", "construct_dust.cfg"];
            assert_eq!(own.files, names.map(|own| format!("{at}{own}")));
            for file in &own.files {
                let kind = Kind::read(file, &game).unwrap();
                println!("{file}: {:.2} s, {:.2} wide", kind.lasts(), kind.wide);
                assert!(kind.lasts() > 1.0);
            }
        }
    }
}
