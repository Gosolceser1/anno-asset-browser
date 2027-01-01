//! The special cases for a corner beside a small triangle, read from the program: 0x1423d2ad0, which finds the piece for
//! each gap of a node (`fans.rs` lays them), hands fifteen of them one after the other to one function. Each call gets
//! five pairs of a code and a number on the stack, the ending in dl, what the piece takes of both links in xmm2 and xmm3,
//! and two marks. That function is 0x14a7e72f0 (protected part): while the gap has no piece yet, it asks the five of the gap as
//! it is, then with both links exchanged, and the first rule that holds gives its piece. They stand in no table, only in the
//! instructions before each call, so those are followed here: the few kinds that occur there are known, and with any other
//! nothing is found. Found again by the bytes of `RULES`.
use crate::program::Program;

/// Where the numbers of the first call begin, and how much is read from there.
const RULES: (u64, &str, usize) =
    (0x1_423D_2E2A, "c5 7a 10 15 ?? ?? ?? ?? 33 c0 44 88 7c 24 74 89 44 24 70 89 44 24 78", 0xA00);
/// So many calls there are.
const MANY: usize = 15;
/// On the stack: the pairs, each a code and behind it its number, and the marks of both sides.
const PAIRS: usize = 0x40;
const FILLS: [usize; 2] = [0x20, 0x28];

/// What a rule asks of a length or of an angle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asks {
    Any,
    Is(f64),
    Over(f64),
    Least(f64),
    Most(f64),
}

