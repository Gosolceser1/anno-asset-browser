//! A saved Binary Ninja database (`.bndb`) read as a file, without Binary Ninja: an SQLite file
//! whose fields are JSON texts, most of them packed with LZF.
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const HEADER: usize = 100; // the file's own header, on its first page
const LEAF: u8 = 13; // a page of a table with rows
const INNER: u8 = 5; // a page of a table with pages below it
const PLAIN: u32 = 0x8000_0000; // in the length of a field: its text follows as it is
const WINDOW: usize = 1 << 13; // how far back a packed text can copy from
const NAMES: &str = "sqlite_master";

/// A value of a row.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    None,
    Whole(i64),
    Bytes(Vec<u8>),
}

impl Value {
    pub fn bytes(&self) -> Option<&[u8]> {
        if let Self::Bytes(own) = self { Some(own) } else { None }
    }
}

pub struct Database {
    file: File,
    page: usize,
    usable: usize,
    roots: BTreeMap<String, u64>,
}

fn big(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0, |all, one| (all << 8) | u64::from(*one))
}

/// A number of one to nine bytes, and how many bytes it took.
fn varint(bytes: &[u8]) -> Option<(u64, usize)> {
    let mut all = 0u64;
    for (at, one) in bytes.iter().take(9).enumerate() {
        if at == 8 {
            return Some(((all << 8) | u64::from(*one), 9));
        }
        all = (all << 7) | u64::from(one & 0x7f);
        if one & 0x80 == 0 {
            return Some((all, at + 1));
        }
    }
    None
}

/// Where a value of a row lies in the row's bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Column {
    kind: u64,
    pub start: usize,
    pub size: usize,
}

/// Where the values of a row lie; its bytes need to reach only as far as its head.
fn columns(row: &[u8]) -> Option<Vec<Column>> {
    let (head, mut at) = varint(row)?;
    let head = usize::try_from(head).ok()?;
    let (mut start, mut all) = (head, Vec::new());
    while at < head {
        let (kind, took) = varint(row.get(at..)?)?;
        at += took;
        let size = match kind {
            0 | 8 | 9 => 0,
            1..=4 => kind as usize,
            5 => 6,
            6 | 7 => 8,
            _ => usize::try_from(kind.checked_sub(12)? / 2).ok()?,
        };
        all.push(Column { kind, start, size });
        start += size;
    }
    Some(all)
}

/// The values of a row from its bytes.
fn values(row: &[u8]) -> Option<Vec<Value>> {
    let value = |one: Column| {
        let own = row.get(one.start..one.start + one.size)?;
        Some(match one.kind {
            0 => Value::None,
            8 => Value::Whole(0),
            9 => Value::Whole(1),
            1..=6 => {
                let shift = 64 - 8 * one.size as u32;
                Value::Whole(((big(own) << shift) as i64) >> shift)
            }
            7 => Value::Whole(big(own) as i64),
            _ => Value::Bytes(own.to_vec()),
        })
    };
    columns(row)?.into_iter().map(value).collect()
}

/// Adds what the run at *at* of a text packed with LZF gives to *all*: bytes as they are, or a
/// copy of bytes that stand before. Where the next run begins.
fn run(packed: &[u8], mut at: usize, all: &mut Vec<u8>) -> Option<usize> {
    let first = usize::from(*packed.get(at)?);
    at += 1;
    if first < 32 {
        all.extend_from_slice(packed.get(at..at + first + 1)?);
        return Some(at + first + 1);
    }
    let mut length = first >> 5;
    if length == 7 {
        length += usize::from(*packed.get(at)?);
        at += 1;
    }
    let back = ((first & 31) << 8) | usize::from(*packed.get(at)?);
    let from = all.len().checked_sub(back + 1)?;
    // A copy may reach into what it writes: byte by byte.
    for one in from..from + length + 2 {
        all.push(all[one]);
    }
    Some(at + 1)
}

/// A text packed with LZF, *size* bytes long when unpacked. None if the bytes are not that.
pub fn unpacked(packed: &[u8], size: usize) -> Option<Vec<u8>> {
    let (mut all, mut at) = (Vec::with_capacity(size), 0);
    while all.len() < size {
        at = run(packed, at, &mut all)?;
    }
    (all.len() == size).then_some(all)
}

