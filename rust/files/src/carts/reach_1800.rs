//! Static Factory7 road search, separate from runtime batching and stock.
//! ANNO1800-OBJECT-STATE-MAP, section 227D, describes the guarded instructions.
use super::{Carts, Entry, Game, HashMap, Kind, Reader, Which, assets};
use crate::program::Program;

#[derive(Debug, Default)]
pub(super) struct Bounds {
    producer: HashMap<i64, u32>,
    street: HashMap<i64, u32>,
    stores: HashMap<i64, String>,
}

struct Scale {
    unit: f32,
    per_second: f32,
    seconds: f32,
    offset: i64,
    ends: f32,
    tile: f32,
    epsilon: f32,
}

impl Scale {
    fn read(exe: &Program) -> Option<Self> {
        // Fixed addresses only. A different instruction disables the calculation.
        let confirm = |at, bytes: &[u8]| (exe.read(at, bytes.len())? == bytes).then_some(());
        let load = |at, op: &[u8]| {
            confirm(at, op)?;
            let next = at + op.len() as u64 + 4;
            let offset = i32::from_le_bytes(exe.exactly(next - 4)?);
            let n = f32::from_le_bytes(exe.exactly(next.checked_add_signed(offset.into())?)?);
            (n.is_finite() && n > 0.).then_some(n)
        };
        // Factory7 slot 46 forwards the asset ID. The minimum stock is
        // compared with cart capacity before calling the budget helper.
        confirm(
            0x1_40d4_c3a0,
            &[0x48, 0x8b, 0x41, 8, 0x8b, 0x48, 8, 0xe9, 0x34, 0xe9, 0xff, 0xff],
        )?;
        confirm(0x1_40d4_ada0, &[0x39, 0x51, 8, 0x0f, 0x4c, 0x51, 8, 0x48, 0x83, 0xc1, 0x0c])?;
        confirm(0x1_40d4_adc4, &[0x41, 0x0f, 0x4c, 0xd1, 0xe8, 0x13, 0xfe, 0xff, 0xff])?;
        confirm(0x1_40d4_acc4, &[0x48, 0xd1, 0xf8, 0x48, 0x89, 3])?;
        // Missing clamp and teleport flags use the reader's zeroed fourth argument.
        confirm(0x1_4220_ee13, &[0x4c, 0x8d, 0x43, 0x5c, 0x45, 0x33, 0xc9])?;
        confirm(0x1_4220_f28b, &[0x4c, 0x8d, 0x83, 0x8c, 0, 0, 0, 0x45, 0x33, 0xc9])?;
        // Slot 46 at AddTrack. Zero cost takes the unbounded pair search.
        confirm(0x1_407a_cb86, &[0xff, 0x90, 0x70, 1, 0, 0])?;
        confirm(0x1_40c6_e941, &[0xe8, 0x8a, 0x5f, 1, 0])?;
        confirm(0x1_40d4_ae1a, &[0x48, 0x81, 0xc3])?;
        confirm(0x1_4025_fc55, &[0x48, 5])?;
        confirm(0x1_40d4_ac9a, &[0x41, 0xb8])?;
        let offset = -i64::from(i32::from_le_bytes(exe.exactly(0x1_40d4_ae1d)?));
        let ends = load(0x1_40d4_ae12, &[0xf3, 0x0f, 0x59, 0x0d])?;
        let tile = load(0x1_4020_f83e, &[0xf3, 0x0f, 0x59, 0x05])?;
        let per_second = load(0x1_40d4_ab39, &[0xf3, 0x0f, 0x59, 0x05])?;
        let unit = load(0x1_40c6_83de, &[0xf3, 0x0f, 0x10, 5])?;
        if unit != load(0x1_40d4_ae07, &[0xf3, 0x0f, 0x10, 0x0d])?
            || unit != load(0x1_4025_fc28, &[0xf3, 0x0f, 0x59, 0x15])?
            || tile != load(0x1_40c6_83ef, &[0xf3, 0x0f, 0x59, 5])?
            || per_second != load(0x1_410f_eb9a, &[0xf3, 0x0f, 0x59, 5])?
            || per_second != load(0x1_410f_ebb1, &[0xf3, 0x0f, 0x59, 5])?
            || per_second != load(0x1_4025_fc48, &[0xf3, 0x0f, 0x59, 5])?
            || offset != i64::from(i32::from_le_bytes(exe.exactly(0x1_4025_fc57)?))
            || ends != i32::from_le_bytes(exe.exactly(0x1_40d4_ac9c)?) as f32
        {
            return None;
        }
        confirm(0x1_40c8_e7f6, &[0xf6, 0x40, 0x34, 1])?;
        confirm(0x1_40c8_5093, &[0x3b, 0xc1, 0x77, 0x22])?;
        Some(Self {
            unit,
            seconds: load(0x1_40d4_ae26, &[0xf3, 0x0f, 0x59, 0x15])?,
            epsilon: load(0x1_4025_fc34, &[0xf3, 0x0f, 0x10, 0x15])?,
            per_second,
            offset,
            ends,
            tile,
        })
    }

    fn cost(&self, street: &Entry) -> Option<u32> {
        if street.value("street/islogicroad").trim() != "1" {
            return None;
        }
        let speed = positive(street, "street/speedfactor")?;
        integer(self.unit / speed * self.tile)
    }

