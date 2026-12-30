//! An open exe or database, its functions, names, references and texts.
use crate::core::*;
use std::collections::BTreeSet;
use std::ffi::{CStr, CString, c_char, c_void};
use std::ptr::{null, null_mut};

/// Take a text that Binary Ninja made, and give its memory back.
///
/// # Safety
/// *text* is null, or a text that Binary Ninja handed to the caller to free, and nobody uses it afterwards.
pub unsafe fn take(text: *mut c_char) -> String {
    if text.is_null() {
        return String::new();
    }
    // SAFETY: not null (above), so by the caller's word a text of Binary Ninja's that ends with a 0.
    let own = unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned();
    // SAFETY: it is the caller's to free, `own` is a copy, and it is freed only here.
    unsafe { BNFreeString(text) };
    own
}

pub fn text(words: &str) -> CString {
    CString::new(words.replace('\0', " ")).unwrap_or_default()
}

/// Copy *count* entries of a list that Binary Ninja made.
///
/// # Safety
/// *list* is null, or holds *count* entries that nobody frees or changes during the call.
unsafe fn copied<T: Copy>(list: *const T, count: u64) -> Vec<T> {
    if list.is_null() {
        Vec::new()
    } else {
        // SAFETY: not null, and the caller says that it holds that many.
        unsafe { std::slice::from_raw_parts(list, count as usize) }.to_vec()
    }
}

/// The words of a line, one after the other.
///
/// # Safety
/// *tokens* is null, or holds *count* tokens as Binary Ninja made them, not yet freed.
pub unsafe fn joined(tokens: *const Token, count: u64) -> String {
    // SAFETY: the caller's word is that of `copied`.
    unsafe { copied(tokens, count) }
        .iter()
        // SAFETY: each token of Binary Ninja's has a text that ends with a 0 and lives as long as the list.
        .map(|one| unsafe { CStr::from_ptr(one.text) }.to_string_lossy())
        .collect()
}

#[derive(Clone, Copy)]
pub struct Exe {
    /// Alive as long as the job: only `job` makes an `Exe`, of the views that the plugin holds until the job is done.
    pub raw: *mut View,
}

pub struct SectionInfo {
    pub name: String,
    pub start: u64,
    pub end: u64,
    pub semantics: u8,
}

impl Exe {
    fn with_file<T>(&self, ask: impl FnOnce(*mut File) -> T) -> T {
        // SAFETY: the view is alive as long as the job (`Exe::raw`).
        let file = unsafe { BNGetFileForView(self.raw) };
        let answer = ask(file);
        // SAFETY: the file was ours, and `ask` is done with it.
        unsafe { BNFreeFileMetadata(file) };
        answer
    }

    pub fn path(&self) -> String {
        // SAFETY: the file is ours until `with_file` frees it, and the text that comes is ours.
        self.with_file(|file| unsafe { take(BNGetFilename(file)) })
    }

    /// Anno1800 or Anno117: the name of the open file up to its first dot.
    pub fn game(&self) -> String {
        let path = self.path().replace('\\', "/");
        path.rsplit('/').next().and_then(|name| name.split('.').next()).unwrap_or("").to_string()
    }

    pub fn kind(&self) -> String {
        // SAFETY: the view is alive as long as the job (`Exe::raw`), and the text that comes is
        // ours.
        unsafe { take(BNGetViewType(self.raw)) }
    }

    pub fn modified(&self) -> bool {
        // SAFETY: the file is ours until `with_file` frees it; texts end with a 0 and outlive the
        // call.
        self.with_file(|file| unsafe { BNIsFileModified(file) })
    }

    pub fn is_database(&self) -> bool {
        // SAFETY: the file is ours until `with_file` frees it; texts end with a 0 and outlive the
        // call.
        self.with_file(|file| unsafe { BNIsBackedByDatabase(file, c"".as_ptr()) })
    }

    pub fn show(&self, at: u64) -> bool {
        let place = text(&format!("Linear:{}", self.kind()));
        // SAFETY: the file is ours until `with_file` frees it; texts end with a 0 and outlive the
        // call.
        self.with_file(|file| unsafe { BNNavigate(file, place.as_ptr(), at) })
    }

