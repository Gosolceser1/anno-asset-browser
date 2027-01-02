//! Authored Anno 1800 slot sites, before a session chooses the resources for random mines.
//! ObjectMetaInfo supplies the slot IDs. The transforms and paths live in separate nested
//! FileDB documents in gamedata.data, including the unmarked layout on Moderate islands.
//! See ANNO1800-ISLAND-DATA-MAP.md. Folder membership does not assign a snap partner.
use std::collections::{HashMap, HashSet};

use crate::archive;
use crate::filedb::{self, Entry, Held, bytes, child};
use crate::game::{Game, Which};
use crate::whole_building::Spots;

/// Authored work-area candidates for an already selected deposit. This does not
/// choose a resource for a Random slot or determine runtime occupancy.
pub struct WorkAreas(Spots);

impl WorkAreas {
    pub fn read(game: &Game) -> Result<Self, String> {
        if game.which != Which::Anno1800 {
            return Err("expected Anno 1800 slot assets".into());
        }
        Spots::read(game).map(Self)
    }

    /// Given the authored deposit object ID and intended building asset, match
    /// Slot.WorkArea's SlotType to another member of the same ObjectGroups entry.
    /// See ANNO1800-ISLAND-DATA-MAP.md. Only a unique, fully resolved candidate
    /// can be used without the live session. None means no group or no match.
    pub fn candidate<'a>(
        &self,
        island: &'a Island,
        deposit_id: u64,
        building: i64,
    ) -> Result<Option<&'a Site>, String> {
        let work = self
            .0
            .stands
            .get(&building)
            .and_then(|s| s.second.as_ref())
            .ok_or_else(|| format!("no snapping work area for building {building}"))?;
        let wanted = self
            .0
            .stands
            .get(&work.guid)
            .ok_or_else(|| format!("no slot type for work area {}", work.guid))?;
        if !island.sites.iter().any(|s| s.id == deposit_id) {
            return Err(format!("unknown deposit ID {deposit_id}"));
        }
        let mut groups = island.groups.iter().filter(|g| g.ids.contains(&deposit_id));
        let Some(group) = groups.next() else { return Ok(None) };
        if groups.next().is_some() {
            return Err(format!("multiple groups for deposit {deposit_id}"));
        }
        let mut seen = HashSet::new();
        let mut found = None;
        for &id in &group.ids {
            if !seen.insert(id) {
                return Err(format!("duplicate object {id} in deposit group"));
            }
            if id == deposit_id {
                continue;
            }
            let site = island
                .sites
                .iter()
                .find(|s| s.id == id)
                .ok_or_else(|| format!("unresolved object {id} for deposit {deposit_id}"))?;
            if wanted.spots.iter().any(|spot| spot.guid == site.guid)
                && found.replace(site).is_some()
            {
                return Err(format!(
                    "multiple {} candidates for deposit {deposit_id}",
                    wanted.kind
                ));
            }
        }
        Ok(found)
    }
}

#[derive(Debug, PartialEq)]
pub struct Site {
    pub id: u64,
    pub guid: i64,
    pub area: u16,
    /// Numeric key of the enclosing SlotObjects group, as stored by this island.
    pub group: u16,
    pub position: [f32; 3],
    /// Optional attributes remain absent, distinct from an explicit zero.
    pub direction: Option<f32>,
    pub folder: Option<u32>,
    pub variation: Option<u32>,
    pub orientation: Option<[f32; 4]>,
    pub scale: Option<f32>,
    pub path: Option<Path>,
}

#[derive(Debug, PartialEq)]
pub struct Island {
    pub sites: Vec<Site>,
    /// Authored groups, including references to IDs absent from the island. Identical
    /// copies repeated across areas appear once.
    /// Neither these names nor folder numbers are runtime snap assignments.
    pub groups: Vec<ObjectGroup>,
}

#[derive(Debug, PartialEq)]
pub struct ObjectGroup {
    pub name: Vec<u8>,
    pub ids: Vec<u64>,
}

#[derive(Debug, PartialEq)]
pub struct Path {
    pub tangent_scale: Option<f32>,
    pub minimum: [f32; 3],
    pub maximum: [f32; 3],
    pub curve: Vec<Point>,
}

#[derive(Debug, PartialEq)]
pub struct Point {
    pub p: [f32; 3],
    pub i: [f32; 3],
    pub o: [f32; 3],
    /// The meaning of the optional eight bytes named d remains unknown.
    pub d: Option<[u8; 8]>,
}

