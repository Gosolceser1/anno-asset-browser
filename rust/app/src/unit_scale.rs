//! How large the games draw people, animals and quest objects (app/unit_scale.py). Both ship a
//! table of folders whose objects grow with their distance from the camera, each in its own way.
//!
//! The squared distance already holds the factor of the camera once, and the rule multiplies it in
//! again. Anno 1800: table 0x141d06fb0, rule 0x141ca61d0, distance 0x141d14520, factor 0x141c7b882.
//! Anno 117, installed build: rule 0x1422f7770 (0x14a3d4550), a whole object 0x1424adf33, which
//! hands the size on to all its parts (0x1424adf99); factor 0x142307719.
//!
//! The object that is open grows about its own place, with all that stands still in it.
//!
//! Both lengthen the squared distance by up to a tenth, by the whole x and z of the middle of the
//! box: `Uneven`. The object that is open stands at 0, 0 of an island that is not there.
//!
//! Parts of somebody who walks are measured where they are now (`Figure::grows`).
use anno_files::cfg::Node;
use anno_files::game::{Game, Which};
use anno_files::program::Program;
use anno_files::turning;
use anno_render::matrix::{Matrix, Point, times};

/// One entry of the table, its distances squared as the games keep them.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rule {
    start: f64,
    end: f64,
    start_far: f64,
    end_far: f64,
}

impl Rule {
    fn read(own: &Node) -> Option<Self> {
        let number = |name| own.number(name);
        let (far, near) = (number("distancestart")?, number("distanceend")?);
        let (start, end) = (number("scalestart")?, number("scaleend")?);
        Some(Self { start, end, start_far: far * far, end_far: near * near })
    }

    fn scale(&self, far: f64) -> f64 {
        if far <= self.end_far {
            return self.end;
        }
        if far > self.start_far {
            return self.start;
        }
        let share = (far - self.end_far) / (self.start_far - self.end_far);
        share * (self.start - self.end) + self.end
    }
}

/// By how much the place lengthens a distance, so that not all change their size at once: x and z
/// are mixed in four rounds, and the lower half of what comes out is a share of [0]. Both games do
/// the same, each with its own numbers: 0x141d145a6 of Anno 1800, 0x14252ffe6 of Anno 117.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Uneven {
    /// Added to the value times 16, to its 32nd part and to itself: for x, and for z.
    keys: [[u32; 3]; 2],
    /// The highest number that comes out, and how much that lengthens.
    most: f64,
    share: f64,
}

impl Uneven {
    /// Where the game has all that it adds: the two places of a pattern, and where in it.
    fn read(program: &Program, is_117: bool) -> Option<Self> {
        let at = |code: &[u8], from: usize| {
            Some(u32::from_le_bytes(code.get(from..from + 4)?.try_into().ok()?))
        };
        let taken = |code: &[u8], from| at(code, from).map(u32::wrapping_neg);
        let keys = if is_117 {
            let form = "c1 e8 05 2d ?? ?? ?? ?? c1 e2 04 81 ea ?? ?? ?? ?? 33 d0 \
                        41 8d 80 ?? ?? ?? ?? 33 d0 c5 fa 2c c6 03 d0 44 8b ca 8b c2 c1 e8 05 \
                        05 ?? ?? ?? ?? 41 c1 e1 04 41 81 e9 ?? ?? ?? ?? 44 33 c8 8d 82 ?? ?? ?? ??";
            let (_, own) = program.located(0x1_4252_FFF0, form)?;
            let first = [taken(&own, 13)?, taken(&own, 4)?, at(&own, 22)?];
            [first, [taken(&own, 54)?, at(&own, 43)?, at(&own, 63)?]]
        } else {
            let form = "c1 e0 04 2d ?? ?? ?? ?? c1 ea 05 81 ea ?? ?? ?? ?? 33 d0 \
                        41 8d 80 ?? ?? ?? ?? 33 d0 f3 48 0f 2c c2 03 d0 8b ca 8b c2 c1 e1 04 \
                        81 e9 ?? ?? ?? ?? c1 e8 05 05 ?? ?? ?? ?? 33 c8 8d 82 ?? ?? ?? ??";
            let (_, own) = program.located(0x1_41D1_45B1, form)?;
            let first = [taken(&own, 4)?, taken(&own, 13)?, at(&own, 22)?];
            [first, [taken(&own, 44)?, at(&own, 52)?, at(&own, 60)?]]
        };
        // Divided by one number and multiplied by the next.
        let (place, form, most, share) = if is_117 {
            (0x1_4253_0132, "c5 fa 5e 0d ?? ?? ?? ?? c5 f2 59 15 ?? ?? ?? ??", 4, 12)
        } else {
            (0x1_41D1_46E1, "f3 0f 5e 15 ?? ?? ?? ?? f3 0f 59 15 ?? ?? ?? ??", 4, 12)
        };
        let (place, code) = program.located(place, form)?;
        let number = |from: usize| {
            let step = i32::from_le_bytes(code.get(from..from + 4)?.try_into().ok()?);
            let place = (place + from as u64 + 4).checked_add_signed(step.into())?;
            Some(f64::from(f32::from_le_bytes(program.exactly(place)?)))
        };
        Some(Self { keys, most: number(most)?, share: number(share)? })
    }

