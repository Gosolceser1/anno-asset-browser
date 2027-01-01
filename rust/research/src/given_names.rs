//! Names of fields and slots that a job has proven, from the table that we write by hand
//! (`docs/<game>/engine/names/FIELDS.tsv`), for the formulas of `short`, `whole` and `code`. An object is known by its
//! table of functions: it is the first argument of each function in it, and where code stores that table, one begins.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use crate::blocks::Read;
use crate::decode::{Code, Operand};
use crate::exe::{Exe, number};
use crate::formula::{Id, Kind, Node};
use crate::leads;
use crate::lift::{Event, Target};
use crate::notes;
use crate::register::PROTECTED;

/// What stands in each row, in this order. The file begins with a line that says it.
pub const COLUMNS: [&str; 9] = [
    "class table",
    "class",
    "field or slot",
    "offset or number",
    "name",
    "whose name",
    "read at",
    "confirmed",
    "finds the table again",
];
const LOST: &str = "NOT FOUND AGAIN";
const SHOWN: usize = 5; // rows that are not taken and are told of beside an answer

static FIELDS: OnceLock<Fields> = OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// So many bytes behind the begin of the object.
    Field(i64),
    Slot(usize),
}

#[derive(Clone, Debug)]
pub struct Row {
    pub line: usize,
    pub table: u64,
    pub place: Place,
    /// The address of the instruction that proves it.
    pub proof: u64,
    /// As it stands in the file.
    cells: Vec<String>,
}

fn address(text: &str) -> Option<u64> {
    u64::from_str_radix(text.strip_prefix("0x")?, 16).ok()
}

impl Row {
    fn read(line: usize, text: &str) -> Result<Self, String> {
        let cells: Vec<String> = text.split('\t').map(|own| own.trim().to_owned()).collect();
        if cells.len() != COLUMNS.len() {
            return Err(format!("{} cells, not {}", cells.len(), COLUMNS.len()));
        }
        if let Some(at) = cells.iter().position(String::is_empty) {
            return Err(format!("nothing stands under \"{}\"", COLUMNS[at]));
        }
        if cells.iter().any(|own| own.starts_with(LOST)) {
            return Err("not found again after an update of the game".into());
        }
        let of = |at: usize| {
            address(&cells[at]).ok_or(format!("\"{}\" is no address: {}", COLUMNS[at], cells[at]))
        };
        let (table, proof) = (of(0)?, of(6)?);
        let place = match &*cells[2] {
            "field" => Place::Field(of(3)? as i64),
            "slot" => Place::Slot(
                cells[3].parse().map_err(|_| format!("no number of a slot: {}", cells[3]))?,
            ),
            own => return Err(format!("neither field nor slot: {own}")),
        };
        if cells[5] != "ours" && !cells[5].starts_with("game: ") {
            return Err(
                "whose name: `ours`, or `game: ` with the text or tag and where it is".into()
            );
        }
        if cells[4].contains(['{', '}', ' ']) {
            return Err(format!("a name is one word without brackets: {}", cells[4]));
        }
        Ok(Self { line, table, place, proof, cells })
    }

    /// As it stands in a formula; a name that is ours and not the game's has `~` before it.
    fn told(&self) -> String {
        let sign = if self.cells[5] == "ours" { "~" } else { "" };
        format!("{{{}.{sign}{}}}", self.cells[1], self.cells[4])
    }

    /// Keep rejected entries traceable to the name and the original evidence owner.
    fn source(&self) -> String {
        format!("{} ({} {}, {})", self.told(), self.cells[2], self.cells[3], self.cells[7])
    }

