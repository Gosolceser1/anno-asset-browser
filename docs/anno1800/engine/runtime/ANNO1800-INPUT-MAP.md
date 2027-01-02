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


## Mouse dispatch, camera and placement tool in Anno 1800

Shows (Codex desktop, Astra, Extra High), confirmed 2027-01-02. **PROVEN** first
consumers below, installed Anno1800.exe (430,808,600 bytes), installed camera.xml.
Static checks with anno_research about, files, text, short, code, slots, bytes and
floats. No game run or recording. Addresses in each step are found again via that
step's strings, slots or instruction sequence. **Viewer use for all addresses
below: none.** These explain differences with the viewer's mouse controls.

### Entry and listeners

1. Find `Mouse Move, Position {}|{}, Delta {}|{}` in formatter 0x14047ec00.
   The subtract chain at 0x14047ec1c reads event dword +10h. Its five cases in
   order are move (0), down (1), up (2), double click (3), wheel (4). The last
   reaches `Mouse Wheel, Delta {}` at 0x14047ec59 and the field at +28h.
   Button cases send +14h to 0x14049ce00. Add one to the button, compare unsigned
   with 5 and dispatch through six RVAs at 0x14049cebc (`41 ff c0 41 83 f8 05`).
   Inputs −1, 0, 1, 2, 3, 4 give None, Left, Middle, Right, X1, X2 respectively.
2. In the formatter's caller 0x140441860, the queued event pointer comes from
   slot `(q[source+50h] + index) & (q[source+48h] - 1)` under q[source+40h]
   (0x1404418c0–d9). Already consumed (+8 byte) skips delivery. Entries in
   [+68h,+70h) advance by 20h bytes. Skip inactive (+18h zero). **Correction
   to Object State Job 172**: 0x140441920 calls 0x14045b670, and a **nonzero**
   low byte skips this listener (`84 c0 75 17`). Otherwise a non-null listener
   receives the event in slot 5. At 0x140441937 `ff 50 28 80 7d 08 00 75 16`
   stops this loop if the callback set +8.
3. The two relevant registrations are `SessionCameraManager` (0x1408f0280,
   manager+38h, registration call 0x1408f0352) and `BuildMode` (0x140871ae1
   loads manager+50h, call 0x140871b98). `BuildModeManager` separately registers
   at 0x140871c5f. Its own table 0x1450ec050 from constructor 0x1408712b3
   has a different slot 5 from the tool. This is not an enumeration of every
   device or modal listener. Actual per-frame registration order is UNKNOWN.

### Session camera

1. The same manager name finds constructor 0x1408ef680. At 0x1408ef6d9–f7
   the +38h object gets table 0x1450e90b0. Its slot 5 is 0x14030c7c0. Slot
   17 must pass or there must be a current control at +18h and an up event.
   0x14030c82b–35 passes the event to slot 22 on that control. For the control
   made at 0x1408ef851 and stored at manager+90h, constructor 0x1413e05d0
   installs 0x145170690 at 0x1413e062d. Its slot 22 is 0x1413e2d60. This
   identifies a concrete handler, without assuming it is selected in every mode.
2. Installed `data/config/game/camera.xml` (data25.rda, 6,563 bytes) supplies
   `ZoomSensivity="1"` (spelling as shipped) and `MouseRotSpeed="0.1"` under
   both Normal and Simple. Their strings find 0x140b502e0. Signed integer
   sensitivity is clamped to at least one at 0x140b50b61–6f and written to
   settings+20h. Rotation speed is stored as f32 at +24h at 0x140b50baf.
   The caller 0x1413e2180 parses Normal at control+40h then Simple at +b0h.
   Selector 0x1413e8310 (first call in the wheel branch) returns control+40h
   plus 70h times the index. Index is zero if the mode dword returned via
   0x140401a70 at +10h equals one, else the unsigned word at control+120h
   when ≤1, else zero.
3. Wheel branch 0x1413e2e4e–8d skips when byte +30h on the object pointed to
   at control+10h is nonzero. Signed `idiv` (`8b 47 28 99 f7 79 20` in the
   delta path) computes q = trunc(event delta / sensitivity). Zero exits.
   Otherwise call 0x1413e46c0 with f32(i32[control+138h] − q) and third argument
   zero. That function writes the step at 0x1413e4aef beside `currentStep`.
   This is the requested step, not proof of the final zoom or of raw Win32
   wheel units. Subsequent call 0x1413e2ea0 and step limits remain UNKNOWN.