    pub fn start(&self) -> u64 {
        // SAFETY: the view is alive as long as the job (`Exe::raw`).
        unsafe { BNGetStartOffset(self.raw) }
    }

    pub fn end(&self) -> u64 {
        // SAFETY: the view is alive as long as the job (`Exe::raw`).
        unsafe { BNGetEndOffset(self.raw) }
    }

    pub fn holds(&self, at: u64) -> bool {
        (self.start()..self.end()).contains(&at)
    }

    pub fn progress(&self) -> Progress {
        // SAFETY: the view is alive as long as the job (`Exe::raw`).
        unsafe { BNGetAnalysisProgress(self.raw) }
    }

    pub fn read(&self, at: u64, length: usize) -> Vec<u8> {
        let mut data = vec![0u8; length];
        // SAFETY: the view is alive as long as the job (`Exe::raw`); `data` has room for the
        // *length* bytes that are asked for.
        let got = unsafe {
            BNReadViewData(self.raw, data.as_mut_ptr() as *mut c_void, at, length as u64)
        };
        data.truncate(got as usize);
        data
    }

    pub fn number(&self, at: u64, bytes: usize) -> Option<u64> {
        let data = self.read(at, bytes);
        (data.len() == bytes)
            .then(|| data.iter().rev().fold(0, |sum, &byte| sum << 8 | u64::from(byte)))
    }

    pub fn functions(&self) -> Vec<Func> {
        let mut count = 0;
        // SAFETY: the view is alive as long as the job (`Exe::raw`); what is written to is ours and
        // as large as was told.
        let list = unsafe { BNGetAnalysisFunctionList(self.raw, &mut count) };
        self.kept(list, count)
    }