    /// How many times as large the squared distance to that *middle* is.
    fn at(&self, middle: Point) -> f64 {
        let mixed = |own: u32, [up, down, plain]: [u32; 3]| {
            (own << 4).wrapping_add(up) ^ (own >> 5).wrapping_add(down) ^ own.wrapping_add(plain)
        };
        let [mut x, mut z] = [middle[0], middle[2]].map(|own| own as i32 as u32);
        for _ in 0..4 {
            x = x.wrapping_add(mixed(z, self.keys[0]));
            z = z.wrapping_add(mixed(x, self.keys[1]));
        }
        1.0 + f64::from(z & 0xffff) / self.most * self.share
    }
}

/// The shipped table of one game.
pub struct Table {
    is_117: bool,
    /// What a path begins with. Of two that are as long the first counts.
    paths: Vec<(String, Rule)>,
    /// `Eye::factor` of an angle comes from these two numbers of the exe.
    camera: [f64; 2],
    /// None: NOT FOUND, and no distance is lengthened.
    uneven: Option<Uneven>,
}

impl Table {
    pub fn read(game: &Game) -> Result<Self, String> {
        let is_117 = game.which == Which::Anno117;
        let path = if is_117 {
            "data/base/config/engine/unit_scales.xml" // 0x14ad9be75
        } else {
            "data/config/engine/unit_scales/unit_scales.xml" // 0x141e55c2f
        };
        let text = game.bytes(path)?;
        let camera = camera(game)?;
        let uneven = Uneven::read(&Program::open(&game.exe())?, is_117);
        if uneven.is_none() {
            crate::journal::tells("NOT FOUND in the exe: how the place lengthens a distance");
        }
        let paths = paths(&String::from_utf8_lossy(&text), is_117);
        Ok(Self { is_117, paths, camera, uneven })
    }

    fn rule(&self, cfg: &str) -> Option<Rule> {
        let name = cfg.replace('\\', "/").to_lowercase();
        let fits = self.paths.iter().filter(|own| name.starts_with(&own.0));
        // The last of the longest wins in `max_by_key`, and the first is wanted.
        fits.rev().max_by_key(|own| own.0.len()).map(|own| own.1)
    }

    /// Of the object *cfg*, whose file says *root*. None: it has always the size of its model.
    pub fn size(&self, cfg: &str, root: &Node) -> Option<Size> {
        let rule = self.rule(cfg).filter(|own| (own.start, own.end) != (1.0, 1.0))?;
        self.sized(rule, root)
    }

