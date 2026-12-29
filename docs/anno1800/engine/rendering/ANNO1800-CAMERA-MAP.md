# Anno 1800 camera map

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [View matrix](#view-matrix)
- [Projection](#projection)
- [Up axis and vertex path](#up-axis-and-vertex-path)
- [camera.xml](#cameraxml)
- [engine.ini reader and code defaults](#engineini-reader-and-code-defaults)
- [Shipped enginesettings XML](#shipped-enginesettings-xml)
- [Camera sequences](#camera-sequences)
- [Camera shake (2026-12-26, installed Anno1800.exe)](#camera-shake-2026-12-26-installed-anno1800exe)
- [Window, input and options leads (from old camera/window/input doc)](#window-input-and-options-leads-from-old-camerawindowinput-doc)
- [Camera object BADV (engine type id 10) and SessionCameraManager RFP (job 50, installed exe, 2026-12-27)](#camera-object-badv-engine-type-id-10-and-sessioncameramanager-rfp-job-50-installed-exe-2026-12-27)
<!-- contents: end -->

**Which viewer.** Names like `Dx12Viewer`, `RO-...` and files ending in `.cs` belong to the old viewer (IslandEditor), which is not in this project.
What does that work today: `rust/app/src/camera.rs`.

Camera view, projection, presets (camera.xml), camera sequences, engine.ini reader/defaults and shipped enginesettings XML in Anno1800.exe. Findings migrated from Old docs;
labels are as recorded there. Old-doc labels are leads until re-confirmed in the exe (AGENTS.md 3).
Source keys: A18 = Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md, A17 = Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md,
EC = Old docs/E/ENGINE-CAMERA.md.

## View matrix

- Camera is LH end to end, Y up, no world flip — [PROVEN] — src: A18:71-86
- View builder 0x141fb18e0 = D3DXMatrixLookAtLH: z = normalize(target-eye), x = normalize(cross(up,z)), y = cross(z,x), translation row (elements 12..14) = -dot — [PROVEN] — src: A18:90-96; EC:38-70 (decompiled)
- Camera matrix update 0x141c79ff0 calls the view builder at 0x141c7a14e with roll +0x2c, eye +0x08, target +0x14, up +0x20; result to +0x150 at 0x141c7a16b — [PROVEN] — src: A18:98-108; EC:72-88
- Camera object: view +0x150, previous view +0x1d0, proj +0x210, view x proj +0x2d0 — [PROVEN] — src: A18:110-111; EC:72-88
- camera+0x2d0 bound as matrix slot by bind record 0x141d327f0; mapping to cbCamera cMtxViewProj (constants.fxh:226) by elimination only — [INFERRED] — src: A18:1506; EC:389-393
- MUL(a,b) = mul(a,b) (defines.fxh:321) — [PROVEN] — src: A18:165

## Projection

- Projection builder 0x141c6d430 called from 0x141c7a1ae with RDX = camera+0x130; result copied to camera+0x210 (0x141c7a1ba) — [PROVEN] — src: A18:115-116; EC:94-96
- Param block (ctor 0x141c78f00): +0x130 flags (bit0 aspect from viewport, bit1 far from quality tier, bit2 ortho) = 0; +0x134 fov 0x3f490fdb (pi/4); +0x138 near 0.5; +0x13c far 1000.0; +0x140 aspect 1.3333; +0x144 ortho width 100; +0x148 dmin 0; +0x14c dmax 1 — [PROVEN] — src: A18:118-127; EC:98-109
- Far per tier: 0x141c7a126 MOV ECX,[RAX+0x90]; 0x141c7a12c MOV [RSI+0x13c],ECX — [PROVEN] — src: A18:123, 1479; EC:98-109
- Perspective branch (0x141c6d4d8): fov*0.5 (0x14550d700 = 0.5), cos 0x144999cf0, sin 0x14499aa00, cot 0x141c6d628, M34 = +1 at 0x141c6d67f, sign mask 0x14550f8c0, M44 from zero globals 0x1462da274..0x1462da2ac; depth [0,1] LH — [PROVEN] — src: A18:129-145; EC:111-141
- Perspective branch is taken by `TEST CL,0x4; JZ 0x141c6d5ba` at 0x141c6d4d8 (flags bit2 clear). Hexdumped constants: 0x1462da270 zero globals (unused matrix elements), 0x14550d6f8 = 0.5f, 0x14550d860 = 1.0f, 0x14550d678 = 0.375f, 0x145108560 = "Presets\0Fov" — [PROVEN (old doc, A)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-CAMERA.md:111,413-415
- Matrix rows: [cot/aspect,0,0,0] [0,cot,0,0] [0,0,(dmax-dmin)*far/(far-near)+dmin,1] [0,0,-(far/(far-near))*near*(dmax-dmin),0] — [PROVEN] — src: A18:129-145; EC:129-134
- Ortho branch 0x141c6d4e1 (0x141c6d528 element15 = 1) not taken by the island camera; writer of bit2 elsewhere not searched — [PROVEN] / [NOT FOUND] (EC: UNKNOWN) — src: A18:144-146, 1507; EC:143-146
- terrain.fxh:574-576 "infinite z-plane" comment is stale; projection is finite — [PROVEN] — src: A18:146-147, 1479; EC:148-151

## Up axis and vertex path

- Up = (0,1,0) from ctor: camera+0x20 high dword DAT_14550d868 = 0x3f800000 (1.0f, also the normaliser in 0x141c79520); default eye (100,100,0), target 0 — [PROVEN] — src: A18:150-157; EC:159-173
- Shaders: terrain VS vsTerrain (terrain.fxh:538); UNPACK_POSITION scale (cTrnUnitScale,1/256,cTrnUnitScale), bias Y -128 (functions_terrain_internal.fxh:8); IslandPositionToWS rotates xz, y untouched (functions_terrain.fxh:605-614); PositionPS = MUL(float4(posWS,1), cMtxViewProj) (terrain.fxh:580); ApplyIslandMirroring per patch via cTrnChunkOffsetFlip.zw (terrain.fxh:158-180) — [PROVEN (shipped shader)] — src: EC:179-198
- cTrnIslandMatrix0/1 (constants_terrain.fxh:34-35): CPU-side writer not located — [NOT FOUND]; determinant +1 — [INFERRED] — src: EC:380-388

## camera.xml

- data0.rda data/config/game/camera.xml (3,062 B, 71 lines): Presets ID -1..14, Height 10..135, Pitch 0.875, MinPitch -0.375, MaxPitch 1.40, Fov 0.675..0.50; Settings MinZoomPreset -1, MaxZoomPreset 14, DefaultPreset 9, ZoomDuration 400, ZoomSensivity 1, MouseRotSpeed 0.1, MinFromHeight 5.0, MinTerrainDistance 2.0; preset 9 Height 60 Pitch 0.875 Fov 0.55 — [PROVEN] (data) — src: A18:174-182; EC:207-216
- Live file.db copy (6,563 chars): `<Normal>` presets -1..21, `<Simple>` 1..4; preset attrs Height, Pitch, MinPitch, MaxPitch, Fov, ExtendedZoom, EdgeScrollingSpeed, GamepadPanningSpeed, WorldMapTransition; per-mode `<Settings>` incl. Drift*, HeightSoftness, Gamepad* keys — [PROVEN] (data) — src: A17:594-601
- camera_2kmap.xml, camera_region_view.xml are in data0.rda but not in the live file.db index — [NOT FOUND] — src: A17:602-603
- CONTRADICTION zoom range: MaxZoomPreset 14 / Height 10..135 (quoted file) vs viewer -1..20 / Height 10..275 / Fov 0.675..0.46; likely data0.rda vs file.db copies; unresolved — [UNKNOWN] (both sides recorded) — src: A18:177, 241-242, 1480, 1508; EC:210-211, 331-332
- Reader 0x140b502e0 writes record +0x1c ID, +0x20 Height, +0x24 -Pitch, +0x28 -MaxPitch, +0x2c -MinPitch, +0x30 Fov ("Fov" at 0x145108568); MouseRotSpeed into settings +0x24 — [PROVEN] — src: A18:185-187, 1503; EC:218-229, 371
- 0x1413e57d0 (called via 0x1413e4fd0) preset -> camera state: eye = focus - dir_xz*Height, horizontal direction only (0x1413e5a79, 0x1413e5a81, 0x1413e5a85, 0x1413e5a46; y lane x zero at 0x1413e5abc) — [PROVEN] — src: A18:189-193; EC:231-237
- Pitch -> eye elevation mapping — [UNKNOWN]; from horizon (50.1 deg) vs from vertical (39.9 deg) not proven, horizon reading — [INFERRED] — src: A18:193-198, 1504, 1509; EC:249-254
- No azimuth in camera.xml or the preset record — [NOT PRESENT] (EC: PROVEN) — src: A18:195; EC:243-247
- Yaw sign — [UNKNOWN]; console camera.rotateLeft/Right handler 0x14030cf20; CCameraControlFree update state+0x30..0x38 — src: A18:1503; EC:249-254, 342-343, 368-379
- MinFromHeight / MinTerrainDistance consumers — [NOT FOUND] — src: A18:245-246, 1507; EC:249-254
- Other decompiled functions: 0x141c79520 (set view), 0x141603880/0x141603960 (cameraFOV), 0x1402ad140, 0x1415d8680, 0x1415d8920, 0x140361240, 0x141c612b0 (roles unstated); camera key names 0x1452b5380; input action names 0x1454d19c0; no rd3d camera class name — [LEAD (old doc, unconfirmed)] — src: A18:257-264; EC:406-415

- data/config/game/camera.xml resolved via file.db (live archive copy 6,563 chars; data0.rda copy 3,062 chars): <Normal> presets ID=-1..21 and <Simple> presets ID=1..4, each Height, Pitch, MinPitch, MaxPitch, Fov, ExtendedZoom, EdgeScrollingSpeed, GamepadPanningSpeed, WorldMapTransition; one <Settings> per mode: MinZoomPreset, MaxZoomPreset, DefaultPreset, ZoomDuration, ZoomSensivity, MouseRotSpeed, MinFromHeight, MinTerrainDistance, DriftFriction, DriftAmplifier, DriftDurationFactor, DriftEpsilon, HeightSoftness, GamepadRightStickThreshold, GamepadPanBoostSpeedMultiplier, GamepadPanAcceleration, GamepadPanDeceleration, GamepadZoomSpeed, GamepadZoomAcceleration, GamepadZoomDeceleration, GamepadYawSpeed, GamepadPitchSpeed — [PROVEN (game data)] — src: Old docs/E/ENGINE-SETTINGS-MENU-DATA.md:219-238
- camera_2kmap.xml and camera_region_view.xml exist in data0.rda but not in live file.db index — [PROVEN (game data)] (CONFLICTING label: A17 line above says NOT FOUND) — src: Old docs/E/ENGINE-SETTINGS-MENU-DATA.md:240-242
- Exe: camera.xml literal 0x1450e0d30 returned only as fallback by GetCameraConfigPath 0x1408f1ff0; no reader of the path found (see ENGINE-SEQUENCE-CONFIG) — [NOT FOUND] — src: Old docs/E/ENGINE-SEQUENCE-CONFIG.md:211-224
- Old viewer EngineCameraPreset applied only presets, zoom bounds, FOV, pitch limits, zoom duration — [LEAD (old doc; viewer state)] — src: Old docs/E/ENGINE-SETTINGS-MENU-DATA.md:244-246

### Viewer notes (old)

- Viewer mirror was RH vs LH; LH port (Camera.cs:216-239) removed it; old "LH test did not reproduce layout" corrected — [PROVEN] — src: A18:200-208, 1477
- Viewer rules: Height/cos(Pitch) radius, yaw 0 + RenderOmission, near/far precision (Camera.cs:201,210); drift/height softness/gamepad read but not applied — [LEAD (old doc, unconfirmed)] — src: A18:210-249; A17:603-605

## engine.ini reader and code defaults
- Ini reader FUN_140a6f7a0 (0x140a6f7a0..0x140a70566, straight-line) reads 51 keys in 8 sections (44 via lea r8/lea rdx pairs + 7 hand-parsed); section strings FileSystem 0x1450ff3a8, RenderEngine 0x1450fb430, Window 0x1450ff67c, "Gameplay - default values" 0x1450ff830, Sound 0x1450ff7f8, UI 0x145053030, Capture 0x1450ff778, Debugging 0x1450ff9b8; section enter 0x1400c3940 — [PROVEN] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:42-59
- Called from ini loader 0x140a6e1a0 (vtable 0x1450fb458 slot 3; slots 0x140a6d7f0, 0x140a6e4d0, 0x140a70930, 0x140a6de00) after parse 0x140a6e181 call 0x1400c34f0, and from from-string loader slot 1 0x140a6e4d0 at 0x140a6e65b; "engine.ini" wide literal 0x145050450 (used 0x140a718e3) — [PROVEN] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:61-65
- Accessors are direction-polymorphic (doc+0x18 read flag); key-exists 0x1400ad8e0; absent key -> output not written so ctor default FUN_140a6d1a0 (0x140a6d1a0..0x140a6d7d7) survives; bool 0x1400c4110 (absent je 0x1400c41f5; type tag cmp [rax+0xe],0xa sete -> present non-bool stores false at 0x1400c415d); u32 0x1400c3ae0 (je 0x1400c3b76; no type test 0x1400c3b2e); H u32 0x1400c3da0 (save helper 0x1400c6060 vs 0x1400c5ff0); S narrow string 0x1400c3e50; W wide string 0x1400c3fb0; same accessors write in save direction (0x1400c3b5b..0x1400c3b71), writer caller not traced — [PROVEN / UNKNOWN writer] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:67-99,366-368
- Key table (offset in ini object / reader / ctor default / ctor store): FileSystem.InitFileVersion +0x2d8 U 16 (0x140a6d376); FileSystem.PreferLocalFiles +0x08 B false (0x140a6d380); RenderEngine.Adapter +0x0c U 0 (0x140a6d383); RenderEngine.DeviceType +0x10 S "DX11" (0x14509db68, 0x140a6d3a0/0x140a6d3aa); PreloadConfigs +0x30 true, EnableShaderCache +0x31 true (0x140a6d3af word 0x101); DisablePublicShaderCache +0x32 true (0x140a6d3c2); EnablePropLoading +0x33 true, LoadRenderDocDLL +0x34 false, DisableTMMU +0x35 false, EnableAnimationPruning +0x36 false (0x140a6d3b5 dword 1); EnableGeneratedConfigs +0x37 true, LightBoundToCamera +0x38 true (0x140a6d3bc word 0x101); Window.ScreenXSize +0xe8 / ScreenYSize +0xec = desktop client rect at construction (GetDesktopWindow 0x140a6d3fb, GetClientRect 0x140a6d409, stores 0x140a6d417/0x140a6d425); RefreshRate +0xf0 0 (0x140a6d3eb); FullscreenType +0xf4 1 (0x140a6d3f1); NoWindowFrame +0xf8 false, Resizeable +0xf9 true (0x140a6d42b word 0x100); Window.Gamma +0xfc inline f32 1.0 (0x140a6d434); Gameplay.TextLanguage +0x100 W "English" ([0x1452d0f60]=0x1450516b8, 0x140a6d452, UTF-8->UTF-16 0x140057310); AudioLanguage +0x120 W same (0x140a6d461..0x140a6d578); ExtendedCameraDistance +0x140 false (0x140a6d58f); AutoSaveInterval +0x144 inline 0 (0x140a6d596); DefaultStampsWritten +0x148 false (0x140a6d59c); Sound.Master/Music/UI/Voice/SFXVolume +0x14c/+0x150/+0x154/+0x158/+0x15c inline 100 (0x140a6d5a3..0x140a6d5cb); Sound.SoundAPI +0x160 W "Default" (0x140a6d5f6); UI.UseHighResUITextures +0x180 false, Capture.Autostart +0x181 false (0x140a6d602); Capture.FixedFPS +0x184 U 30 (0x140a6d60b); Capture.Prefix +0x188 W "Frame_" (0x140a6d636); Capture.Format +0x1a8 W "bmp" (0x140a6d663); Capture.VideoCompression +0x1c8 H 100 (0x140a6d66f); Capture.ScreenshotFormat +0x1d0 W "jpg" (0x140a6d69a); Debugging.EnableFailureHighlighting +0x1f0 false (0x140a6d6a6); FailureConfigFileName +0x1f8 "data/graphics/effects/failure/failure_config.cfg" (0x140a6d6ce); FailureTextureFileName +0x218 ".../failure_texture.png" (0x140a6d6f5); EnableTestDataHighlighting +0x238 false (0x140a6d704); TestDataTextureFileName +0x240 ".../test_data_texture.png" (0x140a6d728); TestDataConfigFileName +0x260 ".../test_data_config.cfg" (0x140a6d751); TestDataConfigColor +0x280 H 0xFF00FFFF (0x140a6d760); EnableFindHardcodedStringMode +0x284 false, GetTextsFromToolOne +0x285 false (0x140a6d771); DebugInfoServerPort +0x288 H 1800 (0x140a6d77a); DebugInfoServerName +0x290 W "Anno 7" (0x140a6d79f); PauseCallInThreadDuringLoading +0x2b3 false (0x140a6d7ae dword 0x1000101 at +0x2b0); DisableInputWhenClientIsNotFocused +0x2b4 false (0x140a6d7b8) — [PROVEN] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:93-153; research/anno1800/old-docs/engine/engine-settings-defaults.tsv
- InitFileVersion upgrade path: 0x140a6e1a5 cmp [rsi+0x2d8],0x10; je 0x140a6e2fb; else 0x140a6e1c4 call 0x140a6f1c0 then re-enter vtable slot 1 (0x140a6e1d3) — [PROVEN] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:155-161
- Correction: older docs (ENGINE-SETTINGS.md, RD3D-CONFIG-KEYS.md) gave DeviceType default "DX12"; ctor stores "DX11" (0x140a6d39a mov r8d,4; bytes 44 58 31 31 00 at 0x14509db68); live "DX12" is user value. Hand-parsed keys are Gamma plus five Sound.*Volume and Gameplay.AutoSaveInterval (0x140a6fcd7, 0x140a6fd8b, 0x140a6fe4b, 0x140a6ff0b, 0x140a6ffcb, 0x140a6fbbe) — [PROVEN correction] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:372-385
- RenderEngine.QualitySetting: FUN_140a70370, index at +0x3c, default 2 (0x140a6d3c6); ini value is a preset name looked up in char* table 0x145e64f08 (Low, Medium, High, VeryHigh, UltraHigh, Custom) via 0x140a703b7/0x140a703bf, key "QualitySetting" 0x1450ffad0 read by 0x1400c3fb0 at 0x140a703d3 — [PROVEN] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:253-263
- Tier keys: FUN_140a70580 called 6x from FUN_140a6f7a0 (0x140a6f939) with preset index; preset name = section name (0x140a705b0); reads 13 byte keys from name table 0x145f046a0 into 13-byte array at cfg+0x40+i*0x18 plus u32 at cfg+0xd0+i*4; key addresses Water 0x1450763a8, Lighting 0x14515fb68, Shadow 0x14515feec, Terrain 0x145075338, Texture 0x14515fb18, Anti-Aliasing 0x1451e9100, SMAA 0x1451e90f8, Shader 0x14515fb3c, PostEffects 0x1451e9118, VSYNC 0x1451e9110, Object 0x1450ea090, ViewDistance 0x14515fe80, FSRUpscaling 0x1451e9138, FeedbackQualityLevel 0x1450ffab8; clamp vs 0x1451e3780 (0x140a706c1, store 0x140a706d8) — [PROVEN] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:265-291
- FeedbackQualityLevel read at 0x140a707df; if != 0xff and slot 12 (FSR) still 0 (0x140a7085f) 0..5 selects 1/2/5/0 via jump table 0x140a7086a..0x140a7088f writing [rdi+0xc] — [PROVEN (mapping as written; 6 inputs vs 4 outputs unclear)] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:291-294
- Per-preset defaults FUN_140a6ee10 (6 calls from ctor at 0x140a6d3d6): Low slots 0..11 = 0,0,0,0,0,1,1,0,0,1,0,0, +0xd0=0; Medium all 1, +0xd4=1; slot 12 not written; presets 2..5 not read — contradicts ENGINE-SETTINGS-BINDINGS.md claim that ctor writes only 0x7fffffff sentinel and engine does not seed presets — [PROVEN (Low/Medium) / UNKNOWN 2..5 / contradiction] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:296-299,350-352; ENGINE-SETTINGS-BINDINGS.md:51-55
- Ini object DAT_1462bc270 and rd3d::CEngineSettings DAT_1462bc5e8 have no common caller found (settings -> renderer link open) — [UNKNOWN] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:23-25,364-365
## Shipped enginesettings XML
- default.xml (3,863 B, SHA-256 F20C7280...A9AE0C4) and extended.xml (3,868 B, SHA-256 B3591EF0...C580299F): one <ViewDistance> with QualityLevel0..4, 13 leaf keys each (8 scalars + LODDistances LOD0..LOD4), 65 numbers; vocabulary EngineSettings, ViewDistance, QualityLevelN, 8 field names, LODDistances, LODn; no engine.ini key appears — [PROVEN (game data)] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:165-179
- XML reader FUN_141c72190: ViewDistance obj+0x00 (key 0x14515fe80, accessor 0x140090960 at 0x141c721c2), ObjectViewDistance +0x08 (0x1451e9028), ClusterStartDistance +0x10 (0x1451e9058), ClusterViewDistance +0x18 (0x1451e9040), TerrainCacheSizeFactor +0x20 (0x1451e9088), DClusterCacheSizeFactor +0x24 (0x1451e9070), MinimumObjectSizeInPixels +0x28 (0x1451e90c0), PropFadeDistanceMultiplier +0x2c (0x1451e90a0), LODDistances (0x1451e90e8) array +0x30 with "LOD%d" 0x1451e90dc (0x141c72283); +0x91 direction flag check 0x141c722a1; gaps +0x04/+0x0c/+0x1c unaccounted — [PROVEN / UNKNOWN gaps] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:181-204,353-355
- Caller loop 0x141c3537a formats "QualityLevel%d" (0x1451e3a80, formatter 0x1400514d0), struct base [r13+0x198]+r14 (0x141c35390), calls reader at 0x141c35416 only if level found (0x141c35409); LOD loop only if LODDistances node (0x141c7225c call 0x14008c250); caller init of struct not traced — [PROVEN / UNKNOWN init] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:198-204,356-359
- File choice in 0x141c3f7b0 (named CRenderEngine::Create here, LoadEngineSettings in ENGINE-SEQUENCE-CONFIG): movzx ecx,[rsi+0xe5] (0x141c3f81f), test cl,2, cmovne -> extended.xml else default.xml — [PROVEN / naming contradiction] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:206-218
- default.xml values L0..L4: ViewDistance 450/500/550/650/750; ObjectViewDistance 375/425/450/525/600; ClusterStartDistance 180/180/190/200/200; ClusterViewDistance 400/450/500/575/675; TerrainCacheSizeFactor 1.05/1.15/1.25/1.40/1.55; DClusterCacheSizeFactor 1.00/1.10/1.20/1.40/1.60; MinimumObjectSizeInPixels 12/12/10/8/6; PropFadeDistanceMultiplier 120/50/30/20/20; LOD0 0/0/20/20/30; LOD1 0/20/40/50/60; LOD2 40/40/70/90/100; LOD3 110/130/150/180/200; LOD4 375/425/450/525/600; extended.xml ViewDistance L4 1250 — [PROVEN (game data); must be read from data at run time] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:216-240
- Viewer print rule for absent ini keys (NOT FOUND + code default + ctor address) and old EngineIni.cs note — [LEAD (old doc; viewer policy)] — src: Old docs/E/ENGINE-SETTINGS-DEFAULTS.md:309-344

## Camera sequences

- Bindings session.startSequence(id), Anno6.GameEvents.onCameraSequenceEnd, event.OnCameraSequenceEnd; exe strings startSequenceByAsset, startIslandSequence, recordCameraSequence, forceSequenceCamera; CameraSequenceEventIdentifier.cameraSequenceID — [PROVEN] (data) — src: A18:273-283
- Benchmark ids 7..14 (postcard, medium, far, close, zoomout, close_v2, medium_v2, far_v2) — [LEAD (old doc, unconfirmed)] — src: A18:284-286
- camera_sequences.bin: 8 file.db paths, all tombstones (Flags & 8) — [PROVEN] (data) — src: A18:288-289, 1481
- .a6cam: meta_background_camera.a6cam live (6,764 B), six strategic_view *.a6cam tombstones; one shipped sequence, id 2 — [PROVEN] (data) — src: A18:289-293
- .a6cam = FileDB v1 (u16 tag ids, 0 = close, >= 0x8000 attribute with 7-bit varint length; tail i32 dictionary offset; dictionaries name\0 u16 id) — [PROVEN] (data) — src: A18:295-302
- Vocabulary tags CameraSequence, CamerasAtTime, Cam, AllKeyframes, Asset, SequenceAction, Action, animationStarts; attrs Name, SequenceID, Length, AnchorPos, CamCount, AssetCount, ActionCount, ID, Time, Value, TangentIn, TangentOut, Interpolation, ManualTangentMode, GUID, id, variation, ActionType, TimeTick, Begin, TextureFilename (stated counts 9/19 do not match the lists 8/21) — [PROVEN] (data) — src: A18:304-307
- Content: "Sequence 2", id 2, 725 ms; CamerasAtTime u32 178,5; AnchorPos zero; 1 Cam (ID 5), 6 keyframe channels (Time u32, Value f32, TangentIn/Out 2xf32, Interpolation u8, ManualTangentMode u8); Assets GUID 1000290, 1000291 (animationStarts 0,0,725,3000); 6 SequenceAction ActionType 2 vignette overlays; stale F:\Projekte\ANNO6 paths — [PROVEN] (data) — src: A18:309-324
- Channel order — [NOT FOUND]; 3 position + 3 rotation — [INFERRED] — src: A18:323-326, 1510
- 27 live scenario Lua scripts (7,748 B; dlc10/11/12, eoy21) drive session/weather/fx state; Python copies are tombstones; data\script\flow framework is template-only — [PROVEN] (data) — src: A18:348-362

## Camera shake (2026-12-26, installed Anno1800.exe)

- **No asset tag** like 117's `CameraShakeConfig`: no `CameraShakeConfig` string in the exe and no such tag in the config files
  (`docs/shared/fixes/app-and-tools.md`: NOT PRESENT). The engine has two things instead: a **camera-sequence action** named
  `Camera Shake`, and a script/console command `startCameraShake` — [PROVEN].
- **Reader of the sequence action.** The `CameraSequence` serializer 0x141408a50 reads its actions in 0x141408a50..0x141409828
  through 0x14140f890 (`SequenceAction`, `ActionType` at 0x14516eaf0/0x1450f5b80) and calls the factory
  0x14140ee20(ecx = action-type index, rdx = ...). Factory switch (0x14140ee20..0x14140ee5a): ecx 0 → generic class
  vtable 0x14516c290; 1 → `Depth Of Field` (0x14516eb60); 2 → `Scene Overlay` (0x14516c488); 3 → **`Camera Shake`**
  (branch 0x14140ef21, name 0x14516eb50 copied at 0x14140efb1); 5 → `Motion Blur` (0x14516eb20); any other value returns null —
  [PROVEN]. The one live shipped `.a6cam` (`meta_background_camera.a6cam`) has six `SequenceAction` of ActionType 2
  (`Scene Overlay`, old doc §Camera sequences lines 83–86), so it carries no Camera Shake action.
- **The Camera Shake action object** (0x68 bytes; main vtable 0x14516fc30, secondary vtable 0x14516fb70 stored at +0x20):
  - **Reader** (main vtable slot 1: 0x14140e4c0 → 0x14140e950): reads the integer attribute `ID` (0x14506f2d8) into +8 (default 0)
    with 0x1400997c0, `TimeTick` (0x14516e980) into +0x10 (default -1) with 0x140099720; then the base reader 0x14140ae60 on the
    +0x20 subobject reads `Begin` (0x14516ea34) into +0x30 (default 0), `Length` (0x14516e760) into +0x34 (default 0),
    `AllKeyframes` (0x14516e9c8, reader 0x141411560) into the keyframe tracks at +0x28, `BreakableFirstLastTangents` (0x14516e9d8)
    into +0x38 and `SameWeightFirstLastTangents` (0x14516e9a8) into +0x40. 0x140099720/0x1400997c0 are attribute readers/writers:
    they look the tag name up in the bag (direction byte at bag+0x40: 1 = read from bag+0x50, 0 = write) through 0x14009c2d0 and
    take the integer when the entry kind is 4, else write the default — [PROVEN].
  - **Tracks:** vtable 0x14516fb70 slot 2 (0x140401a50) is `mov eax,2; ret` = two tracks. Slot 8 (0x14140e510) returns pointer
    0x14516fb60 = two default floats `1.0f` and `2.0f` (bytes `00 00 80 3F 00 00 00 40`); slot 9 (0x14140e520) returns name table
    0x145e78300, whose first two entries are `Amplitude` (0x14516eb30) and `Frequency` (0x14516eb40). Track 0 = **Amplitude**
    (default 1.0), track 1 = **Frequency** (default 2.0) — [PROVEN]. Each track is a 0x18-byte `std::vector` of 0x28-byte
    keyframes (time int ticks at +8, value float at +0xC, tangents +0x10..+0x1C, interpolation byte +0x20), sampled by 0x14140aa20
    (returns xmm3, the track default, when the vector is empty, 0x14140acfb..0x14140ad0d) — [PROVEN].
  - **Per-frame tick** (main vtable slot 4, +0x20 = 0x14140e9d0, shared by all action types: it appears in vtables 0x14516c418,
    0x14516fc50, 0x14516fd90, 0x14516fe10, 0x14516fee8). Its second argument rdx points to the sequence state:
    [rdx] = 0x40-byte camera pose (eye +8, target +0x14, up +0x20, scalar +0x2C, forward +0x30), [rdx+0x10] float,
    [rdx+0x14] float playhead in seconds, [rdx+0x18] byte. The tick converts Begin (+0x30) and Begin+Length (+0x34) to seconds at
    60 ticks/s (1/60 = 0x14550d4d8 = 0.0166666675f) and compares them with [rdx+0x14] and [rdx+0x10]; inside the window it calls
    main vtable +0x68 (0x14140e540, apply) and +0x60 (empty ret for this type), outside it calls +0x70 (empty ret); +0x58 is
    empty for this type (slots 9–12, 14 of 0x14516fc30 are 0x14004ee00 `ret 0`). The skip branch through slot 7 (0x1400783c0 =
    `xor al,al; ret`) never fires for this class. The per-frame caller of slot 4 was not traced further — [PROVEN method /
    UNKNOWN caller].
  - **Formula in 0x14140e540 (apply):**
    - `elapsed = state[0x14] − Begin/60` (0x14140e597..0x14140e5cd: `xmm7 = [rdx+14h] − float([rcx+30h])×1/60`).
    - Sample both tracks at `elapsed` with dt = 1/60 (loop 0x14140e5d1..0x14140e608; track at [action+0x28]+0/0x18; defaults
      1.0 and 2.0): **A = Amplitude (track 0)**, **F = Frequency (track 1)**.
    - `angle = elapsed × π × F` (π 0x14550db50; 0x14140e60e/0x14140e644).
    - `k = 0.05 × |target − eye|` (0.05 0x14550d530; distance of the pose eye/target at 0x14140e626..0x14140e6cc).
    - Offsets in the **world axes X, Y, Z** of the pose (pose eye at +8, target at +0x14):
      `ox = A·sin(0.666·angle)`, `oy = A·cos(0.666·angle)`, `oz = −A·sin(1.333·angle)` (0.666000009 = 0x14550d774,
      1.33299994 = 0x14550d8d8, sin 0x14499aa00, cos 0x144999cf0; sign flip at 0x14140e752). Then
      **eye += (ox, oy, oz)**, **target += (ox, oy, oz)·(1 + k)**, up unchanged, forward = normalize(target − eye) written to
      pose+0x30..+0x38 (0x14140e6f1..0x14140e8a3, stores 0x14140e877..0x14140e88c). Because the target is scaled by 1+k and the
      eye by 1, the view direction changes as well as the position. No rotation of up or quaternion turn: unlike 117, this is a
      pure world-space eye/target translation with one sine triple; Amplitude keyframes scale the offset in world units
      (metres), Frequency keyframes scale how fast the angle runs.
- **Script/console `startCameraShake(float,float,float,float,float)`** (bound in Lua 0x141616130 at 0x141616173–0x1416161d9 with
  signature 0x145180060, wrapper 0x1416351f0 → 0x141635070; also in the command table built by 0x140361240 at 0x140361af6).
  The C++ function 0x141600490 (called by wrapper 0x141635070 at 0x14163518d–0x1416351e5) reads only three floats
  (xmm0, xmm1, xmm2); the wrapper forwards five. It allocates two 0x30-byte objects (0x1416004c1..0x141600549):
  - **SJP** (vtable 0x1451064f0): +8 = arg3 (seconds, curve duration), +0x20 = [threadCtx+0x50] (camera/pose provider, from
    0x1408efda0), +0x28 = arg2 (amplitude), +0x2C = arg1 (frequency factor); its slot 5 (+0x28 = 0x140b4f5e0) is the shake apply
    function, the same sine formula as above with `angle = value×π×arg1`, amplitude arg2, target scaled by `1+0.05·dist`
    (0x140b4f5c0..0x140b4f721).
  - **BAIF** (vtable 0x1452a5508): +8 = arg3, +0x20 = new **CSQ** object returned by 0x141fba560 (called at 0x141600553 through SJP
    vtable slot 3). 0x141fba560 allocates 0x20 bytes, sets vtable **0x1452a4c10** (CSQ base) and copies only +8/+0x10/+0x1C
    (duration, curve kind = 0 linear, flag), zeroing +0xC/+0x14 — it does **not** copy SJP's +0x20/+0x28/+0x2C and gives the
    clone the base vtable whose slot 5 (+0x28) is 0x14004ee00 `ret 0`. BAIF is stored at threadCtx+0x38+0x28 (= threadCtx+0x60)
    via 0x14030c4b0 (0x141600560..0x141600587).
  - Tick 0x14030b830 (called by 0x1408f1250 with rcx = threadCtx+0x38) advances the active object [holder+0x28] with
    delta = clamp(global frame ms [0x1462BC248]+0x58, 5..100)/1000 via vtable+0x10 (0x141fb9fb0), and when +0x14 == 1
    dynamic-casts to CSO and deletes it. BAIF's slot 5 (0x141fc8c30) evaluates its CSQ child and calls the child's slot 5 =
    `ret 0`.
  - Therefore the SJP apply method 0x140b4f5e0 is never reachable: the SJP object is created only at 0x1416004dd (vtable refs
    0x1451064f0: only 0x14160050f and its destructor 0x140b4f5b0) and its pointer is never stored; the vehicle stored at
    threadCtx+0x60 is the BAIF wrapper around the sliced CSQ clone. In the shipped exe **`startCameraShake` moves no camera**
    (dead/buggy script path; no runtime script call observed) — [PROVEN reachability].
  - The `Camera Shake` string 0x14516eb50 in 0x14140e4d0 / 0x14140ee20 is the camera-sequence action class name (vtable
    0x14516fb70 slot 3 / factory case 3), not a settings or debug-panel option.

## Window, input and options leads (from old camera/window/input doc)

Old-doc leads, not yet confirmed in Anno1800.exe; each keeps its label and source line.

- Addresses 0x14f931485 not in engine docs; source line: 14f931460: TEST EAX,EAX / JLE 0x14f931485      ; w <= 0  -> fallback — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:487
- Addresses 0x144ec9c48 not in engine docs; source line: [0x144ec9c48]` `LoadCursorA(NULL, 0x7F00)` = `IDC_ARROW`; `141d0daf7` / `141d0dafc` `GetStockObject(4)` = `BLACK_BRUSH`; — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:518
- Addresses 0x145054f80 not in engine docs; source line: XMM0,qword ptr [0x145054f78]` "Anno 180", `1400e23f3: MOVZX EAX,byte ptr [0x145054f80]` '0', `1400e23fe: MOV byte ptr — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:523
- Addresses 0x141d0db8f not in engine docs; source line: 141d0db7a: TEST AL,0x1 / 141d0db7c: JNZ 0x141d0db8f 141d0db7e: AND R9,-0x50001               ;   clear WS_THICKFRAME|WS_MAXIMIZEBOX -> 0xCA0000 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:538
- Addresses 0x141d0e246 not in engine docs; source line: 141d0e0d0: JNZ 0x141d0e246                   ;   -> XOR AL,AL / RET  (return 0 = quit) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:585
- Addresses 0x144ec9418 not in engine docs; source line: 141d0e1ab: CALL qword ptr [0x144ec9418]      ; GetTickCount  (cursor animation) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:596
- Addresses 0x144ec9308 not in engine docs; source line: 141d0e238: CALL qword ptr [0x144ec9308]      ; SetThreadExecutionState(2) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:600
- Addresses 0x1400d0000, 0x140100000, 0x141d20000 not in engine docs; source line: the host proc. Writer scan `MOV byte ptr [reg+0xa8],imm` over `0x1400d0000–0x140100000` and `0x141d00000–0x141d20000`: — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:614
- Addresses 0x141d0e9fe not in engine docs; source line: 141d0e55b: CMP ECX,0x1 / JNZ 0x141d0e9fe   ; WA_CLICKACTIVE -> fall through — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:660
- Addresses 0x141d0e529 not in engine docs; source line: 141d0e50b: TEST RCX,RCX / JZ 0x141d0e529     ; no listener -> quit — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:674
- Addresses 0x144ec9bb0 not in engine docs; source line: 140ad5e81: CALL qword ptr [0x144ec9bb0]           ; GetCursorPos(&pt) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:698
- Addresses 0x141d0e798 not in engine docs; source line: 141d0e770: TEST AX,AX / JNZ 0x141d0e798        ; relative vs absolute — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:721
- Addresses 0x144ec9a70 not in engine docs; source line: 141d0e7b5: MOV ECX,0x4f / CALL GetSystemMetrics   ; SM_CYVIRTUALSCREEN = 79 (141d0e7bc, [0x144ec9a70]) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:729
- Addresses 0x144ec9c70 not in engine docs; source line: | `0x144ec9c70` | `EnumDisplayMonitors` | `0x144ec9a70` | `GetSystemMetrics` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:862
- Addresses 0x144ec9bc0 not in engine docs; source line: | `0x144ec9c48` | `LoadCursorA` | `0x144ec9bc0` | `SetCursor` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:863
- Addresses 0x144ec9ad0 not in engine docs; source line: | `0x144ec9ad0` | `GetAsyncKeyState` | `0x144ec9418` | `GetTickCount` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:869
- Addresses 0x144ec9ac0, 0x144ec9ac8 not in engine docs; source line: | `0x144ec9ac8` | `MessageBoxA` | `0x144ec9ac0` | `MessageBoxW` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:872
- Addresses 0x144ec9ba0, 0x144ec9ba8 not in engine docs; source line: | `0x144ec9ba0` | `CreateIconIndirect` | `0x144ec9ba8` | `CreateIconFromResourceEx` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:873
- Addresses 0x144ec93e8, 0x144ec97a8 not in engine docs; source line: | `0x144ec97a8` | `GetProcAddress` | `0x144ec93e8` | `LoadLibraryA` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:874
- Addresses 0x141cd0000, 0x141d50000 not in engine docs; source line: `0x141cd0000–0x141d50000` finds 8 functions touching `+0x258` — `141d37730`, `141d378e0`, `141d445f0`, `141d44d10`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1008
- Addresses 0x141d4543c not in engine docs; source line: 141d4542f: TEST EAX,EAX / 141d45431: JNS 0x141d4543c 141d45439: CALL qword ptr [RAX + 0x38]         ; device->vtable[0x38] on a failed present — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1025
- Addresses 0x141d450a4 not in engine docs; source line: 141d44f1f: TEST AL,AL / JZ 0x141d450a4            ;   -> return 0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1086
- Addresses 0x141d4538c not in engine docs; source line: 141d45244:   TEST EAX,EAX / JZ 0x141d4538c        ;   failure: "ResizeBuffers() failed!\n" — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1101
- Addresses 0x14247c071 not in engine docs; source line: `0x144257690` builds the JSON option list `  [<id>, "<Name>"], [<id>, "<Name>"], …`; `0x14247ADC0`–`0x14247C071` is a — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1144
- Addresses 0x14004d620 not in engine docs; source line: copies `rdx[0..r8]`); `0x140051040` = `this->append(std::to_string(u32))` (`edx` → `0x14004D620`, loop `mul 0xcccccccd / — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1153
- Addresses 0x1442576b9 not in engine docs; source line: shr edx,3 / digit = v-10*q`). Literals: `0x1454beae0` `'  ['` (r8d = 3 at `0x1442576b9`), `0x1454beb08` `', ['` (r8d = 3 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1154
- Addresses 0x1442576d6, 0x1442576eb not in engine docs; source line: at `0x1442576eb`), `0x1454be9a0` `', "Invalid"]'` (r8d = 0xc at `0x1442576d6`). Ids are decimal: `0x5044C610` is emitted — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1155
- Addresses 0x142cea2a0 not in engine docs; source line: caller `0x142CEA2A0`:  — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1167
- Addresses 0x14507cd7c not in engine docs; source line: 142cea4f7  lea rdx, [rip+0x239287e]  ; 0x14507cd7c  '{' 142cea50c  lea rdx, [rip+0x265a7e5]  ; 0x145344cf8  '"selection" : "' — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1170
- Addresses 0x145344cf8 not in engine docs; source line: 142cea50c  lea rdx, [rip+0x265a7e5]  ; 0x145344cf8  '"selection" : "' — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1171
- Addresses 0x145344d08 not in engine docs; source line: 142cea533  lea rdx, [rip+0x265a7ce]  ; 0x145344d08  '",' 142cea548  lea rdx, [rip+0x265a539]  ; 0x145344a88  '"options" : [' — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1174
- Addresses 0x145344a88 not in engine docs; source line: 142cea548  lea rdx, [rip+0x265a539]  ; 0x145344a88  '"options" : [' — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1175
- Addresses 0x145344a98 not in engine docs; source line: 142cea5ad  lea rdx, [rip+0x265a4e4]  ; 0x145344a98  '}}' ``` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1178
- Addresses 0x1441f970a not in engine docs; source line: (AnyKey), `1441f96e1  cmp dword [rdx+0x60], 0x5044c610` (Invalid), `1441f96e8  jne 0x1441f970a`, `1441f96ea  mov dword — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1184
- Addresses 0x14247b7ea not in engine docs; source line: 14247b7ba  je  0x14247b7ea          ;   target: mov eax,0x81 / retn — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1194
- Addresses 0x14247bd0e not in engine docs; source line: 14247bcec  je  0x14247bd0e          ;   target: xor eax,eax / retn   -> ordinal 0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1196
- Addresses 0x14247bf69 not in engine docs; source line: are not ordered by id (`0x5FB503D5` → 52 sits after `0x5FB1A3B3` → 206). Tail pairs (`0x14247BF69`-`0x14247C070`, Binary — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1207
- Addresses 0x1423c2f10, 0x1423c2f18, 0x1423c2f70, 0x1423c2f8c, 0x1423c31a0, 0x1423c31a8, 0x1423c32a0, 0x1423c32a6 not in engine docs; source line: `0x1423C2F10`@`0x1423C2F18`, `0x1423C2F70`@`0x1423C2F8C`, `0x1423C31A0`@`0x1423C31A8`, `0x1423C32A0`@`0x1423C32A6`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1218
- Addresses 0x1423c4110, 0x1423c4146, 0x142472d20, 0x142472edb, 0x14249c670, 0x14249c6d2, 0x1424f39d0, 0x1424f3a17 not in engine docs; source line: `0x1423C4110`@`0x1423C4146`, `0x142472D20`@`0x142472EDB`, `0x14249C670`@`0x14249C6D2`, `0x1424F39D0`@`0x1424F3A17`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1219
- Addresses 0x1424f3a90, 0x1424f3ad7, 0x1424f7180, 0x1424f71bf, 0x142592610, 0x1425926f8, 0x142593d30, 0x142593e2e not in engine docs; source line: `0x1424F3A90`@`0x1424F3AD7`, `0x1424F7180`@`0x1424F71BF`, `0x142592610`@`0x1425926F8`, `0x142593D30`@`0x142593E2E`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1220
- Addresses 0x142737210, 0x142737424, 0x1427ab6e8 not in engine docs; source line: `0x142737210`@`0x142737424`, `0x1427AB6E0`@`0x1427AB6E8`; plus **787 variable references** (not investigated). The — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1221
- Addresses 0x14255c803, 0x14255c829 not in engine docs; source line: `0x14255C803` calls it with `edx = 0x556D1754` (`ScreenCaptureTakePhoto`), `0x14255C829` with `edx = 0x5184E4D6` — [SUSPECT (capture)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1225
- Addresses 0x1423c1282 not in engine docs; source line: 1423c1274  je  0x1423c1282 1423c1276  inc ebx                  ; linear scan — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1241
- Addresses 0x1423c129b not in engine docs; source line: `0x14004E7F0`, `+0x28` matched index (−1), `+0x2C` u8 flag, `+0x30` stack u32. `cmovne ecx, esi` at `0x1423C129B` = a — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1250
- Addresses 0x14246e5f4, 0x1426e5f01 not in engine docs; source line: 371 references to `0x1423C1200` (callers `0x14246E5F4`-`0x1426E5F01`). Other globals: `0x1462BC140` (rdx into the grow path — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1252
- Addresses 0x14644d400 not in engine docs; source line: `rw-`; tail `0x146294600`-`0x14644D4000` `r--` — end typo for `0x1464D4000`, §C C16). The slot is dereferenced — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1260
- Addresses 0x14209ef50 not in engine docs; source line: `arg1+8` through `0x14209EF50`; its tail was not listed — not established as the table's owner. Static analysis cannot go — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1263
- Camera azimuth is a viewpoint choice, not a scene omission (run `7d4040bc`): camera.xml has no yaw (PROVEN NOT PRESENT in the preset record, §1) and the running game's session camera state is unavailable. The viewer's neutral starting yaw 0 now logs as `camera   azimuth:` instead of RO-CAMERA; the pitch-sign inference stays an omission until the eye-elevation instruction is recovered. Also updated the object-config `<RenderPropertyFlags>` message: the cluster no-merge bit is applied (ClusterBuilder.Mergeable, sub_141cd7500 / 0x141cd7571); the other bits remain uninterpreted, so that line stays an omission. Run `7d4040bc` (campaign_colony01_prologue, 3840x2400): 0 errors, 0 NOT FOUND, 0 failed invariants, 100 omissions, 51 codes.
- **Camera pitch sign proven (round 25, Binary Ninja):** camera-config reader 0x140b502e0 stores -Pitch at +0x24, -MaxPitch at +0x28, -MinPitch at +0x2c. In sub_1413e57d0 the three fields are loaded at 0x1413e58a7/0x1413e58e9/0x1413e58f8, interpolated into the zoom blend, and the resulting negative angle is passed in xmm3 to sub_1413e3a50 at 0x1413e5cc3; the helper XORs the sign mask (data_14550f8c0) then calls sinf(angle*0.5). The double sign makes XML Pitch a positive eye elevation in the viewer convention. The old RO-CAMERA pitch-sign line is now plain `camera pitch sign` info; RO-CAMERA 1->0, total omissions 95->94 in run 7938628f (0 errors, 0 NOT FOUND, 0 failed invariants, 94 omissions, 1327 info lines).

## Camera object BADV (engine type id 10) and SessionCameraManager RFP (job 50, installed exe, 2026-12-27)

All addresses are the installed `Anno1800.exe`; bytes checked with `1800 bytes`. The old leads above are confirmed where
repeated here, and two old values are corrected (BADV allocation size and the constructor's final view defaults).

### 50.1 BADV: type id 10, size 0xae0, global `[0x1462bc808]`

- **PROVEN creation**: the renderer manager factory switch `0x141c3dd70` case **10** at `0x141c3df1c` allocates
  `0xae0` (2784) bytes (`b9 e0 0a 00 00` at `0x141c3df1c`), writes the outer **BADV vtable `0x145208698`** (`0x141c3df3e`),
  calls the inner camera constructor **`0x141c78f00`** on `BADV+8` at `0x141c3df45`, writes global
  **`[0x1462bc808] = BADV`** at `0x141c3df66` (`48 89 1d 9b e8 67 04`), and clears the tail at `BADV+0x700`
  (`B+0x6f8`, 992 bytes) with a fill. The old note "0x8c8 bytes" is **corrected to 0xae0**.
- **BADV outer vtable `0x145208698`** (18 slots): slot 0 = `0x141e4dd60`, slot 12 = `0x141e4ddc0`, several no-ops
  (`0x14004ee00`, `0x14006b010`, `0x140068c00`). The inner camera block `C = BADV+8` has vtable
  **`0x1451f1958`** (one slot `0x141c36fc0`), stored at `C+0` by `0x141c78f28`.
- **Camera block `C` layout (PROVEN ctor `0x141c78f00` + setter `0x141c79520` + update `0x141c79ff0`)**:

| offset in `C` | field | default / writer |
|---|---|---|
| `+0x00` | inner vtable | `0x1451f1958` |
| `+0x08` | eye `vec3` | final ctor value `(0,0,0)` (`0x141c7915f..66`); setter copies 52 bytes from state+8 |
| `+0x14` | target `vec3` | final ctor value `(0,0,1)` (`0x141c79176..7e`) |
| `+0x20` | up `vec3` | `(0,1,0)` |
| `+0x2c` | roll scalar (dword) | 0 |
| `+0x30` | forward/dir `vec3` | `(0,0,1)`; setter normalises it (`0x141c7958b..60b`) and writes `+0x6d8 |= 6` |
| `+0x6d8` | flags byte | ctor `& 0xF8`; bit 0 mirror, bit 1 "view/proj dirty" (update runs when set), bit 2 "inverse/clip planes dirty" (`0x141c7b950`) |
| `+0x6dc` | mirror plane `vec4` | `(0,1,0,0)` |
| `+0x6ec` | `tan(fov/2)/tan(0.375)` | ctor 1.0; update writes at `0x141c7b8e6` |
| `+0x6f0` | `(tan(fov/2)/tan(0.375))^2` | ctor 1.0; update writes at `0x141c7b8f2` |
| `+0x130` | projection params: flags, fov, near, far, aspect, ortho-width, depth-min, depth-max | ctor `0, π/4 (0x3f490fdb at 0x141c79056), 0.5, 1000, 4/3 (0x3faaaaab), 100, 0, 1` |
| `+0x150` | view 4x4 | update from `0x141fb18e0` at `0x141c7a14e`, stored `0x141c7a16b` |
| `+0x190` | inverse view 4x4 | update (`0x141fb2000`) |
| `+0x1d0` | second/previous view copy | update |
| `+0x210` | projection 4x4 | update from `0x141c6d430` at `0x141c7a1ae`, stored `0x141c7a1c8..` |
| `+0x250` | inverse projection | update |
| `+0x290` | mirrored/unmirrored projection copy | update when mirror bit 0 set |
| `+0x2d0` | view × projection | update (old `cMtxViewProj` binding) |
| `+0x310` | inverse view × projection | update |
| `+0x350..+0x4c0` | clip planes / basis from update | update |
| `+0x390` | second projection output (`0x141c6d430` arg5) | update |
| `+0x3d0` | inverse second projection | update |
| `+0x410`, `+0x450`, `+0x490` | further view/proj products and clip planes | update |
| `+0x678` | inverse/view-proj block built by `0x141c7b950` (bit 2) | `0x141c7b950` |
| `+0x6f8..+0xad4` | BADV tail (992 bytes) | zeroed by factory; semantics UNKNOWN |

The constructor first writes `(100,100,0)` / target 0 / up `(0,1,0)` / dir `(-0.70710677,-0.70710677,0)` at
`0x141c78f2b..84`, but then overwrites the live camera fields with the final file defaults in the table
(`0x141c7915f..af`): **eye (0,0,0), target (0,0,1), up (0,1,0), dir (0,0,1)**. The `(100,100,0)` values are only
the initial arguments of the interpolation helpers at `C+0x40/+0xb0/+0x120` (`0x141cf6760`/`0x141cf6870`).

### 50.2 Camera update, projection, CAMERA_SET, mirror and view-projection

- **`0x141c79ff0` = camera `Update`** (6496 B): returns at once unless `C+0x6d8` bit 1 is set
  (`0x141c7a003`: `f6 81 d8 06 00 00 02; je 0x141c7b946`).
  - projection flag bit 0 (`C+0x130 & 1`): aspect = viewport width/height, divided by the `0x141ee3200()` scale and
    ceiled (`0x141c7a080..0x141c7a10f`).
  - projection flag bit 1 (`& 2`): far = active tier `ViewDistance` `[[0x1462bc5e8]+0x90]`
    (`0x141c7a11b..0x141c7a12c`), as already recorded in §Projection.
  - view builder `0x141fb18e0` at `0x141c7a14e` with `(out rsp+54, eye C+8, target C+0x14, up C+0x20, roll dword C+0x2c)`;
    result stored at `C+0x150` (`0x141c7a16b..1a5`).
  - projection builder `0x141c6d430` at `0x141c7a1ae` with `(out, C+0x130, width*, height*, second-out C+0x390, aspect-out C+0x140)`.
    Its branches (verified `0x141c6d430`): ortho when flag bit 2 (`0x141c6d4d8`), otherwise perspective using
    `cot(fov/2) = cos(fov/2)/sin(fov/2)` (`0x141c6d5d0` calls `0x144999cf0` cos and `0x14499aa00` sin); row 2
    `z = (dmax-dmin)*far/(far-near)+dmin`, `w=1`; row 3 `z = -(far/(far-near))*near*(dmax-dmin)`, `w=0`, depth [0,1] LH.
    Ortho: x scale `2*aspect/orthoWidth`, y `2/orthoWidth`, z `(dmax-dmin)/(far-near)`,
    translation `orthoWidth?/… + dmin` (short `0x141c6d554..598`).
  - copies the view to `C+0x1d0`, and when mirror bit 0 is set copies projection `C+0x210` to `C+0x290` and applies the
    plane Householder mirror (plane `C+0x6dc`, code `0x141c7a20e..0x141c7a87e`, old §B4.2 sites confirmed).
  - builds inverse view/proj and products with `0x141fb0d50`/`0x141fb2000` into `C+0x190`, `+0x250`, `+0x2d0`, `+0x310`,
    `+0x350..+0x4c0`, clears dirty bit 1, and writes FOV factors `C+0x6ec = tan(fov*0.5)/tan(0.375)` and
    `C+0x6f0 = square` at `0x141c7b882..0x141c7b8f2` (0.375 at `0x14550d678`).
- **`0x141c7b950`**: if `C+0x6d8 & 4` builds the inverse/view-proj and clip-plane block at `C+0x678..` (and clears bit 2);
  called after `Update` from CAMERA_SET and other camera users.
- **`0x141c79520` setter**: copies 52 bytes (`arg2` = state+8) into `C+8..C+0x3b`, normalises `C+0x30..+0x38`
  (sqrt at `0x144c0b370`, zero vector allowed), sets `C+0x6d8 |= 6`. It does not touch projection params.
- **`0x141c67980` = CAMERA_SET handler** (called from `0x141c46150` render-engine messages at `0x141c4f806` and from
  `0x141c5ace0` at `0x141c5ad6d`): if `r9d <= 0` uses `[0x1462bc7d0]+0x28`, else resolves view slot in
  `[[rcx+0x178]+slot*8]` when type byte `[rcx+0x190]+slot & 0x1f == 8` (and skips if bit 0x20 set), then target camera is
  `base+0x3f90`. Calls `0x141c79a30`, setter with `rdx` (view block), copies 0x20 bytes at `r8` into the camera's
  projection block `+0x130`, sets dirty `|= 6`, calls `0x141c79ff0` then `0x141c7b950`. `0x141c5ace0` either forwards
  the packet through view `+0x70` if a receiver exists or calls `0x141c67980` directly.

### 50.3 SessionCameraManager: RFP, size 0x190, construction and control objects

- **PROVEN factory**: class factory switch `0x1402a4d80` case **113** at `0x1402a5074` (`b9 90 01 00 00` = alloc 400)
  calls ctor **`0x1408ef680`** at `0x1402a5088`. Ctor names the object `"SessionCameraManager"` (`0x1408ef6ac`,
  string `0x1450e0bb0`), size **0x190**. Primary vtable **`0x1450e8ef8`**; subobject at **`+0x38`** has vtable
  **`0x1450e90b0`** (`q[arg1+0x38] = 0x1450e90b0` at `0x1408ef6f7`). The old note that called `0x1450e90b0` the
  manager's vtable is correct for the `+0x38` subobject only; the manager's own vtable is `0x1450e8ef8`.
- **Fields written by ctor `0x1408ef680`**:
  - `+0x38` subobject `PRZ` built by `0x14030b650`: `+0x40` and `+0x48` point to two 400-byte camera view-state
    objects made by `0x1413dbc90`; `+0x50` and `+0x58` point to the default control object (0x120 bytes, vtable
    `0x1451707b0`, owns two 104-byte camera states at `+8` and `+0x70`; defaults `+0x28=0.4f`, `+0x50=0.2f`,
    `+0x54=0x01010101`, `+0x68=1.0f`); `+0x60` = transition object 0, `+0x68/+0x6c` = 0, `+0x70 = π/4`, `+0x78=1`,
    `+0x79=1` (tick enabled), `+0x34=0`, `+0x38=π/4`.
  - `+0x80` and `+0x88`: two vectors of saved camera states, 10 × 104 bytes (`0x1443d612c` at `0x1408ef7f1`/`0x1408ef82f`).
  - `+0x90`: object 0x948 bytes from `0x1413e05d0` (vtable **`0x145170690`**, 35 slots) — the free/zoom camera
    controller: vector of 104-byte states at `+0x2b8` (16 slots, count at `+0x938`), current zoom-preset state at
    `+0x130`, current preset index `+0x120`, `+0x138`, plus pan/rotation state (defaults `+0x234=0.2f`,
    `+0x238=0x01010101`, `+0x24c=1.0f`, `+0x28=5000`, `+0x30=5000`, `+0x1a8=1.0` double).
  - `+0x98`: object 0x110 bytes from `0x1413e8bd0` (vtable **`0x145170570`**) — transition controller (states at
    `+8`, `+0x38`, `+0xa0`, `+0x34=0x5f`).
  - `+0xa0`: control object 0x160 bytes (vtable `0x1451708e8`) with defaults `+0xf8=0`, `+0xfc=135`, `+0x108=100f`,
    `+0x10c=170f`, `+0x110=25f`, `+0x118=1000`, two camera states at `+0x28/+0x90`.
  - `+0xa8`: object 0x500 bytes from `0x1413e9e50` (vtable **`0x145170330`**, 35 slots) — the first-person/photo
    camera controller (old `ANNO1800-POST-EFFECTS-MAP.md` line 273: adds/removes fish-eye `0x800` and motion blur;
    defaults `+0x118=0.35f`, `+0x11c=0.2f`, `+0x120` double 8.0? at `0x1413e9f38`, `+0x148=-100f`, `+0x410=0.6f`,
    `+0x430=7`, `+0x438=35`).
  - `+0xb0`: control object 0x98 bytes (vtable `0x145170150`) with a camera state at `+8`, defaults `+0x7c=0.2f`,
    `+0x80=0x01010101`, `+0x94=1.0f`.
  - `+0xb8`: second transition controller 0x110 bytes from `0x1413e8bd0` (vtable `0x145170450`).
  - `+0xc0=1`, `+0xc8` 48-byte list, `+0xd8..+0x100` map/tree, `+0x178=400`, `+0x180=0x1f`, `+0x184=0x10f`.
  - `+0x188`: 8-byte `CameraNavigator` object (vtable `0x1450e9178`); `+0x79=1`.
  - **Protected/UNKNOWN from ctor**: calls `0x14fb2d060` (≥`0x1478ed000`) at `0x1408efa36` to copy gamepad/rotation
    defaults into `+0xa0`; body not inspected.
- **Key methods (PROVEN call targets)**:
  - vtable `0x1450e8ef8`: slot 0 dtor `0x1408efae0`; slot 1 `0x1408efe00` (calls `SwitchControl(1)`, registers the
    manager and `CameraNavigator` debug entries); slot 3 `0x1408f0050` (releases controls `+0x90/+0x98/+0xa0/+0xa8/+0xb8`
    and the `+0x188` navigator); slot 7 `0x1408f12c0` (copies state block at `+0x40` to `+0x48` and sets `+0x68=1` when
    arg2 nonzero); slot 14 `0x1408f1460` and slot 5 `0x1408f15d0`; slot 19 **`0x1408f1250`** = manager tick
    (calls `0x14030b830(manager+0x38, dt)`); slot 21 `0x1408f0e30` = saves/loads `EditorSavedCameraStates` /
    `UserSavedCameraStates`; slot 23 `0x1408f11c0`; slot 26 `0x1408f1210`; slot 37 `0x1408f0500`; slot 53
    **`0x1408f1ff0` GetCameraConfigPath** (live path from a building/session component via `0x1400ea2a0`/`0x140405750`,
    else literal `data/config/game/camera.xml` at `0x1408f2067`).
  - **`SwitchControl 0x1408f1b40`**: looks up the control object for enum `arg2` via protected helper `0x14f4445b0`
    (lookup body UNKNOWN), saves current state (`vt15`), switches the active pointer in the `+0x38` holder, initialises
    the new control, recomputes FOV factor `(tan(fov/2)/tan(0.375))²` (`0x1408f1bd3..bf0`), calls control init, and
    emits `CameraControlSwitchedEvent` text/event (`0x1408f1c31..`) when enabled. `CenterCamera` `0x14144a220` and
    `CameraSwitch` `0x14144a4c0` are only text-source log wrappers (199 bytes each), not camera logic.
  - **Tick `0x14030b830`** (846 B, called from `0x1408f1250`): holder `arg1 = manager+0x38`; if `+0x41` active,
    takes frame time clamped to 5..100 ms, updates active control (`q[+0x18].vt11(dt)`), copies its state
    (`vt17`), applies FOV via `vt26`, marks the state dirty through holder slot 23 (`0x1408f2490` = `state+0x48 |= 2`),
    and calls **`0x1413dbdc0(thread_camera, state, aspect)`** at `0x14030baf2` to build the view/projection/inverse
    matrices for the renderer; aspect uses `[0x1462d6fc8]` or `[0x1462d7758]+0x64/+0x68`, fallback 1920×1080.
  - **400-byte camera view-state wrapper `0x1413dbc90`** (vtable `0x145170b40`): contains a 104-byte camera state at
    `+8`, 4×4 matrices at `+0x70/+0x80/+0x90/+0xa0` (from constants `0x145e64e90/ea0/eb0/ec0`), `+0xb0/+0xc0/+0xd0/+0xe0`,
    `+0xf0/+0x100/+0x110/+0x120`, and zeros at `+0x130..+0x180`. `0x1413dbdc0` fills a parallel 0x? view record:
    copies state eye/target/up/roll and projection fields at `arg1+0x10..+0x60`, builds view via `0x141fb18e0`
    (`0x1413dbe73`), builds projection (cos/sin at `0x1413dbf7c..f87`), writes matrices at `arg1+0x70..+0x180`.
  - **`0x1413e1a70` CameraPeer serializer** reads `CurZoomPreset` (`0x1413e1a86`, `0x1413e1b25`), exposes the state via
    `0x140b50fe0` and projection via `0x141c6cbc0`; this is the save/peer view of the camera state.

### 50.4 Camera state (104 bytes) and camera.xml presets

- **Camera state `0x140b50ef0`** (vtable **`0x1450c2e10`**, size 0x68): `+0x08` eye `(100,100,0)`, `+0x14` target 0,
  `+0x20` up `(0,1,0)`, `+0x2c` roll 0, `+0x30` dir `(-0.70710677,-0.70710677,0)`, `+0x3c` `(tan(fov/2)/tan(0.375))²`,
  `+0x40` int -1, `+0x48` flags = 1, `+0x4c` FOV = π/4, `+0x50` near = 0.5, `+0x54` far = 1000, `+0x58` aspect = 4/3,
  `+0x5c` ortho width = 100, `+0x60` depth min = 0, `+0x64` depth max = 1. It is the data structure copied from
  controls to BADV and to save files.
- **camera.xml reader `0x140b502e0`** (existing §camera.xml): `Presets` (`0x145108560`) with preset records carrying
  ID `+0x1c`, Height `+0x20`, `-Pitch` `+0x24`, `-MaxPitch` `+0x28`, `-MinPitch` `+0x2c`, Fov `+0x30`; `Settings`
  (`0x145070180`) with DefaultPreset `0x1451085f8`, MinZoomPreset `0x1451085d8`, MaxZoomPreset `0x1451085e8`,
  ZoomDuration `0x145108448`, MouseRotSpeed `0x145108468`, GamepadZoomSpeed `0x145108520`. Live path is found by
  `GetCameraConfigPath 0x1408f1ff0`; the old `camera.xml` data values stay as recorded above.
- **Preset application `0x1413e57d0`** (`arg1` config/manager, `arg2` out state, `arg3` in/current state, `arg4` preset
  id, `arg5/arg6` flags, `arg7` optional blend record `{otherPresetId +0, weight+4}`): finds the preset node by id in
  the camera config tree (`0x1413e8310`), reads the 5 fields (`Fov +0x30`, `-Pitch +0x24`, `Height +0x20`,
  `-MaxPitch +0x28`, `-MinPitch +0x2c`), and when `arg7` exists blends them with another preset using
  `abs(weight)` (`0x1413e58fe..0x1413e59e4`: `abs(w)*other + (1-abs(w))*current`). It sets the new state's FOV and FOV
  factor `(tan(fov/2)/tan(0.375))²` (`0x1413e5a19..6e`), keeps the current projection/aspect fields, turns the current
  horizontal direction into a target/focus point at the preset Height/Pitch (`0x1413e5b2e..5c20`; `Height` at `+0x20`,
  pitch sign as proven above) and calls the quaternion helper **`0x1413e3a50`** at `0x1413e5cc3` to compose the new
  orientation and write the resulting 104-byte state into `arg2`. The helper uses `sin/cos(half angle)`,
  `0x1413e6020` and normalisation of quaternion products (lines `0x1413e3b4c..44d2`). The exact closed form for the
  focus/pitch step and quaternion blend is still UNKNOWN (see below), but the field sources, sign convention and
  call chain are PROVEN.

### 50.5 Viewer impact

- The viewer still renders with its own perspective orbit camera: `app/gl_viewer.py:2704` uses `math.radians(45.0)`
  for FOV and `_rot_x(pitch)` orbit view, `app/mesh_viewer.py:330-343` uses its own orbit distance/zoom rules, and
  `rust/app` has its own camera path. So the engine's `BADV`/state model is not yet implemented in the viewer:
  - exact 104-byte camera state defaults (eye (0,0,0), target (0,0,1), up (0,1,0), roll 0, FOV π/4, near 0.5,
    far = `ViewDistance` of active quality tier, aspect from viewport w/h, depth [0,1] LH) and the view builder
    `0x141fb18e0` / projection builder `0x141c6d430` (already partially in §Projection);
  - camera.xml presets and `0x1413e57d0` blend/zoom model (Height, Pitch, Min/MaxPitch, Fov, DefaultPreset,
    Min/MaxZoomPreset, ZoomDuration, MouseRotSpeed, GamepadZoomSpeed) instead of a fixed 45° orbit;
  - FOV factor `camera+0x6ec/+0x6f0 = tan(fov/2)/tan(0.375)` (used by LOD/shader formulas such as
    `docs/shared/fixes/cloth-and-plants.md` line 340, which still assumes default 45°);
  - mirror plane/Householder projection copy and `0x141c7b950` inverse/clip-plane block for planar reflections;
  - SessionCameraManager controls/tick (`SwitchControl`, free/zoom controller 0x948, transition controllers,
    first-person/photo helper) if the viewer needs in-game camera behaviour, not only a static perspective.
- **Residual UNKNOWNs (do not build as inferred):** exact algebraic body of the preset focus/pitch/quaternion
  composition (`0x1413e3a50`), active-control lookup inside protected `0x14f4445b0`, ctor's protected
  `0x14fb2d060` defaults, the BADV tail `C+0x6f8..` semantics, who feeds the active control from keyboard/mouse
  (separate input layer), all protected callers ≥`0x1478ed000`, and the live session camera state (not obtainable from
  shipped data).
