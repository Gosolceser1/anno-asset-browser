# Anno 1800 window and swap chain — reconstruction map

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1. Window objects (PROVEN)](#1-window-objects-proven)
- [2. engine.ini `Window` (PROVEN reader, INFERRED consumers)](#2-engineini-window-proven-reader-inferred-consumers)
- [3. Window modes - `Window.FullscreenType` (PROVEN)](#3-window-modes---windowfullscreentype-proven)
- [4. D3D12 swap chain - `rd3d::CDevice3D12::SetupSwapChain` (PROVEN)](#4-d3d12-swap-chain---rd3dcdevice3d12setupswapchain-proven)
- [5. WndProc (`sub_141d0e410`, reached from `sub_141d0ec70`)](#5-wndproc-sub_141d0e410-reached-from-sub_141d0ec70)
- [6. Viewer port status](#6-viewer-port-status)
- [7. Open items](#7-open-items)
- [8. Migrated findings (from Old docs)](#8-migrated-findings-from-old-docs)
<!-- contents: end -->

Win32 output window, the `engine.ini` `Window` settings, the engine's three window modes and the D3D12 swap chain.
Labels as in `ANNO1800-ENGINE-MAP.md`: **PROVEN** (instruction / shipped file with address), **INFERRED**, **UNKNOWN**,
**NOT FOUND**. Viewer status: EXACT / CLOSE / APPROXIMATE / MISSING. Base address `0x140000000`; globals are
`data_1462d7758` (window singleton pointer), `data_1462bc270` (engine.ini config object, INFERRED from matching offsets)
and `g_GraphicsSettings` `0x1462bc5e8` (runtime graphics block).

## 1. Window objects (PROVEN)

The engine has one output window plus a hidden helper window; `data_1462d7758` points at the window object.

| field | meaning | evidence |
|---|---|---|
| `win+0x08` | output HWND alias (window vtable slot 1 `0x1400ea3b0` returns it) | stored `0x141d0dbfe`; used as the swap-chain hwnd `0x141d46312-1c` |
| `win+0x10` | output HWND (the presented window) | stored `0x141d0dbd4`; `GetWindowRect`/`SetWindowPos` users |
| `win+0x18` | hidden helper HWND, class `"Invisible"`, 128x128, style 0 | `CreateWindowExA` `0x141d0c7bc`, stored `0x141d0c7c2` |
| `win+0x5c/+0x60` | screen size; creation size is clamped to it | `0x141d0d8ae-8d1` |
| `win+0x64/+0x68` | client (back-buffer) size | written by `WM_SIZE` `0x141d0e67b-683` and `0x141d931440` |
| `win+0x6c` | state word (below) | ctor zeroes it `0x141d0c605` |
| `win+0x28..0x4c` | `WINDOWPLACEMENT` applied by `SetWindowPlacement` | `sub_14f92f8c0` |
| `win+0x88..0x94` | saved window rect for mode 0 | `sub_14f92e160` |
| `win+0xa8`, `win+0xab`, `win+0xac` | state bytes (show/restore gates, `win+0xab` = 0/1/0x100 for restored/minimized/maximized) | `0x14f92e1a5-e1c6`, `0x141d0e61f` |

Classes and window procedures:

- Output window: class **"Anno 1800"**, `RegisterClassExW` at `0x141d0db2a` (style `CS_DBLCLKS`, cursor `IDC_ARROW`,
  background `BLACK_BRUSH`), WndProc `sub_141d0ec70` (`0x141d0ec70`). `rd3d::COutputWindow::Create` calls
  `CreateWindowExW` at `0x141d0dbce`, stores the HWND at `win+0x10` (`0x141d0dbd4`) and the alias at `win+0x08`
  (`0x141d0dbfe`). **PROVEN.**
- Helper window: class **"Invisible"**, `RegisterClassExA` at `0x141d0c779` (style 0, no cursor, `BLACK_BRUSH`,
  WndProc = `DefWindowProcA` thunk `0x141d0ece0` = `jmp qword [0x144ec9b50]`), `CreateWindowExA(0, "Invisible",
  "Invisible", 0, 0, 0, 0x80, 0x80, 0, 0, hInstance, 0)` at `0x141d0c7bc`. **PROVEN.**
- Window state word `win+0x6c` (PROVEN bits): `0x1` Resizeable, `0x2` exclusive fullscreen, `0x4` borderless
  fullscreen, `0x8` NoWindowFrame, `0x10000` fullscreen active, `0x20000` window created, `0x80000` fullscreen/restore
  transition.

> Conflicting leads (from Old docs): see 8.0 (state bits, `win+0x08`, slot 1, RegisterClassExW site, helper cursor).

## 2. engine.ini `Window` (PROVEN reader, INFERRED consumers)

Serializer `sub_140a6f7a0` reads the section into the config object: `ScreenXSize`->`+0xE8` (`0x140a6f9a5`),
`ScreenYSize`->`+0xEC` (`0x140a6f9bb`), `RefreshRate`->`+0xF0` (`0x140a6f9d1`), `FullscreenType`->`+0xF4`
(`0x140a6f9e7`), `NoWindowFrame`->byte `+0xF8` (`0x140a6f9fd`), `Resizeable`->byte `+0xF9` (`0x140a6fa13`), `Gamma`->
float `+0xFC`. Defaults are written by `sub_140a6d1a0`: RefreshRate 0 (`0x140a6d3eb`), FullscreenType 1
(`0x140a6d3f1`), size from `GetSystemMetrics` (`0x140a6d40f-425`), `+0xF8` word `0x0100` = NoWindowFrame 0 /
Resizeable 1 (`0x140a6d42b`), Gamma 1.0 (`0x140a6d434`).

Consumer chain: `NJA::vfunc2` `0x1400e2320` copies config `+0xE8/+0xEC/+0xF0` into a window block
(`block+0x10/+0x14/+0x18`, `0x1400e2363-2377`) and passes it through `sub_1400e2860` to `COutputWindow::Create`
(`0x1400e28d2`). Create stores the requested size into `win+0x64/+0x68` after clamping to `win+0x5c/+0x60`
(`0x141d0d8ae-8d1`). Creation position is `CW_USEDEFAULT` when `win+0x6c` has `0x10000`.

Window style (`0x141d0db65-87`, PROVEN): base is `WS_OVERLAPPEDWINDOW` `0x00CF0000`; with the NoWindowFrame bit the
style becomes `WS_POPUP|WS_SYSMENU` `0x80080000`; when the Resizeable bit is clear, `WS_THICKFRAME|WS_MAXIMIZEBOX`
`0x50000` are cleared. Which bits the window-flags getter (`0x1400e28be` -> vtable+0x30 `0x1400e2ab0`, body
obfuscated) actually sets is **UNKNOWN**; Resizeable->`0x1` and NoWindowFrame->`0x8` are **INFERRED** from these being
the only style inputs.

`RefreshRate` (`block+0x18`) reaches render-engine creation (`0x1400e2518`, `sub_141c43a10`); the D3D12 fullscreen
description fills `RefreshRate.Numerator` from `[device+0x20]`, denominator 1 (`0x141d4628f-296`) - link **INFERRED**.

No `engine.ini` -> `g_GraphicsSettings` bulk copy was found (**NOT FOUND**). The runtime path is
`sub_141c35770` (`0x141c35770`, called from `0x141c4263f`) copying a `0x40`-byte graphics block to `g_GraphicsSettings`
`+0x40/+0x48`; `sub_141c42600` then reads size `+0x40` and `FullscreenType` `+0x48` (`0x141c427e8/ed`) and calls the
mode switch.

## 3. Window modes - `Window.FullscreenType` (PROVEN)

> Conflicting leads (from Old docs): mode 1/2 labels differ, see 8.0.

Switch `sub_14f92e160` (`0x14f92e160`), called through `j_sub_14f92e160` `0x141d0dd30` from `sub_141c42600`
(`0x141c42828`), input `{width, height, type}`:

| `FullscreenType` | mode | state word | geometry | swap chain | evidence |
|---|---|---|---|---|---|
| 0 | windowed | clears `0x10000` | restores saved `win+0x88..0x94`, requested size | - | `0x14f92e2ee-38e` |
| 1 | exclusive fullscreen | `(f & ~4) \| 0x10002` | (0,0) at requested size | `SetFullscreenState(TRUE, NULL)` | `0x14f92e2a4-b2`; `0x141d4651a-26` |
| 2 | borderless fullscreen | `(f & ~2) \| 0x10004` | (0,0) at requested size | none | `0x14f92e20d-218` |

All three `ShowWindow(SW_RESTORE)` when `win+0xab`/`win+0xac` demand it and use
`SetWindowPos(..., SWP_NOZORDER|SWP_FRAMECHANGED)`.

## 4. D3D12 swap chain - `rd3d::CDevice3D12::SetupSwapChain` (PROVEN)

`0x141d461d0`; callers `CDevice3D12::Create` `0x141d44b18` and `Reset` `0x141d44f48`. `DXGI_SWAP_CHAIN_DESC1` is built at
`device+0x210`:

| field | value |
|---|---|
| Width / Height | `[device+0x18]` / `[device+0x1c]` (`0x141d4621c-228`) |
| Format | `data_1451f5920[[device+0x10]]` - DXGI_FORMAT table; e.g. index 6 = 28 (`R8G8B8A8_UNORM`), index 9 = 87 (`B8G8R8A8_UNORM`) |
| Stereo | 0 |
| SampleDesc | 1 / 0 |
| BufferUsage | `0x20` (`RENDER_TARGET_OUTPUT`) |
| BufferCount | 2 |
| Scaling | 0 (`STRETCH`) |
| SwapEffect | 4 (`FLIP_DISCARD`) |
| AlphaMode | 3 (`IGNORE`) |
| Flags | 2 (`ALLOW_MODE_SWITCH`) |

> Conflicting leads (from Old docs): format-table readings differ, see 8.0.

Fullscreen description at `device+0x240`: `RefreshRate.Numerator = [device+0x20]`, denominator 1, scaling 0,
scanline ordering 0 (`0x141d4628f-2a3`). Then `CreateSwapChainForHwnd` (`0x141d4631c`, string "CreateSwapChainForHwnd
failed!" at `0x1451f7ce8`), `MakeWindowAssociation(hwnd, 7)` (`0x141d464dd`), and - only when
`(win+0x6c & 0x10002) == 0x10002` and the swap-chain hwnd `[win+8]` differs from the helper `[win+0x18]` -
`IDXGISwapChain::SetFullscreenState(TRUE, NULL)` at `0x141d46526` (vtable slot `+0x50`; IUnknown 3 + IDXGIObject 4
before slot 10). Afterwards `SetWindowPlacement` (`j_sub_14f92f8c0`, `0x141d46539`) and the `ClipCursor` helper
`sub_14f932200` (`0x141d4655e`). The D3D11 mirror is `0x141d22760` (same 0x10002 tests at `0x141d22a59`/`0x141d22aa2`).

## 5. WndProc (`sub_141d0e410`, reached from `sub_141d0ec70`)

Jump-table dispatch (`0x141d0e4b7-4d0`); PROVEN messages:

| message | behaviour | evidence |
|---|---|---|
| `WM_SIZE` | wParam restored/minimized/maximized -> 16-bit `win+0xab` = 0 / 1 / `0x100`; restored/maximized then, only while `(flags & 0x80002) == 0x80002`, clear `0x80000`, set `0x10000`, restyle via `sub_14f930d60` (`0x141d0e692`, result stored at `win+0x70`), `SetWindowLongPtr(GWL_STYLE)` and `SetWindowPos(..., 0x67)` | `0x141d0e61f-6d4` |
| `WM_GETMINMAXINFO` | minimum track size 0x280 x 0x1E0 = **640 x 480** | `0x141d0e6e8` |
| `WM_ACTIVATE` | `wParam` 0 (`WA_INACTIVE`) and `(flags & 0x10002) == 0x10002` -> `ShowWindow(hwnd, SW_MINIMIZE)`; `wParam` 1/2 (`WA_ACTIVE`/`WA_CLICKACTIVE`) and `(flags & 0x80002) == 0x80002` -> `ShowWindow(hwnd, SW_RESTORE)` | `0x141d0e58b`, `0x141d0e564` |
| `WM_CLOSE` | wParam != 0x3e9757 -> shutdown vfunc `[win+0x128]+0x10`; else sets quit byte `win+0xad` | `0x141d0e504` |
| `WM_SYSCOMMAND` | only `SC_KEYMENU` (0xF100) suppressed; **no Alt+Enter fullscreen toggle** | `0x141d0e495/876` |
| `WM_INPUT` | raw mouse input (`GetRawInputData` 0x10000003) | `0x141d0e6fd` |
| `WM_NCCREATE` | enables `SetThreadCursorCreationScaling` | `0x141d0e4d2` |

No `WM_DPICHANGED`, `WM_ACTIVATEAPP` or `WM_NCCALCSIZE` case (falls to `DefWindowProcW`; PROVEN absence in the table).

## 6. Viewer port status

| engine behaviour | viewer | status |
|---|---|---|
| `engine.ini` `Window` size/mode/frame/resizeable read at start | `EngineIni` `Window` properties; `Win32Window.Create` uses them | EXACT for the read; mode application below |
| mode 0 windowed: saved rect restore | `ApplyMode(Windowed)` | CLOSE (saved rect is captured on entering a non-windowed mode, not at create) |
| mode 1 exclusive fullscreen | `ApplyMode(Fullscreen)` + `IDXGISwapChain::SetFullscreenState` hook in `Dx12Viewer.CreateSwapChainOrPresenter` | CLOSE - wired, not yet exercised in a run |
| mode 2 borderless fullscreen | `ApplyMode(Borderless)` | EXACT geometry/flags; untested in a run |
| NoWindowFrame / Resizeable styles | `WsPopup|WsSysMenu` / clear `WS_THICKFRAME|WS_MAXIMIZEBOX` | EXACT (bit meaning INFERRED) |
| minimum window size 640x480 | `WM_GETMINMAXINFO` | EXACT |
| window class/proc | viewer registers `IslandEditorViewerWindow` with its own WndProc | divergence by design (viewer menus/input) - the engine's class is `"Anno 1800"` |
| hidden 128x128 helper window `"Invisible"` | not created | MISSING (its only observed consumer is the `[win+8] != [win+0x18]` fullscreen guard) |
| `WM_ACTIVATE` fullscreen minimize on `WA_INACTIVE` | `ShowWindow(SW_MINIMIZE)` gated on `0x10002`; `WM_SIZE` minimized sets `0x80000` via `sub_141d0df60` and restyles through `sub_14f930d60` | EXACT |
| `WM_ACTIVATE` fullscreen restore on `WA_ACTIVE` | `ShowWindow(SW_RESTORE)` when `0x80002`; `WM_SIZE` restored clears `0x80000`, sets `0x10000` and restyles | EXACT |
| raw mouse input (`WM_INPUT`) | `WM_MOUSEMOVE` messages | divergence (existing viewer input model) |
| placement persistence | `%LOCALAPPDATA%\IslandEditor\window.placement` | viewer convenience, explicitly not engine behaviour |
| `RefreshRate` into the swap chain | read and logged, not passed | MISSING (flip-discard uses the desktop mode) |

## 7. Open items

- The obfuscated window-flags getter `0x1400e2ab0` (body via `0x14d4b9c42`) - which state bits it composes is
  **UNKNOWN**; the style-to-bit mapping is INFERRED from the two style inputs.
- `sub_14f930d60` restyle rule (PROVEN): `style = GetWindowLongPtr(GWL_STYLE) & 0x7F30FFFF`; if
  `(flags & 0x10008) != 0` -> `style | 0x80080000` (WS_POPUP|WS_SYSMENU, i.e. fullscreen active or NoWindowFrame);
  else `style | 0x00CF0000` (WS_OVERLAPPEDWINDOW), and when `(flags & 0x1) == 0` clear `0x50000`
  (WS_THICKFRAME|WS_MAXIMIZEBOX). The result is stored at `win+0x70` and applied with `SetWindowLongPtr`.
- Window state bit `0x80000` (fullscreen/restore transition) is set by `sub_141d0df60` - called from `WM_SIZE`
  minimized at `0x141d0e64e` only while `(flags & 0x10002) == 0x10002`; it clears `0x10000` first - and cleared by
  the `WM_SIZE` restored/maximized branch at `0x141d0e67b`, which sets `0x10000` again.
- No `engine.ini` -> `g_GraphicsSettings` copy found; the `0x40`-byte block copied by `sub_141c35770` has no located
  producer.
- Exclusive fullscreen (mode 1) has not been run in the viewer.

## 8. Migrated findings (from Old docs)

Facts carried over from the retired Old docs, grouped by source extract. Labels are the old docs' labels (PROVEN (old doc) = re-verify in the exe before use); sections 1-7 above stay authoritative. Contradictions with sections 1-7 are listed in 8.0.

### 8.0 Conflicting leads (from Old docs)

- **Mode labels** (section 3 says 1 = exclusive, 2 = borderless): ENGINE-WINDOW.md:855-873 labels mode 1 "borderless" (`flags &= ~4 | 0x10002`, `SetWindowPos(0,0,w,h,0x24)`) and mode 2 with `ShowWindow(9)`, `flags &= ~2 | 0x10004`. Flag arithmetic agrees; only the names differ.
- **State-word bits** (section 1 says `0x2` exclusive, `0x4` borderless, `0x8` NoWindowFrame, `0x10000` fullscreen active, `0x80000` transition): ENGINE-WINDOW.md:330-341 / ANNO1800-18:561-576 call them `0x2` maximized, `0x4` alternate borderless, `0x8` borderless, `0x10000` covers monitor (X=Y=0), `0x80000` "was maximized, restore on activate", `0x100000` "maximized+borderless test bit" (old doc's own label/bit mismatch; the test uses `0x10002`).
- **`win+0x08`** (section 1: output HWND alias): ANNO1800-18:1487-1488 / ENGINE-WINDOW.md:91-124 say it is the size/render source HWND (main or helper, set by UpdateRenderSize `0x14f931440`), and the old "copy of main HWND" label is wrong; `+0xa8` = adopted external window (not "no window").
- **Window vtable slot 1 `0x1400ea3b0`** (section 1: returns the HWND): ENGINE-WINDOW.md:87-93 / 677-720 call it "get command queue" (`ID3D12CommandQueue`); RD3D-SESSION calls it `GetHwnd` (`return *(void**)(this+8)`).
- **RegisterClassExW site** (section 1: `0x141d0db2a`): ENGINE-RENDERER.md:205-208 gives `0x141d0dcb8`.
- **Requested size source** (section 2: config `+0xE8/+0xEC`): ANNO1800-18:526-529 / ENGINE-WINDOW.md:248-255 give `DAT_1462bc270 +0x74/+0xec`.
- **Helper window class** (section 1: no cursor): RD3D-SESSION.md:245-270 says `IDI_APPLICATION`, cursor 4.
- **Format table `0x1451f5920`** (section 4: index 6 = 28, index 9 = 87): old docs disagree with each other - 8 entries (ANNO1800-18:949-952), 12 entries with `[1]` = R16_FLOAT (ENGINE-RENDERER.md:143-166), 12 entries `0,55,45,20,40,88,28,31,29,87,65,61` (RD3D-SESSION.md:391-406), u32[46] EFormat->DXGI ending `[44]=0x63 BC7_SRGB, [45]=0` with names `char*[46]` at `0x145f04a70` (RD3D-RTT-DEFINITIONS.md:139-146, which calls the u32[48] reading wrong).
- **Keyboard path**: ENGINE-WINDOW.md:37-38 says keys are polled with `GetAsyncKeyState` (not `WM_KEYDOWN`); the same doc's 542-556 says `WM_KEYDOWN/UP/SYSKEYDOWN/UP` (0x100/0x101/0x104/0x105) reach `FUN_1423b7850` through the sink and only modifiers use `GetAsyncKeyState`.
- **Present call site**: ENGINE-WINDOW.md:1019 marks it resolved (`FUN_141d453d0`), 1391 lists it as not established.
- **Back-buffer format vs viewer**: ENGINE-WINDOW.md:662-664 - engine uses `R8G8B8A8_UNORM` (device+0x10 = 6), contradicting an ENGINE-WATER-IMPL note that the back buffer must be B8G8R8A8 (that note was about the viewer).
- **Live sizes** (SUSPECT capture, ANNO1800-20:1123): gfx `+0x18` = width, `+0x1c` = height; an older doc had them swapped.

### 8.B13 (extract batch-13)

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`)
- Ghidra: 12.2, PE, `x86:LE:64`, project `ghproj_session/Anno1800`, program `Anno1800.exe` — [LEAD (old doc, unconfirmed; tooling path)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:709
- Raw decompilation for every function listed here: `RD3D-SESSION-DECOMPILED.txt`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:710
- All addresses are file/image virtual addresses (no ASLR). `DAT_xxx` are the engine's own — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:711
- globals; field offsets are **byte offsets** unless written `param_1[i]` (then `i*8`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:712

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 1. Objects, sizes, vtables, singletons
- `rd3d::CRenderInterface` · `>= 0x1d4` · `0x1451f1868` · `0x141c434e0` · `DAT_1462d7730`, alias `DAT_1462d6d58` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:713
- `rd3d::CSession` · `0x118` · `0x1451fa4e0` · inlined in `0x141e96c20` · owned by manager vector — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:714
- `rd3d::CFrameBuffer12` · `0x38` × 2 · — · `0x141d60be0` · `device+0x2a8`, `device+0x2e0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:715
- `+0x310  qword pipeline flags (0x20000 = released, 0x20040000 = impostor bake)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:716
- `RenderRecord` (0x20 bytes, produced by `0x141c3d9f0`): — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:717

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 1.1 Master function table
- `0x141d0c540` · `COutputWindow::COutputWindow` · `0x1400e2860` · alloc `0x1a0`, vtable `0x1451f5690`, hidden `"Invisible"` window — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:718
- `0x141d0c7e0` · `COutputWindow::~COutputWindow` · vtable `+0x00` · frees `0x1a0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:719
- `0x1400ea3b0` · `COutputWindow::GetHwnd` · vtable `+0x08`, `0x141d461d0` · `return *(void**)(this+8)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:720
- `0x141d0d630` · `COutputWindow::AttachToExistingWindow` · vtable `+0x10` · subclasses the HWND — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:721
- `0x141d0e2f0` · `COutputWindow::OnCreated` (thunk) · vtable `+0x18` · body at `0x14f931440`, re-reads client rect — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:722
- `0x141d0e410` · `COutputWindow::WndProc` · `0x141d0ec70` · full message switch — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:723
- `0x141d0ec70` · static WndProc · `SetWindowLongPtr` · forward / `CallWindowProcW` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:724
- `0x141d0dfe0` · `COutputWindow::StoreWindowPlacement` · `0x141d461d0` · `GetWindowPlacement` → `+0x28..0x4c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:725
- `0x141d0c390` · clear/blit helper · `0x141c412f0` · runs only when a movie target exists and no session — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:726
- `0x141cd1120` · `CDevice3D::Present` (base) · base vtable `+0x30` · frame-index modulo — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:727
- `0x141cd0f40` · `CDevice3D::Reset` · vtable `+0x20` · window size → `dev+0x18/+0x1c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:728
- `0x141c434e0` · `CRenderInterface::CRenderInterface` · host boot · vtable `0x1451f1868`, 4-slot device array — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:729
- `0x141c43ef0` · `CRenderInterface::CreateDevice(type)` · `0x1400e1800` · types 1..6 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:730
- `0x141c44be0` · `CRenderInterface::Tick` · `0x1400e1970` · frame-time averages — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:731
- `0x141c44880` · `CRenderInterface::SetDevice` · `0x1400e1970` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:732
- `0x141c56340` · **label withdrawn** — body is TRS→matrix math, no command list · `0x141c54c40` · *not* a submission point; see `docs/anno1800/engine/ENGINE-PRIORITY.md` §0 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:733
- `0x141c57bc0` · `CRenderInterface::BindPass` · `0x1400e8640` · command-list/pass switch — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:734
- `0x141c57c90` · `CRenderInterface::RenderPass` · `0x1400e8640` · → `0x141c5c930` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:735
- `0x141c5c930` · `CRenderInterface::RenderSession` · `0x141c57c90` · → `CRenderEngine::BeginFrame` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:736
- `0x141c63400` · `CRenderInterface::ProcessSessionDelete` · game/engine · → `ReleaseSession` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:737
- `0x141c63880` · `CRenderInterface::ProcessSessionDeleteTerrain` · game/engine · destroys it — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:738
- `0x141c63c20` · `CRenderInterface::ProcessSessionCreateEmptyIsland` · game/engine · island into `CSession+0xa0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:739
- `0x141c57270` · `CRenderInterface::DumpUGLUTLeaks` · `0x141c57509` · resource-type enum dump — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:740
- `0x141e96f80` · **`CSessionManager::ReleaseSession`** · `0x141e96c20`, `0x141c40500` · unlink + `CSession` dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:741
- `0x141dbd4b0` · `CSession::Init` · `0x141e96c20` · allocates 12 subsystems — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:742
- `0x141dbd990` · `~CSession` · `0x141e96f80` · reverse release — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:743
- `0x141dbf970` · `CSession::DoFinalizeLoading` · load path · binds terrain, resets render lists — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:744
- `0x141dbdec0` · `CSession::ProcessResource` · streaming · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:745
- `0x141c3d9f0` · append `RenderRecord` · `0x141c389b0` · `engine+0x318[passId]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:746
- `0x141c40500` · `CRenderEngine::Release` · `0x141c3f7b0`, `0x141c44f20` · teardown — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:747
- `0x141c42600` · `CRenderEngine::ApplyFrameParams` · `0x1400e8640`, `0x141c3f7b0` · vsync/quality/dirty flags — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:748
- `0x141e53000` · aggregator dtor body · `0x141e52fc0` · clears `DAT_1462bc820` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:749

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 2.1 Methods
- `0x141d0c7e0` · `~COutputWindow` (vtable `+0x00`) · — · calls `0x141d0c820`, frees `0x1a0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:750
- `0x141d0d630` · `AttachToExistingWindow(HWND)` (vtable `+0x10`) · — · sets `+0x08/+0x10 = hwnd`, subclasses (`SetWindowLongPtr(hwnd, GWL_WNDPROC, 0x141d0ec70)`), calls vtable `+0x18` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:751
- `0x141d0dfe0` · `StoreWindowPlacement` · `0x141d461d0` · `GetWindowPlacement(hwnd,&wp)` (cbSize `0x2c`), copies `rcNormalPosition` to `+0x28..+0x4c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:752

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 2.2 `Create` — verbatim body (log noise trimmed)
- `... log: OutputWindow.cpp:0x33e  "rd3d::COutputWindow::Create" (level 5) ...` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:753
- (`0x140057310` copies `param_2` into the local `std::wstring`). There is no hard-coded — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:754
- `GetClientRect(this+0x10)`; if the client area is empty it falls back to the helper window — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:755

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 2.3 Constructor (`0x141d0c540`)
- `if (EnumDisplayMonitors(0, 0, &LAB_141d0ecf0, &mon) != 0) { w = mon.right-mon.left; h = mon.bottom-mon.top; }` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:756

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 2.4 Window procedure (`0x141d0e410`) — resize and mode handling
- `WM_SIZE` · `0x0005` · stores `SIZE_*` in `+0xab`; if `flags & 0x80002 == 0x80002` and wParam is `SIZE_RESTORED`/`SIZE_MAXIMIZED`, switches to windowed: `flags = flags & ~0x80000 \| 0x10000`, re-applies style `+0x70`, `SetWindowPos(hwnd,0,0,0,0,0, SWP_NOSIZE\|SWP_NOMOVE\|SWP_NOZORDER\|SWP_FRAMECHANGED\|SWP_NOACTIVATE)` (`0x67`), then `OnCreated` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:757
- `WM_ACTIVATE` · `0x0006` · fullscreen minimise/restore handling (`ShowWindow(hwnd,6)` / `ShowWindow(hwnd,9)`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:758
- `WM_ERASEBKGND` · `0x0014` · swallowed when `+0x51` set — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:759
- `WM_SHOWWINDOW` · `0x0018` · `OnCreated` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:760
- `WM_GETMINMAXINFO` · `0x0024` · **minimum track size 640×480** (`0x280`,`0x1e0`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:761
- `WM_MOUSEMOVE` · `0x0200` · first-move init: flag `+0x188`, `ClipCursor`-class call (`DAT_144ec9c90`) and the `{0x18,3,hwnd}` call — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:762
- custom · `0x00ff` · accumulates window/monitor coordinates into `+0x18c/+0x194` and forwards them to the event sink — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:763
- mouse msgs · `0x201/0x202/0x204/0x205/0x207/0x208/0x20b/0x20c` · cursor-visibility reference count at `+0x194` (`ShowCursor`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:764
- `WM_CAPTURECHANGED` / `WM_MOUSELEAVE` · `0x0215` / `0x02a3` · resets the cursor-visibility counter / mouse-leave flag — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:765
- `device+0x18` / `device+0x1c`, and `CDevice3D12::Reset` (`0x141d44ef0`) calls — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:766

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 2.5 Fields proved by use
- `+0x08` · `HWND` · current window (`this[1]`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:767
- `+0x10` · `HWND` · window used for subclassing / `GWL_EXSTYLE` source (`this[2]`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:768
- `+0x28..+0x4c` · `WINDOWPLACEMENT.rcNormalPosition` · restore rect (`0x141d0dfe0`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:769
- `+0x54/+0x58` · `int` · monitor width/height — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:770
- `+0x5c/+0x60` · `int` · display (desktop) width/height — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:771
- `+0x150/+0x158` · ptr · two `0xb0`-byte objects (`0x141c367e0`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:772

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 3. Swapchain — every field the engine sets
- `if (FAILED) log "rd3d::CDevice3D12::SetupSwapChain" (Device3D12.cpp:0x3ad), return 0;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:773
- `+0x258` · `IDXGISwapChain1*` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:774
- `+0x2a8` · `CFrameBuffer12[0]` (0x38) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:775
- `+0x2e0` · `CFrameBuffer12[1]` (0x38) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:776

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 4.1 Object and vtable
- 4-entry device array at `+0x08` (stride `0x18`, ctor `0x140082590`), the vector at `+0x68`, the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:777

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 4.2 Methods found
- `0x141c434e0` · `CRenderInterface::CRenderInterface` · writes `"CRenderInterface"` (`0x1451e5438`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:778
- `0x141c43ba0` · `Reset/PreCreate` (called first by `CreateEngine`) · 0x141c43a10 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:779
- `0x141c44880` · `SetDevice(type)` · `0x1400e1970` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:780
- `0x141c54b30` · `GetSessionResource(idx, kind, ...)` · `0x141c57270`, `0x141c612b0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:781
- `0x141c57270` · `DumpUGLUTLeaks(filter)` · `0x141c57509` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:782
- `0x141c57bc0` · `SetPassProfile(id)` · `0x1400e8640` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:783
- `0x141c63400` · `ProcessSessionDelete(session)` · `0x141c634ae` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:784
- `0x141c63620` · `ProcessSessionCreateTerrain(...)` · `0x141c6371d` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:785
- `0x141c63880` · `ProcessSessionDeleteTerrain(...)` · `0x141c6396f` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:786
- `0x141c63c20` · `ProcessSessionCreateEmptyIsland(...)` · `0x141c63d1e` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:787
- `0x44d` invalid device type, `0x44e` pre-create manager, `0x44f` create manager, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:788
- `0x450` create renderer, `0x451` create session, `0x4b1..0x4bd` DXGI/D3D failures. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:789

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 4.3 Boot order (proved)
- Shutdown is `0x1400e1970`: `FUN_141c44be0` twice, `FUN_141c44880(iface,0)`, then — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:790
- `(**(code**)*DAT_1462d6d58)(iface,1)` (deleting dtor). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:791

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 5.1 `rd3d::CSessionManager`
- `CreateManager` case 7 (`0x141c3dd70`): `alloc(0x30)`, vtable `0x145207358`, `DAT_1462bc740 = p`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:792
- `log "rd3d::CSessionManager::CreateSession" (SessionManager.cpp:0xa9) with type` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:793

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 5.2 What a `CSession` owns
- `+0x68` · `0x188` · `0x141d10490` · session terrain layer A (height) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:794
- `+0x88` · `0x2d8` · `0x141efcba0` · scene/graph — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:795
- `+0x98` · `0x138` · `0x141dc49e0` · terrain pages (`*this = session`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:796
- `+0xb0` · `0x50` · inline · probe grid (`"CSessionProbeGrid"` lock) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:797

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 5.3 Interface → session handoff
- `log "rd3d::CRenderInterface::ProcessSessionCreate" (RenderInterface.cpp:0x4905)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:798
- `&PTR_FUN_1451fa770`, then adds it to the island vector; the terrain textures are created on — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:799
- `CSession+0x80` and consumed by the engine in `CRenderEngine::BeginFrame` via — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:800
- Session type is a plain `int` at `CSession+0x40`; `CreateSession` logs it. The enum itself is — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:801

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 6.2 `RegisterPasses` (`0x141c389b0`) — the frame graph, in order
- `engine->+0x318[passId]`. Registration order (this **is** the graph order inside each pass): — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:802
- (`FUN_141c41ad0` also appends the id to `engine->+0x360`, the active-pass list.) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:803

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 6.3 `BeginFrame` (`0x141c40ce0`)
- `"(all EssentialsLoaded() calls succeeded)"  /* 0x1451e4990 */` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:804
- 7. computes the render-scale/aspect at `+0x3c8/+0x3cc`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:805

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 6.6 Engine lifecycle helpers
- `0x141c40930` · `TestDevice`: calls device `Create/Reset`; if result 2 loops `Sleep(1000)` + `0x141d0e0c0` + `0x141c40b60` until essentials load; if 3 does the same once — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:806
- `0x141c42600` · `ApplyFrameParams(0x40-byte record, flags)`: applies settings to device (`+0xd8` vsync count, `+0xe0` vsync bool), collects dirty flags from managers/renderers (`+0x78/+0x80/+0x70/+0x88`), triggers a device reset (`0x14f92e160`) when `flags & 2` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:807

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 7. A frame, exactly
- 2. Build the 0x40-byte frame-parameter record from `session+0x3c` + the scene block; — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:808
- 6. `FUN_141c54c40(iface)` = **`CRenderInterface::EndFrame`**: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:809
- b. `FUN_141c56340(iface)` — TRS→matrix update (NOT a GPU flush; label withdrawn), — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:810
- manager/renderer EndFrame broadcasts (`+0x40/+0x48/+0x50/+0x58/+0x60`), — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:811
- manager/renderer finalize (`+0x68/+0x60/+0x68/+0x70`), — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:812

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 8.1 Back buffers — `CFrameBuffer12::Create` (`0x141d60be0`)
- and logs `"rd3d::CDevice3D12::CreateFrameBuffers"` (Device3D12.cpp:0x296) on failure. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:813

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 8.2 Resize — `CDevice3D12::Reset` (`0x141d44ef0`)
- Resize is therefore **polled per frame** from `COutputWindow+0x64/+0x68`; there is no — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:814

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 9. Frame timing and present pacing
- (no `ALLOW_TEARING`, no `DO_NOT_FLIP`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:815
- (`0x141cd1130`), which logs `"Present failed."` (Device3D.cpp:0x66), dumps the DirectX error, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:816
- then deliberately crashes (`FUN_1443d81d4(0x2a)`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:817
- After Present, two virtual calls on the object at `device+0xb8` with `(0,0,&+0x268)` and — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:818
- `(0,1,&+0x288)` — post-present fence/queue bookkeeping (exact interface NOT FOUND). — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:819
- `DAT_1462bc7d0+0x34..0x54` (current, delta, total, seconds) and the engine block at — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:820
- `engine+0x3d0..0x3e4`, wrapping at `DAT_14550df60` seconds. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:821

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 10. NOT FOUND
- 1 · `COutputWindow::Present` · `COutputWindow` has no present method; its primary vtable (`0x1451f5690`) has only 4 slots (dtor, GetHwnd, Attach, OnCreated) — the later entries belong to secondary base-class vtables (COL pointers interleaved). Present is device-side. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:822
- 2 · Class name of the `0xb8`-byte present aggregator `DAT_1462bc820` · No `.?AV` RTTI. Its dtor body `0x141e53000` writes no class-name literal. It holds 4 × `0x18` device entries at `+0x08` (built by `FUN_1443d619c(...,0x18,4,...)`) and is the only object whose `+0xb0` slot is called at frame end. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:823
- 3 · Concrete implementation of slot `+0xb0` (frame present entry) · The object is created indirectly; no WRITE xref to `DAT_1462bc820` exists in the program (only the clear at `0x141e53017`), so its vtable cannot be resolved statically. Call sites: `0x141c4194b` (`EndFrame`, args `0,0,!loading`), `0x141c40b8f` and `0x141c40519` (args `1,1`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:824
- 4 · Session-type enum (`Worldmap`, `Europe`, …) · No such strings in the binary; the type is a plain `int` at `CSession+0x40`, logged numerically by `0x141e96c20`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:825
- 5 · `COutputWindow` vtable slots 4/6 · The dump yields `.rdata` pointers `0x14566c4f0` / `0x14566c608` (MSVC secondary-vtable COL area), not code. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:826
- 6 · The `{0x18, 3, hwnd}` API called at the end of `Create` (`DAT_144ec9c30`) · Imported via a global function pointer; no symbol. Behaviour (returns non-zero once) matches `SetWindowDisplayAffinity`/DWM attribute, but the pointer is not named. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:827
- 7 · The two post-Present calls on `device+0xb8` (`vtable +0x70`) · Interface not named; arguments are `(0,0,&dev+0x268)` and `(0,1,&dev+0x288)`. Same offsets are also used as a `DXGI_QUERY_VIDEO_MEMORY_INFO` block in `CDevice3D12::GetInfo` (`0x141d454a0`), so the two uses could not be reconciled statically. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:828
- 8 · Query heap / occlusion query objects in this layer · `BeginFrame`/`EndFrame`/`ExecutePassList` create none; no `CreateQueryHeap` call site in these functions. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:829
- 9 · `CSessionManager` vtable slots 3 and 8 · Targets `0x141e96940` / `0x141e96be0` are not functions in the program (`?`), no body recovered. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:830

#### 3.E2 Evidence — sessions, frame loop, window (source `anno1800/reference/testings/RD3D-SESSION.md`) / 11. Evidence index
- window create · `0x141d0d6b0` (log `OutputWindow.cpp:0x33e/0x346`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:831
- device reset/resize · `0x141d44ef0` (log `Device3D12.cpp:0x1bf/0x1c5/0x1cd`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:832
- base device reset · `0x141cd0f40` (log `Device3D.cpp:0x4e`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:833
- frame buffers · `0x141d45900` (log `Device3D12.cpp:0x296`), `0x141d60be0` (log `FrameBuffer12.cpp:0x3f/0x6c/0x7e/0x91`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:834
- engine create · `0x141c43a10` → `0x141c3f7b0` (log `RenderEngine.cpp:0x4c0/0x4d9/0x525/0x54d`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:835
- engine begin frame · `0x141c40ce0` (log `RenderEngine.cpp:0x682/0x68b`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:836
- session manager · `0x141e96c20` / `0x141e96f80` (log `SessionManager.cpp:0xa9/0xba/0xbf`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:837

#### 11.E4 Evidence — WPF D3DImage host (source `anno1800/engine/ENGINE-WPF-D3DIMAGE.md`)
- `D3DImage` accepts **only** an `IDirect3DSurface9`. A D3D12 renderer therefore cannot hand it a — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2956
- `Rendering/D3DImagePresenter.cs` and hosts it in `Window/WpfViewerHost.cs`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2957

#### 11.E4 Evidence — WPF D3DImage host (source `anno1800/engine/ENGINE-WPF-D3DIMAGE.md`) / Rules the implementation follows
- `B8G8R8A8_UNorm` on DXGI, `A8R8G8B8` on D3D9 · a format mismatch makes WPF convert the surface on the CPU · `D3DImagePresenter.Create` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2958
- `SetBackBuffer` once · calling it per frame rebuilds WPF's composition wrapper · `Present` (`_backBufferSet`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2959
- two shared slots, ping-pong · the renderer fills one while the bridge copies the other · `Slots = 2`, `Shared12(slot)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2960
- present one frame behind · the fence for frame N-1 has had a whole frame to complete, so the copy rarely waits · `Dx12Viewer.RunWpf` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2961
- `Dispatcher.BeginInvoke`, not `Invoke` · the render thread must never block on the UI thread · `Present` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2962
- `Lock` → `AddDirtyRect` → `Unlock` · the critical section stays on the UI thread and is three calls · `Present` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2963
- `DeviceContext.Flush()` before the message · WPF must not compose a surface whose copy is still queued · `Present` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2964
- fixed render size, `BitmapScalingMode.Linear` · resizing the back buffer per window pixel recreates GPU resources · `WpfViewerHost.Run` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2965
- pacing on `CompositionTarget.Rendering` · do not queue frames the compositor discards · `RunWpf(framePacing)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2966

#### 11.E4 Evidence — WPF D3DImage host (source `anno1800/engine/ENGINE-WPF-D3DIMAGE.md`) / Measured
- single shared texture, `Dispatcher.Invoke`, wait on the just-submitted fence · 320 — [SUSPECT (capture)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2967

#### 11.E4 Evidence — WPF D3DImage host (source `anno1800/engine/ENGINE-WPF-D3DIMAGE.md`) / Limits that remain
- The `--wpf` path is additive: `--screenshot`, `--stream-shots` and `ISLAND_ORBIT_CAPTURE` still — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2968

### 8.B14 (extract batch-14)
#### COutputWindow
- Two windows, no HWND_MESSAGE: L"Anno 1800" (RegisterClassExW, Create 0x141d0d6b0) and "Invisible" 128x128 helper (RegisterClassExA, ctor 0x141d0c540); singleton DAT_1462d7758 (0x141d0c5dc); main HWND +0x10 (0x141d0dbd4) — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:384-392
- Function map: ctor/dtor 0x141d0c540/0x141d0c820; Create 0x141d0d6b0; SetOutputWindow 0x141d0d630; WndProc 0x141d0ec70 -> 0x141d0e410; pump 0x141d0e0c0; ApplyStyle 0x141d0e2b0; UpdateRenderSize 0x141d0e2f0 -> 0x14f931440; placement save/restore 0x141d0dfe0 / 0x141d0e050 -> 0x14f92f8c0; leave maximized 0x141d0df60; SetCursorForClient 0x141d0d5a0; SetRawMouse 0x140ad5e50; mode switch 0x14f92e160; ComputeStyle 0x14f930d60; UpdateClipCursor 0x14f932200; bootstrap 0x1400e2860, per-frame pump 0x1400e2820 — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:399-417
- Log paths 0x1451f62e0 (OutputWindow.cpp, lines 0x33e/0x346), 0x1451f7a30 (Device3D12.cpp: 0x141d44fa8, 0x141d4637c, 0x141d459b2, 0x141d45f8d), 0x1451ec020 (Device3D.cpp: 0x141cd0fd7, 0x141cd11b0) — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:419-423
- Layout 0x1a0 B, vtable 0x1451f5690 (slots 0x141d0c7e0, 0x1400ea3b0, 0x141d0d630, 0x141d0e2f0, 0x14566c4f0); +0x08 size source; +0x10 main; +0x18 helper; +0x20 prev WNDPROC; +0x28..+0x4c WINDOWPLACEMENT; +0x50/+0x51 builtin WndProc / erase fallthrough; +0x54/+0x58 monitor; +0x5c/+0x60 desktop client; +0x64/+0x68 live client; +0x6c style flags; +0x70 last style; +0x78 HICON; +0x80 cursor frames; +0x88..+0x94 window rect; +0xa8 adopted window; +0xa9 no SetFocus; +0xaa focused; +0xab/+0xac min/max; +0xad close; +0xe8/+0x128/+0x168 sinks; +0x180/+0x184 cursor anim; +0x188 move seen; +0x189 raw mouse; +0x18c/+0x190 raw accumulators; +0x194 buttons; +0x198 TrackMouseEvent armed — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:425-457
- Older "+0x08 = copy of main HWND" and "+0xa8 = no window" wrong: +0x08 size source; +0xa8 adopted external window — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1487-1488
- Helper: WNDCLASSEX 0x50, style 0, proc 0x141d0ece0, BLACK_BRUSH, "Invisible" 0x145135ab0; CreateWindowExA(0,...,0,0,0,128,128) 0x141d0c7bc — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:461-479
- UpdateRenderSize 0x14f931440: degenerate main rect -> size source = helper; SetWindowPos(helper,...,0x14) mirror; +0x64/+0x68 from source; +0x8 == +0x18 sentinel used at 0x141d46507..0x141d4650f — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:481-507
- Purpose: minimized window 0x0 client rect — [INFERRED] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:502-503
- Main class: CS_DBLCLKS, proc 0x141d0ec70, IDC_ARROW, BLACK_BRUSH, RegisterClassExW 0x141d0db2a; name/title from 0x145054f78 — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:514-524
- Size clamp to desktop client; log strings 0x1451f62a0, 0x1451f6360; requested size from DAT_1462bc270 (+0x74, +0xec) — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:526-529
- CreateWindowExW: exstyle 0; 0xCF0000 / 0xCA0000 / 0x80080000 by flags 0x1 / 0x10008; X,Y CW_USEDEFAULT or 0 with 0x10000 — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:531-546
- Post-create sequence and no AdjustWindowRectEx (not imported, 804 imports) — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:548-553
- Icon anno7.png (0x141fa7710 decode, 0x141d0ca70 HICON, WM_SETICON) — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:555-557
- Style flag bits 0x1 resize, 0x2 maximized, 0x4 alt borderless, 0x8 borderless, 0x10000 monitor-cover, 0x20000 set by Create, 0x80000 restore on activate, 0x100000 listed as maximized+borderless test bit (test uses 0x10002) — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:561-576
#### Pump and WndProc
- Pump 0x141d0e0c0 (from 0x1400e282d and TestDevice 0x141c40982): quit if +0xa8 or +0xad; per-frame sink(w,h); PeekMessageA PM_REMOVE loop; cursor anim; SetThreadExecutionState(2) when (flags&0x10002)==0x10002; no WM_QUIT; on 0 sets DAT_1462bc250+0x340 — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:580-609
- +0xa8 only writer SetOutputWindow 0x141d0d681, reached only via vtable slot 2 (0x1451f56a0) — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:611-616
- WndProc dispatch, sink-first rule, jump tables 0x141d0e4be / 0x141d0e8b2 — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:620-627
- Message cases: WM_SIZE 0x141d0e61f; WM_SETFOCUS/KILLFOCUS; WM_ERASEBKGND; WM_SHOWWINDOW; WM_SETCURSOR; WM_GETMINMAXINFO 640x480 (0x141d0e6e8); WM_NCCREATE SetThreadCursorCreationScaling(1); WM_SYSCOMMAND SC_KEYMENU suppressed; mouse/button mask with capture; WM_MOUSELEAVE; default CallWindowProcA/DefWindowProcW — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:629-652
- WM_ACTIVATE self-minimize in 0x10002 state, restore in 0x80002 — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:654-668
- WM_CLOSE: listener +0x128 unless wParam 0x3e9757 (sent by game_init 0x1400df074..0x1400df091); +0xad=1 — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:670-684, 1489
- Destructor 0x141d0c820 teardown order — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:686-689
- +0x51 ever reset to 1 — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1511
#### Input
- Raw mouse SetRawMouse 0x140ad5e50 (usage 1/2, no INPUTSINK); WM_INPUT 0x141d0e6fd: relative accumulate, absolute round(v/65535*virtual screen) overwrite, no clamp, synthetic WM_MOUSEMOVE to sink (0x141d0e820..0x141d0e86e) — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:693-748
- Cursor: SetCursorForClient 0x141d0d5a0 engine-managed ShowCursor; .cur/.ani (0x1451f62c0/0x1451f62d0) else "%ls_%04d.png"; 0x141d0ccf0, 0x141d0ca70, 0x140ad5c90 — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:752-759
- UpdateClipCursor 0x14f932200 from SetupSwapChain 0x141d4655e — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:761-763
- Keyboard via FUN_1423b7850 (vtables 0x1452fb1c0, 0x145bade48, 0x145bade70, 0x145baddec); VK table 0x1452fb250 (31 bindable: BACK, TAB, RETURN, SHIFT, CONTROL, MENU, PAUSE, CAPITAL, ESCAPE, SPACE, PRIOR, NEXT, END, HOME, arrows, SNAPSHOT, INSERT, DELETE, 0-9); modifiers shift 0x003 / ctrl 0x0C0 / alt 0x300; dispatch 0x1423b72c0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:767-800
- SNAPSHOT event (vptr 0x1451f56b8), WIN keys release-all; MapVirtualKeyW 0x1423b7cd0, GetKeyNameTextW 0x1423b7cf7, GetKeyboardLayout 0x1423b7e54, XInputSetState 0x1423b7741; no DirectInput/hooks — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:801-806
- msg 0x51 case (vtable[0x48] + FUN_1423b7be0) meaning — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1514
- DPI-unaware (manifest at file 0x19812369 asInvoker + CommonControls 6.0; no DPI APIs) — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:812-817
#### Modes
- FUN_14f92e160 modes 0/1/2 (thunk 0x141d0dd30; jumps 0x14f82d710, 0x158bc3fa5), SetWindowPos flags 0x24; XOR consts 0x1526aa0b4 -> 9, 0x1526aa0b8 -> 0x24 — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:821-835
- Backend mode 0x1400e2b00: "DX12" 0x145055380 ->1, "Fusion" 0x14504fec4 ->2, else 0; FUN_141d07980 D3D12 probe (0xc000) — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:837-841
- Win32 pointer table 0x144ec9000 copied from IAT (.impdata 0x159a44000) by .debug$P initialiser; 48 mappings listed in source — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:845-877
#### Swapchain / Present / Reset
- SetupSwapChain 0x141d461d0 desc at device+0x210 (Width +0x18, Height +0x1c, Format table 0x1451f5920[+0x10], SampleDesc{1,0}, usage 0x20, 2 buffers, FLIP_DISCARD 4, alpha IGNORE 3, Flags 0x2) — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:927-947
- Format table 0x1451f5920: UNKNOWN, D16_UNORM 55, D24_UNORM_S8_UINT 45, D32_FLOAT_S8X24_UINT 20, D32_FLOAT 40, B8G8R8X8_UNORM 88, R8G8B8A8_UNORM 28, R8G8B8A8_SNORM 31 — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:949-952, 1483
- CDevice3D ctor 0x141cd0d80 (vtable 0x1451ec688; singleton 0x1462bc5e0 at 0x141cd0e16): colour idx 6, depth idx 3 — sole writer — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:954-965
- Fullscreen desc device+0x240 — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:967-970
- CreateSwapChainForHwnd [RAX+0x78]; MakeWindowAssociation(hwnd,7); exclusive SetFullscreenState(TRUE) only with flags 0x10002 and real window — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:974-1002
- Present wrapper FUN_141d453d0 (vtable 0x1451f3b70 slot 6), Present(settings+0x70, 0); older "CALL [reg+0x40] 2,501 hits" method wrong ([reg+0x40] = MakeWindowAssociation) — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1006-1034, 1485-1486
- device+0x70 = 2 — [INFERRED] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1015, 1515
- No frame-latency waitable; no IDXGISwapChain2/3 IID; GetHwnd [RAX+0xa0] at 0x141d44e5f — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1036-1041
- OnPresentFailed 0x141cd1130 — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1043-1045
- CDevice3D12 vtable 0x1451f3b70 slots (IsCurrent 0x18 = 0x141d44e30; Reset 0x20 = 0x141d44ef0; 0x28 guard stub 0x14004ee00; CreateFrameBuffers 0x88 0x141d45900; release 0x90 0x141d45b10); older base 0x1451f3b68 / Reset 0x28 wrong — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1049-1062, 1482
- Resize: BeginFrame 0x141c40ce0 -> TestDevice 0x141c40930 -> IsCurrent 2 (sleep+pump) / 3 -> FUN_141c40b60 -> Reset (0x141c40c41); not WM_SIZE — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1064-1078, 1484
- CDevice3D::Reset 0x141cd0f40 (+0x51=0, size copy, "BackBuffer size {}x{}\n" 0x1451ebff8); CDevice3D12::Reset 0x141d44ef0 full rebuild + ResizeBuffers(2,w,h,fmt,0) — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1080-1109; Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1166-1191
- device+0x80 object class, IID DAT_1451f38a8 — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1512-1513
- Creation order app init 0x1400e2320 ... CRenderEngine::Create 0x141c43a10 -> CDevice3D12::Create 0x141d44780 -> CreateDevice (D3D12CreateDevice via [0x1462944d0]) -> SetupSwapChain; boot failure strings — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1113-1133
- Window ini keys FullscreenType, ScreenX/YSize, Resizeable, NoWindowFrame, RefreshRate; DisableInputWhenClientIsNotFocused — [PROVEN] — src: Old docs/anno1800/ANNO1800-17-GRAPHICS-SETTINGS.md:1668-1673, 1701, 1709-1711
#### Input-action ids
- 0x144257690 JSON option builder, 299 entries (body 0x144257690..0x14425B6FA, 16,491 B); literals 0x1454beae0, 0x1454beb08, 0x1454be9a0 — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1148-1161
- Older 222-row "full table" claim withdrawn; extractor ordinal bug — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1490-1491
- Callers 0x1429F50B5, 0x142A86341, 0x142CEA55B, 0x142CEC533, 0x142CEE0C0; {"selection","options"} property serialiser — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1165-1183
- Invalid 0x5044C610, AnyKey 0x58DEC725 stored ids (0x1441f96b9..0x1441f96f1) — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1183-1186
- Ladder 0x14247ADC0..0x14247C070: 299 ids, injective; Blocked 0, Invalid -1, AnyKey 13, Quicksave 163, ScreenCaptureTakePhoto 191, max 296 (0x502AAF47); tail pairs in source — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1190-1215
- Ladder callers (15, BN xref) and 787 variable refs — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1217-1222
- Registrar 0x1423C1200 lookup/binding layouts (8-byte {u32 value,u16 ordinal}; 0x38-byte binding), 371 refs — [PROVEN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1224-1253
- Singleton 0x1462DA330 zero in file; .rdata tail protection contradiction (header MEM_WRITE vs BN r--) — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1255-1264, 1492-1493
- Id derivation: no standard hash matches — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1266-1275
- TSV copy research/anno1800/old-docs/engine/engine-input-actions.tsv is still the 222-row prefix; regenerate via tools/annore/re/input_actions.py — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1137-1140, 1282-1291

#### Recheck additions (recheck batch-14): Win32 import slots, helper-window and swapchain branch addresses
- Addresses 0x14f931496 not in engine docs; source line: 14f931478: JMP 0x14f931496 14f931485: MOV RAX,qword ptr [RBX + 0x18]      ; helper HWND — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:490
- Addresses 0x14f9314d7 not in engine docs; source line: 14f931491: CMP RAX,RCX / JNZ 0x14f9314d7       ; helper != main -> skip the SetWindowPos — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:493
- Addresses 0x141d0db87 not in engine docs; source line: 141d0db71: JNZ 0x141d0db87               ;   -> borderless 141d0db73: OR R9,0xcf0000                ;   WS_OVERLAPPEDWINDOW — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:536
- Addresses 0x144ec9b80 not in engine docs; source line: [RCX + 0x10]`, `1400df091: CALL qword ptr [0x144ec9b80]` `SendMessageA(hwnd, WM_CLOSE, 0x3e9757, 0)`. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:684
- Addresses 0x144ec9b28 not in engine docs; source line: 140ad5e90: CALL qword ptr [0x144ec9b28]           ; ScreenToClient(hwnd, &pt) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:699
- Addresses 0x144ec9c60 not in engine docs; source line: | `0x144ec9c80` | `CreateWindowExA` | `0x144ec9c60` | `ShowWindow` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:853
- Addresses 0x144ec9b90, 0x144ec9c68 not in engine docs; source line: | `0x144ec9c68` | `UpdateWindow` | `0x144ec9b90` | `DestroyWindow` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:854
- Addresses 0x144ec9a48 not in engine docs; source line: | `0x144ec9a68` | `CallWindowProcA` | `0x144ec9a48` | `SetWindowLongA` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:857
- Addresses 0x144ec9ab8, 0x144ec9c88 not in engine docs; source line: | `0x144ec9c88` | `SetWindowLongPtrA` | `0x144ec9ab8` | `GetWindowLongPtrA` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:858
- Addresses 0x144ec9a50, 0x144ec9ae0 not in engine docs; source line: | `0x144ec9ae0` | `SetWindowPos` | `0x144ec9a50` | `GetClientRect` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:859
- Addresses 0x144ec9b00, 0x144ec9b10 not in engine docs; source line: | `0x144ec9b10` | `GetWindowRect` | `0x144ec9b00` | `GetWindowPlacement` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:860
- Addresses 0x144ec9a58, 0x144ec9af8 not in engine docs; source line: | `0x144ec9af8` | `SetWindowPlacement` | `0x144ec9a58` | `GetDesktopWindow` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:861
- Addresses 0x144ec9bb8 not in engine docs; source line: | `0x144ec9bb8` | `PtInRect` | `0x144ec9bd0` | `RegisterRawInputDevices` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:866
- Addresses 0x144ec9a88 not in engine docs; source line: | `0x144ec9a78` | `GetRawInputData` | `0x144ec9a88` | `SetCapture` | — [SUSPECT (capture)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:867
- Addresses 0x144ec9a80, 0x144ec9c30 not in engine docs; source line: | `0x144ec9a80` | `ReleaseCapture` | `0x144ec9c30` | `TrackMouseEvent` | — [SUSPECT (capture)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:868
- Addresses 0x144ec9a60 not in engine docs; source line: | `0x144ec9b80` | `SendMessageA` | `0x144ec9a60` | `SetWindowTextA` | — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:871
- Addresses 0x141d4547a not in engine docs; source line: 141d453ed: TEST RCX,RCX / 141d453f0: JZ 0x141d4547a   ; no swapchain -> return — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1018
- Addresses 0x141d450c3 not in engine docs; source line: 141d44f4d: TEST AL,AL / JNZ 0x141d450c3           ;   failure: "SetupSwapChain() failed!\n"; swapchain null: "m_pSwapChain is null!\n" — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-18-CAMERA-WINDOW-INPUT.md:1091

### 8.B15 (extract batch-15)

#### engine.ini Window / Capture blocks
- Window: ScreenXSize, ScreenYSize, RefreshRate, FullscreenType, NoWindowFrame, Resizeable, Gamma; Capture: Autostart, FixedFPS, Prefix, Format, VideoCompression, ScreenshotFormat (values from one user ini) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:973
- Live gfx+0x18 = width (3840), +0x1c = height (2160) (older doc had them swapped); Present sync interval at +0x70 = 1 — [SUSPECT (capture)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:1123
- Log sample rd3d::COutputWindow::Create "Display 0: 3840 x 2160 resolution" — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-20-EXE-MAP-TOOLING.md:857

### 8.B17 (extract batch-17)
#### Camera
- camera.xml fields; reader offsets 0x140b502e0 (+0x1c..+0x3c); 0x1413e57d0 eye = focus - direction*Height; Height offset along HORIZONTAL direction (y lane multiplied by zero at 0x1413e5abc) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../HARDCODE-SWEEP.md:57,89
- Engine ships MinFromHeight 5.0 and MinTerrainDistance 2.0 (clamp not implemented in viewer) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../HARDCODE-SWEEP.md:90
- Engine runtime near/far not recovered; cProjDesc pair constants.fxh:218 — [UNKNOWN] — src: Old docs/.../HARDCODE-SWEEP.md:75
- Viewer camera defaults (Pitch 0.875, FOV 0.55, sensitivity 0.008, PitchLimit ±1.5533 etc.) are viewer rules — hardcode suspects — [LEAD (old doc, unconfirmed)] — src: Old docs/.../HARDCODE-SWEEP.md:74-77
#### Present / window config
- Present sync interval read from CEngineSettings+0x70; FullscreenType/SetFullscreenState gate window->flags & 0x10002 (see ENGINE-SETTINGS-MAP) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../testings/ENGINE-SETTINGS.md:57-58,96-97

### 8.B18 (extract batch-18)
#### Window bootstrap from engine.ini
- FUN_1400df8a0 reads ScreenXSize/ScreenYSize (cfg+0xe8/+0xec) as 16-bit into the window descriptor, plus quality name; Window section keys RefreshRate +0xf0, FullscreenType +0xf4, NoWindowFrame +0xf8, Resizeable +0xf9, Gamma +0xfc (see ENGINE-SETTINGS map) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/archive/testings/RD3D-CONFIG-KEYS.md:99

### 8.B22 (extract batch-22)

#### Resolution / device reset (SETTINGS-AUDIT §3.7, §5)
- Resolution source engine.ini Window.ScreenXSize/ScreenYSize; fallback desktop client rect (0x140a6d3fb GetDesktopWindow -> 0x140a6d409 GetClientRect -> 0x140a6d417 MOV [rdi+0xe8],eax; 0x140a6d425 +0xec) — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/SETTINGS-AUDIT-2026-11-12.md:365
- rd3d::CDevice3D::Reset 0x141cd0f40: 0x141cd0f78 MOV EAX,[RDX+0x64] client width -> 0x141cd0f7b [RCX+0x18]; 0x141cd0f7e/0x141cd0f81 height [RDX+0x68] -> [RCX+0x1c] — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/SETTINGS-AUDIT-2026-11-12.md:366,522-526
- rd3d::CDevice3D12::Reset 0x141d44ef0 (vtable +0x20): 0x141d44f1a CALL 0x141cd0f40; 0x141d44f36 CALL [RAX+0x30] release descriptor/allocator at device+0x80; 0x141d44f3f CALL [RAX+0x90] = 0x141d45b10 release 2 frame buffers at device+0x2a8; 0x141d44f48 CALL 0x141d461d0 SetupSwapChain; 0x141d45241 CALL [RAX+0x68] ResizeBuffers(2,w,h,fmt,0); 0x141d45392 CALL [RAX+0x88] = 0x141d45900 CreateFrameBuffers — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/SETTINGS-AUDIT-2026-11-12.md:527-533
- SetupSwapChain 0x141d461d0: DXGI_SWAP_CHAIN_DESC1 (0x30 B) at device+0x210: 0x141d4621c/0x141d4621f Width, 0x141d46225/0x141d46228 Height (+0x214), 0x141d46248/0x141d4624e SampleDesc={1,0} at +0x220, Flags +0x23c = 0x2 (0x141d4627e); BufferCount 2 — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/SETTINGS-AUDIT-2026-11-12.md:346,534-549
- Reset trigger is per-frame: BeginFrame -> TestDevice -> FUN_141c40b60 (0x141c40c41 CALL [RAX+0x20]) after IsCurrent() (vtable +0x18) returns 3; resize can be one frame late (ENGINE-WINDOW.md §12, §19.1) — [PROVEN (old doc; re-verify)] — src: Old docs/anno1800/archive/superseded-2026-11-27/docs-audit/SETTINGS-AUDIT-2026-11-12.md:540-544

### 8.B24 (extract batch-24)

#### Loading screen data
- assets.xml LoadingScene asset GUID 501477 (lines 2403933-2404590): BackgroundImageFolderMain data/ui/2kimages/main/assets16/loadingmoodmain; BackgroundImageFolderDLCs .../loadingmooddlcs; LoadingTipInterval 20000; LoadingTips 140 text ids; LoadingMessageTexts 1 item TextGroup 1446699558; DefaultLoadingMessageText 145005 ("Loading...", texts_english.xml:146489); GamepadActionButtonPrompts 8929/8930 — [PROVEN (old doc, game data)] — src: Old docs/E/ENGINE-LOADING-SCREEN.md:43-54,90-91
- Paintings: 13 main (asset_mood_painting_01,02,03,05,06,10,12,14; bgr_loading_mood01..05), 4 mips 1920x1080..240x135 BC7; DLC 4 more — [PROVEN (old doc, game data)] — src: Old docs/E/ENGINE-LOADING-SCREEN.md:58-66
- Painting selection rule NOT FOUND; LoadingAnimation3 texture not located; engine load-progress weights NOT FOUND — [NOT FOUND] — src: Old docs/E/ENGINE-LOADING-SCREEN.md:71-72,198-203
- Scene data/ui/studio/generated/loadingscene (PHXSC, 12,630 B; console 11,572 B) element names LoadingImage, LoadingAnimation3, LoadingTips_Centre, Text_Loading2, MPPeerLoadingList, brush_stroke_top/bottom.png, etc.; property stream not decoded — [PROVEN names / NOT RECOVERED layout] — src: Old docs/E/ENGINE-LOADING-SCREEN.md:99-116
- Brush bands brush_stroke_top_0.dds / bottom_0.dds 1920x56 BC7 — [PROVEN (old doc, game data)] — src: Old docs/E/ENGINE-LOADING-SCREEN.md:120-123
- texts_<language>.xml (12 languages); game language is user state — [PROVEN (old doc)] — src: Old docs/E/ENGINE-LOADING-SCREEN.md:84-86

### 8.B26 (extract batch-26)
#### Swapchain / present / window
- CDevice3D12::SetupSwapChain 0x141d461d0 DESC1: Width/Height window+0x64/+0x68; Format = formatTable[dev+0x10], table 0x1451f5920 (12 entries: 0, R16_FLOAT, D24S8, D32S8X24, D32_FLOAT, B8G8R8X8, R8G8B8A8, R8G8B8A8_SNORM, R8G8B8A8_SRGB, B8G8R8A8, A8, R8); Stereo 0; SampleDesc {1,0}; Usage 0x20; BufferCount 2; Scaling 0 STRETCH; SwapEffect 4 FLIP_DISCARD; AlphaMode 3 IGNORE; Flags 2 ALLOW_MODE_SWITCH — [PROVEN (old doc)] — src: Old docs/E/ENGINE-RENDERER.md:143-166
- Runtime-selected format index not statically recoverable — [UNKNOWN] — src: Old docs/E/ENGINE-RENDERER.md:168-169
- MakeWindowAssociation(hwnd,7); Present(settings+0x70,0); resize = ResizeBuffers(2,...) then recreate both CFrameBuffer12 — [PROVEN] — src: Old docs/E/ENGINE-RENDERER.md:171-175
- Shipped data/config/engine/enginesettings/default.xml carries only ViewDistance / LODDistances per quality level (no sync interval) — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-RENDERER.md:172-174
- CDevice3D12::Present 0x141d453d0 (device vtable 0x1451f3b70 slot 6): swapchain device+0x258 (0x141d453e6), Flags 0, IDXGISwapChain::Present vtable +0x40, interval = [[0x1462bc5e8]+0x70] (0x141d45429); only Present call in image (Present1 never) ; 0x1462d7758+0x6c is the window-mode bitfield — [PROVEN] — src: Old docs/E/ENGINE-RENDERER.md:179-193
- No frame-latency path: no IDXGISwapChain2/3 GUID, no FRAME_LATENCY_WAITABLE_OBJECT, no SetMaximumFrameLatency/GetFrameLatencyWaitableObject/Present1/DO_NOT_WAIT/Sleep — [NOT PRESENT (scan)] — src: Old docs/E/ENGINE-RENDERER.md:195-199
- COutputWindow::Create 0x141d0d6b0: RegisterClassExW 0x141d0dcb8, CreateWindowExW 0x141d0dbce, styles 0xCF0000 resizable, 0xCA0000 fixed, 0x80080000 borderless popup (doc also writes 0x0080080000); class name runtime wstring; no DPI API imported — [PROVEN] — src: Old docs/E/ENGINE-RENDERER.md:177,205-208
- Viewer parity note: viewer extras QueryInterface<IDXGISwapChain3> and per-buffer fence wait not in engine — [LEAD (old doc, unconfirmed)] — src: Old docs/E/ENGINE-RENDERER.md:210-215

### 8.B28 (extract batch-28)
#### Window subsystem overview (src ENGINE-WINDOW.md; Ghidra ghproj_anim with 5,121 log-string names, ghproj_targets second pass)
- Two windows, no message-only window (HWND_MESSAGE never used): main class/title L"Anno 1800" (RegisterClassExW) via rd3d::COutputWindow::Create 0x141d0d6b0; hidden helper "Invisible" (ANSI, RegisterClassExA) 128x128 via COutputWindow ctor 0x141d0c540 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-WINDOW.md:23-28,166-168
- Singleton DAT_1462d7758 (141d0c5dc MOV [0x1462d7758],RDI); main HWND at +0x10 (141d0dbd4) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:30-32
- Fullscreen borderless, except maximized+borderless state calls IDXGISwapChain::SetFullscreenState(TRUE) — [PROVEN (per §11)] — src: Old docs/.../engine/ENGINE-WINDOW.md:33-34
- Process DPI-unaware: no dpiAware in manifest, no SetProcessDpiAwareness*/SetProcessDPIAware imported or resolved — [PROVEN / NOT PRESENT] — src: Old docs/.../engine/ENGINE-WINDOW.md:35-36
- Keyboard polled with GetAsyncKeyState via 256-entry virtual-key table to 31 bindable key ids, not WM_KEYDOWN — [PROVEN (per §8/§19.5)] — src: Old docs/.../engine/ENGINE-WINDOW.md:37-38
- Back buffer DXGI_FORMAT_R8G8B8A8_UNORM, FLIP_DISCARD, 2 buffers, no MSAA, no sRGB; device+0x10=6 written once by CDevice3D ctor — [PROVEN (per §11.1/§19.2)] — src: Old docs/.../engine/ENGINE-WINDOW.md:39-40
- Resize not WM_SIZE-driven: BeginFrame calls device IsCurrent() (vtable 0x18) each frame, Reset() (vtable 0x20) when it returns 3 — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:41-42
- Correction: CDevice3D12 vtable base 0x1451f3b70 (not 0x1451f3b68), Reset is slot 4 / offset 0x20 — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:15-17
#### Function map
- 0x141d0c540 ctor (registers "Invisible", helper, desktop/monitor size); 0x141d0c820 dtor (ClipCursor(0), icons, DestroyWindow x2, clears singleton); 0x141d0d6b0 Create; 0x141d0d630 SetOutputWindow(HWND) adopts external HWND via SetWindowLongPtrA(GWLP_WNDPROC); 0x141d0ec70 static WndProc -> 0x141d0e410 real WndProc; 0x141d0e0c0 message pump; 0x141d0e2b0 ApplyStyle; 0x141d0e2f0 -> 0x14f931440 UpdateRenderSize (vtable slot 3); 0x141d0dfe0/0x141d0e050 -> 0x14f92f8c0 save/restore WINDOWPLACEMENT; 0x141d0df60 leave maximized; 0x141d0d5a0 SetCursorForClient; 0x140ad5e50 SetRawMouse; 0x14f92e160 mode switch; 0x14f930d60 ComputeStyle; 0x14f932200 UpdateClipCursor; 0x1400e2860 window bootstrap; 0x1400e2820 per-frame pump; 0x141d461d0 CDevice3D12::SetupSwapChain; 0x141d44ef0 CDevice3D12::Reset; 0x141cd0f40 CDevice3D::Reset — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:48-70
- Source-path log tags: 0x1451f62e0 ...RenderEngine\Common\Utilities\Window\OutputWindow.cpp (141d0d76d/141d0d925, lines 0x33e/0x346); 0x1451f7a30 ...DirectX12\Device3D\Device3D12.cpp (141d44fa8 Reset, 141d4637c SetupSwapChain, 141d459b2 CreateFrameBuffers, 141d45f8d CreateDevice); 0x1451ec020 ...Common\Device3D\Device3D.cpp (141cd0fd7 Reset, 141cd11b0 OnPresentFailed) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:72-81
#### COutputWindow layout (0x1a0 bytes, FUN_1443d5968(0x1a0); vtable 0x1451f5690)
- vtable slots [0]=0x141d0c7e0, [1]=0x1400ea3b0 (get command queue), [2]=0x141d0d630, [3]=0x141d0e2f0, [4]=0x14566c4f0 — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:87-93
- +0x08 HWND size/render source (main or helper; 141d0dbfe, 14f931474, 14f93148d); +0x10 main HWND; +0x18 helper HWND (141d0c7c2); +0x20 previous WNDPROC (141d0d69b/141d0d6a1); +0x28..+0x4c WINDOWPLACEMENT copy; +0x50 u8 use built-in WndProc and +0x51 u8 let WM_ERASEBKGND through (141d0c5f3 MOV word [RDI+0x50],0x101; +0x51 cleared 141cd0f74 in CDevice3D::Reset); +0x54/+0x58 primary monitor w/h (141d0c722/725); +0x5c/+0x60 desktop client w/h (141d0c6e2/6eb); +0x64/+0x68 live client w/h; +0x6c style flag word; +0x70 last GWL_STYLE (141d0dbe5); +0x78 HICON from data/graphics/ui/appicons/anno7.png (1400e2965); +0x80 cursor animation array; +0x88/+0x8c window rect left/top; +0x90/+0x94 SetWindowPos w/h (14f92e34a/353); +0xa8 adopted external window flag (only SetOutputWindow 141d0d681; read 141d0e0d0, 141d0eca0); +0xa9 suppress SetFocus; +0xaa focused; +0xab/+0xac minimized/maximized; +0xad close requested (141d0e529); +0xe8 message sink #1; +0x128 close sink; +0x168 per-frame sink (clientW,clientH); +0x180 cursor anim start tick; +0x184 cursor anim index; +0x188 mouse-move seen; +0x189 raw mouse enabled; +0x18c/+0x190 raw accum x/y; +0x194 button mask; +0x198 TrackMouseEvent armed — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:91-124
#### Helper window and main window creation
- Helper WNDCLASSEX: cbSize 0x50, style 0, lpfnWndProc 0x141d0ece0, hbrBackground GetStockObject(4) BLACK_BRUSH, class "Invisible" at 0x145135ab0; CreateWindowExA(0,"Invisible","Invisible",0,0,0,128,128,...) — imports GetStockObject [0x144ec90e0], GetModuleHandleA [0x144ec9660], RegisterClassExA [0x144ec9c78], CreateWindowExA [0x144ec9c80] — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:130-168
- UpdateRenderSize 0x14f931440: GetClientRect(main); if degenerate +0x8=helper and skip SetWindowPos, else +0x8=main and SetWindowPos(helper,0,0,0,w,h,0x14); then GetClientRect(+0x8) -> +0x64/+0x68 (avoids 0x0 back buffer when minimized) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:172-187
- SetupSwapChain compares +0x08 != +0x18 (141d46507/141d4650b/141d4650f JZ 0x141d46530) before exclusive fullscreen — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:188-191
- Create(this, std::string* name, uint styleFlags, int rendererMode, uint* requestedSize), caller 1400e28d2; WNDCLASSEXW: cbSize 0x50, style 0x8 CS_DBLCLKS, lpfnWndProc 0x141d0ec70, hCursor LoadCursorA(NULL,0x7F00) IDC_ARROW, hbrBackground BLACK_BRUSH, no icon (WM_SETICON later); RegisterClassExW [0x144ec9c50] — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:197-230
- Class name = title = "Anno 1800": narrow literal 0x145054f78 copied into std::string (size 9) in bootstrap 1400e23dc..1400e2467; same buffer for class and window name (141d0db9d/141d0db93) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:232-244
- Size clamp: +0x64=min(desktopClientW, requestedW), +0x68=min(desktopClientH, requestedH); logs "Display 0: {} x {} resolution\n" (0x1451f62a0), "Clamped resolution: {} x {}\n" (0x1451f6360); requested size from settings DAT_1462bc270 +0x74/+0xec via requestedSize+0x10/+0x14 (0x1400e2320 lines 50-53) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:248-255
- CreateWindowExW [0x144ec9c58]: dwExStyle 0; style mask 0x7f30ffff; flags&0x10008 -> 0x80080000 (WS_POPUP|WS_SYSMENU); else 0xCF0000 if bit0 else 0xCA0000; X,Y CW_USEDEFAULT or 0 when flag 0x10000 (141d0db3b BT EAX,0x10); size +0x64/+0x68 — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:259-282
- Post-create: store HWND; ComputeStyle (thunk 0x141d0e250->14f930d60); SetWindowLongA(GWL_STYLE); ShowWindow(SW_SHOWNORMAL=1); UpdateWindow; GetClientRect->+0x64/+0x68; GetWindowRect->+0x88/+0x8c; vtable+0x18 UpdateRenderSize; TrackMouseEvent {0x18,3,hwnd}; no AdjustWindowRectEx in 804-entry import table (client size requested, frame not corrected) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:286-302
- Icon: 0x141fa7710 decodes data/graphics/ui/appicons/anno7.png, 0x141d0ca70 -> HICON (CreateIconIndirect), SendMessageA WM_SETICON small and big — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:304-313
#### Style flag word +0x6C
- ComputeStyle 0x14f930d60: GetWindowLongPtrA(GWL_STYLE)&0x7f30ffff; flags&0x10008 ? |0x80080000 : (flags&1 ? |0xcf0000 : |0xca0000) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:319-328
- Bits: 0x1 allow resize; 0x2 maximized; 0x4 alternate borderless (14f92e160 mode 1/2); 0x8 borderless; 0x10000 covers monitor, X=Y=0; 0x20000 set unconditionally by Create (param_3|0x20000); 0x80000 was maximized restore on activate; 0x100000 described as "maximized+borderless test bit (0x10002)" — label/bit mismatch in old doc — [PROVEN / LEAD for 0x100000] — src: Old docs/.../engine/ENGINE-WINDOW.md:330-341
#### Message loop and WndProc
- Pump 0x141d0e0c0 (called from 1400e282d in 0x1400e2820 and 141c40982 rd3d::CRenderEngine::TestDevice): returns 0 if +0xa8 or +0xad; per-frame sink +0x168 vtable[0x10](&w,&h); PeekMessageA(PM_REMOVE) loop [0x144ec9af0], TranslateMessage [0x144ec9ae8], DispatchMessageA [0x144ec9c40]; GetTickCount cursor animation; SetCursorForClient; SetThreadExecutionState(ES_DISPLAY_REQUIRED=2) when flags&0x10002==0x10002; returns 1 — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:347-370
- No GetMessage*/PostQuitMessage imported; only PeekMessageA and SendMessageA message APIs; no WM_QUIT check; pump 0 -> *(u8*)(DAT_1462bc250+0x340)=1 shutdown — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:372-383
- Cursor animation array entries 16 bytes {startTick,duration,HCURSOR} at +0x80, index +0x184 — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:384-386
- 0x141d0ec70: if +0x50 -> 0x141d0e410; else CallWindowProcA [0x144ec9a68] / DefWindowProcW [0x144ec9b48]; shipped game always real WndProc — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:394-407
- 0x141d0e410 forwards every message to sink +0xe8 (vtable[0x10]) except WM_MOUSEMOVE while raw mouse enabled — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:409-418
- Jump tables 0x141d0e4be (msg-5, 0..0xFA) and 0x141d0e8b2 (msg-0x200, 0..0xA3); handled: WM_SIZE (141d0e61f: restored/min (calls 0x141d0df60)/max -> +0xab word; if flags&0x80002==0x80002 clear 0x80000 set 0x10000, SetWindowLongA, SetFocus, SetWindowPos(...,0x67); vtable+0x18); WM_ACTIVATE (SW_RESTORE 9 / SW_MINIMIZE 6 by flags); WM_SETFOCUS/KILLFOCUS (+0xaa, button mask clear); WM_CLOSE (sink +0x128; compare R14 with 0x3e9757; sets +0xad, returns 0); WM_ERASEBKGND returns 1 when +0x51==0; WM_SHOWWINDOW vtable+0x18; WM_SETCURSOR HTCLIENT + cursor array; WM_GETMINMAXINFO min track 640x480 (0x280/0x1e0); WM_NCCREATE resolves "SetThreadCursorCreationScaling" (0x1451f6340) from "user32.dll" (0x1451f63a0) and calls with 1; WM_INPUT raw mouse; WM_SYSCOMMAND SC_KEYMENU with key 0 returns 0; WM_MOUSEMOVE SetFocus unless +0xa9, TrackMouseEvent rearm; L/R/M/X button down/up set/clear mask bits 0x1/0x2/0x10/HIWORD(wParam) with SetCapture/ReleaseCapture; WM_CAPTURECHANGED clears mask; WM_MOUSELEAVE clears +0x198/+0x188; default CallWindowProcA (adopted) or DefWindowProcW — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:422-449
- Mixed ANSI/Unicode; SetWindowTextA/SetWindowLongPtrA/EnumChildWindows/PostThreadMessageA used by CEF/UI layer (0x14404b650) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:451-454
- SetRawMouse 0x140ad5e50: +0x189=enable; GetCursorPos/ScreenToClient seeds +0x18c/+0x190; RAWINPUTDEVICE usage page 1 usage 2 (0x20001), dwFlags 0 or RIDEV_REMOVE, hwndTarget win+0x10, cbSize 0x10 — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:458-470
- RegisterRawInputDevices [0x144ec9bd0] (rid,1,0x10) with dwFlags 0 (no RIDEV_INPUTSINK) => WM_INPUT only while focused — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:471-475
- WM_INPUT 141d0e6fd: requires +0x189, +0xaa, sink +0xe8; GetRawInputData [0x144ec9a78](RID_INPUT 0x10000003, size 0x30, header 0x18); mouse only; relative accumulates lLastX/Y into +0x18c/+0x190; absolute (usFlags&3==3) rescaled with GetSystemMetrics(SM_CX/CYVIRTUALSCREEN 0x4e/0x4f) / 65535.0 (0x14550dfd0); emits synthetic WM_MOUSEMOVE with wParam=button mask, lParam=MAKELPARAM(x,y) to sink; no clamping — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:477-507
- UpdateClipCursor 0x14f932200: if main==visible and clip, ClipCursor(client rect in screen coords) else ClipCursor(0); called from SetupSwapChain (141d4655e via thunk 0x141d0e3b0) with clip=((flags&0x10002)!=0x10002); dtor releases (141d0c844, ClipCursor [0x144ec9b08]) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:511-521
- Dtor 0x141d0c820 sequence: ClipCursor(0) 141d0c834; SetWindowLongPtrA restore (adopted only) 141d0c86a; WM_SETICON clear x2; DestroyIcon(win+0xf); DestroyWindow helper 141d0c9a2, main 141d0c9b5; singleton=0 141d0c9bf — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:525-536
#### Keyboard, DPI, cursor
- No WM_KEYDOWN/UP/CHAR case in WndProc; input manager FUN_1423b7850 handles via sink: WM_KILLFOCUS release all; 0x100/0x101/0x104/0x105 map id=(&DAT_1452fb250)[wParam&0xff] (256-entry dword VK->key id, -1 unmapped, ids 1..31); modifiers GetAsyncKeyState VK_SHIFT->0x3, VK_CONTROL->0xC0, VK_MENU->0x300 (1423b78f4/911/931); dispatch 0x1423b72c0(param_1,isUp,keyId,modifierBits) at 1423b7a62 — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:542-556
- Other keyboard imports: MapVirtualKeyW (1423b7cd0), GetKeyNameTextW (1423b7cf7), GetKeyboardLayout (1423b7e54); XInputSetState (1423b7741) gamepads; no DirectInput (dinput8.dll not imported), no SetWindowsHookExA call — [PROVEN / NOT PRESENT] — src: Old docs/.../engine/ENGINE-WINDOW.md:557-560
- Manifest (file offset 0x19812369, RT_MANIFEST): only requestedExecutionLevel asInvoker + Common-Controls 6.0; no application/dpiAware/dpiAwareness/gdiScaling; DPI API names absent in full-file scan; only DPI work SetThreadCursorCreationScaling(1) in WM_NCCREATE; cef_enable_highdpi_support imported (EXTERNAL:0x15e) for embedded Chromium — [PROVEN / NOT PRESENT] — src: Old docs/.../engine/ENGINE-WINDOW.md:566-579
- SetCursorForClient 0x141d0d5a0: no cursor -> ShowCursor(0) [0x144ec9c10]; else GetCursorPos/ScreenToClient/GetClientRect, PtInRect -> SetCursor, ShowCursor(1) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:585-597
- Cursor assets data-driven: 0x141d0ccf0 VFS_Open <name>.cur / .ani (0x1451f62c0 L".cur", 0x1451f62d0 L".ani"), fallback PNG sequence "%ls_%04d.png" (format fn 140052fe0); 0x141d0ca70 frame->HICON via CreateDIBSection (144ec9100), CreateBitmap (144ec90e8), CreateIconIndirect (144ec9ba0); 0x140ad5c90 binds named cursor (+0x80/+0x180/+0x184) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:599-608
#### Swapchain, present, resize
- SetupSwapChain 0x141d461d0: factory [device+0xb0], hWnd [device+0x208], swapchain [device+0x258]; DESC1 at device+0x210: Width=device+0x18, Height=device+0x1c, Format=table 0x1451f5920[device+0x10], Stereo 0, SampleDesc {1,0}, BufferUsage 0x20, BufferCount 2, Scaling STRETCH, SwapEffect 4 FLIP_DISCARD, AlphaMode 3 IGNORE, Flags 2 ALLOW_MODE_SWITCH (141d4621f..141d4627e) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:614-634
- EFormat->DXGI table 0x1451f5920: 0 UNKNOWN, 1 55 D16_UNORM, 2 45 D24_UNORM_S8_UINT, 3 20 D32_FLOAT_S8X24_UINT, 4 40 D32_FLOAT, 5 88 B8G8R8X8_UNORM, 6 28 R8G8B8A8_UNORM, 7 31 R8G8B8A8_SNORM (earlier revision decoded wrongly) — [PROVEN (hexdump)] — src: Old docs/.../engine/ENGINE-WINDOW.md:636-647
- CDevice3D base ctor 0x141cd0d80 (vtable 0x1451ec688; singleton 0x1462bc5e0 at 141cd0e16) sets device+0x10=6 (141cd0daa, colour) and device+0x14=3 (141cd0db1, depth D32_FLOAT_S8X24); only writer — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:649-664
- Note: this contradicts ENGINE-WATER-IMPL statement that the viewer backbuffer must be B8G8R8A8 — engine uses R8G8B8A8_UNORM (that note was about the viewer) — LEAD (cross-doc) — src: Old docs/.../engine/ENGINE-WINDOW.md:662-664
- FULLSCREEN_DESC device+0x240: RefreshRate.Numerator=device+0x20, Denominator 1, Scaling 0, ScanlineOrdering 0, Windowed=1 then overwritten at 141d46501 — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:668-673
- Calls: GetWindowPlacement (0x141d0dfe0, if !+0xa8); win vtable[1] 0x1400ea3b0 -> ID3D12CommandQueue; old swapchain SetFullscreenState(FALSE)+Release; IDXGIFactory2::CreateSwapChainForHwnd (vtbl+0x78); device+0x324=0; MakeWindowAssociation(hwnd,7) (NO_WINDOW_CHANGES|NO_ALT_ENTER|NO_PRINT_SCREEN); device+0x250=(flags&0x10002)!=0x10002; SetFullscreenState(TRUE) only if flags&0x10002==0x10002 and +0x8!=+0x18; SetWindowPlacement restore; device+0x260=win+0x70; UpdateClipCursor — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:677-720
- Present wrapper FUN_141d453d0 = CDevice3D12 vtable 0x1451f3b70 slot 6 (+0x30): counter device+0x74 = (counter+1)%device+0x70; Present(SyncInterval = [0x1462bc5e8]+0x70, Flags 0); on failure device->vtable[0x38]; 8 functions touch +0x258 (141d37730, 141d378e0, 141d445f0, 141d44d10, 141d44e30, 141d44ef0, 141d453d0, 141d461d0) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:724-754
- settings+0x70 set in FUN_141c35770 rd3d::CGraphicsSettings::ApplyAndClamp (13-dword request clamped against UNK_1451e3780 and adapter caps; +0x70=min(request[6],1)) => 0/1 vsync; settings ctor FUN_141c34cd0 leaves +0x6c/+0x70/+0x74 at 0x7fffffff; change sets bit 0x400 in mask settings+0x1b0 — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:755-761
- No frame-latency waitable: Flags only 0x2; no IDXGISwapChain2/3 IID in image (430,808,600 bytes scanned); GetHwnd via vtbl+0xa0 at 141d44e5f — [PROVEN / NOT PRESENT] — src: Old docs/.../engine/ENGINE-WINDOW.md:762-770
- CDevice3D::Reset 0x141cd0f40: win+0x51=0; device+0x18/+0x1c = win+0x64/+0x68; log "BackBuffer size {}x{}\n" (0x1451ebff8) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:776-786
- CDevice3D12::Reset 0x141d44ef0 (vtable slot 4/+0x20, slot address 0x1451f3b90): base Reset; [device+0x80]->vtable[0x30] release; device vtable[0x90]=0x141d45b10 releases 2 frame buffers device+0x2a8 stride 0x38; SetupSwapChain full re-create; ResizeBuffers(2,w,h,table[device+0x10],0) vtbl+0x68; CreateFrameBuffers vtable[0x88]=0x141d45900; [device+0x80]->vtable[0x28]; failure strings 0x1451f69d8 "SetupSwapChain() failed!\n", 0x1451f69f8 "m_pSwapChain is null!\n", 0x1451f6ac0 "ResizeBuffers() failed!\n" (lines 0x1bf/0x1c5/0x1cd) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:788-830
- Reset dispatch: rd3d::CRenderEngine::BeginFrame 0x141c40ce0 -> TestDevice 0x141c40930 -> predicate DAT_1462bc5e0 vtable[0x18] = 0x141d44e30 (1 current, 2 no swapchain/window -> Sleep(1000)+pump loop until ResetDevice, 3 stale -> ResetDevice); ResetDevice FUN_141c40b60 calls vtable+0x20 (141c40c41); device singleton cleared by dtors 141cd0e4e, 141cd0eb7 — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:832-849
#### Mode switching and device creation
- FUN_14f92e160(this,int* size{w,h,mode}) via thunk 0x141d0dd30 and indirect jumps 14f82d710, 158bc3fa5: mode 0 windowed (SW_RESTORE if needed, save rect unless 0x10000, clear 0x10000, +0x90/+0x94=req, ApplyStyle 14f92e359, SetWindowPos(+0x88,+0x8c,+0x90,+0x94,0x24) 14f92e38e); mode 1 borderless (flags &=~4 |0x10002, +0x64/+0x68=req, SetWindowPos(0,0,w,h,0x24)); mode 2 (ShowWindow(DAT_1526aa0b4^0xf594196=9), flags &=~2 |0x10004, SetWindowPos(0,0,w,h,0x24)); mode 1 flag obfuscated DAT_1526aa0b8 0x0005b18c ^0x5b1a8 = 0x24 — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:855-873
- Note: text says mode 1 SetWindowPos flags obfuscated, table says ShowWindow value for mode 2 — both decode to 9 and 0x24 — LEAD (old doc) — src: Old docs/.../engine/ENGINE-WINDOW.md:863-873
- 0x141d0df60 leave maximized: flags&~0x10000|0x80000, ApplyStyle, SetWindowPos(...,0x27); 0x141d0dfe0 GetWindowPlacement length 0x2c -> win+0x28..+0x4c; 0x14f92f8c0 SetWindowPlacement (14f92f922) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:877-883
- Renderer backend mode decoded in 0x1400e2b00: "DX12" (0x145055380) -> 1, "Fusion" (0x14504fec4) -> 2, else 0; forced 0 if FUN_141d07980 (LoadLibraryA d3d12.dll, skip software adapters, D3D12CreateDevice(adapter,0xc000,...) probe; 141d07a2a LEA R8,[0x1451f5840], 141d07a31 MOV EDX,0xc000) fails — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:885-896
- Creation order: 1400e2320 app init; 0x1400dce70 zero settings; 0x1400e2b00 fill from DAT_1462bc270; FUN_1400e2860 (ctor, app vtable+0x30 style flags, Create, icon); 1400e2518 rd3d::CRenderEngine::Create 0x141c43a10 -> CDevice3D12::Create 141d44780 -> CreateDevice 141d44967 (GetDesc1 vtbl+0x50 into device+0xc0 at 141d45eab; D3D12CreateDevice via [0x1462944d0] at 141d45ecf; QueryInterface IID 0x1451f38a8 -> device+0xb8 at 141d45f0e) -> SetupSwapChain — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:902-918
- Boot failure messages (0x1400e2320 lines 95-161): "Failed to setup the swap chain.", "Failed to create the Direct3D device.", "The first display adapter must be the DirectX12 GPU."; OnPresentFailed 0x141cd1130 logs "Present failed.\n", crash report/Aftermath, message box L"DirectX Error"/L"An unexpected DirectX error occurred." (141cd128d via 0x1400d42e0), terminates (FUN_1443d81d4) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:920-927
- Win32 function-pointer table: static initialiser in .debug$P copies IAT slots into array at 0x144ec9000 (e.g. 159a3c2a7 MOV RAX,[0x159a45570] IAT PeekMessageA -> [0x144ec9af0]) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:933-939
- Engine IAT mirror globals (subset of 804): 0x144ec9660 GetModuleHandleA, 9c50 RegisterClassExW, 9c78 RegisterClassExA, 9c58 CreateWindowExW, 9c80 CreateWindowExA, 9c60 ShowWindow, 9c68 UpdateWindow, 9b90 DestroyWindow, 9af0 PeekMessageA, 9ae8 TranslateMessage, 9c40 DispatchMessageA, 9b48 DefWindowProcW, 9a68 CallWindowProcA, 9a48 SetWindowLongA, 9c88 SetWindowLongPtrA, 9ab8 GetWindowLongPtrA, 9ae0 SetWindowPos, 9a50 GetClientRect, 9b10 GetWindowRect, 9b00 GetWindowPlacement, 9af8 SetWindowPlacement, 9a58 GetDesktopWindow, 9c70 EnumDisplayMonitors, 9a70 GetSystemMetrics, 9c48 LoadCursorA, 9bc0 SetCursor, 9c10 ShowCursor, 9b08 ClipCursor, 9bb0 GetCursorPos, 9b28 ScreenToClient, 9bb8 PtInRect, 9bd0 RegisterRawInputDevices, 9a78 GetRawInputData, 9a88 SetCapture, 9a80 ReleaseCapture, 9c30 TrackMouseEvent, 9ad0 GetAsyncKeyState, 9418 GetTickCount, 9308 SetThreadExecutionState, 90e0 GetStockObject, 9b80 SendMessageA, 9a60 SetWindowTextA, 9ac8 MessageBoxA, 9ac0 MessageBoxW, 9ba0 CreateIconIndirect, 9ba8 CreateIconFromResourceEx, 97a8 GetProcAddress, 93e8 LoadLibraryA; IAT base .impdata 0x159a44000 (PeekMessageA slot 0x159a45570, CreateWindowExW 0x159a45460, ShowWindow 0x159a45638) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:941-972
- WM_CLOSE wParam 0x3e9757 = forced close sent by game_init (1400df074..1400df091 SendMessageA(hwnd,WM_CLOSE,0x3e9757,0)); WndProc bypasses close listener — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:1022,1342-1361
- Open: whether +0x51 ever set back to 1; DAT_1451f38a8 IID not decoded (QueryInterface result device+0xb8); identity of object at device+0x80; FUN_1423b7850 msg 0x51 case (vtable[0x48] + FUN_1423b7be0) meaning — [UNKNOWN] — src: Old docs/.../engine/ENGINE-WINDOW.md:1020-1023,1389-1394
- CONTRADICTION: §17 marks Present call site RESOLVED (FUN_141d453d0) while §19.8 lists "the Present call site" as still not established — record both — LEAD (old doc, contradictory) — src: Old docs/.../engine/ENGINE-WINDOW.md:1019,1391
- Earlier "2,501 hits of CALL [reg+0x40]" was an unaligned byte scan; CALL [reg+0x40] is MakeWindowAssociation — [PROVEN (correction)] — src: Old docs/.../engine/ENGINE-WINDOW.md:1019
- Tooling: ghidra.ps1 decomp/disasm/hex commands on ghproj_anim / ghproj_targets; py-query scripts %TEMP%\opencode\annore\w2_*.py; ghproj authoritative, read-only — LEAD (old doc, method) — src: Old docs/.../engine/ENGINE-WINDOW.md:1029-1062
- CDevice3D12 vtable base 0x1451f3b70 proven by dtor FUN_141d445f0 (141d44602 LEA/141d44609 MOV) and ctor 0x141d37730 (141d37767); 0x1451f3b68 holds RTTI locator 0x14566beb0. Slots: 0x00 0x141d445b0 dtor | CDevice3D 0x141cd0e30; 0x08 0x141d44780 Create | 0x141cd0ef0; 0x10 0x141d44d10 release device objects | 0x14004ee00 guard stub; 0x18 0x141d44e30 IsCurrent 1/2/3 | 0x1443d7da0 stub; 0x20 0x141d44ef0 Reset | 0x141cd0f40 Reset; 0x28 0x14004ee00 guard stub | 0x1443d7da0; 0x88 0x141d45900 CreateFrameBuffers; 0x90 0x141d45b10 release frame buffers — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:1073-1111
- device+0x10 writer scan over 0x141d1f000-0x141d47000 found only ctor; other two MOV [reg+0x10] sites (141d222b1, 141d45d91) copy into different struct — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:1120-1126
- UpdateRenderSize full disassembly: SetWindowPos flags 0x14 SWP_NOZORDER|SWP_NOACTIVATE (14f9314b9); +0x8 = size source (main or helper); +0x8==+0x18 sentinel means minimized/windowless, refuses exclusive fullscreen — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:1141-1185
- Raw input absolute path: DIVSS by 65535.0f (0x477FFF00 at 0x14550dfd0), MULSS by virtual-screen size, roundf 0x14499c6a4, overwrite +0x18c/+0x190 (141d0e7f0/141d0e81a); relative lLastX at [RBP+0x1b], lLastY [RBP+0x1f]; synthetic message block 141d0e820-141d0e86e — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:1198-1247
- FUN_1423b7850 is virtual method in tables 0x1452fb1c0, 0x145bade48, 0x145bade70, 0x145baddec; state 0 for *KEYDOWN, 1 for *KEYUP (1423b78c3); key table 0x1452fb250 VK->id: 1 BACK 0x08, 2 TAB, 3 RETURN, 4 SHIFT, 5 CONTROL, 6 MENU, 7 PAUSE, 8 CAPITAL, 9 ESCAPE, 10 SPACE, 11 PRIOR, 12 NEXT, 13 END, 14 HOME, 15 LEFT, 16 UP, 17 RIGHT, 18 DOWN, 19 SNAPSHOT 0x2C, 20 INSERT, 21 DELETE, 22-31 '0'-'9'; rest -1 (no A-Z, F-keys, OEM, numpad) — [PROVEN (hexdump)] — src: Old docs/.../engine/ENGINE-WINDOW.md:1256-1298
- VK_SNAPSHOT key-up builds 0x20-byte event (vptr 0x1451f56b8, +0x14 keyId, +0x16 modifierBits) pushed to ring buffer param_1[0xb] (mask param_1[0xc]-1, count +0xe), sets bit in 64-bit pressed set param_1[(id>>6)+1]; VK_LWIN/RWIN (0x5B/0x5C) call vtable[0x28] release-all — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:1299-1304
- WM_ACTIVATE disassembly 141d0e54e..141d0e5a7: active/clickactive + (flags&0x80002)==0x80002 -> SW_RESTORE; inactive + (flags&0x10002)==0x10002 -> SW_MINIMIZE (engine-owned alt-tab) — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:1312-1338
- SetOutputWindow 141d0d679..141d0d6a1 sets +0x8,+0x10,+0xa8=1, UpdateRenderSize, subclasses WndProc to 0x141d0ec70, saves host proc +0x20; reachable only via COutputWindow vtable slot 2 (0x1451f56a0; 2 data refs, 0 calls); MOV byte [reg+0xa8],imm scan found only 141d0d681 and unrelated 1400fbaf9 — [PROVEN] — src: Old docs/.../engine/ENGINE-WINDOW.md:1370-1387

#### Recheck additions (recheck batch-28): Win32 pointer-table slots
- Win32 pointer-table slots (0x144ec9xxx) used by the window code, per API: 0x144ec9c50 RegisterClassExW, 0x144ec9c58 CreateWindowExW, 0x144ec9c60 ShowWindow, 0x144ec9c68 UpdateWindow, 0x144ec9b90 DestroyWindow, 0x144ec9af0 PeekMessageA, 0x144ec9ae8 TranslateMessage, 0x144ec9c40 DispatchMessageA, 0x144ec9b48 DefWindowProcW, 0x144ec9a68 CallWindowProcA, 0x144ec9a48 SetWindowLongA, 0x144ec9c88 SetWindowLongPtrA, 0x144ec9ab8 GetWindowLongPtrA, 0x144ec9ae0 SetWindowPos, 0x144ec9a50 GetClientRect, 0x144ec9b10 GetWindowRect, 0x144ec9b00 GetWindowPlacement, 0x144ec9af8 SetWindowPlacement, 0x144ec9a58 GetDesktopWindow, 0x144ec9c70 EnumDisplayMonitors, 0x144ec9a70 GetSystemMetrics, 0x144ec9c48 LoadCursorA, 0x144ec9bc0 SetCursor, 0x144ec9c10 ShowCursor, 0x144ec9b08 ClipCursor, 0x144ec9bb0 GetCursorPos, 0x144ec9b28 ScreenToClient, 0x144ec9bb8 PtInRect, 0x144ec9bd0 RegisterRawInputDevices, 0x144ec9a78 GetRawInputData, 0x144ec9a88 SetCapture, 0x144ec9a80 ReleaseCapture, 0x144ec9c30 TrackMouseEvent, 0x144ec9ad0 GetAsyncKeyState, 0x144ec9418 GetTickCount, 0x144ec9308 SetThreadExecutionState, 0x144ec9b80 SendMessageA, 0x144ec9a60 SetWindowTextA, 0x144ec9ac8 MessageBoxA, 0x144ec9ac0 MessageBoxW, 0x144ec9ba0 CreateIconIndirect, 0x144ec9ba8 CreateIconFromResourceEx, 0x144ec97a8 GetProcAddress, 0x144ec93e8 LoadLibraryA (map has only the range citation) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-WINDOW.md:941-969

### 8.B29 (extract batch-29)
#### Launch game picker (VIEWER-GAME-PICKER; viewer behaviour, not engine)
- Viewer opens either game; GameProfiles.All order Anno 1800 first (EngineIni.DefaultPath relies on order) then Anno 117 — [LEAD (old doc, viewer code)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/VIEWER-GAME-PICKER.md:23
- Install detection order: per-game env var (ANNO1800_DIR, ANNO117_DIR), saved choice %LOCALAPPDATA%\IslandEditor\game-folder.txt, Steam libraries, Ubisoft Connect records, Epic manifests; each must pass GameInstall.TryDetect and folder must not hold another game's exe (multi-game folder rejected) — [LEAD (old doc, viewer code)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/VIEWER-GAME-PICKER.md:24, :54-65
- Game identification by shipped archives: Anno 1800 confirms with data0.rda (GameInstallEvidence.ConfirmingArchivePatterns); exe Bin\Win64\Anno1800.exe, data under maindata — [PROVEN (install layout) / LEAD rule] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/VIEWER-GAME-PICKER.md:25, :67-71
- Anno 1800 shipped wordmark data/ui/2kimages/main/assets16/logo_large_nomention_0.dds (1948x656, BC7 decoded via DdsTexture/GpuTextureDecode); alternates logo_large_bigshine_0.dds, logo_large_blur_shine_0.dds, logo_large_mention_0.dds (viewer order); list in src/IslandEditor.Core/Games/GameBranding.cs; missing page logged NOT FOUND branding — [PROVEN paths (game data) / LEAD order (viewer rule)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/VIEWER-GAME-PICKER.md:30-46
- Card title = GameProfile.DisplayName ("Anno 1800"); CLI --game 1800|117|anno1800|anno117|pax-romana, --list-games, folder as first arg; named game not installed is an error, no silent fallback; Esc exit 0 — [LEAD (viewer)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/VIEWER-GAME-PICKER.md:48-52, :73-94
- Launch flow: picker -> viewer -> loading screen (ENGINE-LOADING-SCREEN.md) -> island chooser (.a7minfo index) -> terrain/tint/placements/props/waterfalls -> D3D12 device, window shown — [LEAD (viewer)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/VIEWER-GAME-PICKER.md:96-106
- Picker does not compose the game's main-menu layout (scene document) — [LEAD] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/VIEWER-GAME-PICKER.md:112-113

### 8.B35 (extract batch-35)

#### COutputWindow
- COutputWindow 0x1a0 bytes, vtable 0x1451f5690 (4 code slots: dtor 0x141d0c7e0, GetHwnd 0x1400ea3b0, AttachToExistingWindow 0x141d0d630, OnCreated thunk 0x141d0e2f0 → 0x14f931440), ctor 0x141d0c540, singleton DAT_1462d7758, created by host 0x1400e2860 and stored at host+0x48 — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:29, 144-159
- Ctor registers class L"Invisible" (WndProc DAT_141d0ece0, IDI_APPLICATION, cursor 4) and hidden 0x80×0x80 helper window at +0x18; reads desktop size (+0x5c/+0x60) and monitor size via EnumDisplayMonitors (+0x54/+0x58) — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:245-270
- Create 0x141d0d6b0(this,name,flags,mode,desired): mode only 0/1/2 validated; flags|=0x20000; logs OutputWindow.cpp:0x33e "Display 0: {} x {} resolution" (0x1451f62a0), "Clamped resolution: {} x {}" (0x1451f6360); size = min(display, requested at desired+0x10/+0x14); class and title = caller string; style 0xcf0000 (resizable, flag 1) / 0xca0000 / popup 0x80080000 when flags&0x10008; CW_USEDEFAULT unless flag 0x10000; CreateWindowExW exStyle 0; client rect read back → +0x64/+0x68 authoritative; window rect → +0x88/+0x8c; {0x18,3,hwnd} call via DAT_144ec9c30 (API unnamed) — [PROVEN (old doc) / NOT FOUND (API)] — src: Old docs/.../RD3D-SESSION.md:161-243, 1142
- WndProc 0x141d0e410 (static trampoline 0x141d0ec70); event sink at +0xe8; WM_SIZE switches exclusive→windowed when flags&0x80002; WM_GETMINMAXINFO min track 640×480; WM_ERASEBKGND swallowed when +0x51; no WM_SIZE→device reset (resize polled) — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:272-296
- Field map +0x08 HWND, +0x10 HWND subclass, +0x18 helper, +0x20 old WNDPROC, +0x28..+0x4c restore rect (StoreWindowPlacement 0x141d0dfe0), +0x50, +0x51, +0x54/58 monitor, +0x5c/60 desktop, +0x64/68 client, +0x6c flags, +0x70 style, +0x78 HICON, +0x88/8c, +0x90/94, +0x150/+0x158 two 0xb0 objects, +0x18c/+0x194 cursor counters, +0x198 — flag bits 0x1 resizable, 0x2, 0x10000, 0x10008, 0x20000, 0x80002, 0x10002 — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:298-324
- COutputWindow has no Present; vtable slots 4/6 are COL area pointers 0x14566c4f0/0x14566c608 — [NOT FOUND] — src: Old docs/.../RD3D-SESSION.md:1137, 1141

#### Swapchain / device / present
- CDevice3D12::SetupSwapChain 0x141d461d0: DESC1 at dev+0x210 {W=dev+0x18, H=dev+0x1c, Format=table[dev+0x10], Stereo 0, Sample {1,0}, Usage 0x20, BufferCount 2, Scaling 0, SwapEffect 4 FLIP_DISCARD, Alpha 3, Flags 2}; fullscreen desc dev+0x240 {Refresh dev+0x20 /1, 0, 0}; CreateSwapChainForHwnd(dev+0x208, hwnd, …, &dev+0x258); MakeWindowAssociation(hwnd,7); exclusive = (window flags & 0x10002)==0x10002 → SetFullscreenState; log Device3D12.cpp:0x3ad — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:328-389
- CONTRADICTION format table 0x1451f5920: SESSION reads 12 entries [0]0,[1]55,[2]45,[3]20,[4]40,[5]88,[6]28,[7]31,[8]29,[9]87,[10]65,[11]61 (calls 55 R16_FLOAT); RTT-DEFINITIONS reads u32[46] EFormat→DXGI ([1]=0x37 D16, [2]=0x2d D24S8, [3]=0x14 D32FS8, [4]=0x28 D32F, …, [44]=0x63 BC7_SRGB, [45]=0), name table char*[46] at 0x145f04a70, and says the RD3D-SHADERS u32[48] reading was wrong — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-SESSION.md:391-406; RD3D-RTT-DEFINITIONS.md:139-146
- Device fields: +0x10 back-buffer format idx, +0x14 depth format idx, +0x18/+0x1c size (CDevice3D::Reset 0x141cd0f40 copies window+0x64/+0x68, log Device3D.cpp:0x4e), +0x20 refresh, +0x70 buffer count, +0x74 frame index, +0xb8 post-present object, +0x208 ID3D12Device, +0x250 windowed, +0x258 swapchain, +0x260 style, +0x268/+0x288, +0x2a8/+0x2e0 CFrameBuffer12[2], +0x324/+0x328 toggles — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:408-426
- CDevice3D12::Reset 0x141d44ef0 (vtable +0x20): base reset, release FB container/views, SetupSwapChain, ResizeBuffers(2,w,h,fmt,0), CreateFrameBuffers (+0x88); logs 0x1bf/0x1c5/0x1cd; resize polled per frame — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:1047-1067
- CFrameBuffer12::Create 0x141d60be0 (FrameBuffer12.cpp:0x3f/0x6c/0x7e/0x91): GetBuffer, RTV (FUN_141d6b300), depth committed resource {D3D12 dim 3, Flags 2, clear {fmt,1.0}} if dev+0x14, DSV FUN_141d6b570, depth SRV FUN_141d6aa90 (0x1688 mapping); layout +0x08 bb, +0x10 RTV, +0x18 depth, +0x20 DSV, +0x28 SRV; CreateFrameBuffers 0x141d45900 (Device3D12.cpp:0x296) — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:1014-1045
- CDevice3D12::Present 0x141d453d0 (vtable +0x30): frame index mod +0x70; toggles +0x324/+0x328; swapchain->Present(CEngineSettings+0x70 sync interval, flags 0); failure → +0x38 OnPresentFailed 0x141cd1130 ("Present failed.", Device3D.cpp:0x66, crash FUN_1443d81d4(0x2a)); post-present +0xb8 vtable+0x70 (0,0,&+0x268),(0,1,&+0x288) (interface NOT FOUND); base CDevice3D::Present 0x141cd1120 — [PROVEN (old doc) / NOT FOUND] — src: Old docs/.../RD3D-SESSION.md:1071-1106, 1143
- No frame limiter and no query heap in this layer; pacing = vsync + 2 buffers — [NOT PRESENT (old doc claim, evidence: no CreateQueryHeap in these functions)] — src: Old docs/.../RD3D-SESSION.md:1127-1129, 1144
- Present aggregator DAT_1462bc820 (0xb8 bytes, 4×0x18 device entries at +0x08, dtor body 0x141e53000 clears it at 0x141e53017); vtable+0xb0 called at 0x141c4194b (0,0,!loading), 0x141c40b8f and 0x141c40519 (1,1); class name, slot impl and assignment site NOT FOUND — [NOT FOUND] — src: Old docs/.../RD3D-SESSION.md:39, 1138-1146

#### CRenderInterface / host boot
- CRenderInterface ctor 0x141c434e0 (vtable 0x1451f1868, 4 slots: dtor 0x141c438a0, AK stubs 0x1400783c0/0x140078520, shutdown 0x141c44f20), singleton DAT_1462d7730 alias DAT_1462d6d58, literal "CRenderInterface" 0x1451e5438; 4-entry device array +0x08 stride 0x18; arrays 0x2000 at +0x178/+0x198 — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:30, 432-446
- Methods: CreateEngine 0x141c43a10 (type 0 → vt 0x1451f5638; 1 → 0x1451f3fb8 and DAT_1462d7888; else 0x44d; on success CreateDevice(iface,0,…), two 0xb0 objects (0x141c367e0) at +0x150/+0x158, 0xa8 object at +0x50, 0x18 object vt 0x1451f1a48 at +0x60); CreateDevice 0x141c43ef0 (types 1..6); Tick 0x141c44be0; SetDevice 0x141c44880; RegisterSession 0x141c54a60; GetSessionResource 0x141c54b30; EndFrame 0x141c54c40; DumpUGLUTLeaks 0x141c57270; SetPassProfile/BindPass 0x141c57bc0; RenderPass 0x141c57c90; RenderSession 0x141c5c930; ProcessSession* 0x141c63200/63400/63620/63880/63c20 — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:448-498
- Host boot 0x1400e2320 → settings block 0x1400dce70 from DAT_1462bc270, pre-init 0x1400e2b00, window 0x1400e2860, CreateEngine; device variants via 0x1400e1800; shutdown 0x1400e1970 — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:504-534
- Host render tick 0x1400e8640: BindPass profile 3 then 0; 0x40-byte frame record from session+0x3c → ApplyFrameParams(…,0xffffffff); FUN_141c5ace0 per-view camera upload (INFERRED name); RenderPass → RenderSession → BeginFrame; CRenderInterface::EndFrame → CRenderEngine::EndFrame; iface+0x1d0=0 — [PROVEN (old doc) / INFERRED] — src: Old docs/.../RD3D-SESSION.md:964-1008
- CRenderInterface::Tick keeps rolling frame-time block at DAT_1462bc7d0+0x34..0x54, wraps at DAT_14550df60 seconds — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-SESSION.md:1123-1125

#### Recheck additions (recheck batch-35): window create path
- Window create path: GetClientRect via import slot DAT_144ec9a50 -> width at +0x64, height at +0x68; GetWindowRect via DAT_144ec9b10 -> left +0x88, top +0x8c; then vtable +0x18 OnCreated — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-SESSION.md:210

### 8.B40 (extract batch-40)
#### Window/device creation anchors
- rd3d::COutputWindow::Create 0x141d0d6b0; CDevice3D12::SetupSwapChain 0x1405833d0/0x141d461d0; CDevice3D::OnPresentFailed 0x141cd1130; rdgs::CSessionCameraManager::SwitchControl 0x1408f1b40 (shared); CCameraSequenceManager OnCameraSequenceStartGame 0x140876600, OnCameraSequenceStopGame 0x140876b20, EndCameraSequence 0x140877190 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/ENGINE-TREE.md:3378,3274,3290,3238-3239,2778-2781
### 8.B43 (extract batch-43)
#### Device and output
- D3D12CreateDevice(adapter, 0xC000 = FL 12.0); COutputWindow::Create 0x141d0d6b0 resolution clamp path live ("Clamped resolution: 3840 x 2160") — [SUSPECT (capture)] (log) — src: Old docs/anno1800/reference/testings/RUNTIME-LOG.md:13-33
#### Shader paths
- CShaderManager::InitDirectories: effect root '', precompiled path Documents/Anno 1800/shaders/; lookup order user precompiled/<name>.fxo then data/shaders/cache/<name>.fxo; name = <32hex>_<32hex>_<32hex>.fxo (three hashes, roles by position INFERRED); fallback to .fx source; install ships 89 .fx and 67 .fxh in data1.rda (terrain.fx 2,809 B, terrain_baking.fx 42,828 B, terrain.fxh 79,545 B) and 56,832 .fxo — [SUSPECT (capture)] (log) / file counts [PROVEN] (data) — src: Old docs/anno1800/reference/testings/RUNTIME-LOG.md:35-70

### 8.B44 (extract batch-44)
#### Camera
- data/config/game/camera.xml default preset 9: eye-focus distance 60, pitch 0.875 rad, vertical FOV 0.55 rad; no yaw in camera.xml — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/reference/testings/VISUAL-TEST.md:120,122
- Binary camera-config reader stores -Pitch; XML Pitch as positive eye elevation is inferred — [INFERRED] — src: Old docs/anno1800/reference/testings/VISUAL-TEST.md:121

### 8.B46 (extract batch-46)
#### Depth / swap chain
- Engine depth-stencil default: D32_Float_S8X24_UInt (per ANNO1800-18:1137). The SRV over R32G8X24_Typeless must be R32_Float_X8X24_Typeless; an R32_Float SRV removes the device (0x887A0001 then 0x887A0005) — [LEAD (engine default); PROVEN (D3D12 replay work\stencil-probe\fmtprobe)] — src: Old docs/audit/STENCIL-FORMAT-2026-11-14.md:22-39,61-65
- The engine's "Copy Default" pass gives water a depth copy — [LEAD (old doc, unconfirmed)] — src: Old docs/audit/STENCIL-FORMAT-2026-11-14.md:109-110
- Reset path: CDevice3D12::Reset 0x141d44ef0 -> SetupSwapChain 0x141d461d0. The device module reads the settings singleton only for the Present sync interval — [LEAD (old doc, unconfirmed)] — src: Old docs/audit/EXE-DATA-CROSSREF-2026-11-12.md:80-82