    /// Whether it is so in *exe*: the table stands there, and the instruction takes that field or has to do with that
    /// slot.
    fn check(&self, exe: &Exe) -> Result<(), String> {
        slot(exe, self.table, 0).ok_or(format!("no table of functions at {:#x}", self.table))?;
        if !exe.in_code(self.proof) {
            return Err(format!("{:#x} is not in the code", self.proof));
        }
        let taken = offset_at(exe, self.proof);
        match self.place {
            Place::Field(own) if taken == Some(own) => Ok(()),
            Place::Field(own) => Err(format!(
                "the instruction at {:#x} takes {}, not +{own:#x}",
                self.proof,
                taken.map_or("no field".into(), |own| format!("+{own:#x}"))
            )),
            Place::Slot(at) => {
                let offset = slot_offset(at).ok_or(format!("slot {at} byte offset overflows"))?;
                let own = slot(exe, self.table, at).ok_or(format!("the table has no slot {at}"))?;
                let is_inside = exe.owner(self.proof) == exe.jump(own).unwrap_or(own);
                (is_inside || taken == Some(offset)).then_some(()).ok_or(format!(
                    "{:#x} is neither in the function of slot {at}, {own:#x}, nor a call of it",
                    self.proof
                ))
            }
        }
    }

    /// The row for a *new* exe, in which its two addresses are *there*.
    pub fn carried(&self, new: &Exe, there: [Result<u64, String>; 2]) -> Result<String, String> {
        let [table, proof] = there;
        let own = Self {
            table: table.map_err(|why| format!("its table: {why}"))?,
            proof: proof.map_err(|why| format!("its proof: {why}"))?,
            ..self.clone()
        };
        own.check(new)?;
        let mut cells = own.cells;
        cells[0] = format!("{:#x}", own.table);
        cells[6] = format!("{:#x}", own.proof);
        Ok(cells.join("\t"))
    }

    /// The same when it is not there: it stays in the file to be looked for, and no answer takes it.
    pub fn lost(&self, why: &str) -> String {
        let mut cells = self.cells.clone();
        cells[7] = format!("{LOST}: {why}; before: {}", cells[7]);
        cells.join("\t")
    }
}

/// A slot must fit both the signed operand displacement and the table address.
fn slot_offset(at: usize) -> Option<i64> {
    i64::try_from(at).ok()?.checked_mul(8)
}

/// The function in slot *at* of a table.
fn slot(exe: &Exe, table: u64, at: usize) -> Option<u64> {
    let place = table.checked_add_signed(slot_offset(at)?)?;
    if exe.in_code(place) {
        return None;
    }
    let own = u64::from_le_bytes(number(&exe.data, exe.offset(place)?)?);
    exe.in_code(own).then_some(own)
}

/// How far behind a register the instruction there reads or writes.
fn offset_at(exe: &Exe, address: u64) -> Option<i64> {
    let code = Code::read(exe.data.get(exe.offset(address)?..)?)?;
    match code.place? {
        Operand::Memory(own) if !own.is_relative && own.base.is_some() => Some(own.offset.into()),
        _ => None,
    }
}

/// The rows of a file, and what is wrong with the others, by their lines.
#[derive(Default)]
pub struct Fields {
    pub rows: Vec<Row>,
    pub wrong: Vec<(usize, String)>,
    /// More than one verified name for a location, e.g. two bits of one saved byte.
    ambiguous: BTreeSet<(u64, Place)>,
}

impl Fields {
    pub(crate) fn read(text: &str, exe: &Exe) -> Self {
        let mut own = Self::default();
        let head = text.lines().next().unwrap_or("");
        if head.split('\t').ne(COLUMNS) {
            own.wrong.push((1, format!("the first line has to be: {}", COLUMNS.join(" | "))));
            return own;
        }
        let mut known = BTreeMap::<_, usize>::new();
        for (at, text) in text.lines().enumerate().skip(1).filter(|own| !own.1.trim().is_empty()) {
            let line = at + 1;
            let row = Row::read(line, text).and_then(|row| {
                row.check(exe).map_err(|why| format!("{}: {why}", row.source()))?;
                let key = (row.table, row.place);
                if let Some(&index) = known.get(&key) {
                    let first = &own.rows[index];
                    let reason = if first.told() == row.told() {
                        ""
                    } else {
                        own.ambiguous.insert(key);
                        " (ambiguous, no formula label)"
                    };
                    return Err(format!(
                        "{}: line {} names the same place as {}{reason}",
                        row.source(),
                        first.line,
                        first.told()
                    ));
                }
                known.insert(key, own.rows.len());
                Ok(row)
            });
            match row {
                Ok(row) => own.rows.push(row),
                Err(why) => own.wrong.push((line, why)),
            }
        }
        own
    }

