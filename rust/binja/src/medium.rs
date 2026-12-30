//! Binary Ninja's medium level instructions in SSA form: every variable is assigned once, so that a value can be
//! followed back to where it comes from. The places of the parts are those of its `mediumlevelil.py`.
use crate::core::*;
use crate::view::{Func, joined, take};
use std::collections::{HashSet, VecDeque};
use std::ptr::null_mut;

/// The numbers of the operations that are asked for by name.
pub mod op {
    pub const CONST: u8 = 17;
    pub const CONST_POINTER: u8 = 19;
    pub const IMPORT: u8 = 22;
    pub const ADD: u8 = 23;
    pub const OR: u8 = 28;
    pub const SIGN: u8 = 50;
    pub const ZERO: u8 = 51;
    pub const LOW: u8 = 52;
    pub const IF: u8 = 66;
    pub const FLOAT_WIDTH: u8 = 101;
    pub const SET: u8 = 114;
    pub const VARIABLE: u8 = 119;
    pub const VARIABLE_ALIASED: u8 = 121;
    pub const VARIABLE_ALIASED_FIELD: u8 = 122;
    pub const CALL: u8 = 126;
    pub const TAIL_CALL: u8 = 130;
    pub const LOAD: u8 = 139;
    pub const LOAD_FIELD: u8 = 140;
    pub const STORE: u8 = 141;
    pub const STORE_FIELD: u8 = 142;
    pub const PHI: u8 = 146;
}

/// (places of single parts, place of a list of parts) of an operation.
fn layout(operation: u8) -> (&'static [usize], Option<usize>) {
    match operation {
        15 | 16 | 48..=55 | 63 | 66 | 79 | 96..=105 | 139 | 140 | 149..=154 | 159 => (&[0], None),
        24 | 26 | 34 | 36 => (&[0, 1, 2], None),
        23 | 25 | 27..=33 | 35 | 37..=47 | 68..=78 | 80 | 92..=95 | 106..=113 | 155..=158 => {
            (&[0, 1], None)
        }
        114 => (&[2], None),
        115 | 116 | 118 => (&[4], None),
        117 => (&[3], None),
        126 | 130 => (&[0, 1], Some(2)),
        127 | 131 => (&[0, 1, 2, 3], None),
        128 => (&[0], Some(1)),
        129 => (&[0, 1, 2], None),
        58..=60 | 64 | 148 => (&[], Some(0)),
        132 => (&[], Some(1)),
        141 => (&[0, 3], None),
        142 => (&[0, 4], None),
        143 => (&[], Some(3)),
        144 => (&[0], Some(2)),
        _ => (&[], None),
    }
}

/// The SSA form of a function.
pub struct Medium<'f> {
    raw: *mut Il,
    pub function: &'f Func,
    parameters: Vec<Variable>,
}

impl Drop for Medium<'_> {
    fn drop(&mut self) {
        // SAFETY: the reference that this `Medium` owns, given back once.
        unsafe { BNFreeMediumLevelILFunction(self.raw) };
    }
}

#[derive(Clone, Copy)]
pub struct Part {
    pub index: u64,
    pub is: Instruction,
}

/// Where a value comes from.
pub struct Source {
    pub kind: String,
    pub trail: String,
    pub parameter: Option<usize>,
}

impl<'f> Medium<'f> {
    /// None where the analysis has made no such form.
    pub fn of(function: &'f Func) -> Option<Self> {
        // SAFETY: the function is alive as long as `function` is borrowed.
        let plain = unsafe { BNGetFunctionMediumLevelIL(function.raw) };
        if plain.is_null() {
            return None;
        }
        // SAFETY: not null (above), and ours until it is freed below.
        let raw = unsafe { BNGetMediumLevelILSSAForm(plain) };
        // SAFETY: ours to free, and only here; the SSA form is a reference of its own.
        unsafe { BNFreeMediumLevelILFunction(plain) };
        (!raw.is_null()).then(|| Medium { raw, function, parameters: function.parameters() })
    }

    pub fn count(&self) -> u64 {
        // SAFETY: the form is ours until `Medium` is dropped; what is written to is ours, too.
        unsafe { BNGetMediumLevelILInstructionCount(self.raw) }
    }

