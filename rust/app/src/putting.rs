//! Puts meshes where they stand: their corners in the picture's space, the triangles of each look,
//! and what the wind, the colours and the logos need of them. It reads the looks and writes only
//! what is its own, so many meshes can be put by all cores at once (`Stills::makes`).
use std::collections::HashMap;
use std::ops::Range;

use anno_files::game::Which;
use anno_files::ground::{Follow, Stands};
use anno_files::layers::RippleKind;
use anno_files::material::Material;
use anno_files::rdm::{self, Mesh};
use anno_files::surface::Mapping;
use anno_render::matrix::{dot, moved, unit};
use anno_render::scene::Block;
use anno_render::{layered, looks};

use crate::hanging_sheets::sheets;
use crate::model::{COLORED_EACH, EACH, colored, is_mirrored, mapped, upright};
use crate::stills::Tinted;
use crate::swaying::{Planted, Swaying};

/// What is there so far, as `Model` has it.
pub struct Putting<'a> {
    pub looks: &'a [Material],
    pub numbers: Vec<f32>,
    pub first_like: Vec<u32>,
    pub records: Vec<Range<u32>>,
    pub record_names: Vec<String>,
    pub blocks: Vec<Block>,
    pub colors: Vec<f32>,
    pub swaying: Swaying,
    pub tinted: Vec<Tinted>,
    pub low: [f64; 3],
    pub high: [f64; 3],
    pub depth: f64,
    /// For the journal: only the thread that opens the object writes there.
    pub told: Vec<String>,
}

impl<'a> Putting<'a> {
    /// Nothing is there yet.
    pub fn of(looks: &'a [Material]) -> Self {
        Self {
            looks,
            numbers: Vec::new(),
            first_like: Vec::new(),
            records: Vec::new(),
            record_names: Vec::new(),
            blocks: Vec::new(),
            colors: Vec::new(),
            swaying: Swaying::default(),
            tinted: Vec::new(),
            low: [f64::INFINITY; 3],
            high: [f64::NEG_INFINITY; 3],
            depth: 0.0,
            told: Vec::new(),
        }
    }

    /// Put the meshes of *own* there, whose groups have the looks *worn* by their numbers. *deep*:
    /// how deep they reach is noted; else only what follows the ground is asked where it stands.
    pub fn puts(
        &mut self,
        (own, worn): (&rdm::Model, &Range<usize>),
        matrix: &[f64; 16],
        (stands, which): (Stands, Which),
        deep: bool,
    ) {
        let mirrored = is_mirrored(which);
        let mine = &self.looks[worn.clone()];
        let follows: Vec<_> = mine.iter().map(|own| own.follow).collect();
        let drawn: Vec<_> = mine.iter().map(looks::is_seen).collect();
        let look =
            |slot: usize| drawn.get(slot).is_some_and(|own| *own).then_some(worn.start + slot);
        let goes =
            |own: &rdm::Group| follows.get(own.material as usize).is_some_and(Option::is_some);
        for mesh in &own.meshes {
            let corner = self.numbers.len() / EACH;
            let asks = deep || mesh.groups.iter().any(goes);
            let stood =
                if asks { self.stood(mesh, &follows, matrix, (stands, which)) } else { Vec::new() };
            self.add_mesh((mesh, &stood), matrix, mirrored, look);
            self.sways(mesh, matrix, (worn, corner), mirrored);
        }
    }

