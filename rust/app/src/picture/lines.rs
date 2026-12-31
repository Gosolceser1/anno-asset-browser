//! What is drawn over the picture: the frames around what is chosen.

use anno_crowd::boxes::Ends;
use anno_crowd::motion::alone::Place as Alone;
use anno_crowd::motion::named::Opened as Named;
use anno_effects::shape::Block;
use anno_render::gl::FRAMEBUFFER_BINDING;

use crate::camera::Matrix;
use crate::cuts::{self};
use crate::hover::{self};
use crate::ifo_lines::{self, Colored};
use crate::slice_tool::{self};
use crate::trace::mark;

use super::Scene;

impl Scene {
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
    pub(super) fn box_around(&self, opened: &Named, own: Alone) -> Option<Ends> {
        match own.thing.or(own.piece) {
            Some(number) => self.box_of(number),
            None => opened.box_of((own.part, own.unit), &opened.motion.offsets),
        }
    }

    /// The line around the part that is chosen, and the bones when they are wanted.
    pub(super) fn surrounds(
        &mut self,
        projection: &Matrix,
        view: &Matrix,
        size: [i32; 2],
    ) -> Result<(), String> {
        mark(&mut self.trace, "bones and the chosen part");
        if let Some(own) = &self.laying {
            self.model.lines((projection, view), &own.lines(self.side, self.level()))?;
        }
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
            // SAFETY: the functions are those of the context that is current in this thread; it
            // answers with one number, for which there is room.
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
}