4. In the same handler down saves integer x,y from event +18h,+1ch and sets
   held. Middle uses origin +160h,+164h, held +168h, dragging +15ch.
   Right uses +198h,+19ch, +1a0h and +1a4h. On move, each held, inactive
   drag becomes active only for sqrt((y−y0)² + (x−x0)²) **> 3** in pointer
   coordinates (convert coordinates separately to f32 before subtraction).
   Find the constant with floats at 0x1413e2eb2 and both `comiss xmm0,xmm6`
   followed by `jbe` at 0x1413e2f1d and 0x1413e2f8c. Up clears the corresponding
   held flag and, only for an active drag, clears that drag and marks the event
   consumed at 0x1413e2e14 or 0x1413e2e40. A click can therefore reach the tool.
5. Let dx,dy be signed event +20h,+24h. Middle at 0x1413e2fa4–d5 calls
   0x1413e3890 with f32(dx) × s and f32(−dy) × s, where s = MouseRotSpeed ×
   0.0500000007f (floats at 0x1413e2fb9). Right at 0x1413e2fe6–305a forms
   previous = (x−dx, y−dy), asks 0x1413e54c0 for a vector using previous and
   current, then adds each component times f32[control+124h] to the respective
   f32 at +16ch,+170h,+174h. Internal vector projection and world units UNKNOWN.

### Place tool and alternative actions

1. Find the place tool table 0x145106aa8 by the slot 5 stub reading
   `44 8b 4a 14 44 8b 42 10`. **Correction to Job 172**: 0x140b28b20 reads x
   at 0x140b28b26 and y at 0x140b28b3d. At 0x140b28b66 it calls 0x140b34670
   with tool, point, type, button, **byte at tool+173h**, address tool+178h
   and float at tool+6ch. Argument five is not the event pointer.
2. Slot 1 at 0x140b28b90 instead asks 0x140b433b0 for an action pair, validates
   result byte +8 and calls the same router at 0x140b28be8. This event's +20h
   is a count and +28h a pointer to dword actions, **not** mouse deltas.
   For unconsumed events with dword +78h zero, the inline scans at 0x140b433e6,
   0x140b43410, 0x140b43440 seek 12h,13h,14h in that priority. The three
   calls to 0x1402b5bb0 starting at 0x140b4345d test 15h,16h,17h. A match
   sets consumed and records the action at +10h. The six results in order
   are left down, left up, right down, right up, middle down, middle up.
   Find by `41 80 78 08 00 4d 8b d8 4c 8b d2`. These are local action values,
   not evidence of a particular physical shortcut or the old ordinal ladder.
3. In the common router 0x140b34670, mode means the dword at +10h from
   0x140401a70. At 0x140b34838 `((type−1) & ~2) == 0` accepts down or double
   click. Left with tool+173h clear calls 0x140b2b5c0 at 0x140b34850. Its
   branches at 0x140b2b6aa and 0x140b2b717 can set that byte and write +174h.
   On left up, the normal path at 0x140b347b1–dd passes the point with a
   trailing true byte to 0x140b2c650. Release alone does not guarantee a build.
   For example +2eah set at 0x140b34793 takes the clear +2eah/+2ebh path
   instead. Mode one and manager state checks at 0x140b346e3–0x140b34793
   also affect routing. The full construction decision is outside this check.
4. Middle up with +173h clear dispatches tool slot 18 at 0x140b3482f with
   −1 in mode one, +1 otherwise. Right cancellation reaches manager slot 52
   at 0x140b3486d on down/double in mode one or on up otherwise. Right up in
   mode one instead clears tool+173h and +1a8h. The manager from 0x140b34696
   has slot 52 at 0x140872800. If +44h is nonzero this calls 0x140872400
   with two zeros at 0x140872814 followed by cleanup calls. Which modes restore
   a previous tool, exact selection policy and all later effects remain UNKNOWN.

### Viewer comparison

**APPROXIMATE** for the 3D camera. `rust/app/src/window.rs::event_of` converts
screen to client for the wheel and divides Win32 delta by 120. `camera.rs`
uses a multiplicative zoom, left drag for orbit and both other buttons for
pan with independent axis slop. It takes the active drag on any button release,
even a different one. `picture/mouse.rs` also handles left release for plots,
pieces and objects. The desk asset list has its own Windows drag tolerance,
not this game-camera threshold. No rule has been transferred to Anno 117.
No proof here of physical rebinding, the full OS input producer, other controls
or in-game runtime mode. No input defaults inferred from action names.