fn nodes<'a, 'b>(entry: &'a Entry<'b>) -> Result<&'a [Entry<'b>], String> {
    match &entry.held {
        Held::Nodes(list) => Ok(list),
        Held::Bytes(_) => Err(format!("expected nodes in {}", entry.name)),
    }
}

fn required<'a, 'b>(list: &'a [Entry<'b>], name: &str) -> Result<&'a [Entry<'b>], String> {
    child(list, name).ok_or_else(|| format!("missing {name}"))
}

fn raw<const N: usize>(list: &[Entry], name: &str) -> Result<[u8; N], String> {
    bytes(list, name)
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| format!("expected {N} bytes for {name}"))
}

fn optional<T>(
    list: &[Entry],
    name: &str,
    read: impl FnOnce(&[Entry], &str) -> Result<T, String>,
) -> Result<Option<T>, String> {
    list.iter().any(|e| e.name == name).then(|| read(list, name)).transpose()
}

fn integer(list: &[Entry], name: &str) -> Result<u32, String> {
    Ok(u32::from_le_bytes(raw(list, name)?))
}

fn vector<const N: usize>(list: &[Entry], name: &str) -> Result<[f32; N], String> {
    let data = bytes(list, name).ok_or_else(|| format!("missing {name}"))?;
    let (values, extra) = data.as_chunks::<4>();
    let values: &[[u8; 4]; N] = values.try_into().map_err(|_| format!("invalid {name}"))?;
    let result = values.map(f32::from_le_bytes);
    if !extra.is_empty() || result.iter().any(|v| !v.is_finite()) {
        return Err(format!("invalid {name}"));
    }
    Ok(result)
}

fn scalar(list: &[Entry], name: &str) -> Result<f32, String> {
    Ok(vector::<1>(list, name)?[0])
}

fn path(list: &[Entry], name: &str) -> Result<Path, String> {
    let data = required(required(list, name)?, "Path")?;
    let mut curve = Vec::new();
    for entry in required(data, "BezierCurve")? {
        let row = nodes(entry)?;
        curve.push(Point {
            p: vector(row, "p")?,
            i: vector(row, "i")?,
            o: vector(row, "o")?,
            d: optional(row, "d", raw)?,
        });
    }
    Ok(Path {
        tangent_scale: optional(data, "TangentScale", scalar)?,
        minimum: vector(data, "Minimum")?,
        maximum: vector(data, "Maximum")?,
        curve,
    })
}

struct Metadata {
    group: u16,
    guid: u32,
    position: [f32; 3],
}

fn metadata(info: &[Entry]) -> Result<HashMap<u64, Metadata>, String> {
    let slots = required(required(info, "ObjectMetaInfo")?, "SlotObjects")?;
    let (groups, extra) = slots.as_chunks::<2>();
    if !extra.is_empty() {
        return Err("unpaired SlotObjects group".into());
    }
    let mut found = HashMap::new();
    for [key, values] in groups {
        let value = required(nodes(key)?, "value")?;
        let group = u16::from_le_bytes(raw(value, "id")?);
        for row in nodes(values)? {
            let row = nodes(row)?;
            let id = u64::from_le_bytes(raw(row, "ObjectId")?);
            let guid = integer(row, "ObjectGuid")?;
            let position = vector(row, "Position")?;
            if found.insert(id, Metadata { group, guid, position }).is_some() {
                return Err(format!("duplicate slot ObjectId {id}"));
            }
        }
    }
    Ok(found)
}

fn value<const N: usize>(e: &Entry) -> Result<[u8; N], String> {
    let Held::Bytes(b) = &e.held else { return Err("expected bytes".into()) };
    (*b).try_into().map_err(|_| format!("expected {N} bytes"))
}

fn groups(source: &[Entry], found: &mut Vec<ObjectGroup>) -> Result<(), String> {
    let Some(source) = child(source, "ObjectGroupCollection") else { return Ok(()) };
    let (pairs, extra) = required(source, "ObjectGroups")?.as_chunks::<2>();
    if !extra.is_empty() {
        return Err("unpaired ObjectGroups entry".into());
    }
    for [name, list] in pairs {
        let Held::Bytes(name) = &name.held else { return Err("invalid group name".into()) };
        let mut ids = Vec::new();
        for id in required(nodes(list)?, "GameObjects")? {
            ids.push(u64::from_le_bytes(value(id)?));
        }
        let group = ObjectGroup { name: name.to_vec(), ids };
        if !found.contains(&group) {
            found.push(group);
        }
    }
    Ok(())
}