    fn range(&self, entry: &Entry, cart: &Kind) -> Option<u32> {
        let outputs = entry.items("factorybase/factoryoutputs");
        let storage = outputs
            .iter()
            .map(|one| one.get("storageamount")?.trim().parse::<i32>().ok())
            .collect::<Option<Vec<_>>>()?
            .into_iter()
            .min()?;
        let capacity = cart.capacity? as i32;
        if f64::from(capacity) != cart.capacity? {
            return None;
        }
        let amount = storage.min(capacity);
        let speed = cart.speed? as f32;
        if amount <= 0 || !speed.is_finite() || speed <= 0. {
            return None;
        }
        let seconds = positive(entry, "factorybase/cycletime")?;
        let [on, off] = cart.waits?;
        let wait = |term: f64, name: &str| {
            let path = format!("logisticnode/queueconfiguration/{name}timemodifier");
            let factor = entry.value(&path).trim().parse::<f32>().ok()?;
            integer(term as f32 * factor * self.per_second)
        };
        let service = wait(on, "loading")?.max(wait(off, "unloading")?);
        let cycle = integer(seconds * self.per_second)?;
        // Null live factory at the static range call. No progress or amount divisor.
        let mut time = i64::from(amount) * i64::from(cycle) - i64::from(service);
        match entry.value("factorybase/clampmaxtransporterlogisticcost").trim() {
            "" | "0" => (),
            "1" => {
                let cap = entry
                    .value("factorybase/clampedmaxtransporterlogisticcost")
                    .trim()
                    .parse::<f32>()
                    .ok()?
                    + self.ends;
                let cap = if cap <= self.epsilon {
                    0
                } else {
                    i64::from(integer(cap / speed * self.per_second)?) + self.offset
                };
                time = time.min(cap);
            }
            _ => return None,
        }
        let length = ((time / 2 - self.offset) as f32 * self.seconds * speed
            - self.unit * self.ends)
            .max(0.);
        integer(length * self.tile)
    }
}

fn positive(entry: &Entry, path: &str) -> Option<f32> {
    entry.value(path).trim().parse::<f32>().ok().filter(|n| n.is_finite() && *n > 0.)
}
fn integer(n: f32) -> Option<u32> {
    (0. ..u32::MAX as f32).contains(&n).then_some(n as u32)
}

impl Bounds {
    pub(super) fn read(
        game: &Game,
        raw: &[u8],
        all: &[assets::Entry],
        reader: &Reader,
        carts: &Carts,
    ) -> Option<Self> {
        if game.which != Which::Anno1800 {
            return None;
        }
        let scale = Scale::read(&Program::open(&game.exe()).ok()?)?;
        let street = all
            .iter()
            .filter(|e| {
                raw.get(e.template_start as usize..e.template_end as usize) == Some(b"Street")
            })
            .filter_map(|e| Some((e.guid, scale.cost(&reader.entry(e.guid)?)?)))
            .collect();
        let producer = carts
            .sends
            .iter()
            .filter_map(|(&guid, sends)| {
                let entry = reader.entry(guid)?;
                if !matches!(
                    entry.value("factorybase/teleportproducedgoodsintoareastorage").trim(),
                    "" | "0"
                ) {
                    return None;
                }
                Some((guid, scale.range(&entry, carts.kinds.get(&sends.usual[0])?)?))
            })
            .collect();
        let stores = carts
            .sends
            .keys()
            .filter_map(|&id| {
                let e = reader.entry(id)?;
                (e.value("warehouse/storagetype") == "Warehouse"
                    && e.value("building/terraintype") == "Terrain"
                    && e.value("logisticnode/pathlayers")
                        .split(';')
                        .any(|layer| layer.trim() == "Street"))
                .then(|| (id, e.value("building/associatedregions")))
            })
            .collect();
        Some(Self { producer, street, stores })
    }
}

impl Carts {
    pub(crate) fn is_store_1800(&self, guid: i64, region: &str) -> bool {
        self.bounds.as_ref().and_then(|b| b.stores.get(&guid)).is_some_and(|regions| {
            regions.split(';').any(|id| id.trim().eq_ignore_ascii_case(region))
        })
    }

    /// Anno 1800 static range and entered street cost in the same planner units.
    /// Range zero selects the unbounded search. None means unknown.
    pub fn road_cost_1800(&self, producer: i64, street: i64) -> Option<(u32, u32)> {
        let b = self.bounds.as_ref()?;
        Some((*b.producer.get(&producer)?, *b.street.get(&street)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_or_invalid_number_cannot_act_as_unbounded() {
        for value in [-1., f32::NAN, f32::INFINITY, u32::MAX as f32] {
            assert_eq!(integer(value), None);
        }
        assert_eq!(integer(0.), Some(0));
        assert_eq!(integer(387.6), Some(387));
        assert_eq!(Carts::default().road_cost_1800(1, 2), None);
    }

    #[test]
    #[ignore = "reads both games"]
    fn ordinary_road_reach_is_per_producer_and_only_in_1800() {
        let games = std::env::var("ANNO_GAMES").unwrap();
        let mut seen = Vec::new();
        for path in games.split(';') {
            let game = Game::open(path.as_ref()).unwrap();
            let chains = crate::whole_chain::Chains::read(&game).unwrap();
            let cost = |id, street| chains.carts.road_cost_1800(id, street);
            match game.which {
                Which::Anno1800 => {
                    assert_eq!(cost(101270, 1000178), Some((387, 12)));
                    assert_eq!(cost(135134, 1010035), Some((1143, 8)));
                    assert_eq!(cost(101270, 1010136), None);
                }
                Which::Anno117 => {
                    assert!(chains.carts.bounds.is_none());
                    assert!(
                        chains.menu.regions.iter().all(|r| chains.warehouse_1800(&r.id).is_none())
                    );
                }
            }
            seen.push(game.which);
        }
        assert!(seen.contains(&Which::Anno1800) && seen.contains(&Which::Anno117));
    }
}