    /// Explicit fields and rebase questions require readable evidence.
    pub fn open(file: &Path, exe: &Exe) -> Result<Self, String> {
        let text = std::fs::read_to_string(file)
            .map_err(|error| format!("{}: {error}", file.display()))?;
        Ok(Self::read(&text, exe))
    }

    pub fn is_ambiguous(&self, row: &Row) -> bool {
        self.ambiguous.contains(&(row.table, row.place))
    }

    fn of(&self, table: u64, place: Place) -> Option<&Row> {
        self.rows.iter().find(|own| own.table == table && own.place == place)
    }

    /// The tables with names in which the function at *start* stands. Two tables can follow each other without a gap:
    /// where code names a place in between, another one begins.
    fn holding(&self, exe: &Exe, start: u64) -> Vec<u64> {
        let tables: BTreeSet<u64> = self.rows.iter().map(|own| own.table).collect();
        if tables.is_empty() {
            return Vec::new();
        }
        let ways: Vec<(u64, u64)> = exe
            .find(&start.to_le_bytes(), false)
            .into_iter()
            .filter_map(|at| {
                let table = *tables.range(..=at).next_back()?;
                let is_row = (at - table).is_multiple_of(8)
                    && (0..=(at - table) / 8).all(|own| slot(exe, table, own as usize).is_some());
                is_row.then_some((table, at))
            })
            .collect();
        let between: HashSet<u64> =
            ways.iter().flat_map(|(table, at)| (table + 8..=*at).step_by(8)).collect();
        let begins: BTreeSet<u64> =
            leads::uses(exe, &between).into_iter().map(|own| own.1).collect();
        let is_own = |own: &&(u64, u64)| begins.range(own.0 + 1..=own.1).next().is_none();
        let own: BTreeSet<u64> = ways.iter().filter(is_own).map(|own| own.0).collect();
        own.into_iter().collect()
    }
}

/// What of one function is an object of a class with names.
#[derive(Default)]
pub struct Objects {
    /// The tables that its first argument can have.
    this: Vec<u64>,
    /// Those that are stored at the begin of something else.
    made: HashMap<Id, Vec<u64>>,
}

impl Objects {
    pub fn of(exe: &Exe, read: &Read) -> Self {
        FIELDS.get().map_or_else(Self::default, |own| Self::in_these(own, exe, read))
    }

    fn in_these(fields: &Fields, exe: &Exe, read: &Read) -> Self {
        if fields.rows.is_empty() {
            return Self::default();
        }
        let pool = &read.lifter.pool;
        let mut own = Self { this: fields.holding(exe, read.start), made: HashMap::new() };
        for event in read.blocks.values().flat_map(|own| &own.events) {
            let Event::Store { to, kind: Kind::Long, value, .. } = event else { continue };
            let Some(table) = pool.is_number(*value) else { continue };
            let (base, 0) = of_what(read, *to) else { continue };
            if !fields.rows.iter().any(|own| own.table == table) {
                continue;
            }
            let all = match pool.node(base) {
                Node::Given(1) => &mut own.this,
                _ => own.made.entry(base).or_default(),
            };
            if !all.contains(&table) {
                all.push(table);
            }
        }
        own
    }

    fn is_empty(&self) -> bool {
        self.this.is_empty() && self.made.is_empty()
    }

    /// The name of a *place* of *base*. Where it can be of several classes that call it differently, none.
    fn name(&self, fields: &Fields, read: &Read, base: Id, place: Place) -> Option<String> {
        let tables = match read.lifter.pool.node(base) {
            Node::Given(1) => &self.this,
            _ => self.made.get(&base)?,
        };
        if tables.iter().any(|table| fields.ambiguous.contains(&(*table, place))) {
            return None;
        }
        let mut all = tables.iter().filter_map(|own| fields.of(*own, place)).map(Row::told);
        let first = all.next()?;
        all.all(|own| own == first).then_some(first)
    }

    /// What stands *more* bytes behind *thing*.
    pub fn field_at(&self, read: &Read, thing: Id, more: i64) -> Option<String> {
        self.field_of(FIELDS.get()?, read, thing, more)
    }

