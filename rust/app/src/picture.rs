//! What is seen of an object: how a scene is made, what the user wishes of it, and one step in
//! time. What else it does stands by itself in `picture/`, one file for each thing.

mod asked;
pub(crate) mod bound;
mod draws;
mod feels;
mod hole;
mod hour;
mod in_hand;
mod limit;
mod lines;
mod mouse;
mod opened;
mod plays;
mod set_down;
mod taken_away;
mod thread;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;

use anno_crowd::hologram::BuildUp;
use anno_crowd::motion::alone::Place as Alone;
use anno_crowd::motion::named::Key;
use anno_effects::air::Air;
use anno_effects::film_camera::{FilmCamera, Plays};
use anno_effects::first_sign;
use anno_effects::manner::{Manner, PLAIN};
use anno_effects::shape::{Block, Pose};
use anno_effects::stone::{self, Stone};
use anno_effects::thud::Thud;
use anno_files::game::Which;
use anno_files::markers::{BUILDS, Markers};
use anno_render::behind::Behind;
use anno_render::build_grid::{BuildGrid, Laid};
use anno_render::depth_blur::DepthBlur;
use anno_render::dust_shade::DustShade;
use anno_render::finish::{self, Finish};
use anno_render::ground::{Area, Cover, Outline};
use anno_render::hole::Hole;
use anno_render::over_time::OverTime;
use anno_render::particles::{Particles, Stands};
use anno_render::plain::Plain;
use anno_render::renderer::Marks;
use anno_render::rings::Rings;
use anno_render::scars::Lies;
use anno_render::trail::Trail;

use crate::burn::crew::Archers;
use crate::burn::fire::Fire;
use crate::burn::loose::Loose;
use crate::camera::{Camera, Matrix, SeenAs};
use crate::camera_shake::CameraShake;
use crate::card::Card;
use crate::carried::{Carried, Moved};
use crate::choice::{Choice, Picked};
use crate::clock;
use crate::collider::Collider;
use crate::colors;
use crate::cuts::Cuts;
use crate::daylight::{Day, Way};
use crate::debris::{Debris, Walls};
use crate::desk::plot::Plot;
use crate::desk::tree::Listed;
use crate::dusty::{Made, Raises, Seen, Stuff};
use crate::explosions::Explosions;
use crate::flung::Flights;
use crate::follows::Follows;
use crate::framing::Framing;
use crate::front::Front;
use crate::guns::Battery;
use crate::hand::Hand;
use crate::hanging::Hanging;
use crate::heard;
use crate::hover::Hover;
use crate::ifo_lines::{self, Colored};
use crate::laid_grid;
use crate::limit::{Finder, Without};
use crate::model::{Model, is_mirrored};
use crate::naming::beside::{self, Beside};
use crate::naming::clicked::{Click, Piece};
use crate::naming::rows::Row;
use crate::noises;
use crate::opening::Opening;
use crate::opening_times;
use crate::own_bits::OwnBits;
use crate::panes::Panes;
use crate::pieces::Pieces;
use crate::pulling::Pulling;
use crate::same_piece::{Mark, Origins};
use crate::settles::Settles;
use crate::show::Show;
use crate::shown::Shown;
use crate::signs::Signs;
use crate::slice_tool::SliceTool;
use crate::slicing::Cut;
use crate::swings::Swings;
use crate::thrown::Thrown;
use crate::trace::{Trace, mark};
use crate::ways_in::WaysIn;
use crate::wishes::{Sees, Time, Wishes};

use opened::{Holds, Same};
pub use thread::{TOO_FAR, Timed, run};

/// OURS: so many pictures a scene that stands still is drawn, until no more edge changes.
const SETTLES: u32 = 64;
pub const HOME: u32 = b'F' as u32; // the key for the camera as it was at first
pub const HOME_KEY: u32 = 0x24; // the key Home does the same
pub const GROUND: [f32; 3] = [0.105, 0.121, 0.145]; // the colour behind all

/// The *block* of a model with the most of where its broken pieces have *flown* above the ground:
/// for the few that go furthest the rest would be too small to see.
fn framed(block: &Block, flown: &[[f64; 3]]) -> Block {
    let ground = block.low[1].min(0.0);
    let above: Vec<_> = flown.iter().filter(|own| own[1] >= ground).collect();
    let mut found = *block;
    let few = above.len() / 50;
    for axis in 0..3 {
        let mut all: Vec<f64> = above.iter().map(|own| own[axis]).collect();
        all.sort_by(f64::total_cmp);
        let (Some(&low), Some(&high)) = (all.get(few), all.iter().rev().nth(few)) else { continue };
        found.low[axis] = found.low[axis].min(low);
        found.high[axis] = found.high[axis].max(high);
    }
    found
}

/// OURS: tiles past a scene of several objects until its grid is gone.
const PAST: f64 = 6.0;