    /// By what the distance to the object whose file says *root* is measured.
    pub fn measured(&self, root: &Node) -> Option<Size> {
        self.sized(Rule { start: 1.0, end: 1.0, start_far: 0.0, end_far: 0.0 }, root)
    }

    /// Of a part with a DISTANCESCALE_TRANSFORM (0x141ca0770 of Anno 1800, 0x14232c2c0 of Anno 117),
    /// by the distance of the object whose file says *root*. None: the table names the whole object,
    /// and its parts do not grow by themselves then.
    pub fn part(&self, step: &turning::Size, root: &Node) -> Option<Size> {
        if self.rule(&step.whole.cfg).is_some() {
            return None;
        }
        let (far, near) = (step.distance_start, step.distance_end);
        let (start, end) = (step.scale_start, step.scale_end);
        self.sized(Rule { start, end, start_far: far * far, end_far: near * near }, root)
    }

    fn sized(&self, rule: Rule, root: &Node) -> Option<Size> {
        let main = root.find("config")?;
        let three = |name: &str| {
            ["x", "y", "z"].map(|axis| main.number(&format!("{name}.{axis}")).unwrap_or(0.0))
        };
        let (center, extent) = (three("center"), three("extent"));
        Some(Size { is_117: self.is_117, rule, center, extent, uneven: self.uneven })
    }

    /// A camera that stands there, in the space of the game, with that angle from top to bottom.
    pub fn eye(&self, place: Point, angle: f64) -> Eye {
        Eye { place, factor: scale(self.camera, angle).powi(2) }
    }
}

fn paths(text: &str, is_117: bool) -> Vec<(String, Rule)> {
    let root = Node::read(text);
    let all = root.child("unitscales").map_or(&[][..], |own| &own.children);
    let mut all: Vec<&Node> = all.iter().filter(|own| own.name == "unitscale").collect();
    if is_117 {
        all.reverse(); // it searches from the last entry on
    }
    let mut found = Vec::new();
    for own in all {
        let Some(rule) = Rule::read(own) else { continue };
        let paths = own.children.iter().filter(|own| own.name == "path");
        found.extend(paths.map(|own| (own.text.trim().to_lowercase(), rule)));
    }
    found
}

/// The FOVDistanceScale of that *angle* from top to bottom: distances times this do not depend on it.
pub fn scale([half, reference]: [f64; 2], angle: f64) -> f64 {
    (angle * half).tan() / reference.tan()
}

