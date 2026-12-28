//! Every shader is built by the graphics card: what only one kind of object needs would else fail when somebody
//! opens such a one.
use std::path::Path;

use crate::card::Card;
use crate::picture::Scene;

const VERTEX: u32 = 0x8B31; // the words of glcorearb.h
const FRAGMENT: u32 = 0x8B30;
const COMPUTE: u32 = 0x91B9;

/// With the pieces that the program puts into them (`mirror.rs`).
fn whole(text: &str) -> String {
    const CAMERA: &str = include_str!("../../render/shaders/mirror_camera.glsl");
    const DEPTH: &str = include_str!("../../render/shaders/mirror_117_depth.glsl");
    text.replace("//CAMERA", CAMERA).replace("//DEPTH", DEPTH)
}

/// The files that are shaders by themselves: (how many, what the driver says against some).
fn files(card: &Card) -> (usize, Vec<String>) {
    let (mut many, mut faults) = (0, Vec::new());
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../render/shaders");
    for file in std::fs::read_dir(folder).unwrap().map(|own| own.unwrap().path()) {
        let kind = match file.extension().and_then(|own| own.to_str()) {
            Some("vert") => VERTEX,
            Some("frag") => FRAGMENT,
            Some("comp") => COMPUTE,
            _ => continue, // a part of others
        };
        let text = whole(&std::fs::read_to_string(&file).unwrap());
        if !text.starts_with("#version") || text.contains('@') || text.contains("#ifdef WATER") {
            continue; // the program puts something into it
        }
        many += 1;
        if let Err(why) = card.compiles(kind, &text) {
            faults.push(format!("{}: {why}", file.display()));
        }
    }
    (many, faults)
}

/// What the driver says against any of them, and against the versions of the scene shader.
pub fn faults(card: &Card) -> Vec<String> {
    let (many, mut faults) = files(card);
    assert!(many > 20, "only {many} files were read");
    let scene = Scene::new(card, crate::stand_in::model(), None).unwrap();
    let (versions, found) = scene.tries_all();
    faults.extend(found);
    println!("{many} files and {versions} versions of the scene shader are built");
    faults
}