/// Let the *grid* lie under all of a scene. Its colours and lines are the game's; how far it goes
/// is ours, since no game builds so many at once. The plots of so many have too many corners to be
/// known (`ground::plot`), so it goes by the *block* of all, and its tiles begin at a *corner* of
/// what stands on them: the edges of a building of 5 by 5 lie half a tile beside its middle.
fn under_all(grid: &mut Laid, block: &Block, corner: Option<[f64; 2]>) {
    grid.start = corner.unwrap_or(grid.start);
    let [x, _, z] = block.middle();
    grid.middle = [x, z];
    let reach = (0.5 * (block.high[0] - block.low[0])).hypot(0.5 * (block.high[2] - block.low[2]));
    (grid.grid.radius, grid.grid.fade) = (reach + PAST, [reach, reach + PAST]);
}

/// The lowest x and z of the first of the *outlines*, on that *side* of the mirror: they come in the
/// order of the objects, and the first building stands square. Not of all: a module of Anno 117 can
/// be turned by an eighth, and then its corner is on no line. None: without any.
fn corner_of<'a>(mut outlines: impl Iterator<Item = &'a Outline>, side: f64) -> Option<[f64; 2]> {
    let points = outlines.next()?.iter().map(|&[x, z]| [side * x, z]);
    points.reduce(|own, [x, z]| [own[0].min(x), own[1].min(z)])
}

/// The camera with that *yaw* before the model, as it is seen when it opens, or as a file of the
/// game has it *seen*; true beside that: the model is seen from the other side than in the game.
pub fn first_look(block: &Block, yaw: f64, seen: Option<(&SeenAs, bool)>) -> Camera {
    let mut camera = Camera::new(block.middle(), 0.5 * block.diagonal());
    camera.yaw = yaw;
    if let Some((seen, is_mirrored)) = seen {
        camera.looks(seen, is_mirrored); // it met the model when that opened
    }
    camera
}

/// What the card was told about last: what was open, clicked and chosen then, how often the names had
/// changed, and which model.
type About = ((Option<(Key, Click)>, Option<Alone>), Option<Alone>, u32, usize);
/// The same for the parts tree: the model, the changes of the names, the rows, and what stood there.
type TreeOf = (usize, u32, [Option<Alone>; 2], u32, usize);