/// How long the text of a field is that begins with these four bytes, and whether it is packed.
pub fn length(head: &[u8]) -> Option<(usize, bool)> {
    let size = u32::from_le_bytes(head.get(..4)?.try_into().ok()?);
    Some(((size & !PLAIN) as usize, size & PLAIN == 0))
}

/// The text that a chunk holds: its length first, then the text, packed or plain. A field of more
/// than 512 MB lies in several chunks, one after the other.
pub fn piece(chunk: &[u8]) -> Option<Vec<u8>> {
    match length(chunk)? {
        (size, true) => unpacked(&chunk[4..], size),
        (size, false) => chunk.get(4..4 + size).map(<[u8]>::to_vec),
    }
}

/// Where the function of a field begins, counted from the start of the exe, and which of its
/// fields this is; none for a field that belongs to no function.
pub fn function(name: &[u8]) -> Option<(u64, &str)> {
    let name = std::str::from_utf8(name).ok()?;
    let (of, field) = name.split_once("/func_")?.1.split_once('/')?;
    Some((u64::from_str_radix(of.rsplit_once('_')?.1, 16).ok()?, field))
}

/// The last *keep* bytes of the text that a chunk holds; the text before them is not kept, so
/// half a gigabyte of it costs no memory.
pub fn ending(chunk: &[u8], keep: usize) -> Option<Vec<u8>> {
    let (size, is_packed) = length(chunk)?;
    let rest = &chunk[4..];
    let last = |text: &[u8]| text[text.len().saturating_sub(keep)..].to_vec();
    if !is_packed {
        return rest.get(..size).map(last);
    }
    let hold = WINDOW.max(keep);
    let (mut all, mut gone, mut at) = (Vec::new(), 0, 0);
    while gone + all.len() < size {
        at = run(rest, at, &mut all)?;
        if all.len() > 4 * hold {
            gone += all.len() - hold;
            all.drain(..all.len() - hold);
        }
    }
    (gone + all.len() == size).then(|| last(&all))
}

/// The saved state that a database has in use: its number, the name it was saved under, and the
/// number that its fields carry.
pub struct State {
    pub number: i64,
    pub name: String,
    pub data: i64,
}

/// A row in its page: its number, its whole size, where its bytes begin and how many lie there.
struct Cell {
    number: i64,
    size: usize,
    start: usize,
    local: usize,
}

/// A page with rows of a table, and where its cells begin.
type Leaf = (Vec<u8>, Vec<usize>);

impl Database {
    pub fn open(path: &Path) -> Result<Self, String> {
        let wrong = || format!("{}: no SQLite file", path.display());
        let mut file = File::open(path).map_err(|why| format!("{}: {why}", path.display()))?;
        let mut head = [0; HEADER];
        file.read_exact(&mut head).map_err(|_| wrong())?;
        if &head[..16] != b"SQLite format 3\0" {
            return Err(wrong());
        }
        let page = match big(&head[16..18]) as usize {
            1 => 1 << 16,
            own => own,
        };
        if page < 512 {
            return Err(wrong());
        }
        let usable = page - usize::from(head[20]);
        let mut own = Self { file, page, usable, roots: BTreeMap::new() };
        own.roots.insert(NAMES.into(), 1);
        let mut roots = Vec::new();
        own.rows_back(NAMES, |_, row| {
            if let [kind, name, _, Value::Whole(root), ..] = &row[..]
                && kind.bytes() == Some(b"table")
                && let Some(name) = name.bytes()
            {
                roots.push((String::from_utf8_lossy(name).into_owned(), *root as u64));
            }
            true
        })?;
        own.roots.extend(roots);
        Ok(own)
    }

    fn read(&mut self, page: u64) -> Result<Vec<u8>, String> {
        let mut all = vec![0; self.page];
        let at = page.checked_sub(1).ok_or("page 0 asked")? * self.page as u64;
        self.file.seek(SeekFrom::Start(at)).map_err(|why| why.to_string())?;
        self.file.read_exact(&mut all).map_err(|why| format!("page {page}: {why}"))?;
        Ok(all)
    }

