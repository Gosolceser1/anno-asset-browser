//! The numbers of one thing as Python packs them, one after the other.
use crate::figures::Walker;
use crate::motion::Link;
use crate::unit_scale::Size;

pub struct Packed<'a>(pub &'a [f64]);

impl Packed<'_> {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn one(&mut self) -> Option<f64> {
        let (&first, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(first)
    }

    pub fn some<const N: usize>(&mut self) -> Option<[f64; N]> {
        let (first, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*first)
    }

    pub fn flag(&mut self) -> Option<bool> {
        Some(self.one()? != 0.0)
    }

    pub fn count(&mut self) -> Option<usize> {
        crate::number(self.one()?)
    }

    /// A number in a list, below 0 for none.
    pub fn maybe(&mut self) -> Option<Option<usize>> {
        Some(crate::number(self.one()?))
    }

    /// How many there are, and then each of them.
    pub fn many<T>(&mut self, mut one: impl FnMut(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        (0..self.count()?).map(|_| one(self)).collect()
    }

    pub fn walker(&mut self) -> Option<Walker> {
        Some(Walker { timeline: self.maybe()?, night: self.maybe()? })
    }

    pub fn link(&mut self) -> Option<Link> {
        Some(Link {
            world: self.some()?,
            back: self.some()?,
            still: self.some()?,
            offset: self.some()?,
            offset_speed: self.one()?,
            offset_turns: self.flag()?,
            axis: if self.flag()? { Some(self.some()?) } else { None },
            angle: self.one()?,
            speed: self.one()?,
            oscillation: self.one()?,
        })
    }

    pub fn size(&mut self) -> Option<Size> {
        Some(Size {
            is_117: self.flag()?,
            rule: self.some()?,
            world: self.some()?,
            center: self.some()?,
            extent: self.some()?,
        })
    }
}