/// All that is in the picture.
pub struct Scene {
    pub camera: Camera,
    model: Shown,
    /// Which part is chosen, and which are hidden.
    choice: Choice,
    marks: Marks,
    /// What the window is to be told of that.
    pub told: Option<Picked>,
    /// And what to say to the user.
    says: Option<&'static str>,
    /// The show that begins as soon as what it shoots with is there.
    awaits: Option<&'static str>,
    /// How all of it is seen at first.
    whole: Option<Framing>,
    /// Makes the colours of the screen out of the light, with so many samples a pixel.
    finish: Finish,
    samples: i32,
    /// The wireframe, which is not made of light.
    plain: Plain,
    /// The picture of a studio; made when it is wanted first.
    behind: Option<Behind>,
    /// Made when it is wanted first.
    blur: Option<DepthBlur>,
    /// Watches each picture when the user wants to know what is slow.
    pub trace: Option<Trace>,
    /// Tries what the picture would gain without something.
    finder: Option<Finder>,
    wishes: Wishes,
    /// The light of its game, and the time of that which *finish* has.
    day: Option<Day>,
    time: Time,
    /// The way to that hour, and the second it began.
    way: Option<(Way, Option<f64>)>,
    /// The skies of a day that runs, between two of its steps (Anno 117).
    running_sky: Option<crate::sky_ahead::RunningSky>,
    /// The clock of what moves for itself, and the second of the last picture.
    lived: f64,
    last: Option<f64>,
    /// What moves for itself stands still.
    rests: bool,
    /// The carts that the film camera can go with.
    tour: Option<anno_effects::chain_ride::Ride>,
    /// The ground that the building takes.
    plot: Vec<Outline>,
    /// The ground that it works on.
    area: Area,
    /// The ground of its region that lies on the grid.
    cover: Cover,
    /// The grid that its game lays while one builds, and what draws it.
    grid: Option<Laid>,
    grids: BuildGrid,
    /// What the games' grids are made of, and the one that lies there while one builds here.
    of_grid: Option<laid_grid::Own>,
    site: Option<Laid>,
    /// The height of the ground that the user moved.
    ground: f64,
    /// The lines of its .ifo, when they are wanted.
    markers: Vec<Colored>,
    /// The object of a scene that the user pulls.
    pulling: Option<Pulling>,
    /// The user lays the modules of the building.
    pub(crate) laying: Option<Plot>,
    /// The hand on a part of the open model.
    hand: Option<Hand>,
    /// The building that one is about to place.
    held: Option<Box<in_hand::InHand>>,
    coming: in_hand::Coming,
    /// Those that were let go while buildings stand there that were set down (`set_down`).
    put: Vec<Box<in_hand::InHand>>,
    /// Their dust from the scene before this one.
    settling: Vec<crate::site_dust::SiteDust>,
    /// When the picture will feel what was set down, and how hard.
    thumps: Vec<(f64, f64)>,
    /// What was taken away (`taken_away`).
    going: taken_away::Going,
    /// Where the buildings of a scene stand.
    stands: Arc<Vec<anno_files::scene::Stand>>,
    ifo: Arc<Markers>,
    signs: Arc<Signs>,
    /// What each of them stands on, and where all are while pieces are away; None: at home.
    carried: Carried,
    /// None unless `--views hunt` was asked for.
    hanging: Option<Hanging>,
    signs_now: Option<Signs>,
    /// -1: the view shows the x of the game mirrored.
    side: f64,
    pub pieces: Pieces,
    manner: Manner,
    /// How the walls of its game break.
    stone: Stone,
    /// Works out how pieces fall onto each other; None: the card cannot.
    collider: Option<Collider>,
    pub block: Block,
    /// What the first look shows: it, and where its broken pieces fly.
    framed: Block,
    film: FilmCamera,
    pub show: Option<Show>,
    /// What cuts the model open.
    slice: SliceTool,
    /// What burns at its hole, and where the game is installed.
    fire: Fire,
    /// Who light it when they are called.
    archers: Archers,
    folder: Option<PathBuf>,
    /// What else burned away with that cut.
    hangs: Option<(Cut, Vec<Loose>)>,
    /// The hologram that plays, and when it began.
    build_up: Option<(BuildUp, f64)>,
    stuff: Option<Stuff>,
    /// The card's side of that dust.
    particles: Option<Particles>,
    shade: DustShade,
    /// What colour each piece has: that of its dust.
    made: Made,
    /// The dust of the show.
    raises: Option<Raises>,
    /// What the show that plays blows away, worked out when something can feel it.
    air: Option<Air>,
    /// That of a model that is opened and closed.
    settles: Option<Settles>,
    /// What breaks off where something lands, and when it was last moved on.
    pub debris: Debris,
    crumbled: Option<f64>,
    /// What hangs and what only stands there, and the second of the show at which it swung.
    swings: Swings,
    cuts: Cuts,
    /// Its front and the room inside, for the film camera.
    ways_in: WaysIn,
    /// The yaw of the camera before its front.
    front: f64,
    /// How a file of the game has it seen instead, and whether it is mirrored here.
    seen: Option<(SeenAs, bool)>,
    swung: f64,
    /// What a building that comes down leaves on the ground.
    lies: Option<Lies>,
    /// So much of it is still there after its show.
    left_lying: f64,
    /// The guns that shell a building.
    battery: Battery,
    explosions: Explosions,
    /// The pieces that hits throw.
    flights: Flights,
    which: Option<Which>,
    /// What its shots leave in the air; made with the first of them.
    rings: Option<Rings>,
    hole: Option<Hole>,
    /// Its clouds in this picture.
    pub clouds: Vec<Seen>,
    /// The trails of the model and of the rocks of a volcano; empty: those of the model alone.
    left: Vec<Trail>,
    /// The stones that are thrown up.
    pub stones: Vec<Stands>,
    /// Where the pieces are.
    poses: Vec<Pose>,
    /// How the user takes the model apart, and whether it was open in the last picture.
    pub opening: Opening,
    /// The names beside the open model.
    pub names: Beside,
    /// The bump of the picture where something heavy lands, how many pixels lower the picture is
    /// for it now, and the second of that.
    /// How the picture gives way when something hits the ground: Anno 1800, and Anno 117.
    thud: Option<Thud>,
    shaken: Option<CameraShake>,
    /// How far to the right and down it is now because of that, in pixels.
    lowered: [f64; 2],
    felt: Option<f64>,
    /// The last click with the left button, and the how manieth of a quick series there it was.
    clicked: Option<(Instant, [i32; 2], u32)>,
    /// It has placed the hole.
    has_placed: bool,
    /// What there is to say about it.
    hint: Option<String>,
    /// What of the open model was clicked, and what the card was told about last.
    clicked_piece: Option<(Key, Click)>,
    /// What placed the pieces; what the view before this one marked, and what became of it here:
    /// a LOD without it does not lose it.
    origins: Origins,
    follows: Follows,
    sought: Option<(Same, Holds)>,
    hover: Hover,
    /// The way the wind blows the dust, x and z: the same for all that is in the air.
    blows: [f64; 2],
    /// The row of the parts tree that the user chose.
    row: Option<Alone>,
    /// What the line goes around in the open model: the pieces and small things, and materials.
    ringed: (Vec<usize>, Vec<usize>),
    about: Option<About>,
    /// The rows of the parts tree, what they were told of, and what the window does not know yet.
    rows: Option<Arc<Vec<Row>>>,
    tree_of: Option<TreeOf>,
    tree: Option<Option<Box<Listed>>>,
    /// For the window; None in it: the whole object.
    pub piece: Option<Option<Box<Piece>>>,
    /// The last click on a name.
    named: Option<Instant>,
    /// The film camera goes along with an effect.
    films: bool,
    was_open: bool,
}

