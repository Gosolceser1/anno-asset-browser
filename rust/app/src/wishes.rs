//! What the user chose to see: the light, smooth edges, the ground grid, the camera without
//! perspective and the wireframe. The twin of ShadingState in app/studio_lighting.py and of the
//! switches in app/viewer_menu.py; they begin as they do there and stay from model to model.
use anno_files::style_marks::JudgedBy;
use anno_render::ground::Look;
use anno_render::studio::Studio;

/// The world without a game's light (DEFAULT_WORLD in app/studio_worlds.py).
const FIRST_WORLD: &str = "Forest";

/// A time at which a game holds its day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Time {
    /// As the document of the light has it.
    Day,
    Dawn,
    Dusk,
    Night,
    /// Any hour: thousandths of a second since midnight on the game's clock, whose day has `Clock::day` seconds.
    At(u32),
}

impl Time {
    /// In the order of the menu.
    pub const ALL: [Self; 4] = [Self::Day, Self::Dawn, Self::Dusk, Self::Night];

    /// What the clock of the games calls it (`anno_files::clock`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Day => "Day",
            Self::Dawn => "Dawn",
            Self::Dusk => "Dusk",
            Self::Night => "Night",
            Self::At(_) => "At",
        }
    }
}

/// The controls of a studio's light, in hundredths of a degree and of a per cent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Controls {
    pub rotation: i32,
    pub strength: i32,
    /// How much of its picture is seen behind the model, and how blurred that is.
    pub opacity: i32,
    pub blur: i32,
    /// Off: it follows the camera.
    pub stays: bool,
}

impl Default for Controls {
    /// As Blender's begin (StudioSettings in app/studio_lighting.py).
    fn default() -> Self {
        Self { rotation: 0, strength: 10000, opacity: 0, blur: 5000, stays: true }
    }
}

/// One choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sees {
    /// The in-game look, or plain materials: each keeps which light it is seen in.
    InGame(bool),
    /// The light of the game at that time of its day, for the look of now.
    Game(Time),
    /// The day of the game goes on by itself from the hour that it is, at the speed that was chosen.
    Runs(bool),
    /// The studio world of that name, for the look of now.
    Studio(&'static str),
    /// The light of the game, or the studio that was chosen last, for the look of now.
    GameLight(bool),
    Controls(Controls),
    /// The object's own lamps, for the look of now.
    Lamps(bool),
    Smooth(bool),
    /// Depth blur and contact shadows, the viewer's own.
    Blurred(bool),
    /// None: no grid.
    Grid(Option<Look>),
    /// Whether the grid marks the ground that the building takes.
    Plot(bool),
    /// It stands on the ground of its region (`Picks::on_ground`).
    Land(bool),
    Perspective(bool),
    Wireframe(bool),
    /// The front of each surface in blue, its back in red.
    Sides(bool),
    /// What the style check found of each picture, in colours; None: the usual look.
    Judges(Option<JudgedBy>),
    /// "Fix Sun Position" of both games; off: their sun goes with the camera.
    FixedSun(bool),
    /// The building stands with its fields and modules, as the game ships it.
    Modules(bool),
    /// The building stands with the ground that it works on; one of the two at a time.
    Area(bool),
    /// A building with the modules that the user laid.
    Laid(bool),
    /// Anno 1800: the windows shine as those of a building that has electricity.
    Electric(bool),
    /// Walls are seen from behind too, as the games do not show them.
    Inside(bool),
    Bones(bool),
    /// The boxes and outlines of the .ifo; with the number of one, that one is white.
    Markers(bool),
    /// A sign at each lamp and effect, and where the sun is.
    Signs(bool),
    /// The film camera goes along with the effects.
    Filmed(bool),
    /// Each object that is opened plays a show.
    Surprise(bool),
    /// The names beside the open model, with their lines.
    Names(bool),
    /// The card with what the files say, beside the open model.
    Facts(bool),
    /// Dust and stones, and how the picture gives way under what is heavy.
    Dust(bool),
    /// The list of the parts beside the open model.
    Tree(bool),
    /// How fast it moves for itself, in hundredths.
    Pace(u32),
}

