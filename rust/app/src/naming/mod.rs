//! The names beside an open exploded view: app/exploded_labels.py and what it is made of. The
//! window tells how the object is called and which colours it has, and the picture shows them.
use std::sync::{Arc, Mutex};

use anno_files::facts::Home;
use anno_files::game::Which;

use people::People;

pub mod beside;
pub mod called;
pub mod clicked;
pub mod people;
pub mod room;
pub mod rows;
pub mod tags;
pub mod words;

/// What the window tells of the object that it shows, and how names look there.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    /// The object's file, its name in the game, and how it is called elsewhere in its data.
    pub file: String,
    pub name: String,
    pub others: Vec<String>,
    pub look: Look,
    /// How much of the picture's lower left corner the card takes, in pixels.
    pub taken: [i32; 2],
}

/// The letters and colours of a name, the second ones for what stands out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub dpi: i32,
    pub is_larger: bool,
    /// Ink and paper, as Windows has colours.
    pub usual: [u32; 2],
    pub marked: [u32; 2],
}

/// Who lives in which house of each game whose book was read.
static HOMES: Mutex<Vec<(Which, Arc<People>)>> = Mutex::new(Vec::new());

/// What the book of that game says of its people.
pub fn tells_homes(which: Which, homes: &[Home]) {
    let own = homes.iter().map(|own| people::Home {
        cfg: &own.cfg,
        lives: &own.lives,
        house: &own.house,
    });
    let own = Arc::new(People::of(which, own));
    let mut all = HOMES.lock().unwrap_or_else(|own| own.into_inner());
    all.retain(|own| own.0 != which);
    all.push((which, own));
}

fn homes(which: Which) -> Option<Arc<People>> {
    let all = HOMES.lock().unwrap_or_else(|own| own.into_inner());
    all.iter().find(|own| own.0 == which).map(|own| own.1.clone())
}

static TOLD: Mutex<Option<Arc<Told>>> = Mutex::new(None);

/// The window tells that; whether it is new.
pub fn tells(own: Told) -> bool {
    let mut told = TOLD.lock().unwrap_or_else(|own| own.into_inner());
    let is_new = told.as_deref() != Some(&own);
    if is_new {
        *told = Some(Arc::new(own));
    }
    is_new
}

pub fn told() -> Option<Arc<Told>> {
    TOLD.lock().unwrap_or_else(|own| own.into_inner()).clone()
}