/// The way to the camera, and where that is; None: it has no perspective.
fn way_out(projection: &Matrix, view: &Matrix) -> ([f64; 3], Option<[f64; 3]>) {
    let eye = |axis: usize| -(0..3).map(|at| view[4 * axis + at] * view[12 + at]).sum::<f64>();
    let has_perspective = projection[11] != 0.0;
    ([view[2], view[6], view[10]], has_perspective.then(|| [0, 1, 2].map(eye)))
}

impl Scene {
    /// Open as a file of the game has it *seen*: for whoever reads that, right after `new`. The
    /// home key comes back to it. false: that view does not meet the model, all stays as it is.
    pub fn opens_as(&mut self, seen: SeenAs) -> bool {
        let is_mirrored = self.which.is_some_and(is_mirrored);
        if !self.camera.looks(&seen, is_mirrored) {
            return false;
        }
        self.seen = Some((seen, is_mirrored));
        self.whole = None; // it is not to fill the picture
        true
    }

    fn seen_as_in_game(&self) -> Option<(&SeenAs, bool)> {
        self.seen.as_ref().map(|(seen, is_mirrored)| (seen, *is_mirrored))
    }

    pub fn new(card: &Card, mut model: Model, clicked: Option<&Mark>) -> Result<Self, String> {
        opening_times::took("explosions");
        let choice = Choice::new(&model);
        let pieces = Pieces::new(&mut model).ok_or("the model has no pieces")?;
        opening_times::took("pieces");
        let Thrown { throws, floor_by_floor } = std::mem::take(&mut model.thrown);
        let manner = match model.which {
            Some(Which::Anno1800) => Manner::of_1800(throws, floor_by_floor),
            Some(Which::Anno117) => Manner::of_117(throws),
            None => PLAIN,
        };
        let stone = match model.which {
            Some(Which::Anno1800) => stone::OF_1800,
            Some(Which::Anno117) => stone::OF_117,
            None => stone::PLAIN,
        };
        let collider = Collider::new(card)
            .map_err(|why| crate::window::say(&format!("pieces do not hit each other: {why}")))
            .ok();
        opening_times::took("the collider of the pieces");
        let block = Block { low: model.low, high: model.high };
        let framed = framed(&block, &model.flown);
        let folder = model.folder.take();
        let battery = Battery::of(folder.clone(), std::mem::take(&mut model.struck));
        let explosions =
            Explosions::of(folder.clone(), model.destroyed.take(), model.explosion.take());
        let broken =
            (Walls::of(&model, &pieces), Panes::of(&model, &pieces), OwnBits::of(&model, &pieces));
        let hanging = crate::views::hunts_for().then(|| Hanging::new(&model, &pieces));
        let debris = Debris::new(folder.clone(), model.which, broken, pieces.whole().diagonal());
        let mut stuff = model.dust.take();
        if model.plays.picks.is_ruin {
            stuff.iter_mut().for_each(Stuff::smokes_already);
        }
        stuff.iter_mut().for_each(|own| own.heap_of(&pieces));
        let plot = std::mem::take(&mut model.plot);
        let tour = model.tour.take();
        // Lines around the area would lie over the soft rim of its ground.
        let (area, reach) = match model.is_on_ground {
            true => Default::default(),
            false => (std::mem::take(&mut model.area), model.reach),
        };
        let of_grid = model.grid.take();
        let mut grid = of_grid.as_ref().and_then(|own| laid_grid::laid(own, &plot, reach));
        let ground = model.plays.picks.height();
        let side = if model.which.is_some_and(is_mirrored) { -1.0 } else { 1.0 };
        let ifo = Arc::clone(&model.plays.markers);
        let stands = Arc::clone(&model.plays.stands);
        let signs = Arc::clone(&model.plays.signs);
        if model.plays.stands.len() > 1 {
            let corner = corner_of(ifo.of_kind(BUILDS), side);
            grid.iter_mut().for_each(|own| under_all(own, &block, corner));
        }
        let cover = std::mem::take(&mut model.cover);
        grid.iter_mut().for_each(|own| own.cover = cover.clone());
        let markers = ifo_lines::lines(&ifo, side, None);
        opening_times::took("explosions, walls");
        // Both look at every triangle.
        let (made, covers, swings, ways, cuts, front) = std::thread::scope(|scope| {
            let covers = scope.spawn(|| beside::covers(&model, &pieces));
            let swings = scope.spawn(|| Swings::of(&model, &pieces));
            let cuts = scope.spawn(|| Cuts::of(&model, &pieces));
            let ways = scope.spawn(|| WaysIn::of(&model, &pieces, &manner));
            let front = scope.spawn(|| Front::of(&model, &pieces));
            let made = colors::of_pieces(&model, &pieces);
            (made, covers.join(), swings.join(), ways.join(), cuts.join(), front.join())
        });
        opening_times::took("colours, names, cuts, ways in (side by side)");
        let ways_in = ways.map_err(|_| "what is worth seeing cannot be found")?;
        let Front { yaw: front, by } =
            front.map_err(|_| "the front of the model cannot be found")?;
        crate::journal::tells(&format!("it is seen from {:.0} degrees: {by}", front.to_degrees()));
        let cuts = cuts.map_err(|_| "the edges of the cuts cannot be found")?;
        let swings = swings.map_err(|_| "what hangs there cannot be found")?;
        let covers = covers.map_err(|_| "the names of the pieces cannot be found")?;
        let names = Beside::new(&model, &pieces, covers);
        let copies = model.living.as_ref();
        let copies = copies
            .map(|own| own.numbers(&model.runs, (&pieces.split.numbers, &pieces.split.copies)));
        let follows = Follows::of(&model, &pieces.split, &copies.unwrap_or_default());
        model.carries(&pieces.split.numbers);
        let origins = Origins::of(&model, &pieces.split, clicked);
        let (camera, mut day) = (first_look(&framed, front, None), model.day.take());
        let whole = choice.whole(&camera);
        // Of no game: neither gives way.
        let shaken = (model.which == Some(Which::Anno117))
            .then(|| CameraShake::new(model.shakes.unwrap_or_default()));
        let thud = (model.which == Some(Which::Anno1800)).then(Thud::new);
        let opening = Opening::new(&pieces.split, &camera, &model.path);
        let (which, chosen) = (model.which, model.samples.clone());
        let over_time = model.over_time.clone(); // the renderer begins its shaders by it
        opening_times::took("who follows whom, opening shots");
        let mut model = Shown::new(model, &pieces, day.as_mut())?;
        opening_times::took("cloth, joints, rest of the card");
        let lived = model.opens_at();
        let mut finish = Finish::new(model.gl());
        finish.over_time =
            over_time.filter(|_| model.can_settle()).map(|own| OverTime::new(model.gl(), own));
        if let Some(day) = &day {
            day.bring(model.gl(), &mut finish, Time::Day);
        }
        let most = finish::samples(model.gl()).next().unwrap_or(0);
        let can = |own: u32| own == 1 || finish::samples(model.gl()).any(|one| one as u32 == own);
        let samples = chosen.map_or(most, |own| match own.of(can) {
            1 => 0,
            many => most.min(many as i32),
        });
        let mut flights = Flights::default();
        let particles = stuff.as_mut().map(|own| own.particles(model.gl(), &mut flights));
        let mut particles = particles.transpose()?;
        model.brings(&mut particles, which);
        let shade = DustShade::new(model.gl())?;
        opening_times::took("finish, particles");
        let mut own = Self {
            camera,
            model,
            choice,
            marks: Marks::default(),
            told: Some(Picked::default()), // that of the one before is gone
            says: None,
            awaits: None,
            whole,
            finish,
            samples,
            plain: Plain::default(),
            blur: None,
            behind: None,
            trace: None,
            finder: None,
            wishes: Wishes::default(),
            day,
            time: Time::Day,
            way: None,
            running_sky: None,
            lived,
            last: None,
            rests: false,
            tour,
            plot,
            area,
            cover,
            grid,
            grids: BuildGrid::default(),
            of_grid,
            site: None,
            ground,
            markers,
            pulling: None,
            laying: None,
            hand: None,
            held: None,
            coming: Default::default(),
            put: Vec::new(),
            settling: Vec::new(),
            thumps: Vec::new(),
            going: Default::default(),
            stands,
            ifo,
            hanging,
            carried: Carried::new(&pieces.split, signs.points(side)),
            signs_now: None,
            signs,
            side,
            pieces,
            manner,
            stone,
            collider,
            block,
            framed,
            film: FilmCamera::default(),
            show: None,
            build_up: None,
            stuff,
            particles,
            shade,
            made,
            raises: None,
            air: None,
            battery,
            explosions,
            flights,
            which,
            rings: None,
            hole: None,
            debris,
            crumbled: None,
            lies: None,
            left_lying: 1.0,
            swings,
            cuts,
            ways_in,
            front,
            seen: None,
            swung: 0.0,
            settles: None,
            clouds: Vec::new(),
            left: Vec::new(),
            stones: Vec::new(),
            poses: Vec::new(),
            opening,
            names,
            thud,
            shaken,
            lowered: [0.0; 2],
            felt: None,
            clicked: None,
            has_placed: false,
            hint: None,
            clicked_piece: None,
            origins,
            follows,
            sought: None,
            hover: Hover::default(),
            blows: [0.0; 2],
            row: None,
            ringed: Default::default(),
            rows: None,
            tree_of: None,
            tree: None,
            about: None,
            piece: Some(None),
            named: None,
            films: false,
            was_open: false,
            slice: SliceTool::default(),
            fire: Fire::default(),
            archers: Archers::default(),
            folder,
            hangs: None,
        };
        own.sees(Wishes::default())?;
        Ok(own)
    }

