//! Static terrain and river gates for an ordinary Anno 1800 land footprint.
//! The session's separate coast grid is not the saved Water grid.
use super::one;
use crate::filedb::{Entry, Held};
use crate::game::Game;
use crate::inherited::{self, Assets};
use crate::program::Program;
use crate::{catalogue, operands};

fn children<'a, 'b>(nodes: &'a [Entry<'b>], name: &str) -> Result<&'a [Entry<'b>], String> {
    let Held::Nodes(entries) = one(nodes, name)? else {
        return Err(format!("invalid grid {name}"));
    };
    Ok(entries)
}

fn bytes<'a>(nodes: &[Entry<'a>], name: &str) -> Result<&'a [u8], String> {
    let Held::Bytes(b) = one(nodes, name)? else {
        return Err(format!("invalid field {name}"));
    };
    Ok(b)
}

fn extent(nodes: &[Entry<'_>], name: &str, expected: usize) -> Result<(), String> {
    let actual =
        u32::from_le_bytes(bytes(nodes, name)?.try_into().map_err(|_| format!("invalid {name}"))?)
            as usize;
    if actual != expected {
        return Err(format!("grid {name} is {actual}, expected {expected}"));
    }
    Ok(())
}

fn threshold(game: &Game, program: &Program) -> Result<f32, String> {
    // Terrain flag writer: look up the BuildingBaseTiles source before checking
    // MinimumStreetHeight. Find the property by the same name in its serializer.
    let [guid] = operands::written(
        program,
        0x140aff5c9,
        "BA ?? ?? ?? ?? 48 8B 01 FF 50 18 48 85 C0 74 0B",
        [1],
    )
    .ok_or("NOT FOUND: BuildingBaseTiles source")?;
    let guid = i64::from(u32::from_le_bytes(guid));
    let text = game.together(catalogue::sources(game.which).assets)?;
    let mut assets = Assets::read(&text, b"<BuildingBaseTiles>").ok_or("invalid assets")?;
    let path = ["buildingbasetiles"];
    let templates = inherited::usual(game, &path).ok_or("invalid templates")?;
    let block = assets
        .whole(&assets.line(guid), &path, &templates)
        .ok_or_else(|| format!("missing BuildingBaseTiles on {guid}"))?;
    let defaults = inherited::defaults(game).ok_or("invalid properties")?;
    let field = "minimumstreetheight";
    let value = block
        .child(field)
        .or_else(|| inherited::default(&defaults, "defaultvalues", path[0])?.child(field));
    value
        .and_then(|node| node.text.trim().parse::<f32>().ok())
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("missing or invalid MinimumStreetHeight on {guid}"))
}

pub(super) fn read(
    game: &Game,
    program: &Program,
    session: &[Entry<'_>],
    side: usize,
) -> Result<Vec<bool>, String> {
    // 0x14116dda0 samples a signed session height at twice the tile coordinates.
    // At tile centres the interpolation weights select one odd, odd sample.
    let [scale] = operands::loads(
        program,
        0x14116de59,
        "F3 0F 10 1D ?? ?? ?? ?? 4C 8D 5C 24 50 49 8B 6B 28",
        [8],
    )
    .ok_or("NOT FOUND: session height scale")?;
    let minimum = threshold(game, program)?;
    let heights = children(children(session, "TerrainManager")?, "HeightMap")?;
    let river = children(children(session, "WorldManager")?, "RiverGrid")?;
    mask(side, heights, river, scale as f32, minimum)
}

fn mask(
    side: usize,
    heights: &[Entry<'_>],
    river: &[Entry<'_>],
    scale: f32,
    minimum: f32,
) -> Result<Vec<bool>, String> {
    let width =
        side.checked_mul(2).and_then(|n| n.checked_add(1)).ok_or("height dimensions overflow")?;
    extent(heights, "Width", width)?;
    extent(heights, "Height", width)?;
    extent(river, "x", side)?;
    extent(river, "y", side)?;
    let samples = bytes(heights, "HeightMap")?;
    let bits = bytes(river, "bits")?;
    if width.checked_mul(width).and_then(|n| n.checked_mul(size_of::<i16>())) != Some(samples.len())
    {
        return Err("wrong HeightMap length".into());
    }
    let stride = side.div_ceil(u32::BITS as usize) * size_of::<u32>();
    if stride.checked_mul(side) != Some(bits.len()) {
        return Err("wrong RiverGrid length".into());
    }
    let values = samples.as_chunks::<2>().0;
    let mut land = Vec::with_capacity(side * side);
    for z in 0..side {
        for x in 0..side {
            let raw = values[(2 * z + 1) * width + 2 * x + 1];
            let above = f32::from(i16::from_le_bytes(raw)) * scale > minimum;
            let wet = bits[z * stride + x / 8] & (1 << (x % 8)) != 0;
            land.push(above && !wet);
        }
    }
    Ok(land)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field<'a>(name: &str, value: &'a [u8]) -> Entry<'a> {
        Entry { name: name.into(), held: Held::Bytes(value) }
    }

    #[test]
    fn centres_are_signed_and_river_rows_are_padded() {
        let mut data = [0u8; 50];
        for (at, y) in [(6, 1i16), (8, 2), (16, -2), (18, 2)] {
            data[at * 2..at * 2 + 2].copy_from_slice(&y.to_le_bytes());
        }
        let height = [
            field("Width", &[5, 0, 0, 0]),
            field("Height", &[5, 0, 0, 0]),
            field("HeightMap", &data),
        ];
        let river = [
            field("x", &[2, 0, 0, 0]),
            field("y", &[2, 0, 0, 0]),
            field("bits", &[0, 0, 0, 0, 2, 0, 0, 0]),
        ];
        assert_eq!(mask(2, &height, &river, 0.5, 0.5).unwrap(), [false, true, false, false]);
        assert!(mask(1, &height, &river, 0.5, 0.5).is_err());
        assert!(mask(2, &height[..2], &river, 0.5, 0.5).is_err());
        assert!(mask(2, &height, &river[..2], 0.5, 0.5).is_err());
        let mut short = height.clone();
        short[2] = field("HeightMap", &data[..49]);
        assert!(mask(2, &short, &river, 0.5, 0.5).is_err());
        let mut truncated = river.clone();
        truncated[2] = field("bits", &[0; 7]);
        assert!(mask(2, &height, &truncated, 0.5, 0.5).is_err());
    }
}
