//! The thread that draws. When nothing changes it sleeps; while something moves it draws one
//! picture for each refresh of the screen.
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use anno_crowd::boxes::Ends;
use anno_crowd::hologram::BuildUp;
use anno_crowd::motion::alone::Place as Alone;
use anno_crowd::motion::named::{Key, Opened as Named};
use anno_crowd::opening::plan::Plan;
use anno_effects::air::Air;
use anno_effects::film_camera::{Eye, FilmCamera, Playing, Plays};
use anno_effects::groups::Site;
use anno_effects::manner::{Manner, PLAIN};
use anno_effects::overlaps::{self, Overlaps};
use anno_effects::pace;
use anno_effects::pushed::Stander;
use anno_effects::shape::{Block, Pose, plus};
use anno_effects::shots::{ALONE, HOLOGRAMS, Shot};
use anno_effects::stone::{self, Stone};
use anno_effects::through;
use anno_effects::thud::Thud;
use anno_files::game::Which;
use anno_files::markers::Markers;
use anno_render::behind::Behind;
use anno_render::depth_blur::{self, DepthBlur};
use anno_render::dust_shade::{DustShade, Falls};
use anno_render::finish::{self, Finish};
use anno_render::gl::FRAMEBUFFER;
use anno_render::gl::FRAMEBUFFER_BINDING;
use anno_render::gl::Gl;
use anno_render::ground::{Floor, Ground, Outline};
use anno_render::hole::Hole;
use anno_render::over_time::OverTime;
use anno_render::particles::{Particles, Stands};
use anno_render::plain::Plain;
use anno_render::renderer::{Marks, Spot};
use anno_render::rings::{Flies, Rings};
use anno_render::scars::Lies;
use anno_render::shimmer_117;
use anno_render::trail::Trail;
use anno_sound::happens::What;

use crate::burn::crew::{Aim, Archers};
use crate::burn::fire::Fire;
use crate::burn::loose::Loose;
use crate::camera::{Camera, Matrix};
use crate::camera_shake::CameraShake;
use crate::card::{CARD, Card};
use crate::carried::{Carried, Moved};
use crate::choice::{Choice, Held, Part, Picked};
use crate::clock;
use crate::cloth::Blasts;
use crate::collider::Collider;
use crate::colors;
use crate::cuts::{self, Cuts};
use crate::daylight::{Day, Way};
use crate::debris::{Debris, Walls};
use crate::desk::tree::Listed;
use crate::desk::{CONTROL, SHIFT};
use crate::driver_log::DriverLog;
use crate::dusty::{Made, Raises, Seen, Stuff};
use crate::explosions::Explosions;
use crate::flung::Flights;
use crate::follows::Follows;
use crate::framing::Framing;
use crate::front::Front;
use crate::guns::Battery;
use crate::hand::Hand;
use crate::hanging::{Found, Hanging};
use crate::heard;
use crate::hover::{self, Hover};
use crate::ifo_lines::{self, Colored};
use crate::limit::{Finder, Next, Without};
use crate::living;
use crate::model::{Model, is_mirrored};
use crate::naming::beside::{self, Beside};
use crate::naming::clicked::{Click, Piece};
use crate::naming::rows::{self, Row, is_in, key_of};
use crate::next_scene::{self, About, Coming, Ready, Wanted};
use crate::noises;
use crate::opening::{Kept, Opened, Opening, Opens};
use crate::opening_times;
use crate::own_bits::OwnBits;
use crate::pace::{Late, Paced, VSync};
use crate::panes::Panes;
use crate::pieces::Pieces;
use crate::planned;
use crate::pulling::{Pulling, ground_at};
use crate::same_piece::{Mark, NOT_HERE, Origins};
use crate::saved;
use crate::settles::Settles;
use crate::show::{self, Show};
use crate::shown::Shown;
use crate::signs::Signs;
use crate::slice_tool::{self, SliceTool, Slices};
use crate::slicing::{Cut, Shape};
use crate::speed::{self, Speed};
use crate::stand_in;
use crate::surprise::Surprises;
use crate::swaying::{Blower, Gale};
use crate::swings::Swings;
use crate::system::GetAsyncKeyState;
use crate::thrown::Thrown;
use crate::trace::{self, Trace, mark};
use crate::ways_in::{NO_ROOM, WaysIn};
use crate::window::{Place, double_click, size_of_inside};
use crate::wishes::{Sees, Time, Wishes};
use crate::{Button, Event, Told};

/// Pictures a second when it is moved one by one (TIMELINE_FPS in app/mesh_viewer.py).
/// A click this soon after one on a name belongs to that one.
/// OURS: so many pictures a scene that stands still is drawn, until no more edge changes.
const SETTLES: u32 = 64;
const DOUBLE: Duration = Duration::from_millis(500);
const NO_BLAST: &str = "This show needs an explosion of the game, and its files cannot be read.";
const NOTHING_GOES: &str = "This object has no part that such a show could move.";
const PUSH_IT: &str = "Shift+drag pushes a piece aside · Esc puts this one back";
const NEAR: i32 = 2; // pixels: a second click so near is a double click
/// The buttons of the mouse, as GetAsyncKeyState knows them.
const BUTTONS: [i32; 3] = [1, 2, 4];
const HIDDEN: &str = "Hidden. Alt+H brings everything back.";
const LONGEST_FELT: f64 = 0.05; // seconds: a slow picture does not make the bump jump
pub const HOME: u32 = b'F' as u32; // the key for the camera as it was at first
pub const HOME_KEY: u32 = 0x24; // the key Home does the same
pub const GROUND: [f32; 3] = [0.105, 0.121, 0.145]; // the colour behind all

/// How the user saw an object when it was built anew.
struct Before {
    eye: Eye,
    radius: f64,
    /// None: another animation, which begins anew.
    lived: Option<f64>,
    /// What moves for itself stood still.
    rests: bool,
    held: Held,
    marks: Same,
}

/// What was open alone and what was clicked, for the next view of the same object.
#[derive(Clone, Default)]
struct Same {
    alone: Option<Mark>,
    clicked: Option<Mark>,
}

/// What is alone, what was clicked and which row was chosen.
type Holds = (Option<Alone>, Option<(Key, Click)>, Option<Alone>);

/// What goes on for a while is heard, as loud as that: told with every picture.
fn goes_on(what: What, place: [f64; 3], loud: f64) {
    heard::is_beside(heard::Beside { whose: None, what, place, loud, when: Instant::now() });
}

/// What to say while the game's own weapon for the show with that *name* is still read; None: it
/// needs none.
fn comes(name: &str) -> Option<&'static str> {
    match name {
        pace::SHELLED | pace::FIRE => Some("The gun is on its way…"),
        pace::BOMBED => Some("The airship is on its way…"),
        pace::ERUPTS => Some("The volcano is on its way…"),
        _ => None,
    }
}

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

