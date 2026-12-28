//! An effect of a game as the shows use it: how its file shows it, its particles and pictures.
use std::collections::HashMap;

use anno_files::coarser;
use anno_files::effect_pictures::{self, Pictures};
use anno_files::emitter::{Emitter, Look, fires};
use anno_files::game::{Game, Which};
use anno_files::rdp::Rdp;
use anno_render::gl::Gl;
use anno_render::particles::Particles;

use crate::colors::{self, Color};

pub struct Shipped {
    pub look: Look,
    pub effect: Rdp,
    /// How many times as large the file draws it.
    pub scale: f64,
    /// Where the file has it.
    pub stands: [f64; 3],
    /// The mean colour of what it shows before its tint.
    pub shows: Color,
    pictures: Vec<Option<Pictures>>,
    /// The shipped files of these.
    files: HashMap<String, Vec<u8>>,
}

impl Shipped {
    /// The effect *name* in the file *cfg*; None: its first one. One without colours is an error.
    pub fn read(game: &Game, cfg: &str, name: Option<&str>) -> Result<Self, String> {
        let own = fires(cfg, name, game).into_iter().next();
        let own = own.ok_or_else(|| format!("{cfg} has no {}", name.unwrap_or("effect")))?;
        let (own, shows) = Self::of(own.emitter, game)?;
        let shows = shows.ok_or_else(|| format!("{cfg}: no colours"))?;
        Ok(Self { shows, ..own })
    }

    /// All effects of the file *cfg*.
    pub fn all(game: &Game, cfg: &str) -> Result<Vec<Self>, String> {
        let found = fires(cfg, None, game);
        if found.is_empty() {
            return Err(format!("NOT FOUND: the effects of {cfg}"));
        }
        found.into_iter().map(|own| Self::of(own.emitter, game).map(|own| own.0)).collect()
    }

    /// It, and what it shows if that is known.
    pub fn of(own: Emitter, game: &Game) -> Result<(Self, Option<Color>), String> {
        let read = Rdp::read(&game.bytes(&own.file)?, game.effect_units()?);
        let mut effect = read.map_err(|why| format!("{}: {why}", own.file))?;
        if let Some(sheet) = &own.look.sheet {
            effect.texture_path.clone_from(sheet);
        }
        if game.which == Which::Anno117 {
            effect_pictures::play_lit_sheets(&mut effect);
        }
        let pictures = effect_pictures::pictures(&effect, game).materials;
        let names = pictures.iter().flatten().flat_map(|own| {
            [&own.normal, &own.albedo_ramp, &own.emissive_ramp, &own.motion]
                .into_iter()
                .flatten()
                .chain(own.light.iter().flatten())
                .chain([&own.color])
        });
        // At the lower levels of Texture both games take smaller ones, as for all pictures.
        let first = coarser::first(game);
        let read = |name: &String| {
            let file = coarser::file(name, first, |own| game.has(own));
            Some((name.clone(), game.bytes(&file).ok()?))
        };
        let files = crate::early_pictures::cut(game, names.filter_map(read).collect());
        // Anno 117 takes the colour from a ramp if there is one: its construct dust does.
        let first = pictures.iter().flatten().next();
        let first = first.map(|own| own.albedo_ramp.as_ref().unwrap_or(&own.color));
        let shows = first.and_then(|name| colors::of_effect(&effect, files.get(name)?));
        let (scale, stands) = (own.place.scale[1], own.place.position);
        let shown =
            Self { look: own.look, effect, scale, stands, shows: [1.0; 3], pictures, files };
        Ok((shown, shows))
    }

    /// Bring it to the card; its number for `particles::Stands`.
    pub fn add(&self, gl: &Gl, to: &mut Particles) -> Result<usize, String> {
        let mut left_out = Vec::new();
        let read = |path: &str| self.files.get(path).cloned();
        let (effect, cells) = (self.effect.clone(), self.look.pictures);
        let number = to.add(gl, effect, cells, &self.pictures, read, &mut left_out)?;
        for why in left_out {
            crate::window::say(&format!("NOT DRAWN: an effect, {why}"));
        }
        Ok(number)
    }

    /// Its pictures by their names, for `Particles::ahead`.
    pub fn files(&self) -> impl Iterator<Item = (&String, &Vec<u8>)> {
        self.files.iter()
    }

    /// The card has its pictures: they are not kept here too.
    pub fn is_on_card(&mut self) {
        self.files = HashMap::new();
    }

    /// The seconds of the effect after *seconds* of the show, and how long it plays in it.
    pub fn time(&self, seconds: f64) -> f64 {
        seconds / self.look.speed
    }

    pub fn lasts(&self) -> f64 {
        self.effect.duration() * self.look.speed
    }
}

/// Something at *place*, *scale* times as large, *tall* of that upward, and turned by *turn*:
/// column by column.
pub fn placed(place: [f64; 3], scale: f64, turn: f64, tall: f64) -> [f64; 16] {
    let (sin, cos) = turn.sin_cos();
    let (sin, cos, [x, y, z]) = (sin * scale, cos * scale, place);
    [
        cos,
        0.0,
        -sin,
        0.0, //
        0.0,
        scale * tall,
        0.0,
        0.0, //
        sin,
        0.0,
        cos,
        0.0, //
        x,
        y,
        z,
        1.0,
    ]
}
