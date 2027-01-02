# Anno 1800 Feedback (.fc) Map

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [Feedback (.fc) files](#feedback-fc-files)
- [19. FeedbackController: state selection, fields and night actors, Anno 1800, 2026-12-27 — PROVEN / INFERRED / UNKNOWN](#19-feedbackcontroller-state-selection-fields-and-night-actors-anno-1800-2026-12-27--proven--inferred--unknown)
- [20. FeedbackManager (RTTI `RES`, job 25, 2026-12-27): class, the global feedback asset and where its numbers are used — PROVEN / INFERRED / UNKNOWN](#20-feedbackmanager-rtti-res-job-25-2026-12-27-class-the-global-feedback-asset-and-where-its-numbers-are-used--proven--inferred--unknown)
- [Job 76: where a trailer stands behind its vehicle (Anno 1800, 2026-12-27, installed exe raw `code` + shipped files)](#job-76-where-a-trailer-stands-behind-its-vehicle-anno-1800-2026-12-27-installed-exe-raw-code--shipped-files)
- [Job 146 (Anno 1800, 2026-12-29, installed `Anno1800.exe` raw `short`/`code`/`bytes`/`about` + shipped `assets.xml`/`templates`/`properties`/`datasets`/`.fc`/`.cfg`; own work; parent raw-verified bytes `0x142112c21`, `0x140eff81d`, `0x140f0067c`, `0x140beee52`, `0x1418699ba`, `0x14186d112`, `short 0x1418699d0`): how workers and animals come onto the fields of a farm — PROVEN unless marked](#job-146-anno-1800-2026-12-29-installed-anno1800exe-raw-shortcodebytesabout--shipped-assetsxmltemplatespropertiesdatasetsfccfg-own-work-parent-raw-verified-bytes-0x142112c21-0x140eff81d-0x140f0067c-0x140beee52-0x1418699ba-0x14186d112-short-0x1418699d0-how-workers-and-animals-come-onto-the-fields-of-a-farm--proven-unless-marked)
<!-- contents: end -->

Feedback objects (ThirdpartyFeedback) in Anno 1800: file path rule, .fc reader, config/loop/state layout, runner and element types. Entries migrated from Old docs are leads until confirmed in Anno1800.exe (AGENTS.md 3).

## Feedback (.fc) files
- Feedback objects (Template ThirdpartyFeedback): .cfg holds empty SEQUENCE stubs; content in sibling .fc (2,017 ship): DummyRoot of named dummies, FeedbackDefinition with GuidVariationList, feedback loops, SequenceDefinitions — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:38
- Path rule 0x140ca8960: object path lowercased, .cfg (0x145112640) -> .fc (0x1451127e0) / .ifo (0x145112800), else .prp (0x1451127f0); 719/719 placed feedback configs have sibling — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:87
- Root reader 0x140cab680 (callers 0x140ca74f0, 0x140ca7ed0, 0x140ca9150): DummyRoot -> +0x2c8, SplineData -> +0x330, FeedbackDefinition -> +0x340 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:88
- Config 0x14402d200: AssetVariationList (GuidVariationList = (GUID i32, variation i32)), MainObject, FeedbackLoops map +0x38, SequenceDefinitions vector +0x48 (Loop0..2), flags +0xb8, ActorCount/MaxActorCount/CreateChance +0xa8/+0xac/+0xb0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:89
- Loop 0x14402cbb0 -> DefaultState 0x14402d050: DummyName, DummyId +0x20, SequenceID +0x24, Visible +0x29, FadeVisibility +0x2a, ResetToDefaultEveryLoop +0x2b, StartDummyGroup +0x30; ElementContainer — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:90
- FeedbackSequenceType name table 0x145123a00: 0 Default, 1 Work, 2 LowProductivity, 3 Cheer, 4 Boosted, 5 Riot, 6-8 RiotSpecial01-03 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:91
- FeedbackLoops lookup 0x14402d800 (leaf, no .pdata): rb-tree at config+0x38 (key node+0x1c, value node+0x20) for runner sequence (runner+0x60), indexes SequenceDefinitions, returns entry+8+loop*8 for loop<=2 (runner+0x64); key = feedback sequence, value = definition index; population 0>0 1>1 x377, 0>0 x18, 1>0 x6, 0>1 1>0 x2 — [PROVEN per old doc 'confirmed'] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:92
- Runner 0x144033e10: loop requests popped from queue runner+0x40 (FUN_144033990); loops with (n & ~2)==0 end, loop 1/3 repeat while no new request (naming INFERRED) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:93
- Loop start 0x144032940: [runner+0x18]->vtable[0x30](actor, loop) applies DefaultState (class unresolved); if actor visibility (actor+0x44 bit 2) != DefaultState.Visible (+0x39) and FadeVisibility (+0x3a), ShowObject(Visible) element at t=0; ElementContainer (loop+0x60, vtable+0x10) compiled — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:94
- Element type 6 0x144032270 (vtable 0x14549a4c8 slot 2): event vtable 0x14549a0a0 ShowObject, time = cursor + TimeOffset, fade = FadingMode != 0, duration 0x4b0 = 1200 ms when FadingMode 2 else 1; execute 0x1440354a0 -> actor vtable +0x58 SetVisible / +0x60 SetFade — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:95
>
> **[Job 216 / 216A, 2026-12-30: re-read in today's `Anno1800.exe`; full answer "Job 216" at the end of `docs/shared/fixes/animation-and-feedback.md`.]** `0x144032270`'s `0x4b0 = 1200 ms` is the **cursor wait** for `FadingMode=2`, not the fade; the opacity ramp at execute `0x1440354a0` is **1000 ms** (`0x3e8`, 0.001/ms). `SHOW 1` comes **after** the opening `PLAY` in Loop0: all pasture animals are hidden at spawn and show only after the play delay (or stay hidden on the 50% branch without Show). `CreateChance` draw `0x140cdaa00(rng,100)` returns 0..99, so condition `draw > C` means spawn probability **(C+1)/100** (C<100). Type 13 wander is an **instant 1 ms square placement**, not a walk; type 11 is the disk walk. See also `feedback-actors-timing.md` and `ANNO1800-ANIMATION-SELECTION.md` marks.
- Element constructors 0x14402b070: switch elementType 0..0xd; type 0 vtable 0x14549a9f0, 1 0x14549a360, 6 0x14549a4c8, 9 0x14549a3a8 (two 1.0 floats), 11 0x14549a318 (0.2 default radius), 12 0x14549a438 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:96
- Actor variation -1 on 576/739 actor refs; pick rule NOT FOUND; ForcedFeedbackVariation reader 0x14219ea97, IgnoreForceActorVariation 0x14402d740; FeedbackController/DefaultActorVariation is zoo enclosure animal, not this rule — [NOT FOUND] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:97
- FeedbackParametersGlobal: UnitScaleFactor 0.5 (reader 0x142212cb0), ClipDistanceMin 0x142212493, FadeRange 0x1420669b6, NightBehavior 0x14221175b — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:99
- Population (10 third-party islands): 132 files, 403 configs, 782 definitions; element types 0 x2074, 1 x1533, 6 x776, 12 x244, 9 x311, 10 x170, 3 x152, 7 x88, 11 x41, 2 x21; actor templates Inhabitant, SimpleVehicle, LandAnimal, VisualObject — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:110
- DummyId 0 actors stand at object origin — [INFERRED] — src: Old docs/anno1800/audit/ANNO1800-ISLAND-CONTENT-GAPS-2026-11-26.md:108

## 19. FeedbackController: state selection, fields and night actors, Anno 1800, 2026-12-27 — PROVEN / INFERRED / UNKNOWN

Build: `Anno1800.exe` 430,808,600 B, 2026-11-26 20:39:47, SHA-256
`C323FD6BE31BEF2CFD30A80CC6585818BA01E99799DC48E47862AB5A150DA1E7` (installed Steam exe and
`tools\Anno1800.exe` are identical). Addresses below are verified in this build. This answers plan
job 19 and corrects three older leads: `0x140d55c30` is the **class-name getter**, `0x140d57680` is the
**debug dump** (not a network message), and `SetLocalFeedbackSequence`/`StartLocalFeedbackSequence`
are fields of the quest/trigger action `ActionStartObjectSequence`, not a Lua binding.

### 19.1 Asset side: FeedbackController settings (property id 0x14B = 331)

- Property table `0x145f0a110 + 8*331 = 0x145f0ab68` points to `"FeedbackController"` at `0x145120130`
  (same string is the class-name getter's literal and the first tag in the debug dump).
- Asset settings struct is obtained by `0x14200ed90` (asks property 0x14B through `0x14209ef50`).
  Reader `0x1422115a0` (table `0x1452da3a8`, asset property reader) reads the block:

| off | type | tag | default / notes | instruction bytes |
|---|---|---|---|---|
| +0x10 | u16 | `DefaultFeedbackSequence` | properties.xml default `Default`; reader value `[NONE]` (length 6) -> 0xFFFF, absent/unknown keeps the previous word; enum table `0x145123a00`: 0 Default, 1 Work, 2 LowProductivity, 3 Cheer, 4 Boosted, 5 Riot, 6 RiotSpecial01, 7 RiotSpecial02, 8 RiotSpecial03 | `0x1422116f5 66 44 89 63 10` (`mov word [rbx+10h],r12w`) |
| +0x12 | bool | `PauseMeshSequence` | reader default 0 | `0x14221170b E8 80 66 E6 FD` reader call |
| +0x13 | bool | `UpdateMeshSequence` | reader default 0; properties.xml default 1 | `0x142211721 E8 6A 66 E6 FD` |
| +0x14 | bool | `UseMeshRenderFlags` | reader default 0 | `0x142211737 E8 54 66 E6 FD` |
| +0x16 | u16 | `NightBehavior` | properties.xml default `HideRand`; enum table `0x1452d0f30` (3 names): 0 HideAll, 1 HideRand, 2 HideNone; `[NONE]` -> 0xFFFF, absent/unknown keeps previous | `0x142211859 66 44 89 6B 16` |
| +0x18 | bool | `IgnoreIncidents` | default 0 | `0x14221186f E8 1C 65 E6 FD` |
| +0x19 | bool | `DisableOnAttack` | default 0 | `0x142211885 E8 06 65 E6 FD` |
| +0x1a | bool | `DisableOnIslandWar` | default 0 | `0x14221189b E8 F0 64 E6 FD` |
| +0x1b | bool | `StopOldSequenceWhenStartingNewOne` | default 0 | `0x1422118b1 E8 DA 64 E6 FD` |
| +0x1c | i32 | `DefaultActorVariation` | default 0 (zoo enclosure animal etc.) | `0x1422118c4 E8 77 EF E7 FD` |

- Shipped assets.xml overrides `DefaultFeedbackSequence` 20 times, all `Work` (e.g. asset 1010313
  processing_02, 100432/100433 Tourism Ship); templates.xml 1 (`airship landing platform colony01
  cliff`); assetspc.xml 20 (`Work` 18, `Cheer` 1, `Default` 1).
- `FeedbackController/NightBehavior` in assets.xml (only FeedbackController tags; 594 total): HideNone
  451, HideAll 106, HideRand 37; templates.xml 20 (HideNone 13, HideAll 7). The other 5 `NightBehavior`
  values in assets.xml (OnlyShowAtDay x4, OnlyShowAtNight x1) belong to
  `FeedbackSessionDescriptionOverwritable/Performers`, not to FeedbackController.

### 19.2 Runtime component (property 0x14B on a game object)

- Property holder vtable `0x14511a048` (`0x140cbe6a0` creates it on demand; slot 1 `0x140ccd820` ->
  `0x140cdbe20` allocates the 0x48-byte controller). Controller vtable `0x145122358` (24 slots).
  Defaults are written by allocator `0x140cdbe20` at `0x140cdbeac..0x140cdbf04`:
  `+0x10=0`, `+0x18=-1` (`0x140cdbee5 89 48 18`), `+0x1c=0`, `+0x20=0`, `+0x24=0`,
  `+0x28=0xFFFFFFFE` (`0x140cdbeef C7 40 28 FE FF FF FF`), `+0x2c=0xFFFF` (`0x140cdbef6 66 89 48 2C`),
  `+0x30=0`, `+0x38=1/+0x39=0` (`0x140cdbefe 66 C7 40 38 01 00`), `+0x3a=0`, `+0x3b=0`.
- Serializer/loader `0x140d55e90` (vtable slot 19, also used by the object document save/load;
  its tags are the island-document fields):

```
0x140d55e9d 4C 8D 41 18             lea r8,[rcx+18h]            ; CurrentSequence
0x140d55ea4 48 8D 15 CD A2 3C 04    lea rdx,[0x145120178]       ; "CurrentSequence"
0x140d55eae 45 33 C9                xor r9d,r9d                 ; default 0
0x140d55eb1 E8 6A 38 34 FF          call 0x140099720            ; int field read/write
0x140d55eb6 4C 8D 43 38             lea r8,[rbx+38h]            ; IsFeedbackEnabled (+0x38)
0x140d55eba 41 B1 01                mov r9b,1                   ; default 1
0x140d55ebd 48 8D 15 9C A2 3C 04    lea rdx,[0x145120160]       ; "IsFeedbackEnabled"
0x140d55ec7 E8 74 3B 34 FF          call 0x140099a40            ; bool field
0x140d55ecc 4C 8D 43 28             lea r8,[rbx+28h]            ; OverrideSequence
0x140d55ed3 E8 28 88 01 00          call 0x140d6e700            ; uses "OverrideSequence"; absent -> -2
0x140d55ed8 4C 8D 43 10             lea r8,[rbx+10h]            ; SequenceStartTime (i64)
0x140d55edf 48 8D 15 F2 A2 3C 04    lea rdx,[0x1451201d8]       ; "SequenceStartTime"
0x140d55ee6 E8 D5 27 4E FF          call 0x1402386c0
0x140d55eeb 4C 8D 43 1C             lea r8,[rbx+1Ch]            ; ForcedActorVariation
0x140d55ef2 48 8D 15 C7 A2 3C 04    lea rdx,[0x1451201c0]       ; "ForcedActorVariation"
0x140d55efc E8 1F 38 34 FF          call 0x140099720
0x140d55f01 4C 8D 43 3A             lea r8,[rbx+3Ah]
0x140d55f08 48 8D 15 51 A2 3C 04    lea rdx,[0x145120160]       ; "IsFeedbackEnabled" again (raw exe duplicate)
0x140d55f1c E9 1F 3B 34 FF          jmp 0x140099a40             ; default 0
```

- Fields (all unlisted bytes are padding / not read):

| off | type | name | default | who writes | who reads |
|---|---|---|---|---|---|
| +0x08 | ptr | host game object (has vt3 property getter) | - | object setup | nearly all controller functions |
| +0x10 | i64 | `SequenceStartTime` | 0 | `0x140d56890`, `0x140d55f30` (events 7/8) | debug dump, `0x140d55f30` |
| +0x18 | i32 | `CurrentSequence` (FeedbackSequenceID) | -1 | `0x140d56890` (0x140d56900), `0x140d55f30` (event 7), cleared to -1 by `0x140d56f70` (0x140d5704e) | debug dump, `0x140d57260`/`0x14154ba60`/`0x140aba110`/`0x140d56920` |
| +0x1c | i32 | `ForcedActorVariation` | 0 | `0x1402edd00` (from CultureUpgrade+0x14) | `0x140d55f30`, `0x140d57680` |
| +0x20 | i32 | planned-state delay counter 0..20 | 0 | `0x140d57080` (0x140d57228, random 0..20), `0x140d558a0` case 3 | `0x140ccd830` (`dec [rbx+20h]`) |
| +0x24 | i32 | planned/current Mesh sequence ID | 0 | `0x140d57080` (0x140d57230) | `0x140d57260` (0x141069650 / modules / work area), `0x140d57080` compare |
| +0x28 | i32 | `OverrideSequence` (FeedbackSequenceID; -2 = none) | -2 | `0x140aba110`, `0x14154ba60`, `0x140de6d50`, `0x140d57260`, cleared by `0x140d56920`, `0x140d558a0` case 3 | `0x140d56f70`, `0x140d57260`, `0x140d56920` |
| +0x2c | i16 | planned FeedbackSequenceType (enum index 0..8; 0xFFFF none) | 0xFFFF | only `0x140d57080` (0x140d5722b) | `0x140d569a0`, `0x140d57260`, `0x140d57680` |
| +0x30 | ptr | feedback track/actor group (vtable `0x145133ff0`, created 0x140d56500, spawned 0x140ed4ab0) | 0 | `0x140d56500`, deleted in `0x140d558a0` cases 3/4 | tick, apply, debug |
| +0x38 | bool | `IsFeedbackEnabled` | 1 | `0x140d56c00` (and propagated to work-area controllers), `0x140d569a0` via `0x140d56c00` | `0x140d56890` (0x140d568b0), `0x140d56500` (0x140d56781), `0x140d558a0` (0x140d55b84), `0x140d55c80` (0x140d55cee), `0x140d55f30` (0x140d5602d) |
| +0x39 | bool | planned change pending | 0 | `0x140d57080` (0x140d5721f), `0x140d558a0` case 3; cleared `0x140ccd830` (0x140ccd8c7), `0x140d57260` (0x140d5759b) | `0x140ccd830`, `0x140d57080`, `0x140d56f70` |
| +0x3a | bool | module-slot loop switch (serialized under duplicate tag `IsFeedbackEnabled`) | 0 | serializer only | `0x140d57260` (0x140d57348) |
| +0x3b | bool | 100 ms tick spread started | 0 | `0x140d55c80` (set 1 at 0x140d55e64, 0 on failed gate 0x140d55e70) | `0x140d55c80` start |

- Vtable map (`0x145122358` slots): 0/1 destructor/cleanup (`0x140d55800/0x140d558a0`; 1 is also the event
  handler below), 4 message handler `0x140d55f30`, 7 status callback `0x140d55c10`, 8 class-name getter
  **`0x140d55c30`** (`0x140d55c45 lea rdx,[0x145120130] "FeedbackController"; 0x140d55c4f E8 FC 9C 2F FF call
  0x14004f950`; it builds a `std::string` in rdx — not a parser), 11 debug dump `0x140d57680`, 13 tick
  `0x140d55c80`, 19 serializer `0x140d55e90`, 20 `0x140d55c70` returns property id 331.
- Debug dump `0x140d57680` (slot 11): prints `  FeedbackController:<br />\n`, then `[Not Created]<br>\n` or
  `.fc file exists<br>\n` / `.fc file does not exist<br>\n`, `   Disabled` if +0x38==0, else `Current
  Sequence:` name from table `0x145123a00` or `Undefined`, `Forced Actor Variation:` +0x1c, `Sequence
  Start Time:` +0x10, `Current Time:` now+100, and if +0x39: `Planned Sequence:` i16 +0x2c.
- Slot 7 callback `0x140d55c10`: `u16(arg2)` 0/1/2 -> tail-call `0x140d56f70(controller)`, else return
  (`0x140d55c1f 41 83 F8 01; 0x140d55c25 E9 46 13 00 00 jmp 0x140d56f70`).

### 19.3 How gameplay picks the FeedbackSequenceType (the state)

**1. Disable/enable gate `0x140d569a0` (called from 10 building tick functions: 0x140cec030,
0x140cf0090, 0x140cf0ed0, 0x140cf1bb0, 0x140cf2070, 0x140cf3050, 0x140da1580, 0x141014820,
0x141014f80, 0x1410c9600).** It computes `dl=1` = feedback off and `dl=0` = feedback on from:
Residence7 (vt3 id 0x319) exists with dword +0x40==0; Attackable (0x13B) byte +0x3C bit 2 set; asset
IgnoreIncidents(+0x18)==0 and Pausable (0x15B) bits {1,2,3} set; Shipyard (0x128) with Pausable
dword +0x10 != 0 or qword `[Shipyard+0x28]==0`; WorkforceConnector (0x12E) with
`0x1402908a0(0x1402b0bc0(), u16(0x140c1d550(obj,0))) == 0`; Pausable bit 7 (0x80) with asset
DisableOnAttack(+0x19); asset DisableOnIslandWar(+0x1a) with `0x140afdf50(player+0x50,
word[controller+0x2c])+0x230 != 0`. Property ids are immediate operands (`0x140d569b3 BA 19 03 00 00`,
`0x140d569dc BA 3B 01 00 00`, `0x140d56a00 BA 5B 01 00 00`, `0x140d56a19 BA 28 01 00 00`,
`0x140d56a32 BA 2E 01 00 00`). If Shipyard or WorkforceConnector exists it calls
`0x140d57080(controller, dl ^ 1)` directly (`0x140d56bd3 80 F2 01 xor dl,1`; `0x140d56bd9 E8 A2 04 00 00`).
Otherwise only on a change of +0x38 it sets `+0x38 = dl ^ 1` via `0x140d56c00` (this also writes
+0x38 of every work-area object's controller, `0x140d56c39 40 88 6B 38`, `0x140d56db4 40 88 68 38`),
and if now enabled calls `0x140d56f70` (`0x140d56bc3 E8 A8 03 00 00`).

**2. "Is it working?" `0x140d56f70`.** Gates: host object (`+8`) non-null, track (`+0x30`) non-null,
`byte [host+0x58] & 1` set (`0x140d56f91 F6 41 58 01`), and `[controller+0x28]==-2` (no override;
`0x140d56f9b 83 7F 28 FE`). It resolves the work area via `0x140c1dce0` and tries `0x140c0fe70`
(which asks property ids 0x301 Factory7, 0x315 Powerplant, 0x124 Monument, 0x306 HeatProvider,
0x2FD BuffFactory) on the host, else on the work-area object by GUID (`0x140885340` + `0x14088a570`),
else on the host again. If none: return. Otherwise:

```
0x140d5704e C7 47 18 FF FF FF FF   mov dword ptr [rdi+18h],0FFFFFFFFh   ; CurrentSequence = -1
0x140d57055 0F 57 C0               xorps xmm0,xmm0
0x140d57058 F3 0F 10 88 F4 01 00 00 movss xmm1,dword ptr [rax+1F4h]    ; working-property float
0x140d57063 0F 2F C8               comiss xmm1,xmm0
0x140d57066 0F 97 C2               seta dl                               ; dl = (+0x1F4 > 0)
0x140d5706e E9 0D 00 00 00         jmp 0x140d57080                       ; state selection
```

So **"working right now" is exactly `float32 at [workingPropertyObject + 0x1F4] > 0`** for the five
property components above. The viewer rule "asset has a productivity property" is only the capability;
the engine also tests this float each evaluation. (The simulation that writes +0x1F4 was not traced:
UNKNOWN; the comparison and offset are PROVEN. `0x140d52cc0` reads the same `f[obj+0x1F4]` to pick the
Mesh sequence id.)

**3. Choosing the planned state `0x140d57080(controller, dl)`.** `dl=1` means working. Steps:

- Get asset settings (`0x140d570bd call 0x14200ed90`); if none return.
- If asset `PauseMeshSequence` (+0x12) != 0 (`0x140d570ce 80 78 12 00`): ask Mesh component
  (`vt3 id 0x152=338`), require `i[Mesh+0x10] != -1`, then call
  `0x141c59670([0x1462d6d58], u16(v4), i[Mesh+0x10], i[[Mesh+0x18]], working?1.0:0.0)` and return.
  Controller fields +0x10..+0x2c are NOT touched on this branch. (u16(v4) comes from `0x1400ea2a0`
  / `0x1408949c0` / `0x1402a84a0`; deeper meaning UNKNOWN.)
- Otherwise (`asset+0x13 UpdateMeshSequence`, properties default 1):
  - `v5` = `working ? 1 : word[asset+0x10]` -> planned FeedbackSequenceType (`0x140d5716f..17a`).
  - Mesh sequence id `ebp`: from global `[0x1462da328] + (working ? 0xF7C : 0xEA4)` (`0x140d57191 B9 A4
    0E 00 00; 0x140d57196 BA 7C 0F 00 00; 0x140d5719e 0F 45 CA; 0x140d571a8 8B 2C 11`). If
    UpdateMeshSequence==0, keep `controller+0x24` (`0x140d571b1 8B 6E 24`). If the object has Shipyard
    (0x128), is not working and `[Shipyard+0x28]!=0` and `(f[[Shipyard+0x20][0]+0x18] -
    f[...+0x14]) / f[...+0x18] > 0`, use global id `[0x1462da328]+0xF84` (`0x140d571e7 8B AA 84 0F 00 00`).
  - If `(word[+0x2c]==v5 && dword[+0x24]==ebp && byte[+0x39]!=0)` return (no change).
  - Else lock `gs:[58]+0x1570`, set `byte[+0x39]=1` (`0x140d5721f C6 46 39 01`),
    `dword[+0x20]=0x140d57620()` (0..20), `word[+0x2c]=v5` (`0x140d5722b 66 44 89 76 2C`),
    `dword[+0x24]=ebp` (`0x140d57230 89 6E 24`), unlock.
- `0x140d57620` random: lock; `rng = q[0x1402667e0()+0x40]`; call `0x141fa9710(rng)`; result
  `(u32 [rng + i[rng]*4 + 8] * 21) >> 32` -> 0..20 (`0x140d5765e 8B 4C 87 08; 0x140d57662 48 6B C1 15;
  0x140d57666 48 C1 E8 20`).

**4. Apply tick `0x140ccd830` (holder vtable `0x14511a048` slot 4).** Iterates the holder's controller
vector `+0x28..+0x30`; for each with `byte[controller+0x39]!=0`: `dec dword[controller+0x20]`
(`0x140ccd8b6 FF 4B 20`), and when `<=0` (`0x140ccd8b9 83 7B 20 00; 0x140ccd8bd 7F 0C`) call
`0x140d57260(controller)` (`0x140ccd8c2 E8 99 99 08 00`) and clear `byte[+0x39]=0`
(`0x140ccd8c7 C6 43 39 00`). Thus a state change is delayed by a random 0..20 calls of this holder tick.
The tick period of the holder slot 4 caller was not resolved (UNKNOWN); if it is the fixed 100 ms game
tick it is 0..2.0 s (INFERRED).

**5. Apply `0x140d57260`.** `r15 = i16 word[+0x2c]` (planned type). If `dword[+0x28] != -2`
(OverrideSequence active): if `r15w != 0xFFFE` set `dword[+0x28] = r15d` (`0x140d572b9 44 89 7E 28`)
and return without changing the visible sequence (the override stays; its saved value becomes the
latest planned type). Else normal apply (`0x140d572c2`):
- `bl = byte[asset+0x1b]` StopOldSequenceWhenStartingNewOne (`0x140d572e5 80 78 1B 00`);
- if `i[+0x24] != 0` call `0x141069650(Mesh component vt3 0x152, i[+0x24], 1.0)` (`0x140d57319`);
- call `0x140d567f0(controller, r15w, bl)` (`0x140d57329`):
  - if `controller+0x30` (track) null return;
  - if `bl != 0` call `0x140ed5bd0` -> `0x14f66e120(track)` (reset track) (`0x140d56837 E8 94 F3 17 00`);
  - time = `[thread+0x1580] ? q[session+0x508]+0x64 : 0`;
  - `edx = i[[0x1462da328] + i16(type)*4 + 0x4E4]` (`0x140d5685d 8B 94 A8 E4 04 00 00`) and call
    `0x140d56890(controller, edx, time)` (`0x140d56867 E8 24 00 00 00`).
- iff `byte[controller+0x3a] != 0` (`0x140d57348 80 7E 3A 00`): for slot bx=1..15 call
  `0x14108b430(ModuleOwner vt3 0x123, i[+0x24], r15w, bx)` (`0x140d57362`); else one call with slot
  0xFFFF (`0x140d57380`, `0x140d57370 41 B9 FF FF FF FF`).
- work-area loop (`0x140d57385..0x140d57576`): finds objects of the building's work area through
  `0x140231d10` / `0x140232620` / `0x14026b970` / `0x140c21ee0`; for each: if it has Mesh (0x152) and
  `i[+0x24]!=0`, `0x141069650(Mesh, i[+0x24], 1.0)` (`0x140d574f8`); if it has FeedbackController
  (0x14B) and a track, call `0x140d56890(workAreaController, i[[0x1462da328] + r15*4 + 0x4E4], now+100)`
  (`0x140d57539..0x140d57564`); the area objects are resolved through the session/area lookup
  `0x140231d10`/`0x140232620`/`0x14026b970`/`0x140c21ee0` and `0x14088a570` (`0x140d57420..d5`).
- normal path clears `byte[+0x39]=0` (`0x140d5759b C6 46 39 00`).

**6. `0x140d56890(controller, feedbackSequenceID edx, time r8)` — the only real state starter:**
- requires track `+0x30` non-null, `byte[+0x38]` (IsFeedbackEnabled) non-null, and
  `q[track+0x40]` (the .fc FeedbackDefinition) non-null (`0x140d568a5..bd`);
- validates the type (`edi=edx`): allowed without list if `edi <= 7 && bit(0x91, edi)` — bits 0,4,7 =
  Default, Boosted, RiotSpecial02 (`0x140d568bf 83 FA 07; 0x140d568c4 BA 91 00 00 00; 0x140d568c9 0F A3
  FA; 0x140d568cc 72 24`); otherwise scans `dword[dword[track+0x40]+0x20..0x28]` for edi (ValidSequenceIDs
  vector of FeedbackDefinition);
- if accepted: `call [track.vtable+0x80](track, edx, time, 0)` (`0x140d568fa FF 90 80 00 00 00`),
  `dword[controller+0x18] = edi` (`0x140d56900 89 7E 18`), `qword[controller+0x10] = r8`
  (`0x140d56903 48 89 5E 10`).

**7. `0x14108b430(moduleOwner, meshSeqId edx, plannedType r8w, slot r9d)` — modules.** For each module
in the ModuleOwner vector: resolve object; read BuildingModule asset property 0x115 via `0x14200b790`
and compare word +0x14 with slot (unless slot == 0xFFFF) (`0x14108b52f 66 39 68 14`); skip if module
object itself has a working property (`0x140c0fe70` != 0); get module Mesh (0x152) and module
FeedbackController (0x14B): if controller exists call `0x140d57080(moduleController, plannedType==1)`
(`0x14108b584`); else if edx != 0 call `0x141069650(moduleMesh, edx, 1.0)` (`0x14108b599`). So a module
is "working" exactly when its owner's planned type is Work (1), and otherwise evaluates its own default.

**8. Mapping tables (data).** `FeedbackSequenceType` names `0x145123a00` = Default, Work,
LowProductivity, Cheer, Boosted, Riot, RiotSpecial01, RiotSpecial02, RiotSpecial03. properties.xml
`GlobalConfig/FeedbackSequenceIDs` fixes Work=1, LowProductivity=2, Cheer=3, Boosted=4, Riot=5,
RiotSpecial01=6, RiotSpecial02=7, RiotSpecial03=8; the runtime table is `[0x1462da328]+0x4E4+type*4`
(0..8). `[0x1462da328]+0xEA0` is the `SequenceIDs` (SequenceType -> CFG/Mesh SequenceID) table used by
`0x141543cd0`/`0x141600d90`; `+0xEA4` (not working), `+0xF7C` (working), `+0xF84` (Shipyard progress)
>
> **Job 209, clarified 2026-12-30:** `+0xF7C` is not one global sequence id: the table at `[0x1462da328]+0xEA0` is indexed by SequenceType **place** (`+0xEA0 + place*4`); `+0xF7C = +0xEA0 + 55*4` = `SequenceIDs[55]` = `work01` = 3000. Hunter/prey sequences: Hunter 11, Prey 12; death01 place 6, walk02 38, walk03 39, work01 55 (full answer "Job 209" in `docs/shared/fixes/animation-and-feedback.md`).
are global Mesh sequence IDs. In shipped properties the FeedbackSequenceIDs values equal the enum
indices 0..8.

**9. Who sets/overrides the state (all PROVEN call sites):**

| producer | action on controller |
|---|---|
| `IIncident::AddBuilding` `0x140aba110` (`0x140aba81d FF 90 E0 00 00 00 call [incident.vtable+0xE0]`, type 0..8) | `dword[+0x28] = dword[+0x18]` (`0x140aba853 8B 48 18; 0x140aba856 89 48 28`), then if track: `0x140d56890(controller, [FeedbackSequenceIDs+type*4], now+100)` (`0x140aba8a2 42 8B 94 B8 E4 04 00 00; 0x140aba8ad E8 DE BF 29 00`). Which incident subclass returns which type from slot +0xE0 is UNKNOWN (not enumerated). |
| `IIncident::RemoveBuilding` `0x140abb310` | if incident slot +0xE0 <= 8 and controller exists (0x14B), call `0x140d56920(controller)` (`0x140abb85d E8 BE B0 29 00`). |
| `0x140d56920(controller)` (called from RemoveBuilding, `0x140de4fe0`, `0x140de5640`) | if `dword[+0x28] != -2`: `0x140d56890(controller, dword[+0x28], now+100)` (`0x140d5697a E8 11 FF FF FF`), then `dword[+0x28] = -2` (`0x140d5697f C7 47 28 FE FF FF FF`). This restores the pre-override state. |
| `CActionStartObjectSequence` reader `0x141543f90` (fields SetMeshSequence +0x40, startSequence +0x42 via `0x141bd4cd0`, SetLocalFeedbackSequence +0x44, StartLocalFeedbackSequence +0x46 via `0x141bd4eb0`, OverwriteLocalFeedback +0x48), vtable slot 7 (table base `0x1451afd60`) is OnExecute `0x141543cd0` -> per-object lambda vtable `0x145179ab0` slot 2 `0x14154ba60` | `0x14154ba7f..8c`: if SetMeshSequence call `0x140c19600(object, i[SequenceIDs+startSequence*4+0xEA0])`. If SetLocalFeedbackSequence and controller exists: `0x14154ba98 FF 50 60`; if OverwriteLocalFeedback (`0x14154bac7 FF 92 80 00 00 00`): `dword[+0x28]=dword[+0x18]` (`0x14154bae2 89 4F 28`), stop track (`0x14154bb0e`), `0x140d56890(controller, [FeedbackSequenceIDs+type*4], now+100)` (`0x14154bb34 8B 94 A8 E4 04 00 00; 0x14154bb3e E8 ...`); else `0x140d567f0(controller, type, 1)` (`0x14154bb56 E8 95 AC 80 FF`). Shipped assets.xml: 22 actions with SetLocalFeedbackSequence 1, 15 StartLocalFeedbackSequence (Work 8, Cheer 6, LowProductivity 1), on Quest/Trigger actions (e.g. asset 118769 BullCeremony3_Photo). |
| console command/Python binding `startFeedbackSequence` `0x141600d90` (string `startFeedbackSequence` 0x145095d60; used in console command table 0x140361240 and Python binding 0x141616900 / 0x1415ec380) | hashes name -> object (`0x14088a570`), gets controller 0x14B, `0x140d56890(controller, arg2, now+100)` (`0x141600ee1`). |
| repair crane `0x140d99790` / `0x140d99630` | `0x140d57080(controller, 1)` while a target exists (`0x140d99a60`), `0x140d57080(controller, 0)` when lost (`0x140d99781`). |
| `0x141878900` (called from `0x141878660`/`0x141878850`) | looks up object by GUID, controller 0x14B, calls `0x140d567f0(controller, 1, 1)` (Work). |
| `0x141511cd0` (record handler from queue `0x1402aa9b0`) | looks up object, sets Attackable hitpoints via `0x140cf2d00(...,1)` (`0x141511eed`), then `0x140d567f0(controller, 1, 0)` (Work) (`0x141511f14`). |
| item socket / CultureUpgrade `0x1402edc00` -> `0x1402edd00` (called from ItemSocketContainer `0x1402ec380` AddItem and others) | type = u8(arg3); if valid/ValidSequenceIDs: `0x140d567f0(controller, type, 1)` (`0x1402edec4`); sets `controller+0x1c = i[CultureUpgrade(0x333)+0x14]` (`0x1402eded1`), copies forced variation to `track+0x50` (`0x1402edefc..f00`). |
| scripted object state machine `0x140de6d50` (state 7, strings `quest_spawn_0`, `Mr_King_0`) | `dword[+0x28]=dword[+0x18]`, resets track, `0x140d56890(controller, i[[0x1462da328]+0x4EC], now+100)` (FeedbackSequenceIDs[2] = LowProductivity), sets state 8 and 240000 ms timer (`0x140de7d6a..7d7c`). |
| controller event handler slot 1 `0x140d558a0(controller, u16 arg2)` | 0 -> `0x140d56500(c,1)` create track+start; 1 -> `0x140d56500(c,0)` create; 2 -> no-op; 3 -> `dword[+0x28]=-2`, delete track, `0x140d56500(c,1)`, `byte[+0x39]=1`, `dword[+0x20]=0x140d57620()` (`0x140d558d8..904`); 4 -> delete track; 5 -> if definition exists: create/respawn actors (`0x140ed4ee0`/`0x140ed4ab0`) and restart `CurrentSequence` on track (`0x140d559c7..d2` and 0x140d55a0a/55a4e); 6 -> if track and vt9(time) == 0, restart CurrentSequence (check ValidSequenceIDs mask) on track and set +0x18/+0x10 (`0x140d55b15..bd6`). Event id names UNKNOWN. |
| controller message handler slot 4 `0x140d55f30(controller, msg*)` | if `msg+0x10 == 8`: sets `+0x10 = now+100` (`0x140d55f9a 48 89 41 10`), picks default FeedbackSequenceID if +0x18==-1, starts it on track (`track.vtable+0x80`, `0x140d56071 FF 90 80 00 00 00`) without storing +0x18. If `msg+0x10 == 7` and (`msg+0xC==0` or `msg+8 < 0x1D`) and `dword[host+8] == 0x10A2 (4258)` (`0x140d55fef 81 78 08 A2 10 00 00`): sets `+0x18 = FeedbackSequenceIDs[asset+0x10]` (`0x140d56022 44 89 77 18`) and starts on track; then sets track+0x50 forced variation (controller+0x1c else asset+0x1c). Message kinds 7/8 and object type 4258 names UNKNOWN. |

**10. Answer to "what determines an object as working":** for ordinary buildings, the controller re-evaluates
on state notifications (`0x140d55c10`, building ticks calling `0x140d569a0`, `0x140d52cc0`, `0x14088c330`,
`0x140c16d20`); the state is Work (type 1) iff the working property object returned by `0x140c0fe70`
has float `+0x1F4 > 0`, otherwise the asset's `DefaultFeedbackSequence` (properties default `Default`).
Shipyard/WorkforceConnector objects take the `0x140d569a0` enabled/disabled path with the same
`0x140d57080`; a work-area owner applies its type to the area object's controller; modules take
"working" = parent planned type is Work; repair cranes pass 1 while repairing. The selected type is
accepted only if the .fc's ValidSequenceIDs allows it or it is one of Default/Boosted/RiotSpecial02
(0x91). A change is recorded as planned type + planned Mesh sequence id and applied after a random
0..20-tick delay. Incidents, quest ActionStartObjectSequence, console `startFeedbackSequence` and a few
scripted/object handlers can force any FeedbackSequenceType (including Riot/LowProductivity/Cheer) and,
except the two `0x140d567f0` callers without OverwriteLocalFeedback, save the previous state in
`OverrideSequence` so that `0x140d56920` restores it. Normal production buildings have no path to
LowProductivity/Cheer/Boosted/Riot found in the exe other than those overrides/action/incident handlers.

### 19.4 Night behavior of actors (Anno 1800)

- Enum tables: building `NightBehavior` (`0x1452d0f30`, 3 names) = 0 HideAll, 1 HideRand, 2 HideNone;
  actor `UnitNightBehavior` (`0x1452d1df8`, reader 0x1421a0c20 checks indices 0..3) = 0 Default,
  1 OnlyShowAtNight, 2 OnlyShowAtDay, 3 AlwaysShow (a 4th entry `Water` at index 4 is not read by
  0x1421a0c20). Reader `0x1421a0c20` reads `DayNightReaction/UnitNightBehavior` string into word +0x10
  of that asset property (`0x1421a0d7c w[arg1+0x10]=v1`). Data: assets.xml UnitNightBehavior 22
  (OnlyShowAtDay 18, AlwaysShow 4), templates Bird/Fish/LandAnimal AlwaysShow, properties.xml default
  Default; building NightBehavior counts in 19.1.
- Tick `0x140d55c80` (controller vtable slot 13, runs in the 100 ms game tick): if `byte[+0x3b]==0`, it
  checks the game clock `[0x1462bc248]` (`0x140d55c8f 48 8B 0D B2 65 56 05`) and runs only when
  `(13 * i[host+0x28] + tickNumber(0x140724180)) % 7 == 0` (`0x140d55cac 45 6B DA 0D; 0x140d55cb0 44 03
  D8; 0x140d55cca 44 3B D8; 0x140d55ccd 0F 85 ... jne`), else returns; once all gates pass it sets
  `byte[+0x3b]=1` (`0x140d55e64 41 C6 46 3B 01`). Gates: track `+0x30` non-null, `byte[+0x38]`
  enabled, `0x140c1d040(host) != 0`, distance test `0x140d560a0` returns true (factor written to
  [rsp+70h], same function that feeds the distance fade in `feedback-actors-timing.md` §17).
- Then reads building NightBehavior = `word[asset+0x16]` (`0x140d55d50 0F B7 70 16`) and calls
  `0x140ed4fb0(track, time=now+100 or 0, arg3, nightBehavior, distanceFactor)` (`0x140d55da4 E8 07 F2 17
  00`; note `0x140d55d94 F3 0F 11 74 24 20` passes the thinning factor as 5th stack arg).
- `0x140ed4fb0(track=controller+0x30, time, arg3, buildingNightBehavior, distanceFactor)`: loops
  per-actor tracks in `[track+0x28..+0x30]` (`0x140ed4fcc/4fd4`); for each `rbx=q[r14]`:
  - `call 0x144033e10(rbx, time, arg3)` = `rdlf::CFeedbackTrack::TickFeedback`
    (`0x140ed503a E8 D1 ED 15 03`), result al (r12b).
  - skip night block if `q[rbx+0x20]==0` (actor graphic host), `q[rbx+0x38]==0` (FeedbackConfig),
    `byte[[rbx+0x38]+0xB8] & 4` (config IsAlwaysVisibleActor) (`0x140ed505d 41 F6 87 B8 00 00 00 04`)
    or TickFeedback returned 0 (`0x140ed506b 84 C0`).
  - building behaviour: `bp = u16(buildingNightBehavior)`; if 0 -> bl=1; if 1 -> sil=1; else both 0
    (`0x140ed5075..5089`).
  - actor own behaviour: `rdi = [rbx+0x20]`; `call [rdi.vtable+0xE0]` (`0x140ed5091 FF 90 E0 00 00 00`);
    ax==0 (Default) keeps building bl/sil; ax==1 -> bpl=1, bl=1; ax==2 -> bl=1, bpl=0; any other
    (>=3 AlwaysShow/Water) clears bl/sil and uses always-visible (`0x140ed5097..50d5`). The returned
    enum is the UnitNightBehavior table above (link to asset reader 0x1421a0c20 INFERRED; dispatch
    PROVEN).
  - day/least: `xmm2 = f[[0x1462d6e38]-8+0x40]` (`0x140ed50bc..50ef`), `xmm3 =
    f[[0x1408f4ee0()+0x38]+0x624B4]` (`0x140ed50f4..50f8`). If bl!=0: `xmm2 = day+day`, `xmm3 = 0`
    (`0x140ed5102..510e`).
  - lot: magic multiply `0x140ed5111 48 B8 8B 7C D6 0D A6 C8 67 DD` / `mul rax,rdi` / `rdx >>= 5` /
    `imul rax,rdx,0x25` / `sub rcx,rax` -> `lot = (u64(actorHostPtr) % 37) * 0.0270270277f` (constant
    0x14550d4f8; `0x140ed5151 mulss xmm1,xmm8`). Visible/out condition `dl = seta(least + (1-least)*day
    > lot)` (`0x140ed514d..5165`):
    `0x140ed514d 41 0F 28 C1` (1.0), `0x140ed5151 F3 41 0F 59 C8` (*lot), `0x140ed5156 F3 0F 5C C3`
    (1-least), `0x140ed515a F3 0F 59 C2` (*day), `0x140ed515e F3 0F 58 C3` (+least), `0x140ed5162 0F 2F
    C1`, `0x140ed5165 0F 97 C2`.
  - opacity: `r8b = byte[rdi+0x24]`; direction `cl = dl ^ 1`; if bpl==0 use `dl` instead
    (`0x140ed5178..517b cmove ecx,eax`); if cl!=0 add 15 (cap 255) (`0x140ed5182 41 8D 48 0F`), else
    subtract 15 (floor 0) (`0x140ed5197 41 8D 40 F1`); if changed store `[rdi+0x24]` and call
    `[rdi.vtable+0x60]` (`0x140ed51bb FF 50 60`).
  - distance/fade block (same as §17): `r9b = (config+0xB8>>2)&1`, local float 1.0, xmm1=distanceFactor,
    `call [rdi.vtable+0xC8]` (`0x140ed51f2 FF 90 C8 00 00 00`); only if TickFeedback returned non-zero
    (`0x140ed51fd 45 84 E4`): compare the returned share against double 0.8 (0x14550d9d8): <0.8
    subtract 30 (floor 0), else add 30 (cap 255) (`0x140ed5202..5238`); call `[rdi.vtable+0xD8]`
    (`0x140ed5246 FF 90 D8 00 00 00`) with final opacity. §17 has the distance/thinning rule and the
    "cannot be seen cannot be heard" gate (0x140d55e08 etc.).
- Rule summary (per actor, per 100 ms tick, `lot = (u64(actorHost) % 37)/37`, D = f[[0x1462d6e38]-8+0x40],
  L = f[[0x1408f4ee0()+0x38]+0x624B4]):

| actor UnitNightBehavior | building HideAll (0) | building HideRand (1) | building HideNone (2) |
|---|---|---|---|
| Default (0) | visible while `2*D > lot` (L=0, day doubled) | visible while `L + (1-L)*D > lot` | always visible |
| OnlyShowAtNight (1) | own rule overrides building: visible while NOT(`2*D > lot`) (L=0, day doubled, inverted) | same | same |
| OnlyShowAtDay (2) | own rule overrides building: visible while `2*D > lot` | same | same |
| AlwaysShow (3+) | always visible | always visible | always visible |

  Opacity moves 15/255 per tick toward the state (0..255). `OnlyShowAtNight` overrides the building
  through bpl=1 (direction inverted) with L=0 and doubled D; `OnlyShowAtDay` sets bl=1 (doubled D,
  L=0); both ignore building HideNone/HideRand/HideAll decisions. (Values 0/1/2/3+ branch addresses
  0x140ed5075..0x140ed50d5 PROVEN.)

### 19.5 Checked with / viewer consequences / left over

- Checked against shipped settings: `FeedbackController` defaults and overrides (19.1), `FeedbackSequenceIDs`
  (9 states), assets.xml/templates.xml/properties.xml counts above; island document
  `FeedbackController/{CurrentSequence,OverrideSequence,SequenceStartTime}` on 5,403 objects matches
  serializer 0x140d55e90 tags (grounded in §19.2).
- Viewer consequence (for the Claude chats): `feedback_state_1800.py`'s "object always works" is not the
  engine: the engine picks Work only while the working property float +0x1F4 > 0 (or shipyard/workforce
  connector enabled, module parent type Work, repair crane active), else the asset's
  DefaultFeedbackSequence; it applies only after 0..20 holder ticks; a disable gate
  (residence/attack/pausable/shipyard queue/workforce/attack&war switches) can suppress feedback; and
  incidents/actions/console can override with `OverrideSequence`. `UseMeshRenderFlags`/`PauseMeshSequence`
  branches differ. Night rule in `night_people.py` matches the enum/table semantics above (HideAll/HideRand/
  HideNone, OnlyShowAtDay/Night/AlwaysShow), with the viewer substituting a stable random lot for the
  engine's pointer % 37 and holding distance fade separately.
- Left over (UNKNOWN): event names for slot 1 ids 0..6 and slot 4 message kinds 7/8 / object type 4258
  (0x10A2); incident subclasses' vt+0xE0 values (mapping to Riot etc.) not enumerated; caller period of
  holder tick 0x140ccd830 (0..20 -> milliseconds INFERRED); producer of float +0x1F4 on Factory7/
  Powerplant/Monument/HeatProvider/BuffFactory; PauseMeshSequence branch internals 0x141c59670 /
  0x141c605c0; exact cleanup context of 0x140de4fe0/0x140de5640 and script owner of 0x140de6d50; per-class
  actor vtable +0xE0 implementation (value link INFERRED from reader 0x1421a0c20); purpose of the
  duplicated `IsFeedbackEnabled` tag for +0x3a.

### 19.6 Checked by the people chat (2026-12-27)

Read again in the installed exe: `0x140d56f70`, `0x140d57080`, `0x140d57620`, `0x140ccd830`, `0x140d56890`, `0x140d56500` (its end), `0x140ed4fb0`.
Not read again: the disable gate 19.3 (1), the modules, the list of producers 19.3 (9), the serializer.

- **HOLDS:** Work only while the number at `+0x1F4` is above 0 (`0x140d57058` `F3 0F 10 88 F4 01 00 00`, `0x140d57066` `0F 97 C2`), else the
  DefaultFeedbackSequence (`0x140d57178` `75 05 | 44 0F B7 70 10`); a change waits 0 to 20 ticks; Default, Boosted and RiotSpecial02 need no
  line in the .fc (`0x140d568c4` `BA 91 00 00 00 | 0F A3 FA`); the table of 19.4 for the night, 15 of 255 for each tick.
- **Nothing wrong found.** `PauseMeshSequence` is set for one asset only, 1010313 (flour mill).
- **What follows for our files:** nothing to build. `assets.rs` (`state`) shows Work for all that can work, which is the viewer's choice, as it has
  no economy; the accepted states and the night (`night.rs`) are this rule already. The wait of 0 to 20 ticks has no use here: no state changes by itself.

## 20. FeedbackManager (RTTI `RES`, job 25, 2026-12-27): class, the global feedback asset and where its numbers are used — PROVEN / INFERRED / UNKNOWN

Build: installed `Anno1800.exe` 430,808,600 B, 2026-11-26 20:39:47, SHA-256
`C323FD6BE31BEF2CFD30A80CC6585818BA01E99799DC48E47862AB5A150DA1E7` (same as §19). All addresses are from this
build. This section replaces the old lead bullet "FeedbackParametersGlobal: UnitScaleFactor 0.5 (reader 0x142212cb0)...":
those four addresses are not readers in this build (`0x142212cb0` is the `lea rdx,[0x1452da108] "UnitScaleFactor"`
instruction inside reader `0x142212c30`). The reader is `0x142212c30`; the real offsets and consumers are below.

### 20.1 Class, manager factory, session pointer, vtable

- **Class/RTTI.** `0x1408f4b50` is the constructor (445 B, object size `0xF8` = 248 B). It stores the manager name
  "FeedbackManager" (`0x1450e11b0`, length 15) at `+0x08`/`+0x10` (`0x1408f4b72 48 8D 05 37 C6 7E 04 lea rax,[0x1450e11b0]`;
  `0x1408f4b79 48 89 41 08`). Its vtable is **`0x1450e89d8`** (`0x1408f4ba1 48 8D 05 30 3E 7F 04 lea rax,[0x1450e89d8]`;
  `0x1408f4ba8 48 89 01`). The RTTI name is **`RES`**: vtable-8 `0x1450e89d0` -> COL `0x1455b97b0` -> type descriptor
  `0x14603d6c8` -> name `0x14603d6d8` bytes `2E 3F 41 56 52 45 53 00` (`".?AVRES"`).
- **Factory, not a session constructor.** `0x1402a4d80` (13,156 B) is the **manager factory**: `cmp eax,99h` at
  `0x1402a4d9d`, then a 154-way switch over `i16(kind)` (0..153) that allocates and constructs one manager and returns
  it. Its address sits in a data table at `0x1450742b0`; no direct caller was found (**INFERRED**: called through a
  manager-creator pointer; the job line's "session constructor 0x1402a4d80" is this factory). Kind **115 (0x73)** is
  FeedbackManager: `0x1402a50ec B9 F8 00 00 00 mov ecx,0F8h`; `0x1402a50f1 E8 72 08 13 04 call 0x1443d5968`;
  `0x1402a5100 E8 4B FA 64 00 call 0x1408f4b50`. The kind id is returned by vtable slot 36 (`0x1450e89d8+0x120 =
  0x1450e8af8` holds `0x1408fcc10`, bytes `B8 73 00 00 00 C3` = return 115).
- **Sub-objects made by the constructor:**
  - `+0x38`: a **`0x6D128`-byte (446,760 B) street-life / traffic unit manager**, ctor `0x140ee0450`
    (`0x1408f4bf5 B9 28 D1 06 00 mov ecx,6D128h`; call at `0x1408f4bfa`;
    `0x1408f4c0d 48 89 43 38 mov [rbx+38h],rax`), vtable `0x145133fc0`. Every FeedbackParametersGlobal number is
    loaded into this object.
  - `+0x40`: a `0xC8`-byte helper object, vtable `0x145133f48`, back-pointer at `+0xC0` to the manager, fields set
    by `0x1408f4c16..0x1408f4ce0` (stored `0x1408f4ce0 48 89 4B 40`).
  - manager defaults: `+0x00` vtable, `+0x08` name ptr, `+0x10` len 15, `+0x18` byte 0, `+0x20` ptr 0, `+0x28` byte 0,
    `+0x30` ptr 0, `+0x48/+0x50/+0x58` 0, embedded block `+0x60..+0xa0` (byte `+0xa0` = 0), `+0xa8` qword 0, `+0xb0`
    byte 0, `+0xb8` word 0, `+0xc0` qword `0x181300`, `+0xc8` int 0, `+0xca` word 0, `+0xcc/+0xd8/+0xe0/+0xe8`
    qword 0, `+0xf0` byte 0.
- **Vtable `0x1450e89d8` (52 slots; all others `0x14004ee00`):** 0 dtor `0x1408f4d10`; 1 `0x1408f4f40`
  (registers session callbacks `0x1402c36b0`/`0x140946c20`/`0x1402c3850` with `0x1462c1b50`/`0x1462c1c50`/
  `0x1462c13a0`, passing `0x1408f6cb0`); 3 `0x1408f5050`; 14 `0x1408f5620` (reads InputManager/session flags
  `+0xb9`, `+0xc0`, updates the `+0x40` helper); 15 `0x1408f59f0` (resets the `+0x40` helper to -100 / 1.0 / 0);
  23 **`0x1408f6b20`** (initialises the unit manager and loads asset 2002022, §20.3); 26 `0x1408f7010` (reload:
  deletes `+0x38`, allocates a new `0x6D128` via `0x140ee0450`, calls `0x1408f6b20`, then `0x1408fa9f0`);
  36 `0x1408fcc10` (returns 115); 37 `0x1408f70d0` (debug overlay: "Behaviours" `0x1450e1128`, "Debug Commands"
  `0x1450dc6c8`, "KillAllUnits" `0x1450e12c0`, "Reload Feedback Desc" `0x1450e12e8`, "Increase Inhabitants (x2)"
  `0x1450e1300`, "(+) TestUnit" `0x1450e1278`, "Test Tractor Path" `0x1450e1298`, FF debug switches); 45
  `0x1408fa2d0` (sets inactivity time `+0xa8` from unit manager `+0x624e0` and flag `+0xb0` = 1); 48 `0x1408f52e0`
  (tick: gates `+0x28`/`+0xb0`/`+0xa8`, calls `0x1408fa350` and `0x1408f5ae0`); 49 `0x1408f5540`; 51 `0x1415a1f30`.
- **Session pointer (no static global).** Two identical getters: **`0x1408f4ee0`** (212 direct callers) and
  **`0x1408fcc20`** (33 direct callers). Body of both: `gs:[0x58]` thread block; `session = q[thread[0]+0x1580]`
  (`0x1408f4ee6 65 48 8B 04 25 58 00 00 00`; `0x1408f4eef BB 80 15 00 00`); rejects null session and a session
  failing its vt3 / `0x1400d22b0(session, 1, 13)` test; returns **`q[session+0x3d0]`**
  (`0x1408f4f28 48 8B 83 D0 03 00 00`; the twin has it at `0x1408fcc68`). `0x38 + 115*8 = 0x3D0`, i.e. the session
  keeps manager pointers in an array at `+0x38` indexed by kind (**INFERRED**: slot layout; the `+0x3d0` offset is
  **PROVEN**).

### 20.2 Asset 2002022 "FeedbackParametersGlobal": property 389, reader `0x142212c30`, values

- Asset **2002022** "FeedbackParametersGlobal" (Template `FeedbackParametersGlobal`, assets.xml line 696911, assetspc.xml
  the same) is property **389 (0x185)**: property table slot `0x145f0a110 + 8*389 = 0x145f0ad38` holds name pointer
  `0x1452adc38` ("FeedbackParametersGlobal"). Getter **`0x142012790`** (253 B) asks the entity's property container
  `0x14209ef50(entity+8, ..., &389)` and returns the settings struct. Asset 2002022 is taken in 13 functions (15
  call sites): `0x1408f5ae0`, `0x1408f6b20`, `0x1408f6cb0`, `0x140ed9390`, `0x140edcf00`, `0x140eea260`,
  `0x1418692e0`, `0x141869780`, `0x141888370` (3 takes), `0x1418897d0`, `0x14188a640`, `0x14188a7a0`, `0x14188a850`;
  all call `0x142012790`. The 14th caller of `0x142012790` (3 calls) is the inheritance helper `0x1582d78d0` (18 calls
  in all). A second reader, `0x142212420` (used at
  `0x141ff6170` in `0x141ff4d70`), reads only container-value overrides for ClippingInfos / InteractionInfos /
  MemoryLimitsConfig / TrainParameters / UnitCountFactorByQualitySetting; it does not read the first four fields.
- **Reader `0x142212c30`** (2,965 B, table entry `0x1452da358`). Fields written into the settings struct (arg1 = `rbx`):

| off | type | tag (string addr) | default (properties.xml DefaultValues, line 4656) | asset 2002022 (assets.xml line 696914) | reader instruction |
|---|---|---|---|---|---|
| `+0x10` | i32 | `SoundFadeOutDuration` `0x1452da0c0` | 1000 | inherits 1000 | `0x142212c81` call `0x140090840` (`lea r8,[rbx+10h]` at `0x142212c73`) |
| `+0x14` | i32 | `TrafficSoundEmitterCount` `0x1452da0d8` | 10 | inherits 10 | `0x142212c94` call `0x140090840` |
| `+0x18` | f32 | `FeedbackLeaning` `0x1452da0f8` | 1 | inherits 1 (asset silent) | `0x142212ca7` call `0x140090960` (`48 8D 05 54 74 0C 03` at `0x142212c9d`) |
| `+0x1c` | f32 | `UnitScaleFactor` `0x1452da108` | not in DefaultValues | **0.5** | `0x142212cba` call `0x140090960` |
| `+0x20` | ClippingInfos[4] × 0x2c | `ClippingInfos` `0x1452d9d10` | see table | see table | outer loop `0x142212ce8..` (`imul rax,rcx,2Ch` `0x142212cf0`; kind table `0x1452d23c0`) |
| `+0xd0` | InteractionInfos[23] × 0x20 | `InteractionInfos` `0x1452d9d20` | entries default empty; container default `ApproachInDummyDirection 1` (properties.xml line 4371) | entries 7..22 set (below) | loop `0x142212e06..`; entry names table `0x1452d2050`; sub-reader `0x142211ef0` |
| `+0x3b0` | f32 | `UnscaledDistanceFirstToSecond` `0x1452d9db8` | 1 | 2 | `0x142212f94` call `0x140090960` |
| `+0x3b4` | f32 | `UnscaledDistanceTrailerToTrailer` `0x1452d9dd8` | 1 | 2 | `0x142212faa` call `0x140090960` |
| `+0x3b8` | vector<f32> (24 B) | `UnitCountFactorByQualitySetting` `0x1452d9d48` | empty | 0.3, 0.6, 1, 1.2, 1.5 | loop `0x142212fe0..0x14221353e` (`0x1422132??` `UnitCountFactor` `0x1452d9e00`) |
| `+0x3d0` | MemoryLimitsConfig[5] × 0x18 | `MemoryLimitsConfig` `0x1452d9d68` | template.xml: `NoLimit {Limit -1, DespawnUnitsOnLimitPercent -1}` | below | loop `0x142213560..0x142213618`; sub-reader `0x142212160` |
| `+0x448` | bool | `UseMemoryLimits` `0x1452da118` | 0 (`r9d=0` in `0x140077d90`) | 1 | `0x142213691` call `0x140077d90` |
| `+0x44c` | i32 | `MaxUnitSpawnPerAreaPerTick` `0x1452da128` | not in DefaultValues | 75 | `0x1422136a7` call `0x140090840` (`lea r8,[r15+44Ch]` `0x142213696`) |
| `+0x450` | i64 | `DeleteInactiveSessionUnitsAfter` `0x1452da148` | not in DefaultValues | 60000 | `0x1422136bd` call `0x140090ab0` |
| `+0x458` | f32 | `TargetUnitCountFactor_OutOfFrustum` `0x1452da098` | not in DefaultValues | 1 | `0x1422136d3` call `0x140090960` |

- **ClippingInfos layout** (sub-readers `0x142211d80` copy of the default struct, `0x1582d59c0` read of the tags):
  each kind is 44 bytes (`0x2c`): `+0` f32 `FadeRange` (`0x1582d59df` call `0x140090960`), then five levels at
  `+4 + level*8` (min, `ClipDistanceMin` `0x1452d9bb8`, `0x1582d5a88`) and `+8 + level*8` (max, `ClipDistanceMax`
  `0x1452d9bc8`, `0x1582d5a9b`). Level order 0..4 = **Low, Medium, High, VeryHigh, UltraHigh** (table `0x1450ec5c8`
  -> strings `0x145054de8`, `0x145054de0`, `0x145054dfc`, `0x145054df0`, `0x145054e10`); kind order 0..3 =
  **SmallAnimal, Person, Vehicle, HugeVehicle** (table `0x1452d23c0` -> `0x1452ce330`, `0x1452ce33c`, `0x1451ebff0`,
  `0x1452ce348`). Values (min/max; "d" = properties.xml default, "a" = asset 2002022 override; absent tag keeps the
  default and an omitted level keeps every default number):

| kind | FadeRange | Low | Medium | High | VeryHigh | UltraHigh |
|---|---|---|---|---|---|---|
| SmallAnimal | a 2 | a 15/20 | a 15/20 | a 25/30 | a 25/30 | a 25/30 |
| Person | d 10, a 3 | d 30/40 | d 30/55, a max 40 -> 30/40 | a 50/60 | a 80/90 | a 100/110 |
| Vehicle | d 20, a 10 | d 70/90, a 45/55 | d 70/120, a max 80 -> 70/80 | d 90/160, a 100/130 | d 100/180, a 110/140 | d 110/200, a 120/150 |
| HugeVehicle | d 40 | d 130/130 | d 200/200 | d 400/400 | d 450/450 | d 500/500 |

- **InteractionInfos layout:** 23 entries × 32 bytes at `+0xd0` (names table `0x1452d2050`, index 0..22): `0 Listen,
  1 Greet, 2 Talk, 3 Protest, 4 Cheer, 5 MobJoining, 6 DangerAvoiding, 7 DummyTalk, 8 DummyTrade, 9 DummyVanish,
  10 DummyLayDown, 11 DummyFish, 12 DummyPray, 13 DummyCelebrate, 14 DummyReact, 15 DummySit,
  16 DummyWorkHammerWall, 17 DummyWorkHammerFloor, 18 DummyWorkShovel, 19 DummyWorkThink, 20 DummyWorkHands,
  21 DummyIdle_Vehicle, 22 DummyDrink_Vehicle`. Entry fields (reader `0x142211ef0`): `+0` `DummyIdentifier`
  (string token via `0x1420a1410`, copied by `0x140a75a30`), `+8` i64 `DummyInteractionDurationMin` (`0x140090ab0`),
  `+0x10` i64 `DummyInteractionDurationMax`, `+0x18` bool `DummyFadeOutInteraction` (default 0), `+0x19` bool
  `ApproachInDummyDirection` (reader default 0; properties DefaultContainerValues sets 1). Asset 2002022 sets entries
  7..22: DummyTalk `talk` 4000-7000; DummyTrade `trade` 8000-13000; DummyVanish `vanish` 1000-1000, fadeOut=1;
  DummyLayDown `layDown` 10000-20000; DummyFish `fish` 8400-8400; DummyPray `pray` 7800-7800; DummyCelebrate
  `celebrate` 12000-20000; DummyReact `react` 5000-10000; DummySit `sit` 10000-25000, ApproachInDummyDirection=0;
  DummyWorkHammerWall `workWall` 5000-10000; DummyWorkHammerFloor `workFloor` 5000-10000; DummyWorkShovel `workShovel`
  5000-10000; DummyWorkThink `workThink` 8000-12000; DummyWorkHands `workHands` 7000-9000; DummyIdle_Vehicle
  `idle_vehicle` 5000-15000; DummyDrink_Vehicle `drink_vehicle` 5000-15000.
- **MemoryLimitsConfig layout** (`0x142212160`): 5 entries × 24 bytes at `+0x3d0` in table order `0x1450e8b78`:
  0 NoLimit, 1 Tourists, 2 Productions, 3 Inhabitants, 4 Vehicles. Entry: `+0` i32 `Limit` (`0x1450e16c4`), `+4`
  u16 `Category` (string-to-index over 4 names `0x1452d2268`: 0 Session, 1 Area, 2 SpawnGroup, 3 SpawnGroupInstance),
  `+8` i32 `DespawnUnitsOnLimitPercent` (`0x1452d9e10`), `+0xc` i32 `DespawnFactor` (`0x1452d9e30`), `+0x10` i32
  `KeepUnitsCount` (`0x1452d9cf0`), `+0x14` i32 `SpawnFactor` (`0x1452d9d00`). Shipped: NoLimit Limit -1,
  DespawnUnitsOnLimitPercent -1 (template), SpawnFactor 1; Tourists 40 / SpawnGroupInstance / (despawn pct absent) /
  DespawnFactor 1 / KeepUnitsCount -1 / SpawnFactor 1; Productions 2000 / (category absent) / 75 / 5 / -1 / 3;
  Inhabitants 2750 / - / 75 / 5 / -1 / 3; Vehicles 750 / - / 80 / 2 / -1 / 2.

### 20.3 How the manager loads asset 2002022 (slot 23 `0x1408f6b20`)

`0x1408f6b20` (400 B): if `q[arg1+0x38]` (unit manager) is non-null it fetches asset 2002022 through
`q[0x1462da330].vt3(..., 2002022)` (`0x1408f6b51`) and calls `0x142012790` (`0x1408f6b60`); when null or missing it
jumps to cleanup of the manager's `+0x60` block (`b[arg1+0xa0]`). With the settings pointer `r2`:
- calls **`0x140ee8150(unitManager, r2)`** at `0x1408f6be8`: `+0x1c` (UnitScaleFactor) -> unitManager `+0x624b8`
  (`0x140ee816e F3 0F 10 4A 1C`; `0x140ee8173 F3 0F 11 89 B8 24 06 00`), `+0x3b4` * scale -> `+0x624ac`,
  `+0x3b0` * scale -> `+0x624a8` (`0x140ee817e..0x140ee8196`), copies the `+0x3b8..+0x3c8` vector to
  `+0x624c0..+0x624c8` (`0x140ee819e..`), then calls `0x140ee80c0(unitManager, r2)` at `0x140ee828f`; `0x140ee80c0`
  is a 5-byte `jmp 0x14f677d10` (`0x140ee80c0 E9 4B FC 78 0E`) into the protected ClippingInfos copy (§20.4a).
- writes `+0x448` (UseMemoryLimits) to byte `unitManager+0x624d8` (`0x1408f6bff 41 0F B6 8E 48 04 00 00 movzx
  ecx,byte [r14+448h]`; `0x1408f6c07 88 8B D8 24 06 00 mov [rbx+624D8h],cl`) and `+0x450`
  (DeleteInactiveSessionUnitsAfter) to qword `unitManager+0x624e0` (`0x1408f6c0d 49 8B 8E 50 04 00 00 mov
  rcx,[r14+450h]`; `0x1408f6c14 48 89 8B E0 24 06 00 mov [rbx+624E0h],rcx`).
- calls the unit manager's init parts with the region settings `r8`: `0x140ee1610`, `0x140ee20d0`,
  `0x140ee2e30(t1,r8)`, `0x140ee33f0(t1,r8)`, `0x140ee24b0(t1)`, `0x140ee8310(t1)`, `0x140ee7430(t1)`,
  `0x140ee43a0(t1,r8,w[r6+0x18])`, `0x140ee86b0(t1,r8)`, `0x140ee8c50(t1,r8)` (`0x1408f6c21..0x1408f6c7d`).
- Slot 26 `0x1408f7010` calls the same `0x1408f6b20` after recreating the unit manager. The callbacks registered in
  slot 1 (`0x1408f4f40`) and used by slot 3 (`0x1408f5050`) are `0x1408f6cb0`: it fetches asset 2002022, calls
  `0x142012790`, and tail-jumps to `0x140ee80c0` -> `0x14f677d10(unitManager, settings)` (`0x1408f6ce4 E9 D7 13 5F 00`)
  to re-copy ClippingInfos when the quality level changes.

### 20.4 Where the numbers are used

**(a) ClippingInfos -> distance disappear and fade.** `0x14f677d10` (starts `0x14f676e5c`, protected/scrambled body:
the copy loop cannot be read; **wall**) is called only through `0x140ee80c0` (from `0x1408f6cb0` tail and
`0x140ee8150`). Consumer `0x141864f40` proves the destination layout: it calls getter `0x1408fcc20` at `0x141864f90`,
takes unitManager `+0x38`, computes
`t3 = unitManager + (kind + (kind+0x914c)*2 + 0x914c)*4 = unitManager + 0x6CF90 + 12*kind` (`0x141864fbf`), and reads
`f[t3]` = FadeRange, `f[t3+4]` = ClipDistanceMin, `f[t3+8]` = ClipDistanceMax for the **chosen quality level**
(replacing the `0x2c` source stride by 12 packed bytes per kind). Only 4 kinds × 12 = 48 bytes are kept there.
`0x141864f40` computes `lot = (arg2 & 0xfff) mod 37 / 37` (`0x141864fbf`: magic `0xbacf914d`, `*0.0270270277`),
`t4 = (1-lot)*min + lot*max`, returns 0 and out=0 beyond `t4^2`, else the share over `(t4-FadeRange)^2..t4^2`
(§17 has the full opacity stepping in `0x140ed4fb0`: ±30/255 per tick, threshold 0.8 double `0x14550d9d8`). The
quality level is chosen by ViewDistance as in §17 (preset `[0x1462bc270]` byte `+0xB`, option entry 11 of
`0x145f046a0`, 5 or more -> 0); the protected copy handles that selection. Kind comes from actor vtable slot
`0xC8` (`0x145134130+0xC8 = 0x1451341F8` -> `0x140ed7b70`): if arg4 != 0 (always visible) kind = 3 (HugeVehicle);
else asset property 389's Mesh field `+0x56` (`Mesh/LocalFeedbackObjectSizeCategory`, via `0x14200f490`); missing
asset/component -> kind = 1 (Person) (`0x140ed7b92..0x140ed7bbe`). Callers of `0x141864f40`: `0x1408f2090`,
`0x140c08850`, `0x140ed7b70` (the last is the feedback actor's own slot). This is the engine's "disappear by distance"
and it IS driven by FeedbackParametersGlobal ClippingInfos; see §17 for the sibling 117 rule.

**(b) UnitScaleFactor -> street-life unit model scale, train gaps, traffic simulation.** `+0x1c` lands in
unitManager `+0x624b8` (float, ctor default 1.0 at `0x140ee04c4`). Field `+0x624b8` has exactly 11 reader functions:
1. **Render scale of traffic units (actor size IS affected for traffic units).** `0x140c05300` (TrafficFeedbackUnit
   graphic spawner, called from `0x140c05670`) reads property 393 `TrafficFeedbackUnit` via `0x142012b90` (reader
   `0x142113c30`, fields CfgPath/UnitType/SpeedSource/OverwriteSpeed/ResidentCamInteraction), takes the unit's CfgPath
   string (`q[r3+0x18]` at `0x140c0548f`), fetches FeedbackManager via `0x1408f4ee0` and reads unitManager `+0x624b8`
   (`0x140c0546d F3 44 0F 10 81 B8 24 06 00`), stores it at `[rbp-74h]` (`0x140c05476 F3 44 0F 11 45 8C`), then
   copies the 0x38-byte block `[rbp-50h]` (`lea rcx,[rbp-50h]` at `0x140c054e8`) to `0x140b00630` at `0x140c0550a`.
   `[rbp-74h]` maps to block offset **`+0x1C`** ([rbp-40h] = copy of [rbp-80h], [rbp-74h] = [rbp-80h]+0xC). Same
   builder in `0x140c0ab40` (traffic/trailer spawner): `+0x624b8` read at `0x140c0b394 F3 0F 10 B1 B8 24 06 00`, stored
   at `s_1e4` and packed as the 4th float of the `(t28,t29,t30,t31)` tuple -> block offset `+0x1C`; call `0x140b00630`
   at `0x140c0b438`. `0x140b00630` writes a type-1 message (record stride 0x678; string copy + 0x38-byte payload at
   `record+0x20`), `0x140b00ef0` case 1 (`0x140b00f4e..0x140b00f9b`) calls
   `0x141c587d0(q[0x1462d6d58], +8, +0x10=4, +4, q[+0x18], record+0x20, ...)`; `0x141c587d0` posts **render command
   0x45 `OBJECT_CREATE`** (`0x141c5882f BA 45 00 00 00` + `call [rax+0x30]`) and appends the **0x38-byte payload**
   (`0x141c5883d BA 38 00 00 00` + `call [rax+0x38]`). That payload's `+0x1C` is the render-object scale: the `.fc`
   feedback actor creation `0x140ed7710` writes its own actor scale `f[actor+0x128]` there (actor vt15 `0x140ed72f0`
   is `movss xmm0,[rcx+128h]; ret`; `0x140ed78c4 0F C6 D2 FF shufps xmm2,xmm2,0FFh` picks the 4th dword of
   `[rbx+11Ch]` = `[rbx+0x128]`, `0x140ed78cc F3 0F 11 55 FB movss [rbp-5],xmm2`, payload base `lea [rbp-21h]` at
   `0x140ed7918`, call `0x141c587d0` at `0x140ed7936`; `[rbp-5] = base+0x1C`). So **traffic units (street-life
   TrafficFeedbackUnit people/vehicles/trailers) are drawn at scale UnitScaleFactor = 0.5; `.fc` feedback actors are
   NOT scaled by UnitScaleFactor** (their scale is the actor's own `+0x128`, default 1.0, from .fc element 9).
2. **Speed/time of traffic units.** `0x140c06510` gets TrafficFeedbackUnit data (`0x142012b90`); word `+0x20`==1 uses
   `f[+0x24]` (`OverwriteSpeed`) raw; ==0 (person) takes the CFG sequence value `f[seq+8]` from `0x140ca8820` (else
   0.25) and multiplies it by `+0x624b8` (`0x140c06639..0x140c0663d F3 0F 59 B0 B8 24 06 00`); called from 5 street-life
   functions (`0x14186b364`, `0x141870f67`, `0x1418838e4`, `0x14188ef7a`, `0x14189029a`).
   **[Incomplete/WRONG as complete, 2026-12-29 (job 127, read again):** it omits the third branch and default: outSpeed starts `0.25` (`0x140C06536`); for any SpeedSource value other than 1 and 0 (including shipped carts `Managed=2`) it stores the passed `baseSpeed` unchanged (`jne 0x140C06645`; `0x140C06645 movss [rsi],xmm6`). Shipped 1800 carts 140887/140889/141481/141473 are `SpeedSource Managed`; their visual speed = `TransporterSpeed` (tiles/s, default 0.7) × road `avgSF` (harmonic mean of Street `SpeedFactor` along leg). See ANNO1800-OBJECT-STATE-MAP.md Job 127.]**
3. **Animation/sequence pick by distance.** `0x140c09240` reads `+0x624b8` (`0x140c0969a`/`0x140c096ab`) and passes
   it as arg9 (11-arg call) to `0x1408f97a0`; there `f[def+8] * arg9` is compared with / divided into arg6
   (`0x1408f9883`, `0x1408f98d4`, `0x1408f9914`, `0x1408f994a`) and the function emits sequence ids from the global
   SequenceIDs table (`[0x1462da328]+type*4+0xEA0`), a mode byte and float weights through its two out pointers.
4. **Train car spacing.** `+0x624a8 = UnitScaleFactor * UnscaledDistanceFirstToSecond`, `+0x624ac =
   UnitScaleFactor * UnscaledDistanceTrailerToTrailer` (shipped 0.5*2 = 1.0 m). `0x140c0ab40` chooses
   `f[unitManager+0x624a8]` when its flag is 0 else `+0x624ac` (`0x140c0af0e..0x140c0af1c`).
   **[Read again 2026-12-31 (`shows`): the choice confirmed; the two products not read again.]** `0x140c0ab40` builds a street vehicle with what it pulls. `0x140c0af10` (`F3 41 0F 10 8C 24 A8 24 06 00`) takes the distance `d` of the first wagon, `0x140c0af1c` (`F3 41 0F 10 8C 24 AC 24 06 00`) that of all others; `d = min(max(d, 0), 10)`; front hook `x = +d/2` (`0x140c0af76`), back hook `x = -d/2` (`0x140c0af86`), z 0. So the middle of each wagon stands `d` behind the one before, without dummies. INFERRED: that this branch is the one of trains (a cast at `0x140c0af01`). Our program: not used yet, `rust/files/src/trailers.rs` says "not placed". The train that fetches the oil is asset 2001174 (`railway_01.cfg`, `TrainDynamic`, 3 wagons `railway_oil_01/02`), not 1010186 with 7 cargo wagons (confirmed in assets.xml, 2026-12-31). Found again by the two instructions or the tag `UnscaledDistanceTrailerToTrailer`.
5. **Traffic simulation footprint/placement (not render size).** `0x140ee24b0` (`joint_back`/`joint_front` dummy
   offsets ×scale: `0x140ee29ac`, `0x140ee29c4`, `0x140ee29eb`, `0x140ee2a49`); `0x140ee43a0` (box centre ± half
   extent×scale ±0.1: `0x140ee6d2c`/`0x140ee6d9b`); `0x140efd4e0` **[Job 204, confirmed 2026-12-30: interaction placement spacing R=0.6·UnitScaleFactor=0.3 tiles (three layouts, free-stand test), not motion avoidance; see ANNO1800-OBJECT-STATE-MAP.md "Job 204".]** (radius 0.6×scale in sin/cos: **[Job 219A, 2026-12-30: this is interaction placement only; moving carts are steered by `0x140c08c00` (slow 0.4/0.65 tiles ahead, boost 1.5 within 0.25 behind; area tick `0x140ed9390`→`0x140edb270`→`0x140c07a90`→`0x140c081a0`→`0x141884880`); 1800 only; see "Job 219"]**
   `0x140efdb1e..0x140efdb3d`); `0x140f07bc0` (`0x140f07e02/7e75`, `0x140f07f3e/fa0`); `0x140f08090`
   (`0x140f082c3/8336`); `0x141880be0` (`SpeakerPosition` dummy offset ×scale: `0x141880d8d/da7/dc8`).

**(c) InteractionInfos (23 entries).** `0x140eea260` (the `feedback_` dummy-name classifier, §5.1a) iterates all 23
entries comparing `DummyIdentifier` (`0x140232bd0(settings+0xd0+i*32, &name)` at `0x140eea456`), handles literal
`door`/`ship` tokens, calls `0x140eea5b0` to parse a `...ms`/decimal token (tokens ending in `ms` = milliseconds),
sets door/ship flags and returns the entry index / parsed ms. Other readers: `0x140edcf00` reads entry bool `+0x19`
`ApproachInDummyDirection` at `0x140edd8ae` (`b[i16(r20)*32 + r2 + 0xe9]`); `0x1418692e0` reads entry bool `+0x18`
`DummyFadeOutInteraction` at `0x1418695e0` (`b[i16(r11)*32 + settings + 0xe8]`, sets bit 0 of unit state `+0x44`);
`0x141869780` reads `+8` and `+0x10` (`DummyInteractionDurationMin/Max`) at `0x141869846` and calls
`0x141fa95d0(rng, min, max)` (uniform float draw) -> stored at `[arg1+0x70]` (interaction duration).

**(d) UnitCountFactorByQualitySetting, MemoryLimitsConfig, UseMemoryLimits, limits (all in the unit manager).**
- Files (Codex desktop, Astra, Extra High), confirmed 2027-01-01. WRONG in the historical line below:
  the index at `0x1408f5c5c` reads FeedbackQualityLevel from +0xd0 + 4 × current preset,
  not ViewDistance. See ANNO1800-17-GRAPHICS-SETTINGS.md, “Feedback Quality and unit counts”.
- `+0x3b8` vector copied to `+0x624c0`; read by `0x1408f5ae0` (roundf(limit × factor[ViewDistance]) per group, builds
  the `0x1e0`-byte records in manager vector `+0xd8..+0xe8`), and by `0x140ee4340` (returned to
  `0x141888370`/`0x1418897d0`; data-loading-speed §16 values 0.3/0.6/1/1.2/1.5).
- `0x141888370` uses `MemoryLimitsConfig` (`+0x3d0 + type*24`): `+0x14 SpawnFactor` at `0x141888421`, `+0x10
  KeepUnitsCount` at `0x14188861c`, `+8 DespawnUnitsOnLimitPercent` at `0x141888622`, `+0xc DespawnFactor` at
  `0x141888636`; `TargetUnitCountFactor_OutOfFrustum +0x458` at `0x141888548`; result drives the spawn target of an
  area/spawn group (data-loading-speed §16-18).
- `0x1418897d0` reads `DespawnUnitsOnLimitPercent` (`settings + (type + (type+0x29)*2 + 0x29)*8 = +0x3d8 +
  type*24`) at `0x141889876`; `0x14188a640` reads `Category` word `+0x3d4` at `0x14188a6c1`; `0x14188a7a0` reads
  `Limit +0x3d0` at `0x14188a80c`; `0x14188a850` reads `Category +0x3d4` at `0x14188a909`; `0x1408f5ae0` reads
  `Limit (+0x3d0 + group*0x18)` at `0x1408f5c98/5ca3`.
- `UseMemoryLimits +0x448` -> `+0x624d8`; gates `0x1408f5ae0` (`b[arg1+0xf0]` + `b[unitManager+0x624d8]` +
  `b[arg1+0xa0]`) and the tick path. `DeleteInactiveSessionUnitsAfter +0x450` -> `+0x624e0`; slot 45 `0x1408fa2d0`
  sets the deadline `+0xa8 = qword[+0x624e0] - int((now - start)*-1000)` (delay plus elapsed ms; `0x1408fa32e`) and
  sets `+0xb0 = 1`; slot 48 `0x1408f52e0` runs its timeout branch once elapsed ms reach `+0xa8` (`0x1408f5372`).
- `MaxUnitSpawnPerAreaPerTick +0x44c`: `0x140ed9390` (called from `0x140793df0`, the AreaFeedbackManager side) reads
  it at `0x140ed9460` (`home_10 = i[settings+0x44c] <= 0 ? 0x7fffffff : i[settings+0x44c]`) and caps spawns per area
  per tick (data-loading-speed §19).
- `TargetUnitCountFactor_OutOfFrustum +0x458`: `0x141888548` multiplies the target count when the area is out of view.

### 20.5 Stored in the struct but never read: SoundFadeOutDuration, TrafficSoundEmitterCount, FeedbackLeaning

- All three are parsed into `+0x10`, `+0x14`, `+0x18` by `0x142212c30`, but **no consumer was found in the installed
  1800 exe (NOT FOUND)**: of the 13 functions that fetch asset 2002022 and all 14 callers of `0x142012790` every one
  was read for its uses of the settings pointer: `0x1408f5ae0` reads only `+0x3d0..`; `0x1408f6b20` passes the pointer to `0x140ee8150`
  (reads `+0x1c`, `+0x3b0`, `+0x3b4`, `+0x3b8..+0x3c8`) and reads `+0x448/+0x450`; `0x1408f6cb0` passes it to
  `0x140ee80c0` -> protected `0x14f677d10`; `0x140ed9390` reads `+0x44c`; `0x140edcf00` reads only entry `+0xe9` of
  InteractionInfos; `0x140eea260` reads only entry name at `+0xd0` (via `0x140232bd0`); `0x1418692e0` reads `+0xe8`;
  `0x141869780` reads `+0xd8/+0xe0`; `0x141888370` reads `+0x3d8..+0x3e4`, `+0x458`; `0x1418897d0` reads `+0x3d8`;
  `0x14188a640`/`0x14188a850` read `+0x3d4`; `0x14188a7a0` reads `+0x3d0`; `0x1582d78d0` is the inheritance helper.
  No store of the settings pointer into another object was found, and reader `0x142212420` does not read these
  fields either. One wall remains: the scrambled body of `0x14f677d10` (`0x14f676e5c`) cannot be disassembled, so a
  hidden read of `+0x10/+0x14/+0x18` inside it cannot be excluded by inspection, only that its callers pass only
  unitManager+settings and its result is the ClippingInfos copy (§20.4a).
- **Consequence:** `FeedbackLeaning` (default 1, asset silent) has **no effect** in the installed Anno 1800 engine:
  actor leaning does NOT come from FeedbackParametersGlobal. `SoundFadeOutDuration` and `TrafficSoundEmitterCount`
  are likewise dead fields in 1800. (117's asset reader `0x142909e00` stores them too; 117 was not examined here.)

### 20.6 Where leaning actually comes from in Anno 1800

- **Walking property (id 367 = 0x16F**, name string `0x1450dc220`, property table slot `0x145f0ac88`, reader
  **`0x142126d40`** at table 0x1452bff10, 3,197 B): fields `+0x54` f32 **`LeaningSpeed`** (`0x1452bbce8`, read
  `0x142127500`), `+0x58` f32 **`LeaningDamping`** (`0x1452bbaa0`, `0x142127513`), `+0x5c` f32
  **`LeaningMaxAngle`** (`0x1452bba90`, `0x142127526`), plus `+0x60 ForwardSpeed` (`0x1452bba80`, `0x142127539`) and
  the rest of the movement block. properties.xml `Walking` defaults (line 2489): `LeaningSpeed 0.3`,
  `LeaningDamping 0.13`, `LeaningMaxAngle` absent (description in properties-toolone.xml: "0 = no Leaning"; its
  parsed default was not verified); the value is per asset (assetspc.xml Walking entries, e.g. ships, set
  `LeaningMaxAngle 10`). The Walking component is id 0x16F (the same component `0x140ed6cc0` tests on feedback hosts
  to skip height adaptation, §15/§18.1).
- **Runtime state:** the movement state block holds `Leaning` f32 at `+0x18` and `LeaningChanged` bool; serializer/
  loader **`0x141c08eb0`** (called from `0x140ddd0e0`, 3,043 B) writes/reads `"Leaning"` (`0x1451e2238`) into
  `arg1+0x18` with `0x140099c10` at `0x141c09675` and `"LeaningChanged"` (`0x1451e2228`) with `0x140099a40` at
  `0x141c0965c`, alongside `ExternalSpeedFactor +0x34`, `WayTime +0x38`, `LastPos +0x50`, `LastDirView +0x6c`,
  `DriftingOffset +0x48`, `GroupOffset +0x90`, etc. (the walking/movement state component 0x16F).
- **What remains UNKNOWN:** the simulation tick that turns curvature/speed + `LeaningSpeed`/`LeaningDamping`/
  `LeaningMaxAngle` into the state's `Leaning` value was not traced (no formula). What is proven: the global
  FeedbackLeaning is not part of it; the .fc feedback actor path (UTN/track, §18.4) has no lean field in its state
  and uses position and yaw only, with its own scale `actor+0x128`.

### 20.7 Viewer impact (for the Claude chats)

- **Distance thinning is already right:** `rust/files/src/people/reach.rs` reads the ClippingInfos tags/levels
  (`KINDS` smallanimal/person/vehicle/hugevehicle, `LEVELS` low..ultrahigh) and the formula matches `0x141864f40`
  and §17; no change needed (no FeedbackParametersGlobal read is missing there).
- **Size:** only street-life traffic units (TrafficFeedbackUnit CfgPath objects spawned by `0x140c05300` and trailer
  objects `0x140c0ab40`) are drawn at scale `UnitScaleFactor` (shipped 0.5, asset 2002022). The `.fc` feedback
  actors the viewer shows keep their own scale (`actor+0x128`, .fc element 9, default 1.0); do **not** apply 0.5 to
  them. If street-life traffic is ever shown, multiply the OBJECT_CREATE model scale by the asset's
  UnitScaleFactor.
- **Leaning:** do not implement it from FeedbackLeaning (dead). If moving units are ever given leaning, the data is
  the Walking property (`LeaningSpeed`, `LeaningDamping`, `LeaningMaxAngle` at struct +0x54/+0x58/+0x5c) and the
  state slot `+0x18`; the formula is UNKNOWN.
- **SoundFadeOutDuration / TrafficSoundEmitterCount:** dead in 1800.

### 20.8 Left over (UNKNOWN / walls)

- Protected body `0x14f677d10` (`0x14f676e5c`, scrambled): exact copy loop for choosing the quality level and copying
  4×(FadeRange, min, max) into unitManager `+0x6cf90` is not readable; the destination layout and level choice are
  proven from `0x141864f40` and §17.
- Movement tick that writes/uses state `Leaning +0x18` with the Walking fields (formula).
- Exact purpose and consumers of the FeedbackManager fields `+0x48/+0x50/+0x58` vector, `+0x60..+0xa0` block, and
  the `+0x40` helper object; `0x1408f70d0` debug page internals; `0x1408fa9f0` (called after reload).
- What 0x140b00540 / 0x140b00630 queue is in full (record list of stride 0x678; `0x140b00ef0` dispatches it to
  render commands; only its type-1 OBJECT_CREATE path is followed here).
- 0x140c05300 / 0x140c0ab40 owning class names (they sit in the street-life/FeedbackUnitClass tables around
  0x14510e288/0x14510e2d8; not named here).
- Not checked: Anno 117 FeedbackManager (job 130), assetspc.xml variant line-by-line (same values as assets.xml in
  `both about FeedbackParametersGlobal`).

## Job 76: where a trailer stands behind its vehicle (Anno 1800, 2026-12-27, installed exe raw `code` + shipped files)

- **(a) Reader and fields.** Property `"Trailer"` = **id 365 (`0x16D`)**. Getter `0x142010f90`: `0x142010fa6 B8 6D 01 00 00 mov eax,16Dh`, `0x142010fbb E8 90 DF 08 00 call 0x14209ef50`; runtime callers `0x140dd2451` (in `0x140dd23e0`) and `0x140ee253e` (in `0x140ee24b0`). **Reader `0x142114700`** (descriptor table `0x1452c0b40`, copy ctor `0x1421153f0` copies type/count/vectors/stiffness), 0x50-byte object: `+0x10` word **`TrailerType`** (`0x140077b40` at `0x142114765`, name->index table `0x1452c2d18`); `+0x14` int **`TrailerCount`** (`0x142114873 lea rdx,[0x1452bacf8] "TrailerCount"`, `0x14211487d E8 BE BF F7 FD call 0x140090840`); `+0x18..+0x28` **`TrailerMiddlePartCfgVariations`** (presence `0x14008cbc0`, list `0x14008c250` at `0x1421148ab`; items `Item`/`Item N`, `CfgVariation` via `0x1420a1800` at `0x142114d47`, `RelativeProbability` via `0x140090840` at `0x142114d5a`); `+0x30..+0x40` **`TrailerEndPartCfgVariations`** (presence `0x142114e13`, list `0x142114e32`, item helper `0x142114320`); `+0x48` float **`Stiffness`** (`0x140090960` at `0x1421152ed`). Element = 16 B `{CfgVariation string @+0, int RelativeProbability @+8}`.
- **Shipped data:** `assets.xml` Trailer 873 elements; TrailerCount 54 assets (1×49, 3×2, 7×2, 2×1; 52 TrafficFeedbackUnit + 2 FeedbackVehicleWithTrailer); TrailerEndPartCfgVariations 80 assets (78+2); TrailerType 3 assets (TrainDynamic 2: 2001174 "Default Train", 141899 "Default Parade"; TrainStatic 1: 141999 "Test Train"); Stiffness only 3 assets override (0.1×2, 0.2, 0.3; default 0.5); 68 unique-cfg count.
- **(b) Where the parts stand.** Part actor builder **`0x140dd23e0`** (table `0x1451260d0`): gets Trailer at `0x140dd2451`, returns if type == 2 or count <= 0 (`0x140dd2505`/`0x140dd2516`). **[Job 289, confirmed 2026-12-31: guards, getter 3 callers, loop confirmed; reader `0x142114700` stores TrailerCount at Trailer+0x14 via `0x140090840` at `0x14211487d`; TrainDynamic 2001174's 3 skipped here; visible wagons path NOT FOUND; see ground-water-and-placement.md ## Job 289]** Loops 0..TrailerCount−1 (`0x140dd2540..0x140dd297e`), picks variation via `0x140dd22b0` (last flag = index == count−1), resolves model `0x140ca5e10`, calls **`0x140dd2040`** with previous model (first = body model `q[actor+8]+0x30`), new part model, previous position and yaw; after success previous model/pos/yaw = new part (`0x140dd2908..0x140dd292a`). **`0x140dd2040`** (Coach type 0): scale `f[0x140c12890(...)]`; **`joint_front`** on new part model via `0x140cac880` at `0x140dd218e` (default `(+scale, 0)`); **`joint_back`** on previous/vehicle model at `0x140dd21ef` (default `(−scale, 0)`); block `r3+0x20 = {Stiffness @+0x48, joint_back, joint_front}`, sanity `0x141c16020`, call **`0x141c15ba0(r3+0xc, r3+8, r3+0x20, prevPos, prevYaw, 1)`** at `0x140dd2272`: with flag 1 part yaw = prev yaw, part pos = prevPos + R(prevYaw)·(joint_back − joint_front) — **first part on the vehicle's `joint_back`, each next on the previous part's `joint_back` via its own `joint_front`**. TrainStatic/TrainDynamic (1/2): no dummies; `0x140dd2040` makes spring node `0x140f02e70(session+0xf0,1)`, fixed stiffness 1.0 (`0x141c160d0(r2,&1.0)`, `0x140dd20e5..0x140dd211a`); type 2 skipped in per-part loop returns empty variation. Traffic train/chain spawner `0x140c0ab40` uses unitManager spacing `+0x624a8 = UnitScaleFactor*UnscaledDistanceFirstToSecond` (flag 0) or `+0x624ac = UnitScaleFactor*UnscaledDistanceTrailerToTrailer` (flag 1; shipped 0.5*2 = 1.0 m), read at `0x140c0af0e..0x140c0af33`, joint calls `0x140c0b104`/`0x140c0af9b`/`0x140c0b0dd`. Footprint path `0x140ee24b0` confirms: Coach reads `joint_back` on vehicle (`0x140ee298e..0x140ee29da`) ×UnitScaleFactor default (−scale,0); `0x140f07bc0` middle and `0x140f08090` end use `joint_front`(part)/`joint_back`(previous) ×UnitScaleFactor, defaults ±scale.
  - **confirmed 2026-12-27** (checks, read again in the installed exe): place = place of the one before + turned by its yaw (`joint_back` - `joint_front`), both times the size of the vehicle, x and z only (`0x141c15c08..0x141c15c82`); the defaults (-size, 0) and (+size, 0).
  - **Left out in the answer: `0x141c16020` changes the two places before that**, it is no mere check. The z of `joint_front` becomes 0 always (`0x141c16031`). When the x of `joint_front` is <= 0, it becomes max(0.1, -x) (`0x141c16055`); when the x of `joint_back` is >= 0, it becomes min(-x, -0.1) (`0x141c1606f`). So a file with the wrong sign still gets its wagon behind.
- **(c) Which variation.** `0x140dd22b0`: type 2 -> empty; empty vectors -> empty; middle empty OR (end present and last index) -> **End** (`config+0x30`), else **Middle** (`config+0x18`), passed to `0x140df87c0`. `0x140df87c0`: sums int `RelativeProbability` at element+8; total <= 0 -> empty (`0x146419d58`); else RNG seeded from `i[q[seed]]` via `0x141fa9410` (`0x140df89ac`), roll = 1 if total == 1 else `((rand32*total)>>32)+1` (`0x140df8a49`), linear cumulative scan picks first with cumulative weight >= roll (`0x140df8a78`, copy `0x140405750` at `0x140df8af6`); no match -> empty. **Weighted chance by RelativeProbability, not by number/index.**
  - **confirmed 2026-12-27.** **Found besides, PROVEN 2026-12-27:** the chance starts from the number of the vehicle again for each part (`0x140dd2571`, `0x140df89ac`), so all middle parts of one vehicle get the same variation.
- **(d) Stiffness.** Float `+0x48`, default 0.5, Coach dummy path only. In follow update `0x141c15ba0` (flag 0) allowed yaw deviation `2*(1−Stiffness)*0.785398185 = (1−Stiffness)*90°` (0.5 -> 45°, 1 -> 0°), max correction `(1−Stiffness)*198°`, beyond the cone yaw is pulled back with factor 0.8 -> 0.2 (`0x141c15e2c..0x141c15ec8`): **1 = rigidly straight behind, 0 = free pivot/rest hangs on the joint_back->joint_front line**; it swings by yaw lag clamped to that cone.
  - **2026-12-27, what was asked:** at rest it does nothing. A part is put down with the last argument 1, and that way (`0x141c15c02`) never reads the stiffness: it stands in line with the vehicle. The limits given above are right (`0x141c15e60..0x141c15ea3`).


## Job 146 (Anno 1800, 2026-12-29, installed `Anno1800.exe` raw `short`/`code`/`bytes`/`about` + shipped `assets.xml`/`templates`/`properties`/`datasets`/`.fc`/`.cfg`; own work; parent raw-verified bytes `0x142112c21`, `0x140eff81d`, `0x140f0067c`, `0x140beee52`, `0x1418699ba`, `0x14186d112`, `short 0x1418699d0`): how workers and animals come onto the fields of a farm — PROVEN unless marked

> **Read again by `checks` in today's `Anno1800.exe` and files, 2026-12-29: confirmed in what was read.** Read: the number of hands `0x140beec00` (its formula F3 by `code`, `0x140beee17`..`0x140beee78`), the tags `0x142233a00`,
> the round of a hand `0x1418699d0`, `0x141869a80`, `0x141869dc0`, the walking `0x140c06510`, the way from the farm to its modules `0x14108b430`, the making `0x140bef4e0`; in `agriculture_02_field_01.fc` the 8, 7 and 8 dummies.
> - **For who builds it:** a hand comes into being at the farm, walks to a random module of it, works 30 to 60 s there with one of its work sequences, then walks to the next random module (it can be the same one), and so on; it
>   never goes home. The point is random in the rectangle around the module's outline (`0x141869ba6`..`0x141869bd1`). With a farm at full work and all fields laid 8 hands, 12 in South America; 0 at rest.
> - The formula in words: `round(amount * min(1, P) * max(min(2, fields / limit), P kept between 1 and 2))`, `P` the productivity. Fewer fields than the limit therefore do **not** mean fewer hands.
> - Not read again: `Factory7+0x13C` as the place of `P`, the bits for tractor and silo, the choice of a field's look, the loops inside the `.fc` files (number of animals per config), the factor by quality setting.
> - **Read once more by `shows`, 2026-12-29, for `rust/files/src/field_hands.rs` and `rust/app/src/field_workers.rs`** (what one sees: hands walk and work on the fields of a farm). confirmed 2026-12-29: `0x140beee17`
>   (how many), `0x1418699d0`, `0x141869a80`, `0x141869dc0` (the round). New: a model without the drawn work sequence plays the one at place 1, `idle01` (`0x141869f09`, `bb 01 00 00 00`); the walk is place 37,
>   `walk01` (`0x14186d112`, `b8 25 00 00 00`). One is seen by `f = clamp((now - since) / T, 0, 1)`: coming `f` with T = 700 ms, going `1 - f` with T = 1300 ms (`0x140c087c0`: `bc 02 00 00` at `0x140c08815`, `14 05 00 00` at `0x140c0880d`).

### Short answer — the four Wanted points

1. **Who starts the feedback of a module (field, pasture).** Two independent systems:
   - **Module's own `.fc` (pastures; crop-field variations that ship a `.fc`).** A placed module is its own CGameObject with `FeedbackController` property 331 (`<FeedbackController />` empty = defaults). Its `.fc` is the sibling of the placed `.cfg`; when a `FeedbackDefinition` is loaded at object info `+0x340`, the module's own controller event slot 1 (`0x140d558a0`, ids 0/1) calls `0x140d56500`, which creates the UTN host (`0x145133ff0`) and runs the `.fc` spawner `0x140ed4ab0`. **The farm building's FeedbackController then drives the module's Work/Default state:** its apply `0x140d57260` calls `0x14108b430(ModuleOwnerComponent, ownerMeshSeqId, plannedType, 0xFFFF)`, which walks the ModuleOwner Main-module vector (`+0x10..+0x18`, only category 0 inserted, proven in `0x14108c8d0`) and calls `0x140d57080(moduleController, plannedType==1)` on every module that has its own FeedbackController and no own working property. The planned state applies after the module holder's random 0..20 ticks (`0x140ccd830`) → `0x140d57260(moduleCtrl)` → `0x140d567f0` → `0x140d56890(moduleCtrl, FeedbackSequenceIDs[plannedType], now+100)`. A module without its own FeedbackController gets only the owner's Mesh sequence id through `0x141069650`.
   - **Walking farm hands on crop fields are not module `.fc` feedback at all.** **[Job 203, confirmed 2026-12-30: dataset places 7/8/18, region descriptions 2001096/141486/142725, counts and quality factor person-only; add Africa 142872 and Arctic has no VehicleSpawner entries; see animation-and-feedback.md "Job 203".]** They are area feedback units spawned from the region's `FeedbackDescription` (`FarmFieldConfig/FarmFieldBuildings/PersonSpawners`, base asset 2001096 Moderate, overlays 141486 South America and 142725 Arctic). Their per-building records are built at init (`0x1408f6b20` → `0x140ee43a0`, unit-manager map `+0x6ba48`). The area unit-manager spawner tick `0x140bef4e0` recomputes targets (`0x140beeb00` → `0x140beeea0` → `0x140beec00`), resolves the unit class (`0x140ee4160`), chooses the behaviour with `0x140eff800` on the `DefaultBehaviour` **place** (**7 = FarmWorker** → vtable `0x14519c728`), and spawns through `0x141888b90`. The actor is bound to the behaviour at (`behaviour+0x10`) and behaviour slot 4 (`0x1418699a0`) initialises it.
2. **How many per field and from which tag (dataset by PLACE not Id).**
   - **Cattle pasture tile** (asset 1010271 module; all 3 shipped variants `agriculture_02_field_01..03.fc`): 3 FeedbackConfigs, each `ActorCount=MaxActorCount=1`, `CreateChance=100`: config 1 `MultiplyActorByDummyCount=cattle_standing` → **8** dummies `cattle_standing_0..7` = 8 standing cattle; config 2 `MultiplyActorByDummyCount=small cattle` → **7** dummies `small cattle_0..6` = 7 calves; config 3 `MultiplyActorByDummyCount` empty, `IsAlwaysVisibleActor=1` → **1** moving cow. **8 + 7 + 1 = 16 animals per pasture tile.**
>
> **Job 216 / 216A, 2026-12-30:** "8 + 7 + 1 = 16 animals per pasture tile" is right for **spawned tracks**, not visible animals: `agriculture_02_field_01.fc` expects 12.5 visible (7 small cattle each Show 50%), `_02/_03` 16; `agriculture_06_field_01..05` sheepfold = 19 tracks but 10 visible (50% Show branches); pig modules vary with `CreateChance` (inclusive `(C+1)/100`, so C=50 is 51%, C=100 is 100%). All 10 animal farms / 40 module `.fc` surveyed: 14–26 animal tracks per module, 0–4 module-worker tracks.
   - **Crop-field `.fc` variations** (e.g. grain field 1010270: only `_04.fc` and `_08.fc` exist; `_01.._03,_05.._07,_09,_10` have no `.fc`): `_04.fc` → **1** worker (`ActorCount=1`, `CreateChance=100`, Multiply empty; asset 102447 `production_generic_worker_f` variations 0/1/2); `_08.fc` → **1** worker (`MultiplyActorByDummyCount=woker_static` → 1 dummy `woker_static_0`, **CreateChance 50**). The field tile's variation is chosen by `mix32(x+(z<<16)+0xB0BF) % N` (`N=10` for grain field, `0x140b33930`).
   - **Farm hands per farm building** (not per tile), from `PersonSpawners` tags `Amount_Default` (+4), `Amount_RegularTractor` (+8), `Amount_FertilizerOrHarvester` (+0xC), read by `0x142233a00`; whole formula in §Formulas.
   - **Dataset by PLACE:** `0x142112aa0` never uses the dataset Id: it compares the `DefaultBehaviour` string against the exe's 35-name table `0x1452d2690` and stores the **0-based place** at settings `+0x10`: place **7 = FarmWorker** (datasets.xml Id 25), place **8 = FarmWorkerMotorized** (Id 33), place **18 = INTERNAL_TransportationStreet** (Id 12). `0x140eff800` switches on place 0..34 (jump table `0x140f0067c`): case 7 builds vtable `0x14519c728`; case 8 calls `0x140f09ff0` which builds vtable `0x14519c838`. Likewise `SuitableWorkSequences` tokens go through the 113-name table `0x1452c4020` (same order as dataset `SequenceType`) and set bitset bits by **place**: `work03=57`, `work04=58`, `work05=59` (their dataset Ids happen to be 57/58/59, but `stand01` is place 74 / Id 61, `idleLoaded01` place 105 / Id 93, `walkingLoaded01` place 106 / Id 94). `VehicleType` uses the 3-name table `0x1452d2658` places 0 Tractor / 1 Harvester / 2 Fertilizer.
3. **Which sequences at work and at rest.**
   - **Pasture animals:** the only definition is index 0; `_01.fc` maps `FeedbackLoops` `0→0`, `ValidSequenceIDs=[0]`; `_02/_03` map `0→0` and `1→0`, `ValidSequenceIDs=[0,1]`. Work type 1 is accepted only in `_02/_03` and maps to the same definition 0; in `_01` work is rejected and Default keeps playing. So **work and rest play the same animation**: Loop0 (scale 0.55 standing/moving, 0.30–0.40 small; play `1000` idle01 1000–5000 ms; show with fade 1200 ms at +30 ms), Loop1 repeating `[1000 idle01,1001 idle02]` random list (standing 2–4; small 1–3 + `[1000]` 1–4); moving cow: `WalkSequence 2000` (walk01, `SpeedFactorF 0.3`) through dummies `Moving_Cattle_0→…→7→0` with 50 % branch and idles `[1000,1001]`, final `1000` 1000–15000 ms. `cattle.cfg` sequences: 1000/1001 idle, 2000 walk, 2100.
   - **Crop-field `.fc` workers:** `_04.fc` `FeedbackLoops` only `1(Work)→0`, `ValidSequenceIDs=[1,0]`; `_08.fc` only `1→0`, `ValidSequenceIDs=[1]`. At farm rest (planned type Default 0) there is **no key 0** → no loop definition to play. At work: `_04` Loop0 branch 50 % play `3000` work01 1000–6000 ms + show fade at +30 ms, else play `1000` idle01; Loop1 lists `[3000,1000,3001]` and `[3000,3001]`; `_08` Loop0 branch 30 % play `4000` stand01 1000–5000 ms + show fade, else `4000`; Loop1 `[3000,3001]` count 2–4; Loop2 (state exit) plays `1000` 3000 ms then `ShowObject 0` at +20 ms with 1200 ms fade.
   - **Farm hands (FarmWorker units):** working (state 1) plays a random one of `work03/work04/work05` (places 57/58/59; GlobalBalancing SequenceIDs `3002/3003/3004`) for `rng[WorkingSequenceTimeMin, WorkingSequenceTimeMax]` = defaults **30000..60000 ms**; `0x141869dc0` tests the chosen model sequence with `0x140ca88c0`, and if the worker model lacks it falls back to place **1 = idle01** (`1000`); missing record/data fallback **113 ms**. Walking/rest (state 0): the move builder is called with class **17**; `0x140c06510` defaults the out word to **37 = walk01** and chooser `0x14186cf20` case 17 returns 37 (`mov eax,0x25`); walk01 = `2000`, idle01 = `1000`. With the farm at rest productivity 0 makes the target formula 0 → no new farm hands; existing ones are trimmed by `0x140beeea0` and marked leaving by `0x140c05290` (actor `+0x55=3`, fade timer); `0x141869dc0`/`0x141869a80` return 0 when `+0x55==3`.
4. **Whether they walk between the farm and the field.**
   - **Farm hands: yes, but only farm→field once and then field→field; never back to the farm.** **[Job 203, confirmed 2026-12-30: see "Job 203".]** Spawn is at the farm building: `0x140bef4e0` uses a building connection entry from `0x140eebc50` (`x=f[r10+0x14]`, `z=f[r10+0x18]`, `yaw=f[r10+0x1c]`) if found, else the building mesh place `0x14106c3d0` / object `+0x40/+0x48`; `0x141888b90` copies the building handle `q[building+0x28]` into actor `+0x28` and sets y from terrain/floor (`0x14028a230`). Slot 4 initialises state=1, timer 0, duration 0, so the first 100 ms tick ends the zero-length work and calls `0x141869a80` (leaving work). `0x141869a80` copies the farm's Main-module vector (`ModuleOwner component +0x10..+0x18`), picks a uniform random entry with `rng(0, n-1)`, resolves the module object (`0x14088a570(...,127)`), reads its `Blocking` property (274), picks a random point inside that module's footprint (`0x140c12220`), and plans a walk (`0x141883570` with class 17). While state 0 the tick checks slot 5 `0x140eec210` (`i[actor+0x40] != -1`); when it returns 0 (arrived) it calls `0x141869dc0` to work. When work time elapses (state 1: `+0x50 += 100` each tick until `> +0x58`), it calls `0x141869a80` again, so it walks directly to **another random field/pasture tile of the same farm**. No code path returns it to the farm building; only when no module exists / path build fails / `+0x55==3` does it leave (`0x140c05290`). Walking speed uses `0x140c06510`: FarmWorker `TrafficFeedbackUnit` has default `SpeedSource=TakeFromCFG`, so `outSpeed = sequenceSpeed f[seq+8] × UnitScaleFactor 0.5` (0.25 × 0.5 if missing), and node time `max(1, int(dist3D/speed*1000)) ms` (`0x141bded70`, job 127). Tick period is 100 ms (the tick adds `0x64` per call; external holder-tick period is documented INFERRED 100 ms).
   - **Animals/still workers: no farm↔field walk.** Pasture cattle only move inside the pasture tile among the `.fc` dummies (`Moving_Cattle_0..7` for the single moving cow); standing/small cattle stay at their dummies; crop-field `.fc` workers stand at `Field_Worker_0` / `woker_static_0` (their loops contain no walk elements).

### Whole formulas (terms, units, sources, order, range)

#### F1. `PersonSpawners` entry parser `0x142233a00`
- Tags into 0x28-byte entry: `UnitClass` → `+0x00` (asset GUID int, e.g. 141674/141706/117761); `Amount_Default` → `+0x04` (properties.xml default **8**); `Amount_RegularTractor` → `+0x08` (default **4**); `Amount_FertilizerOrHarvester` → `+0x0C` (no properties.xml default and no shipped asset sets it; reader call `0x140090840` default from argument); `SuitableWorkSequences` presence test `0x14008cbc0` then string split on `;` (`0x1400506f0`), each token matched case-insensitively against 113-name table `0x1452c4020` (places) and bit `1 << (place & 0x3f)` OR-ed into 16-byte bitset at `+0x10` (`0x142233bf8`); `WorkingSequenceTimeMin` → `+0x20`, `WorkingSequenceTimeMax` → `+0x24` (ms; defaults 30000/60000).

#### F2. Per-building person record `0x140ee43a0` (record pointer returned by `0x140c39c00(entry, unitClassByte)`)
For each building entry and each `UnitClass` found in unit-manager list (`+0x62a40`, stride 96): walks bit index `v = 0..112` of the parser bitset; if set, appends **word `v` (SequenceType place)** to the record's inline list (count at record `+0x1c`, inline 5 words at `+0x10`, heap pointer if >5); copies `UnitClass` index byte at returned `+0`, `Amount_Default` at `+4`, `Amount_RegularTractor` at `+8`, `Amount_FertilizerOrHarvester` at `+0xC`, `WorkingSequenceTimeMin` at `+0x20`, `WorkingSequenceTimeMax` at `+0x24`. (Assembly echoes: `0x140ee6255 45 88 78 08` etc.)

#### F3. Person target per spawn slot — `0x140beec00` person branch (`b[slot+0x29]==0`)
```
prod          = f[Factory7_component + 0x13C]  if b[Factory7 + 0x200]==0 else 0
                (f32 productivity; recomputed per building in 0x140beeea0)
builtFields   = i[ModuleOwner_component + 0x58]  (count of built Main modules = fields/pastures)
MainLimit     = i[buildingEntry + 0x40] = asset ModuleOwner block +0x10 (MainLimit)
                (Grain Farm 1010262 = 144; Cattle 1010263 = 4; template FarmBuilding = 10)
clamp01(x)    = x < 1 ? 1 : (x > 2 ? 2 : x)        // comiss/ minss/maxss against 1.0 and 2.0
factor        = max(clamp01(prod), min(2, builtFields / MainLimit)) * min(1, prod)
amount        = (mask & 6) != 0 ? i[personRecord + 0xC]  // Amount_FertilizerOrHarvester
              : (mask & 1) != 0 ? i[personRecord + 0x8]  // Amount_RegularTractor
              :                    i[personRecord + 0x4]  // Amount_Default
count         = roundf_half_away_from_zero(float(amount) * factor)  // 0x14499c6a4
```
- Mask bits from `0x140beeea0`: bit 0 (1) = working AdditionalModule (tractor barn) alive and building entry has a VehicleSpawner VehicleType 0 (Tractor); bit 1 (2) = same with VehicleType 1 (Harvester); bit 2 (4) = working FertilizerModule (silo) alive. "Working" module = alive (`0x140ae19a0` and object `+0x58 & 1`) and own `Factory7`-like working component found (`0x140c0fe70`), not paused (`+0x200==0`) and `+0x13C > 0`.
- Shipped examples: Grain Farm 1010262 PersonSpawners `UnitClass 141674` with no amounts → amounts **8** (default) / **4** (with working tractor-barn mask); SA farms (141486, e.g. 1010329/1010331) → **12** / **6**; Arctic (142725, 114448 → UnitClass 117761) → 8/4. At `prod=1, builtFields>=MainLimit`: factor 1 → 8 (or 4 with barn active). At `prod=0` (rest) factor 0 → 0. At `builtFields=0` and `prod=1`: `min(2,0)=0`, `max(1,0)=1`, `min(1,1)=1` → still 1; only `prod<1` lowers it (e.g. prod 0.5 → 4), and prod>1 raises up to 2× / built/base up to 1.5×.
- Area person total (`0x140beeb00`): for each person slot `i[area+0xC0] += roundf(float(i[slot+8]) * qualityFactor)`, where `qualityFactor = 0x140ee4340(unitManager)` from `UnitCountFactorByQualitySetting` (shipped 0.3/0.6/1/1.2/1.5). Spawner tick `0x140bef4e0` compares active unit count of a slot against `i[slot+8]` and spawns one when below.

#### F4. `.fc` actor count per config — spawner `0x140ed4ab0` (confirmed today)
```
if (config.flags & 1) MainObject: no actor
else if (rng100() > CreateChance i[config+0xb0]): spawn 0
if MultiplyActorByDummyCount (config+0x88) non-empty:
    count = number of dummies of the named DummyRoot child group (else name lookup)
else:
    count = rng_int_inclusive(i[config+0xa8] ActorCount, max(ActorCount, i[config+0xac] MaxActorCount))
per actor index 0..count-1: StartDummyGroup selects "<name>_<index>"; asset = random GuidVariationList pair
```
Pasture: count 8 + 7 + 1 = 16. Grain `_04`: 1 (CreateChance 100); `_08`: count = dummies in `woker_static` = 1, CreateChance 50 (50 % per tile).
>
> **Job 216 / 216A, 2026-12-30:** `0x140cdaa00(rng,100)` returns 0..99, so `rng100() > CreateChance` means spawn probability **(C+1)/100** (20→21%, 30→31%, 40→41%, 50→51%, 60→61%, 100→100%). `MultiplyActorByDummyCount` group count else inclusive `[ActorCount,max]` confirmed; `.ifo` `<Sequence> Duration = maxEndTime/Speed` (reader `0x140ca9660`) refines the sequence-map source (see ANIMATION-SELECTION mark). All 40 module `.fc` of the 10 animal farms surveyed; unreferenced `agriculture_08_field_06.fc` exists.

#### F5. FarmWorker state machine — `0x1418699d0` (slot 26, +0xd0), called each 100 ms tick
Fields: `+0x10` actor; `+0x48` state byte (0 = walking/rest, 1 = working); `+0x50` work elapsed ms (i64); `+0x58` work duration ms (i64).
```
tick:
 if state == 1: elapsed += 100; next = (elapsed <= duration) ? 1 : 0
 else (state == 0): next = (vt5() == 0) ? 1 : 0       // vt5 = 0x140eec210: returns (i[actor+0x40] != -1)
 if next != state:
     ok = (next == 1) ? beginWork()   // 0x141869dc0
                     : beginWalk()    // 0x141869a80
     if !ok: 0x140c05290(actor); return 0   // sets actor+0x55=3, leaves/fades
     state = next
```
`beginWork 0x141869dc0`:
```
if actor+0x55 == 3 fail
model = 0x140c0a1a0(i[actor+0x60]); if !model fail
building = 0x140c05c90(actor); if !building fail
entry = unitManagerMap[building.assetGuid]; if !entry fail
rec = 0x140c39c00(entry, b[actor+0x54]); if !rec or i[rec+0x1c]==0 fail   // no suitable sequence
idx = rng_int_inclusive(0, i[rec+0x1c]-1)
place = rec.sequenceWords[idx]                        // 57/58/59 => work03/04/05
modelSeq = runtimeSequenceIDs[place]                  // 3002/3003/3004
if actorModelHasSequence(model, modelSeq) == false: place = 1   // idle01 fallback
if actor+0x4e != 0 or b[actor+0x59] != place:
    b[actor+0x59] = place
    if i[actor+0x70] != -1: actor.vt11(actor, oldPlace, 0)
elapsed = 0
duration = rng_float_minmax(i[rec+0x20], i[rec+0x24]) // WorkingSequenceTimeMin..Max, defaults 30000..60000 ms
if record missing/unusable: duration = 113 ms
return 1
```
`beginWalk 0x141869a80`:
```
if actor+0x55 == 3 fail; if actor+0x20==0 or q[actor+0x20]+8==0 fail
building = 0x140c05c90(actor); if !building fail
mo = building.vt3(291 ModuleOwner, 1); if !mo fail
copy vector mo+0x10..mo+0x18 (Main module handles); if empty fail
i = rng_int_inclusive(0, count-1); handle = vector[i]
obj = 0x14088a570(areaManager, handle, 127); if !obj fail
blocking = obj.vt3(274 Blocking, 1); if !blocking fail
point = 0x140c12220(q[blocking+8], ...)     // random point inside module footprint:
      // reads footprint bounds [obj+0x30]+0x80/+0x84/+0x88/+0x8c, obj pos +0x40/+0x48, yaw +0x4c
move ok = 0x141883570(behaviour, actorPos, point, class=17, 1, 2, -1.0f, 0, 0, 0, 1)
if !ok fail; return 1
```
Speed inside `0x141883570` → `0x140c06510(actor, class=17, baseSpeed=-1.0f, &outSpeed, &outSeqWord)`:
- `outSeqWord` default **37** (`walk01`); `0x14186cf20` case 17 returns 37 (`mov eax,0x25`). `outSpeed` default 0.25; `SpeedSource` word `TrafficFeedbackUnit+0x20`: 1 → `OverwriteSpeed +0x24`, 0 → `f[seq+8] × UnitScaleFactor (0.5)`, other → passed baseSpeed; FarmWorker assets use default 0 (`TakeFromCFG`) → walk speed = walk01 sequence speed × 0.5. Per-node duration `max(1, int(dist3D/speed × 1000)) ms` (`0x141bded70`).

### Shipped-data check

- **`agriculture_02_field_01.fc`** (23,539 B data13.rda), `_02.fc` (23,055 B data25.rda), `_03.fc` (23,027 B data25.rda): DummyRoot groups `cattle_standing` = 8 (`cattle_standing_0..7`), `small cattle` = 7 (`small cattle_0..6`), `Moving_Cattle` = 8 (`Moving_Cattle_0..7`); 3 FeedbackConfigs, all `ActorCount=1 MaxActorCount=1 CreateChance=100`; Multiply = `cattle_standing`, `small cattle`, empty; all GuidVariationList = GUID 1000135 `cattle` (LandAnimal, cfgs `cattle.cfg`, `cattle_var02.cfg`; `cattle.cfg` sequences 1000/1001/2000/2100 = idle/walk). Loops/valid IDs as above (`_01`: Loops 0→0, Valid [0]; `_02/_03`: Loops 0→0 and 1→0, Valid [0,1]).
- **`agriculture_01_field_01..10.cfg`** (asset 1010270 Grain Field): no `.fc` for `_01, _02, _03, _05, _06, _07, _09, _10` (folder check; `_01` search 0 files); `_04.fc` (4,892 B data8.rda) and `_08.fc` (5,121 B data8.rda) exist. `_04`: group `Field_Worker` 2 dummies `Field_Worker_0/_1`, 1 config, ActorCount 1, CreateChance 100, Multiply empty, GuidVariationList 102447 `production_generic_worker_f` (variations 0,1,2), Loops only 1→0, Valid [1,0]; `_08`: group `woker_static` 1 dummy `woker_static_0`, 1 config, Multiply `woker_static`, CreateChance 50, Loops only 1→0, Valid [1], Loop2 hide.
- **FeedbackDescription**: `assets.xml` `FeedbackBalancingModerate` 2001096: FarmFieldBuildings e.g. `Building 1010262` PersonSpawners `UnitClass 141674` (no amounts → defaults 8/4; work03;work04;work05; 30000/60000), VehicleSpawners `269771` (`VehicleType Harvester`, `ShrinksFieldsOnTouch 1`) and `25272` (`VehicleType Fertilizer`), plus 1010264, 100654, 1010265, 100655; `FeedbackBalancingSouthAmerica` 141486: PersonSpawners `UnitClass 141706` (`SA | FarmWorker`), `Amount_Default 12`, `Amount_RegularTractor 6`; `FeedbackBalancingArctic` 142725 inherits 2001096 (e.g. `Building 114448` → `UnitClass 117761` `AF | FarmWorker`). Unit classes 141674/141706/117761: `DefaultBehaviour FarmWorker`, `SpecialPathPlannerLayer FarmFields_Person` (dataset FeedbackSpecialLayer place 1, Id 3), UnitAssets e.g. 2001180 `Generic Worker 01` → `production_generic_worker_01.cfg` etc. (TrafficFeedbackUnit UnitType default Person 0).
- **properties.xml**: PersonSpawners defaults `UnitClass 0`, `Amount_Default 8`, `Amount_RegularTractor 4`, `SuitableWorkSequences work03;work04;work05`, `WorkingSequenceTimeMin 30000`, `WorkingSequenceTimeMax 60000`; VehicleSpawners defaults `Amount_BaseModulesCount 1`, `Amount_AdditionalModulesCount 2`, `DrivesRegularPattern 1`, `DrivesRectengularInGrid 1`, `VehicleType Tractor`; GlobalConfig SequenceIDs: `idle01 1000`, `walk01 2000`, `work03 3002`, `work04 3003`, `work05 3004`, `stand01 4000`.
- **datasets.xml**: FeedbackBehaviour items in place order (FarmWorker at place 7 with Id 25, FarmWorkerMotorized place 8 Id 33, INTERNAL_TransportationStreet place 18 Id 12); SequenceType places 57/58/59 work03/04/05, 74 stand01 (Id 61), 105 idleLoaded01 (Id 93), 106 walkingLoaded01 (Id 94); FeedbackSpecialLayer places Fishery 0, FarmFields_Person 1, FarmFields_Vehicle 2, Lumberjack 3, Hunter 4, CleanCanal 5.
- **Exe name tables**: `0x1452d2690` 35 names: 7 FarmWorker, 8 FarmWorkerMotorized, 18 INTERNAL_TransportationStreet; `0x1452c4020` 113 names: 0 default, 1 idle01, 2 idle02, 37 walk01, 55–73 work01..work19 (57 work03, 58 work04, 59 work05), 74 stand01, 105 idleLoaded01, 106 walkingLoaded01; `0x1452d2658` 3 names Tractor/Harvester/Fertilizer.
>
> **Job 209, confirmed/corrected 2026-12-30:** dataset `FeedbackBehaviour` places **11 = `Hunter`** (Id 29), **12 = `Prey`** (Id 30), 18 = `INTERNAL_TransportationStreet` (Id 12); places 7/8/18 confirmed; `0x1452d2690` 35 names and `0x142112c21 66 45 89 66 10` reader confirmed; `FeedbackSpecialLayer` Hunter = place **4** (Id 5) confirmed; `142762 Hunters` has no `DefaultBehaviour` (inherits `ResidencePerson`), but spawner `0x140bf4f70` forces places 11/12. Speed resolver `0x140c06510` formula and `0x14186cf20` cases 17→37, 31→38 confirmed; **add** 32→37, 33→39, 0→[1,2,3,4,74,14,15]; hunter/prey default TakeFromCFG → sequence speed × UnitScaleFactor 0.5. Full names: Hunter 11, Prey 12; death01 6, work01 55, walk02 38, walk03 39.

### Address / byte table (what code does · viewer today/not used · finds again)

Viewer today: **not used** for all rows — `rust/app/src/fields.rs` only builds `Stand` scenes for building + modules; no reader of `FarmFieldConfig`, `FarmWorker` or module `.fc` actors exists in `rust/files/src/people` (grep: nothing). `rust/app/src/plays.rs` still plays only building Mesh work/idle.

| Address · bytes (today's exe) | What the code does in the engine | Viewer | Finds again |
|---|---|---|---|
| `0x142112c21 66 45 89 66 10` (inside `0x142112aa0`) | Reader of `TrafficFeedbackClass/DefaultBehaviour`: matches string against exe table `0x1452d2690` (35 names) and stores the 0-based place (0..34) into settings `+0x10` (w[home_8+0x10]=place); `[NONE]` length 6 special-cased. | not used | bytes; string `"DefaultBehaviour"@0x1452baac0`; table `0x1452d2690` first ptr `e8 e0 2c 45 01 00 00 00` |
| `0x140eff81d 83 f8 22 0f 87 3f 0e 00` / `0x140eff82d 8b 94 81 7c 06 f0 00` / `0x140eff837 ff e2` | Unit-class behaviour chooser: bounds-checks place ≤34, loads jump-table entry from `0x140f0067c + place*4` and jumps. Table: entry 7 → `0x140f001fe`, entry 8 → `0x140f00347`. | not used | bytes; jump table `0x140f0067c` (read 140 B) |
| `0x140f001fe 33 ff 48 39 bb c8`; `0x140f0031c 48 8d 05 05 c4 29 04` | Case 7 (FarmWorker): pools and constructs behaviour object, writes vtable `0x14519c728` (`lea rax,[0x14519c728]`) after base init; fields +0x48 state etc. | not used | bytes; vtable `0x14519c728`; ctor `0x141869950` |
| `0x140f00347 48 8d 8b e0 01 00 00`; `0x140f0a0fa 48 8d 05 37 27 29 04` | Case 8 (FarmWorkerMotorized): calls `0x140f09ff0` on pool `+0x1E0`; that ctor writes vtable `0x14519c838`. | not used | bytes; `0x140f09ff0` |
| `0x140bef72b 49 2b 46 38 48 3d 10 27` | Area spawner tick: `now - buildingEntry+0x48 >= 10000 ms` gate before a motorized slot spawn (only when slot+0x29 != 0; person slots bypass). | not used | bytes; const `0x2710` |
| `0x140bef78b e8 70 00 31 00`; `0x140bef7a0 c6 45 70 00 66 83 7f 04 08`; `0x140bef829 57 c0 45 32 e4 66 83 7f 06 00` | Spawner tick: calls chooser `0x140eff800(unitManager->f0, unitRecord+4 place, 0)`; if place==8 (motorized) sets flag and uses tractor-barn module pos; branches on unitRecord+6 (UnitType of first UnitAsset; 0 = person spawn path). | not used | bytes; unit record fields +4/+6 |
| `0x140bef87b e8 d0 c3 2f 00`; `0x140bef99e e8 ed 91 c9 00` | Spawner tick: gets spawn point from `0x140eebc50` (building connection entry x/z/yaw) or falls back to building position; calls `0x141888b90` to create unit. | not used | bytes; `0x140eebc50`, `0x141888b90` |
| `0x141888dfb 48 89 47 28`; `0x141888e8b 44 88 67 54`; `0x141888ee3 48 89 78 10`; `0x141888eed ff 50 20` | Unit spawn: copies building handle to actor+0x28; stores UnitClass index at actor+0x54; binds actor to behaviour `+0x10`; calls behaviour slot 4 (`0x1418699a0`) to initialise. | not used | bytes; actor/behaviour offsets |
| `0x1418699ba c6 43 48 01`; `0x1418699df 0f b6 71 48`; `0x1418699ef 48 83 41 50 64`; `0x141869a2f e8 8c 03 00 00`; `0x141869a39 e8 42 00 00 00` | FarmWorker slot 4 init sets state=1/timer 0/duration 0; slot 26 tick reads state +0x48, adds 100 ms to work timer while state 1, and on state change calls beginWork `0x141869dc0` or beginWalk `0x141869a80`. | not used | bytes; `0x1418699d0` tick |
| `0x141869dd3 0f 84 28 02 00 00` / `0x141869aa6 0f 84 e8 02 00 00`; `0x140c052b5 41 c6 42 55 03` | `beginWork`/`beginWalk` fail when actor+0x55 == 3; `0x140c05290` marks actor leaving (+0x55=3, fade timer). | not used | bytes; leave state |
| `0x141869e24 8d 7d 71 48 85`; `0x141869e85 e8 76 fd 3c ff`; `0x141869efb e8 c0 e9 43 ff`; `0x141869f29 88 59 59`; `0x141869fd0 e8 fb f5 73 00`; `0x141869ff3 48 89 46 58` | Begin work: 113 ms fallback; looks up farm building record (`0x140c39c00`), picks suitable work sequence place, tests actor model has its SequenceIDs entry (`0x140ca88c0`), stores actor+0x59 place, draws work duration rng[min,max], stores +0x58. | not used | bytes; `0x141869dc0` |
| `0x141869ad0 ba 23 01 00 00`; `0x141869af0 e8 0b a2 9e fe`; `0x141869b47 e8 84 fa 73 00`; `0x141869b69 e8 02 0a 02 ff`; `0x141869b89 41 ff d1`; `0x141869ba6 e8 75 86 3a ff`; `0x141869d15 e8 56 98 01 00` | Begin walk: reads ModuleOwner property 291, copies module vector `+0x10`, picks random module handle, resolves object (type 127), reads Blocking 274, picks random footprint point (`0x140c12220`), calls move builder `0x141883570` class 17. | not used | bytes; `0x141869a80` |
| `0x1418838e4 e8 27 2c 38 ff`; `0x140c0654f 66 41 89 06`; `0x140c065a3 e8 78 69 c6 00` | Move builder calls speed/sequence resolver `0x140c06510`; resolver defaults out word 37 (walk01) and calls chooser `0x14186cf20` with class 17; FarmWorker default SpeedSource 0 uses CFG sequence speed × UnitScaleFactor 0.5. | not used | bytes; `0x140c06510` |
| `0x14186d112 b8 25 00 00 00 e9 5a 03 00 00` | Chooser `0x14186cf20` case 17 returns sequence place 37 = walk01 (`mov eax,0x25; jmp`). **Tool fault:** `short 0x14186cf20` printed `v8=65535` at this address; raw bytes are `b8 25 00 00 00` (37). | not used | bytes |
| `0x140c09272 80 79 59 70 0f 87 f9 04 00` | Traffic-unit sequence picker: rejects actor+0x59 place > 112 (`0x70`) or no model (`+0x70 == -1`), then resolves class→model sequence via runtime SequenceIDs table indexed by place (`+0xEA0`). | not used | bytes; place limit 112 |
| `0x140d558bf 0f 87 18 03 00 00`; `0x140d558fb e8 00 0c 00 00` | FeedbackController slot-1 event handler switch over id 0..6: event 0 calls `0x140d56500(controller,1)` to create track + start default sequence; event 1 calls `0x140d56500(controller,0)`. | not used | bytes; `0x140d558a0` |
| `0x140d56576 4d 8b bf 40 03 00 00`; `0x140d5657d 4d 85 ff`; `0x140d56580 0f 84 53 02 00 00` | Track creation: host object info `+0x340` FeedbackDefinition null → return without track; empty FeedbackConfigs also return; then calls spawner `0x140ed4ab0`. | not used | bytes; `.fc` gate |
| `0x140d57260 40 53 55 56 57 41 54 41`; `0x140d57329 e8 c2 f4 ff ff`; `0x140d57362 e8 c9 40 33 00`; `0x140d57380 e8 ab 40 33 00`; `0x140d57564 e8 27 f3 ff ff` | FeedbackController apply: resets/sets old mesh seq (`0x141069650`), calls `0x140d567f0(ctrl, plannedType, stopOld)`, then propagates to ModuleOwner modules via `0x14108b430` (slot loop when +0x3a else 0xFFFF) and to work-area objects via `0x140d56890(objCtrl, FeedbackSequenceIDs[plannedType], now+100)`. | not used | bytes |
| `0x14108b455 0f 84 71 01 00 00`; `0x14108b584 e8 f7 ba cc ff` | `0x14108b430`: loops ModuleOwner module vector `+0x10..+0x18`, resolves object, skips own-working modules/no Mesh, selects slot if arg4 != 0xFFFF; if module has FeedbackController (331) calls `0x140d57080(moduleController, plannedType==1)`; else gives module Mesh the owner sequence id via `0x141069650`. | not used | bytes |
| `0x140d570d2 0f 84 97 00 00 00`; `0x140d57178 75 05 44 0f b7 70 10`; `0x140d5721f c6 46 39 01` | Chooser `0x140d57080`: PauseMeshSequence branch; else planned type = working ? 1 (Work) : word[asset FeedbackController +0x10] DefaultFeedbackSequence; planned mesh seq = global +0xF7C if working else +0xEA4; marks pending +0x39=1 with random delay 0..20 (+0x20). | not used | bytes; `0x140d57080` |
| `0x140ccd8b6 ff 4b 20 83 7b 20 00`; `0x140ccd8c2 e8 99 99 08 00` | Holder tick (`0x140ccd830`, slot 4 of holder vtable `0x14511a048`): for each controller with pending +0x39: dec delay +0x20; at <=0 calls `0x140d57260(controller)` and clears +0x39. | not used | bytes; 0..20 tick delay |
| `0x140d567f0` inner `0x140d56867 e8 24 00 00 00`; `0x140d568c2 77 0a ba 91 00 00 00`; `0x140d568cc 72 24` | `0x140d567f0`: optional track reset (`0x14f66e120`), time = session+0x508+100 or 0, calls `0x140d56890(ctrl, FeedbackSequenceIDs[type], time)`. `0x140d56890`: requires track/enabled/FeedbackDefinition; accepts ID if ≤7 and bit in mask 0x91 (bits 0 Default, 4 Boosted, 7 RiotSpecial02) or ID in ValidSequenceIDs vector [+0x20..+0x28]; then track.vt16(track, seqID, time, 0), stores +0x18/+0x10. | not used | bytes; mask `0x91` |
| `0x140beec14 41 80 79 21 00`; `0x140beec3a f3 0f 5d f0`; `0x140beec88 83 fd 14 0f 8c` | Count function `0x140beec00`: branches person if slot+0x29==0; xmm6=min(1,prod); vehicle branch rejects builtFields<20. | not used | bytes |
| `0x140beee09 e8 f2 ad 04 00`; `0x140beee17 0f 2f d8`; `0x140beee2e 0f 28 e2`; `0x140beee4a f3 0f 5d d1 f3 0f 5f d4`; `0x140beee52 f3 0f 59 d6 f6 c2 06`; `0x140beee56 f6 c2 06 75 0a f6 c2 01`; `0x140beee60 8b 48 08 eb 03 8b 48 0c`; `0x140beee73 e8 2c d8 da 03` | Person count formula: looks up record `0x140c39c00`; clamp(prod,1,2); min(2,builtFields/MainLimit); max with clamp; × min(1,prod); selects Amount_FertilizerOrHarvester / Amount_RegularTractor / Amount_Default by mask &6 / &1; roundf to int. | not used | bytes; offsets +8/+0xC |
| `0x140beeb97 e8 08 db da 03 f3 0f 2c` | `0x140beeb00`: rounds float(slot target i[slot+8]) × quality factor `0x140ee4340` for each person slot and sums into area `+0xC0`. | not used | bytes; quality factor function |
| `0x140ee61a1 0f 83 a3 00 00 00`; `0x140ee61ba 66 89 3c 53`; `0x140ee6255 45 88 78 08`; `0x140ee625d 41 89 40 0c`; `0x140ee6265 41 89 40 10`; `0x140ee626d 41 89 40 14`; `0x140ee6275 41 89 40 28`; `0x140ee627d 41 89 40 2c` | `0x140ee43a0` person-record builder: tests parser bitset bits 0..112, writes word place into record list; copies unit-class index, three Amount_* ints, WorkingSequenceTimeMin/Max into returned record offsets +0/+4/+8/+0xC/+0x20/+0x24. | not used | bytes; record layout |
| `0x142233a3c e8 ff cd e5 fd`; `0x142233a4f e8 ec cd e5 fd`; `0x142233a62 e8 d9 cd e5 fd`; `0x142233a75 e8 c6 cd e5 fd`; `0x142233b30 49 63 c4 48 8b 34 c1`; `0x142233bf8 49 09 50 10` | `0x142233a00` PersonSpawners parser: tag readers for UnitClass/Amount_Default/Amount_RegularTractor/Amount_FertilizerOrHarvester into +0/+4/+8/+0xC; SuitableWorkSequences token lookup in 113-name table `0x1452c4020` by place and bitset OR at +0x10. | not used | bytes; strings `0x1452ee9a0/990/9d0/9b0/700` |
| `0x14108c941 41 b7 01`; `0x14108c96d c7 44 24 68 01 00 00 00`; `0x14108ca0a 0f 84 8b 03 00 00`; `0x14108cab9 48 89 39 48 83 46 18 08` | ModuleOwner registration `0x14108c8d0`: only category 0 (Main = fields/pastures) sets insert flag and pushes module handle `q[moduleObj+0x28]` into ModuleOwner runtime component vector `+0x10..+0x18`. | not used | bytes; category switch |
| `0x140ed4bab e8 70 9d 17 ff`; `0x140ed4c2f e8 ac 6a 15 03` | `.fc` spawner `0x140ed4ab0`: reads MultiplyActorByDummyCount string at config+0x88 (resolves DummyRoot group dummies) else rolls uniform [ActorCount+0xa8, max(ActorCount, MaxActorCount+0xac)]. | not used | bytes |

### Leads confirmed / WRONG (2026-12-29)

- **CONFIRMED** `ANNO1800-OBJECT-STATE-MAP.md` Job 96h/Job 126 (lines 712–724): `0x142233a00` PersonSpawners tags/offsets, `0x140beec00` person/vehicle count formulas and mask-bit amount choice, `0x140bef4e0` spawner tick and `0x141888b90`; **refined**: the 10 s gate `now - entry+0x48 >= 10000 ms` applies only to non-person slots (`slot+0x29 != 0`, motorized); person farm hands have no 10 s gate. `0x140beeb00` multiplies each person slot target by quality factor `0x140ee4340` when summing area total `+0xC0`.
- **WRONG (as already noted by checks at line 1211; re-confirmed today):** `ANNO1800-OBJECT-STATE-MAP.md` lines 1078 and 1107 say `INTERNAL_TransportationStreet = dataset FeedbackBehaviour 12` / case 12; 12 is only the item's Id, its **place is 18**. `0x142112aa0` stores/reads the place in exe table `0x1452d2690`; `0x140eff800` jump table entry 18 = `0x140effe40` (not case 12). Case 7 = FarmWorker (Id 25), case 8 = FarmWorkerMotorized (Id 33).
- **CONFIRMED** `feedback-actors-timing.md` §4.1 spawner spawn rule (MultiplyActorByDummyCount / ActorCount..MaxActorCount / CreateChance) as read in `0x140ed4ab0` today; §19.2 event handler `0x140d558a0` ids 0/1 calling `0x140d56500`; §19.3.4 0..20 tick delay (`0x140d57080` → `0x140ccd830` → `0x140d57260`); §19.3.7 modules via `0x14108b430` → `0x140d57080(moduleController, working)`.
- **CONFIRMED** `assets-and-packages.md` Job 84: grain field 1010270 has `.fc` only for variations `_04.fc` (4,892 B) and `_08.fc` (5,121 B), none for `_01` (and folder search shows only those two); `agriculture_02_field_01..03.fc` all exist (23,539 / 23,055 / 23,027 B). New beyond Job 84: the `_04/_08` loops map only Work (1), `_08` has Loop2 hide, `_04` `ValidSequenceIDs=[1,0]`, `_08` `[1]`.
- **CONFIRMED** `ANNO1800-ANIMATION-MAP.md` job 106(c): module propagation `0x14108b430` / `0x140d57080` / work-area loop `0x140d57564`; `0x140d57260` unchanged.
- **CONFIRMED 2026-12-29 (Job 151, `animation-and-feedback.md`):** the grain field `_04`/`_08` `.fc` actors and the farm's FeedbackController are independent of the crop Y-scale; the crop scale is driven only by `AreaFeedbackManager+0xe8` (`0x140efbfd0`) and `AllowYScale` (`0x141cc49c0`, opcode 0x58), fed by a `ShrinksFieldsOnTouch` harvester touching the tile (`0x14186a2f0` → `0x140efb530`).
- **Tool fault:** `short 0x14186cf20` at `0x14186d112` printed `v8 = 65535 (0xffff)`; raw bytes are `b8 25 00 00 00 e9 5a 03 00 00` = `mov eax,0x25` (37 = walk01), consistent with `0x140c06510` default word 37 and job 126 notes.

### UNKNOWN / not checked

- Which engine event emitter sends controller slot-1 ids 0/1 to `0x140d558a0` (event id names UNKNOWN in §19.2); track creation for a module is proven whenever that handler calls `0x140d56500`, but the caller of the event was not traced.
- External caller period of holder tick `0x140ccd830` (job 19: 0..20 ticks; 100 ms INFERRED; today's short confirms `0x140d57260` call and `dec +0x20`).
- Exact semantics/name of actor `+0x55 == 3` leave state and the `0x140c05290` fade timer (sets +0x55=3, adds timer from 1300 ms constant `0x514` and `f1`; called from removal in `0x140beeea0` at `0x140bef3f6` and on failed state transition; only "leaves/fades" inferred).
- `0x140eebc50` returns a random entry of a building's path-layer entry list (fields `+0x14/+0x18/+0x1c` = x,z,yaw); the map/layer key 1576 vs 1640 and unit-type byte `unitManager+0x624e8` meaning were not fully decoded; spawn at farm building position is proven fallback.
- For grain field `_04.fc`: whether its actor stays at last pose when the farm stops (no Default loop key and no Loop2) was not observed; `_08.fc` has Loop2 with hide at +20 ms.
- Farm worker walk speed numeric value: formula proven via `0x140c06510` (CFG walk sequence speed × UnitScaleFactor 0.5); the worker cfg's sequence speed float was not extracted; no game frame observed.
- Only grain field 1010270 and cattle pasture 1010271 were checked in shipped data; other farm fields/pastures (sheep, pig, hops, cotton, etc.) were not surveyed for sibling `.fc` or variations.
- Scratch `job146` deleted; no repository files were edited.
