//! A generated patch of ordinary terrain has no verified shore placement.
//! Keep the complete diagram and inspection view. Omit an incompatible
//! stage before road planning so nothing tries to deliver to its old site.
use super::{Chain, Kind, Shelf, Which};

pub(crate) const NEEDS_SHORE: &str = "Chain includes shoreline sites";

fn restricted(names: &[String]) -> Option<&str> {
    if names.iter().any(|s| matches!(s.as_str(), "Terrain" | "Terrain_Including_Beach")) {
        return None;
    }
    names.iter().map(String::as_str).find(|s| {
        matches!(*s, "Coast" | "Water_Including_Coast" | "Water_Excluding_Coast" | "Beach")
    })
}

pub(super) fn check(
    shelf: &Shelf,
    chain: &Chain,
    kinds: &mut Vec<Kind>,
    said: &mut Vec<String>,
    land: bool,
) -> Result<(), String> {
    if shelf.which() != Which::Anno1800 {
        return Ok(());
    }
    let mut skipped = Vec::new();
    kinds.retain(|kind| {
        let Some(stage) = chain.stages.iter().chain(&chain.help).nth(kind.stage) else {
            return true;
        };
        let id = stage.building.guid;
        let terrain = |id| shelf.grounds_1800(id).and_then(restricted);
        let needs = terrain(id).map(|g| (id, g)).or_else(|| {
            stage.whole.modules.iter().find_map(|(m, _)| {
                let used = kind.one.iter().skip(1).any(|s| m.files.contains(&s.cfg));
                if !used {
                    return None;
                }
                Some((m.guid, terrain(m.guid)?))
            })
        });
        let Some((site, ground)) = needs else { return true };
        let part = if site == id { String::new() } else { format!(" with module {site}") };
        skipped.push(format!(
            "{} × {} ({id}){part} needs a shore ({ground}). No verified site on this land.",
            kind.many, stage.building.name
        ));
        !land
    });
    if !skipped.is_empty() {
        said.push(NEEDS_SHORE.into());
        if land {
            if kinds.is_empty() {
                return Err(format!("{} Turn off ground to inspect the chain.", skipped.join(" ")));
            }
            said.extend(skipped.into_iter().map(|s| format!("NOT DRAWN: {s}")));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain_scene::{Chains, preview};

    #[test]
    fn a_water_label_is_not_a_terrain_restriction() {
        for name in ["water", "Marine ornament", "NormalLand", "Terrain_Including_Beach"] {
            assert_eq!(restricted(&[name.into()]), None);
        }
        assert_eq!(restricted(&["Coast".into(), "Terrain".into()]), None);
        assert_eq!(restricted(&["Water_Including_Coast".into()]), Some("Water_Including_Coast"));
    }

    #[test]
    #[ignore = "installed Anno 1800 chains"]
    fn inland_layout_keeps_only_the_supported_parts_of_a_chain() {
        let shelf = Shelf::read(std::env::var("ANNO_1800").unwrap().as_ref()).unwrap();
        let chains = Chains::read(&shelf.game).unwrap();
        for id in [500506, 500017, 500029, 137596] {
            let chain = chains.whole(id).unwrap();
            let make = |land| preview(&shelf, &chains, id, Default::default(), None, land).unwrap();
            let (full, roads) = make(false);
            let (dry, paths) = make(true);
            println!(
                "{id}: full {}/{}/{} dry {}/{}/{} (stands, streets, carts)",
                full.stands.len(),
                roads.len(),
                full.goes.len(),
                dry.stands.len(),
                paths.len(),
                dry.goes.len()
            );
            for line in &dry.said {
                if line.contains("shore") || line.contains("Warehouse access") {
                    println!("{line}");
                }
            }
            for stage in chain.stages.iter().chain(&chain.help) {
                let Some(cfg) = stage.look else { continue };
                let count =
                    |w: &super::super::Whole| w.stands.iter().filter(|s| s.cfg == cfg).count();
                let n = count(&full);
                if n == 0 {
                    continue;
                }
                let guid = stage.building.guid;
                let wet = shelf.grounds_1800(guid).and_then(restricted).is_some();
                assert_eq!(count(&dry), if wet { 0 } else { n }, "{guid}");
            }
            assert!(!dry.stands.is_empty());
            if id == 500506 {
                assert_eq!(roads.len(), 49);
                assert!(paths.is_empty());
                assert!(dry.goes.is_empty());
                for guid in [100783, 100784] {
                    assert!(
                        dry.said.iter().any(|s| s.contains(&format!("({guid}) needs a shore")))
                    );
                }
            }
            if id == 500017 {
                assert!(dry.said.iter().any(|s| s.contains("(1010560) needs a shore")));
                assert!(dry.said.iter().any(|s| s.contains("4/4 producers")));
            }
        }
    }
}
