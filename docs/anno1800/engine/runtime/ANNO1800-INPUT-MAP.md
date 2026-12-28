# Anno 1800 input map (input actions and key bindings)

Runtime input subsystem of Anno1800.exe: input action ids, their ordinal ladder and the binding registrar.
Findings migrated from Old docs are labelled as old-doc evidence and must be re-confirmed in the exe (AGENTS.md 3).


## Input action ids
- Option-list builder 0x144257690-0x14425B6FA (16,491 B) emits `  [<id>, "<Name>"]` JSON; 299 entries (299 calls 0x140051040 append(to_string), 598 calls 0x14004f460 std::string::append); literals '  [' 0x1454beae0, ', [' 0x1454beb08, ', "Invalid"]' 0x1454be9a0 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-INPUT-ACTIONS.md:28-69
- Callers 0x1429F50B5, 0x142A86341, 0x142CEA55B, 0x142CEC533, 0x142CEE0C0 emit `{"selection":"<n>","options":[...]}}` property serializer — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-INPUT-ACTIONS.md:76-107
- Invalid id 0x5044C610 (sentinel), AnyKey 0x58DEC725; rebind path 0x1441f96b9..0x1441f96f1 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-INPUT-ACTIONS.md:109-120
- Compare ladder 0x14247ADC0-0x14247C070: 299 ids -> ordinals (1,259 instrs); default 0x14247AE4A -> -1; Blocked 0x5DE3A0F6 -> 0; tail pairs (ChangeTabLeft 1, CameraPitch 39, ... TitleSceneSwitchProfile 249); highest seen 296 (0x502AAF47); AnyKey 13, Quicksave 163, ScreenCaptureTakePhoto 191 — [PROVEN (old doc, A); full join open] — src: Old docs/E/ENGINE-INPUT-ACTIONS.md:124-192
- Ladder callers (BN screenshot leads) 0x1423C1200 ... 0x1427AB6E0; 787 data references unexplained — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-INPUT-ACTIONS.md:196-212
- Binding registrar 0x1423C1200(container,id,override,byte): global 0x1462DA330 vcall [rax+0x18] with 0x162 -> 0x142033590 -> ladder -> linear scan of 8-byte entries {u32 value, u16 ordinal}; appended binding 0x38 B {id, value, obj(0x14004E7F0), +0x28 index, +0x2C flag, +0x30 stack arg}; 371 refs; also 0x1462BC140 grow path 0x1423C8CF0 — [PROVEN (old doc, A)] — src: Old docs/E/ENGINE-INPUT-ACTIONS.md:224-269
- 0x1462DA330 is zero in file (.rdata BSS tail); 999+ refs — [PROVEN (old doc)] — src: Old docs/E/ENGINE-INPUT-ACTIONS.md:273-281
- Id derivation UNKNOWN (no standard 32-bit hash matches 9 pairs) — [UNKNOWN] — src: Old docs/E/ENGINE-INPUT-ACTIONS.md:311-327
- engine-input-actions.tsv is truncated 222-row prefix (stale) — [LEAD] — src: Old docs/E/ENGINE-INPUT-ACTIONS.md:353-355

- Binding registrar 0x1423C1200 call sites: 0x14255C803 calls it with edx = 0x556D1754 (ScreenCaptureTakePhoto), 0x14255C829 with edx = 0x5184E4D6 (Quicksave); id enters 0x1423C1200, converted to ordinal by 0x14247ADC0 — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-INPUT-ACTIONS.md:214-217
- 0x142033590 not established as owner of the 8-byte table; its head does a u16-keyed lookup (0x393) at arg1+8 through 0x14209EF50, tail not listed, return value unknown — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-INPUT-ACTIONS.md:305-307
- The enum serializer 0x142CEA2A0 also emits sibling properties {"name":"IsVisible",...,"type":"phoenix::Bool"} and {"name":"Marker_Rotation",...,"type":"phoenix::Int32"}; literals '{' 0x14507cd7c, '"selection" : "' 0x145344cf8, '",' 0x145344d08, '"options" : [' 0x145344a88, ']' 0x14504d394, '}}' 0x145344a98; decimal append 0x140051040 -> 0x14004D620 (divide by 10 loop) — [PROVEN (old doc)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-INPUT-ACTIONS.md:45,87-105