fn records(info: &[Entry], data: &[Entry]) -> Result<Island, String> {
    let slots = metadata(info)?;
    let manager = required(data, "GameSessionManager")?;
    let links = required(required(manager, "CSlotManager")?, "SnapPartner")?;
    if !links.is_empty() {
        return Err(format!("unsupported SnapPartner table ({} entries)", links.len()));
    }
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    let mut membership = Vec::new();
    let (areas, extra) = required(manager, "AreaManagerData")?.as_chunks::<2>();
    if !extra.is_empty() {
        return Err("unpaired AreaManagerData entry".into());
    }
    for [key, area] in areas {
        let number = u16::from_le_bytes(value(key)?);
        let area = nodes(area)?;
        let data = bytes(area, "Data").ok_or("missing area Data")?;
        if integer(area, "ByteCount")? as usize != data.len() {
            return Err("area ByteCount differs from Data".into());
        }
        let inner = filedb::read(data).ok_or("invalid area Data")?;
        let source = required(&inner, "AreaObjectManager")?;
        groups(source, &mut membership)?;
        let objects = required(source, "GameObject")?;
        for entry in required(objects, "objects")? {
            let row = nodes(entry)?;
            let id = u64::from_le_bytes(raw(row, "ID")?);
            let Some(meta) = slots.get(&id) else { continue };
            if !seen.insert(id) {
                return Err(format!("duplicate slot ID {id}"));
            }
            let guid = integer(row, "guid")?;
            let position = vector(row, "Position")?;
            if guid != meta.guid || position != meta.position {
                return Err(format!("slot {id} differs from island metadata"));
            }
            let mesh = required(row, "Mesh")?;
            found.push(Site {
                id,
                guid: i64::from(guid),
                area: number,
                group: meta.group,
                position,
                folder: optional(row, "ObjectFolderID", integer)?,
                direction: optional(row, "Direction", scalar)?,
                variation: optional(row, "Variation", integer)?,
                orientation: optional(mesh, "Orientation", vector)?,
                scale: optional(mesh, "Scale", scalar)?,
                path: optional(row, "BezierPath", path)?,
            });
        }
    }
    if seen.len() != slots.len() {
        return Err(format!("missing {} island slot objects", slots.len() - seen.len()));
    }
    Ok(Island { sites: found, groups: membership })
}

