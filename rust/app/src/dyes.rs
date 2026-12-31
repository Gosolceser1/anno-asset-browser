//! The colours of clothes, skin and hair in Anno 117 (app/model_random.py, `multi_dye_columns` of
//! app/glb_materials.py). A palette is a small picture: a column for each variation, a row for each
//! part of the mask. Which column a model takes comes from its number, for a copy from that and its
//! place in the list: model_common.fxh, round(fmod(number + entity, width)).
use std::collections::HashMap;
use std::sync::Arc;

use anno_files::game::Game;
use anno_files::material::{Dye, Material, Worn};
use anno_render::unpacked::Pixels;

/// The palettes that were read.
#[derive(Default)]
pub struct Dyes(HashMap<(String, u8), Option<Columns>>);

/// The two colours of each column of a palette.
type Columns = Arc<Vec<[[f32; 3]; 2]>>;

impl Dyes {
    /// Give the *looks* of the model with that *number* what they wear. What cannot be read is told
    /// and stays without.
    pub fn wear(&mut self, looks: &mut [Material], number: u32, game: &Game) {
        for look in looks {
            let Dye::Palette { palette, parts, .. } = &look.dye else { continue };
            // Only Anno 117 has palettes, and it reads zeros where one is not there (`zeros`).
            let Some(palette) = palette else {
                look.worn = Some(Worn { columns: Arc::new(vec![[[0.0; 3]; 2]]), number });
                continue;
            };
            let key = (palette.clone(), *parts);
            let read = || {
                let own = columns(&game.bytes(palette).ok()?, *parts);
                if own.is_none() {
                    crate::journal::tells(&format!("NOT DRAWN: the colours of {palette}"));
                }
                own.map(Arc::new)
            };
            let own = self.0.entry(key).or_insert_with(read).clone();
            look.worn = own.map(|columns| Worn { columns, number });
        }
    }
}

/// Both colours of each column, as they are stored; with one part or one row they are the same.
fn columns(file: &[u8], parts: u8) -> Option<Vec<[[f32; 3]; 2]>> {
    let own = Pixels::read(file, u32::MAX)?;
    let second = usize::from(parts).min(own.down).min(2) - 1;
    let color = |column: usize, row: usize| {
        let [red, green, blue, _] = own.own[row * own.across + column];
        [red, green, blue].map(|own| f32::from(own) / 255.0)
    };
    Some((0..own.across).map(|at| [color(at, 0), color(at, second)]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_render::unpacked::as_file;

    #[test]
    fn a_palette_has_a_column_for_each_variation() {
        let red = [255, 0, 0, 255];
        let pixels = [red, [0, 255, 0, 255], [0, 0, 255, 255], [51, 51, 51, 255]].concat();
        let file = as_file(2, 2, &pixels);
        let two = columns(&file, 2).unwrap();
        assert_eq!(two, [[[1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], [[0.0, 1.0, 0.0], [0.2; 3]]]);
        assert_eq!(columns(&file, 1).unwrap()[1], [[0.0, 1.0, 0.0]; 2]);
        let own = Worn { columns: Arc::new(two.clone()), number: 5 };
        assert_eq!((own.of(0), own.of(1)), (two[1], two[0]));
    }
}