    fn kept(&self, list: *mut *mut Function, count: u64) -> Vec<Func> {
        // SAFETY: the list and its length come from the call above, and it is freed after this.
        let found = unsafe { copied(list, count) }
            .into_iter()
            // SAFETY: the list keeps the function alive; from here on `Func` owns a reference of
            // its own.
            .map(|one| Func { raw: unsafe { BNNewFunctionReference(one) }, exe: *self })
            .collect();
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeFunctionList(list, count) };
        found
    }

    /// The function that begins at *at*.
    pub fn starting(&self, at: u64) -> Option<Func> {
        let mut count = 0;
        // SAFETY: the view is alive as long as the job (`Exe::raw`); what is written to is ours and
        // as large as was told.
        let list = unsafe { BNGetAnalysisFunctionsForAddress(self.raw, at, &mut count) };
        self.kept(list, count).into_iter().next()
    }

    /// The function that begins at *at* or has it inside.
    pub fn holding(&self, at: u64) -> Option<Func> {
        self.starting(at).or_else(|| {
            let mut count = 0;
            // SAFETY: the view is alive as long as the job (`Exe::raw`); what is written to is ours
            // and as large as was told.
            let list = unsafe { BNGetAnalysisFunctionsContainingAddress(self.raw, at, &mut count) };
            self.kept(list, count).into_iter().next()
        })
    }

    pub fn name_at(&self, at: u64) -> String {
        // SAFETY: the view is alive as long as the job (`Exe::raw`); what is written to is ours and
        // as large as was told.
        let symbol = unsafe { BNGetSymbolByAddress(self.raw, at, null()) };
        if symbol.is_null() {
            return String::new();
        }
        // SAFETY: the symbol is ours until it is freed below, and `take` gets a text that is ours.
        let name = unsafe { take(BNGetSymbolShortName(symbol)) };
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeSymbol(symbol) };
        name
    }

    /// (address, kind, name) of every name.
    pub fn names(&self) -> Vec<(u64, u8, String)> {
        let mut count = 0;
        // SAFETY: the view is alive as long as the job (`Exe::raw`); what is written to is ours and
        // as large as was told.
        let list = unsafe { BNGetSymbols(self.raw, &mut count, null()) };
        // SAFETY: the list and its length come from the call above, and it is freed after this.
        let found = unsafe { copied(list, count) }
            .into_iter()
            // SAFETY: the symbols belong to the list, which is freed below; `take` gets a text that
            // is ours.
            .map(|one| unsafe {
                (BNGetSymbolAddress(one), BNGetSymbolType(one), take(BNGetSymbolShortName(one)))
            })
            .collect();
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeSymbolList(list, count) };
        found
    }

    /// (instruction, its function) of the code that refers to *at*.
    pub fn code_to(&self, at: u64) -> Vec<(u64, Option<Func>)> {
        let mut count = 0;
        // SAFETY: the view is alive as long as the job (`Exe::raw`); what is written to is ours and
        // as large as was told.
        let list = unsafe { BNGetCodeReferences(self.raw, at, &mut count, false, 0) };
        // SAFETY: the list and its length come from the call above, and it is freed after this.
        let found = unsafe { copied(list, count) }
            .into_iter()
            .map(|one| {
                let function = (!one.function.is_null()).then(|| Func {
                    // SAFETY: the list keeps the function alive; from here on `Func` owns a
                    // reference of its own.
                    raw: unsafe { BNNewFunctionReference(one.function) },
                    exe: *self,
                });
                (one.address, function)
            })
            .collect();
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeCodeReferences(list, count) };
        found
    }

    pub fn data_to(&self, at: u64) -> Vec<u64> {
        let mut count = 0;
        // SAFETY: the view is alive as long as the job (`Exe::raw`); what is written to is ours and
        // as large as was told.
        let list = unsafe { BNGetDataReferences(self.raw, at, &mut count, false, 0) };
        // SAFETY: the list and its length come from the call above, and it is freed after this.
        let found = unsafe { copied(list, count) };
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeDataReferences(list) };
        found
    }

    fn words(&self, found: Text) -> String {
        let data = self.read(found.start, found.length as usize);
        match found.kind {
            1 => String::from_utf16_lossy(
                &data.as_chunks().0.iter().map(|two| u16::from_le_bytes(*two)).collect::<Vec<_>>(),
            ),
            2 => data
                .as_chunks()
                .0
                .iter()
                .map(|four| char::from_u32(u32::from_le_bytes(*four)).unwrap_or('?'))
                .collect(),
            _ => String::from_utf8_lossy(&data).into_owned(),
        }
    }

    /// The text that begins at *at*, in any encoding.
    pub fn text_at(&self, at: u64) -> Option<String> {
        let mut found = Text::default();
        // SAFETY: the view is alive as long as the job (`Exe::raw`); what is written to is ours and
        // as large as was told.
        let is = unsafe { BNGetStringAtAddress(self.raw, at, &mut found) };
        (is && found.start == at).then(|| self.words(found))
    }

    /// (address, encoding, text) of every text that Binary Ninja found.
    pub fn texts(&self) -> Vec<(u64, &'static str, String)> {
        let mut count = 0;
        // SAFETY: the view is alive as long as the job (`Exe::raw`); what is written to is ours and
        // as large as was told.
        let list = unsafe { BNGetStrings(self.raw, &mut count) };
        // SAFETY: the list and its length come from the call above, and it is freed after this.
        let found = unsafe { copied(list, count) };
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeStringReferenceList(list) };
        let encodings = ["ascii", "utf-16", "utf-32", "utf-8"];
        found
            .into_iter()
            .map(|one| {
                (one.start, *encodings.get(usize::from(one.kind)).unwrap_or(&"?"), self.words(one))
            })
            .collect()
    }

    /// What a number is where it is an address: a text, a function or a name.
    pub fn meaning(&self, value: u64) -> String {
        if !self.holds(value) {
            return String::new();
        }
        self.text_at(value).map(|words| format!("{words:?}")).unwrap_or_else(|| self.name_at(value))
    }

    pub fn sections(&self) -> Vec<SectionInfo> {
        let mut count = 0;
        // SAFETY: the view is alive as long as the job (`Exe::raw`); what is written to is ours and
        // as large as was told.
        let list = unsafe { BNGetSections(self.raw, &mut count) };
        // SAFETY: the list and its length come from the call above, and it is freed after this.
        let mut found: Vec<SectionInfo> = unsafe { copied(list, count) }
            .into_iter()
            // SAFETY: the sections belong to the list, which is freed below; `take` gets a text
            // that is ours.
            .map(|one| unsafe {
                SectionInfo {
                    name: take(BNSectionGetName(one)),
                    start: BNSectionGetStart(one),
                    end: BNSectionGetEnd(one),
                    semantics: BNSectionGetSemantics(one),
                }
            })
            .collect();
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeSectionList(list, count) };
        found.sort_by_key(|one| one.start);
        found
    }

    /// (start, end, flags) of the segments; flag 1 = can be run, 2 = can be written, 4 = can be read.
    pub fn segments(&self) -> Vec<(u64, u64, u32)> {
        let mut count = 0;
        // SAFETY: the view is alive as long as the job (`Exe::raw`); what is written to is ours and
        // as large as was told.
        let list = unsafe { BNGetSegments(self.raw, &mut count) };
        // SAFETY: the list and its length come from the call above, and it is freed after this.
        let found = unsafe { copied(list, count) }
            .into_iter()
            // SAFETY: the segments belong to the list, which is freed below.
            .map(|one| unsafe {
                (BNSegmentGetStart(one), BNSegmentGetEnd(one), BNSegmentGetFlags(one))
            })
            .collect();
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeSegmentList(list, count) };
        found
    }

    /// Make changes as one step of the history. None of them stays if one fails.
    pub fn change(&self, make: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        self.with_file(|file| {
            // SAFETY: the file is ours until `with_file` frees it; texts end with a 0 and outlive
            // the call.
            let id = unsafe { BNBeginUndoActions(file, true) };
            let made = make();
            // SAFETY: the file is ours until `with_file` frees it; texts end with a 0 and outlive
            // the call.
            unsafe {
                if made.is_ok() {
                    BNCommitUndoActions(file, id)
                } else {
                    BNRevertUndoActions(file, id)
                }
                BNFreeString(id);
            }
            made
        })
    }

    /// Give functions their names. All names are decided before: in between, questions get old answers.
    pub fn name_functions(&self, names: &[(u64, String)]) {
        // SAFETY: the view is alive as long as the job (`Exe::raw`).
        unsafe { BNBeginBulkModifySymbols(self.raw) };
        for (at, name) in names {
            let name = text(name);
            // SAFETY: the view is alive as long as the job (`Exe::raw`); the texts outlive the
            // call; the symbol is ours and is freed here.
            unsafe {
                let symbol = BNCreateSymbol(
                    0,
                    name.as_ptr(),
                    name.as_ptr(),
                    name.as_ptr(),
                    *at,
                    0,
                    null(),
                    0,
                );
                BNDefineUserSymbol(self.raw, symbol);
                BNFreeSymbol(symbol);
            }
        }
        // SAFETY: the view is alive as long as the job (`Exe::raw`); it was begun above.
        unsafe { BNEndBulkModifySymbols(self.raw) };
    }
}