    fn field_of(&self, fields: &Fields, read: &Read, thing: Id, more: i64) -> Option<String> {
        if self.is_empty() {
            return None;
        }
        let (base, far) = of_what(read, thing);
        self.name(fields, read, base, Place::Field(far + more))
    }

    /// The function that is called through slot *at* of *thing*.
    pub fn slot(&self, read: &Read, thing: Id, at: i64) -> Option<String> {
        if self.is_empty() {
            return None;
        }
        let (base, 0) = of_what(read, thing) else { return None };
        self.name(FIELDS.get()?, read, base, Place::Slot(at.try_into().ok()?))
    }
}

/// What an address counts from, and how far.
fn of_what(read: &Read, address: Id) -> (Id, i64) {
    let pool = &read.lifter.pool;
    let (mut base, mut more) = pool.split(address);
    while let Node::Kept(inside, _) = pool.node(base) {
        let (own, far) = pool.split(inside);
        (base, more) = (own, more + far);
    }
    (base, more)
}

/// `[[thing] + slot * 8]`: the thing, and which slot.
pub fn by_slot(read: &Read, target: Id) -> Option<(Id, i64)> {
    let pool = &read.lifter.pool;
    let Node::Load(address, Kind::Long) = pool.node(target) else { return None };
    let (table, more) = pool.split(address);
    let table = if let Node::Kept(own, _) = pool.node(table) { own } else { table };
    let Node::Load(thing, Kind::Long) = pool.node(table) else { return None };
    (more % 8 == 0).then_some((thing, more / 8))
}

/// For `code`: the names by the instructions that take them.
pub fn beside(exe: &Exe, start: u64) -> HashMap<u64, String> {
    if FIELDS.get().is_none_or(|own| own.rows.is_empty()) {
        return HashMap::new();
    }
    let read = Read::new(exe, start);
    let own = Objects::of(exe, &read);
    if own.is_empty() {
        return HashMap::new();
    }
    let mut all = HashMap::new();
    for (at, id) in &read.lifter.loads {
        if let Node::Load(address, _) = read.lifter.pool.node(*id)
            && let Some(name) = own.field_at(&read, address, 0)
        {
            all.insert(*at, name);
        }
    }
    for event in read.blocks.values().flat_map(|own| &own.events) {
        let found = match event {
            Event::Store { at, to, .. } => own.field_at(&read, *to, 0).map(|own| (*at, own)),
            Event::Call { at, target: Target::Read(target), .. } => by_slot(&read, *target)
                .and_then(|(thing, slot)| Some((*at, own.slot(&read, thing, slot)?))),
            _ => None,
        };
        all.extend(found);
    }
    all
}

/// Take the names of a *file* for all answers of this start.
pub fn load(exe: &Exe, file: &Path) {
    // Names are optional annotations for short, whole and code.
    let own = Fields::open(file, exe).unwrap_or_default();
    for (line, why) in own.wrong.iter().take(SHOWN) {
        eprintln!("FIELDS.tsv, line {line}, is not taken: {why}");
    }
    if own.wrong.len() > SHOWN {
        eprintln!("and {} more lines: the question `fields`", own.wrong.len() - SHOWN);
    }
    let _ = FIELDS.set(own);
}