impl Asks {
    /// The own number against that of the rule, 0x14a8d4d50 for bytes and 0x14a8d50e0 for floats (both protected part):
    /// 0 ==, 1 !=, 2 >, 3 >=, 4 <, 5 <=, and all above hold always. No rule has 1 or 4.
    fn of(code: u32, number: Option<f64>) -> Option<Self> {
        Some(match code {
            0 => Self::Is(number?),
            2 => Self::Over(number?),
            3 => Self::Least(number?),
            5 => Self::Most(number?),
            1 | 4 => return None,
            _ => Self::Any,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    /// The gap in eighths less one, the length of the link and of the next, and the gaps at their far ends on this side.
    pub asks: [Asks; 5],
    /// None: by the table of endings, for a gap one eighth smaller.
    pub ending: Option<usize>,
    pub takes: [f64; 2],
    /// Whether half a strip may fill what is left at the side of the link, and of the next.
    pub fills: [bool; 2],
}

/// An instruction: its opcode with what stands before it, the register and the operand.
struct Step {
    /// 0: a plain one; else the second byte of its vector prefix without the register's bit.
    vector: u8,
    opcode: u8,
    register: usize,
    operand: Operand,
    /// How long it is without a number of its own.
    long: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum Operand {
    None,
    Register(usize),
    Stack(usize),
    /// An address in the program.
    There(u64),
    Other,
}

fn number(code: &[u8], at: usize) -> Option<i32> {
    Some(i32::from_le_bytes(code.get(at..at + 4)?.try_into().ok()?))
}

/// The register and the operand that the byte *at* begins, and where they end. *high*: what the prefix adds to both.
fn operand(
    code: &[u8],
    at: usize,
    high: [usize; 2],
    begin: u64,
) -> Option<(usize, Operand, usize)> {
    let own = usize::from(*code.get(at)?);
    let (mode, register, base) = (own >> 6, (own >> 3 & 7) + high[0], own & 7);
    let mut ends = at + 1;
    if mode == 3 {
        return Some((register, Operand::Register(base + high[1]), ends));
    }
    let scaled = if base == 4 { Some(*code.get(ends)?) } else { None };
    ends += usize::from(scaled.is_some());
    let (far, long) = match mode {
        0 if base == 5 => {
            let to = begin
                .checked_add(ends as u64 + 4)?
                .checked_add_signed(number(code, ends)?.into())?;
            return Some((register, Operand::There(to), ends + 4));
        }
        0 => (0, 0),
        1 => (i32::from(*code.get(ends)? as i8), 1),
        _ => (number(code, ends)?, 4),
    };
    let on_stack = scaled == Some(0x24) && high[1] == 0 && far >= 0;
    let found = if on_stack { Operand::Stack(far as usize) } else { Operand::Other };
    Some((register, found, ends + long))
}

impl Step {
    /// The instruction that begins *at*; *begin*: where *code* stands in the program.
    fn of(code: &[u8], at: usize, begin: u64) -> Option<Self> {
        let first = *code.get(at)?;
        let (vector, high, opcode) = match first {
            0xC5 => {
                let own = *code.get(at + 1)?;
                (own | 0x80, [usize::from(own & 0x80 == 0) * 8, 0], at + 2)
            }
            0xC4 => {
                let [own, last] = [*code.get(at + 1)?, *code.get(at + 2)?];
                if own & 0x1F != 1 {
                    return None;
                }
                let high = [0x80, 0x20].map(|bit| usize::from(own & bit == 0) * 8);
                (last | 0x80, high, at + 3)
            }
            0x40..=0x4F => (0, [usize::from(first & 4) * 2, usize::from(first & 1) * 8], at + 1),
            _ => (0, [0; 2], at),
        };
        let own = *code.get(opcode)?;
        let plain = |ends: usize| Self {
            vector,
            opcode: own,
            register: 0,
            operand: Operand::None,
            long: ends - at,
        };
        let has_none = matches!((vector, own), (0, 0xB2 | 0xE8 | 0xE9 | 0x74) | (0xF8, 0x77));
        if has_none {
            return Some(plain(opcode + 1));
        }
        // Of two bytes: a jump, and the byte of a table.
        let begins = if vector == 0 && own == 0x0F { opcode + 1 } else { opcode };
        if begins != opcode && *code.get(begins)? == 0x85 {
            return Some(Self { opcode: 0x85, ..plain(begins + 1) });
        }
        let known = if begins != opcode {
            *code.get(begins)? == 0xB6
        } else if vector == 0 {
            matches!(own, 0x33 | 0x84 | 0x88 | 0x89 | 0x8D | 0xC6 | 0xC7)
        } else {
            matches!(own, 0x10 | 0x11 | 0x28 | 0x57)
        };
        if !known {
            return None;
        }
        let (register, operand, ends) = operand(code, begins + 1, high, begin)?;
        let opcode = *code.get(begins)?;
        Some(Self { vector, opcode, register, operand, long: ends - at })
    }
}

/// What the registers and the stack hold on the way; None: not known here.
#[derive(Clone)]
struct Way {
    stack: [Option<u32>; 0x80],
    vectors: [Option<f32>; 16],
    low: Option<u32>,
    /// r15b, the gap itself: 0 until the first jump, which leaves for all other gaps.
    gap: Option<u32>,
    /// dl, and whether the table of endings gave it.
    ending: Option<(usize, bool)>,
}

impl Way {
    fn rule(&self) -> Option<Rule> {
        let stack = |at: usize| self.stack.get(at).copied().flatten();
        let asks = |at: usize| {
            let at = PAIRS + 8 * at;
            // The gaps are single bytes, the lengths are floats.
            let is_length = at == PAIRS + 8 || at == PAIRS + 16;
            let own = stack(at + 4);
            let number = if is_length {
                own.map(|own| f32::from_bits(own).into())
            } else {
                own.map(|own| f64::from(own & 0xFF))
            };
            Asks::of(stack(at)?, number)
        };
        let (ending, is_by_table) = self.ending?;
        Some(Rule {
            asks: [asks(0)?, asks(1)?, asks(2)?, asks(3)?, asks(4)?],
            ending: (!is_by_table).then_some(ending),
            takes: [self.vectors[2]?.into(), self.vectors[3]?.into()],
            fills: [stack(FILLS[0])? & 0xFF != 0, stack(FILLS[1])? & 0xFF != 0],
        })
    }

    /// Take over what a *step* does that is no jump and no call; *own*: the number behind it.
    fn takes(&mut self, program: &Program, step: &Step, own: Option<u32>) {
        let Self { stack, vectors, low, gap, ending } = self;
        let register = step.register;
        match (step.vector, step.opcode, step.operand) {
            (0, 0x33, Operand::Register(other)) if register == 0 && other == 0 => *low = Some(0),
            (0, 0x8D, _) if register == 0 => *low = None,
            (0, 0x88 | 0x89, Operand::Stack(at)) => {
                let value = match register {
                    0 => *low,
                    15 => *gap,
                    _ => None,
                };
                if let Some(into) = stack.get_mut(at) {
                    *into = value;
                }
            }
            (0, 0xC6 | 0xC7, Operand::Stack(at)) => {
                if let Some(into) = stack.get_mut(at) {
                    *into = own;
                }
            }
            (0, 0xB2, _) => *ending = own.map(|own| (own as usize, false)),
            (0, 0xB6, _) => *ending = Some((0, true)),
            (0xFA, 0x10, Operand::There(at)) => {
                vectors[register] = program.exactly(at).map(f32::from_le_bytes);
            }
            (0xFA, 0x11, Operand::Stack(at)) => {
                if let Some(into) = stack.get_mut(at) {
                    *into = vectors[register].map(f32::to_bits);
                }
            }
            (0xF8, 0x28, Operand::Register(other)) => vectors[register] = vectors[other],
            (_, 0x57, Operand::Register(other)) if register == other => {
                vectors[register] = Some(0.0);
            }
            (1.., 0x10 | 0x28 | 0x57, _) => vectors[register] = None,
            _ => {}
        }
    }
}

/// The rules in the order of the calls. None: NOT FOUND.
pub fn read(program: &Program) -> Option<Vec<Rule>> {
    let begin = program.located(RULES.0, RULES.1)?.0;
    let code = program.read(begin, RULES.2)?;
    let to = |at: usize, by: i32| at.checked_add_signed(by as isize);
    let mut way =
        Way { stack: [None; 0x80], vectors: [None; 16], low: None, gap: Some(0), ending: None };
    let (mut found, mut asked) = (Vec::new(), None);
    // The way of all other gaps, and where both ways meet before the last call.
    let (mut other, mut meets) = (None, None);
    let mut at = 0;
    while found.len() < MANY {
        let step = Step::of(&code, at, begin)?;
        let mut ends = at + step.long;
        match (step.vector, step.opcode) {
            (0, 0xE8) => {
                // It lies before what was read, so this is no place in *code*.
                let goes = (ends + 4) as i64 + i64::from(number(&code, ends)?);
                if *asked.get_or_insert(goes) != goes {
                    return None;
                }
                found.push(way.rule()?);
                ends += 4;
                // Calls change these; the program itself sets them anew before the next.
                way.vectors[..6].fill(None);
                (way.low, way.ending) = (None, None);
                if meets.is_some_and(|meets| at >= meets) && other.is_some() {
                    (ends, way) = other.take()?;
                }
            }
            (0, 0xE9) => {
                ends = to(ends + 4, number(&code, ends)?)?;
                meets = Some(ends);
            }
            (0, 0x85) => {
                let goes = to(ends + 4, number(&code, ends)?)?;
                ends += 4;
                // The first leaves for the gaps that are not one eighth; the second leaves the rules.
                if meets.is_none() && other.is_none() {
                    other = Some((goes, Way { gap: None, ..way.clone() }));
                }
            }
            (0, 0x74) => ends += 1,
            (0, 0xB2) => {
                way.takes(program, &step, Some((*code.get(ends)?).into()));
                ends += 1;
            }
            (0, 0xC6) => {
                way.takes(program, &step, Some((*code.get(ends)?).into()));
                ends += 1;
            }
            (0, 0xC7) => {
                way.takes(program, &step, Some(number(&code, ends)? as u32));
                ends += 4;
            }
            _ => way.takes(program, &step, None),
        }
        at = ends;
    }
    Some(found)
}
