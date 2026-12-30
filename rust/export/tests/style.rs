//! What `anno_files::style_report` says of real mods. It stands here because the pictures are
//! unpacked by `anno_render`, which `anno_files` does not know.
use std::collections::{BTreeMap, BTreeSet};

use anno_files::catalogue::{Catalogue, Rank};
use anno_files::footprints::Ground;
use anno_files::game::Game;
use anno_files::regions::Regions;
use anno_files::style_report::With;
use anno_files::{mod_check, style_looks, style_report};
use anno_render::unpacked::Pixels;

#[test]
#[ignore = "needs the games, and mods in ANNO_STYLE_1800 and ANNO_STYLE_117"]
fn mods_are_told_what_differs() {
    let unpack = |file: &[u8]| {
        let own = Pixels::read(file, style_looks::SIDE)?;
        Some((own.across, own.own))
    };
    // The file for what was measured of the game, for each game its own.
    let kept = std::env::var("ANNO_KEPT").ok();
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let kept = kept.as_ref().map(|own| format!("{own}-{}.list", folder.contains("117")));
        let kept = kept.as_deref().map(std::path::Path::new);
        let which = if folder.contains("117") { "ANNO_STYLE_117" } else { "ANNO_STYLE_1800" };
        for with in std::env::var(which).unwrap().split(';') {
            let game = Game::open_with(std::path::Path::new(folder), &[with.into()]).unwrap();
            let start = std::time::Instant::now();
            let lines = style_report::lines(
                &game,
                &mod_check::checked(&game),
                With { unpack: &unpack, kept },
            )
            .unwrap();
            assert!(lines.len() > 3);
            println!("== {} ms\n{}", start.elapsed().as_millis(), lines.join("\n"));
        }
    }
}

/// So many buildings of each game, and from so many different kinds and regions as there are.
const JUDGED: usize = 20;

/// The report must find little to say of the games' own work.
#[test]
#[ignore = "needs the games"]
fn the_games_own_are_judged() {
    let unpack = |file: &[u8]| {
        let own = Pixels::read(file, style_looks::SIDE)?;
        Some((own.across, own.own))
    };
    // The file for what was measured of the game, for each game its own.
    let kept = std::env::var("ANNO_KEPT").ok();
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let kept = kept.as_ref().map(|own| format!("{own}-{}.list", folder.contains("117")));
        let kept = kept.as_deref().map(std::path::Path::new);
        let game = Game::open(std::path::Path::new(folder)).unwrap();
        let catalogue = Catalogue::read(&game).unwrap();
        let (regions, _) = Regions::open(&game).unwrap();
        // One of each kind of each region in turn, those of a kind spread over its whole list.
        let mut kinds: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
        for own in catalogue.things.iter().filter(|own| own.rank == Rank::Built) {
            let Some(cfg) = own.files.iter().find(|own| own.ends_with(".cfg")) else { continue };
            if Ground::read(cfg, &game).is_none_or(|own| own.tiles.is_empty()) {
                continue;
            }
            let Some(guid) = own.guids.first() else { continue };
            let place = regions.of(*guid).join(", ");
            kinds.entry((own.group.clone(), place)).or_default().push(cfg.clone());
        }
        let step = (kinds.len() / JUDGED).max(1);
        // The rules were set by the first 20 (2); others show whether they hold.
        for part in [2, 1, 3] {
            let all: BTreeSet<String> = kinds
                .values()
                .step_by(step)
                .take(JUDGED)
                .map(|own| own[own.len() * part / 4].clone())
                .collect();
            let all: Vec<String> = all.into_iter().collect();
            let start = std::time::Instant::now();
            let found =
                style_report::judged(&game, &all, With { unpack: &unpack, kept }).unwrap().0;
            println!(
                "== {folder} {part}: {} judged, {} ms",
                found.len(),
                start.elapsed().as_millis()
            );
            for own in &found {
                println!("{}", own.lines().join("\n"));
            }
        }
    }
}
