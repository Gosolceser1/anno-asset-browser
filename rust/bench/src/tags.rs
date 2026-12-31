//! What is in a FileDB file.
use std::collections::BTreeMap;

use anno_files::filedb::{self, Entry, Held};

use crate::Asked;

const SHOWN: usize = 24; // bytes of the first one

/// How often it is there, the fewest and most bytes, and the beginning of the first; None: a tag.
type Found = BTreeMap<String, (usize, Option<(usize, usize, Vec<u8>)>)>;

fn gathers(nodes: &[Entry], above: &str, found: &mut Found) {
    for own in nodes {
        // "" is an entry of a list.
        let name = if own.name.is_empty() { "*" } else { &own.name };
        let path = format!("{above}/{name}");
        let one = found.entry(path.clone()).or_default();
        one.0 += 1;
        match &own.held {
            Held::Nodes(own) => gathers(own, &path, found),
            Held::Bytes(own) => {
                let first = || (own.len(), own.len(), own[..own.len().min(SHOWN)].to_vec());
                let (least, most, _) = one.1.get_or_insert_with(first);
                (*least, *most) = ((*least).min(own.len()), (*most).max(own.len()));
            }
        }
    }
}

pub fn run(asked: &Asked) -> Result<bool, String> {
    let [path] = &asked.words[..] else { return Err("tags needs one file".into()) };
    let file = std::fs::read(path).map_err(|why| format!("{path}: {why}"))?;
    let nodes = filedb::read(&file).ok_or(format!("{path}: no FileDB file"))?;
    let mut found = Found::new();
    gathers(&nodes, "", &mut found);
    for (path, (count, bytes)) in found {
        match bytes {
            None => println!("{count:9} {path}"),
            Some((least, most, first)) => {
                let size =
                    if least == most { least.to_string() } else { format!("{least} to {most}") };
                let first: String = first.iter().map(|own| format!("{own:02x}")).collect();
                println!("{count:9} {path}: {size} bytes, the first {first}");
            }
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_tags_are_counted_together() {
        let one = |bytes: &'static [u8]| Entry {
            name: String::new(),
            held: Held::Nodes(vec![Entry { name: "Size".into(), held: Held::Bytes(bytes) }]),
        };
        let list = Entry { name: "List".into(), held: Held::Nodes(vec![one(&[1]), one(&[2, 3])]) };
        let mut found = Found::new();
        gathers(&[list], "", &mut found);
        assert_eq!(found["/List"], (1, None));
        assert_eq!(found["/List/*"], (2, None));
        assert_eq!(found["/List/*/Size"], (2, Some((1, 2, vec![1]))));
    }
}