    /// How much lower the ground has each corner of a *mesh*; empty: none of them. Notes how deep
    /// it reaches with what keeps its height. *follows*: how each of its materials follows the
    /// ground.
    pub fn stood(
        &mut self,
        mesh: &Mesh,
        follows: &[Option<Follow>],
        matrix: &[f64; 16],
        (own, which): (Stands, Which),
    ) -> Vec<f64> {
        let height = |at: usize| moved(matrix, mesh.positions[at].map(f64::from))[1];
        let mut lowered = Vec::new();
        for group in &mesh.groups {
            let first = group.first as usize;
            let corners = mesh.indices.get(first..first + group.count as usize);
            let corners = corners.unwrap_or_default().iter().map(|&at| at as usize);
            let follow = follows.get(group.material as usize).copied().flatten();
            // Without colors nothing says how much a corner follows: it keeps its height.
            let follow =
                follow.filter(|own| !mesh.colors.is_empty() || !own.is_weighted && !own.has_pivots);
            let (mut keeps, mut lowest) = (follow.is_none(), 0.0_f64);
            for at in corners {
                let y = height(at);
                lowest = lowest.min(y);
                let Some(follow) = follow else { continue };
                let color = mesh.colors.get(at).copied().unwrap_or([0; 4]);
                let [drop, weight] = own.lowers(follow, color, which, y, matrix[13]);
                keeps |= weight < 1.0;
                if drop != 0.0 {
                    lowered.resize(mesh.positions.len(), 0.0);
                    lowered[at] = drop;
                }
            }
            if keeps && !own.goes_along {
                self.depth = self.depth.max(-lowest);
            }
        }
        lowered
    }

    /// Note which corners of *mesh* are of a plant, or have ripples of the wind. *worn*: its looks;
    /// *first*: its first corner.
    pub fn sways(
        &mut self,
        mesh: &Mesh,
        matrix: &[f64; 16],
        (worn, first): (&Range<usize>, usize),
        mirrored: bool,
    ) {
        let side = if mirrored { -1.0 } else { 1.0 };
        let stands = Planted { mesh, matrix, side, first };
        for group in &mesh.groups {
            let Some(at) = worn.clone().nth(group.material as usize) else { continue };
            let look = &self.looks[at];
            let own = mesh.indices.iter().skip(group.first as usize).take(group.count as usize);
            let Some(sway) = &look.sway else {
                if let Some(ripples) = &look.layers.ripples {
                    let sheets = match ripples.kind {
                        RippleKind::Model { mesh_intensity, .. } if mesh_intensity != 0.0 => {
                            let corners: Vec<u32> = own.clone().copied().collect();
                            let rows = upright(matrix).0;
                            let normal = |at: u32| {
                                let own = mesh.normals.get(at as usize).copied();
                                let own = own.unwrap_or_default().map(f64::from);
                                unit(rows.map(|row| dot(row, own)))
                            };
                            sheets(&corners, |at| stands.place(at as usize), normal)
                        }
                        _ => HashMap::new(),
                    };
                    self.swaying.add_ripples(ripples.kind, &stands, own.copied(), &sheets);
                }
                continue;
            };
            self.swaying.add(sway, &stands, own.clone().copied());
            // prop_decal_detail.fx: the colours of its corners, which are stored blue first.
            if let Some(share) = look.object_color {
                for &corner in own.clone() {
                    let Some(&[blue, green, red, _]) = mesh.colors.get(corner as usize) else {
                        continue;
                    };
                    let color = [red, green, blue].map(|own| f32::from(own) / 255.0 * share as f32);
                    self.swaying.colors(first + corner as usize, color, true);
                }
            }
            if look.tint.is_some() && look.effect.ends_with("prop_plant.fx") {
                let places = own.map(|&corner| {
                    let place = mesh.positions[corner as usize].map(f64::from);
                    let [x, _, z, _] = moved(matrix, place);
                    (first + corner as usize, [x, z])
                });
                self.tinted.push((at, places.collect()));
            }
        }
    }

    /// Turn, tile and move the texture places of *mesh*, whose corners begin with *before*, as its
    /// materials say (ApplyUVTransform).
    fn map_places(&mut self, mesh: &Mesh, before: u32, material: impl Fn(usize) -> Option<usize>) {
        let of = |group: &rdm::Group| {
            self.looks.get(material(group.material as usize)?)?.surface.mapping
        };
        let maps: Vec<Option<Mapping>> = mesh.groups.iter().map(of).collect();
        if maps.iter().all(Option::is_none) {
            return;
        }
        let shared = mapped(mesh, &maps, |corner, [u, v]| {
            let own = (before + corner) as usize * EACH + 3;
            self.numbers[own..own + 2].copy_from_slice(&[u, v]);
        });
        if shared > 0 {
            self.told.push(format!(
                "NOT DRAWN: {shared} corners have two materials that place their textures differently"
            ));
        }
    }