/// The camera with that *yaw* before the model, as it is seen when it opens.
pub fn first_look(block: &Block, yaw: f64) -> Camera {
    let mut camera = Camera::new(block.middle(), 0.5 * block.diagonal());
    camera.yaw = yaw;
    camera
}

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
    /// The way of Anno 1800 to that hour, the second it began, and the hour that it has come to.
    way: Option<(Way, Option<f64>, Option<f64>)>,
    /// The clock of what moves for itself, and the second of the last picture.
    lived: f64,
    last: Option<f64>,
    /// What moves for itself stands still.
    rests: bool,
    /// The ground that the building takes.
    plot: Vec<Outline>,
    /// The height of the ground that the user moved.
    ground: f64,
    /// The lines of its .ifo, when they are wanted.
    markers: Vec<Colored>,
    /// The object of a scene that the user pulls.
    pulling: Option<Pulling>,
    /// The hand on a part of the open model.
    hand: Option<Hand>,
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
    about: Option<((Option<(Key, Click)>, Option<Alone>), Option<Alone>, u32, usize)>,
    /// The rows of the parts tree, what they were told of, and what the window does not know yet.
    rows: Option<Arc<Vec<Row>>>,
    tree_of: Option<(usize, u32, [Option<Alone>; 2], u32, usize)>,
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
    /// It lost that share of its hit points.
    #[cfg(test)]
    pub fn hurts(&mut self, lost: f64) {
        self.model.wear = lost;
    }

    #[cfg(test)]
    pub fn tries_all(&self) -> (usize, Vec<String>) {
        self.model.tries_all()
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
        let plot = std::mem::take(&mut model.plot);
        let ground = model.plays.picks.height();
        let side = if model.which.is_some_and(is_mirrored) { -1.0 } else { 1.0 };
        let ifo = Arc::clone(&model.plays.markers);
        let signs = Arc::clone(&model.plays.signs);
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
        let (camera, mut day) = (first_look(&framed, front), model.day.take());
        let whole = choice.whole(&camera);
        // Of no game: neither gives way.
        let shaken = (model.which == Some(Which::Anno117))
            .then(|| CameraShake::new(model.shakes.unwrap_or_default()));
        let thud = (model.which == Some(Which::Anno1800)).then(Thud::new);
        let opening = Opening::new(&pieces.split, &camera, &model.path);
        let (which, chosen) = (model.which, model.samples.clone());
        let over_time = model.over_time.take();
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
            lived,
            last: None,
            rests: false,
            plot,
            ground,
            markers,
            pulling: None,
            hand: None,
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
        let timed = self.day.as_ref().and_then(|own| own.at(time));
        if time != self.time
            && timed.is_some()
            && let Some(day) = &self.day
        {
            day.bring(self.model.gl(), &mut self.finish, time);
            // A check, a show and a film have the hour at once, and so has a light of the user's.
            let is_checked =
                crate::told("--check").next().is_some() && crate::told("--glide").next().is_none();
            let glides = !is_checked && wishes.time().is_some() && had.is_some();
            let on = self.way.as_ref().and_then(|own| Some((&own.0, own.2?)));
            let way = Some(()).filter(|_| glides && !self.holds_sun());
            let way = way.and_then(|()| day.way([self.time, time], on));
            let on = on.map(|own| own.1);
            if way.is_some() {
                self.model.sky_begins();
            }
            self.way = way.map(|own| (own, None, on));
            self.time = time;
        }
        if wishes.time().is_none() && self.way.take().is_some() {
            if let Some((day, own)) =
                self.day.as_ref().and_then(|day| Some((day, day.at(self.time)?)))
            {
                day.grades(self.model.gl(), &mut self.finish, own, None);
            }
        }
        if self.way.is_some() {
            return Ok(()); // `goes_to_hour` shows it with the next picture
        }
        // Only an hour that is there at once is another picture; under a slider that is being pulled
        // each picture would stand by its own shift (see `goes_to_hour`).
        if jumps && let Some(own) = &mut self.finish.over_time {
            own.forgets_before();
        }
        self.model.seen(&wishes, timed)
    }

    /// Show it with one more wish.
    pub fn takes_wish(&mut self, own: Sees) -> Result<(), String> {
        let mut wishes = self.wishes;
        wishes.take(own);
        self.sees(wishes)
    }

    /// Whether the light is still on its way to the hour that was picked.
    pub fn glides(&self) -> bool {
        self.way.is_some()
    }

    /// Go on to the hour that the user picked, as both games do; whether the light is another one.
    fn goes_to_hour(&mut self, now: f64) -> Result<bool, String> {
        let (Some((way, begun, on)), Some(day)) = (&mut self.way, &self.day) else {
            return Ok(false);
        };
        let gone = now - *begun.get_or_insert(now);
        let found = if self.show.is_some() { None } else { day.on(way, gone) };
        if let Some((mut timed, hour)) = found {
            *on = Some(hour);
            timed.comes.take().into_iter().for_each(|own| self.model.sky_comes(own));
            day.grades(self.model.gl(), &mut self.finish, &timed, Some((way, gone)));
            self.model.seen(&self.wishes, Some(&timed))?;
        } else {
            self.way = None;
            let timed = day.at(self.time);
            if let Some(own) = timed {
                day.grades(self.model.gl(), &mut self.finish, own, None);
            }
            self.model.seen(&self.wishes, timed)?;
        }
        // The pictures before stay, as in the game: csSMAAFilter holds their colours to those of
        // now. Without them each picture would stand by its own shift, and the whole would tremble.
        Ok(true)
    }

    /// Do what the user wants; whether the picture is another one then.
    pub fn takes(&mut self, event: Event) -> bool {
        if matches!(event, Event::Key(HOME | HOME_KEY)) {
            self.film.leave(&mut self.camera.eye());
            let (size, is_parallel) = (self.camera.size, self.camera.is_parallel);
            self.camera = first_look(&self.framed, self.front);
            (self.camera.size, self.camera.is_parallel) = (size, is_parallel);
            self.frames();
            return true;
        }
        let mut changed = self.camera.takes(event);
        if matches!(event, Event::Size { .. }) && self.camera.is_framed() {
            self.frames();
        }
        if std::mem::take(&mut self.camera.lost) {
            self.says = Some("Press F to bring the object back");
            changed = true;
        }
        if let Some((button, x, y)) = self.camera.clicked.take()
            && button != Button::Middle
        {
            let at = [x, y];
            if button == Button::Right || !self.is_taken(at) {
                self.clicks(button, at);
            }
            changed = true;
        }
        changed
    }

    /// Whether a click with the left button there does something else than choose a part: that
    /// on a name, that which places the hole, and the second of a double click (`_release` and
    /// `_press_more` in app/mesh_viewer.py).
    fn is_taken(&mut self, at: [i32; 2]) -> bool {
        if self.clicks_name(at) {
            return true;
        }
        let number = self.counts(at);
        // The third and all after it would close and open again what the second one opened.
        let is_open = self.opening.listed().is_some() && self.show.is_none();
        number > 2 && is_open
            || self.places_hole(at, number == 2)
            || number == 2 && self.opens_alone(at)
    }

    /// The how manieth click of a quick series at one place that one is.
    fn counts(&mut self, at: [i32; 2]) -> u32 {
        let is_near = |own: [i32; 2]| (0..2).all(|axis| (own[axis] - at[axis]).abs() <= NEAR);
        let last = self.clicked.take().filter(|&(then, own, _)| {
            is_near(own) && then.elapsed().as_millis() <= u128::from(double_click())
        });
        let number = last.map_or(1, |own| own.2 + 1);
        self.clicked = Some((Instant::now(), at, number));
        number
    }

    /// Whether the click says where the hole is, instead of choosing a part. *is_second*: of a
    /// double click, whose first one may have said it.
    fn places_hole(&mut self, at: [i32; 2], is_second: bool) -> bool {
        if std::mem::take(&mut self.has_placed) && is_second {
            return true;
        }
        let with_ctrl = unsafe { GetAsyncKeyState(CONTROL) } < 0;
        if !self.slice.takes_click(with_ctrl) {
            return false;
        }
        let Some(place) = self.place_at(at) else {
            self.says = Some(slice_tool::MISSED);
            return true;
        };
        self.has_placed = true;
        self.slice.opens_at(place);
        self.archers.dismiss();
        if unsafe { GetAsyncKeyState(SHIFT) } < 0 {
            self.calls_archers();
        }
        true
    }

    fn ground_at(&self, at: [i32; 2]) -> Option<[f64; 2]> {
        let (projection, view) = self.camera.matrices();
        ground_at((&projection, &view), self.camera.size, at)
    }

    /// The user takes the part of the open model there, or the object of the scene; whether there
    /// is one.
    fn pulls(&mut self, at: [i32; 2]) -> bool {
        if self.grabs(at) {
            return true;
        }
        let (projection, view) = self.camera.matrices();
        let spot = Spot { size: self.camera.size.map(|own| own as i32), at };
        let found = self.model.pick(&mut self.marks, (&projection, &view), spot).ok().flatten();
        let stand = found.and_then(|own| self.choice.stand(own));
        let own = stand.zip(self.ground_at(at));
        self.pulling =
            own.and_then(|(own, from)| Pulling::new(own, from, self.choice.corners_of(own)));
        self.pulling.is_some()
    }

    fn grabs(&mut self, at: [i32; 2]) -> bool {
        if self.show.is_some() {
            return false;
        }
        let (projection, view) = self.camera.matrices();
        let spot = Spot { size: self.camera.size.map(|own| own as i32), at };
        let place = self.model.place(&mut self.marks, (&projection, &view), spot);
        let number = self.marks.piece.checked_sub(1);
        let split = &self.pieces.split;
        // Beside the model it takes the piece that was taken out.
        let taken_out = || {
            let number = self.opening.lifted()?;
            let room = self.box_of(number)?;
            Some((std::array::from_fn(|axis| 0.5 * (room[axis] + room[axis + 3])), number))
        };
        let found = place.ok().flatten().zip(number).or_else(taken_out);
        self.hand = found.and_then(|(point, number)| {
            let pieces = self.opening.held(split, number);
            // A small thing that was clicked goes without the piece that it is on.
            let is_thing =
                |own: &(Key, Click)| own.1.number == number && number >= split.boxes.len();
            let is_alone = !pieces.is_empty() && self.clicked_piece.as_ref().is_some_and(is_thing);
            let pieces = if is_alone { vec![number] } else { pieces };
            (!pieces.is_empty()).then(|| Hand::new(pieces, point, at))
        });
        self.hand.is_some()
    }

    /// The box of a piece or a small thing of the open model where it is now.
    fn box_of(&self, number: usize) -> Option<Ends> {
        let split = &self.pieces.split;
        let (opened, _) = self.opening.named(split)?;
        let Some(home) = split.boxes.get(number) else { return opened.thing_box(number) };
        let way = opened.motion.offsets.get(number)?;
        Some(std::array::from_fn(|at| home[at] + way[at % 3]))
    }

    /// Whether *event* belongs to the hand on a part of the open model.
    fn is_held(&mut self, event: Event) -> bool {
        let Some(hand) = &mut self.hand else { return false };
        match event {
            Event::Move { x, y } => {
                let (projection, view) = self.camera.matrices();
                let way = hand.goes([x, y], (&projection, &view), self.camera.size[1]);
                self.opening.pulls(&hand.pieces, way);
            }
            Event::Release(Button::Left) => {
                if let Some(speed) = hand.throws() {
                    self.opening.pushes(&hand.pieces, speed);
                }
                self.hand = None;
            }
            _ => return false,
        }
        true
    }

    /// Whether *event* belongs to the object that is pulled, and which one went how far then.
    fn pulled(&mut self, event: Event) -> (bool, Option<(usize, [f64; 2])>) {
        if self.is_held(event) {
            return (true, None);
        }
        match event {
            Event::Move { x, y } if self.pulling.is_some() => {
                let to = self.ground_at([x, y]);
                if let (Some(own), Some(to)) = (&mut self.pulling, to) {
                    own.goes(to);
                }
                (true, None)
            }
            Event::Release(Button::Left) => match self.pulling.take() {
                Some(own) => (true, own.ended().map(|way| (own.stand, way))),
                None => (false, None),
            },
            _ => (false, None),
        }
    }

    /// Go on as the one before it was *seen*. *is_wider*: but with all of it in the picture.
    fn goes_on(&mut self, seen: &Before, is_wider: bool) {
        self.lived = seen.lived.unwrap_or(self.lived);
        self.rests = seen.rests;
        if is_wider {
            (self.camera.yaw, self.camera.pitch) = (seen.eye.yaw, seen.eye.pitch);
            self.whole = self.choice.whole(&self.camera);
            self.frames();
        } else {
            self.camera.follows(&seen.eye);
            self.camera.radius = seen.radius;
            if !seen.eye.framed {
                self.camera.moves();
            }
        }
        if self.choice.takes_back(&seen.held) {
            self.model.hides(&self.choice.hidden);
            self.told = Some(self.choice.told(None));
        }
    }

    /// The second of a double click was there. True: one part is open alone now, or all are again.
    fn opens_alone(&mut self, at: [i32; 2]) -> bool {
        if self.show.is_some() {
            return false;
        }
        let (projection, view) = self.camera.matrices();
        let spot = Spot { size: self.camera.size.map(|own| own as i32), at };
        let Ok(found) = self.model.pick(&mut self.marks, (&projection, &view), spot) else {
            return false;
        };
        let before = self.opening.alone();
        let number = found.and_then(|_| self.marks.piece.checked_sub(1)); // they count from 1
        self.hint = self.opens(Opens::Alone(number));
        let is_other = self.opening.alone() != before;
        if is_other {
            self.choice.clicks(None);
            self.told = Some(self.choice.told(None));
        }
        is_other
    }

    /// Whether the click was on the name of a part, which is then open alone. The second one of a
    /// double click would go back out of what the first one opened.
    fn clicks_name(&mut self, at: [i32; 2]) -> bool {
        let Some(key) = self.names.at(at) else { return false };
        let is_second = self.named.is_some_and(|then| then.elapsed() < DOUBLE);
        if !is_second {
            self.named = Some(Instant::now());
            self.hint = self.opens(Opens::Named(key));
            self.choice.clicks(None);
            self.told = Some(self.choice.told(None));
        }
        true
    }

    /// How far a piece or small thing is from its place.
    fn way_of(&self, number: usize) -> Option<[f64; 3]> {
        let split = &self.pieces.split;
        let (opened, _) = self.opening.named(split)?;
        if number < split.boxes.len() {
            return opened.motion.offsets.get(number).copied();
        }
        let (now, home) = (opened.thing_box(number)?, opened.motion.room_of(split, number)?);
        Some([0, 1, 2].map(|at| now[at] - home[at]))
    }

    /// Tell the window what the card is about when that is something else now.
    fn tells_piece(&mut self) {
        let Some((opened, plan)) = self.opening.named(&self.pieces.split) else {
            (self.clicked_piece, self.row) = (None, None);
            self.names.marked = None;
            if self.about.take().is_some() {
                self.piece = Some(None);
            }
            return;
        };
        if self.choice.chosen.is_none() {
            (self.clicked_piece, self.row) = (None, None);
            self.names.marked = None;
        }
        let plan_at = Rc::as_ptr(plan) as usize;
        let own = ((self.clicked_piece, self.row), opened.alone.now, self.names.changes(), plan_at);
        if self.about != Some(own) {
            let had = self.about.replace(own);
            let piece = self.names.piece(&opened, plan, self.clicked_piece, self.row);
            if piece.is_some() || had.is_some_and(|own| own.0 != (None, None) || own.1.is_some()) {
                self.piece = Some(piece.map(Box::new));
            }
        }
    }

    fn holds(&self) -> Holds {
        (self.opening.alone(), self.clicked_piece, self.row)
    }

    /// What is open alone and what was clicked, for the next view of the same object.
    fn marks_same(&self) -> Same {
        if let Some((own, _)) = self.sought.as_ref().filter(|own| own.1 == self.holds()) {
            return own.clone();
        }
        let Some((plan, _)) = self.opening.listed() else { return Same::default() };
        let mark = |own, at, of| self.origins.mark(&self.pieces.split, plan, own, at, of);
        let point = self.clicked_piece.and_then(|own| own.1.point);
        let material = self.clicked_piece.map(|own| own.1.material);
        Same {
            alone: self.opening.alone().and_then(|own| mark(own, None, None)),
            clicked: self.chosen_place().and_then(|own| mark(own, point, material)),
        }
    }

    /// Open as it was *kept*, with the same alone and the same clicked.
    fn holds_again(&mut self, kept: Kept, same: Same) {
        let (split, yaw) = (&self.pieces.split, self.camera.yaw);
        let find = |plan: &Plan, own: &Option<Mark>| {
            own.as_ref().and_then(|own| self.origins.find(split, plan, own))
        };
        self.opening.takes_back(split, yaw, kept, |plan| Some(find(plan, &same.alone)?.0));
        if same.alone.is_none() && same.clicked.is_none() {
            return;
        }
        let Some((plan, _)) = self.opening.listed() else { return };
        let found = find(plan, &same.clicked);
        let is_gone = (same.alone.is_some() && self.opening.alone().is_none())
            || (same.clicked.is_some() && found.is_none());
        if let Some(mark) = &same.clicked {
            let place = found.map(|own| own.0);
            // Of the same name as there, if that is on it.
            let named = self.choice.chosen;
            let material = place.and_then(|own| {
                let all = self.names.materials_in(split, plan, own);
                named.filter(|own| all.contains(own)).or(all.first().copied())
            });
            match (found, material, mark.point) {
                (Some((own, number)), Some(material), Some(_)) => {
                    let key = (own.part, own.unit);
                    let click = Click { number, material, point: mark.point };
                    self.clicked_piece = Some((key, click));
                    self.names.marked = Some(key);
                }
                (Some((own, _)), Some(_), None) => {
                    self.row = Some(own);
                    self.names.marked = Some((own.part, own.unit));
                }
                _ => {}
            }
            self.choice.chosen = material;
            self.told = Some(self.choice.told(None));
        }
        if is_gone {
            self.says = Some(NOT_HERE);
        }
        self.sought = Some((same, self.holds()));
    }

    /// What the user has chosen, as the parts tree has it; None: nothing, or what is alone.
    fn chosen_place(&self) -> Option<Alone> {
        let (split, (plan, _)) = (&self.pieces.split, self.opening.listed()?);
        if self.row.is_some() {
            return self.row;
        }
        let ((part, unit), own) = self.clicked_piece?;
        let afloat = || self.opening.named(split)?.0.motion.afloat(split, own.number);
        let is_piece = own.number < split.boxes.len();
        let number = if is_piece { afloat() } else { Some(own.number) };
        let whole = Alone { part, unit, piece: None, thing: None };
        number.map_or(Some(whole), |own| key_of(split, plan, own))
    }

    /// The pieces and small things of what is chosen in the open model; none: it is not open.
    fn chosen_numbers(&self) -> Vec<usize> {
        let Some((own, (plan, _))) = self.chosen_place().zip(self.opening.listed()) else {
            return Vec::new();
        };
        let mut found = rows::numbers(plan, own);
        let split = &self.pieces.split;
        let pieces: HashSet<usize> = found.iter().copied().collect();
        // What stands on the pieces goes with them.
        let on = split.things.iter().enumerate().filter(|own| pieces.contains(&own.1.piece));
        found.extend(on.map(|own| split.boxes.len() + own.0));
        found
    }

    /// Tell the window what the parts tree shows when that is something else now.
    fn tells_tree(&mut self) {
        let chosen = self.chosen_place();
        let split = &self.pieces.split;
        let Some((plan, off)) = self.opening.listed().filter(|_| self.wishes.tree) else {
            if self.tree_of.take().is_some() {
                (self.rows, self.tree) = (None, Some(None));
            }
            return;
        };
        let (alone, at) = (self.opening.alone(), Rc::as_ptr(plan) as usize);
        let chosen = chosen.or(alone);
        let own = (at, self.names.changes(), [chosen, alone], self.opening.hides, off);
        if self.tree_of == Some(own) {
            return;
        }
        let is_same = self.tree_of.is_some_and(|had| (had.0, had.1) == (own.0, own.1));
        let rows = match self.rows.take().filter(|_| is_same) {
            Some(rows) => rows,
            None => Arc::new(self.names.rows(split, plan)),
        };
        // Asking for the rows may have told of new names.
        self.tree_of = Some((at, self.names.changes(), own.2, own.3, own.4));
        let hidden = rows.iter().map(|own| self.opening.is_hidden(split, own.key)).collect();
        self.rows = Some(rows.clone());
        self.tree = Some(Some(Box::new(Listed { rows, plan: at, chosen, alone, hidden })));
    }

    /// The user chose that row of the parts tree: like a click on all of it. Where something else
    /// is open alone, this is instead.
    pub fn chooses(&mut self, own: Alone) -> Option<String> {
        if self.opening.alone().is_some_and(|alone| !is_in(own, alone)) {
            return self.opens(Opens::Place(own));
        }
        let (plan, _) = self.opening.listed()?;
        let material = self.names.material_in(&self.pieces.split, plan, own)?;
        (self.row, self.clicked_piece) = (Some(own), None);
        self.names.marked = Some((own.part, own.unit));
        self.choice.chosen = Some(material);
        self.told = Some(self.choice.told(None));
        None
    }

    /// Hide exactly what was clicked in the open model, or see only that; false: there is no such
    /// thing (app/exploded_focus.py).
    fn does_opened(&mut self, part: Part) -> bool {
        if part == Part::All {
            self.opens(Opens::Unhides);
            return false; // the materials come back too
        }
        let Some(own) = self.chosen_place() else { return false };
        match part {
            Part::Hide => {
                self.opens(Opens::Hides(own, true));
                self.lets_go(); // it is not there to be clicked any more (hide_clicked)
                self.says = Some(HIDDEN);
            }
            Part::Alone => self.hint = self.opens(Opens::Place(own)),
            Part::Zoom => return self.goes_to(own),
            Part::All => return false,
        }
        self.told = Some(self.choice.told(None));
        true
    }

    /// The camera goes to that place of the open model.
    fn goes_to(&mut self, own: Alone) -> bool {
        let opened = self.opening.named(&self.pieces.split);
        let Some(room) = opened.and_then(|opened| self.box_around(&opened.0, own)) else {
            return false;
        };
        let corners: [[f32; 3]; 8] = std::array::from_fn(|corner| {
            [0, 1, 2].map(|axis| room[if corner >> axis & 1 == 0 { axis } else { axis + 3 }] as f32)
        });
        let framing = Framing::new(corners.iter(), [self.camera.yaw, self.camera.pitch]);
        let Some(framing) = framing else { return false };
        self.film.leave(&mut self.camera.eye());
        self.opening.looks_elsewhere();
        framing.fills(&mut self.camera);
        self.camera.moves();
        true
    }

    /// The names of the open model for the next picture; whether they are still on their way.
    pub fn names(&mut self, now: f64) -> bool {
        self.tells_piece();
        self.tells_tree();
        let is_wanted = self.wishes.names && self.show.is_none() && !self.films;
        let room = if is_wanted { self.names.room() } else { [self.names.room()[0], 0.0] };
        let mut moves = self.opening.makes_room(room, now, &mut self.camera);
        let clicked = self.clicked_piece.map(|own| (own.1.number, Some(own.1.material)));
        let clicked = clicked.filter(|own| own.0 >= self.pieces.split.boxes.len());
        let under = self.hover.over.and_then(|own| own.thing).map(|own| (own, self.hover.material));
        self.names.small = under.into_iter().chain(clicked).collect();
        self.names.small.dedup_by_key(|own| own.0);
        let is_wanted = is_wanted && self.model.without != Some(Without::Names);
        let cut = self.cut();
        match self.opening.named(&self.pieces.split).filter(|_| is_wanted) {
            Some((opened, plan)) => {
                let camera = self.camera.matrices();
                let place = (self.camera.size, now);
                self.names.arranges(&opened, plan, camera, place, cut.as_ref());
                moves |= self.names.moves;
            }
            None => self.names.leaves(),
        }
        moves
    }

    /// Let the camera see all of the model.
    fn frames(&mut self) {
        if self.whole.as_ref().is_some_and(|own| own.fills(&mut self.camera)) {
            self.opening.framed(&mut self.camera);
        }
    }

    /// The user clicked there: a part is chosen, or none any more.
    fn clicks(&mut self, button: Button, at: [i32; 2]) {
        let (projection, view) = self.camera.matrices();
        let spot = Spot { size: self.camera.size.map(|own| own as i32), at };
        match self.model.pick(&mut self.marks, (&projection, &view), spot) {
            Ok(found) => {
                let number = found.and_then(|_| self.marks.piece.checked_sub(1));
                let key = number.and_then(|own| self.opening.key_of(&self.pieces.split, own));
                if self.is_again(found, key.zip(number)) {
                    self.choice.chosen = None;
                } else {
                    self.choice.chosen = found;
                }
                let material = self.choice.chosen; // none, if it was clicked twice
                let number = number.filter(|_| material.is_some());
                let key = key.filter(|_| material.is_some());
                let split = &self.pieces.split;
                let is_afloat = |own| self.opening.named(split)?.0.motion.afloat(split, own);
                if number.and_then(is_afloat).is_some() {
                    self.says = Some(PUSH_IT);
                }
                self.names.marked = key;
                self.row = None;
                if key.is_some() {
                    self.names.clues.stands(&self.model.stand(self.lived));
                }
                self.clicked_piece = key.zip(number.zip(material)).map(|(key, own)| {
                    let number = own.0;
                    let place = self.model.place(&mut self.marks, (&projection, &view), spot);
                    let point = place.ok().flatten().zip(self.way_of(number));
                    let point = point.map(|(own, way)| [0, 1, 2].map(|at| own[at] - way[at]));
                    (key, Click { number, material: own.1, point })
                });
            }
            Err(why) => crate::journal::tells(&format!("nothing can be clicked: {why}")),
        }
        self.told = Some(self.choice.told((button == Button::Right).then_some(at)));
    }

    /// Whether the click on the material *found* lets go of what was clicked before. In the open
    /// model, where it was on *own*, the same material on another piece is another thing; and all
    /// of a small thing is one, and so is a wall in the air (`clicked` in app/exploded_tool.py).
    fn is_again(&self, found: Option<usize>, own: Option<(Key, usize)>) -> bool {
        let is_same = found == self.choice.chosen;
        let split = &self.pieces.split;
        let one = |(key, number): (Key, usize)| {
            let afloat = || self.opening.named(split)?.0.motion.afloat(split, number);
            (key, if number < split.boxes.len() { afloat() } else { Some(number) })
        };
        let Some(now) = own.map(one) else { return is_same };
        let before = self.clicked_piece.map(|own| one((own.0, own.1.number)));
        before == Some(now) && (is_same || now.1.is_some())
    }

    /// What is under the mouse in the open model, if anything there can be pointed at: the name of
    /// a part; Some(None): what is drawn there is not looked up yet.
    fn hovers(&mut self, event: Event) -> bool {
        let is_open = self.points_at_things();
        let names = &self.names;
        let named = |at| {
            let is_held = BUTTONS.iter().any(|&own| unsafe { GetAsyncKeyState(own) } < 0);
            let whole = |(part, unit)| Alone { part, unit, piece: None, thing: None };
            (is_open && !is_held).then(|| names.at(at).map(whole))
        };
        let changed = self.hover.takes(event, named);
        changed && self.marks_under()
    }

    /// The model is open and its names are wanted, and no film or show plays.
    fn points_at_things(&self) -> bool {
        let is_open = self.opening.named(&self.pieces.split).is_some();
        is_open && self.wishes.names && self.show.is_none() && !self.films
    }

    /// The mouse is over that row of the parts tree.
    fn under(&mut self, own: Option<Alone>) -> bool {
        let own = own.filter(|_| self.points_at_things());
        self.hover.points_at(own) && self.marks_under()
    }

    fn marks_under(&mut self) -> bool {
        self.names.under = self.hover.over.map(|own| (own.part, own.unit));
        true
    }

    /// Look at what is drawn where the mouse rests, once it does.
    fn looks_under(&mut self) -> bool {
        let Some(at) = self.hover.looks().filter(|_| self.points_at_things()) else {
            return false;
        };
        let (projection, view) = self.camera.matrices();
        let spot = Spot { size: self.camera.size.map(|own| own as i32), at };
        let found = self.model.pick(&mut self.marks, (&projection, &view), spot).ok().flatten();
        let number = found.and_then(|_| self.marks.piece.checked_sub(1));
        let split = &self.pieces.split;
        let own = number.and_then(|number| {
            let (part, unit) = self.opening.key_of(split, number)?;
            let thing = (number >= split.boxes.len()).then_some(number);
            Some(Alone { part, unit, piece: None, thing })
        });
        let changed = self.hover.points_at(own);
        self.hover.material = found;
        changed && self.marks_under()
    }

    /// The frames around what was clicked in the open model and what the mouse is over.
    fn frames_around(&self) -> Vec<Colored> {
        let split = &self.pieces.split;
        let Some((opened, _)) = self.opening.named(split).filter(|_| self.points_at_things())
        else {
            return Vec::new();
        };
        let around = |own: Alone| self.box_around(&opened, own).map(hover::edges);
        // One piece that is open alone stands out by itself.
        let is_out = self.opening.alone().is_some_and(|own| own.piece.is_some());
        let clicked = self.chosen_place().filter(|_| !is_out);
        let framed = |own: Option<Alone>, color| Some((color, own.and_then(around)?));
        let own = [framed(clicked, slice_tool::GUIDE), framed(self.hover.over, hover::COLOR)];
        own.into_iter().flatten().collect()
    }

    /// The box around that place of the open model as it is now.
    fn box_around(&self, opened: &Named, own: Alone) -> Option<Ends> {
        match own.thing.or(own.piece) {
            Some(number) => self.box_of(number),
            None => opened.box_of((own.part, own.unit), &opened.motion.offsets),
        }
    }

    /// The place on the whole model at that point of the picture.
    fn place_at(&mut self, at: [i32; 2]) -> Option<[f64; 3]> {
        let (projection, view) = self.camera.matrices();
        let spot = Spot { size: self.camera.size.map(|own| own as i32), at };
        let found = self.model.place_uncut(&mut self.marks, (&projection, &view), spot);
        found.map_err(|why| crate::journal::tells(&format!("no place is found: {why}"))).ok()?
    }

    /// The place on the model nearest to the middle of the picture: under the cloth of a tent,
    /// say, there is nothing in the middle itself.
    fn near_middle(&mut self) -> Option<[f64; 3]> {
        let [wide, high] = self.camera.size;
        slice_tool::around_middle()
            .find_map(|[x, y]| self.place_at([(wide * x) as i32, (high * y) as i32]))
    }

    /// What the user does with the slicing plane or the round hole.
    pub fn slices(&mut self, own: Slices) {
        let (_, view) = self.camera.matrices();
        let begins =
            matches!(own, Slices::With(with) if with.is_hole()) && !self.slice.with.is_hole();
        let place = if begins { self.near_middle() } else { None };
        let middle = place.unwrap_or_else(|| self.block.middle());
        self.slice.takes(own, [view[2], view[6], view[10]], || middle);
        if matches!(own, Slices::With(_)) {
            self.archers.dismiss();
        }
    }

    /// Let archers light the burning hole: it opens when their first arrow hits.
    pub fn calls_archers(&mut self) {
        if let (true, Cut::Hole { centre, .. }) = (self.slice.burns(), self.slice.cut) {
            self.archers.call(centre, self.folder.as_ref());
            self.slice.holds(self.archers.waits());
        }
    }

    /// Let the archers go on; whether the picture has to because of them.
    fn shoots(&mut self, now: f64) -> bool {
        let hole = self.slice.cut.shape(self.block.low, self.block.high, 1.0);
        match hole.and_then(|own| own.burning()).filter(|_| self.slice.burns()) {
            Some(hole) if self.archers.is_busy() => {
                let poses = match &self.show {
                    Some(_) => Some(&self.poses),
                    None => (!self.opening.is_home()).then_some(&self.opening.poses),
                };
                let ways = || poses.map(|all| all.iter().map(|own| own.way).collect());
                let solid = || self.model.solid(self.lived, ways());
                let aim = Aim { block: self.block, hole, solid: &solid };
                let opened = self.slice.burning().map(|_| self.slice.opened());
                let with = (&mut self.camera, self.particles.as_mut());
                let waits = self.archers.step(aim, opened, with, now);
                self.slice.holds(waits);
            }
            _ => {
                self.archers.dismiss();
                self.slice.holds(false);
            }
        }
        if let Some(says) = self.archers.says.take() {
            self.says = Some(says);
        }
        self.archers.is_busy()
    }

    /// What cuts the model now. A plane goes through all that is taken apart; a hole keeps its
    /// size.
    fn cut(&self) -> Option<Shape> {
        let is_there = self.slice.is_on && !self.slice.is_held();
        let own = is_there.then_some(self.slice.cut)?;
        let room = match own {
            Cut::Plane { .. } => self.opening.room(),
            Cut::Hole { .. } => None,
        };
        let Block { low, high } = room.unwrap_or(self.block);
        own.shape(low, high, self.slice.opened())
    }

    /// Let the fire of a burning hole go on.
    fn burns(&mut self) -> Result<(), String> {
        let Block { low, high } = self.block;
        // While the archers come, the fire is read and laid out.
        let burnt = self.slice.burning().map(|own| own.0);
        let burnt = burnt.or(self.slice.is_held().then_some(0.0));
        let hole = burnt.and_then(|_| self.slice.cut.shape(low, high, 1.0));
        let poses = match &self.show {
            Some(_) => Some(&self.poses),
            None => (!self.opening.is_home()).then_some(&self.opening.poses),
        };
        let ways = || poses.map(|all| all.iter().map(|own| own.way).collect());
        let open = if self.show.is_some() { 0.0 } else { self.opening.how_open() };
        self.fire.step(
            (hole.and_then(|own| own.burning()), burnt.unwrap_or(0.0), low[1], open),
            self.folder.as_ref(),
            (self.model.gl(), self.particles.as_mut()),
            || self.model.solid(self.lived, ways()),
        );
        if let Some((place, loud)) = burnt.and_then(|seconds| self.fire.heard(seconds)) {
            goes_on(What::Burns, place, loud);
        }
        if std::mem::take(&mut self.fire.has_new_bits) {
            self.model.sheds(&self.fire.bits)?;
        }
        if !self.fire.loose.is_empty() {
            self.hangs = Some((self.slice.cut, self.fire.loose.clone()));
        }
        // What has burned away does not come back as long as the hole is that one.
        let is_there = self.slice.is_on && self.opening.is_home();
        let hangs = self.hangs.iter().filter(|own| is_there && own.0 == self.slice.cut);
        let seconds = burnt.unwrap_or(f64::INFINITY);
        let loose = hangs.flat_map(|own| &own.1).filter_map(|own| own.now(seconds)).collect();
        self.model.burns_too(loose);
        Ok(())
    }

    /// Whether what burns is still being read or laid out.
    pub fn waits_for_fire(&self) -> bool {
        self.fire.waits() || self.archers.waits()
    }

    /// Hide, show or go to parts.
    pub fn does(&mut self, part: Part) {
        if self.does_opened(part) {
            return;
        }
        if part == Part::Zoom && self.choice.chosen.is_none() {
            self.takes(Event::Key(HOME)); // as frame_selected in app/mesh_viewer.py
            return;
        }
        if part == Part::Zoom {
            self.film.leave(&mut self.camera.eye());
            self.opening.looks_elsewhere();
        }
        if self.choice.does(part, &mut self.camera) {
            self.model.hides(&self.choice.hidden);
        }
        self.told = Some(self.choice.told(None));
    }

    /// A shot that goes between the pieces: give the film camera those as they hang, once, so
    /// that it finds its way beside the picture (`film.look_for_way` in app/exploded_shows.py).
    /// Until that is found, and without a show that takes the model apart, it goes around.
    fn looks_for_way(&mut self) {
        if !self.film.wants_way() {
            return;
        }
        let Some(poses) = self.show.as_ref().and_then(Show::hangs) else {
            return;
        };
        let hanging = Arc::clone(&self.pieces.hanging);
        self.film.look_for_way(move || through::moved(&hanging.0, &hanging.1, &poses));
    }

    /// For a check without a window: wait for the way that the film camera looks for.
    pub fn waits_for_way(&mut self) {
        self.film.waits_for_way();
    }

    /// Whether the film camera has its way between the pieces, and whether it films at all.
    pub fn flies_through(&self) -> bool {
        self.film.flies_through()
    }

    pub fn is_filming(&self) -> bool {
        self.film.plays()
    }

    /// Whether the picture is out of its place now, because of a blow or of ground that shakes.
    pub fn gives_way(&self) -> bool {
        self.lowered != [0.0; 2] || self.camera.turned != [0.0; 2]
    }

    /// Fly the shot of the camera that has that number.
    pub fn films(&mut self, number: usize, now: f64) -> bool {
        self.opening.does(&self.pieces.split, self.camera.yaw, Opens::Turntable(false));
        let shot = ALONE[number % ALONE.len()].1;
        if shot.inside && self.ways_in.room.is_none() {
            self.says = Some(NO_ROOM);
            return false;
        }
        self.film_alone(shot, now);
        if self.opening.is_home() {
            let subject = self.ways_in.subject;
            self.film.look_for_subject(move || subject);
        }
        true
    }

    fn film_alone(&mut self, shot: Shot, now: f64) {
        let site = Site::new(&self.pieces.model([0.0, 1.0]), &self.manner);
        let stage = show::stage_of(&site, self.opening.arranged(), self.ways_in.room.clone());
        let mut eye = self.camera.eye();
        self.film.play(&mut eye, shot, stage, Playing { alone: true, ..Playing::default() }, now);
        self.camera.follows(&eye);
    }

    /// Let the model appear as the hologram with that *name*; false when there is none.
    fn appears(&mut self, name: &str, now: f64) -> bool {
        let Block { low, high } = self.pieces.reach();
        let Some(own) = BuildUp::new(name, low, high) else { return false };
        if let Some(&(_, shot)) = HOLOGRAMS.iter().find(|own| own.0 == name && self.wishes.filmed) {
            let shot = Shot { seconds: own.style().seconds(), ..shot };
            self.film_alone(shot, now);
        }
        self.build_up = Some((own, now));
        true
    }

    /// The game of what is open.
    pub fn which(&self) -> Option<Which> {
        self.which
    }

    /// The same for the looks of its own game when it is planned.
    fn plans(&mut self, name: &str, now: f64) -> bool {
        let Block { low, high } = self.pieces.whole();
        let Some(seconds) = self.model.plans(name, now, [low, high]) else { return false };
        heard::needs(self.model.plans_need().into_iter().map(|own| (None, own.1)).collect());
        if self.wishes.filmed {
            self.film_alone(planned::shot(name, seconds), now);
        }
        true
    }

    /// Begin the show with that *name*, one with shots as soon as the gun is there: the picture
    /// does not stand still for that.
    fn asks_for(&mut self, name: &'static str, now: f64) -> bool {
        let to = (&mut self.particles, &mut self.flights);
        if let Some(says) = comes(name).filter(|_| self.battery.is_coming(to)) {
            (self.awaits, self.says) = (Some(name), Some(says));
            return true;
        }
        self.plays(name, now)
    }

    /// Begin the show or the hologram with that *name*; false when there is none.
    pub fn plays(&mut self, name: &str, now: f64) -> bool {
        self.awaits = None;
        if self.appears(name, now) || self.plans(name, now) {
            return true;
        }
        // Some need what only one game has.
        if !show::names_of(self.which()).any(|own| own == name) {
            return false;
        }
        // What comes from far away does so on the side that is filmed, or else on the user's.
        let side = show::side_of(name, self.front).filter(|_| self.wishes.filmed);
        let toward = side.map(|yaw| [yaw.sin(), yaw.cos()]).unwrap_or_else(|| {
            let (_, view) = self.camera.matrices();
            let long = view[2].hypot(view[10]).max(1e-9);
            [view[2] / long, view[10] / long]
        });
        self.battery.leave();
        self.explosions.leave();
        if [pace::BLAST, pace::BLASTS].contains(&name)
            && !self.explosions.prepare(self.model.gl(), (&mut self.particles, &mut self.flights))
        {
            self.says = Some(NO_BLAST);
            return false;
        }
        // Shots need the game's gun: they wait for it.
        let to = (&mut self.particles, &mut self.flights);
        let weapons = self.battery.weapons(to, comes(name).is_some());
        match name {
            pace::BOMBED => self.battery.flies(&mut self.particles),
            pace::ERUPTS => self.battery.erupts(),
            _ => {}
        }
        let show = Show::new(name, &self.pieces, toward, &self.manner, &self.stone, weapons);
        let Some(mut show) = show else {
            self.says = Some(NOTHING_GOES);
            return false;
        };
        show.guns_tell(self.battery.tells());
        let needs = show.needs().into_iter();
        heard::needs(needs.map(|own| (self.battery.whose(own.0), own.1)).collect());
        if let Some(collider) = &mut self.collider {
            collider.stop();
            if let Some(job) = show.job() {
                collider.begin(job);
            }
        }
        if let Some((shot, stage)) =
            show.filmed(self.ways_in.room.clone()).filter(|_| self.wishes.filmed)
        {
            let mut eye = self.camera.eye();
            let how = Playing {
                alone: false,
                front: Some(self.front),
                around: self.ways_in.goes_around(now),
            };
            self.film.play(&mut eye, shot, stage, how, now);
            self.camera.follows(&eye);
        }
        self.raises = self
            .stuff
            .as_ref()
            .and_then(|stuff| Raises::new(&show, &self.pieces, stuff, &self.made));
        self.swings.begins();
        self.swung = 0.0;
        (self.show, self.air) = (Some(show), None);
        // An open model closes first.
        self.opening.does(&self.pieces.split, self.camera.yaw, Opens::Together);
        true
    }

    /// Nothing is clicked any more.
    fn lets_go(&mut self) {
        self.choice.clicks(None);
        (self.names.marked, self.row, self.clicked_piece) = (None, None, None);
        self.told = Some(self.choice.told(None));
    }

    /// Take the model apart as the user wants it. What there is to say about it.
    pub fn opens(&mut self, own: Opens) -> Option<String> {
        if own == Opens::Back && self.opening.alone().is_none() && self.clicked_piece.is_some() {
            // One step back is to let go of what was clicked (go_back in app/exploded_tool.py).
            self.lets_go();
            return None;
        }
        // With nothing open alone Esc skips what plays, as the button for it says.
        if own == Opens::Back && self.opening.alone().is_none() && self.skips() {
            return None;
        }
        // The floors of one direction are not the other's (turn and put_together, there too).
        if matches!(own, Opens::Toward(_) | Opens::Together) && self.chosen_place().is_some() {
            self.lets_go();
        }
        let wants_more = match own {
            Opens::To(amount) => amount != 0.0,
            Opens::View(is_on) => is_on,
            Opens::Toward(_) => true,
            Opens::Floors(more) => more > 0,
            Opens::Turntable(_) | Opens::Together | Opens::Back => false,
            Opens::Alone(_) | Opens::Named(_) | Opens::Place(_) => false,
            Opens::Hides(..) | Opens::Unhides => false,
            Opens::Beside(_) if self.show.is_some() => return None,
            Opens::Beside(_) => false,
        };
        if wants_more && self.show.is_some() {
            if self.opening.is_home() {
                let thrown = self.show.iter().flat_map(|own| &own.thrown);
                self.opening.begins_at(&self.pieces.split, &self.poses, thrown);
            }
            self.explosions.leave();
            self.ends();
        }
        if own == Opens::View(false) {
            self.build_up = None;
            self.model.ends_plan();
        }
        // Shut during a show, that plays to its end with its film: only a hologram ends.
        let plays_on = own == Opens::View(false) && self.show.is_some();
        if matches!(own, Opens::View(_) | Opens::To(_) | Opens::Together) && !plays_on {
            self.film.go_home();
        }
        let was_alone = self.opening.alone();
        let said = self.opening.does(&self.pieces.split, self.camera.yaw, own);
        if self.opening.alone() != was_alone {
            // What was clicked before counts no more (_opened_inside and _step, there too).
            self.lets_go();
            self.film.go_home();
        }
        if !matches!(own, Opens::Beside(_)) {
            return said;
        }
        let (opened, plan) = self.opening.named(&self.pieces.split)?;
        let name = self.names.alone(&opened, plan).unwrap_or_default();
        said.map(|own| if name.is_empty() { own } else { format!("{own}: {name}") })
    }

    /// End what plays before its time: the model stands there whole. Whether anything played.
    fn skips(&mut self) -> bool {
        let awaited = self.awaits.take().is_some();
        if !self.is_playing() {
            return awaited;
        }
        self.ends();
        self.model.ends_plan();
        self.build_up = None;
        self.film.go_home();
        true
    }

    /// The show is over.
    fn ends(&mut self) {
        (self.show, self.raises, self.air) = (None, None, None);
        self.model.gale = None;
        self.signs_now = None;
        heard::works(1.0);
        heard::is_over();
        self.clouds.clear();
        self.stones.clear();
        self.debris.ends();
        self.battery.leave();
        self.model.home();
        self.model.hold(self.lived, &[], &[], None, &[]);
    }

    /// Whether a show, a hologram or a blueprint of the game plays.
    pub fn is_playing(&self) -> bool {
        self.show.is_some() || self.build_up.is_some() || self.model.is_planned()
    }

    /// Find the lines of a plan now, and not while it plays; and read the volcano now.
    pub fn waits_for_plan(&mut self) {
        self.model.waits_for_plan();
        self.battery.brings((&mut self.particles, &mut self.flights), true);
    }

    /// Work out all collisions of the show now, and not while it plays; how deep things are in
    /// each other then.
    pub fn collides(&mut self) -> Option<Overlaps> {
        let (show, collider) = (self.show.as_mut()?, self.collider.as_mut()?);
        let job = collider.job()?.clone();
        let film = collider.finish()?;
        let found = overlaps::of(&job, &film);
        show.filmed_falls(film);
        found
    }

    /// `Shown::poses_differ`.
    pub fn poses_differ(&mut self, now: f64) -> Option<String> {
        self.model.poses_differ(now)
    }

    /// `Shown::levels`.
    pub fn levels(&self) -> Option<String> {
        self.model.levels()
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
        if self.clouds.is_empty() {
            self.takes_wind();
        }
        self.lived += pace * (now - self.last.replace(now).unwrap_or(now)).max(0.0);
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
        let flight = self.show.as_ref().map(|show| (show as &dyn Plays, show.nears(now)));
        let scan = self.build_up.as_ref().and_then(|(own, began)| own.at((now - began).max(0.0)));
        if scan.is_none() {
            self.build_up = None;
        }
        self.model.scan = scan;
        let is_planned = self.model.goes_on_planned(now);
        noises::tells(self.model.sounds_planned(now), |_| None);
        self.films = self.film.plays();
        let moves = self.film.step(&mut eye, flight, now) || self.build_up.is_some() || is_planned;
        let moves = moves || self.awaits.is_some();
        self.camera.follows(&eye);
        self.looks_for_way();
        if let Some((place, _)) = self.camera.stands() {
            let (projection, view) = self.camera.matrices();
            heard::looks(place, way_out(&projection, &view).0.map(|own| -own));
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
            self.model.in_show(show.lights(gone));
            self.model.take(&self.pieces, &self.poses, Some(&show.ruins), &show.thrown, floor)?;
            let (poses, thrown) = (&self.poses[..], &show.thrown[..]);
            let moved = Moved { poses, thrown, ruins: Some(&show.ruins), floor };
            self.signs_now = Some(self.signs.moved(self.side, self.carried.now(&moved)));
            let stops = &show.floors.stops;
            self.model.hold(self.lived, &self.poses, &show.thrown, Some(&show.ruins), stops);
            if let (Some(raises), Some(stuff)) = (&mut self.raises, &mut self.stuff) {
                let seconds = raises.step(show, stuff, show.gone(now), &self.poses);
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

    /// The cloth in the wind and in the air that the show pushes away.
    fn flutters(&mut self, now: f64) {
        let gale = |own: &Show| {
            let view = self.camera.matrices().1;
            let long = view[2].hypot(view[10]).max(f64::MIN_POSITIVE);
            let toward = [view[2] / long, view[10] / long];
            Gale::of(Blower::of(own.name)?, own.gone(now), own.calm(), toward, self.side)
        };
        self.model.gale = self.show.as_ref().and_then(gale);
        if let Some(own) = &self.model.gale {
            let (place, loud) = (self.pieces.whole().middle(), own.share);
            let is_hole =
                self.show.as_ref().and_then(|own| Blower::of(own.name)) == Some(Blower::Hole);
            goes_on(if is_hole { What::Pulls } else { What::Blows }, place, loud);
        }
        self.model.wear = self.show.as_ref().map_or(0.0, |own| own.wear(own.gone(now)));
        let blasts = self.show.as_ref().map(|own| own.blasts(own.gone(now)));
        self.model.blasts = (blasts.unwrap_or_default(), self.block.diagonal(), self.side);
        let sways = self.show.as_ref().map(|own| own.sways(own.gone(now)));
        self.model.sways = sways.unwrap_or_default();
        let flaps = self.show.as_ref().map(|own| own.flaps(own.gone(now)));
        self.model.flaps = flaps.unwrap_or_default();
        let show = self.show.as_ref().filter(|_| self.model.has_cloth());
        let blasts = show.and_then(|show| {
            let played = show.played(show.gone(now))?;
            let all = || {
                let groups = 0..show.groups().len();
                groups.flat_map(|own| show.landings(own, 0.0, show.seconds())).collect()
            };
            let size = self.block.diagonal();
            Some(Blasts(self.air.get_or_insert_with(|| Air::of(size, all())), played))
        });
        let wind = self.day.as_mut().and_then(|own| own.wind.as_mut());
        self.model.swings(wind, blasts);
    }

    /// From now on its wind blows to *degrees* of the game and never turns. The side of its x.
    #[cfg(test)]
    pub fn blows_to(&mut self, degrees: f64) -> f64 {
        if let Some(day) = &mut self.day {
            day.wind = day.wind.take().map(|own| own.held(degrees));
        }
        self.side
    }

    /// What the plants and the shadows of the clouds are told of the wind.
    #[cfg(test)]
    pub fn told_of_wind(&self) -> Vec<String> {
        self.model.told_of_wind()
    }

    /// Which way the open game's wind blows. Without one the dust only falls.
    fn takes_wind(&mut self) {
        let wind = self.day.as_mut().and_then(|own| own.wind.as_mut());
        let [x, z] = wind.map_or([0.0; 2], |own| own.at(self.lived).0);
        let long = x.hypot(z);
        self.blows = if long > 0.0 { [self.side * x / long, z / long] } else { [0.0; 2] };
    }

    /// The dust of the floors that are opened and closed; whether some is in the air.
    fn settles(&mut self, now: f64) -> bool {
        let Some(stuff) = &self.stuff else { return false };
        if self.settles.is_none() && !self.opening.events.is_empty() {
            self.settles = Settles::new(&self.pieces, stuff);
        }
        let Some(own) = &mut self.settles else { return false };
        let (events, poses) = (&self.opening.events, &self.opening.poses);
        let at = (now, (self.camera.yaw, self.blows));
        self.clouds = own.step((stuff, &self.made), events, poses, at);
        own.is_seen()
    }

    /// What breaks off the floors that are closed, and what a show has left lying there; whether
    /// some is still to be seen.
    fn crumbles(&mut self, now: f64) -> bool {
        let gone = now - self.crumbled.replace(now).unwrap_or(now);
        let thrown = self.settles.as_mut().map(|own| std::mem::take(&mut own.throws));
        self.debris.step(gone.clamp(0.0, LONGEST_FELT), &thrown.unwrap_or_default(), 0.0);
        if self.lies.is_some() {
            self.left_lying -= gone.clamp(0.0, LONGEST_FELT) / anno_effects::marks::GOES;
        }
        if self.left_lying <= 0.0 {
            (self.lies, self.left_lying) = (None, 1.0);
        }
        self.debris.is_seen() || self.lies.is_some()
    }

    /// Let the picture give way a little where something heavy has landed; whether it moves.
    fn feels(&mut self, now: f64) -> bool {
        let gone = now - self.felt.replace(now).unwrap_or(now);
        let mut seconds = gone.clamp(0.0, LONGEST_FELT);
        let has_weight = self.wishes.dust;
        for own in self.opening.events.drain(..).filter(|own| has_weight && own.felt > 0.0) {
            self.thud.iter_mut().for_each(|thud| thud.hit(own.felt));
            let hard = own.felt.max(0.0).sqrt();
            self.shaken.iter_mut().for_each(|shaken| shaken.hit(hard, false));
        }
        let (mut rumbles, mut apart) = (0.0, false);
        if let Some(show) = self.show.as_ref().filter(|_| self.opening.is_home()) {
            let gone = show.gone(now);
            (rumbles, apart) = (show.rumbles(gone), show.is_apart());
            // One thing goes on at a time, and an airship is louder than that.
            if rumbles > 0.0 && show.airship(show.nears(now)).is_none() {
                let place = self.pieces.whole().middle();
                goes_on(What::Shakes, place, rumbles);
            }
            // While time stands after a large blow the picture does not swing either.
            seconds *= show.pace(gone);
            let raises = self.raises.iter().filter(|_| has_weight);
            for &hard in raises.flat_map(Raises::landed) {
                self.thud.iter_mut().for_each(|thud| thud.slam(hard, apart));
                self.shaken.iter_mut().for_each(|shaken| shaken.hit(hard, apart));
            }
        }
        let rumbles = if has_weight { rumbles } else { 0.0 };
        self.thud.iter_mut().for_each(|thud| thud.rumble(rumbles, apart));
        self.shaken.iter_mut().for_each(|shaken| shaken.rumble(rumbles, apart));
        // Where the camera would stand without that.
        let pan = std::array::from_fn(|axis| self.camera.pan[axis] - self.lowered[axis]);
        self.camera.pan = pan;
        let sinks = self.thud.as_mut().and_then(|own| own.step(seconds, self.camera.size[1]));
        let mut lowered = sinks.map(|down| [0.0, down]);
        if let (Some(shaken), Some((place, _))) = (&mut self.shaken, self.camera.stands()) {
            let center = self.camera.center;
            let far = (0..3).map(|axis| (place[axis] - center[axis]).powi(2)).sum::<f64>().sqrt();
            let shaken = shaken.step(seconds, place, far);
            self.camera.turned = [0.0; 2]; // `sways` asks the camera that does not shake
            lowered = shaken.map(|own| self.camera.sways(own.away));
            self.camera.turned = shaken.map_or([0.0; 2], |own| own.turned);
        }
        self.lowered = lowered.unwrap_or([0.0; 2]);
        self.camera.pan = std::array::from_fn(|axis| pan[axis] + self.lowered[axis]);
        lowered.is_some()
    }

    /// `draw`, on the window itself. What a new model makes ready (ripples, shadows) may have left
    /// a picture of its own as the place to draw to, and then the window would stay black.
    fn draw_in_window(&mut self) -> Result<(), String> {
        unsafe { (self.model.gl().glBindFramebuffer)(FRAMEBUFFER, 0) };
        self.draw()
    }

    pub fn draw(&mut self) -> Result<(), String> {
        let size = self.camera.size;
        if self.model.without == Some(Without::Pixels) {
            self.camera.size = size.map(|own| (0.5 * own).max(8.0));
        }
        let drawn = self.draws();
        self.camera.size = size;
        drawn
    }

    /// Whether a sun that goes with the camera stays where it is for now.
    fn holds_sun(&self) -> bool {
        self.show.is_some() || self.film.plays()
    }

    /// Whether the edges are smoothed over several pictures now: in the light of the game alone.
    pub fn is_over_time(&self) -> bool {
        self.finish.over_time.is_some()
            && self.model.light.game.is_some()
            && self.wishes.smooth
            && !self.wishes.is_plain()
            && self.model.without != Some(Without::SmoothEdges)
    }

    /// Whether something in the picture needs several of them to come to rest: its edges, or what Anno 117 mirrors.
    pub fn joins(&self) -> bool {
        self.is_over_time() || self.model.mirrors_over_time() && !self.wishes.is_plain()
    }

    /// The place that `lies.txt` calls *at*; None while no show lets something fall.
    pub fn place_of(&self, at: [f64; 3]) -> Option<[f64; 3]> {
        if let Some(show) = &self.show {
            return show.ruins.place_of(at);
        }
        let whole = self.pieces.whole();
        let ([x, y, z], size) = (whole.middle(), whole.diagonal());
        let zero = [x, y.min(whole.low[1]), z];
        Some(std::array::from_fn(|axis| at[axis] * size + zero[axis]))
    }

    /// What hangs in the air now, and the size of the model.
    pub fn hangs(&self) -> Option<(Vec<Found>, f64)> {
        let (own, show) = (self.hanging.as_ref()?, self.show.as_ref()?);
        let (poses, thrown) = (&self.poses[..], &show.thrown[..]);
        let moved = Moved { poses, thrown, ruins: Some(&show.ruins), floor: None };
        let ground = show.ruins.place_of([0.0; 3])?[1];
        Some((own.found(&self.pieces.split, &moved, ground), self.pieces.whole().diagonal()))
    }

    /// Where the people are now.
    pub fn people(&self) -> Vec<Block> {
        let now = |own: Stander| Block {
            low: plus(own.block.low, own.gone),
            high: plus(own.block.high, own.gone),
        };
        self.model.standers(self.lived).into_iter().map(now).collect()
    }

    /// The first gun of the show: its middle, half its size, and the yaw in which it fires.
    pub fn gun(&mut self) -> Option<([f64; 3], f64, f64)> {
        let (own, show) = (self.battery.now()?.cannon, self.show.as_ref()?);
        let row = show.guns(0.0)?;
        let middle = own.middle_at(*row.places.first()?, row.away);
        Some((middle, 0.5 * own.size(), row.away[0].atan2(row.away[1])))
    }

    /// Go on for so *many* pictures and draw each, *pace* of them in a second.
    pub fn draws_on(&mut self, many: u32, pace: f64) -> Result<(), String> {
        let from = self.last.unwrap_or(0.0);
        for picture in 1..=many {
            self.step(from + f64::from(picture) / pace)?;
            self.draw()?;
        }
        Ok(())
    }

    /// Whether that smoothing still waits for the pictures that it works in.
    fn prepares(&self) -> bool {
        let size = self.camera.size.map(|own| own as i32);
        let own = self.finish.over_time.as_ref().filter(|_| self.is_over_time());
        own.is_some_and(|own| !size.contains(&0) && !own.is_prepared(size))
    }

    /// Where the pieces are now, after the first show.
    pub fn poses(&self) -> &[Pose] {
        &self.poses
    }

    /// Whether the film camera has the picture.
    pub fn is_filmed(&self) -> bool {
        self.film.plays()
    }

    /// The clock of what moves for itself.
    pub fn lived(&self) -> f64 {
        self.lived
    }

    /// What moves for itself is where it was at that second of its own, for two pictures that are
    /// compared (strips.rs).
    pub fn lives_at(&mut self, lived: f64, now: f64) -> Result<(), String> {
        (self.lived, self.last) = (lived, Some(now));
        self.step(now).map(drop)
    }

    /// What the camera sees from another place now: people grow with the distance, and who is too far away has gone.
    pub fn looks_again(&mut self) {
        self.lives_on();
        std::thread::sleep(crate::views::GOES);
        self.lives_on();
    }

    /// For a comparison: as `Shown::draws_all`.
    #[cfg(test)]
    pub fn draws_all(&mut self, are: [bool; 2]) {
        self.model.draws_all(are);
    }

    /// Draw a picture that stands still, with as many before it as it takes.
    pub fn draw_settled(&mut self) -> Result<(), String> {
        self.model.shadows_at_once(true);
        while self.prepares() {
            self.draw()?;
        }
        for _before in 0..if self.joins() { SETTLES } else { 0 } {
            self.draw()?;
        }
        let done = self.draw();
        self.model.shadows_at_once(false);
        done
    }

    fn draws(&mut self) -> Result<(), String> {
        let size = self.camera.size.map(|own| own as i32);
        if size.contains(&0) {
            return Ok(()); // the window is a line on the taskbar
        }
        let (projection, view) = self.camera.matrices();
        let eye = self.camera.stands().map(|own| own.0);
        let projection = eye.map_or(projection, |eye| self.battery.sees_far(projection, eye));
        let cut = self.cut();
        self.model.cuts(cut);
        self.model.glow = self.slice.glow(self.block.diagonal());
        let mut into = 0;
        unsafe { (self.model.gl().glGetIntegerv)(FRAMEBUFFER_BINDING, &mut into) };
        self.model.eye = self.camera.way_off();
        // The lowest level of Anno 117 shifts every other picture and joins them.
        let straight = (projection, view);
        let settles = self.is_over_time();
        let shift = self.finish.over_time.as_mut().and_then(|own| {
            if !settles {
                own.forgets_before();
            }
            settles.then(|| own.projection(&projection, size))
        });
        self.model.shifted = shift;
        self.model.straight = shift.map(|_| projection);
        let moved = match self.finish.over_time.as_mut().filter(|_| settles) {
            Some(own) => own.takes(self.model.gl(), size, &straight)?,
            None => None,
        };
        self.model.moves_into(moved);
        let is_smooth = self.wishes.smooth && self.model.without != Some(Without::SmoothEdges);
        let samples = if is_smooth && !settles { self.samples } else { 0 };
        self.model.has_samples(Some(samples).filter(|_| !self.wishes.is_plain()));
        let (is_shown, is_plain) = (self.wishes.dust, self.wishes.is_plain());
        self.model.holds_sun = (self.holds_sun(), self.last.unwrap_or(0.0));
        let flying = self.debris.poses().filter(|_| is_shown && !is_plain);
        let above = self.battery.casts().filter(|_| !is_plain);
        let casts = flying.into_iter().chain(above).collect();
        // Shadows that wander with the camera would spoil a show or a film.
        self.model.shine(&projection, &view, size, casts, |step| mark(&mut self.trace, step))?;
        mark(&mut self.trace, "model");
        let floor = self.floor(&projection, &view, size);
        let height = self.level();
        if self.wishes.is_plain() {
            let gl = self.model.gl();
            self.plain.begin(gl, size, samples, GROUND, floor.as_ref())?;
            let nothing = |_: &Gl| Err("lines need no copy".into());
            let rest = self.model.draw(&projection, &view)?;
            self.model.draw_through(rest, &projection, &view, nothing)?;
            self.model.draw_cut(&projection, &view)?;
            self.plain.end(self.model.gl(), into as u32)?;
            self.surrounds(&projection, &view, size)?;
            return self.names.draw(self.model.gl(), size);
        }
        self.finish.begin(self.model.gl(), size, samples)?;
        if settles || self.model.lies_in_samples() {
            self.model.lays_into(self.finish.scene());
        }
        let projection = shift.unwrap_or(projection);
        if let Some(studio) = self.model.studio.filter(|own| own.opacity > 0.0) {
            let gl = self.model.gl();
            let behind = match &mut self.behind {
                Some(own) => own,
                none => none.insert(Behind::new(gl)?),
            };
            behind.draw(gl, &studio, &projection, &view, floor.as_ref())?;
        }
        // As in the games: first all that is solid, then what one looks through, then the smoke.
        let rest = self.model.draw(&projection, &view)?;
        mark(&mut self.trace, "guns");
        if let Some(guns) = self.battery.now() {
            let lit = self.model.lit(&projection, &view);
            guns.draw((&lit, self.model.sun_shadow().as_ref()), &view)?;
        }
        if let Some(airship) = self.battery.airship() {
            let lit = self.model.lit(&projection, &view);
            airship.draw((&lit, self.model.sun_shadow().as_ref()), &view)?;
        }
        if let Some(volcano) = self.battery.volcano() {
            let lit = self.model.lit(&projection, &view);
            volcano.draw((&lit, self.model.sun_shadow().as_ref()), &view)?;
        }
        if self.wishes.dust {
            mark(&mut self.trace, "pieces of hits");
            if let Some((raises, stuff)) = self.raises.as_ref().zip(self.stuff.as_ref()) {
                raises.throws(stuff, &mut self.flights);
            }
            let (lived, _, _) = self.model.burns_in(None);
            self.explosions.throws(lived, &mut self.flights);
            self.battery.volcano().iter().for_each(|own| own.throws(&mut self.flights));
            let wet = self.stuff.as_ref().is_some_and(|own| own.splashes.is_some());
            self.battery.now().iter().for_each(|own| own.throws(&mut self.flights, wet));
            let lit = self.model.lit(&projection, &view);
            self.flights.draw((&lit, self.model.sun_shadow().as_ref()), &view)?;
        }
        if self.wishes.dust {
            let settings = self.model.lit(&projection, &view);
            mark(&mut self.trace, "rubble");
            let sun = self.model.sun_shadow();
            self.debris.draw((&settings, sun.as_ref()))?;
            mark(&mut self.trace, "scars");
            if let (Some(lies), Some(scars)) = (&self.lies, self.debris.scars()) {
                let gl = self.model.gl();
                let depth = self.finish.copy_depth(gl)?;
                let left = anno_effects::home::soft(self.left_lying);
                scars.draw(gl, (&settings, sun.as_ref()), depth, (lies, left));
            } else if let Some((scars, lies)) = self.debris.new_scars() {
                let gl = self.model.gl();
                let depth = self.finish.copy_depth(gl)?;
                scars.draw(gl, (&settings, sun.as_ref()), depth, (&lies, 0.0));
            }
        }
        mark(&mut self.trace, "archers");
        if self.archers.is_busy() {
            let lit = self.model.lit(&projection, &view);
            self.archers.draw((&lit, self.model.sun_shadow().as_ref()), &view)?;
        }
        mark(&mut self.trace, "glass, water and shots");
        let (clouds, edge) = self.air();
        let copy = self.bends((&projection, &view), &clouds, edge)?;
        let finish = &mut self.finish;
        let behind = |gl: &Gl| {
            let scene = copy.map_or_else(|| finish.copy_scene(gl), Ok)?;
            Ok([scene, finish.copy_depth(gl)?])
        };
        self.model.draw_through(rest, &projection, &view, behind)?;
        if let Some((seconds, _)) = self.slice.burning().filter(|_| !self.fire.bits.is_empty()) {
            let radius = self.fire.radius().unwrap_or(0.0);
            self.model.draw_bits(&projection, &view, seconds, radius);
        }
        let flying = self.show.as_ref().map(|own| own.flying(own.gone(self.last.unwrap_or(0.0))));
        if let Some(shots) = flying.filter(|own| !own.is_empty()) {
            let settings = self.model.lit(&projection, &view);
            let gl = self.model.gl();
            let rings = match &mut self.rings {
                Some(own) => own,
                none => none.insert(Rings::new(gl)?),
            };
            let scene = self.finish.copy_scene(gl)?;
            let flies = |own: anno_effects::volley::Shot| Flies {
                place: own.place,
                way: own.way,
                flown: own.flown,
                thick: own.thick,
            };
            let shots: Vec<_> = shots.into_iter().map(flies).collect();
            rings.draw(gl, &settings, scene, &shots);
        }
        let hole = self.show.as_ref().and_then(|own| own.hole(own.gone(self.last.unwrap_or(0.0))));
        if let Some(own) = hole {
            let settings = self.model.lit(&projection, &view);
            let gl = self.model.gl();
            let hole = match &mut self.hole {
                Some(own) => own,
                none => none.insert(Hole::new(gl)?),
            };
            let scene = self.finish.copy_scene(gl)?;
            hole.draw(gl, &settings, scene, (own.middle, own.wide), [own.fed, own.clock]);
        }
        let gl = self.model.gl();
        let light = &self.model.light;
        mark(&mut self.trace, "brightness, dust and smoke");
        // How bright the scene is, before what is only air and dust.
        let moves = self.show.is_some() || self.model.lives();
        let bright = self.finish.look(gl, light, self.last.unwrap_or(0.0), moves)?;
        // Light in the air comes before the smoke, lens flares after it, as in the games.
        let mut lit = None;
        if self.model.glows() {
            let depth = self.finish.copy_depth(gl)?;
            self.model.draw_air(&projection, &view, size[1], depth);
            self.finish.resume(self.model.gl());
            lit = Some(depth);
        }
        let (gl, light) = (self.model.gl(), &self.model.light);
        if let Some(particles) = self.particles.as_mut().filter(|_| !clouds.is_empty()) {
            let raised = self.clouds.iter().filter(|_| self.wishes.dust);
            let shades: Vec<_> = raised.map(|own| own.shades).collect();
            let dust = self.shade.make(gl, &shades, light.sun.map(f64::from))?;
            if let Some((dust, game)) = dust.zip(light.game.as_ref()) {
                let behind = self.finish.copy_depth(gl)?;
                let ground = self.wishes.grid.map(|_| height);
                let (sky, sun) = (game.ambient, light.sun_color);
                let (projection, view) = (&projection, &view);
                let seen = Falls { projection, view, dust, behind, ground, sky, sun };
                self.shade.fall(gl, &seen);
            }
            let behind = match edge.filter(|_| clouds.iter().any(|own| own.soft)) {
                Some(own) => Some((self.finish.copy_depth(gl)?, own.map(|at| at as f32))),
                None => None,
            };
            let seen = anno_render::particles::Seen {
                projection: &projection,
                view: &view,
                light: light.game.as_ref().map(|own| [own.ambient, light.sun_color, light.sun]),
                behind,
                dust,
                night: light.game.as_ref().and_then(|own| own.night_sprites),
                night_glow: light.game.as_ref().map_or(1.0, |own| f64::from(own.night_glow)),
                bright: f64::from(bright),
                stored: false,
                lamps: self.model.on_smoke(),
                waves: (&self.model.blasts.0, self.model.blasts.1),
                shadow: self.model.shadow_on_smoke(),
            };
            let trails = match self.left.is_empty() {
                true => self.model.trails(),
                false => &self.left,
            };
            particles.follow(gl, trails);
            self.finish.resume(gl);
            // While shots fly, their rings have made the copy anew.
            let copy = copy.filter(|_| !particles.bends_first());
            particles.draw(gl, &seen, &clouds, copy);
        }
        if let Some(depth) = lit {
            self.model.draw_flares(&projection, &view, depth);
            self.finish.resume(self.model.gl());
        }
        let (gl, light) = (self.model.gl(), &self.model.light);
        let camera = (&projection, &view);
        if self.finish.flares(light, camera) {
            let done = self.finish.flare(gl, light, camera, self.lived);
            done.unwrap_or_else(|why| crate::journal::tells(&format!("NOT DRAWN: {why}")));
        }
        mark(&mut self.trace, "bloom, colours, smooth edges");
        if settles {
            let done = self.model.settles(&mut self.finish, &straight);
            if let Err(why) = done {
                let instead = "from the next picture on the card smooths the edges";
                crate::journal::tells(&format!("NOT DRAWN, {instead}: {why}"));
                if let Some(mut own) = self.finish.over_time.take() {
                    own.forget(self.model.gl());
                }
            }
        }
        if self.model.wants_last() {
            let kept = self.finish.keep(self.model.gl())?;
            self.model.keeps(kept);
        }
        let projection = straight.0;
        let (ground, seconds) = (height, self.lived);
        self.finish.seen = Some(shimmer_117::Seen { projection, view, ground, seconds });
        let (gl, light) = (self.model.gl(), &self.model.light);
        let into = into as u32;
        let depth = match self.wishes.blurred {
            true => Some(self.finish.copy_depth(gl)?),
            false => None,
        };
        if self.model.has_line() {
            // The line needs the depth of each sample, and that takes longer.
            self.finish.colors(gl, into, GROUND, floor.as_ref(), light)?;
            self.model.draw_cut(&projection, &view)?;
            self.finish.leave(self.model.gl(), into);
        } else {
            self.finish.end(gl, into, GROUND, floor.as_ref(), light)?;
        }
        self.model.bright = bright;
        if let Some(depth) = depth {
            let gl = self.model.gl();
            let own = match &mut self.blur {
                Some(own) => own,
                none => none.insert(DepthBlur::new(gl)?),
            };
            let seen = depth_blur::Seen {
                projection: &projection,
                view: &view,
                middle: self.camera.center,
                radius: self.camera.radius,
                is_shaded: self.model.has_shade(),
            };
            own.draw(gl, into, depth, size, &seen)?;
        }
        self.surrounds(&projection, &view, size)?;
        self.names.draw(self.model.gl(), size)
    }

    /// All that is only air in this picture: dust, smoke and fire; and how soon soft ones thin out
    /// before a wall.
    fn air(&mut self) -> (Vec<Stands>, Option<[f64; 2]>) {
        let show = self.show.as_ref().filter(|own| !own.is_apart());
        let rises = show.map(|own| (own.gone(self.last.unwrap_or(0.0)), own.calm()));
        let wind = self.day.as_mut().and_then(|own| own.wind.as_mut());
        let (smoke, edge) = self.model.smoke(rises, wind);
        if self.model.without == Some(Without::Dust) {
            return (Vec::new(), edge);
        }
        let mut found: Vec<Stands> = Vec::new();
        if self.wishes.dust {
            found.extend(self.clouds.iter().map(Seen::stands));
            found.extend_from_slice(&self.stones);
        }
        found.extend(smoke);
        let wind = self.day.as_mut().and_then(|own| own.wind.as_mut());
        let (lived, hour, wind) = self.model.burns_in(wind);
        found.extend(self.explosions.smoke(lived, hour, wind));
        if let Some((seconds, clock)) = self.slice.burning() {
            found.extend(self.fire.stands(seconds, clock));
        }
        found.extend(self.archers.fires());
        let wind = self.day.as_mut().and_then(|own| own.wind.as_mut());
        let (_, hour, wind) = self.model.burns_in(wind);
        let wet = self.stuff.as_ref().is_some_and(|own| own.splashes.is_some());
        let mut guns = self.battery.now();
        let hits = guns.as_mut().filter(|_| self.wishes.dust);
        found.extend(hits.map_or(Vec::new(), |own| own.bursts(hour, wind, wet)));
        let guns = guns.iter().filter(|_| self.wishes.dust);
        found.extend(guns.flat_map(|own| own.smoke.iter().copied()));
        let airship = self.battery.airship();
        let airship = airship.filter(|_| self.wishes.dust);
        found.extend(airship.map_or(Vec::new(), |own| own.bursts(hour, wind, wet)));
        self.left.clear();
        if let Some(own) = self.battery.volcano().filter(|_| self.wishes.dust) {
            let before = self.model.trails();
            found.extend(own.smoke(before.len(), hour, wind));
            if own.trails().next().is_some() {
                self.left.extend(before.iter().chain(own.trails()).cloned());
            }
        }
        (found, edge)
    }

    /// A copy of the scene as it is now, when all that is solid is there; None where nothing in
    /// that *air* bends it. Anno 117 bends it at once, Anno 1800 later among its smoke.
    fn bends(
        &mut self,
        seen: (&Matrix, &Matrix),
        air: &[Stands],
        edge: Option<[f64; 2]>,
    ) -> Result<Option<u32>, String> {
        let Some(particles) = self.particles.as_mut().filter(|own| own.bends(air)) else {
            return Ok(None);
        };
        let gl = self.model.gl();
        let copy = self.finish.copy_scene(gl)?;
        if particles.bends_first() {
            let behind = match edge {
                Some(own) => Some((self.finish.copy_depth(gl)?, own.map(|at| at as f32))),
                None => None,
            };
            let waves = (&*self.model.blasts.0, self.model.blasts.1);
            let seen = anno_render::particles::Seen::bending(seen, behind, waves);
            let trails = match self.left.is_empty() {
                true => self.model.trails(),
                false => &self.left,
            };
            particles.follow(gl, trails);
            particles.bend(gl, &seen, air, copy);
        }
        Ok(Some(copy))
    }

    /// Try what the picture would gain without each thing that it has.
    fn finds_limit(&mut self, goal: f64) -> Result<(), String> {
        let (is_plain, is_game) = (self.wishes.is_plain(), self.model.light.game.is_some());
        let has = |own: &Without| match own {
            Without::Pixels | Without::Slower => true,
            Without::Moving => self.model.lives(),
            Without::People => self.model.has_people(),
            Without::SunShadow => !is_plain,
            Without::LampShadows => !is_plain && self.model.has_lamp_shadows(),
            Without::Cloth => self.model.has_cloth(),
            Without::Names => self.points_at_things(),
            Without::Corners => !is_plain && is_game,
            Without::Dust => !self.clouds.is_empty() || self.battery.now().is_some(),
            Without::SmoothEdges => self.wishes.smooth && self.samples > 0,
        };
        self.finder = Some(Finder::new(goal, has));
        self.trace = Some(Trace::new(goal)?);
        Ok(())
    }

    /// The line around the part that is chosen, and the bones when they are wanted.
    fn surrounds(
        &mut self,
        projection: &Matrix,
        view: &Matrix,
        size: [i32; 2],
    ) -> Result<(), String> {
        mark(&mut self.trace, "bones and the chosen part");
        if let Some(own) = &self.pulling {
            self.model.lines((projection, view), &[own.lines()])?;
        }
        if self.wishes.markers {
            self.model.lines((projection, view), &self.markers)?;
            let signs = self.signs_now.as_ref().unwrap_or(&self.signs);
            let lamps = signs.lamps.iter().map(|own| own.0);
            let stars = ifo_lines::stars(lamps, self.side);
            if !stars.1.is_empty() {
                self.model.lines((projection, view), &[stars])?;
            }
        }
        if self.wishes.signs {
            let middle = self.block.middle().map(|own| own as f32);
            let radius = (0.5 * self.block.diagonal()) as f32;
            let sun = self.model.light.sun;
            let signs = self.signs_now.as_ref().unwrap_or(&self.signs);
            let lines = signs.lines(self.side, middle, radius, sun);
            self.model.lines((projection, view), &lines)?;
        }
        let mut behind = Vec::new(); // what the walls hide
        let around = self.cut().map(|own| {
            let Block { low, high } = self.opening.room().unwrap_or(self.block);
            own.outline(low, high).into_iter().flatten().map(|own| own.map(|at| at as f32))
        });
        let around: Vec<[f32; 3]> = around.into_iter().flatten().collect();
        if !around.is_empty() {
            behind.push((slice_tool::GUIDE, around));
        }
        // First the ways of the parts, then the lines to the names, which are in front.
        let (ways, ends) = self.names.lines().split_at(self.names.lines().len().min(1));
        let guide = behind.len();
        behind.extend(ways.iter().cloned());
        self.model.lines((projection, view), ends)?;
        if self.points_at_things() {
            let edges = self.cuts.lines(&self.opening.poses);
            behind.push((cuts::COLOR, edges));
        }
        behind.extend(self.frames_around());
        if let Some(cut) = self.cut() {
            behind[guide..].iter_mut().for_each(|own| own.1 = cut.rest_of(&own.1));
        }
        if behind.iter().any(|own| !own.1.is_empty()) {
            let (gl, mut into) = (self.model.gl(), 0);
            unsafe { (gl.glGetIntegerv)(FRAMEBUFFER_BINDING, &mut into) };
            let depth = match self.wishes.is_plain() {
                true => self.plain.depth_after(gl, into as u32)?,
                false => self.finish.depth_after(gl, into as u32)?,
            };
            self.model.lines_behind((projection, view), &behind, depth)?;
        }
        if self.wishes.bones {
            self.model.bones((projection, view), self.lived)?;
        }
        let Some(own) = self.choice.chosen else { return Ok(()) };
        let numbers = self.chosen_numbers();
        if numbers != self.ringed.0 {
            let all = numbers.iter().copied().collect();
            let materials = self.names.materials_with(&self.pieces.split, &all);
            self.ringed = (numbers, materials);
        }
        let camera = (projection, view);
        let (numbers, materials) = &self.ringed;
        if materials.is_empty() {
            return self.model.surround(&mut self.marks, camera, size, &[own], None);
        }
        self.model.surround(&mut self.marks, camera, size, materials, Some(numbers))
    }

    /// How high the ground is.
    fn level(&self) -> f64 {
        if self.ground == 0.0 { self.block.low[1].max(0.0) } else { self.ground }
    }

    /// The ground grid as the camera sees it.
    fn floor(&self, projection: &Matrix, view: &Matrix, size: [i32; 2]) -> Option<Floor> {
        let look = self.wishes.grid?;
        // It steps back while the building is taken apart, and goes with what a show takes away or
        // with what is too far away.
        let faded: f64 = self.poses.iter().map(|own| own.faded).sum();
        let gone = match self.show {
            Some(_) => faded / self.poses.len().max(1) as f64,
            None => 0.0,
        };
        let (middle, radius) = self.opening.laid_out(&self.block);
        let ground = Ground {
            look,
            middle,
            radius,
            level: self.level(),
            plot: self.plot.clone(),
            marked: self.wishes.plot,
            opened: self.opening.how_open(),
            there: (1.0 - gone) * f64::from(self.model.there()),
            width: 1.0,
            axes: self.wishes.signs,
        };
        ground.floor(GROUND, projection, view, size)
    }
}

/// How the pictures come.
#[derive(Clone, Debug)]
pub enum Timed {
    /// The card is about that piece now; None: about the whole object.
    About(Option<Box<Piece>>),
    /// What the parts tree shows now; None: no model is open.
    Tree(Option<Box<Listed>>),
    /// The line over them, "": it goes.
    Line(String),
    /// How far it is with looking for what holds them up.
    Looks(String),
    /// What holds them up.
    Found(String),
    /// What made them slow: in one line, and the whole report.
    Watched(String, String),
    /// Whether the whole object is left out from here.
    Gone(bool),
    /// That object of the scene was pulled so far, in x and z.
    Pulled(usize, [f64; 2]),
}

/// What is said then of the whole object. The games leave it out there too.
pub const TOO_FAR: &str = "is too small or too far away to be seen from here";

/// Draws until the window is to be closed, one model after the other.
pub fn run(
    place: Place,
    told: &Receiver<Told>,
    model: Model,
    (says, measured, picked, opened, timed): (
        impl Fn(String),
        impl Fn([String; 2]),
        impl Fn(Picked),
        impl Fn(Opened),
        impl Fn(Timed),
    ),
) -> Result<String, String> {
    let (mut waits, mut wishes) = (VSync::default(), Wishes::default());
    let mut next = Wanted::Model(Box::new(model));
    let mut later = Vec::new();
    let mut wanted = crate::told("--show").next();
    let (mut seen, mut kept, mut speed) = (None, Kept::NOTHING, None);
    let mut slice = SliceTool::default();
    let mut surprises = Surprises::default();
    loop {
        let is_own = next.is_own();
        match shows(
            place,
            (told, &mut later),
            next,
            wanted.take(),
            (&mut waits, &mut wishes, &mut seen, &mut kept, &mut speed, &mut slice, &mut surprises),
            (&says, &measured, &picked, &opened, &timed),
        ) {
            Ok(Some(own)) => next = own,
            Ok(None) => return Ok(String::new()),
            // One that cannot be drawn is no reason to go; when not even the stand-in can, it is.
            Err(why) if !is_own => {
                says(format!("It cannot be drawn: {why}"));
                next = Wanted::Model(Box::new(stand_in::model()));
            }
            Err(why) => return Err(why),
        }
    }
}

/// Draws that *model* until another one is to be seen, which it gives back; None: the window is
/// to be closed. Each has a context of the card for itself, so that nothing of the one before stays on it. *later*: the
/// orders that came for this one while it was made.
fn shows(
    place: Place,
    (told, later): (&Receiver<Told>, &mut Vec<Told>),
    next: Wanted,
    show: Option<String>,
    (waits, wishes, seen, kept, speed, slice, surprises): (
        &mut VSync,
        &mut Wishes,
        &mut Option<Before>,
        &mut Kept,
        &mut Option<Speed>,
        &mut SliceTool,
        &mut Surprises,
    ),
    (says, measured, picked, opened, timed): (
        &impl Fn(String),
        &impl Fn([String; 2]),
        &impl Fn(Picked),
        &impl Fn(Opened),
        &impl Fn(Timed),
    ),
) -> Result<Option<Wanted>, String> {
    let clicked = seen.as_ref().and_then(|own| own.marks.clicked.as_ref());
    let Ready { card, mut scene, about } = next.ready(place, clicked)?;
    let About { is_own, is_same, is_wider, playing, loops, .. } = about;
    let is_heard = std::env::args().any(|word| word == "--driver");
    let mut driver = is_heard.then(DriverLog::new).flatten();
    CARD.get_or_init(|| {
        let (name, version) = card.names();
        crate::journal::notes(&format!("drawn by {name}, OpenGL {version}"));
        format!("{name}, OpenGL {version}")
    });
    // Not when it is only drawn anew, and not when the user builds a scene of several.
    let is_new = !(is_own || is_same || is_wider);
    measured(scene.pieces.measures());
    if is_own {
        scene.model.prepares();
    }
    let mut turned: Option<f64> = None;
    let mut paced = Paced::new(place);
    paced.takes(*waits);
    scene.sees(*wishes)?;
    let (wide, high) = size_of_inside(place);
    scene.camera.takes(Event::Size { wide, high });
    // The user stays where they are when the same object plays something else.
    let before = seen.take();
    if let Some(before) = &before {
        scene.goes_on(before, is_wider);
    }
    scene.holds_again(*kept, before.map(|own| own.marks).unwrap_or_default());
    scene.slice = *slice;
    opened(scene.opening.now);
    let begins = Instant::now();
    if show.is_none() && is_new && wishes.surprises {
        let name = surprises.next(|name| scene.asks_for(name, 0.0));
        name.into_iter().for_each(|own| says(format!("Show: {own}")));
    }
    if let Some(name) = show.filter(|name| !scene.plays(name, 0.0)) {
        return Err(format!("there is no show \"{name}\""));
    }
    let mut open = scene.opening.now;
    let mut settling = SETTLES;
    let mut gone = None;
    opening_times::took("rest of the scene");
    let mut late = Late::new();
    let mut coming: Option<Coming> = None;
    loop {
        let works = Instant::now();
        late.did(0);
        if scene.model.without == Some(Without::Slower) {
            Without::works();
        }
        mark(&mut scene.trace, "movement, dust and collisions");
        let now = begins.elapsed().as_secs_f64();
        let mut changed = scene.step(now)? | scene.names(now) | scene.lives();
        if let Some(turns) = crate::pace::turns() {
            let last = turned.replace(now).unwrap_or(now);
            scene.camera.yaw += turns * (now - last);
            changed = true;
        }
        late.did(1);
        opening_times::took(opening_times::FIRST[0]);
        scene.draw_in_window()?;
        if let Some(own) = &mut driver {
            own.tells();
        }
        changed |= scene.model.glides();
        // Behind the first house nothing moves: there the driver may end what it builds for the next object.
        changed |= is_own && scene.model.finishes();
        let mut wanted = changed;
        changed |= settling > 0 && scene.joins();
        let worked = works.elapsed().as_secs_f64();
        speed::counts(worked);
        mark(&mut scene.trace, trace::SCREEN);
        late.did(2);
        opening_times::took(opening_times::FIRST[1]);
        paced.shows(&card);
        opening_times::took(opening_times::FIRST[2]);
        let lines = [late.ends(), opening_times::opened()];
        lines.iter().flatten().for_each(|own| crate::journal::notes(own));
        scene.trace.iter_mut().for_each(Trace::ends);
        if let (Some(finder), Some(trace)) = (&mut scene.finder, &mut scene.trace) {
            changed = true; // it needs one picture after the other
            let next = finder.picture(trace)?;
            match next {
                Next::Goes => {}
                Next::Leaves(own, says) => {
                    paced.takes(VSync::Off);
                    scene.model.goes_without(own);
                    timed(Timed::Looks(says));
                }
                Next::Ended(report) => {
                    paced.takes(*waits);
                    (scene.finder, scene.trace) = (None, None);
                    scene.model.goes_without(None);
                    timed(Timed::Found(report));
                }
            }
        }
        if let Some(line) = speed.as_mut().and_then(|own| own.picture(worked)) {
            timed(Timed::Line(line));
        }
        // Take all that has come meanwhile, so that one picture shows the last of it; when
        // nothing moves, sleep until something is another one.
        loop {
            let there = coming.as_mut();
            let there = there.and_then(|own| own.is_there(|| card.free()));
            if let Some(next) = there {
                let next = next?;
                let is_same = next.is_same();
                // Another animation begins anew; people go on in another state.
                let lived = (next.playing() == playing).then_some(scene.lived);
                // The user's own view, not where a film just has the camera.
                let mut eye = scene.camera.eye();
                scene.film.leave(&mut eye);
                *seen = is_same.then(|| Before {
                    eye,
                    radius: scene.camera.radius,
                    lived,
                    rests: scene.rests,
                    held: scene.choice.held(),
                    marks: scene.marks_same(),
                });
                *kept = scene.opening.keeps(is_same);
                *slice = if is_same { scene.slice } else { SliceTool::default() };
                if matches!(next, Wanted::Made(_)) {
                    Ready { card, scene, about }.goes();
                }
                return Ok(Some(next));
            }
            let kept_back = if coming.is_none() { std::mem::take(later) } else { Vec::new() };
            let first = if changed || !kept_back.is_empty() {
                told.try_recv().ok()
            } else {
                let sleeps = scene.hover.waits();
                let looks = coming.is_some().then_some(next_scene::LOOKS);
                let sleeps =
                    sleeps.map_or(looks, |own| Some(looks.map_or(own, |looks| looks.min(own))));
                let first = match sleeps {
                    None => told.recv().map_err(|_| RecvTimeoutError::Disconnected),
                    Some(own) => told.recv_timeout(own),
                };
                late.wakes();
                match first {
                    Ok(first) => Some(first),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return Ok(None),
                }
            };
            for order in kept_back.into_iter().chain(first).chain(told.try_iter()) {
                let now = begins.elapsed().as_secs_f64();
                let is_new = match order {
                    Told::Does(Event::Close) => return Ok(None),
                    Told::Shows(next) => {
                        // Orders for one that is not shown any more.
                        later.retain(next_scene::is_for_any);
                        if let Some(own) = &mut coming {
                            own.asks(next);
                        } else {
                            let clicked = scene.marks_same().clicked.filter(|_| next.plays.is_same);
                            let free = card.free();
                            coming = Some(Coming::new(place, next, clicked, free));
                        }
                        false
                    }
                    own if coming.is_some() && !next_scene::is_for_the_one_before(&own) => {
                        later.push(own);
                        false
                    }
                    Told::Pulls([x, y]) => {
                        let press = Event::Press { button: Button::Left, x, y };
                        scene.pulls([x, y]) || scene.takes(press)
                    }
                    Told::Does(event) => {
                        let (is_pulled, ended) = scene.pulled(event);
                        if let Some((stand, way)) = ended {
                            timed(Timed::Pulled(stand, way));
                        }
                        let hovers = scene.hovers(event);
                        (is_pulled || scene.takes(event)) | hovers
                    }
                    Told::Plays(name) => scene.asks_for(name, now),
                    Told::Skips => scene.skips(),
                    Told::Slices(own) => {
                        scene.slices(own);
                        true
                    }
                    Told::Part(own) => {
                        scene.does(own);
                        true
                    }
                    Told::Chooses(own) => {
                        scene.choice.chosen = Some(own);
                        scene.told = Some(scene.choice.told(None));
                        true
                    }
                    Told::Marks(own) => {
                        scene.markers = ifo_lines::lines(&scene.ifo, scene.side, own);
                        true
                    }
                    Told::Hides(own) => {
                        scene.choice.hides(own);
                        scene.model.hides(&scene.choice.hidden);
                        scene.told = Some(scene.choice.told(None));
                        true
                    }
                    Told::Films(number) => scene.films(number, now),
                    Told::Opens(own) => {
                        scene.opens(own).into_iter().for_each(&says);
                        true
                    }
                    Told::Under(own) => scene.under(own),
                    Told::Row(own) => {
                        scene.chooses(own).into_iter().for_each(&says);
                        true
                    }
                    Told::Rests(own) => {
                        scene.rests = own;
                        false
                    }
                    Told::Frames(many) => {
                        scene.rests = true;
                        let second = scene.lived + f64::from(many) / clock::FRAMES;
                        // Back from its start one comes to its end.
                        let is_before = many < 0 && second < living::FIRST;
                        let end = loops.filter(|own| is_before && own.length > 0.0);
                        let second = end.map_or(second, |own| own.length + second.min(0.0));
                        scene.lived = second.max(living::FIRST);
                        true
                    }
                    Told::Goes(second) => {
                        (scene.rests, scene.lived) = (true, second.max(living::FIRST));
                        true
                    }
                    Told::Names => true,
                    Told::Sees(own) => {
                        let before = scene.model.at_home();
                        wishes.take(own);
                        scene.sees(*wishes)?;
                        let now = scene.model.at_home().filter(|own| Some(own) != before.as_ref());
                        now.into_iter().for_each(says);
                        true
                    }
                    Told::Saves(name) => {
                        // Drawn anew: what is shown already may be gone from the card.
                        scene.draw_in_window()?;
                        says(saved::save(&card, scene.camera.size.map(|own| own as i32), &name));
                        false
                    }
                    Told::Keeps(to) => {
                        scene.draw_in_window()?;
                        saved::keep(&card, scene.camera.size.map(|own| own as i32), to);
                        false
                    }
                    Told::Copies(owner) => {
                        scene.draw_in_window()?;
                        let size = scene.camera.size.map(|own| own as i32);
                        says(saved::copy(&card, size, owner));
                        false
                    }
                    Told::Counts(is_on) => {
                        *speed = is_on.then(Speed::new);
                        let line = if is_on { speed::NOTHING_YET } else { "" };
                        timed(Timed::Line(line.into()));
                        false
                    }
                    // Not both at one time: they would measure each other.
                    Told::Watches(_) | Told::FindsLimit if scene.finder.is_some() => false,
                    Told::FindsLimit if scene.trace.is_some() => false,
                    Told::FindsLimit => {
                        let goal = trace::refresh(place.pointer()).unwrap_or(1000.0 / 60.0);
                        scene.finds_limit(goal)?;
                        timed(Timed::Looks("Looking for the bottleneck: watching".into()));
                        true
                    }
                    Told::Watches(true) => {
                        let goal = trace::refresh(place.pointer()).unwrap_or(1000.0 / 60.0);
                        scene.trace = Some(Trace::new(goal)?);
                        false
                    }
                    Told::Watches(false) => {
                        if let Some(own) = scene.trace.take() {
                            let (line, report) = own.told();
                            timed(Timed::Watched(line, report));
                        }
                        false
                    }
                    Told::Waits(own) => {
                        *waits = own;
                        paced.takes(own);
                        false
                    }
                };
                wanted |= is_new;
            }
            wanted |= scene.looks_under();
            changed |= wanted;
            if scene.told.as_ref().is_some_and(|own| own.chosen.is_some()) {
                scene.markers = ifo_lines::lines(&scene.ifo, scene.side, None); // one at a time
            }
            scene.told.take().into_iter().for_each(picked);
            scene.piece.take().into_iter().for_each(|own| timed(Timed::About(own)));
            let is_gone = scene.model.is_gone();
            if gone.replace(is_gone) != Some(is_gone) {
                timed(Timed::Gone(is_gone));
            }
            scene.tree.take().into_iter().for_each(|own| timed(Timed::Tree(own)));
            scene.says.take().into_iter().for_each(|own| says(own.into()));
            scene.hint.take().into_iter().for_each(says);
            if scene.opening.now != open {
                open = scene.opening.now;
                opened(open);
            }
            if changed {
                settling =
                    if wanted || scene.prepares() { SETTLES } else { settling.saturating_sub(1) };
                break;
            }
        }
    }
}
