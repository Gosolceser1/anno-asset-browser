//! One picture, pass after pass.
use anno_effects::shape::HOME;
use anno_files::game::{Game, Which};
use anno_files::ghost_noise::GhostNoise;
use anno_render::behind::Behind;
use anno_render::build_grid::{Seen, Tiles};
use anno_render::collapse::{self, Collapse};
use anno_render::depth_blur::{self, DepthBlur};
use anno_render::dust_shade::Falls;
use anno_render::gl::FRAMEBUFFER;
use anno_render::gl::Gl;
use anno_render::ground::{Area, Floor, Ground, Look};
use anno_render::hole::Hole;
use anno_render::lamp_shadows_117;
use anno_render::particles::Stands;
use anno_render::rings::{Flies, Rings};
use anno_render::shimmer_117;

use crate::camera::Matrix;
use crate::laid_grid::{Site, of_site};
use crate::limit::Without;
use crate::trace::mark;

use super::{GROUND, SETTLES, Scene};

/// What `builds_ahead` begins: the game, and what its shaders have of its own.
type Ahead<'a> =
    (Which, Option<&'a lamp_shadows_117::Texts>, Option<&'a str>, Option<&'a collapse::Texts>);

impl Scene {
    /// `draw`, on the window itself. What a new model makes ready (ripples, shadows) may have left
    /// a picture of its own as the place to draw to, and then the window would stay black.
    pub(super) fn draw_in_window(&mut self) -> Result<(), String> {
        self.model.gl().glBindFramebuffer(FRAMEBUFFER, 0);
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

    /// Whether that smoothing still waits for the pictures that it works in.
    pub(super) fn prepares(&self) -> bool {
        let size = self.camera.size.map(|own| own as i32);
        let own = self.finish.over_time.as_ref().filter(|_| self.is_over_time());
        own.is_some_and(|own| !size.contains(&0) && !own.is_prepared(size))
    }

    /// Begin what other objects of this game need of the card, or end one of it; false: none is left (`ahead`).
    pub fn builds_ahead(&self, begins: Option<Ahead>) -> bool {
        if let Some((which, lamps, burnt, collapse)) = begins {
            self.model.prepares(which, lamps, burnt, collapse);
        }
        self.model.finishes()
    }

    /// Let all of it fall as the *game* takes a building away, at that *time* of its shader (0 to 1.5), until the pieces are
    /// moved again: for a look at the pass alone, without what a show adds (`--check .. --falls <time>`).
    pub fn falls(&mut self, game: &Game, time: f64) -> Result<(), String> {
        let texts = collapse::Texts::read(game)?;
        let is_shadowed = texts.casts();
        self.model.has_collapse(texts, &GhostNoise::read(game)?)?;
        // Only the picture on the ground stays: a floor or a landing stage that lies there is of the model and goes, too.
        let falling = self.pieces.drawn_by(|block| self.model.is_body(block));
        let many = self.pieces.blocks.len();
        let own = |piece: &usize| *piece < many && !self.pieces.bodies.contains(piece);
        let all: Vec<usize> = falling.into_iter().filter(own).collect();
        // Anno 117 draws the building besides, and it fades meanwhile: here evenly.
        let faded = if is_shadowed { 1.0 } else { (time / 1.5).clamp(0.0, 1.0) };
        let mut poses = vec![HOME; self.pieces.blocks.len()];
        all.iter().for_each(|&own| poses[own].faded = faded);
        self.model.take(&self.pieces, &poses, None, &[], None)?;
        let ends = |axis: usize| {
            let rooms = all.iter().map(|&own| &self.pieces.blocks[own]);
            let low = rooms.clone().map(|own| own.low[axis]).fold(f64::MAX, f64::min);
            (low, rooms.map(|own| own.high[axis]).fold(f64::MIN, f64::max))
        };
        let [x, y, z] = [ends(0), ends(1), ends(2)];
        let ground = self.level();
        let stands = [(x.0 + x.1) / 2.0, ground, (z.0 + z.1) / 2.0, 0.0];
        let extents = [x, y, z].map(|(low, high)| (high - low) / 2.0);
        let pieces = all.iter().map(|&own| own as u32).collect();
        self.model.collapses(&[Collapse { pieces, time, stands, extents, ground }]);
        Ok(())
    }

    #[cfg(test)]
    pub fn has_lava(&self) -> bool {
        self.model.has_lava()
    }

    /// What the style check found of the pictures on it (`style_view::marks`), for `Sees::Judges`. Called by the window
    /// once it asks for it; `--check` gives it with the model.
    #[allow(dead_code)]
    pub fn is_judged(&mut self, own: std::sync::Arc<anno_files::style_marks::Marks>) {
        self.model.is_judged(own);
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
        let into = self.model.gl().bound_frame();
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
        self.model.has_samples((!self.wishes.is_plain()).then_some(samples));
        let (is_shown, is_plain) = (self.wishes.dust, self.wishes.is_plain());
        self.model.holds_sun = (self.holds_sun(), self.last.unwrap_or(0.0));
        let flying = self.debris.poses().filter(|_| is_shown && !is_plain);
        let above = self.battery.casts().filter(|_| !is_plain);
        let casts = flying.into_iter().chain(above).collect();
        // Shadows that wander with the camera would spoil a show or a film.
        self.model.shine(&projection, &view, size, casts, |step| mark(&mut self.trace, step))?;
        self.shines_hand((&projection, &view), size)?;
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
            self.draws_hand(&projection, &view)?;
            self.plain.end(self.model.gl(), into)?;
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
        self.lays_grid(&projection, &view, false)?;
        // As in the games: first all that is solid, then what one looks through, then the smoke.
        let rest = self.model.draw(&projection, &view)?;
        self.lays_grid(&projection, &view, true)?;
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
        self.draws_hand(&projection, &view)?;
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
                bright,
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
        (self.model.bright, self.model.unlit) = (bright, self.finish.direct());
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

    /// How high the ground is.
    pub(super) fn level(&self) -> f64 {
        if self.ground == 0.0 { self.block.low[1].max(0.0) } else { self.ground }
    }

    /// How much of the ground is there: it goes with what a show takes away or with what is too far
    /// away.
    fn ground_there(&self) -> f64 {
        let faded: f64 = self.poses.iter().map(|own| own.faded).sum();
        let gone = match self.show {
            Some(_) => faded / self.poses.len().max(1) as f64,
            None => 0.0,
        };
        (1.0 - gone) * f64::from(self.model.there())
    }

    /// The grid that the game lays while one builds; false: another one is wanted, or it is not
    /// known.
    fn has_game_grid(&self) -> bool {
        let is_wanted = self.wishes.grid.is_some_and(Look::is_of_game);
        is_wanted && self.grid.is_some() && !self.wishes.is_plain()
    }

    /// While one builds here: the grid of the game around that *site*, drawn where the game draws
    /// it, over the walls in Anno 1800. None: one builds no more.
    pub fn builds_on(&mut self, site: Option<Site>) {
        self.site = self.of_grid.as_ref().zip(site).and_then(|(own, site)| of_site(own, site));
    }

    /// Draw it into the scene: before the model, or after its solid parts (*over*) while one
    /// builds.
    fn lays_grid(&mut self, projection: &Matrix, view: &Matrix, over: bool) -> Result<(), String> {
        let is_due = if over { self.site.is_some() } else { self.has_game_grid() };
        if !is_due || self.site.is_some() != over {
            return Ok(());
        }
        let seen = Seen {
            projection,
            view,
            level: self.level(),
            unshaded: self.model.unshaded(),
            there: self.ground_there() * (1.0 - self.opening.how_open()),
            over,
        };
        if let Some(laid) = &self.site {
            return self.grids.draw(self.model.gl(), laid, &seen);
        }
        let Some(laid) = &mut self.grid else { return Ok(()) };
        if let Tiles::Quarters { slanted } = &mut laid.tiles {
            *slanted = self.wishes.grid == Some(Look::Slanted);
        }
        self.grids.draw(self.model.gl(), laid, &seen)
    }

    /// The ground grid as the camera sees it.
    fn floor(&self, projection: &Matrix, view: &Matrix, size: [i32; 2]) -> Option<Floor> {
        let of_game = self.has_game_grid();
        let has_grid = self.wishes.grid.is_some();
        // Without a grid the end of a region's ground still has to know where it lies.
        let look = self.wishes.grid.or((!self.cover.is_empty()).then_some(Look::Quiet))?;
        let look = if look.is_of_game() && !of_game { Look::Quiet } else { look };
        // Anno 1800 shows the ground that a building works on by the edge of its grid.
        let is_1800 = self.grid.as_ref().is_some_and(|own| own.tiles == Tiles::Squares);
        let area = if of_game && is_1800 { Area::default() } else { self.area.clone() };
        // It steps back while the building is taken apart.
        let (middle, radius) = self.opening.laid_out(&self.block);
        let ground = Ground {
            look,
            middle,
            radius,
            level: self.level(),
            plot: self.plot.clone(),
            area,
            cover: self.cover.clone(),
            marked: self.wishes.plot,
            opened: self.opening.how_open(),
            there: self.ground_there(),
            width: 1.0,
            axes: self.wishes.signs,
        };
        let floor = ground.floor(GROUND, projection, view, size)?;
        Some(if has_grid { floor } else { floor.bare() })
    }
}
