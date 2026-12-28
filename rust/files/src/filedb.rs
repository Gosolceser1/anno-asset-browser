//! The game's binary tag files (FileDB) as a tree, in the three layouts they ship in.
//!
//! The twin of app/filedb_tree.py. A file is a run of nodes and, at its end, the names of the tags and of the
//! attributes. A tag opens, holds nodes and is closed by an empty node; an attribute holds bytes. The last eight bytes
//! tell the layout: two marked ones with nodes of 32 bits, padded to eight bytes, and an unmarked one of 16 bits.
use std::collections::HashMap;

/// Numbers from here on are attributes.
const FIRST_ATTRIBUTE: u16 = 0x8000;
const MARKS: [[u8; 8]; 2] = [[8, 0, 0, 0, 0xfd, 0xff, 0xff, 0xff], [8, 0, 0, 0, 0xfe, 0xff, 0xff, 0xff]];
const PADDING: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub enum Held<'a> {
    Bytes(&'a [u8]),
    Nodes(Vec<Entry<'a>>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry<'a> {
    /// "" for an entry of a list.
    pub name: String,
    pub held: Held<'a>,
}

pub(crate) type Names = HashMap<u16, String>;
type Nodes<'a> = Vec<(u16, &'a [u8])>;

/// The first tag of that name among *nodes*.
pub fn child<'t, 'a>(nodes: &'t [Entry<'a>], name: &str) -> Option<&'t [Entry<'a>]> {
    nodes.iter().find_map(|one| match &one.held {
        Held::Nodes(own) if one.name == name => Some(&own[..]),
        _ => None,
    })
}

/// The bytes of the last attribute of that name among *nodes*.
pub fn bytes<'a>(nodes: &[Entry<'a>], name: &str) -> Option<&'a [u8]> {
    nodes.iter().rev().find_map(|one| match one.held {
        Held::Bytes(own) if one.name == name => Some(own),
        _ => None,
    })
}

/// None: these are no FileDB bytes.
pub fn read(data: &[u8]) -> Option<Vec<Entry<'_>>> {
    let last = data.len().checked_sub(8)?;
    let (nodes, names) = if MARKS.iter().any(|mark| data[last..] == mark[..]) {
        let at = data.len().checked_sub(16)?;
        let (tags, attributes) = (four(data, at)?, four(data, at + 4)?);
        let mut names = table(data, tags)?;
        names.extend(table(data, attributes)?);
        (wide_nodes(data.get(..tags)?)?, names)
    } else {
        let tags = four(data, data.len() - 4)?;
        let (mut names, after) = short_table(data, tags)?;
        names.extend(short_table(data, after)?.0);
        (short_nodes(data.get(..tags)?)?, names)
    };
    let mut open: Vec<Entry> = vec![Entry { name: String::new(), held: Held::Nodes(Vec::new()) }];
    for (number, content) in nodes {
        if number == 0 {
            if open.len() == 1 {
                break;
            }
            close(&mut open);
            continue;
        }
        let name = names.get(&number).cloned().unwrap_or_default();
        if number < FIRST_ATTRIBUTE {
            open.push(Entry { name, held: Held::Nodes(Vec::new()) });
        } else if let Some(Entry { held: Held::Nodes(own), .. }) = open.last_mut() {
            own.push(Entry { name, held: Held::Bytes(content) });
        }
    }
    while open.len() > 1 {
        close(&mut open);
    }
    match open.pop()?.held {
        Held::Nodes(own) => Some(own),
        Held::Bytes(_) => None,
    }
}

fn close(open: &mut Vec<Entry>) {
    let done = open.pop();
    if let (Some(done), Some(Entry { held: Held::Nodes(own), .. })) = (done, open.last_mut()) {
        own.push(done);
    }
}

fn four(data: &[u8], at: usize) -> Option<usize> {
    let raw: [u8; 4] = data.get(at..at.checked_add(4)?)?.try_into().ok()?;
    Some(u32::from_le_bytes(raw) as usize)
}

