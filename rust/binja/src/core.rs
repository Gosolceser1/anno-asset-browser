//! The calls of binaryninjacore.dll that this crate uses, as Binary Ninja's own `_binaryninjacore.py` declares them.
//! The numbers of operations and kinds are those of its `enums.py`. They hold for one version of the interface only:
//! `job` refuses to work with another one.
use std::ffi::{c_char, c_void};

/// The version that these declarations were taken from (Binary Ninja 6.0).
pub const INTERFACE: u32 = 187;

macro_rules! handles {
    ($($name:ident)*) => { $(#[repr(C)] pub struct $name { _own: [u8; 0] })* };
}
handles!(View File Function Symbol Architecture Block Il Settings Object Cursor Section Segment Type Platform Task Options Repository Plugin SaveSettings);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reference {
    pub function: *mut Function,
    pub architecture: *mut Architecture,
    pub address: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Text {
    pub kind: u8,
    pub start: u64,
    pub length: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Token {
    pub kind: u8,
    pub text: *const c_char,
    pub value: u64,
    pub width: u64,
    pub size: u64,
    pub operand: u64,
    pub context: u8,
    pub confidence: u8,
    pub address: u64,
    pub type_names: *mut *mut c_char,
    pub names: u64,
    pub expression: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Highlight {
    pub style: u8,
    pub color: u8,
    pub mix_color: u8,
    pub mix: [u8; 5],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Line {
    pub address: u64,
    pub instruction: u64,
    pub tokens: *mut Token,
    pub count: u64,
    pub highlight: Highlight,
    pub tags: *mut *mut c_void,
    pub tag_count: u64,
    pub has_type: bool,
    pub parent: *mut Type,
    pub field: u64,
    pub offset: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearLine {
    pub kind: u8,
    pub view: *mut View,
    pub function: *mut Function,
    pub block: *mut Block,
    pub contents: Line,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Instruction {
    pub operation: u8,
    pub attributes: u32,
    pub source: u32,
    pub size: u64,
    pub operands: [u64; 5],
    pub address: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    pub state: u32,
    pub value: i64,
    pub offset: i64,
    pub size: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Span {
    pub start: u64,
    pub end: u64,
    pub step: u64,
}

#[repr(C)]
pub struct Values {
    pub state: u32,
    pub value: i64,
    pub offset: i64,
    pub size: u64,
    pub spans: *mut Span,
    pub set: *mut i64,
    pub table: *mut c_void,
    pub count: u64,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Variable {
    pub kind: u8,
    pub index: u32,
    pub storage: i64,
}

#[repr(C)]
pub struct Parameters {
    pub variables: *mut Variable,
    pub count: u64,
    pub confidence: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Branch {
    pub branch: u64,
    pub side: u8,
}

#[repr(C)]
pub struct Progress {
    pub state: u8,
    pub count: u64,
    pub total: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range {
    pub start: u64,
    pub end: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Name {
    pub parts: *const *const c_char,
    pub join: *const c_char,
    pub count: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parsed {
    pub name: Name,
    pub kind: *mut Type,
    pub user: bool,
}

#[repr(C)]
pub struct Found {
    pub types: *mut Parsed,
    pub variables: *mut Parsed,
    pub functions: *mut Parsed,
    pub type_count: u64,
    pub variable_count: u64,
    pub function_count: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldUse {
    pub function: *mut Function,
    pub architecture: *mut Architecture,
    pub address: u64,
    pub size: u64,
    pub kind: *mut Type,
    pub confidence: u8,
}

#[repr(C)]
pub struct Names {
    pub names: *mut Name,
    pub count: u64,
}

pub type Going = unsafe extern "C" fn(*mut c_void, u64, u64) -> bool;

// `raw-dylib`: the names are looked up in the loaded library itself, no import library is needed.
#[link(name = "binaryninjacore", kind = "raw-dylib")]
#[allow(non_snake_case)]
unsafe extern "C" {
    pub fn BNGetCurrentCoreABIVersion() -> u32;
    pub fn BNFreeString(text: *mut c_char);

    pub fn BNGetFileForView(view: *mut View) -> *mut File;
    pub fn BNFreeFileMetadata(file: *mut File);
    pub fn BNGetFilename(file: *mut File) -> *mut c_char;
    pub fn BNIsFileModified(file: *mut File) -> bool;
    pub fn BNIsBackedByDatabase(file: *mut File, kind: *const c_char) -> bool;
    pub fn BNNavigate(file: *mut File, view: *const c_char, address: u64) -> bool;
    pub fn BNGetViewType(view: *mut View) -> *mut c_char;
    pub fn BNGetStartOffset(view: *mut View) -> u64;
    pub fn BNGetEndOffset(view: *mut View) -> u64;
    pub fn BNReadViewData(view: *mut View, to: *mut c_void, from: u64, length: u64) -> u64;

    pub fn BNGetAnalysisProgress(view: *mut View) -> Progress;
    pub fn BNUpdateAnalysis(view: *mut View);
    pub fn BNUpdateAnalysisAndWait(view: *mut View);
    pub fn BNSetAnalysisHold(view: *mut View, hold: bool);

    pub fn BNGetAnalysisFunctionList(view: *mut View, count: *mut u64) -> *mut *mut Function;
    pub fn BNGetAnalysisFunctionsForAddress(
        view: *mut View,
        at: u64,
        count: *mut u64,
    ) -> *mut *mut Function;
    pub fn BNGetAnalysisFunctionsContainingAddress(
        view: *mut View,
        at: u64,
        count: *mut u64,
    ) -> *mut *mut Function;
    pub fn BNFreeFunctionList(list: *mut *mut Function, count: u64);
    pub fn BNNewFunctionReference(function: *mut Function) -> *mut Function;
    pub fn BNFreeFunction(function: *mut Function);
    pub fn BNGetFunctionStart(function: *mut Function) -> u64;
    pub fn BNGetFunctionSymbol(function: *mut Function) -> *mut Symbol;
    pub fn BNGetFunctionArchitecture(function: *mut Function) -> *mut Architecture;
    pub fn BNGetFunctionAddressRanges(function: *mut Function, count: *mut u64) -> *mut Range;
    pub fn BNFreeAddressRanges(ranges: *mut Range);
    pub fn BNGetFunctionBasicBlockList(function: *mut Function, count: *mut u64)
    -> *mut *mut Block;
    pub fn BNFreeBasicBlockList(list: *mut *mut Block, count: u64);
    pub fn BNGetBasicBlockStart(block: *mut Block) -> u64;
    pub fn BNGetBasicBlockEnd(block: *mut Block) -> u64;
    pub fn BNIsFunctionAnalysisSkipped(function: *mut Function) -> bool;
    pub fn BNGetAnalysisSkipReason(function: *mut Function) -> u8;
    pub fn BNGetFunctionParameterVariables(function: *mut Function) -> Parameters;
    pub fn BNFreeParameterVariables(parameters: *mut Parameters);
    pub fn BNGetFunctionType(function: *mut Function) -> *mut Type;
    pub fn BNGetTypeString(kind: *mut Type, platform: *mut Platform, escaping: u8) -> *mut c_char;
    pub fn BNFreeType(kind: *mut Type);
    pub fn BNSetFunctionComment(function: *mut Function, text: *const c_char);
    pub fn BNSetCommentForAddress(function: *mut Function, at: u64, text: *const c_char);

    pub fn BNGetSymbolShortName(symbol: *mut Symbol) -> *mut c_char;
    pub fn BNGetSymbolAddress(symbol: *mut Symbol) -> u64;
    pub fn BNGetSymbolType(symbol: *mut Symbol) -> u8;
    pub fn BNFreeSymbol(symbol: *mut Symbol);
    pub fn BNGetSymbolByAddress(view: *mut View, at: u64, space: *const c_void) -> *mut Symbol;
    pub fn BNGetSymbols(view: *mut View, count: *mut u64, space: *const c_void)
    -> *mut *mut Symbol;
    pub fn BNFreeSymbolList(list: *mut *mut Symbol, count: u64);
    pub fn BNCreateSymbol(
        kind: u8,
        short: *const c_char,
        full: *const c_char,
        raw: *const c_char,
        at: u64,
        binding: u8,
        space: *const c_void,
        ordinal: u64,
    ) -> *mut Symbol;
    pub fn BNDefineUserSymbol(view: *mut View, symbol: *mut Symbol);
    pub fn BNBeginBulkModifySymbols(view: *mut View);
    pub fn BNEndBulkModifySymbols(view: *mut View);

    pub fn BNGetCodeReferences(
        view: *mut View,
        at: u64,
        count: *mut u64,
        limited: bool,
        most: u64,
    ) -> *mut Reference;
    pub fn BNFreeCodeReferences(list: *mut Reference, count: u64);
    pub fn BNGetCodeReferencesFrom(
        view: *mut View,
        from: *mut Reference,
        count: *mut u64,
    ) -> *mut u64;
    pub fn BNGetDataReferences(
        view: *mut View,
        at: u64,
        count: *mut u64,
        limited: bool,
        most: u64,
    ) -> *mut u64;
    pub fn BNFreeAddressList(list: *mut u64);
    pub fn BNFreeDataReferences(list: *mut u64);
    pub fn BNGetStringAtAddress(view: *mut View, at: u64, found: *mut Text) -> bool;
    pub fn BNGetStrings(view: *mut View, count: *mut u64) -> *mut Text;
    pub fn BNFreeStringReferenceList(list: *mut Text);

    pub fn BNGetInstructionText(
        architecture: *mut Architecture,
        data: *const u8,
        at: u64,
        length: *mut u64,
        tokens: *mut *mut Token,
        count: *mut u64,
    ) -> bool;
    pub fn BNFreeInstructionText(tokens: *mut Token, count: u64);

    pub fn BNGetFunctionMediumLevelIL(function: *mut Function) -> *mut Il;
    pub fn BNGetMediumLevelILSSAForm(il: *mut Il) -> *mut Il;
    pub fn BNFreeMediumLevelILFunction(il: *mut Il);
    pub fn BNGetMediumLevelILInstructionCount(il: *mut Il) -> u64;
    pub fn BNGetMediumLevelILIndexForInstruction(il: *mut Il, instruction: u64) -> u64;
    pub fn BNGetMediumLevelILByIndex(il: *mut Il, expression: u64) -> Instruction;
    pub fn BNGetMediumLevelILExprText(
        il: *mut Il,
        architecture: *mut Architecture,
        expression: u64,
        tokens: *mut *mut Token,
        count: *mut u64,
        settings: *mut Settings,
    ) -> bool;
    pub fn BNGetMediumLevelILExprValue(il: *mut Il, expression: u64) -> Value;
    pub fn BNGetMediumLevelILPossibleExprValues(
        il: *mut Il,
        expression: u64,
        options: *const u8,
        count: u64,
    ) -> Values;
    pub fn BNFreePossibleValueSet(values: *mut Values);
    pub fn BNGetMediumLevelILSSAVarDefinition(
        il: *mut Il,
        variable: *const Variable,
        version: u64,
    ) -> u64;
    pub fn BNMediumLevelILGetOperandList(
        il: *mut Il,
        expression: u64,
        operand: u64,
        count: *mut u64,
    ) -> *mut u64;
    pub fn BNMediumLevelILFreeOperandList(list: *mut u64);
    pub fn BNGetAllMediumLevelILBranchDependence(
        il: *mut Il,
        instruction: u64,
        count: *mut u64,
    ) -> *mut Branch;
    pub fn BNFreeILBranchDependenceList(list: *mut Branch);
    pub fn BNFromVariableIdentifier(id: u64) -> Variable;
    pub fn BNGetVariableNameOrDefault(
        function: *mut Function,
        variable: *const Variable,
    ) -> *mut c_char;

    pub fn BNCreateDisassemblySettings() -> *mut Settings;
    pub fn BNSetDisassemblySettingsOption(settings: *mut Settings, option: u8, on: bool);
    pub fn BNFreeDisassemblySettings(settings: *mut Settings);
    pub fn BNCreateLinearViewSingleFunctionLanguageRepresentation(
        function: *mut Function,
        settings: *mut Settings,
        language: *const c_char,
    ) -> *mut Object;
    pub fn BNCreateLinearViewSingleFunctionDisassembly(
        function: *mut Function,
        settings: *mut Settings,
    ) -> *mut Object;
    pub fn BNCreateLinearViewSingleFunctionHighLevelIL(
        function: *mut Function,
        settings: *mut Settings,
    ) -> *mut Object;
    pub fn BNCreateLinearViewSingleFunctionMediumLevelIL(
        function: *mut Function,
        settings: *mut Settings,
    ) -> *mut Object;
    pub fn BNCreateLinearViewSingleFunctionMediumLevelILSSAForm(
        function: *mut Function,
        settings: *mut Settings,
    ) -> *mut Object;
    pub fn BNCreateLinearViewSingleFunctionLowLevelIL(
        function: *mut Function,
        settings: *mut Settings,
    ) -> *mut Object;
    pub fn BNFreeLinearViewObject(object: *mut Object);
    pub fn BNCreateLinearViewCursor(object: *mut Object) -> *mut Cursor;
    pub fn BNFreeLinearViewCursor(cursor: *mut Cursor);
    pub fn BNSeekLinearViewCursorToBegin(cursor: *mut Cursor);
    pub fn BNIsLinearViewCursorAfterEnd(cursor: *mut Cursor) -> bool;
    pub fn BNLinearViewCursorNext(cursor: *mut Cursor) -> bool;
    pub fn BNGetLinearViewCursorLines(cursor: *mut Cursor, count: *mut u64) -> *mut LinearLine;
    pub fn BNFreeLinearDisassemblyLines(lines: *mut LinearLine, count: u64);

    pub fn BNGetSections(view: *mut View, count: *mut u64) -> *mut *mut Section;
    pub fn BNFreeSectionList(list: *mut *mut Section, count: u64);
    pub fn BNSectionGetName(section: *mut Section) -> *mut c_char;
    pub fn BNSectionGetStart(section: *mut Section) -> u64;
    pub fn BNSectionGetEnd(section: *mut Section) -> u64;
    pub fn BNSectionGetSemantics(section: *mut Section) -> u8;
    pub fn BNGetSegments(view: *mut View, count: *mut u64) -> *mut *mut Segment;
    pub fn BNFreeSegmentList(list: *mut *mut Segment, count: u64);
    pub fn BNSegmentGetStart(segment: *mut Segment) -> u64;
    pub fn BNSegmentGetEnd(segment: *mut Segment) -> u64;
    pub fn BNSegmentGetFlags(segment: *mut Segment) -> u32;
    pub fn BNAddUserSection(
        view: *mut View,
        name: *const c_char,
        start: u64,
        length: u64,
        semantics: u8,
        kind: *const c_char,
        align: u64,
        entry: u64,
        linked: *const c_char,
        info: *const c_char,
        info_data: u64,
    );
    pub fn BNRemoveUserSection(view: *mut View, name: *const c_char);

    pub fn BNSaveAutoSnapshotWithProgress(
        view: *mut View,
        context: *mut c_void,
        going: Going,
        settings: *mut SaveSettings,
    ) -> bool;
    pub fn BNCreateDatabaseWithProgress(
        view: *mut View,
        path: *const c_char,
        context: *mut c_void,
        going: Going,
        settings: *mut SaveSettings,
    ) -> bool;
    pub fn BNCreateSaveSettings() -> *mut SaveSettings;
    pub fn BNFreeSaveSettings(settings: *mut SaveSettings);
    pub fn BNBeginUndoActions(file: *mut File, anonymous: bool) -> *mut c_char;
    pub fn BNCommitUndoActions(file: *mut File, id: *const c_char);
    pub fn BNRevertUndoActions(file: *mut File, id: *const c_char);

    pub fn BNParseTypesString(
        view: *mut View,
        text: *const c_char,
        options: *const *const c_char,
        option_count: u64,
        folders: *const *const c_char,
        folder_count: u64,
        found: *mut Found,
        errors: *mut *mut c_char,
        again: *mut Names,
        imports: bool,
    ) -> bool;
    pub fn BNFreeTypeParserResult(found: *mut Found);
    pub fn BNDefineUserAnalysisType(view: *mut View, name: *const Name, kind: *mut Type);
    pub fn BNSetFunctionUserType(function: *mut Function, kind: *mut Type);
    pub fn BNGetTypeWidth(kind: *mut Type) -> u64;
    pub fn BNGetAnalysisTypeByName(view: *mut View, name: *const Name) -> *mut Type;
    pub fn BNGetCodeReferencesForTypeField(
        view: *mut View,
        name: *const Name,
        offset: u64,
        count: *mut u64,
        limited: bool,
        most: u64,
    ) -> *mut FieldUse;
    pub fn BNFreeTypeFieldReferences(list: *mut FieldUse, count: u64);
    pub fn BNGetAllFieldsReferenced(
        view: *mut View,
        name: *const Name,
        count: *mut u64,
    ) -> *mut u64;

    pub fn BNCreateSettings(schema: *const c_char) -> *mut Options;
    pub fn BNFreeSettings(settings: *mut Options);
    pub fn BNSettingsKeysList(settings: *mut Options, count: *mut u64) -> *mut *mut c_char;
    pub fn BNFreeStringList(list: *mut *mut c_char, count: u64);
    pub fn BNSettingsGetJson(
        settings: *mut Options,
        key: *const c_char,
        view: *mut View,
        function: *mut Function,
        scope: *mut u8,
    ) -> *mut c_char;
    pub fn BNSettingsSetJson(
        settings: *mut Options,
        view: *mut View,
        function: *mut Function,
        scope: u8,
        key: *const c_char,
        value: *const c_char,
    ) -> bool;

    pub fn BNBeginBackgroundTask(text: *const c_char, can_cancel: bool) -> *mut Task;
    pub fn BNSetBackgroundTaskProgressText(task: *mut Task, text: *const c_char);
    pub fn BNIsBackgroundTaskCancelled(task: *mut Task) -> bool;
    pub fn BNFinishBackgroundTask(task: *mut Task);
    pub fn BNFreeBackgroundTask(task: *mut Task);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sizes that the same records have in Binary Ninja's `_binaryninjacore.py`.
    #[test]
    fn records_are_as_large_as_binary_ninjas() {
        let sizes = [
            size_of::<Reference>(),
            size_of::<Text>(),
            size_of::<Token>(),
            size_of::<Highlight>(),
            size_of::<Line>(),
            size_of::<LinearLine>(),
            size_of::<Instruction>(),
            size_of::<Value>(),
            size_of::<Span>(),
            size_of::<Values>(),
            size_of::<Variable>(),
            size_of::<Parameters>(),
            size_of::<Branch>(),
            size_of::<Progress>(),
            size_of::<Range>(),
            size_of::<Name>(),
            size_of::<Parsed>(),
            size_of::<Found>(),
            size_of::<FieldUse>(),
            size_of::<Names>(),
        ];
        assert_eq!(
            sizes,
            [24, 24, 88, 8, 88, 120, 72, 32, 24, 64, 16, 24, 16, 24, 16, 24, 40, 48, 48, 16]
        );
    }
}