    pub fn part(&self, index: u64) -> Part {
        // SAFETY: the form is ours until `Medium` is dropped; what is written to is ours, too.
        Part { index, is: unsafe { BNGetMediumLevelILByIndex(self.raw, index) } }
    }

    pub fn instruction(&self, number: u64) -> Part {
        // SAFETY: the form is ours until `Medium` is dropped; what is written to is ours, too.
        self.part(unsafe { BNGetMediumLevelILIndexForInstruction(self.raw, number) })
    }

    /// (number, instruction) of the whole function.
    pub fn instructions(&self) -> impl Iterator<Item = (u64, Part)> + '_ {
        (0..self.count()).map(|number| (number, self.instruction(number)))
    }

    fn list(&self, of: Part, place: usize) -> Vec<u64> {
        let mut count = 0;
        let list =
            // SAFETY: the form is ours until `Medium` is dropped; what is written to is ours, too.
            unsafe { BNMediumLevelILGetOperandList(self.raw, of.index, place as u64, &mut count) };
        if list.is_null() {
            return Vec::new();
        }
        // SAFETY: not null, its length was told with it, and it is not freed before the last use.
        let own = unsafe { std::slice::from_raw_parts(list, count as usize) }.to_vec();
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNMediumLevelILFreeOperandList(list) };
        own
    }

    pub fn inside(&self, of: Part) -> Vec<Part> {
        let (single, list) = layout(of.is.operation);
        let mut parts: Vec<Part> =
            single.iter().map(|&place| self.part(of.is.operands[place])).collect();
        if let Some(place) = list {
            parts.extend(self.list(of, place).into_iter().map(|index| self.part(index)));
        }
        parts
    }

    /// The part itself and everything in it.
    pub fn all(&self, of: Part) -> Vec<Part> {
        let mut found = vec![of];
        let mut at = 0;
        while at < found.len() {
            found.extend(self.inside(found[at]));
            at += 1;
        }
        found
    }

    pub fn operand(&self, of: Part, place: usize) -> Part {
        self.part(of.is.operands[place])
    }

    /// (what is called, what is handed over) of a call.
    pub fn call(&self, of: Part) -> Option<(Part, Vec<Part>)> {
        matches!(of.is.operation, op::CALL | op::TAIL_CALL).then(|| {
            (
                self.operand(of, 1),
                self.list(of, 2).into_iter().map(|index| self.part(index)).collect(),
            )
        })
    }

    pub fn words(&self, of: Part) -> String {
        // SAFETY: the function is alive as long as this form (`Medium` borrows it).
        let architecture = unsafe { BNGetFunctionArchitecture(self.function.raw) };
        let (mut tokens, mut count) = (null_mut(), 0);
        // SAFETY: the form is ours until `Medium` is dropped; what is written to is ours, too.
        let is = unsafe {
            BNGetMediumLevelILExprText(
                self.raw,
                architecture,
                of.index,
                &mut tokens,
                &mut count,
                null_mut(),
            )
        };
        if !is {
            return "(no text)".to_string();
        }
        // SAFETY: the list and its length come from the call above, and it is freed after this.
        let words = unsafe { joined(tokens, count) };
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeInstructionText(tokens, count) };
        words
    }

    /// The number that a part always has.
    pub fn constant(&self, of: Part) -> Option<u64> {
        // SAFETY: the form is ours until `Medium` is dropped; what is written to is ours, too.
        let value = unsafe { BNGetMediumLevelILExprValue(self.raw, of.index) };
        // A constant, a pointer that is one, the address of an import.
        matches!(value.state, 2 | 3 | 7).then_some(value.value as u64)
    }

    /// The numbers that a part can have, where it is not one alone, or "".
    pub fn choices(&self, of: Part) -> String {
        // SAFETY: the form is ours until `Medium` is dropped; what is written to is ours, too.
        let mut values = unsafe {
            BNGetMediumLevelILPossibleExprValues(self.raw, of.index, std::ptr::null(), 0)
        };
        let words = match values.state {
            2 | 3 | 7 => format!("{:#x}", values.value),
            5 => format!("place {:#x} of the stack", values.value),
            10 | 11 if !values.spans.is_null() => {
                let spans =
                    // SAFETY: not null, its length was told with it, and it is not freed before the
                    // last use.
                    unsafe { std::slice::from_raw_parts(values.spans, values.count as usize) };
                let one = |span: &Span| {
                    format!("{:#x} to {:#x} by {:#x}", span.start, span.end, span.step)
                };
                spans.iter().map(one).collect::<Vec<_>>().join(", ")
            }
            state @ (13 | 14) if !values.set.is_null() => {
                // SAFETY: not null, its length was told with it, and it is not freed before the
                // last use.
                let set = unsafe { std::slice::from_raw_parts(values.set, values.count as usize) };
                let list = set.iter().map(|one| format!("{one:#x}")).collect::<Vec<_>>().join(", ");
                format!("{} {list}", if state == 13 { "one of" } else { "none of" })
            }
            12 => "from a table".to_string(),
            _ => String::new(),
        };
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreePossibleValueSet(&mut values) };
        words
    }

    /// The instruction that sets a variable, given as (identifier, version).
    fn set_by(&self, variable: (u64, u64)) -> Option<Part> {
        // SAFETY: only a number is handed over.
        let own = unsafe { BNFromVariableIdentifier(variable.0) };
        // SAFETY: the form is ours until `Medium` is dropped; what is written to is ours, too.
        let number = unsafe { BNGetMediumLevelILSSAVarDefinition(self.raw, &own, variable.1) };
        (number < self.count()).then(|| self.instruction(number))
    }

    fn variable(of: Part) -> (u64, u64) {
        (of.is.operands[0], of.is.operands[1])
    }

    fn variable_words(&self, variable: (u64, u64)) -> String {
        // SAFETY: only a number is handed over.
        let own = unsafe { BNFromVariableIdentifier(variable.0) };
        format!(
            "{}#{}",
            // SAFETY: the function is alive as long as this form (`Medium` borrows it); the text
            // that comes is ours.
            unsafe { take(BNGetVariableNameOrDefault(self.function.raw, &own)) },
            variable.1
        )
    }

    fn parameter_of(&self, variable: (u64, u64)) -> Option<usize> {
        // SAFETY: only a number is handed over.
        let own = unsafe { BNFromVariableIdentifier(variable.0) };
        (variable.1 == 0).then(|| self.parameters.iter().position(|&one| one == own)).flatten()
    }

    /// The number of the parameter that a part is.
    pub fn parameter(&self, of: Part) -> Option<usize> {
        (of.is.operation == op::VARIABLE).then(|| self.parameter_of(Self::variable(of))).flatten()
    }

    /// A part with its variables replaced by what is assigned to them.
    pub fn settled(&self, mut of: Part) -> Part {
        for _ in 0..16 {
            of = match of.is.operation {
                op::SIGN | op::ZERO | op::LOW | op::FLOAT_WIDTH => self.operand(of, 0),
                op::VARIABLE | op::VARIABLE_ALIASED => match self.set_by(Self::variable(of)) {
                    Some(set) if set.is.operation == op::SET => self.operand(set, 2),
                    _ => return of,
                },
                _ => return of,
            };
        }
        of
    }

    /// (base, offset) of the address that a load reads or a store writes.
    pub fn place(&self, of: Part) -> Option<(Part, i64)> {
        let mut offset = match of.is.operation {
            op::LOAD | op::STORE => 0,
            op::LOAD_FIELD | op::STORE_FIELD => of.is.operands[1] as i64,
            _ => return None,
        };
        let mut base = self.settled(self.operand(of, 0));
        while base.is.operation == op::ADD {
            let Some(more) = self.constant(self.operand(base, 1)) else { break };
            offset = offset.wrapping_add(more as i64);
            base = self.settled(self.operand(base, 0));
        }
        Some((base, offset))
    }

    /// What a store writes.
    pub fn stored(&self, of: Part) -> Option<Part> {
        match of.is.operation {
            op::STORE => Some(self.operand(of, 3)),
            op::STORE_FIELD => Some(self.operand(of, 4)),
            _ => None,
        }
    }

    /// Where a value comes from: back through every way in which it can be set, through conversions, added
    /// constants and the address of a load.
    pub fn sources(&self, of: Part, most: usize) -> Vec<Source> {
        enum Step {
            Value(Part),
            Variable((u64, u64)),
        }
        let mut queue = VecDeque::from([(Step::Value(of), String::new())]);
        let (mut seen, mut found) = (HashSet::new(), Vec::new());
        for _ in 0..most {
            let Some((step, trail)) = queue.pop_front() else { return found };
            match step {
                Step::Value(part) => {
                    let here = format!("{trail}{} @{:#x}", self.words(part), part.is.address);
                    let on = format!("{here} <- ");
                    match part.is.operation {
                        op::VARIABLE..=op::VARIABLE_ALIASED_FIELD => {
                            queue.push_back((Step::Variable(Self::variable(part)), on));
                        }
                        op::SIGN
                        | op::ZERO
                        | op::LOW
                        | op::FLOAT_WIDTH
                        | op::LOAD
                        | op::LOAD_FIELD => {
                            queue.push_back((Step::Value(self.operand(part, 0)), on));
                        }
                        op::ADD if self.constant(self.operand(part, 1)).is_some() => {
                            queue.push_back((Step::Value(self.operand(part, 0)), on));
                        }
                        operation => found.push(Source {
                            kind: kind(operation).to_string(),
                            trail: here,
                            parameter: None,
                        }),
                    }
                }
                Step::Variable(variable) => {
                    if !seen.insert(variable) {
                        continue;
                    }
                    let name = self.variable_words(variable);
                    match self.set_by(variable) {
                        None => {
                            let parameter = self.parameter_of(variable);
                            let kind =
                                if parameter.is_some() { "parameter" } else { "not set here" };
                            found.push(Source {
                                kind: kind.to_string(),
                                trail: trail + &name,
                                parameter,
                            });
                        }
                        Some(set) if set.is.operation == op::PHI => {
                            for &[own, version] in self.list(set, 2).as_chunks().0 {
                                let on = format!("{trail}{name} = one of: ");
                                queue.push_back((Step::Variable((own, version)), on));
                            }
                        }
                        Some(set) if (114..=118).contains(&set.is.operation) => {
                            let place = layout(set.is.operation).0[0];
                            queue.push_back((Step::Value(self.operand(set, place)), trail));
                        }
                        Some(set) => {
                            let kind = kind(set.is.operation).to_string();
                            let trail =
                                format!("{trail}{} @{:#x}", self.words(set), set.is.address);
                            found.push(Source { kind, trail, parameter: None });
                        }
                    }
                }
            }
        }
        if !queue.is_empty() {
            let trail = format!("more than {most} steps, {} not followed", queue.len());
            found.push(Source { kind: "cut".to_string(), trail, parameter: None });
        }
        found
    }

    /// The conditions that decide whether an instruction runs, the nearest first: (condition, side, address).
    pub fn needed(&self, number: u64) -> Vec<(String, bool, u64)> {
        let mut count = 0;
        // SAFETY: the form is ours until `Medium` is dropped; what is written to is ours, too.
        let list = unsafe { BNGetAllMediumLevelILBranchDependence(self.raw, number, &mut count) };
        if list.is_null() {
            return Vec::new();
        }
        // SAFETY: not null, its length was told with it, and it is not freed before the last use.
        let mut branches = unsafe { std::slice::from_raw_parts(list, count as usize) }.to_vec();
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeILBranchDependenceList(list) };
        branches.sort_by_key(|one| std::cmp::Reverse(one.branch));
        branches
            .into_iter()
            .filter_map(|one| {
                let branch = self.instruction(one.branch);
                (branch.is.operation == op::IF && matches!(one.side, 1 | 2)).then(|| {
                    (self.words(self.operand(branch, 0)), one.side == 1, branch.is.address)
                })
            })
            .collect()
    }
}

fn kind(operation: u8) -> &'static str {
    match operation {
        op::CONST | op::CONST_POINTER | op::IMPORT | 18 | 20 | 21 => "constant",
        126..=131 => "result of a call",
        op::LOAD | op::LOAD_FIELD => "read",
        143 | 144 => "special instruction",
        13 | 14 => "address of a variable",
        _ => "calculation",
    }
}

#[cfg(test)]
mod tests {
    use super::layout;

    #[test]
    fn parts_stay_inside_the_five_operands() {
        for operation in 0..=u8::MAX {
            let (single, list) = layout(operation);
            assert!(single.iter().all(|&place| place < 5), "{operation}");
            // A list takes two places: how many, and where.
            assert!(list.is_none_or(|place| place < 4 && !single.contains(&place)), "{operation}");
        }
    }
}
