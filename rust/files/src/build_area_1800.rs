//! Anno 1800 construction areas, one test of an ordinary footprint.
//! AreaIDs in gamedata.data, before session relocation. See ANNO1800-ISLAND-DATA-MAP.md.
//! The separate land test also checks the saved height and river grids.
//! Ownership, session coast flags and existing blockers are not available here.
use crate::archive;
use crate::filedb::{self, Entry, Held};
use crate::game::{Game, Which};
use crate::program::Program;
mod ground;

pub struct Areas {
    side: usize,
    ids: Vec<u16>,
    land: Vec<bool>,
    mask: u16,
    minimum: u16,
}

fn one<'a, 'b>(nodes: &'a [Entry<'b>], name: &str) -> Result<&'a Held<'b>, String> {
    let mut matches = nodes.iter().filter(|e| e.name == name);
    match (matches.next(), matches.next()) {
        (Some(e), None) => Ok(&e.held),
        _ => Err(format!("missing or duplicate {name} in construction areas")),
    }
}

impl Areas {
    /// Read a square island's dense area map and the footprint checks in this game's exe.
    pub fn read(game: &Game, island: &str) -> Result<Self, String> {
        if game.which != Which::Anno1800 || !island.ends_with(".a7m") {
            return Err(format!("expected an Anno 1800 island, got {island}"));
        }
        let data = archive::inside(&game.bytes(island)?, |n| n == "gamedata.data")?
            .ok_or_else(|| format!("missing gamedata.data in {island}"))?;
        let root =
            filedb::read(&data).ok_or_else(|| format!("invalid gamedata.data in {island}"))?;
        let Held::Nodes(session) = one(&root, "GameSessionManager")? else {
            return Err("invalid GameSessionManager".into());
        };
        let Held::Nodes(nodes) = one(session, "AreaIDs")? else {
            return Err("invalid AreaIDs".into());
        };
        let program = Program::open(&game.exe())?;
        // Per-cell test of the first ID and reload of the unsigned lower bound for the
        // next cell. Find these around the call to the terrain test in the footprint loop.
        let (_, test) = program
            .located(
                0x140b1e1cd,
                "66 85 C9 74 AE F6 C1 ?? 74 A9 66 3B CA 72 A4 66 89 8D A0 00 00 00",
            )
            .ok_or("NOT FOUND: Anno 1800 construction area mask")?;
        let [bound] = crate::operands::written(
            &program,
            0x140b1e247,
            "FF C3 BA ?? ?? ?? ?? 41 B8 00 00 00 00 41 3B DD 0F 8C 83 FE FF FF",
            [3],
        )
        .ok_or("NOT FOUND: Anno 1800 construction area lower bound")?;
        let minimum = u16::try_from(u32::from_le_bytes(bound)).map_err(|_| "invalid area bound")?;
        let mut map = Self::dense(nodes, u16::from(test[7]), minimum)
            .map_err(|error| format!("{island}: {error}"))?;
        map.land = ground::read(game, &program, session, map.side)
            .map_err(|error| format!("{island}: {error}"))?;
        Ok(map)
    }

