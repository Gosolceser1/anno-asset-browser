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
    blown_for(STEPS, model, wind, strong)
}

/// The same after so many *steps*.
fn blown_for(
    steps: usize,
    model: &mut Model,
    wind: [f64; 2],
    strong: f64,
) -> Vec<(Vec<[f64; 3]>, f64, Matrix)> {
    let Some(woven) = model.cloths.clone() else { return Vec::new() };
    let laid_so = Laid { each: model.each, numbers: &model.numbers, still: STILL, again: &[] };
    let Some((drawn, mut stepped)) = laid(woven, &laid_so, SIDE) else { return Vec::new() };
    let bones = bones(model, wind, steps as f64 / 60.0);
    let stands = |own: &Drawn| {
        let bone = bones.get(own.bone?)?;
        on_bone(&bone.map(|own| own as f32), SIDE)
    };
    let stands: Vec<_> = drawn.iter().map(stands).collect();
    let mut ready = Vec::new();
    for _ in 0..steps {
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

/// The sails of ships of Anno 1800 under way: how far each bellies out of the shape in its file, in
/// the weather from four sides (as before) and by itself; and that none is left where a ship stands
/// that takes them in.
#[test]
#[ignore = "reads the installed Anno 1800 (ANNO_1800)"]
fn the_sails_of_a_ship_under_way_are_full() {
    let shelf = Shelf::read(Path::new(&std::env::var("ANNO_1800").unwrap())).unwrap();
    // The battle cruiser goes by steam and has no cloth.
    for (file, many) in [
        ("data/cdlc04/graphics/vehicles/skinpack_ships_01/clipper/clipper.cfg", 15),
        ("data/graphics/vehicle/frigate/frigate.cfg", 10),
        ("data/graphics/vehicle/battle_cruiser/battle_cruiser.cfg", 0),
    ] {
        let walks = shelf.catalogue.walks(file).unwrap();
        let under = |sequence| crate::plays::Picks { sequence, ..Default::default() };
        let count = |model: &Model| model.cloths.as_ref().map_or(0, |own| own.pieces.len());
        let stands = count(&shelf.model(file, under(None)).unwrap());
        let mut goes = shelf.model(file, under(Some(walks.sequence))).unwrap();
        let sails: Vec<bool> = goes
            .cloths
            .iter()
            .flat_map(|own| &own.pieces)
            .map(|own| own.says.blows_itself)
            .collect();
        println!("SAILS {file}: {stands} cloths stand, {} go, {walks:?}", sails.len());
        // How far the middle of each lies from where it is in its file, and which way.
        let far = |model: &mut Model, wind: [f64; 2]| -> Vec<([f64; 3], f64)> {
            let own: Vec<_> = blown(model, wind, 1.0).into_iter().map(|own| own.0).collect();
            let pieces = model.cloths.iter().flat_map(|own| &own.pieces);
            let each = pieces.zip(own).map(|(piece, now)| {
                let at = |corner: usize, axis: usize| {
                    f64::from(model.numbers[(piece.first as usize + corner) * model.each + axis])
                };
                let ways: Vec<[f64; 3]> = now
                    .iter()
                    .enumerate()
                    .map(|(corner, own)| {
                        [
                            own[0] - SIDE * at(corner, 0),
                            own[1] - at(corner, 1),
                            own[2] - at(corner, 2),
                        ]
                    })
                    .collect();
                let long = |own: &[f64; 3]| own.iter().map(|own| own * own).sum::<f64>().sqrt();
                let most = ways.iter().copied().max_by(|a, b| long(a).total_cmp(&long(b)));
                let most = most.unwrap_or_default();
                (most, long(&most))
            });
            each.collect()
        };
        let full = far(&mut goes, [1.0, 0.0]);
        let other = far(&mut goes, [0.0, 1.0]);
        for own in goes.cloths.iter_mut().flat_map(|own| &mut own.pieces) {
            own.says.blows_itself = false;
        }
        let sides = HEADINGS.map(|heading| {
            let (z, x) = f64::to_radians(heading).sin_cos();
            far(&mut goes, [x, z])
        });
        for (at, (way, long)) in full.iter().enumerate() {
            let before = sides.each_ref().map(|own| own[at].1);
            println!(
                "SAILS   {at}: by itself {} {long:.3} m to {way:.2?}, in the weather {before:.3?}",
                sails[at]
            );
            // Whatever the weather does.
            assert!(!sails[at] || (long - other[at].1).abs() < 1e-3, "{file} {at}");
        }
        assert!(sails.iter().all(|own| *own), "{file}");
        assert_eq!((stands, sails.len()), (0, many), "{file}");
    }
}

/// The clipper comes to its place and goes again: how much of its sails is out, second by second.
#[test]
#[ignore = "reads the installed Anno 1800 (ANNO_1800)"]
fn a_ship_takes_its_sails_in_and_lets_them_out() {
    let shelf = Shelf::read(Path::new(&std::env::var("ANNO_1800").unwrap())).unwrap();
    let file = "data/cdlc04/graphics/vehicles/skinpack_ships_01/clipper/clipper.cfg";
    let walks = Some(shelf.catalogue.walks(file).unwrap().sequence);
    let turned = |sequence, before| {
        let picks = crate::plays::Picks { sequence, before: Some(before), ..Default::default() };
        shelf.model(file, picks).unwrap()
    };
    // The middle distance of the corners of each sail from its own middle, all sails together.
    let wide = |model: &mut Model, seconds: f64| -> f64 {
        let sails = blown_for((seconds * 60.0) as usize, model, [1.0, 0.0], 0.2);
        assert_eq!(sails.len(), 15);
        let each = sails.iter().map(|(own, ..)| {
            let share = 1.0 / own.len() as f64;
            let sum = own.iter().fold([0.0; 3], |sum, own| {
                std::array::from_fn(|axis| sum[axis] + share * own[axis])
            });
            let far = |own: &[f64; 3]| (0..3).map(|at| (own[at] - sum[at]).powi(2)).sum::<f64>();
            own.iter().map(|own| share * far(own).sqrt()).sum::<f64>()
        });
        each.sum()
    };
    let mut comes = turned(None, walks);
    let mut goes = turned(walks, None);
    assert!(comes.cloths.iter().flat_map(|own| &own.pieces).all(|own| !own.says.blows_itself));
    let told = |model: &mut Model, all: &[f64]| -> Vec<f64> {
        all.iter().map(|&own| wide(model, own)).collect()
    };
    let takes_in = told(&mut comes, &[4.5, 5.5, 6.0, 6.5, 7.0, 7.5, 8.0, 9.0]);
    let lets_out = told(&mut goes, &[0.02, 0.2, 0.4, 0.8, 1.2, 1.6, 3.0]);
    println!("FURLS takes in {takes_in:.2?}, lets out {lets_out:.2?}");
    // What is left at 8 s is a line along its spar, as when it begins to be let out.
    assert!((takes_in[6] - lets_out[0]).abs() < 0.1 && takes_in[7] < 1e-3);
    assert!(takes_in.windows(2).all(|own| own[0] > own[1]) && takes_in[0] > lets_out[3]);
    assert!(lets_out.windows(2).take(5).all(|own| own[0] < own[1]));
    // Nothing turns without a sequence before, nor when it asks for the same sails.
    let same = turned(walks, walks);
    assert!(same.cloths.iter().flat_map(|own| &own.pieces).all(|own| own.says.furls.is_none()));
}

/// Ships of Anno 117 stop and go again: how much of their sails is out, half second by half second.
#[test]
#[ignore = "reads the installed Anno 117 (ANNO_117)"]
fn ships_of_anno_117_take_their_sails_in_and_let_them_out() {
    let shelf = Shelf::read(Path::new(&std::env::var("ANNO_117").unwrap())).unwrap();
    // Neutral, Idle 1 and Walk 1, as the .cfg files number them.
    let (stands, goes) = (Some(100_691_457), Some(100_694_785));
    for file in [
        "data/base/graphics/roman/units/ships/ship_02/ship_02.cfg",
        "data/base/graphics/roman/units/ships/flagship_01/flagship_01.cfg",
        "data/dlc03/graphics/egypt/units/ships/ship_01/ship_01.cfg",
        "data/base/graphics/celtic/units/ships/voada_ship/voada_ship_02.cfg",
    ] {
        let turned = |sequence, before| {
            let picks = crate::plays::Picks { sequence, before, ..Default::default() };
            shelf.model(file, picks).unwrap()
        };
        let furls = |model: &Model| {
            let pieces = model.cloths.iter().flat_map(|own| &own.pieces);
            pieces.map(|own| own.says.furls.is_some()).collect::<Vec<_>>()
        };
        let [idle, under] = [stands, goes].map(|own| furls(&turned(own, None)));
        assert!(!idle.contains(&true) && !under.contains(&true), "{file}");
        let mut far = Vec::new();
        for (now, before) in [(stands, goes), (goes, stands)] {
            let mut model = turned(now, Some(before));
            let turn = furls(&model);
            // It is taken up to its yard, whose length stays: how high it hangs tells.
            let tall = |own: &[[f64; 3]]| {
                let share = 1.0 / own.len() as f64;
                let middle = own.iter().map(|own| own[1]).sum::<f64>() * share;
                own.iter().map(|own| (own[1] - middle).abs()).sum::<f64>() * share
            };
            let mut at = |seconds: f64| -> f64 {
                let sails = blown_for((seconds * 60.0) as usize, &mut model, [1.0, 0.0], 0.2);
                sails.iter().zip(&turn).filter(|own| *own.1).map(|own| tall(&own.0.0)).sum()
            };
            let all = [0.1, 0.5, 1.0, 1.5, 2.0, 4.0].map(&mut at);
            println!("FURLS {file} {now:?}: {:?} of {}, {all:.2?}", turn, idle.len());
            far.push((all, turn.contains(&true)));
        }
        let [(takes_in, one), (lets_out, other)] = far[..] else { panic!() };
        if !(one && other) {
            println!("FURLS {file}: NOTHING TURNS");
            continue;
        }
        assert!(takes_in.windows(2).all(|own| own[0] > own[1]) && takes_in[5] < 1e-3, "{file}");
        assert!(lets_out.windows(2).take(4).all(|own| own[0] < own[1]), "{file}");
    }
}

/// Slow motion is slow, not calm: the sails of the clipper belly in it as they do else, and go on
/// without a leap.
#[test]
#[ignore = "reads the installed Anno 1800 (ANNO_1800)"]
fn sails_of_anno_1800_stay_full_in_slow_motion() {
    let shelf = Shelf::read(Path::new(&std::env::var("ANNO_1800").unwrap())).unwrap();
    let file = "data/cdlc04/graphics/vehicles/skinpack_ships_01/clipper/clipper.cfg";
    let sequence = Some(shelf.catalogue.walks(file).unwrap().sequence);
    slowly(&shelf, file, sequence);
}

/// The same with a ship of Anno 117, in its Walk 1.
#[test]
#[ignore = "reads the installed Anno 117 (ANNO_117)"]
fn sails_of_anno_117_stay_full_in_slow_motion() {
    let shelf = Shelf::read(Path::new(&std::env::var("ANNO_117").unwrap())).unwrap();
    let file = "data/base/graphics/roman/units/ships/ship_02/ship_02.cfg";
    slowly(&shelf, file, Some(100_694_785));
}

/// The cloth of that *file* at full speed and slower and slower.
fn slowly(shelf: &Shelf, file: &str, sequence: Option<i64>) {
    const PICTURE: f64 = 1.0 / 60.0;
    let picks = crate::plays::Picks { sequence, ..Default::default() };
    let mut model = shelf.model(file, picks).unwrap();
    let woven = model.cloths.clone().unwrap();
    let laid_so = Laid { each: model.each, numbers: &model.numbers, still: STILL, again: &[] };
    let (mut drawn, stepped) = laid(woven, &laid_so, SIDE).unwrap();
    let bones = bones(&mut model, [1.0, 0.0], 4.0);
    let stands = |own: &Drawn| on_bone(&bones.get(own.bone?)?.map(|own| own as f32), SIDE);
    let stands: Vec<_> = drawn.iter().map(stands).collect();
    let mut swings = Swings::new(stepped);
    swings.is_check = true;
    let far = |a: &[f32], b: &[f32], each: usize| {
        let corners = a.chunks_exact(each).zip(b.chunks_exact(each));
        let ways = corners.map(|(a, b)| (0..3).map(|at| (a[at] - b[at]).powi(2)).sum::<f32>());
        ways.fold(0.0, f32::max).sqrt()
    };
    let of = |all: &[Drawn]| all.iter().map(|own| own.now.clone()).collect::<Vec<_>>();
    let file = of(&drawn);
    let mut plays = |pace: f64, pictures: usize| {
        let (mut belly, mut leap) = (0.0, 0f32);
        for number in 0..pictures {
            let before = of(&drawn);
            let felt = (stands.clone(), Vec::new());
            swings.go([pace * PICTURE, PICTURE], [1.0, 0.0], None, felt, Vec::new(), 0);
            swings.fetch(&mut drawn);
            for (own, (before, file)) in drawn.iter().zip(before.iter().zip(&file)) {
                leap = leap.max(far(&own.now, before, own.each));
                if number >= pictures / 2 {
                    belly += far(&own.now, file, own.each);
                }
            }
        }
        // Paused in slow motion: nothing new for the card.
        assert!(pace == 1.0 || !swings.fetch(&mut drawn));
        (belly / (pictures - pictures / 2) as f32 / file.len() as f32, leap)
    };
    let (full, _) = plays(1.0, 600);
    let (_, leap) = plays(1.0, 200);
    for (pace, pictures) in [(0.3, 1000), (0.1, 3000), (0.02, 10000)] {
        let (belly, slow) = plays(pace, pictures);
        println!("SLOW {pace}: {belly:.3} of {full:.3} m, leaps {slow:.4} of {leap:.4} m");
        assert!((belly / full - 1.0).abs() < 0.15 && slow < 2.0 * pace as f32 * leap);
    }
    let (belly, slow) = plays(1.0, 600);
    println!("SLOW no more: {belly:.3} of {full:.3} m, leaps {slow:.4} of {leap:.4} m");
}
