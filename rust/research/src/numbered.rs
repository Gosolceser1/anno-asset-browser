//! Which number a group of settings has in the exe, and which group a number is. Code asks for a group by its number;
//! the numbers move with every update of a game, so they are read each time.
//!
//! Anno 117: the place of the `Property` in the game's own file of its properties, from 0 on. Anno 1800: the place in the
//! exe's own list of names (`groups.rs`).
use std::fmt::Write as _;

use anno_files::cfg::Node;
use anno_files::game::Which;

use crate::every::Table;
use crate::exe::Exe;
use crate::groups::Groups;
use crate::meant;
use crate::unpacked::Shipped;

/// The names of all properties below the node, as they come in the file.
fn in_order(node: &Node, found: &mut Vec<String>) {
    for own in &node.children {
        if own.name == "property" {
            found.push(own.value("name").to_owned());
        } else {
            in_order(own, found);
        }
    }
}

fn names(game: &Shipped, exe: &Exe) -> Result<Vec<String>, String> {
    if game.which == Which::Anno117 {
        let text = game.bytes(meant::source(true).definitions)?;
        let mut found = Vec::new();
        in_order(&Node::read(&String::from_utf8_lossy(&text)), &mut found);
        return Ok(found);
    }
    let table = Table::described(game)?;
    let of = table.properties().find_map(|own| Groups::of(exe, own).ok());
    Ok(of.ok_or("the list of names is NOT FOUND in the exe")?.names)
}

/// The groups that the *values* mean: a number, or a name or a part of one.
pub fn told(game: &Shipped, exe: &Exe, values: &[String]) -> Result<String, String> {
    let names = names(game, exe)?;
    let number = |own: &str| match own.strip_prefix("0x") {
        Some(own) => usize::from_str_radix(own, 16).ok(),
        None => own.parse().ok(),
    };
    let mut told = format!("{} groups of settings, the first is 0\n", names.len());
    for own in values {
        let small = own.to_lowercase();
        let found: Vec<(usize, &String)> = match number(own) {
            Some(at) => names.get(at).map(|own| (at, own)).into_iter().collect(),
            None => {
                let all = || names.iter().enumerate();
                let same: Vec<_> = all().filter(|one| one.1.eq_ignore_ascii_case(own)).collect();
                let like = || all().filter(|one| one.1.to_lowercase().contains(&small)).collect();
                if same.is_empty() { like() } else { same }
            }
        };
        if found.is_empty() {
            let _ = writeln!(told, "{own}: no such group");
        }
        for (at, name) in found {
            let _ = writeln!(told, "{at} ({at:#x})  {name}");
        }
    }
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_are_numbered_as_they_come() {
        let text = "<Properties><Groups><Group><Property><Name>A</Name><ValueDefinition><Name>x</Name>\
            </ValueDefinition></Property><Groups><Group><Property><Name>B</Name></Property></Group></Groups>\
            </Group><Group><Property><Name>C</Name></Property></Group></Groups></Properties>";
        let mut found = Vec::new();
        in_order(&Node::read(text), &mut found);
        assert_eq!(found, ["A", "B", "C"]);
    }
}
