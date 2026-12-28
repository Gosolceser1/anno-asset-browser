//! What a building is like as a ruin: the smoke that rises from it (both games), and the file that is shown in its
//! place (Anno 117). Assets say it, what they do not say their template, and then the defaults of properties.xml.
//!
//! The smoke, 0x140cf46f3 of Anno 1800 (fields of `Attackable`, read at 0x142069260) and 0x1437b1ecf of Anno 117
//! (`Health`, read at 0x14295f310), both read again 2026-12-27: a number of them from `Min` to `Max`, both included, and
//! none when `Min` is above `Max`; each any of the files, anywhere on the ground plan less a border, turned anyhow.
use std::collections::HashMap;

use crate::catalogue;
use crate::cfg::{Node, resolved};
use crate::game::{Game, Which};
use crate::inherited::{self, Assets};
use crate::ships::down;

/// The one of `UsedRuinStateBehavior` with a file of its own.
const REPLACED: &str = "ReplaceWithCustomMesh";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ruin {
    /// Each smoke is one of these.
    pub smokes: Vec<String>,
    /// So many of them rise, from the first number to the second.
    pub count: [usize; 2],
    /// The share of the ground plan, all around, in which none rises.
    pub border: f64,
    /// Anno 117: what is shown in the place of the building.
    pub mesh: Option<String>,
}

/// For each .cfg the ruin of the first asset that shows it, of those that have one.
pub fn read(game: &Game) -> Result<HashMap<String, Ruin>, String> {
    let from = catalogue::sources(game.which);
    let text = game.bytes(from.assets)?;
    of_text(&text, game).ok_or_else(|| format!("{}: what a ruin is like is not readable", from.assets))
}

fn of_text(text: &[u8], game: &Game) -> Option<HashMap<String, Ruin>> {
    let path = match game.which {
        Which::Anno1800 => "attackable",
        Which::Anno117 => "health",
    };
    let usual = inherited::usual(game, &[path])?;
    let defaults = game.bytes(catalogue::sources(game.which).properties).ok()?;
    let defaults = Node::read(&String::from_utf8_lossy(&defaults));
    let defaults = default(&defaults, path);
    let mut assets = Assets::read(text, b"<RuinSmokeParticles>\n<CustomRuinStateCfg>")?;
    let mut found = HashMap::new();
    for line in assets.with_tag() {
        let Some(own) = assets.whole(&line, &[path], &usual) else { continue };
        let mut ruin = ruin(&own, defaults);
        ruin.smokes.retain(|own| game.has(own));
        ruin.mesh = ruin.mesh.filter(|own| game.has(own));
        if ruin.smokes.is_empty() && ruin.mesh.is_none() {
            continue;
        }
        if let Some(file) = assets.first(&line, |own| inherited::files(own, game)).into_iter().next() {
            found.entry(file).or_insert(ruin);
        }
    }
    Some(found)
}

/// What properties.xml says of *name* where nobody says anything.
fn default<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    let own = || node.children.iter().find(|own| own.name == "defaultvalues")?.child(name);
    own().or_else(|| node.children.iter().find_map(|own| default(own, name)))
}

fn ruin(own: &Node, defaults: Option<&Node>) -> Ruin {
    let value = |name: &str| {
        let all = [Some(own), defaults].into_iter().flatten().map(|own| own.value(name).trim());
        all.into_iter().find(|own| !own.is_empty()).unwrap_or_default().to_owned()
    };
    let list = own.child("ruinsmokeparticles").into_iter().flat_map(|own| &own.children);
    let smokes = list.map(|own| own.value("smokeparticlefilepath")).filter(|own| !own.is_empty());
    let mut smokes: Vec<String> = smokes.map(|own| resolved("", own)).collect();
    let count = ["ruinsmokeparticlesmin", "ruinsmokeparticlesmax"].map(|own| value(own).parse().ok());
    let border = value("ruinsmokeparticlerectborderpercent").parse().ok();
    // NOT FOUND, or fewer at most than at least: none.
    let (count, border) = match (count, border) {
        ([Some(least), Some(most)], Some(border)) if least <= most && most > 0 => ([least, most], border),
        _ => {
            smokes.clear();
            ([0, 0], 0.0)
        }
    };
    let state = down(own, &["ruinstateconfig"]);
    let state = state.filter(|own| own.value("usedruinstatebehavior").eq_ignore_ascii_case(REPLACED));
    let mesh = state.map(|own| own.value("customruinstatecfg")).filter(|own| !own.is_empty());
    Ruin { smokes, count, border, mesh: mesh.map(|own| resolved("", own)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMOKE: &str = "<RuinSmokeParticles><Item><SmokeParticleFilePath>data/s.cfg</SmokeParticleFilePath></Item>\
        </RuinSmokeParticles>";

    #[test]
    fn a_ruin_smokes_as_often_as_somebody_says() {
        let counts = |least: u8, most: u8| {
            format!("<RuinSmokeParticlesMin>{least}</RuinSmokeParticlesMin><RuinSmokeParticlesMax>{most}\
                </RuinSmokeParticlesMax>")
        };
        let border = "<RuinSmokeParticleRectBorderPercent>0.2</RuinSmokeParticleRectBorderPercent>";
        let defaults = Node::read(&format!("{}{border}", counts(0, 4)));
        let of = |more: &str, usual| ruin(&Node::read(&format!("{SMOKE}{more}")), usual);
        let own = of(&counts(1, 3), Some(&defaults));
        assert_eq!((own.smokes, own.count, own.border), (vec!["data/s.cfg".to_owned()], [1, 3], 0.2));
        assert_eq!(of("", Some(&defaults)).count, [0, 4]);
        // Nobody says how many, none at most, fewer at most than at least.
        assert_eq!(of("", None).smokes.len(), 0);
        assert_eq!(of(&counts(0, 0), Some(&defaults)).smokes.len(), 0);
        assert_eq!(of(&counts(3, 1), Some(&defaults)).smokes.len(), 0);
    }

    #[test]
    fn only_one_behaviour_has_a_file_of_its_own() {
        let own = |how: &str| {
            let text = format!("<RuinStateConfig><UsedRuinStateBehavior>{how}</UsedRuinStateBehavior>\
                <CustomRuinStateCfg>data/hall_ruin.cfg</CustomRuinStateCfg></RuinStateConfig>");
            ruin(&Node::read(&text), None).mesh
        };
        assert_eq!(own("ReplaceWithCustomMesh").as_deref(), Some("data/hall_ruin.cfg"));
        assert_eq!(own("AnimateWithRenderConditions"), None);
    }

    /// Every ruin of both games.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn the_ruins_of_the_games() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let all = read(&game).unwrap();
            let smoking = all.values().filter(|own| !own.smokes.is_empty()).count();
            let replaced = all.values().filter(|own| own.mesh.is_some()).count();
            println!("RUINS {:?}: {smoking} smoke, {replaced} have a file of their own", game.which);
            let mut files: Vec<_> = all.iter().collect();
            files.sort_unstable_by_key(|own| own.0);
            files.iter().for_each(|(file, own)| println!("RUIN {file}: {own:?}"));
            assert!(smoking > 0);
            assert_eq!(replaced > 0, game.which == Which::Anno117);
        }
    }
}