    fn root(&self, table: &str) -> Result<u64, String> {
        self.roots.get(table).copied().ok_or(format!("{table}: no such table in the database"))
    }

    /// Where the cells of a page begin, last cell first; and the page to the right of them.
    fn cells(page: &[u8], number: u64) -> Result<(u8, Vec<usize>, u64), String> {
        let head = if number == 1 { HEADER } else { 0 };
        let kind = page[head];
        let list = head + if kind == INNER { 12 } else { 8 };
        let count = big(&page[head + 3..head + 5]) as usize;
        if !matches!(kind, LEAF | INNER) || list + 2 * count > page.len() {
            return Err(format!("page {number}: not a page of a table"));
        }
        let all = (0..count).rev().map(|one| big(&page[list + 2 * one..][..2]) as usize).collect();
        let right = if kind == INNER { big(&page[head + 8..head + 12]) } else { 0 };
        Ok((kind, all, right))
    }

    /// The row whose cell begins at *at*, as far as it lies in this page.
    fn cell(&self, page: &[u8], at: usize) -> Option<Cell> {
        let (size, took) = varint(page.get(at..)?)?;
        let (number, more) = varint(page.get(at + took..)?)?;
        let (size, start) = (size as usize, at + took + more);
        let most = self.usable - 35;
        let local = if size <= most {
            size
        } else {
            let least = (self.usable - 12) * 32 / 255 - 23;
            let fit = least + (size - least) % (self.usable - 4);
            if fit <= most { fit } else { least }
        };
        (start + local <= page.len()).then_some(Cell { number: number as i64, size, start, local })
    }

    /// The number and the bytes of the row whose cell begins at *at*.
    fn row(&mut self, page: &[u8], at: usize) -> Result<(i64, Vec<u8>), String> {
        let short = || "a row ends outside of its page".to_string();
        let own = self.cell(page, at).ok_or_else(short)?;
        let end = own.start + own.local;
        let mut all = page[own.start..end].to_vec();
        if own.local < own.size {
            let mut next = big(page.get(end..end + 4).ok_or_else(short)?);
            while next != 0 && all.len() < own.size {
                let more = self.read(next)?;
                let take = (own.size - all.len()).min(self.usable - 4);
                all.extend_from_slice(&more[4..4 + take]);
                next = big(&more[..4]);
            }
        }
        if all.len() != own.size {
            return Err(short());
        }
        Ok((own.number, all))
    }

    /// The next page with rows of a table, the last one first, and where its cells begin; *open*
    /// holds the pages that are still to read.
    fn leaf_back(&mut self, open: &mut Vec<u64>) -> Result<Option<Leaf>, String> {
        while let Some(number) = open.pop() {
            let page = self.read(number)?;
            let (kind, cells, right) = Self::cells(&page, number)?;
            if kind == LEAF {
                return Ok(Some((page, cells)));
            }
            // What is popped first is read first: the page to the right goes in last.
            open.extend(cells.iter().rev().map(|at| big(&page[*at..*at + 4])));
            open.push(right);
        }
        Ok(None)
    }