impl Sees {
    /// What a word after --sees means, for a look without a window.
    pub fn named(word: &str) -> Option<Self> {
        if let Some(at) = word.strip_prefix("game-at-") {
            return at.parse().ok().map(|own| Self::Game(Time::At(own)));
        }
        Some(match word {
            "plain" => Self::InGame(false),
            "game" => Self::Game(Time::Day),
            "game-dawn" => Self::Game(Time::Dawn),
            "game-dusk" => Self::Game(Time::Dusk),
            "game-night" => Self::Game(Time::Night),
            "steps" => Self::Smooth(false),
            "blurred" => Self::Blurred(true),
            "no-grid" => Self::Grid(None),
            "no-plot" => Self::Plot(false),
            "no-land" => Self::Land(false),
            "game-grid" => Self::Grid(Some(Look::Game)),
            "slanted-grid" => Self::Grid(Some(Look::Slanted)),
            "quiet" => Self::Grid(Some(Look::Quiet)),
            "clear" => Self::Grid(Some(Look::Clear)),
            "parallel" => Self::Perspective(false),
            "wires" => Self::Wireframe(true),
            "sides" => Self::Sides(true),
            "sharpness" => Self::Judges(Some(JudgedBy::Sharpness)),
            "brightness" => Self::Judges(Some(JudgedBy::Brightness)),
            "bound-sun" => Self::FixedSun(false),
            "electric" => Self::Electric(true),
            "modules" => Self::Modules(true),
            "no-modules" => Self::Modules(false),
            "area" => Self::Area(true),
            "no-area" => Self::Area(false),
            "fronts" => Self::Inside(false),
            "bones" => Self::Bones(true),
            "markers" => Self::Markers(true),
            "signs" => Self::Signs(true),
            "lamps" => Self::Lamps(true),
            "no-names" => Self::Names(false),
            "no-dust" => Self::Dust(false),
            "tree" => Self::Tree(true),
            "no-lamps" => Self::Lamps(false),
            // For a check: the picture of the studio behind, its light turned with the camera.
            "behind" => Self::Controls(Controls { opacity: 10000, ..Controls::default() }),
            "follows" => Self::Controls(Controls { stays: false, ..Controls::default() }),
            _ => Self::Studio(Studio::named(word)?.world.name),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wishes {
    in_game: bool,
    /// Whether it is the light of the game: with plain materials, and with the in-game look.
    of_game: [bool; 2],
    /// That of the game's day which was chosen last.
    pub time: Time,
    /// Its day goes on by itself; whoever picks an hour holds it there, as in the games.
    pub runs: bool,
    studio: &'static str,
    pub controls: Controls,
    /// Whether its lamps shine, with each look.
    lamps: [bool; 2],
    pub smooth: bool,
    pub blurred: bool,
    pub grid: Option<Look>,
    pub plot: bool,
    pub land: bool,
    pub perspective: bool,
    pub wireframe: bool,
    pub sides: bool,
    pub judges: Option<JudgedBy>,
    /// "Fix Sun Position" of both games. Off: the sun goes with the camera.
    pub fixed_sun: bool,
    pub electric: bool,
    /// Where the game ships a layout (`desk::farms::layouts`).
    pub modules: bool,
    /// Where the building has a work area (`desk::farms::Ground`).
    pub area: bool,
    pub laid: bool,
    pub inside: bool,
    pub bones: bool,
    pub markers: bool,
    pub signs: bool,
    pub filmed: bool,
    pub surprises: bool,
    pub names: bool,
    pub facts: bool,
    pub dust: bool,
    pub tree: bool,
    pub pace: u32,
}

impl Default for Wishes {
    fn default() -> Self {
        Self {
            in_game: true,
            of_game: [false, true],
            time: Time::Day,
            runs: false,
            studio: FIRST_WORLD,
            controls: Controls::default(),
            lamps: [false, true],
            smooth: true,
            blurred: false,
            grid: Some(Look::Game),
            plot: true,
            land: true,
            perspective: true,
            wireframe: false,
            sides: false,
            judges: None,
            fixed_sun: true,
            electric: false,
            modules: false,
            area: false,
            laid: false,
            inside: true,
            bones: false,
            markers: false,
            signs: false,
            filmed: true,
            surprises: false,
            names: true,
            facts: true,
            dust: true,
            tree: false,
            pace: 100,
        }
    }
}

impl Wishes {
    pub fn is_in_game(&self) -> bool {
        self.in_game
    }

    /// The studio that was chosen for the look of now; None: the light of the game.
    pub fn world(&self) -> Option<&'static str> {
        (!self.of_game[usize::from(self.in_game)]).then_some(self.studio)
    }

    /// The time of the game's day that lights the model; None: a studio does.
    pub fn time(&self) -> Option<Time> {
        self.of_game[usize::from(self.in_game)].then_some(self.time)
    }

    /// Whether the object's own lamps shine.
    pub fn lamps(&self) -> bool {
        self.lamps[usize::from(self.in_game)]
    }

    pub fn take(&mut self, sees: Sees) {
        let of_game = &mut self.of_game[usize::from(self.in_game)];
        match sees {
            Sees::InGame(own) => self.in_game = own,
            Sees::Game(time) => (*of_game, self.time, self.runs) = (true, time, false),
            Sees::Runs(own) => (*of_game, self.runs) = (*of_game || own, own),
            Sees::Studio(name) => (*of_game, self.studio) = (false, name),
            Sees::GameLight(own) => *of_game = own,
            Sees::Controls(own) => self.controls = own,
            Sees::Lamps(own) => self.lamps[usize::from(self.in_game)] = own,
            Sees::Smooth(own) => self.smooth = own,
            Sees::Blurred(own) => self.blurred = own,
            Sees::Grid(own) => self.grid = own,
            Sees::Plot(own) => self.plot = own,
            Sees::Land(own) => self.land = own,
            Sees::Perspective(own) => self.perspective = own,
            Sees::Wireframe(own) => self.wireframe = own,
            Sees::Sides(own) => self.sides = own,
            Sees::Judges(own) => self.judges = own,
            Sees::FixedSun(own) => self.fixed_sun = own,
            Sees::Electric(own) => self.electric = own,
            // One of the three at a time.
            Sees::Modules(own) | Sees::Area(own) | Sees::Laid(own) => {
                let was = [self.modules, self.area, self.laid];
                let at = match sees {
                    Sees::Modules(_) => 0,
                    Sees::Area(_) => 1,
                    _ => 2,
                };
                let now = |one| if one == at { own } else { was[one] && !own };
                [self.modules, self.area, self.laid] = [0, 1, 2].map(now);
            }
            Sees::Inside(own) => self.inside = own,
            Sees::Bones(own) => self.bones = own,
            Sees::Markers(own) => self.markers = own,
            Sees::Signs(own) => self.signs = own,
            Sees::Filmed(own) => self.filmed = own,
            Sees::Surprise(own) => self.surprises = own,
            Sees::Names(own) => self.names = own,
            Sees::Facts(own) => self.facts = own,
            Sees::Dust(own) => self.dust = own,
            Sees::Tree(own) => self.tree = own,
            Sees::Pace(own) => self.pace = own,
        }
    }

    /// Its colours say what something is, and are no light: nothing may tone map them.
    pub fn is_plain(&self) -> bool {
        self.wireframe || self.sides
    }

    /// The studio that lights the model; None: its game does. A model whose game *has* no light
    /// that was read stands in the first world.
    pub fn studio(&self, has: bool) -> Option<Studio> {
        let name = match (self.of_game[usize::from(self.in_game)], has) {
            (true, true) => return None,
            // The controls are off then: they are not for this one.
            (true, false) => return Studio::named(FIRST_WORLD),
            (false, _) => self.studio,
        };
        let own = &self.controls;
        let share = |own: i32| f64::from(own) / 10000.0;
        Some(Studio {
            rotation: (f64::from(own.rotation) / 100.0).to_radians(),
            strength: share(own.strength),
            opacity: share(own.opacity),
            blur: share(own.blur),
            world_space: own.stays,
            ..Studio::named(name)?
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_look_keeps_its_own_light() {
        let mut own = Wishes::default();
        assert!(own.studio(true).is_none());
        own.take(Sees::InGame(false));
        assert_eq!(
            own.studio(true).unwrap().world.name,
            Studio::named("forest").unwrap().world.name
        );
        own.take(Sees::Game(Time::Dusk));
        assert_eq!(own.time(), Some(Time::Dusk));
        own.take(Sees::InGame(true));
        own.take(Sees::named("night").unwrap());
        assert!(own.studio(true).unwrap().world.name.eq_ignore_ascii_case("night"));
        own.take(Sees::InGame(false));
        assert!(own.studio(true).is_none());
        assert!(own.studio(false).is_some());
    }

    #[test]
    fn the_controls_are_for_a_studio_that_was_chosen() {
        let mut own = Wishes::default();
        own.take(Sees::Controls(Controls { strength: 20000, opacity: 10000, ..own.controls }));
        let instead = own.studio(false).unwrap();
        assert_eq!((instead.strength, instead.opacity), (1.0, 0.0));
        own.take(Sees::GameLight(false));
        let chosen = own.studio(false).unwrap();
        assert_eq!((chosen.strength, chosen.opacity), (2.0, 1.0));
    }

    #[test]
    fn the_first_world_is_there() {
        assert!(Studio::named(FIRST_WORLD).is_some());
    }
}