    /// Show it as the user wants it from now on.
    pub fn sees(&mut self, wishes: Wishes) -> Result<(), String> {
        if self.wishes.filmed && !wishes.filmed {
            self.film.go_home();
        }
        let had = self.wishes.time();
        self.wishes = wishes;
        self.camera.is_parallel = !wishes.perspective;
        let time = wishes.time().unwrap_or(self.time);
        let jumps = time != self.time || had.is_some() != wishes.time().is_some();
        if time != self.time && self.day.as_ref().is_some_and(|own| own.knows(time)) {
            // A check, a show and a film have the hour at once, and so has a light of the user's.
            let is_checked =
                crate::told("--check").next().is_some() && crate::told("--glide").next().is_none();
            let glides = !is_checked && wishes.time().is_some() && had.is_some();
            let on = self.way.take().map(|own| own.0);
            let rested = self.running_sky.take();
            let day = self.day.as_ref().filter(|_| glides && !self.holds_sun());
            let mut way = day.and_then(|day| day.way([self.time, time], on, rested));
            let night = |day: Option<&Day>, time| Some(day?.at(time)?.hour.is_night);
            let before = night(self.day.as_ref(), self.time);
            if way.is_none() {
                self.makes_hour(time);
            } else if let Some(day) = &mut self.day {
                day.makes(time, false);
            }
            if way.as_ref().is_some_and(Way::begins_anew) {
                self.model.sky_begins();
            }
            // A day that runs has the same tables and noise in each step; only its night is another.
            let is_step = [self.time, time].iter().all(|own| matches!(own, Time::At(_)));
            if !is_step || night(self.day.as_ref(), time) != before {
                let (gl, finish) = (self.model.gl(), &mut self.finish);
                self.day.iter().for_each(|day| day.bring(gl, finish, time));
                way.iter_mut().for_each(|own| own.brings = true);
            }
            self.way = way.map(|own| (own, None));
            self.time = time;
        }
        if wishes.time().is_none() && self.way.take().is_some() {
            self.makes_hour(self.time);
            if let Some((day, own)) =
                self.day.as_ref().and_then(|day| Some((day, day.at(self.time)?)))
            {
                day.grades(self.model.gl(), &mut self.finish, own, None);
            }
        }
        if self.way.is_some() {
            return Ok(()); // `goes_to_hour` shows it with the next picture
        }
        let timed = self.day.as_ref().and_then(|own| own.at(time));
        // Only an hour that is there at once is another picture; under a slider that is being pulled
        // each picture would stand by its own shift (see `goes_to_hour`).
        if jumps && let Some(own) = &mut self.finish.over_time {
            own.forgets_before();
        }
        self.model.seen(&wishes, timed)?;
        self.sees_hand()
    }