    /// Every row of a table, the last one first, until *take* says that it has enough.
    pub fn rows_back(
        &mut self,
        table: &str,
        mut take: impl FnMut(i64, Vec<Value>) -> bool,
    ) -> Result<(), String> {
        let mut open = vec![self.root(table)?];
        while let Some((page, cells)) = self.leaf_back(&mut open)? {
            for at in cells {
                let (row, bytes) = self.row(&page, at)?;
                let read = values(&bytes).ok_or(format!("{table}: row {row} is not readable"))?;
                if !take(row, read) {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    /// The same rows without what lies on further pages, which is quick for rows that are large:
    /// the number of each, where its values lie, and the bytes that its own page holds.
    pub fn heads_back(
        &mut self,
        table: &str,
        mut take: impl FnMut(i64, &[Column], &[u8]) -> bool,
    ) -> Result<(), String> {
        let wrong = || format!("{table}: a row is not readable");
        let mut open = vec![self.root(table)?];
        while let Some((page, cells)) = self.leaf_back(&mut open)? {
            for at in cells {
                let own = self.cell(&page, at).ok_or_else(wrong)?;
                let bytes = &page[own.start..own.start + own.local];
                if !take(own.number, &columns(bytes).ok_or_else(wrong)?, bytes) {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    /// The row with this number.
    pub fn row_of(&mut self, table: &str, wanted: i64) -> Result<Vec<Value>, String> {
        let missing = || format!("{table}: no row {wanted}");
        let mut number = self.root(table)?;
        loop {
            let page = self.read(number)?;
            let (kind, cells, right) = Self::cells(&page, number)?;
            if kind == INNER {
                let below = cells.iter().rev().find_map(|at| {
                    let (last, _) = varint(&page[*at + 4..])?;
                    (wanted <= last as i64).then(|| big(&page[*at..*at + 4]))
                });
                number = below.unwrap_or(right);
                continue;
            }
            for at in cells {
                let (_, took) = varint(&page[at..]).ok_or_else(missing)?;
                if varint(&page[at + took..]).is_some_and(|own| own.0 as i64 == wanted) {
                    let (_, bytes) = self.row(&page, at)?;
                    return values(&bytes).ok_or_else(missing);
                }
            }
            return Err(missing());
        }
    }

    /// The saved state that the database has in use.
    pub fn state(&mut self) -> Result<State, String> {
        let mut current = None;
        self.rows_back("global", |_, row| {
            if let [Value::Bytes(name), Value::Bytes(value)] = &row[..]
                && name == b"current"
            {
                current = piece(value);
            }
            current.is_none()
        })?;
        let number = current.and_then(|own| String::from_utf8_lossy(&own).trim().parse().ok());
        let number = number.ok_or("the database does not say which saved state is in use")?;
        let row = self.row_of("snapshot", number)?;
        let name = row.get(1).and_then(Value::bytes).map(String::from_utf8_lossy);
        match row.get(3) {
            Some(Value::Whole(data)) => {
                Ok(State { number, name: name.unwrap_or_default().into_owned(), data: *data })
            }
            _ => Err(format!("the saved state {number} has no fields")),
        }
    }

    /// The name and the hash of every field of the saved state whose fields carry *data*, the
    /// last one first.
    pub fn state_fields(
        &mut self,
        data: i64,
        mut take: impl FnMut(&[u8], &[u8]),
    ) -> Result<(), String> {
        let mut is_seen = false;
        self.rows_back("snapshot_data_fields", |_, row| {
            let [Value::Whole(of), Value::Bytes(name), Value::Bytes(hash)] = &row[..] else {
                return true;
            };
            if *of != data {
                // The fields of one state stand together: behind them nothing more is its own.
                return !is_seen;
            }
            is_seen = true;
            take(name.get(4..).unwrap_or_default(), hash);
            true
        })
    }

    /// The texts of the fields with these names in the saved state in use, in their order; none
    /// for a name that it does not have.
    pub fn fields(&mut self, names: &[&str]) -> Result<Vec<Option<Vec<u8>>>, String> {
        let data = self.state()?.data;
        let mut hashes = vec![None; names.len()];
        self.state_fields(data, |name, hash| {
            if let Some(at) = names.iter().position(|own| own.as_bytes() == name) {
                hashes[at] = Some(hash.to_vec());
            }
        })?;
        // Where each text lies: its pieces by the place of each in the whole text.
        let mut places = vec![Vec::new(); names.len()];
        self.rows_back("snapshot_fields", |_, row| {
            let [Value::Bytes(hash), Value::Whole(chunk), Value::Whole(at)] = &row[..] else {
                return true;
            };
            let wanted = hashes.iter().enumerate().filter(|own| own.1.as_ref() == Some(hash));
            for (one, _) in wanted {
                places[one].push((*at, *chunk));
            }
            true
        })?;
        let mut all = Vec::new();
        for (mut pieces, name) in places.into_iter().zip(names) {
            if pieces.is_empty() {
                all.push(None);
                continue;
            }
            pieces.sort_unstable();
            let mut text = Vec::new();
            for (at, chunk) in pieces {
                let row = self.row_of("snapshot_field_chunks", chunk)?;
                let own = row.get(2).and_then(Value::bytes).and_then(piece);
                let own = own.filter(|_| at == text.len() as i64);
                text.extend(own.ok_or(format!("{name}: its text is not readable"))?);
            }
            all.push(Some(text));
        }
        Ok(all)
    }
}

#[cfg(test)]
mod tests {
    use super::{Value, columns, ending, function, length, piece, unpacked, values, varint};

    #[test]
    fn the_name_of_a_field_gives_its_function_and_which_field_it_is() {
        let own = function(b"PE/func_windows-x86_64_24c4510/analysis");
        assert_eq!(own, Some((0x24c4510, "analysis")));
        assert_eq!(function(b"PE/func_windows-x86_64_1000/data"), Some((0x1000, "data")));
        assert_eq!(function(b"PE/functions"), None);
        assert_eq!(function(b"Raw/func_x_zz/data"), None);
    }

    #[test]
    fn a_number_of_two_bytes_is_read_whole() {
        assert_eq!(varint(&[0x81, 0x00]), Some((128, 2)));
        assert_eq!(varint(&[0x7f]), Some((127, 1)));
    }

    #[test]
    fn a_row_gives_its_numbers_and_bytes() {
        // header of 4 bytes: a number of one byte, bytes of length 2, the number 1
        let row = [4, 1, 16, 9, 0xfe, b'a', b'b'];
        let own = values(&row).unwrap();
        assert_eq!(own, vec![Value::Whole(-2), Value::Bytes(b"ab".to_vec()), Value::Whole(1)]);
    }

    #[test]
    fn the_head_of_a_row_says_where_its_values_lie() {
        // the same head, cut off behind the first value: the sizes are known all the same
        let own = columns(&[4, 1, 16, 9, 0xfe]).unwrap();
        let places: Vec<(usize, usize)> = own.iter().map(|one| (one.start, one.size)).collect();
        assert_eq!(places, [(4, 1), (5, 2), (7, 0)]);
        assert_eq!(columns(&[3, 1, 10]), None);
    }

    #[test]
    fn the_length_of_a_field_says_whether_it_is_packed() {
        assert_eq!(length(&[2, 0, 0, 0x80, b'[']), Some((2, false)));
        assert_eq!(length(&[7, 0, 0, 0]), Some((7, true)));
        assert_eq!(length(&[7, 0, 0]), None);
    }

    #[test]
    fn a_packed_text_repeats_what_stands_before() {
        // "ab" as it is, then five bytes copied from two bytes back
        assert_eq!(unpacked(&[1, b'a', b'b', 0x60, 1], 7).unwrap(), b"abababa");
        assert_eq!(unpacked(&[1, b'a', b'b'], 3), None);
    }

    #[test]
    fn a_chunk_is_plain_or_packed_by_its_length() {
        assert_eq!(piece(&[2, 0, 0, 0x80, b'[', b']']).unwrap(), b"[]");
        assert_eq!(piece(&[7, 0, 0, 0, 1, b'a', b'b', 0x60, 1]).unwrap(), b"abababa");
        assert_eq!(piece(&[8, 0, 0, 0, 1, b'a', b'b', 0x60, 1]), None);
    }

    #[test]
    fn the_end_of_a_text_is_read_without_the_text_before_it() {
        assert_eq!(ending(&[2, 0, 0, 0x80, b'[', b']'], 1).unwrap(), b"]");
        assert_eq!(ending(&[7, 0, 0, 0, 1, b'a', b'b', 0x60, 1], 3).unwrap(), b"aba");
        // "abc", then four hundred copies of 264 bytes from three bytes back: more than is held
        let mut chunk = (3u32 + 400 * 264).to_le_bytes().to_vec();
        chunk.extend_from_slice(&[2, b'a', b'b', b'c']);
        chunk.extend_from_slice(&[0xe0, 0xff, 2].repeat(400));
        let whole = piece(&chunk).unwrap();
        assert_eq!(whole.len(), 3 + 400 * 264);
        assert_eq!(ending(&chunk, 5).unwrap(), whole[whole.len() - 5..]);
        assert_eq!(ending(&chunk, 20_000).unwrap(), whole[whole.len() - 20_000..]);
    }
}