pub struct Func {
    pub raw: *mut Function,
    pub exe: Exe,
}

impl Drop for Func {
    fn drop(&mut self) {
        // SAFETY: the reference that this `Func` owns, given back once.
        unsafe { BNFreeFunction(self.raw) };
    }
}

pub const LEVELS: [&str; 6] = ["rust", "hlil", "mlil", "ssa", "llil", "disasm"];

impl Func {
    pub fn start(&self) -> u64 {
        // SAFETY: the function is ours until `Func` is dropped; what is written to is ours.
        unsafe { BNGetFunctionStart(self.raw) }
    }

    pub fn name(&self) -> String {
        // SAFETY: the function is ours until `Func` is dropped; what is written to is ours.
        let symbol = unsafe { BNGetFunctionSymbol(self.raw) };
        // SAFETY: the symbol is ours until it is freed below, and `take` gets a text that is ours.
        let name = unsafe { take(BNGetSymbolShortName(symbol)) };
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeSymbol(symbol) };
        name
    }

    pub fn label(&self) -> String {
        format!("{} {:#x}", self.name(), self.start())
    }

    pub fn declared(&self) -> String {
        // SAFETY: the function is ours until `Func` is dropped; what is written to is ours.
        let kind = unsafe { BNGetFunctionType(self.raw) };
        // SAFETY: the type is alive (freed after this at the earliest), and `take` gets a text that
        // is ours.
        let words = unsafe { take(BNGetTypeString(kind, null_mut(), 0)) };
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeType(kind) };
        words
    }

    pub fn ranges(&self) -> Vec<(u64, u64)> {
        let mut count = 0;
        // SAFETY: the function is ours until `Func` is dropped; what is written to is ours.
        let list = unsafe { BNGetFunctionAddressRanges(self.raw, &mut count) };
        // SAFETY: the list and its length come from the call above, and it is freed after this.
        let found = unsafe { copied(list, count) }.iter().map(|one| (one.start, one.end)).collect();
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeAddressRanges(list) };
        found
    }

    pub fn bytes(&self) -> u64 {
        self.ranges().iter().map(|(start, end)| end - start).sum()
    }

    pub fn parameters(&self) -> Vec<Variable> {
        // SAFETY: the function is ours until `Func` is dropped; what is written to is ours.
        let mut found = unsafe { BNGetFunctionParameterVariables(self.raw) };
        // SAFETY: the list and its length come from the call above, and it is freed after this.
        let own = unsafe { copied(found.variables, found.count) };
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeParameterVariables(&mut found) };
        own
    }

    pub fn skipped(&self) -> Option<&'static str> {
        const REASONS: [&str; 9] = [
            "no reason given",
            "always",
            "too large",
            "took too long",
            "updated too often",
            "new functions are off",
            "basic analysis only",
            "intermediate analysis only",
            "analysis stopped",
        ];
        // SAFETY: the function is ours until `Func` is dropped; what is written to is ours.
        unsafe { BNIsFunctionAnalysisSkipped(self.raw) }.then(|| {
            *REASONS
                // SAFETY: the function is ours until `Func` is dropped.
                .get(usize::from(unsafe { BNGetAnalysisSkipReason(self.raw) }))
                .unwrap_or(&"unknown reason")
        })
    }

    /// (address, text) of the machine code, in the order of the addresses.
    pub fn instructions(&self) -> Vec<(u64, String)> {
        // SAFETY: the function is ours until `Func` is dropped; what is written to is ours.
        let architecture = unsafe { BNGetFunctionArchitecture(self.raw) };
        let mut count = 0;
        // SAFETY: the function is ours until `Func` is dropped; what is written to is ours.
        let list = unsafe { BNGetFunctionBasicBlockList(self.raw, &mut count) };
        // SAFETY: the list and its length come from the call above, and it is freed after this.
        let blocks: BTreeSet<(u64, u64)> = unsafe { copied(list, count) }
            .iter()
            // SAFETY: the blocks belong to the list, which is freed below.
            .map(|&one| unsafe { (BNGetBasicBlockStart(one), BNGetBasicBlockEnd(one)) })
            .collect();
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeBasicBlockList(list, count) };
        let mut lines = Vec::new();
        for (start, end) in blocks {
            let data = self.exe.read(start, (end - start) as usize);
            let mut at = 0;
            while at < data.len() {
                let (mut length, mut tokens, mut count) = ((data.len() - at) as u64, null_mut(), 0);
                let here = start + at as u64;
                // SAFETY: the bytes, the architecture and the numbers live to the end of the call;
                // what is written to is ours.
                let is = unsafe {
                    BNGetInstructionText(
                        architecture,
                        data[at..].as_ptr(),
                        here,
                        &mut length,
                        &mut tokens,
                        &mut count,
                    )
                };
                if !is || length == 0 {
                    lines.push((here, "not readable".to_string()));
                    break;
                }
                // SAFETY: the list and its length come from the call above, and it is freed after
                // this.
                lines.push((here, unsafe { joined(tokens, count) }));
                // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
                unsafe { BNFreeInstructionText(tokens, count) };
                at += length as usize;
            }
        }
        lines
    }

    /// Everything that the instruction at *at* refers to.
    pub fn from(&self, at: u64) -> Vec<u64> {
        let mut source = Reference {
            function: self.raw,
            // SAFETY: the function is ours until `Func` is dropped; what is written to is ours.
            architecture: unsafe { BNGetFunctionArchitecture(self.raw) },
            address: at,
        };
        let mut count = 0;
        // SAFETY: the view is alive as long as the job (`Exe::raw`); `source` and `count` are ours.
        let list = unsafe { BNGetCodeReferencesFrom(self.exe.raw, &mut source, &mut count) };
        // SAFETY: the list and its length come from the call above, and it is freed after this.
        let found = unsafe { copied(list, count) };
        // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
        unsafe { BNFreeAddressList(list) };
        found
    }

    /// (address, text) of the function at one of LEVELS, as the linear view shows it.
    pub fn lines(&self, level: &str) -> Result<Vec<(u64, String)>, String> {
        // SAFETY: nothing of ours is handed over but a text that ends with a 0, if any; the answer
        // is freed below.
        let settings = unsafe { BNCreateDisassemblySettings() };
        // Without it the view answers "Loading..." where the level is not made yet.
        // SAFETY: the settings were made above and are freed only below.
        unsafe { BNSetDisassemblySettingsOption(settings, 66, true) };
        // The types of new variables and the casts: how wide each value is that is read or written.
        for option in [4, 10] {
            // SAFETY: the settings were made above and are freed only below.
            unsafe { BNSetDisassemblySettingsOption(settings, option, true) };
        }
        // SAFETY: the function is ours until `Func` is dropped; the settings are freed only below.
        let object = unsafe {
            match level {
                "rust" => BNCreateLinearViewSingleFunctionLanguageRepresentation(
                    self.raw,
                    settings,
                    c"Pseudo Rust".as_ptr(),
                ),
                "hlil" => BNCreateLinearViewSingleFunctionHighLevelIL(self.raw, settings),
                "mlil" => BNCreateLinearViewSingleFunctionMediumLevelIL(self.raw, settings),
                "ssa" => BNCreateLinearViewSingleFunctionMediumLevelILSSAForm(self.raw, settings),
                "llil" => BNCreateLinearViewSingleFunctionLowLevelIL(self.raw, settings),
                "disasm" => BNCreateLinearViewSingleFunctionDisassembly(self.raw, settings),
                _ => null_mut(),
            }
        };
        // SAFETY: ours to free, and only here; the view that was made keeps a reference of its own.
        unsafe { BNFreeDisassemblySettings(settings) };
        if object.is_null() {
            return Err(format!("{level}: not one of {}", LEVELS.join(", ")));
        }
        // SAFETY: the object is not null (above) and ours until it is freed below.
        let cursor = unsafe { BNCreateLinearViewCursor(object) };
        let mut lines = Vec::new();
        // SAFETY: the cursor and the object are ours until they are freed at the end of this block;
        // each list of lines is freed after its lines were copied.
        unsafe {
            BNSeekLinearViewCursorToBegin(cursor);
            while !BNIsLinearViewCursorAfterEnd(cursor) {
                let mut count = 0;
                let list = BNGetLinearViewCursorLines(cursor, &mut count);
                for line in copied(list, count) {
                    let words = joined(line.contents.tokens, line.contents.count);
                    lines.push((line.contents.address, words));
                }
                BNFreeLinearDisassemblyLines(list, count);
                if !BNLinearViewCursorNext(cursor) {
                    break;
                }
            }
            BNFreeLinearViewCursor(cursor);
            BNFreeLinearViewObject(object);
        }
        Ok(lines)
    }

    pub fn comment(&self, words: &str) {
        // SAFETY: the function is ours until `Func` is dropped; the text outlives the call.
        unsafe { BNSetFunctionComment(self.raw, text(words).as_ptr()) };
    }

    pub fn comment_at(&self, at: u64, words: &str) {
        // SAFETY: the function is ours until `Func` is dropped; the text outlives the call.
        unsafe { BNSetCommentForAddress(self.raw, at, text(words).as_ptr()) };
    }
}