    /// Show it with one more wish.
    pub fn takes_wish(&mut self, own: Sees) -> Result<(), String> {
        let mut wishes = self.wishes;
        wishes.take(own);
        self.sees(wishes)
    }

    /// Whether it moves also when nobody does anything.
    pub fn lives(&self) -> bool {
        let shimmers = || {
            let (projection, view) = self.camera.matrices();
            self.finish.shimmers(&self.model.light, &projection, &view)
        };
        !self.rests && (self.model.lives() || !self.wishes.is_plain() && shimmers())
    }

    /// Go on to that second; whether the camera or a show moves.
    pub fn step(&mut self, now: f64) -> Result<bool, String> {
        let to = (&mut self.particles, &mut self.flights);
        if let Some(name) = self.awaits.filter(|_| !self.battery.is_coming(to)) {
            self.says = Some(""); // it is here
            self.plays(name, now);
        }
        let dawns = self.goes_to_hour(now)?;
        self.model.ticks(now);
        // In slow motion all that moves by itself is as slow as the pieces.
        let pace = self.show.as_ref().map_or(1.0, |own| own.runs(own.gone(now)));
        let pace = if self.rests { 0.0 } else { pace * f64::from(self.wishes.pace) / 100.0 };
        self.model.pace = pace;
        if self.clouds.is_empty() {
            self.takes_wind();
        }
        let before = self.last.replace(now).unwrap_or(now);
        self.lived += pace * (now - before).max(0.0);
        let places = self.slice.is_on && self.slice.places;
        crate::window::PLACES.store(places, Ordering::Relaxed);
        let shoots = self.shoots(now);
        let burns = self.slice.step(now, self.fire.lasts()) || shoots;
        self.burns()?;
        clock::shows(self.lived);
        heard::shows(self.lived, pace);
        let (projection, view) = self.camera.matrices();
        let (toward, eye) = way_out(&projection, &view);
        let clicked = self.clicked_piece.map(|own| own.1.number);
        self.opening.lifts(&self.pieces.split, clicked, toward, eye);
        let turned = self.opening.step(now, (!self.rests, self.film.plays()), &mut self.camera)?;
        let is_open = !self.opening.is_home();
        let mut eye = self.camera.eye();
        self.battery.brings((&mut self.particles, &mut self.flights), false);
        let is_late = self.battery.is_late();
        let show = self.show.as_mut().filter(|own| !is_open && !(is_late && own.erupts()));
        if let Some(show) = show {
            show.waits_for(&self.film, now);
        }
        if let (Some(show), Some(collider)) = (&mut self.show, &mut self.collider)
            && collider.works()
        {
            match collider.go_on() {
                Some(film) => show.filmed_falls(film),
                None => show.holds(now),
            }
        }
        let is_held = self.steps_hand(now)?;
        let flight = self.show.as_ref().map(|show| (show as &dyn Plays, show.nears(now)));
        let scan = self.build_up.as_ref().and_then(|(own, began)| own.at((now - began).max(0.0)));
        if scan.is_none() {
            self.build_up = None;
        }
        self.model.scan = scan;
        let is_planned = self.model.goes_on_planned(now);
        let heard = self.model.sounds_planned(now);
        let site = self.stuff.as_mut().and_then(|own| own.site.as_mut());
        let is_dusty = site.is_some_and(|own| {
            own.comes_with(&heard);
            own.is_seen(now)
        });
        noises::tells(heard, |_| None);
        self.films = self.film.plays();
        self.film.lives(self.lived);
        let moves = self.film.step(&mut eye, flight, now)
            || self.build_up.is_some()
            || is_planned
            || is_held
            || is_dusty;
        let moves = moves || self.awaits.is_some();
        self.camera.follows(&eye);
        let moves = moves || !self.film.plays() && self.camera.narrows(now - before);
        self.looks_for_way();
        if let Some((place, _)) = self.camera.stands() {
            let (projection, view) = self.camera.matrices();
            heard::looks(place, way_out(&projection, &view).0.map(|own| -own), &projection);
        }
        if is_open && turned {
            let (poses, small) = (&self.opening.poses, &self.opening.small);
            self.model.shows_only(self.opening.alone().and_then(|own| own.thing));
            self.model.take(&self.pieces, poses, None, small, None)?;
            let moved = Moved { poses, thrown: small, ruins: None, floor: None };
            self.signs_now = Some(self.signs.moved(self.side, self.carried.now(&moved)));
            self.model.hold(self.lived, poses, small, None, &[]);
        } else if self.was_open && !is_open {
            self.model.shows_only(None);
            self.model.home();
            self.signs_now = None;
            self.model.hold(self.lived, &[], &[], None, &[]);
        }
        self.was_open = is_open;
        let mut razes = false;
        if self.show.is_some() || is_open {
            self.forgets_going();
        } else {
            razes = self.razes(before, now)?;
        }
        let show = match &mut self.show {
            Some(show) if !is_open => show,
            waits => {
                let waits = waits.is_some(); // until the model is closed
                if self.model.without != Some(Without::Moving) {
                    mark(&mut self.trace, "people and moving parts");
                    self.lives_on();
                    mark(&mut self.trace, "cloth");
                    self.flutters(now);
                }
                mark(&mut self.trace, "rubble comes to the card");
                let dusts = self.settles(now) | self.crumbles(now);
                let burns = self.explosions.goes_on() || burns;
                let glides = self.model.sun_glides(self.holds_sun(), now);
                return Ok(self.feels(now)
                    || moves
                    || razes
                    || turned
                    || waits
                    || burns
                    || dusts
                    || glides
                    || dawns);
            }
        };
        self.settles = None;
        if show.gone(now) >= show.seconds() {
            let whole = show.site().scene.whole;
            let ([x, _, z], size) = (whole.middle(), whole.diagonal());
            self.explosions.stands([x, whole.low[1], z], size, self.lived);
            self.ends();
            self.film.show_is_over();
        } else {
            // A show that shoots has waited for them; bringing them to the card now would hold a picture.
            if let Some(guns) = self.battery.now() {
                let row = show.guns(show.nears(now));
                guns.step(row.as_ref(), &show.flying(show.gone(now)), now);
                let wind = self.day.as_mut().and_then(|own| own.wind.as_mut());
                let ([x, z], strong) = wind.map_or(([0.0; 2], 0.0), |own| own.at(self.lived));
                guns.swings(now, [x * strong, z * strong]);
            }
            noises::tells(show.sounds(now), |from| self.battery.whose(from));
            heard::flies(show.in_the_air(now));
            heard::runs(show.slowed(), show.gone(now));
            let flies = show.airship(show.nears(now));
            if let Some(own) = &flies {
                self.battery.hums(own);
            }
            if let Some((airship, now)) = self.battery.airship().zip(flies) {
                airship.step(&now);
            }
            if let Some((volcano, own)) = self.battery.volcano().zip(show.volcano(now)) {
                volcano.step(own, now);
            }
            if let Some(played) = show.played(show.gone(now)) {
                self.explosions.step(show.explosions(), played, self.lived);
            }
            let mut standers = self.model.standers(self.lived);
            standers.extend(self.swings.standers());
            let gone = show.gone(now);
            let floor = show.at(gone, &standers, &mut self.poses);
            let mut thrown = std::mem::take(&mut show.thrown);
            let (runs, wind) = show.air(gone);
            let seconds = runs * (gone - std::mem::replace(&mut self.swung, gone)).max(0.0);
            self.swings.step(seconds, &self.poses, &wind, &mut thrown);
            drop(wind);
            show.thrown = thrown;
            heard::works(show.works(gone));
            self.model.in_show(show.lights(now));
            let sign = show.sign(now);
            if let Some((since, hard)) = sign {
                let whole = self.pieces.whole();
                first_sign::sways(&mut self.poses, &self.pieces.blocks, &whole, since, hard);
            }
            self.model.take(&self.pieces, &self.poses, Some(&show.ruins), &show.thrown, floor)?;
            let (poses, thrown) = (&self.poses[..], &show.thrown[..]);
            let moved = Moved { poses, thrown, ruins: Some(&show.ruins), floor };
            self.signs_now = Some(self.signs.moved(self.side, self.carried.now(&moved)));
            let stops = &show.floors.stops;
            self.model.hold(self.lived, &self.poses, &show.thrown, Some(&show.ruins), stops);
            if let (Some(raises), Some(stuff)) = (&mut self.raises, &mut self.stuff) {
                let seconds = raises.step(show, stuff, show.gone(now), &self.poses);
                if let Some((since, hard)) = sign {
                    raises.signs(since, hard);
                }
                self.debris.step(seconds, &raises.throws, show.gone_home(show.gone(now)));
                self.debris.bursts(&show.shatters(show.gone(now)), &self.poses);
                self.crumbled = Some(now);
                self.lies = raises.lies(show.gone_home(show.gone(now)));
                self.left_lying = 1.0;
                self.stones = raises.stones(stuff);
                let air = (self.camera.yaw, self.blows);
                self.clouds = raises.seen(stuff, &self.poses, air);
            }
        }
        self.feels(now);
        mark(&mut self.trace, "people and moving parts");
        self.lives_on();
        mark(&mut self.trace, "cloth");
        self.flutters(now);
        Ok(true)
    }

