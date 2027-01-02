//! Figures on their way to the card, a picture or a material at a time: what comes while a show
//! plays must not hold it up. The card fetches each picture by itself (`anno_render::fetched`).
use std::collections::HashSet;
use std::ffi::c_void;

use anno_files::material::Material as Look;
use anno_render::looks::{Looks, Shared};
use anno_render::renderer::Renderer;
use anno_render::scene::{Corners, Material, Stream};

use crate::card::address;
use crate::figure::Figure;
use crate::guns::Joined;

pub struct Bringing {
    pub renderer: Renderer,
    looks: Looks,
    /// The pictures that come before the materials that need them, each with its figure.
    ahead: Vec<(usize, String)>,
    materials: Vec<Material>,
    /// The driver has all of it and builds the programs.
    is_begun: bool,
}

impl Bringing {
    /// In the thread of a Card, whose context stays current there.
    pub fn new(figures: &[&Figure]) -> Result<Self, String> {
        let find = |name: &str| address(name).map_or(std::ptr::null(), |own| own.cast::<c_void>());
        // SAFETY: as the function asks: the context of a Card is current and stays so on this
        // thread.
        let renderer = unsafe { Renderer::beside(&find) }?;
        let mut looks = Looks::new(renderer.gl(), None).ok_or("no texture")?;
        looks.textures.fetches = true;
        let mut known = HashSet::new();
        let mut ahead = Vec::new();
        for (at, own) in figures.iter().enumerate() {
            let large =
                |look: &Look| [look.diffuse.clone(), look.normal.clone(), look.metallic.clone()];
            let names = own.looks.iter().flat_map(large).flatten();
            ahead.extend(names.filter(|name| known.insert(name.clone())).map(|name| (at, name)));
        }
        Ok(Self { renderer, looks, ahead, materials: Vec::new(), is_begun: false })
    }

    /// Bring one more thing of the same *figures*, *what* they are for the log; false: the card has
    /// all, and `ends` follows once it is built.
    pub fn goes_on(&mut self, figures: &[&Figure], what: &str) -> Result<bool, String> {
        if let Some((at, name)) = self.ahead.pop() {
            let alone = Look { diffuse: Some(name), ..Look::default() };
            self.material(figures[at], &alone);
            return Ok(true);
        }
        let mut all = figures.iter().flat_map(|own| own.looks.iter().map(move |look| (own, look)));
        if let Some((own, look)) = all.nth(self.materials.len()) {
            let made = self.material(own, look);
            self.materials.push(made);
            return Ok(true);
        }
        if !self.is_begun {
            self.is_begun = true;
            self.begins(figures, what)?;
            return Ok(true);
        }
        Ok(false)
    }

    fn material(&mut self, own: &Figure, look: &Look) -> Material {
        self.looks.owner = own.owner;
        let waters = anno_files::water::Waters::default(); // none of them has water
        let shared = Shared { waters: &waters, rules: &own.rules, rooms: None, has_stone: false };
        self.looks.material(self.renderer.gl(), look, &shared, |name| own.pictures.get(name))
    }

    /// One behind the other as one model.
    fn begins(&mut self, figures: &[&Figure], what: &str) -> Result<(), String> {
        for name in &self.looks.left_out {
            crate::window::say(&format!("NOT DRAWN: the texture {name} of {what}"));
        }
        let (mut all, mut materials, mut bones) = (Joined::default(), 0, 0);
        for own in figures {
            all.add(own, materials, bones);
            (materials, bones) = (materials + own.looks.len(), bones + own.bones);
        }
        let more = [Stream { numbers: &all.more, attributes: &crate::shown::MORE_BONES }];
        let corners = Corners {
            skinned: true,
            numbers: &all.numbers,
            first_like: &all.first_like,
            more: if all.more.is_empty() { &[] } else { &more },
            ..Corners::default()
        };
        self.renderer.surface_shader =
            figures.iter().find_map(|own| own.surface.as_deref()).cloned();
        self.renderer.begins(&corners, all.blocks, std::mem::take(&mut self.materials))
    }

    pub fn is_begun(&self) -> bool {
        self.is_begun
    }

    /// Whether `ends` has nothing to wait for.
    pub fn is_built(&self) -> bool {
        self.renderer.is_built()
    }

    pub fn ends(mut self) -> Result<Renderer, String> {
        self.renderer.ends()?;
        Ok(self.renderer)
    }
}
