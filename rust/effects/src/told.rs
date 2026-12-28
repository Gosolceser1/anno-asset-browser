//! The numbers of a show as Python hands them over, one after the other (app/rust_flight.py).
use std::sync::Arc;

use crate::air::Air;
use crate::clock::Times;
use crate::coming::{self, Comer, Coming, Site};
use crate::flight::{Flight, Piece};
use crate::ground::{Ground, Hit, Moves};
use crate::leaving::{Kind, Leaving, make};
use crate::rise::Rise;
use crate::scene::{Mover, Scene, Storey, Strike, Throw};
use crate::shape::{Block, HOME, Pose, Way};
use crate::sweep::Sweep;

/// Either of the two shows: taking apart, or assembling.
pub enum Pieces {
    Apart(Flight),
    Together(Rise),
}

/// One of them, and its times once they are known.
pub struct Show {
    pub pieces: Pieces,
    pub times: Option<Times>,
    pub air: Option<Air>,
}

impl Show {
    /// The Pose of each piece at the second *then* of the show, with that share of the way back.
    pub fn at(&self, then: f64, gone: f64, found: &mut Vec<Pose>) {
        match &self.pieces {
            Pieces::Apart(show) => show.at(then, gone, found),
            Pieces::Together(show) => show.at(then, found),
        }
    }

    /// What it does to who stands on the ground, and to the air: sweep.rs and air.rs.
    pub fn feels(&mut self, data: &[f64]) -> Option<()> {
        let mut numbers = Numbers::new(data);
        let (sweep, air) = (Sweep::told(&mut numbers)?, Air::told(&mut numbers)?);
        if !numbers.is_empty() {
            return None;
        }
        if let Pieces::Apart(show) = &mut self.pieces {
            show.sweep = sweep;
        }
        self.air = Some(air);
        Some(())
    }

    /// The Pose of who has their *feet* there, None in it when they are not moved.
    pub fn pushed(&self, seconds: f64, feet: &[Way]) -> Option<Vec<Option<Pose>>> {
        let times = self.times.as_ref()?;
        Some(match (&self.pieces, times.at(seconds)) {
            (Pieces::Apart(show), Some((then, gone))) => {
                feet.iter().map(|&own| show.push(then, gone, own, own)).collect()
            }
            _ => vec![None; feet.len()],
        })
    }

    /// Write down the wind (x, z) of all blows at these *places*; how fast the show runs then.
    pub fn blows(&self, seconds: f64, places: &[[f64; 2]], found: &mut [[f64; 2]]) -> Option<f64> {
        let (times, air) = (self.times.as_ref()?, self.air.as_ref()?);
        let still = matches!(self.pieces, Pieces::Apart(_)) && seconds > times.returns;
        let waves = if still { Vec::new() } else { air.waves(times.clock.played(seconds)) };
        for (own, &place) in found.iter_mut().zip(places) {
            *own = air.push(&waves, place);
        }
        Some(times.clock.runs(seconds))
    }

    /// (the second of the show that is seen then, the share of the way back that is over).
    pub fn moment(&self, seconds: f64) -> Option<(f64, f64)> {
        let times = self.times.as_ref()?;
        Some(match &self.pieces {
            Pieces::Apart(_) => times.moment(seconds),
            Pieces::Together(_) => (times.clock.played(seconds), 0.0),
        })
    }

    /// How far that *piece* is home after the share *gone* of the way back, None without one.
    pub fn home(&self, piece: usize, gone: f64) -> Option<f64> {
        match &self.pieces {
            Pieces::Apart(show) => show.home(piece, gone),
            Pieces::Together(_) => Some(0.0),
        }
    }

    /// The same as `at` after so many real *seconds*, once its times are known.
    pub fn shown(&self, seconds: f64, found: &mut Vec<Pose>) -> Option<()> {
        match self.times.as_ref()?.at(seconds) {
            Some((then, gone)) => self.at(then, gone, found),
            None => {
                let pieces = match &self.pieces {
                    Pieces::Apart(show) => &show.pieces,
                    Pieces::Together(show) => &show.pieces,
                };
                found.clear();
                found.resize(pieces.len(), HOME);
            }
        }
        Some(())
    }
}

const MOST: f64 = 1e7; // things of a kind: a larger number is none

pub struct Numbers<'a>(&'a [f64]);