    /// What moves for itself is where it is now, turned to the wind, the sun or the time.
    fn lives_on(&mut self) {
        let wind = self.day.as_mut().and_then(|own| own.wind.as_mut());
        self.model.aims(wind.map(|own| own.at(self.lived).0), self.side);
        if let Some((place, angle)) = self.camera.stands() {
            self.model.looked_at(place, angle);
            let all = self.show.is_some() || self.was_open || self.films;
            self.model.leaves_small(place, angle, all);
        }
        self.model.live(self.lived);
        let alone = self.opening.alone().and_then(|own| own.thing);
        let wanted = [alone, self.chosen_place().and_then(|own| own.thing)];
        let room = |own: usize| Some((own, self.follows.room(own, self.model.stood())?));
        let rooms = wanted.into_iter().flatten().filter_map(room).collect();
        self.opening.follows(&self.pieces.split, rooms, &mut self.camera);
    }
}

#[cfg(test)]
mod tests {
    use super::corner_of;

    #[test]
    fn the_tiles_of_a_scene_begin_at_a_corner_of_what_is_built() {
        let odd = vec![[-2.5, -2.5], [2.5, -2.5], [2.5, 2.5], [-2.5, 2.5]];
        let slanted = vec![[-4.0, 0.0], [0.0, -4.0], [4.0, 0.0], [0.0, 4.0]];
        let all = [odd, slanted];
        assert_eq!(corner_of(all.iter(), 1.0), Some([-2.5, -2.5]));
        let beside = [vec![[4.5, 0.5], [7.5, 0.5], [7.5, 3.5], [4.5, 3.5]]];
        assert_eq!(corner_of(beside.iter(), -1.0), Some([-7.5, 0.5]));
        assert_eq!(corner_of(std::iter::empty(), 1.0), None);
    }
}