/// Two numbers of the exe that `scale` needs.
pub fn camera(game: &Game) -> Result<[f64; 2], String> {
    let program = Program::open(&game.exe())?;
    // Instructions that load the two numbers and end with the way to them.
    let places = match game.which {
        Which::Anno1800 => {
            [(0x1_41C7_B88A, "f3 0f 59 05 ?? ?? ?? ??"), (0x1_41C7_B8AA, "f3 0f 10 05 ?? ?? ?? ??")]
        }
        Which::Anno117 => {
            [(0x1_4230_7719, "c5 f2 59 05 ?? ?? ?? ??"), (0x1_4230_772D, "c5 fa 10 05 ?? ?? ?? ??")]
        }
    };
    let number = |(at, form): (u64, &str)| {
        let (at, code) = program.located(at, form)?;
        let step = i32::from_le_bytes(code[code.len() - 4..].try_into().ok()?);
        let place = (at + code.len() as u64).checked_add_signed(step.into())?;
        Some(f64::from(f32::from_le_bytes(program.exactly(place)?)))
    };
    match places.map(number) {
        [Some(half), Some(reference)] => Ok([half, reference]),
        _ => Err("NOT FOUND in the exe: the camera by which people grow".into()),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Eye {
    place: Point,
    factor: f64,
}

impl Eye {
    /// The factor of the camera, squared.
    pub fn factor(&self) -> f64 {
        self.factor
    }

    /// How many metres away *point* is, and `scale` of the camera's angle.
    pub fn away(&self, point: Point) -> (f64, f64) {
        let far = (0..3).map(|axis| (self.place[axis] - point[axis]).powi(2)).sum::<f64>();
        (far.sqrt(), self.factor.sqrt())
    }
}

#[cfg(test)]
impl Eye {
    pub fn plain(place: Point) -> Self {
        Self { place, factor: 1.0 }
    }
}

/// How large one object is drawn.
#[derive(Clone, Debug)]
pub struct Size {
    is_117: bool,
    rule: Rule,
    /// The middle and half the size of its box, as its file says them.
    center: Point,
    extent: Point,
    uneven: Option<Uneven>,
}

impl Size {
    /// One without a box that is twice as large from 10 metres on, for tests.
    #[cfg(test)]
    pub fn doubles() -> Self {
        let rule = Rule { start: 2.0, end: 1.0, start_far: 100.0, end_far: 1.0 };
        Self { is_117: false, rule, center: [0.0; 3], extent: [0.0; 3], uneven: None }
    }

    /// How many times as large it is where *world* puts it.
    pub fn scale(&self, eye: &Eye, world: &Matrix) -> f64 {
        self.rule.scale(self.measured_by(eye, world) * eye.factor)
    }

    /// What makes it larger, about where it stands. *world*: where it is put.
    pub fn grown(&self, eye: &Eye, world: &Matrix, way: &Matrix) -> Matrix {
        times(&self.about(eye, world, [world[12], world[13], world[14]]), way)
    }

    /// What makes something larger about a *point*, where *world* puts the object that is measured.
    pub fn about(&self, eye: &Eye, world: &Matrix, point: Point) -> Matrix {
        let size = self.scale(eye, world);
        let mut own = crate::figure::UNMOVED;
        for axis in 0..3 {
            own[5 * axis] = size;
            own[12 + axis] = point[axis] * (1.0 - size);
        }
        own
    }

    /// The squared distance as the object keeps it: with the factor of the camera (0x141d14772 of Anno 1800, 0x14253016a
    /// of Anno 117). 0x141d14780 stores it at the +0x68 by
    /// which Anno 1800 chooses the levels (0x141cc1f90).
    pub fn measured_by(&self, eye: &Eye, world: &Matrix) -> f64 {
        self.far(eye, world) * eye.factor
    }

    /// The squared distance to the box itself where *world* puts it, with the factor of the camera: by it people go
    /// (0x140d560a0 of Anno 1800, 0x143724240 of Anno 117).
    pub fn to_box(&self, eye: &Eye, world: &Matrix) -> f64 {
        let off: Point = std::array::from_fn(|i| eye.place[i] - world[12 + i]);
        let square = |axis: usize| {
            let along: f64 = (0..3).map(|i| off[i] * world[4 * axis + i]).sum();
            ((along - self.center[axis]).abs() - self.extent[axis]).max(0.0).powi(2)
        };
        (0..3).map(square).sum::<f64>() * eye.factor
    }

    /// The squared distance to the upright box around it, as its game measures it.
    pub fn far(&self, eye: &Eye, world: &Matrix) -> f64 {
        let ([x, y, z], [a, b, c]) = (self.center, self.extent);
        let middle: Point = std::array::from_fn(|i| {
            world[i] * x + world[4 + i] * y + world[8 + i] * z + world[12 + i]
        });
        let off: Point = std::array::from_fn(|i| (eye.place[i] - middle[i]).abs());
        let longer = self.uneven.map_or(1.0, |own| own.at(middle));
        let reach: Point = std::array::from_fn(|i| {
            world[i].abs() * a + world[4 + i].abs() * b + world[8 + i].abs() * c
        });
        let squares = |own: Point| own.iter().map(|at| at * at).sum::<f64>();
        if self.is_117 {
            return longer * squares(std::array::from_fn(|i| (off[i] - reach[i]).max(0.0)));
        }
        // Anno 1800 takes what is within the ball as 0, and lengthens before it takes that away.
        let (off, reach) = (squares(off), squares(reach));
        if reach >= off { 0.0 } else { longer * off - reach }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "<UnitScales>
        <UnitScale><ScaleStart>2</ScaleStart><ScaleEnd>1</ScaleEnd><DistanceStart>4</DistanceStart>
        <DistanceEnd>2</DistanceEnd><Path>data/people</Path><Path>data/same</Path></UnitScale>
        <UnitScale><ScaleStart>3</ScaleStart><ScaleEnd>3</ScaleEnd><DistanceStart>4</DistanceStart>
        <DistanceEnd>2</DistanceEnd><Path>data/people/tall</Path><Path>data/same</Path></UnitScale>
        </UnitScales>";

    fn table(is_117: bool) -> Table {
        Table { is_117, paths: paths(TEXT, is_117), camera: [0.5, 0.5], uneven: None }
    }

    #[test]
    fn the_longest_path_counts_and_of_two_the_games_take_another() {
        let start = |is_117, name| table(is_117).rule(name).map(|own| own.start);
        for is_117 in [false, true] {
            assert_eq!(start(is_117, "Data\\People\\a.cfg"), Some(2.0));
            assert_eq!(start(is_117, "data/people/tall/a.cfg"), Some(3.0));
            assert_eq!(start(is_117, "data/houses/a.cfg"), None);
        }
        assert_eq!(start(false, "data/same/a.cfg"), Some(2.0));
        assert_eq!(start(true, "data/same/a.cfg"), Some(3.0));
    }

    #[test]
    fn it_grows_over_the_squared_distance() {
        let rule = table(false).rule("data/people/a.cfg").unwrap();
        assert_eq!(
            [1.0, 4.0, 10.0, 16.0, 99.0].map(|far| rule.scale(far)),
            [1.0, 1.0, 1.5, 2.0, 2.0]
        );
    }

    #[test]
    fn each_game_measures_to_the_box_in_its_own_way() {
        let root = Node::read(
            "<Config><ConfigType>MAIN</ConfigType><Extent.x>1</Extent.x><Extent.y>1</Extent.y>
            <Extent.z>1</Extent.z></Config>",
        );
        let eye = Eye { place: [5.0, 0.0, 0.0], factor: 1.0 };
        let far = |is_117| {
            let own = table(is_117).size("data/people/a.cfg", &root).unwrap();
            own.far(&eye, &crate::figure::UNMOVED)
        };
        assert_eq!((far(false), far(true)), (22.0, 16.0));
    }

    /// Of the installed games, each in its own exe (ANNO_GAMES).
    #[test]
    #[ignore = "reads the exes"]
    fn the_place_lengthens_a_distance_by_a_tenth_at_the_most() {
        let games = std::env::var("ANNO_GAMES").expect("ANNO_GAMES");
        for folder in games.split(';') {
            let game = Game::open(std::path::Path::new(folder)).unwrap();
            let is_117 = game.which == Which::Anno117;
            let own = Uneven::read(&Program::open(&game.exe()).unwrap(), is_117).expect("the exe");
            assert_eq!((own.most, own.share as f32), (65535.0, 0.1_f32), "{folder}");
            assert_eq!(own.keys[0], [0xA341_316C, 0xC801_3EA4, 0x9E37_79B9], "{folder}");
            assert_eq!(own.keys[1], [0xAD90_777D, 0x7E95_761E, 0x9E37_79B9], "{folder}");
            let all: Vec<f64> = (0..400).map(|at| own.at([f64::from(at), 0.0, 7.9])).collect();
            assert!(all.iter().all(|own| (1.0..=1.1001).contains(own)));
            let mean = all.iter().sum::<f64>() / 400.0;
            assert!((mean - 1.05).abs() < 0.01, "evenly spread: {mean}");
            assert_eq!(own.at([3.2, 0.0, 7.0]), own.at([3.9, 5.0, 7.9]), "whole numbers count");
        }
    }
}
