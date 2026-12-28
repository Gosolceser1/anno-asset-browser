//! Whether the cloth of the games goes where the wind goes, also on what turns with it: stepped as in the program,
//! without a card.
use std::collections::BTreeMap;
use std::path::Path;

use anno_files::turning::View;
use anno_render::matrix::moved;

use super::*;
use crate::living::STILL;
use crate::model::Model;
use crate::shelf::Shelf;

const STEPS: usize = 240;
/// `Cloths::side` of both games.
const SIDE: f64 = -1.0;
/// A cloth that faces the wind less than that is pushed to its sides by it, where it is round.
const FACES: f64 = 0.5;
const HEADINGS: [f64; 4] = [0.0, 90.0, 180.0, 270.0];

/// Which bone holds the corner *first*, and all of them so many seconds after it began in that *wind*.
fn bones(model: &mut Model, wind: [f64; 2], seconds: f64) -> Vec<Matrix> {
    let Some(living) = &mut model.living else { return Vec::new() };
    living.sees(View { wind: Some(wind), ..View::default() });
    living.bones(seconds).iter().map(|own| own.map(f64::from)).collect()
}

/// Of each cloth where its corners are in the game after `STEPS` in a *wind* so *strong*, how much it faces that,
/// 0 to 1, and its bone.
fn blown(model: &mut Model, wind: [f64; 2], strong: f64) -> Vec<(Vec<[f64; 3]>, f64, Matrix)> {
    let Some(woven) = model.cloths.clone() else { return Vec::new() };
    let laid_so = Laid { each: model.each, numbers: &model.numbers, still: STILL, again: &[] };
    let Some((drawn, mut stepped)) = laid(woven, &laid_so, SIDE) else { return Vec::new() };
    let bones = bones(model, wind, STEPS as f64 / 60.0);
    let stands = |own: &Drawn| {
        let bone = bones.get(own.bone?)?;
        on_bone(&bone.map(|own| own as f32), SIDE)
    };
    let stands: Vec<_> = drawn.iter().map(stands).collect();
    let mut ready = Vec::new();
    for _ in 0..STEPS {
        ready = stepped.step(&Wanted {
            seconds: 1.0 / 60.0,
            wind: wind.map(|own| own * strong),
            seen: None,
            felt: Vec::new(),
            stands: stands.clone(),
            carries: Vec::new(),
            damage: 0,
        });
    }
    let each = drawn.iter().zip(ready).map(|(own, (now, _))| {
        let bone = own.bone.and_then(|own| bones.get(own)).copied().unwrap_or(UNMOVED);
        let corners = now.chunks_exact(own.each).map(|own| {
            let [x, y, z, _] = moved(&bone, [own[0], own[1], own[2]].map(f64::from));
            [SIDE * x, y, z]
        });
        let mut turns = bone;
        turns[12..15].fill(0.0);
        let faces = |own: &[f32]| {
            let [x, y, z, _] = moved(&turns, [own[5], own[6], own[7]].map(f64::from));
            let long = (x * x + y * y + z * z).sqrt().max(f64::MIN_POSITIVE);
            (SIDE * x * wind[0] + z * wind[1]).abs() / long
        };
        let share = own.each as f64 / now.len().max(1) as f64;
        let faces = now.chunks_exact(own.each).map(faces).sum::<f64>() * share;
        (corners.collect(), faces, bone)
    });
    each.collect()
}

/// Where each cloth is when nothing blows and in winds all around, and what it hangs on.
fn looks_closer(model: &mut Model) {
    let of = |own: &[[f64; 3]]| {
        let (mut low, mut high, mut sum) = ([f64::MAX; 3], [f64::MIN; 3], [0.0; 3]);
        for corner in own {
            for axis in 0..3 {
                low[axis] = low[axis].min(corner[axis]);
                high[axis] = high[axis].max(corner[axis]);
                sum[axis] += corner[axis] / own.len() as f64;
            }
        }
        format!("middle {sum:.3?}, {low:.2?} to {high:.2?}")
    };
    for (at, own) in model.cloths.iter().flat_map(|own| &own.pieces).enumerate() {
        println!("CLOSE {at} as in its file: {:?} {:?}", own.stands, own.says);
    }
    println!("CLOSE no wind");
    let still = blown(model, [1.0, 0.0], 0.0);
    still.iter().enumerate().for_each(|(at, own)| println!("CLOSE   {at}: {}", of(&own.0)));
    for heading in (0..360).step_by(30).chain([85, 95]) {
        let (z, x) = f64::from(heading).to_radians().sin_cos();
        println!("CLOSE {heading} degrees: {x:.2} {z:.2}");
        let own = blown(model, [x, z], 1.0);
        own.iter().enumerate().for_each(|(at, own)| println!("CLOSE   {at}: {}", of(&own.0)));
    }
}