impl<'a> Numbers<'a> {
    pub fn new(data: &'a [f64]) -> Self {
        Self(data)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn next(&mut self) -> Option<f64> {
        let (&first, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(first)
    }

    pub fn some<const N: usize>(&mut self) -> Option<[f64; N]> {
        let (own, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*own)
    }

    pub fn count(&mut self) -> Option<usize> {
        self.next().filter(|&value| (0.0..MOST).contains(&value)).map(|value| value as usize)
    }

    /// A number below *many*, None for -1.
    fn number(&mut self, many: usize) -> Option<Option<usize>> {
        match self.next()? {
            -1.0 => Some(None),
            value if value >= 0.0 && value < many as f64 => Some(Some(value as usize)),
            _ => None,
        }
    }

    fn block(&mut self) -> Option<Block> {
        Some(Block { low: self.some()?, high: self.some()? })
    }

    fn list<T>(&mut self, one: impl Fn(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        let many = self.count()?;
        (0..many).map(|_| one(self)).collect()
    }

    fn scene(&mut self) -> Option<Scene> {
        let (whole, ground, size, toward) =
            (self.block()?, self.next()?, self.next()?, self.some()?);
        let throws = self.list(|own| {
            let [up, out, spin] = own.some()?;
            Some(Throw { up, out, spin })
        })?;
        Some(Scene { whole, ground, size, toward, throws })
    }

    fn way(&mut self, scene: &Arc<Scene>) -> Option<Box<dyn Leaving>> {
        let kind = *Kind::ALL.get(self.count()?)?;
        let [starts, lasts, number, weight] = self.some()?;
        let (block, reach, stack) = (self.block()?, self.block()?, self.block()?);
        let [bare, storey] = self.some()?;
        let storeys = self.list(|own| {
            let [foot, number] = own.some()?;
            Some(Storey { foot, number })
        })?;
        let struck = match self.next()? {
            0.0 => None,
            placed => {
                let (hard, place, way): (f64, Way, Way) =
                    (self.next()?, self.some()?, self.some()?);
                Some(Strike { hard, place: (placed == 2.0).then_some(place), way })
            }
        };
        let (storey, bare) = (storey as usize, bare != 0.0);
        let mover = Mover { number, weight, block, reach, stack, storeys, storey, bare, struck };
        make(kind, &mover, scene, starts, lasts)
    }

    fn ground(&mut self, ways: usize) -> Option<Ground> {
        let moves = match self.count()? {
            0 => Moves::Nothing,
            1 => Moves::Quaking(self.next()?),
            2 => Moves::Stormy,
            3 => {
                let [begins, crash, falls] = self.some()?;
                Moves::Weightless { begins, crash, falls }
            }
            4 => {
                let (lifts, [rises, slams, hammers]) = (self.some()?, self.some()?);
                Moves::Hauled { lifts, rises, slams, hammers }
            }
            5 => self.number(ways)?.map_or(Moves::Nothing, Moves::Sagging),
            6 => Moves::Whirled,
            7 => Moves::Lifted,
            8 => Moves::Sucked,
            _ => return None,
        };
        let (pivot, half, ends) = (self.some()?, self.next()?, self.next()?);
        let hits = self.list(|own| {
            let [at, hard, x, z] = own.some()?;
            Some(Hit { at, hard, x, z })
        })?;
        Some(Ground { moves, pivot, half, ends, hits })
    }

    fn pieces(&mut self, ways: usize) -> Option<Vec<Piece>> {
        let many = self.count()?;
        (0..many)
            .map(|_| {
                let (block, way) = (self.block()?, self.number(ways)?);
                let (uncut, rides) = (self.next()? != 0.0, self.number(many)?);
                Some(Piece { block, way, uncut, rides })
            })
            .collect()
    }

    fn comes(&mut self, site: &Arc<Site>) -> Option<Box<dyn Coming>> {
        let kind = *coming::Kind::ALL.get(self.count()?)?;
        let [starts, lasts, number, weight] = self.some()?;
        let (block, reach, storey) = (self.block()?, self.block()?, self.count()?);
        let lifts = 0.0; // Python still counts its own strikes
        coming::make(
            kind,
            &Comer { number, weight, block, reach, storey, lifts },
            site,
            starts,
            lasts,
        )
    }

    /// Those that carry the way *number*: all of them come before it.
    fn held(&mut self, number: usize) -> Option<Vec<usize>> {
        self.list(|own| own.number(number)?)
    }

    fn apart(&mut self) -> Option<Flight> {
        let scene = Arc::new(self.scene()?);
        let ways = self.list(|own| own.way(&scene))?;
        let (pieces, ground) = (self.pieces(ways.len())?, self.ground(ways.len())?);
        Some(Flight::new(scene, ways, pieces, ground))
    }

    fn together(&mut self) -> Option<Rise> {
        let (scene, [hops, swings, top]) = (self.scene()?, self.some()?);
        let site = Arc::new(Site { scene, hops, swings, feet: self.list(Self::next)?, top });
        let ways = self.list(|own| own.comes(&site))?;
        let hits = self.count().filter(|&hits| hits <= ways.len())?;
        let held = (0..hits).map(|number| self.held(number)).collect::<Option<Vec<_>>>()?;
        let (pieces, ground) = (self.pieces(ways.len())?, self.ground(ways.len())?);
        Some(Rise::new(site, ways, &held, pieces, ground))
    }

    pub fn show(mut self) -> Option<Show> {
        let found = match self.count()? {
            0 => Pieces::Apart(self.apart()?),
            1 => Pieces::Together(self.together()?),
            _ => return None,
        };
        self.is_empty().then_some(Show { pieces: found, times: None, air: None })
    }
}
