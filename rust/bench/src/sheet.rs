//! Several pictures in one.
use crate::Asked;
use crate::picture::Picture;

const WIDE: u32 = 512;
const BEHIND: [u8; 3] = [0; 3];

/// Each row as high as the highest picture in it.
fn sheet(rows: &[Vec<Picture>], wide: usize) -> Picture {
    let highs: Vec<usize> =
        rows.iter().map(|own| own.iter().map(|own| own.size[1]).max().unwrap_or(0)).collect();
    let most = rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut own = Picture::even([most * wide, highs.iter().sum()], BEHIND);
    let mut top = 0;
    for (row, high) in rows.iter().zip(highs) {
        for (at, one) in row.iter().enumerate() {
            own.takes(one, [at * wide, top]);
        }
        top += high;
    }
    own
}

pub fn run(asked: &Asked) -> Result<bool, String> {
    let Some((out, rows)) = asked.words.split_first().filter(|own| !own.1.is_empty()) else {
        return Err("sheet needs a name for itself and one row of pictures".into());
    };
    let [wide] = asked.numbers("--wide", &[WIDE])?[..] else {
        return Err("--wide needs one number".into());
    };
    if wide == 0 {
        return Err("--wide needs a number above 0".into());
    }
    let row = |own: &String| {
        own.split(',')
            .map(|one| Ok(Picture::read(one)?.as_wide_as(wide as usize)))
            .collect::<Result<Vec<_>, String>>()
    };
    let own = sheet(&rows.iter().map(row).collect::<Result<Vec<_>, _>>()?, wide as usize);
    own.write(out)?;
    println!("{out}: {} x {}", own.size[0], own.size[1]);
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_stand_under_each_other() {
        let one = |high: usize, own: u8| Picture::even([2, high], [own; 3]);
        let own = sheet(&[vec![one(1, 1), one(2, 2)], vec![one(1, 3)]], 2);
        assert_eq!(own.size, [4, 3]);
        let reds: Vec<u8> = own.pixels.iter().map(|own| own[0]).collect();
        assert_eq!(reds, [1, 1, 2, 2, 0, 0, 2, 2, 3, 3, 0, 0]);
    }
}