/// ANNO_GAMES: which way the wind moves each cloth, against which way it blows.
#[test]
#[ignore = "reads the installed games of ANNO_GAMES"]
fn cloth_goes_where_the_wind_goes() {
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let shelf = Shelf::read(Path::new(folder)).unwrap();
        let mut all: BTreeMap<(&str, i64), Vec<f64>> = BTreeMap::new();
        let mut worst: Vec<(f64, String)> = Vec::new();
        let mut counts = [0; 5];
        // All that turn to the wind, and some of the others.
        let says = |own: &str, what: &[u8]| {
            let text = shelf.game.bytes(own).unwrap_or_default().to_ascii_lowercase();
            text.windows(what.len()).any(|own| own == what)
        };
        let names =
            shelf.game.names().filter(|own| own.starts_with("data/") && own.ends_with(".cfg"));
        let cloths: Vec<&str> = names.filter(|own| says(own, b">cloth<")).collect();
        let (turning, others): (Vec<&str>, Vec<&str>) =
            cloths.iter().partition(|own| says(own, b"<alignment>2<"));
        println!(
            "WIND {:?}: {} files turn, {} others",
            shelf.game.which,
            turning.len(),
            others.len()
        );
        let some = |own: Vec<&str>, most: usize| -> Vec<String> {
            let each = own.len().div_ceil(most).max(1);
            own.into_iter().step_by(each).map(str::to_owned).collect()
        };
        let begun = std::time::Instant::now();
        // ONLY: a part of the name of the only one that is looked at, and closer.
        let only = std::env::var("ONLY").unwrap_or_default();
        let each = if only.is_empty() { 60 } else { usize::MAX };
        for file in &[some(turning, 40), some(others, each)].concat() {
            if begun.elapsed().as_secs() > 50 {
                println!("WIND stopped at {file}");
                break;
            }
            if !file.contains(&only) {
                continue;
            }
            let Ok(mut model) = shelf.model(file, Default::default()) else { continue };
            if !only.is_empty() {
                looks_closer(&mut model);
            }
            for own in model.cloths.iter().flat_map(|own| &own.pieces) {
                let is_sized = own.stands.scale.iter().any(|own| (own.abs() - 1.0).abs() > 1e-3);
                let is_loose = own.says.tears && own.sheet.tears.iter().any(|own| *own < u8::MAX);
                counts[0] += 1;
                counts[1] += usize::from(is_sized);
                counts[2] += usize::from(own.says.tears);
                counts[3] += usize::from(is_loose);
                counts[4] += usize::from(own.says.shares);
            }
            let pieces = model.cloths.iter().flat_map(|own| &own.pieces);
            let by_itself: Vec<bool> = pieces.map(|own| own.says.blows_itself).collect();
            let mut first: Vec<Matrix> = Vec::new();
            for heading in HEADINGS {
                let (z, x) = f64::to_radians(heading).sin_cos();
                let still = blown(&mut model, [x, z], 0.0);
                let windy = blown(&mut model, [x, z], 1.0);
                if first.is_empty() {
                    first = still.iter().map(|own| own.2).collect();
                }
                for (at, ((calm, faces, bone), (own, ..))) in still.iter().zip(&windy).enumerate() {
                    let share = 1.0 / own.len().max(1) as f64;
                    let sum = own.iter().zip(calm).fold([0.0; 2], |sum, (own, calm)| {
                        [sum[0] + (own[0] - calm[0]) * share, sum[1] + (own[2] - calm[2]) * share]
                    });
                    let far = sum[0].hypot(sum[1]);
                    if far < 1e-3 {
                        continue;
                    }
                    let goes = (sum[0] * x + sum[1] * z) / far;
                    let turned = (0..12).any(|on| (bone[on] - first[at][on]).abs() > 0.01);
                    let how = match (turned, *bone == UNMOVED) {
                        (_, true) => "stands",
                        (true, _) => "turns to the wind",
                        _ => "moves by itself",
                    };
                    let how = match by_itself.get(at) {
                        Some(true) => "has a wind of its own",
                        _ if *faces < FACES => "lies along it",
                        _ => how,
                    };
                    all.entry((how, heading as i64)).or_default().push(goes);
                    worst.push((
                        goes,
                        format!("{how}, {heading}: {far:.3} m, faces {faces:.2}, {file} {at}"),
                    ));
                }
            }
        }
        for ((how, heading), own) in &all {
            let (many, mean) = (own.len(), own.iter().sum::<f64>() / own.len() as f64);
            let against = own.iter().filter(|own| **own < 0.0).count();
            println!("WIND {how}, {heading}: {many} cloths, mean {mean:.2}, against it {against}");
        }
        let [all_of_them, sized, tears, loose, shares] = counts;
        println!(
            "WIND {all_of_them} pieces: {sized} not of size 1, {tears} tear, {loose} of these have pins \
             that damage frees, {shares} share"
        );
        worst.sort_by(|one, other| one.0.total_cmp(&other.0));
        worst.iter().take(12).for_each(|own| println!("WORST {:.2} {}", own.0, own.1));
    }
}
