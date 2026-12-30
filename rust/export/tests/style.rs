//! What `anno_files::style_report` says of real mods. It stands here because the pictures are
//! unpacked by `anno_render`, which `anno_files` does not know.
use anno_files::game::Game;
use anno_files::{mod_check, style_looks, style_report};
use anno_render::unpacked::Pixels;

#[test]
#[ignore = "needs the games, and mods in ANNO_STYLE_1800 and ANNO_STYLE_117"]
fn mods_are_told_what_differs() {
    let unpack = |file: &[u8]| {
        let own = Pixels::read(file, style_looks::SIDE)?;
        Some((own.across, own.own))
    };
    for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
        let which = if folder.contains("117") { "ANNO_STYLE_117" } else { "ANNO_STYLE_1800" };
        for with in std::env::var(which).unwrap().split(';') {
            let game = Game::open_with(std::path::Path::new(folder), &[with.into()]).unwrap();
            let start = std::time::Instant::now();
            let lines = style_report::lines(&game, &mod_check::checked(&game), &unpack).unwrap();
            assert!(lines.len() > 3);
            println!("== {} ms\n{}", start.elapsed().as_millis(), lines.join("\n"));
        }
    }
}
