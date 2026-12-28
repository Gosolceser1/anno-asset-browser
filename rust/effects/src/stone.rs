//! What the walls of a game's houses are like when they break: app/manner.py, manner_1800.py,
//! manner_117.py. The viewer's choice, by what the houses are built of.

/// Into how many `chunks` a piece breaks at the most, and how many times as long as wide those
/// are (`slim`); the share of their bonds that a blast breaks (`cracked`); what the others stand:
/// how far one bends (radians), how far it tears (of the thinnest side) and what blow shatters
/// all of one (lengths a second); how much one rubs on another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stone {
    pub chunks: usize,
    pub slim: f64,
    pub cracked: f64,
    pub bends: f64,
    pub tears: f64,
    pub shatters: f64,
    pub rubs: f64,
}

pub const PLAIN: Stone = Stone {
    chunks: 7,
    slim: 1.0,
    cracked: 0.5,
    bends: 0.045,
    tears: 0.10,
    shatters: 0.3,
    rubs: 0.5,
};

/// Brick, timber and iron: many long splinters.
pub const OF_1800: Stone = Stone {
    chunks: 9,
    slim: 2.4,
    cracked: 0.7,
    bends: 0.03,
    tears: 0.07,
    shatters: 0.22,
    rubs: 0.42,
};

/// A few large blocks of stone.
pub const OF_117: Stone = Stone {
    chunks: 6,
    slim: 1.0,
    cracked: 0.3,
    bends: 0.07,
    tears: 0.14,
    shatters: 0.42,
    rubs: 0.65,
};