    fn dense(nodes: &[Entry<'_>], mask: u16, minimum: u16) -> Result<Self, String> {
        if nodes.iter().any(|e| !matches!(e.name.as_str(), "x" | "y" | "val")) {
            return Err("unsupported sparse or unknown AreaIDs layout".into());
        }
        let dimension = |name| -> Result<usize, String> {
            let Held::Bytes(value) = one(nodes, name)? else {
                return Err(format!("invalid AreaIDs {name}"));
            };
            let n =
                i32::from_le_bytes((*value).try_into().map_err(|_| "invalid AreaIDs dimension")?);
            usize::try_from(n).map_err(|_| "negative AreaIDs dimension".into())
        };
        let side = dimension("x")?;
        if side == 0 || dimension("y")? != side {
            return Err("expected nonempty square AreaIDs".into());
        }
        let Held::Bytes(values) = one(nodes, "val")? else {
            return Err("invalid AreaIDs val".into());
        };
        if side.checked_mul(side).and_then(|n| n.checked_mul(size_of::<u16>()))
            != Some(values.len())
        {
            return Err("wrong AreaIDs val length".into());
        }
        let ids = values.as_chunks::<2>().0.iter().copied().map(u16::from_le_bytes).collect();
        Ok(Self { side, ids, mask, minimum, land: Vec::new() })
    }

    pub fn side(&self) -> usize {
        self.side
    }

    /// Eligible area ID at an island tile, before the other construction tests.
    pub fn area(&self, [x, z]: [usize; 2]) -> Option<u16> {
        if x >= self.side || z >= self.side {
            return None;
        }
        let id = self.ids[z * self.side + x];
        (id != 0 && id & self.mask != 0 && id >= self.minimum).then_some(id)
    }

    /// Ordinary land candidate passing area, height and river checks only.
    pub fn land(&self, at: [usize; 2]) -> Option<u16> {
        let id = self.area(at)?;
        self.land.get(at[1] * self.side + at[0]).copied()?.then_some(id)
    }

    /// Every occupied tile must have the same valid full ID. Empty footprints have none.
    pub fn same(&self, cells: impl IntoIterator<Item = [usize; 2]>) -> Option<u16> {
        let mut cells = cells.into_iter();
        let id = self.area(cells.next()?)?;
        cells.all(|at| self.area(at) == Some(id)).then_some(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(values: &[u8]) -> Vec<Entry<'_>> {
        vec![
            Entry { name: "x".into(), held: Held::Bytes(&[2, 0, 0, 0]) },
            Entry { name: "y".into(), held: Held::Bytes(&[2, 0, 0, 0]) },
            Entry { name: "val".into(), held: Held::Bytes(values) },
        ]
    }

    #[test]
    fn whole_footprint_in_one_area() {
        let grid = Areas::dense(&map(&[1, 32, 1, 0, 1, 32, 1, 64]), 63, 8192).unwrap();
        assert_eq!(grid.side(), 2);
        assert_eq!(grid.same([[0, 0], [0, 1]]), Some(8193));
        assert_eq!(grid.same([[0, 0], [1, 1]]), None);
        assert_eq!(grid.area([1, 0]), None);
        assert_eq!(grid.area([1, 1]), Some(16385));
        assert_eq!(grid.area([usize::MAX, 0]), None);
        assert_eq!(grid.same([]), None);
        let grid = Areas::dense(&map(&[0, 32, 0, 0, 1, 32, 1, 64]), 63, 8192).unwrap();
        assert_eq!(grid.area([0, 0]), None);
    }

    #[test]
    fn malformed_or_unsupported_grid_is_an_error() {
        for bytes in [&[][..], &[0; 7], &[0; 9]] {
            assert!(Areas::dense(&map(bytes), 63, 8192).is_err());
        }
        let mut nodes = map(&[0; 8]);
        assert!(Areas::dense(&nodes[..2], 63, 8192).is_err());
        nodes.push(nodes[0].clone());
        assert!(Areas::dense(&nodes, 63, 8192).is_err());
        nodes[3].name = "SparseEnabled".into();
        assert!(Areas::dense(&nodes, 63, 8192).is_err());
        nodes.pop();
        for size in [&[0, 0, 0, 0][..], &[1, 0, 0, 0], &[255; 4], &[2]] {
            nodes[0].held = Held::Bytes(size);
            assert!(Areas::dense(&nodes, 63, 8192).is_err());
        }
    }

    #[test]
    #[ignore = "reads two installed Anno 1800 islands and their engine"]
    fn installed_area_maps() {
        let folder = std::env::var("ANNO_1800").unwrap();
        let game = Game::open(folder.as_ref()).unwrap();
        for (name, side, count, centre, dry) in
            [("moderate_l_08", 320, 34070, 2757, 28799), ("moderate_l_11", 384, 34354, 3899, 29645)]
        {
            let path = format!("data/sessions/islands/pool/moderate/{name}/{name}.a7m");
            let areas = Areas::read(&game, &path).unwrap();
            assert_eq!(areas.side(), side);
            let total = |x, z, n| {
                (z..z + n)
                    .map(|row| (x..x + n).filter(|&col| areas.area([col, row]).is_some()).count())
                    .sum::<usize>()
            };
            assert_eq!(total(0, 0, side), count);
            assert_eq!(total(96, 93, 64), centre);
            assert_eq!(
                (0..side)
                    .map(|z| (0..side).filter(|&x| areas.land([x, z]).is_some()).count())
                    .sum::<usize>(),
                dry
            );
            assert_eq!(areas.land([side, 0]), None);
        }
    }
}
