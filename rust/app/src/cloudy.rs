//! The clouds of Anno 1800 on the card, whose shadows drift over the model: app/gl_cloud_shadow_1800.py.
use anno_files::cloud_shadow_1800::Clouds;
use anno_files::game::Game;
use anno_files::wind::Wind;
use anno_render::gl::{Gl, TEXTURE_2D, TEXTURE0};
use anno_render::scene::{Settings, Value};
use anno_render::textures::Textures;
use anno_render::usual;

const MAP: &str = "u_cloud_map";

/// The clouds of a light, and the file of their picture.
#[derive(Clone)]
pub struct Read(Clouds, Vec<u8>);

impl Read {
    pub fn of(game: &Game, light: &str) -> Result<Self, String> {
        let own = Clouds::read(game, light)?;
        let picture = game.bytes(&own.picture)?;
        Ok(Self(own, picture))
    }
}

pub struct Cloudy {
    clouds: Clouds,
    texture: u32,
    unit: u32,
    /// cCloudShadowsDeltas now.
    moved: [f64; 4],
}

impl Cloudy {
    /// None: the picture is in no known form.
    pub fn new(gl: &Gl, Read(clouds, picture): Read) -> Option<Self> {
        let texture = Textures::new(gl, None).shipped(gl, &picture)?;
        Some(Self { clouds, texture, unit: usual::unit(MAP)?, moved: [0.0; 4] })
    }

    /// Their picture, and the same settings, for what binds it itself.
    pub fn for_smoke(&self) -> (u32, Settings) {
        (self.texture, self.numbers())
    }

    /// Where the *wind* has them at that second.
    pub fn step(&mut self, wind: &mut Wind, seconds: f64) {
        self.moved = self.clouds.moved(wind.blown(seconds));
    }

    pub fn settings(&self, gl: &Gl) -> Settings {
        unsafe {
            (gl.glActiveTexture)(TEXTURE0 + self.unit);
            (gl.glBindTexture)(TEXTURE_2D, self.texture);
            (gl.glActiveTexture)(TEXTURE0);
        }
        self.numbers()
    }

    fn numbers(&self) -> Settings {
        let four = |own: [f64; 4]| Value::Floats(4, own.map(|own| own as f32).to_vec());
        vec![
            ("u_cloud_on".into(), Value::Ints(1, vec![1])),
            ("u_cloud_scales".into(), four(self.clouds.scales)),
            ("u_cloud_form".into(), four(self.clouds.form)),
            ("u_cloud_moved".into(), four(self.moved)),
        ]
    }
}
