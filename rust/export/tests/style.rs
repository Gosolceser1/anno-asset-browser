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

/// So many buildings of each game that no rule was set by, and so many kinds of the others.
const JUDGED: usize = 40;
const KINDS: usize = 20;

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
        let step = (kinds.len() / KINDS).max(1);
        let some = || kinds.values().step_by(step).take(KINDS);
        // The limits were set by these, and later by the lots 2 to 5, too.
        let known: BTreeSet<String> = [1, 2, 3]
            .iter()
            .flat_map(|at| some().map(move |own| own[own.len() * at / 4].clone()))
            .collect();
        // Whether they hold, only buildings can show that are not among them: each kind in turn.
        let left: Vec<Vec<&String>> = kinds
            .values()
            .map(|own| own.iter().filter(|own| !known.contains(*own)).collect::<Vec<_>>())
            .collect();
        let most = left.iter().map(Vec::len).max().unwrap_or(0);
        let others: Vec<&String> = (0..most)
            .flat_map(|at| left.iter().filter_map(move |own| own.get(at).copied()))
            .collect();
        let far = (others.len() / JUDGED).max(1);
        let others = |from: usize| -> Vec<String> {
            others.iter().skip(from).step_by(far).take(JUDGED).map(|own| (*own).clone()).collect()
        };
        assert!(far > 6, "too few buildings for seven lots");
        let known: Vec<String> = known.iter().cloned().collect();
        let lots = std::env::var("ANNO_LOTS").unwrap_or("1 2 3 4 5 6 7".into());
        for part in lots.split(' ').map(|own| own.parse::<usize>().unwrap()) {
            let all = if part == 1 { known.clone() } else { others(part - 2) };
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