/// All rows of a file by their classes, and what is wrong with the others.
pub fn told(exe: &Exe, file: &Path, is_117: bool) -> Result<String, String> {
    let own = Fields::open(file, exe)?;
    let mut by: BTreeMap<u64, Vec<&Row>> = BTreeMap::new();
    own.rows.iter().for_each(|row| by.entry(row.table).or_default().push(row));
    let mark = |own: u64| if is_117 && own >= PROTECTED { " (protected part)" } else { "" };
    let mut told = String::new();
    for (table, mut rows) in by {
        rows.sort_by_key(|own| own.place);
        let _ = writeln!(told, "{}  {table:#x}", rows[0].cells[1]);
        for row in rows {
            let place = match row.place {
                Place::Field(own) => format!("+{own:#x}"),
                Place::Slot(at) => {
                    let own = slot(exe, table, at).unwrap_or(0);
                    let says = notes::names_itself(exe, exe.jump(own).unwrap_or(own));
                    let says = says.map_or(String::new(), |own| format!(" says {own}"));
                    format!("slot {at}, {own:#x}{}{says}", mark(own))
                }
            };
            let _ = writeln!(
                told,
                "  {place}  {}  | {}; read at {:#x}{}; {}",
                row.told(),
                row.cells[5],
                row.proof,
                mark(row.proof),
                row.cells[7]
            );
        }
    }
    for (line, why) in &own.wrong {
        let _ = writeln!(told, "line {line} is NOT TAKEN: {why}");
    }
    let _ = writeln!(told, "{} names, {} lines not taken", own.rows.len(), own.wrong.len());
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exe::Section;

    const TABLE: u64 = 0x1_4000_2000;

    #[test]
    fn unreadable_evidence_is_not_an_empty_report() {
        use std::io::Write;

        let path = std::env::temp_dir().join(format!("anno-fields-{}.tsv", std::process::id()));
        let exe = exe();
        let mut file = std::fs::File::create_new(&path).unwrap();
        file.write_all(&[0xff, 0xfe]).unwrap();
        drop(file);
        let invalid = told(&exe, &path, false);
        std::fs::remove_file(&path).unwrap();
        let missing = told(&exe, &path, true);
        for result in [invalid, missing] {
            assert!(result.unwrap_err().contains(&path.display().to_string()));
        }
        assert!(Fields::open(&path, &exe).is_err());
    }

    /// A table with two functions. The first: mov eax,[rcx+30h]; mov rdx,[rcx]; jmp [rdx+8]. The second stores that
    /// table in what it is given second.
    fn exe() -> Exe {
        let mut code = vec![0x8B, 0x41, 0x30, 0x48, 0x8B, 0x11, 0xFF, 0x62, 0x08];
        code.resize(0x20, 0xCC);
        // lea rax,[TABLE]; mov [rdx],rax; mov eax,[rdx+30h]; ret
        let far = (TABLE - 0x1_4000_1027) as u32;
        code.extend([0x48, 0x8D, 0x05]);
        code.extend(far.to_le_bytes());
        code.extend([0x48, 0x89, 0x02, 0x8B, 0x42, 0x30, 0xC3]);
        let mut own = Exe::of_code(&code);
        let offset = own.data.len();
        for one in [0x1_4000_1000_u64, 0x1_4000_1020, 0] {
            own.data.extend(one.to_le_bytes());
        }
        own.sections.push(Section {
            name: ".rdata".into(),
            start: TABLE,
            size: 24,
            offset,
            is_code: false,
            is_writable: false,
        });
        own.end = TABLE + 24;
        own
    }

    fn file(rows: &[&str]) -> String {
        let rows = rows.iter().map(|own| own.replace('|', "\t"));
        [COLUMNS.join("\t")].into_iter().chain(rows).collect::<Vec<_>>().join("\n")
    }

    const FIELD: &str =
        "0x140002000|CTrain|field|0x30|Speed|ours|0x140001000|2027-01-01|its constructor";
    const SLOT: &str =
        "0x140002000|CTrain|slot|1|Go|game: \"Go\" at 0x1|0x140001006|2027-01-01|its constructor";

    #[test]
    fn oversized_slots_never_alias_a_small_index() {
        let exe = exe();
        for index in [1_u64 << 60, (1 << 61) + 1, (1 << 61) + 2, (1 << 61) + 3, u64::MAX] {
            let invalid = SLOT.replace("|1|", &format!("|{index}|"));
            let names = Fields::read(&file(&[&invalid, SLOT]), &exe);
            assert_eq!(names.rows.len(), 1);
            assert_eq!(names.rows[0].place, Place::Slot(1));
            assert_eq!(names.wrong.len(), 1);
            assert!(names.wrong[0].1.contains("byte offset overflows"));
        }
        assert_eq!(slot(&exe, u64::MAX, 1), None);
    }

    #[test]
    fn a_row_without_its_proof_is_not_taken() {
        let exe = exe();
        let all = file(&[
            FIELD,
            SLOT,
            FIELD,
            &FIELD.replace("0x30", "0x38"),
            &FIELD.replace("ours", "checks"),
            &FIELD.replace("|0x140001000|", "||"),
            &SLOT.replace("|1|", "|2|"),
            &FIELD.replace("0x140002000", "0x140002010"),
        ]);
        let own = Fields::read(&all, &exe);
        assert_eq!(own.rows.len(), 2);
        let wrong: Vec<usize> = own.wrong.iter().map(|own| own.0).collect();
        assert_eq!(wrong, [4, 5, 6, 7, 8, 9]);
        assert!(own.wrong[1].1.contains("takes +0x30, not +0x38"));
        assert_eq!(Fields::read("class\n", &exe).wrong.len(), 1);
    }

    #[test]
    fn rejected_names_identify_the_source_and_first_accepted_row() {
        let all = file(&[
            &FIELD.replace("0x30", "0x38"),
            FIELD,
            &FIELD.replace("Speed", "Velocity"),
            &FIELD.replace("Speed", "Rate"),
        ]);
        let own = Fields::read(&all, &exe());
        assert_eq!(own.rows.len(), 1);
        assert_eq!(own.wrong.len(), 3);
        assert!(own.wrong[0].1.contains("{CTrain.~Speed} (field 0x38, 2027-01-01)"));
        assert!(own.wrong[0].1.contains("takes +0x30, not +0x38"));
        for ((line, why), (expected, name)) in
            own.wrong[1..].iter().zip([(4, "Velocity"), (5, "Rate")])
        {
            assert_eq!(*line, expected);
            assert!(why.contains(name));
            assert!(why.ends_with(
                "line 3 names the same place as {CTrain.~Speed} (ambiguous, no formula label)"
            ));
        }
    }

    #[test]
    fn a_shared_offset_cannot_identify_which_saved_value_is_used() {
        let exe = exe();
        let read = Read::new(&exe, 0x1_4000_1000);
        let id = read.lifter.loads[&0x1_4000_1000];
        let Node::Load(address, _) = read.lifter.pool.node(id) else { panic!("expected load") };
        let label = |other: &str| {
            let fields = Fields::read(&file(&[FIELD, other]), &exe);
            assert_eq!(fields.rows.len(), 1);
            assert_eq!(fields.wrong.len(), 1);
            let own = Objects::in_these(&fields, &exe, &read);
            own.field_of(&fields, &read, address, 0)
        };
        assert_eq!(label(&FIELD.replace("Speed", "Velocity")), None);
        assert_eq!(label(FIELD).as_deref(), Some("{CTrain.~Speed}"));
        let invalid = FIELD.replace("Speed", "Velocity").replace("0x140001000", "0x140002000");
        assert_eq!(label(&invalid).as_deref(), Some("{CTrain.~Speed}"));
    }

    #[test]
    fn an_object_is_known_by_its_table() {
        let exe = exe();
        let fields = Fields::read(&file(&[FIELD, SLOT]), &exe);
        let speeds = |start: u64| {
            let read = Read::new(&exe, start);
            let own = Objects::in_these(&fields, &exe, &read);
            let loads = read.lifter.read_by.keys().filter_map(|id| {
                let Node::Load(address, _) = read.lifter.pool.node(*id) else { return None };
                own.field_of(&fields, &read, address, 0)
            });
            loads.collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>()
        };
        assert_eq!(speeds(0x1_4000_1000), ["{CTrain.~Speed}"]);
        assert_eq!(speeds(0x1_4000_1020), ["{CTrain.~Speed}"]);
    }

    #[test]
    fn code_has_the_name_at_its_instruction() {
        let exe = exe();
        let read = Read::new(&exe, 0x1_4000_1000);
        let id = read.lifter.loads[&0x1_4000_1000];
        assert!(matches!(read.lifter.pool.node(id), Node::Load(..)));
    }

    #[test]
    fn a_row_goes_with_an_update_or_says_why_not() {
        let exe = exe();
        let row = &Fields::read(&file(&[FIELD]), &exe).rows[0];
        let same = row.carried(&exe, [Ok(TABLE), Ok(0x1_4000_1000)]).unwrap();
        assert_eq!(same, FIELD.replace('|', "\t"));
        assert!(row.carried(&exe, [Ok(TABLE), Ok(0x1_4000_1006)]).is_err());
        let lost = row.lost("its bytes are gone");
        assert!(Row::read(2, &lost).unwrap_err().contains("not found again"));
    }
}