    /// The corners from *first* on have these *places* on the logo of an owner.
    pub fn shows_logos(&mut self, first: usize, places: &[[f32; 2]]) {
        let end = (first + places.len()) * COLORED_EACH;
        if self.colors.len() < end {
            self.colors.resize(end, 0.0);
        }
        let rows = self.colors[first * COLORED_EACH..].as_chunks_mut::<COLORED_EACH>().0;
        for (row, place) in rows.iter_mut().zip(places) {
            if row[1] == 0.0 {
                *row = colored([u8::MAX; 4]);
            }
            row[2..4].copy_from_slice(place);
        }
    }

    /// *mirrored*: x is turned round, and with it the way in which the corners of a triangle
    /// follow each other. *material*: the number of a slot's look, None: it is not drawn.
    pub fn add_mesh(
        &mut self,
        (mesh, lowered): (&Mesh, &[f64]),
        matrix: &[f64; 16],
        mirrored: bool,
        material: impl Fn(usize) -> Option<usize>,
    ) {
        let side = if mirrored { -1.0 } else { 1.0 };
        let (normals, turned) = upright(matrix);
        let turns = mirrored != turned;
        let before = (self.numbers.len() / EACH) as u32;
        let asks = |own: usize| self.looks.get(own).is_some_and(layered::asks_for_colors);
        let groups = mesh.groups.iter().filter_map(|own| material(own.material as usize));
        if !mesh.colors.is_empty() && groups.into_iter().any(asks) {
            self.colors.resize(before as usize * COLORED_EACH, 0.0);
            self.colors.extend(mesh.colors.iter().flat_map(|&own| colored(own)));
        }
        let shows = |own: usize| self.looks.get(own).is_some_and(|own| own.logo.is_some());
        let mut groups = mesh.groups.iter().filter_map(|own| material(own.material as usize));
        if groups.any(shows) {
            self.shows_logos(before as usize, &mesh.second_uvs);
        }
        let (mut low, mut high) = (self.low, self.high);
        self.numbers.extend(mesh.positions.iter().enumerate().flat_map(|(at, &corner)| {
            let [x, y, z, _] = moved(matrix, corner.map(f64::from));
            let y = y - lowered.get(at).copied().unwrap_or(0.0);
            let place = [side * x as f32, y as f32, z as f32];
            let normal = mesh.normals.get(at).copied().unwrap_or([0.0; 3]).map(f64::from);
            let [across, up, out] = unit(normals.map(|row| dot(row, normal))).map(|own| own as f32);
            for axis in 0..3 {
                low[axis] = low[axis].min(f64::from(place[axis]));
                high[axis] = high[axis].max(f64::from(place[axis]));
            }
            let [x, y, z] = place;
            let [u, v] = mesh.uvs.get(at).copied().unwrap_or([0.0; 2]);
            [x, y, z, u, v, side * across, up, out]
        }));
        (self.low, self.high) = (low, high);
        self.map_places(mesh, before, &material);
        let start = self.first_like.len() as u32 / 3;
        for group in &mesh.groups {
            let Some(material) = material(group.material as usize) else { continue };
            let begins = self.first_like.len() as u32;
            let (mut low, mut high) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
            let own = mesh.indices.iter().skip(group.first as usize).take(group.count as usize);
            self.first_like.extend(own.map(|&number| before + number));
            for corners in self.first_like[begins as usize..].chunks_exact_mut(3) {
                if turns {
                    corners.swap(1, 2);
                }
            }
            for &number in &self.first_like[begins as usize..] {
                let place = &self.numbers[number as usize * EACH..][..3];
                for axis in 0..3 {
                    low[axis] = low[axis].min(place[axis]);
                    high[axis] = high[axis].max(place[axis]);
                }
            }
            let (low, high) = (low.map(f64::from), high.map(f64::from));
            self.blocks.push(Block {
                material,
                corners: begins..self.first_like.len() as u32,
                copies: None,
                middle: std::array::from_fn(|axis| 0.5 * (low[axis] + high[axis])),
            });
        }
        let end = self.first_like.len() as u32 / 3;
        if start < end {
            self.records.push(start..end);
            self.record_names.push(mesh.name.clone());
        }
    }
}
