//! The colour of an owner in the picture of a material, as the shaders mix it: glTF has no word for it. The logo on a flag
//! lies by other places than the cloth's own picture, so it is carried over triangle by triangle (cloth.fx of Anno 1800).
use anno_files::rdm::Mesh;
use anno_render::unpacked::Pixels;

/// Of a corner: its place on the picture, and on the logo.
type Corner = [f64; 4];
/// How far beside a triangle its logo still goes, in pixels: pictures are looked at between their pixels.
const BESIDE: f64 = 2.0;
/// Two triangles on one place of the picture show the same part of the logo.
const SAME: f64 = 0.01;

/// The triangles of the *meshes* with the material of that *slot*.
pub fn triangles(meshes: &[Mesh], slot: usize) -> Vec<[Corner; 3]> {
    let of = |mesh: &Mesh, at: u32| {
        let ([u, v], [x, y]) = (*mesh.uvs.get(at as usize)?, *mesh.second_uvs.get(at as usize)?);
        Some([u, v, x, y].map(f64::from))
    };
    let mut found = Vec::new();
    for mesh in meshes {
        for group in mesh.groups.iter().filter(|own| own.material as usize == slot) {
            let (first, count) = (group.first as usize, group.count as usize);
            let own = mesh.indices.get(first..first + count).unwrap_or_default();
            found.extend(
                own.as_chunks::<3>()
                    .0
                    .iter()
                    .filter_map(|&[a, b, c]| Some([of(mesh, a)?, of(mesh, b)?, of(mesh, c)?])),
            );
        }
    }
    found
}

/// How much each pixel of a picture takes from the *logo*. False: a place of the picture is used twice, with other
/// parts of the logo; the first one counts.
pub fn shares(
    [across, down]: [usize; 2],
    all: &[[Corner; 3]],
    logo: &Pixels,
    is_inverted: bool,
) -> (Vec<f64>, bool) {
    let mut places: Vec<Option<[f64; 2]>> = vec![None; across * down];
    let mut is_clear = true;
    for beside in [0.0, BESIDE] {
        for own in all {
            let [a, b, c] = own.map(|[u, v, ..]| [u * across as f64 - 0.5, v * down as f64 - 0.5]);
            let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
            if area.abs() < 1e-9 {
                continue;
            }
            // How much a corner weighs less for each pixel away from the side across from it.
            let long = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) / area.abs();
            let least = [long(b, c), long(c, a), long(a, b)].map(|own| -beside * own - 1e-9);
            let ends = |at: usize| {
                let own = [a[at], b[at], c[at]];
                let low = own.into_iter().fold(f64::MAX, f64::min) - beside;
                let high = own.into_iter().fold(f64::MIN, f64::max) + beside;
                low.ceil() as i64..=high.floor() as i64
            };
            for y in ends(1) {
                for x in ends(0) {
                    let at = [x as f64, y as f64];
                    let side = |a: [f64; 2], b: [f64; 2]| {
                        ((b[0] - a[0]) * (at[1] - a[1]) - (at[0] - a[0]) * (b[1] - a[1])) / area
                    };
                    let shares = [side(b, c), side(c, a), side(a, b)];
                    if shares.iter().zip(least).any(|(own, least)| *own < least) {
                        continue;
                    }
                    let place = [2, 3].map(|part| {
                        shares.iter().zip(own).map(|(share, own)| share * own[part]).sum::<f64>()
                    });
                    let pixel = &mut places[y.rem_euclid(down as i64) as usize * across
                        + x.rem_euclid(across as i64) as usize];
                    match pixel {
                        None => *pixel = Some(place),
                        Some(own) if beside == 0.0 => {
                            is_clear &= (0..2).all(|at| (own[at] - place[at]).abs() < SAME);
                        }
                        Some(_) => {}
                    }
                }
            }
        }
    }
    let edge = [logo.across, logo.down].map(|own| 0.5 / own as f64);
    let share = |place: Option<[f64; 2]>| {
        place.map_or(0.0, |[x, y]| {
            let [x, y] = [x.clamp(edge[0], 1.0 - edge[0]), y.clamp(edge[1], 1.0 - edge[1])];
            let own = logo.between(x, y)[3];
            if is_inverted { 1.0 - own } else { own }
        })
    };
    (places.into_iter().map(share).collect(), is_clear)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_logo_lies_by_its_own_places() {
        // Its left half is there.
        let own = (0..16).map(|at| [0, 0, 0, if at % 4 < 2 { 255 } else { 0 }]).collect();
        let logo = Pixels { across: 4, down: 4, own };
        // The cloth is the upper half of the picture, and the logo is on it once.
        let corner = |x: f64, y: f64| [x, y / 2.0, x, y];
        let all = [
            [corner(0., 0.), corner(1., 0.), corner(1., 1.)],
            [corner(0., 0.), corner(1., 1.), corner(0., 1.)],
        ];
        let (found, is_clear) = shares([16, 16], &all, &logo, false);
        assert!(is_clear);
        assert_eq!([found[0], found[15], found[7 * 16 + 1], found[12 * 16]], [1.0, 0.0, 1.0, 0.0]);
        let (found, _) = shares([16, 16], &all, &logo, true);
        assert_eq!([found[0], found[15], found[12 * 16]], [0.0, 1.0, 0.0]);
        let turned = all.map(|own| own.map(|[u, v, x, y]| [u, v, 1.0 - x, y]));
        assert!(!shares([16, 16], &[all, turned].concat(), &logo, false).1);
    }
}