fn two(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at.checked_add(2)?)?.try_into().ok()?))
}

fn wide_nodes(data: &[u8]) -> Option<Nodes<'_>> {
    let (mut found, mut at) = (Vec::new(), 0);
    while at + 8 <= data.len() {
        let (size, number) = (four(data, at)?, four(data, at + 4)?);
        at += 8;
        found.push((number as u16, data.get(at..at.checked_add(size)?)?));
        at += size.next_multiple_of(PADDING);
    }
    Some(found)
}

/// A count, that many numbers, then the names.
pub(crate) fn table(data: &[u8], at: usize) -> Option<Names> {
    let count = four(data, at)?;
    let mut names = data.get(at.checked_add(count.checked_mul(2)?)?.checked_add(4)?..)?.split(|&letter| letter == 0);
    (0..count).map(|index| Some((two(data, at + 4 + 2 * index)?, text(names.next()?)))).collect()
}

fn text(raw: &[u8]) -> String {
    match String::from_utf8_lossy(raw) {
        // The number 1 of the tags and the first of the attributes: an entry of a list.
        name if name == "None" => String::new(),
        name => name.into_owned(),
    }
}

fn short_nodes(data: &[u8]) -> Option<Nodes<'_>> {
    let (mut found, mut at) = (Vec::new(), 0);
    while at + 2 <= data.len() {
        let number = two(data, at)?;
        at += 2;
        let mut size = 0;
        if number >= FIRST_ATTRIBUTE {
            (size, at) = length(data, at)?;
        }
        let end = at.checked_add(size)?;
        found.push((number, data.get(at..end)?));
        at = end;
    }
    Some(found)
}

/// A count, then each name with its number; and where it ends.
fn short_table(data: &[u8], at: usize) -> Option<(Names, usize)> {
    let (count, mut at) = length(data, at)?;
    let mut names = Names::new();
    for _ in 0..count {
        let own = data.get(at..)?;
        let end = own.iter().position(|&letter| letter == 0)?;
        names.insert(two(own, end + 1)?, text(&own[..end]));
        at += end + 3;
    }
    Some((names, at))
}

/// A number in groups of seven bits, the lowest first; the top bit says that more follow.
fn length(data: &[u8], mut at: usize) -> Option<(usize, usize)> {
    let mut value = 0_usize;
    for shift in (0..usize::BITS).step_by(7) {
        let one = *data.get(at)?;
        at += 1;
        value |= usize::from(one & 0x7f) << shift;
        if one < 0x80 {
            return Some((value, at));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_file_is_a_tree() {
        let mut data = vec![2, 0, 0, 0x80, 2, 7, 9, 0, 0];
        let tags = data.len() as u32;
        data.extend(b"\x01Config\0\x02\0\x01None\0\x00\x80");
        data.extend(tags.to_le_bytes());
        let found = read(&data).unwrap();
        assert_eq!(bytes(child(&found, "Config").unwrap(), ""), Some(&[7, 9][..]));
        assert_eq!((child(&found, "Other"), read(&data[..12])), (None, None));
    }

    #[test]
    fn a_marked_file_is_padded() {
        let node = |size: u32, number: u32| [size.to_le_bytes(), number.to_le_bytes()].concat();
        let mut data = [node(0, 2), node(1, 0x8001), vec![5, 0, 0, 0, 0, 0, 0, 0], node(0, 0)].concat();
        let tags = data.len() as u32;
        data.extend([&1_u32.to_le_bytes()[..], &[2, 0], b"Box\0"].concat());
        let attributes = data.len() as u32;
        data.extend([&1_u32.to_le_bytes()[..], &[1, 0x80], b"Size\0"].concat());
        data.extend([tags.to_le_bytes(), attributes.to_le_bytes()].concat());
        data.extend(MARKS[0]);
        let found = read(&data).unwrap();
        assert_eq!(bytes(child(&found, "Box").unwrap(), "Size"), Some(&[5][..]));
    }
}