/// Read one requested island. An incomplete or mismatched pair cannot describe a site reliably.
pub fn read(game: &Game, island: &str) -> Result<Island, String> {
    if game.which != Which::Anno1800 || !island.ends_with(".a7m") {
        return Err(format!("expected an Anno 1800 island, got {island}"));
    }
    let info = game.bytes(&format!("{island}info"))?;
    let data = archive::inside(&game.bytes(island)?, |n| n == "gamedata.data")?
        .ok_or_else(|| format!("missing gamedata.data in {island}"))?;
    let meta = filedb::read(&info).ok_or_else(|| format!("invalid {island}info"))?;
    let game_data =
        filedb::read(&data).ok_or_else(|| format!("invalid gamedata.data in {island}"))?;
    records(&meta, &game_data).map_err(|why| format!("{island}: {why}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_lookup_skips_the_deposit_and_rejects_ambiguity() {
        use crate::whole_building::{Piece, Stand};
        let piece = |guid| Piece { guid, ..Default::default() };
        let mut spots = Spots::default();
        spots.stands.insert(30, Stand { second: Some(piece(31)), ..Default::default() });
        spots.stands.insert(31, Stand { spots: vec![piece(40)], ..Default::default() });
        let work = WorkAreas(spots);
        let site = |id| Site {
            id,
            guid: 40,
            area: 0,
            group: 0,
            position: [0.; 3],
            direction: None,
            folder: None,
            variation: None,
            orientation: None,
            scale: None,
            path: None,
        };
        let group = |ids| ObjectGroup { name: vec![], ids };
        let mut map = Island { sites: vec![site(1), site(2), site(3)], groups: vec![] };
        assert_eq!(work.candidate(&map, 1, 30), Ok(None));
        map.groups.push(group(vec![2, 1]));
        assert_eq!(work.candidate(&map, 1, 30), Ok(Some(&map.sites[1])));
        for extra in [1, 2, 3, 4] {
            map.groups[0].ids.push(extra);
            assert!(work.candidate(&map, 1, 30).is_err());
            map.groups[0].ids.pop();
        }
        map.groups.push(group(vec![1, 3]));
        assert!(work.candidate(&map, 1, 30).is_err());
        assert!(work.candidate(&map, 4, 30).is_err());
        assert!(work.candidate(&map, 1, 99).is_err());
    }

    #[test]
    fn missing_direction_is_distinct_from_zero_and_invalid_data() {
        for (raw, expected) in [
            (&0f32.to_le_bytes()[..], Ok(Some(0.0))),
            (&f32::NAN.to_le_bytes()[..], Err("invalid Direction".into())),
            (&[0, 0][..], Err("invalid Direction".into())),
        ] {
            let list = [Entry { name: "Direction".into(), held: Held::Bytes(raw) }];
            assert_eq!(optional(&list, "Direction", scalar), expected);
        }
        assert_eq!(optional(&[], "Direction", scalar), Ok(None));
    }

    #[test]
    #[ignore = "reads two installed Anno 1800 islands"]
    fn installed_work_area_candidates() {
        let folder = std::env::var("ANNO_1800").unwrap();
        let game = Game::open(folder.as_ref()).unwrap();
        let work = WorkAreas::read(&game).unwrap();
        for (name, caves, mountains) in [("moderate_l_08", 17, 16), ("moderate_l_11", 12, 12)] {
            let path = format!("data/sessions/islands/pool/moderate/{name}/{name}.a7m");
            let island = read(&game, &path).unwrap();
            for (building, wanted, count) in
                [(1010304, 100419, caves), (1010305, 1000253, mountains)]
            {
                let mut ids = HashSet::new();
                for deposit in island.sites.iter().filter(|s| s.guid == 1000029) {
                    let Some(site) = work.candidate(&island, deposit.id, building).unwrap() else {
                        println!("{name} unmatched deposit {} for {building}", deposit.id);
                        continue;
                    };
                    assert!(ids.insert(site.id));
                    assert_eq!(site.guid, wanted);
                    assert!(site.path.is_some());
                }
                assert_eq!(ids.len(), count);
            }
        }
    }

    #[test]
    #[ignore = "reads two installed Anno 1800 islands"]
    fn installed_slot_records() {
        let folder = std::env::var("ANNO_1800").unwrap();
        let game = Game::open(folder.as_ref()).unwrap();
        for (name, count, mines, paths) in
            [("moderate_l_08", 71, 18, 35), ("moderate_l_11", 54, 12, 24)]
        {
            let island = format!("data/sessions/islands/pool/moderate/{name}/{name}.a7m");
            let Island { sites, groups } = read(&game, &island).unwrap();
            assert_eq!(sites.len(), count);
            assert_eq!(sites.iter().filter(|s| s.path.is_some()).count(), paths);
            assert_eq!(groups.len(), mines);
            let by_id: HashMap<_, _> = sites.iter().map(|s| (s.id, s)).collect();
            for group in &groups {
                if name == "moderate_l_08" && group.name == b"New Group 18" {
                    assert_eq!(group.ids.len(), 3);
                    assert!(group.ids.iter().all(|id| !by_id.contains_key(id)));
                    continue;
                }
                let mut members: Vec<_> = group.ids.iter().map(|id| by_id[id].guid).collect();
                members.sort_unstable();
                assert!(members == [100419, 1000029] || members == [100419, 1000029, 1000253]);
            }
            if name == "moderate_l_08" {
                assert!(groups.iter().any(|g| g.name == b"New Group 18"));
                assert!(groups.iter().any(|g| g.name == b"New Group" && g.ids.len() == 2));
                let mine = by_id[&9242547244765282306];
                assert_eq!(mine.position, [171.5, 3.96601, 209.5]);
                assert_eq!(mine.direction, Some(4.712389));
                assert_eq!(mine.folder, Some(3));
                assert_eq!(mine.variation, None);
                let cave = by_id[&9242547244765282322].path.as_ref().unwrap();
                assert_eq!(cave.curve.len(), 5);
                assert_eq!(cave.curve.last().unwrap().p, [171.5, 3.96601, 209.0]);
            } else {
                let mine = by_id[&9238008744233664533];
                assert_eq!(mine.variation, Some(2));
                assert_eq!(mine.direction, None);
                assert_eq!(mine.orientation, Some([0., 0., 0., 1.]));
            }
        }
    }
}
