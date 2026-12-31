# Anno 1800 renderer core map (rd3d engine, device, frame, submit)

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [1.3 The 55 `rd3d` classes (CONFIRMED as names; roles INFERRED from methods)](#13-the-55-rd3d-classes-confirmed-as-names-roles-inferred-from-methods)
- [1.4 Engine object, settings object and the correction of `0x1451f1968`](#14-engine-object-settings-object-and-the-correction-of-0x1451f1968)
- [2. Engine object and the frame entry (digest; detail lines in §2.E2, §2.E1, §3.E2)](#2-engine-object-and-the-frame-entry-digest-detail-lines-in-2e2-2e1-3e2)
- [2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`)](#2e1-evidence--crenderengine-source-anno1800archivetestingscrenderenginemd)
- [2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / Ghidra state (important)](#2e1-evidence--crenderengine-source-anno1800archivetestingscrenderenginemd--ghidra-state-important)
- [2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 1. Object layout and constructor](#2e1-evidence--crenderengine-source-anno1800archivetestingscrenderenginemd--1-object-layout-and-constructor)
- [2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 2. `CRenderEngine::Create`](#2e1-evidence--crenderengine-source-anno1800archivetestingscrenderenginemd--2-crenderenginecreate)
- [2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 3. `CRenderEngine::TestDevice`](#2e1-evidence--crenderengine-source-anno1800archivetestingscrenderenginemd--3-crenderenginetestdevice)
- [2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 4. `CRenderEngine::BeginFrame`](#2e1-evidence--crenderengine-source-anno1800archivetestingscrenderenginemd--4-crenderenginebeginframe)
- [2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 6. Renderer creation: pass ID → vtable](#2e1-evidence--crenderengine-source-anno1800archivetestingscrenderenginemd--6-renderer-creation-pass-id--vtable)
- [2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 8. Render targets](#2e1-evidence--crenderengine-source-anno1800archivetestingscrenderenginemd--8-render-targets)
- [2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 12. Full `rd3d` method/message map](#2e1-evidence--crenderengine-source-anno1800archivetestingscrenderenginemd--12-full-rd3d-methodmessage-map)
- [2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 13. What this proves](#2e1-evidence--crenderengine-source-anno1800archivetestingscrenderenginemd--13-what-this-proves)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`)](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 0. Corrections to the earlier notes (evidence-backed)](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--0-corrections-to-the-earlier-notes-evidence-backed)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 1. Method inventory](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--1-method-inventory)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 2. `CRenderEngine` object layout (0x410 bytes)](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--2-crenderengine-object-layout-0x410-bytes)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 3. `CRenderEngine::Create` — `0x141c3f7b0`](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--3-crenderenginecreate--0x141c3f7b0)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 4. `CRenderEngine::TestDevice` — `0x141c40930`](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--4-crenderenginetestdevice--0x141c40930)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 7. `CRenderEngine::EndFrame` — `0x141c412f0`](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--7-crenderengineendframe--0x141c412f0)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / `CRenderEngine::RegisterPasses` — `0x141c389b0` (the pass graph)](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--crenderengineregisterpasses--0x141c389b0-the-pass-graph)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 9. Renderer table — the 26 renderers at `+0x230`](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--9-renderer-table--the-26-renderers-at-0x230)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 10. Pass-renderer table — the objects at `+0x348` (indexed by pass id)](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--10-pass-renderer-table--the-objects-at-0x348-indexed-by-pass-id)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 11. Manager table — the 40 managers at `+0xf0`](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--11-manager-table--the-40-managers-at-0xf0)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 13. NOT FOUND](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--13-not-found)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c34cd0```](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--141c34cd0)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c352e0```](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--141c352e0)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c35560```](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--141c35560)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c37c30```](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--141c37c30)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c3dd70```](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--141c3dd70)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c3d9f0```](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--141c3d9f0)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c3e920```](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--141c3e920)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c412f0```](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--141c412f0)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c42170```](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--141c42170)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c43a10```](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--141c43a10)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c42600```](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--141c42600)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141d1d0b0```](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--141d1d0b0)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c376e0```](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--141c376e0)
- [2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c37ab0```](#2e2-evidence--engine-render-map-create--begin--end-frame-slots-source-anno1800referencetestingsrd3d-render-mapmd--141c37ab0)
- [3. Device layer, swapchain, present (digest; detail §3.E1 DEVICE12, §3.E2 SESSION, §11.E3, §3.E3)](#3-device-layer-swapchain-present-digest-detail-3e1-device12-3e2-session-11e3-3e3)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`)](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 1.1 `CDevice3D12` — vftable `0x1451f3b70`, object size `0x330`](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--11-cdevice3d12--vftable-0x1451f3b70-object-size-0x330)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 1.2 `CDevice3D11` — vftable `0x1451f5210`, object size `0x300`](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--12-cdevice3d11--vftable-0x1451f5210-object-size-0x300)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 1.3 Shared base `CDevice3D` — vftable `0x1451ec6a0`](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--13-shared-base-cdevice3d--vftable-0x1451ec6a0)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 1.4 DXGI / adapter / window](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--14-dxgi--adapter--window)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 1.5 D3D12 command objects](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--15-d3d12-command-objects)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 1.6 D3D12 descriptors / resources](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--16-d3d12-descriptors--resources)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.1 `rd3d::CDevice3D12::Create` — `0x141d44780`](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--21-rd3dcdevice3d12create--0x141d44780)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.2 `rd3d::CDevice3D12::CreateDevice` — `0x141d45e50`](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--22-rd3dcdevice3d12createdevice--0x141d45e50)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.3 `rd3d::CDevice3D12::SetupSwapChain` — `0x141d461d0`](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--23-rd3dcdevice3d12setupswapchain--0x141d461d0)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.6 `rd3d::CDevice3D12` Present — `0x141d453d0` **(no literal)**](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--26-rd3dcdevice3d12-present--0x141d453d0-no-literal)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.7 `rd3d::CFence12::Create` — `0x141d44390`](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--27-rd3dcfence12create--0x141d44390)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.8 `rd3d::CCommandQueue12::Create` — `0x141d43e70`](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--28-rd3dccommandqueue12create--0x141d43e70)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.9 `rd3d::CCommandList12::Create` — `0x141d43980`](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--29-rd3dccommandlist12create--0x141d43980)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.10 `rd3d::CCommandManager12::Create` — `0x141d55e00`](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--210-rd3dccommandmanager12create--0x141d55e00)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.12 `rd3d::CDescriptorHeap12::Create` — `0x141d5f960`](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--212-rd3dcdescriptorheap12create--0x141d5f960)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.13 `rd3d::CFrameBuffer12::Create` — `0x141d60be0`](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--213-rd3dcframebuffer12create--0x141d60be0)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.15 `rd3d::CCommandContext12::CreateTexture` — `0x141d3f8c0`](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--215-rd3dccommandcontext12createtexture--0x141d3f8c0)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.17 `rd3d::CTexture12::CreateViews` — `0x141d69150`](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--217-rd3dctexture12createviews--0x141d69150)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 3.1 Device](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--31-device)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 3.2 DXGI factory / adapter / output](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--32-dxgi-factory--adapter--output)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 3.3 Swap chain](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--33-swap-chain)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 3.4 Command objects](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--34-command-objects)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 3.5 Descriptors](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--35-descriptors)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 3.6 Resources](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--36-resources)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 3.7 Engine format enum → `DXGI_FORMAT` (table at `0x1451f5920`, 45 entries)](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--37-engine-format-enum--dxgi_format-table-at-0x1451f5920-45-entries)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 4. GUIDs / IIDs actually referenced by the device layer](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--4-guids--iids-actually-referenced-by-the-device-layer)
- [3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 5. NOT FOUND (with the evidence that ruled each item out)](#3e1-evidence--cdevice3d12--dxgi-device-source-anno1800referencetestingsrd3d-device12md--5-not-found-with-the-evidence-that-ruled-each-item-out)
- [4. EndFrame, GPU submit, job threads (digest; detail §4.E1-§4.E3)](#4-endframe-gpu-submit-job-threads-digest-detail-4e1-4e3)
- [4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`)](#4e1-evidence--endframe-and-0x141c56340-source-anno1800archivetestingsagent-endframemd)
- [4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`) / 1. What 0x141c56340 actually is](#4e1-evidence--endframe-and-0x141c56340-source-anno1800archivetestingsagent-endframemd--1-what-0x141c56340-actually-is)
- [4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`) / 2. CRenderInterface::EndFrame `0x141c54c40` — authoritative per-frame order](#4e1-evidence--endframe-and-0x141c56340-source-anno1800archivetestingsagent-endframemd--2-crenderinterfaceendframe-0x141c54c40--authoritative-per-frame-order)
- [4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`) / 3.1 The function](#4e1-evidence--endframe-and-0x141c56340-source-anno1800archivetestingsagent-endframemd--31-the-function)
- [4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`) / 3.2 What array is submitted](#4e1-evidence--endframe-and-0x141c56340-source-anno1800archivetestingsagent-endframemd--32-what-array-is-submitted)
- [4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`) / 3.3 Who drives it](#4e1-evidence--endframe-and-0x141c56340-source-anno1800archivetestingsagent-endframemd--33-who-drives-it)
- [4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`) / 4. Is `0x141c56340` on the GPU submission path? — **No (refuted)**](#4e1-evidence--endframe-and-0x141c56340-source-anno1800archivetestingsagent-endframemd--4-is-0x141c56340-on-the-gpu-submission-path--no-refuted)
- [4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`) / 6. Corrections to prior labels](#4e1-evidence--endframe-and-0x141c56340-source-anno1800archivetestingsagent-endframemd--6-corrections-to-prior-labels)
- [4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`)](#4e2-evidence--job-worker-threads-source-anno1800archivetestingsagent-jobmd)
- [4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / 0. Correction to the inherited notes (important)](#4e2-evidence--job-worker-threads-source-anno1800archivetestingsagent-jobmd--0-correction-to-the-inherited-notes-important)
- [4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / 1. Worker thread procedure (the pop loop)](#4e2-evidence--job-worker-threads-source-anno1800archivetestingsagent-jobmd--1-worker-thread-procedure-the-pop-loop)
- [4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / 2. What the worker calls with (arg1, arg2) — proof](#4e2-evidence--job-worker-threads-source-anno1800archivetestingsagent-jobmd--2-what-the-worker-calls-with-arg1-arg2--proof)
- [4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / 3. Why `vtable+0x20` is called, and where the real wake-up is](#4e2-evidence--job-worker-threads-source-anno1800archivetestingsagent-jobmd--3-why-vtable0x20-is-called-and-where-the-real-wake-up-is)
- [4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / Pool layout](#4e2-evidence--job-worker-threads-source-anno1800archivetestingsagent-jobmd--pool-layout)
- [4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / Job -> worker binding](#4e2-evidence--job-worker-threads-source-anno1800archivetestingsagent-jobmd--job---worker-binding)
- [4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / Main thread](#4e2-evidence--job-worker-threads-source-anno1800archivetestingsagent-jobmd--main-thread)
- [4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / UNKNOWN (not provable from what I examined)](#4e2-evidence--job-worker-threads-source-anno1800archivetestingsagent-jobmd--unknown-not-provable-from-what-i-examined)
- [4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`)](#4e3-evidence--gpu-submit-ccommandmanager12-source-anno1800archivetestingsagent-submitmd)
- [4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 0. Correction to the task premise (important)](#4e3-evidence--gpu-submit-ccommandmanager12-source-anno1800archivetestingsagent-submitmd--0-correction-to-the-task-premise-important)
- [4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 1a. Batch path — `FUN_141d56a60` (0x141d56a60..0x141d56f8a)](#4e3-evidence--gpu-submit-ccommandmanager12-source-anno1800archivetestingsagent-submitmd--1a-batch-path--fun_141d56a60-0x141d56a600x141d56f8a)
- [4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 1b. Single path — `FUN_141d56350` (0x141d56350..0x141d5647f)](#4e3-evidence--gpu-submit-ccommandmanager12-source-anno1800archivetestingsagent-submitmd--1b-single-path--fun_141d56350-0x141d563500x141d5647f)
- [4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 1c. Who drives it — `FUN_141d56480` (0x141d56480..0x141d56a53) = "flush all queues"](#4e3-evidence--gpu-submit-ccommandmanager12-source-anno1800archivetestingsagent-submitmd--1c-who-drives-it--fun_141d56480-0x141d564800x141d56a53--flush-all-queues)
- [4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 2. One command list per context, not a global pool](#4e3-evidence--gpu-submit-ccommandmanager12-source-anno1800archivetestingsagent-submitmd--2-one-command-list-per-context-not-a-global-pool)
- [4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 3. Where lists are Closed and Reset (reuse)](#4e3-evidence--gpu-submit-ccommandmanager12-source-anno1800archivetestingsagent-submitmd--3-where-lists-are-closed-and-reset-reuse)
- [4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 4. Submission order](#4e3-evidence--gpu-submit-ccommandmanager12-source-anno1800archivetestingsagent-submitmd--4-submission-order)
- [4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 5. Does CCommandQueue12 have a Submit/Execute method?](#4e3-evidence--gpu-submit-ccommandmanager12-source-anno1800archivetestingsagent-submitmd--5-does-ccommandqueue12-have-a-submitexecute-method)
- [4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / UNKNOWN (and what evidence is missing)](#4e3-evidence--gpu-submit-ccommandmanager12-source-anno1800archivetestingsagent-submitmd--unknown-and-what-evidence-is-missing)
- [5.1 Pass objects, pass 0 and pass 16 (digest; detail §5.E1 AGENT-PASS0)](#51-pass-objects-pass-0-and-pass-16-digest-detail-5e1-agent-pass0)
- [5.2 The pass executor `ExecutePassList 0x141c42170` (contract C4, CONFIRMED)](#52-the-pass-executor-executepasslist-0x141c42170-contract-c4-confirmed)
- [5.3 `RegisterPasses 0x141c389b0` — the 70 registrations (source: `engine/ENGINE-PASS-INVENTORY.md`, 2026-11-08)](#53-registerpasses-0x141c389b0--the-70-registrations-source-engineengine-pass-inventorymd-2026-11-08)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 0.1 The pass-object class layout (9 virtual slots + COL)](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--01-the-pass-object-class-layout-9-virtual-slots--col)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 0.2 `+0x08` = pass id, `+0x0c` = **manager index**, `+0x0d` = active flag](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--02-0x08--pass-id-0x0c--manager-index-0x0d--active-flag)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 1.2 Construction](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--12-construction)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 1.3 Execute = vtable+0x28 = 0x141dab7f0](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--13-execute--vtable0x28--0x141dab7f0)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 1.4 When it runs](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--14-when-it-runs)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 1.5 What it does **not** do](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--15-what-it-does-not-do)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 2.1 The only write](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--21-the-only-write)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 2.2 What must happen before it is set](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--22-what-must-happen-before-it-is-set)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 2.3 What it enables](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--23-what-it-enables)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 3. Full membership of `vector<int>` at `+0x360`](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--3-full-membership-of-vectorint-at-0x360)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 4. Passes 12 (0xc), 15 (0xf), 17 (0x11)](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--4-passes-12-0xc-15-0xf-17-0x11)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 5. Pass 16 (0x10)](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--5-pass-16-0x10)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 5.1 Execute 0x141dabae0](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--51-execute-0x141dabae0)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 5.2 Activate 0x141dae2b0](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--52-activate-0x141dae2b0)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 5.3 Records — the premise in the task is wrong](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--53-records--the-premise-in-the-task-is-wrong)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 6. Corrections to earlier anchors](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--6-corrections-to-earlier-anchors)
- [5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 7. UNKNOWN](#5e1-evidence--pass-objects-pass-0--16-source-anno1800archivetestingsagent-pass0md--7-unknown)
- [5.E2 Evidence — pass inventory (70 / 91) (source `anno1800/engine/ENGINE-PASS-INVENTORY.md`)](#5e2-evidence--pass-inventory-70--91-source-anno1800engineengine-pass-inventorymd)
- [5.E2 Evidence — pass inventory (70 / 91) (source `anno1800/engine/ENGINE-PASS-INVENTORY.md`) / 1. What `0x141c389b0` actually is](#5e2-evidence--pass-inventory-70--91-source-anno1800engineengine-pass-inventorymd--1-what-0x141c389b0-actually-is)
- [5.E2 Evidence — pass inventory (70 / 91) (source `anno1800/engine/ENGINE-PASS-INVENTORY.md`) / 1.2 The name strings are single-byte ASCII, not UTF-16 — PROVEN](#5e2-evidence--pass-inventory-70--91-source-anno1800engineengine-pass-inventorymd--12-the-name-strings-are-single-byte-ascii-not-utf-16--proven)
- [5.E2 Evidence — pass inventory (70 / 91) (source `anno1800/engine/ENGINE-PASS-INVENTORY.md`) / 2.6 Pass `0x12` (18) — Compute — 3 records](#5e2-evidence--pass-inventory-70--91-source-anno1800engineengine-pass-inventorymd--26-pass-0x12-18--compute--3-records)
- [5.E2 Evidence — pass inventory (70 / 91) (source `anno1800/engine/ENGINE-PASS-INVENTORY.md`) / 2.11 Pass `3` — Transparent — 18 records](#5e2-evidence--pass-inventory-70--91-source-anno1800engineengine-pass-inventorymd--211-pass-3--transparent--18-records)
- [5.E2 Evidence — pass inventory (70 / 91) (source `anno1800/engine/ENGINE-PASS-INVENTORY.md`) / 5. What our viewer implements today](#5e2-evidence--pass-inventory-70--91-source-anno1800engineengine-pass-inventorymd--5-what-our-viewer-implements-today)
- [5.E2 Evidence — pass inventory (70 / 91) (source `anno1800/engine/ENGINE-PASS-INVENTORY.md`) / 6. Corrections this inventory makes to existing docs](#5e2-evidence--pass-inventory-70--91-source-anno1800engineengine-pass-inventorymd--6-corrections-this-inventory-makes-to-existing-docs)
- [6. Pass state binder, IORecord, render states, PSO (digest; detail §6.E1 PASSBIND)](#6-pass-state-binder-iorecord-render-states-pso-digest-detail-6e1-passbind)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`)](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 0. Executive summary — three corrections to earlier dossiers](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--0-executive-summary--three-corrections-to-earlier-dossiers)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 1. Function table](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--1-function-table)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 2. `IORecord` — exact layout (0x40 bytes)](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--2-iorecord--exact-layout-0x40-bytes)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 3.1 `a` — binding kind, `a ∈ {0, 2, 3, 4}`](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--31-a--binding-kind-a--0-2-3-4)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / `0x141cdd150` — open the IO set for `(resource, state)`](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--0x141cdd150--open-the-io-set-for-resource-state)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / What this family is *not*](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--what-this-family-is-not)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 5. State-tracking fields `pass+0x30d8 / +0x30e0 / +0x30e4`](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--5-state-tracking-fields-pass0x30d8--0x30e0--0x30e4)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / The rebind cache](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--the-rebind-cache)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / Where `state` and `sub` come from](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--where-state-and-sub-come-from)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 6.1 State keys (1 … 0x21 are consumed by `SetupRenderState`)](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--61-state-keys-1--0x21-are-consumed-by-setuprenderstate)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 6.2 Value enums (index → name → D3D12 value)](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--62-value-enums-index--name--d3d12-value)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 6.3 Engine defaults (`DAT_145f248a0 … 0x145f24924`)](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--63-engine-defaults-dat_145f248a0--0x145f24924)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 7. The PSO descriptor is a literal `D3D12_GRAPHICS_PIPELINE_STATE_DESC`](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--7-the-pso-descriptor-is-a-literal-d3d12_graphics_pipeline_state_desc)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / `CreateGraphicsPipelineStateObject` `0x141d4ba70`](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--creategraphicspipelinestateobject-0x141d4ba70)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / PSO cache `0x141d51900`](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--pso-cache-0x141d51900)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / `SetupRenderTargetFormats` `0x141d4c010` — RT and depth format selection](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--setuprendertargetformats-0x141d4c010--rt-and-depth-format-selection)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / `BuildInputLayout` `0x141d4d050`](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--buildinputlayout-0x141d4d050)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 8. Barrier discipline — the answer](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--8-barrier-discipline--the-answer)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / `0x141c389b0` — `RegisterPasses`](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--0x141c389b0--registerpasses)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / `0x141ce2c30` — state/sampler name table builder](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--0x141ce2c30--statesampler-name-table-builder)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / `0x141ee0090` — bind one `IORecord`](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--0x141ee0090--bind-one-iorecord)
- [6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 11. NOT FOUND](#6e1-evidence--pass-state-binder-iorecord-pso-source-anno1800referencetestingsrd3d-passbindmd--11-not-found)
- [7.1 The `RTT_*` enum — name table `char*[29]` at `0x145f04be0` (CONFIRMED, bytes; contract §4.3 = RTT-DEFINITIONS §3-§4)](#71-the-rtt_-enum--name-table-char29-at-0x145f04be0-confirmed-bytes-contract-43--rtt-definitions-3-4)
- [7.2 Manager, descriptors, registration (digest; detail §7.E1 RTT-DEFINITIONS, §7.E2 TARGETS)](#72-manager-descriptors-registration-digest-detail-7e1-rtt-definitions-7e2-targets)
- [7.3 `RF_*` ids (source `engine/ANNO1800-RENDER-FORMAT-IDS.md`, 2026-11-09, **CONFIRMED**)](#73-rf_-ids-source-engineanno1800-render-format-idsmd-2026-11-09-confirmed)
- [7.4 RF id → DXGI, table `0x1451f5920`](#74-rf-id--dxgi-table-0x1451f5920)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`)](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 0. The answer in one paragraph](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--0-the-answer-in-one-paragraph)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 1.1 Identity](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--11-identity)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 1.2 Layout (proved by the ctor and by every user function)](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--12-layout-proved-by-the-ctor-and-by-every-user-function)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 1.3 Manager API (all non-virtual, manager is arg 1)](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--13-manager-api-all-non-virtual-manager-is-arg-1)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 2.1 Who reads it (complete xref set)](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--21-who-reads-it-complete-xref-set)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 3. How a name becomes an id (the lookup mechanism)](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--3-how-a-name-becomes-an-id-the-lookup-mechanism)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 4.1 The `RenderTargets0..7` slot — 0x28 bytes, per technique](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--41-the-rendertargets07-slot--0x28-bytes-per-technique)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 4.2 Where the actual `ID3D12Resource` is created](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--42-where-the-actual-id3d12resource-is-created)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 4.3 Why the 29 `RTT_*` formats are not in the EXE](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--43-why-the-29-rtt_-formats-are-not-in-the-exe)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 4.4 The 75 named global targets (the `DefineRenderPassIO` set)](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--44-the-75-named-global-targets-the-definerenderpassio-set)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 5.1 Layout (proved at the call site by disassembly)](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--51-layout-proved-at-the-call-site-by-disassembly)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 5.2 Which field indexes the target table — the answer](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--52-which-field-indexes-the-target-table--the-answer)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 5.3 What `a`, `b`, `c` are — evidence and what remains open](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--53-what-a-b-c-are--evidence-and-what-remains-open)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 6. Resize behaviour](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--6-resize-behaviour)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 7. MSAA](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--7-msaa)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 9. Pass → target wiring (what this unlocks)](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--9-pass--target-wiring-what-this-unlocks)
- [7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 10. NOT FOUND](#7e2-evidence--render-target-manager-and-descriptors-source-anno1800referencetestingsrd3d-targetsmd--10-not-found)
- [7.E3 Evidence — RF_* format ids (source `anno1800/engine/ANNO1800-RENDER-FORMAT-IDS.md`)](#7e3-evidence--rf_-format-ids-source-anno1800engineanno1800-render-format-idsmd)
- [7.E3 Evidence — RF_* format ids (source `anno1800/engine/ANNO1800-RENDER-FORMAT-IDS.md`) / Consequences](#7e3-evidence--rf_-format-ids-source-anno1800engineanno1800-render-format-idsmd--consequences)
- [8. Renderers, managers, vtables (digest; detail §8.E1 RENDERERS, §8.E2 VTABLES, §2.E2 RENDER-MAP)](#8-renderers-managers-vtables-digest-detail-8e1-renderers-8e2-vtables-2e2-render-map)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0. Method and coverage](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0-method-and-coverage)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 1.1 Renderer base layout](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--11-renderer-base-layout)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 1.2 Vtable slot semantics](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--12-vtable-slot-semantics)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 1.3 Per-renderer enable bit (`engine+0x304` / `engine+0x308`)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--13-per-renderer-enable-bit-engine0x304--engine0x308)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 1.4 Master table](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--14-master-table)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 2. GPU command vocabulary used by the renderers](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--2-gpu-command-vocabulary-used-by-the-renderers)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 3. Pass graph — all 70 registrations](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--3-pass-graph--all-70-registrations)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x00 — CMiscRenderer (vtable `0x1451fcbe0`, ctor `0x141d93480`, 0x8e8 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x00--cmiscrenderer-vtable-0x1451fcbe0-ctor-0x141d93480-0x8e8-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x01 — `Renderer<0x01>` terrain (vtable `0x1451fc358`, ctor `0x141da4cb0`, 0x1e0 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x01--renderer0x01-terrain-vtable-0x1451fc358-ctor-0x141da4cb0-0x1e0-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x02 — `Renderer<0x02>` props (vtable `0x1451fc0f0`, ctor inline, 0xe8 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x02--renderer0x02-props-vtable-0x1451fc0f0-ctor-inline-0xe8-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x03 — `Renderer<0x03>` streets (vtable `0x1451fc400`, ctor inline, 0x68 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x03--renderer0x03-streets-vtable-0x1451fc400-ctor-inline-0x68-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x04 — `Renderer<0x04>` decals (vtable `0x1451fcc90`, ctor inline, 0xa8 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x04--renderer0x04-decals-vtable-0x1451fcc90-ctor-inline-0xa8-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x05 — **CClothRenderer** (vtable `0x1451fd108`, ctor inline, 0xe0 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x05--cclothrenderer-vtable-0x1451fd108-ctor-inline-0xe0-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x06 — `Renderer<0x06>` (vtable `0x1451fd2a0`, ctor inline, 0x20 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x06--renderer0x06-vtable-0x1451fd2a0-ctor-inline-0x20-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x07 — `Renderer<0x07>` SSAO (vtable `0x1451fbd88`, ctor inline, 0x38 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x07--renderer0x07-ssao-vtable-0x1451fbd88-ctor-inline-0x38-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x08 — `Renderer<0x08>` water (vtable `0x1451fb800`, ctor inline, 0xe8 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x08--renderer0x08-water-vtable-0x1451fb800-ctor-inline-0xe8-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x09 — `Renderer<0x09>` inland water (vtable `0x1451fc978`, ctor inline, 0x38 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x09--renderer0x09-inland-water-vtable-0x1451fc978-ctor-inline-0x38-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x0a — **CParticleRenderer** (vtable `0x1451fcae8`, ctor `0x141d95f80`, 0x1a88 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x0a--cparticlerenderer-vtable-0x1451fcae8-ctor-0x141d95f80-0x1a88-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x0b — `Renderer<0x0b>` sky (vtable `0x1451fbe50`, ctor inline, 0x140 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x0b--renderer0x0b-sky-vtable-0x1451fbe50-ctor-inline-0x140-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x0c — `Renderer<0x0c>` copy/post (vtable `0x1451fc600`, ctor inline, 0x138 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x0c--renderer0x0c-copypost-vtable-0x1451fc600-ctor-inline-0x138-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x0d — `Renderer<0x0d>` ImGui (vtable `0x1451fca20`, ctor inline, 0x30 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x0d--renderer0x0d-imgui-vtable-0x1451fca20-ctor-inline-0x30-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x0e — `Renderer<0x0e>` light volumes / lens flare (vtable `0x1451fc890`, ctor inline, 0x178 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x0e--renderer0x0e-light-volumes--lens-flare-vtable-0x1451fc890-ctor-inline-0x178-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x0f — `Renderer<0x0f>` debug (vtable `0x1451fcd60`, ctor `0x141d887f0`, 0x150 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x0f--renderer0x0f-debug-vtable-0x1451fcd60-ctor-0x141d887f0-0x150-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x10 — `Renderer<0x10>` ghost (vtable `0x1451fce28`, ctor inline, 0x1c0 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x10--renderer0x10-ghost-vtable-0x1451fce28-ctor-inline-0x1c0-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x11 — **CPhoenixRenderer** (vtable `0x1451fc4f0`, ctor `0x141d99810`, 0x440 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x11--cphoenixrenderer-vtable-0x1451fc4f0-ctor-0x141d99810-0x440-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x12 — `Renderer<0x12>` physics (vtable `0x1451fc6d8`, ctor inline, 0x80 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x12--renderer0x12-physics-vtable-0x1451fc6d8-ctor-inline-0x80-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x13 — `Renderer<0x13>` borderline (vtable `0x1451fd1d8`, ctor inline, 0xf8 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x13--renderer0x13-borderline-vtable-0x1451fd1d8-ctor-inline-0xf8-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x14 — `Renderer<0x14>` arrows / misc (vtable `0x1451fc7c8`, ctor `0x141d90530`, 0x200 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x14--renderer0x14-arrows--misc-vtable-0x1451fc7c8-ctor-0x141d90530-0x200-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x15 — `Renderer<0x15>` environment / cloud (vtable `0x1451fd010`, ctor inline, 0xa0 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x15--renderer0x15-environment--cloud-vtable-0x1451fd010-ctor-inline-0xa0-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x16 — `Renderer<0x16>` underwater (vtable `0x1451fc290`, ctor inline, 0xe8 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x16--renderer0x16-underwater-vtable-0x1451fc290-ctor-inline-0xe8-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x17 — `Renderer<0x17>` undiscovered (vtable `0x1451fc1a0`, ctor inline, 0x40b0 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x17--renderer0x17-undiscovered-vtable-0x1451fc1a0-ctor-inline-0x40b0-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x18 — `Renderer<0x18>` SDSM (vtable `0x1451fbf50`, ctor inline, 0xc0 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x18--renderer0x18-sdsm-vtable-0x1451fbf50-ctor-inline-0xc0-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x19 — `Renderer<0x19>` distance cluster (vtable `0x1451fcef0`, ctor inline, 0x50 bytes)](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--0x19--renderer0x19-distance-cluster-vtable-0x1451fcef0-ctor-inline-0x50-bytes)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 5. Cross-cutting findings](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--5-cross-cutting-findings)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 6. NOT FOUND](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--6-not-found)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 7. Reproduction](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--7-reproduction)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / BSim similarity pass](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--bsim-similarity-pass)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / B.1 Route taken, and what it cost](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--b1-route-taken-and-what-it-cost)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / B.2 What the slots are — required to read any score](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--b2-what-the-slots-are--required-to-read-any-score)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / B.3 Cross-class matches, strongest real scores](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--b3-cross-class-matches-strongest-real-scores)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / B.4 Can an unknown renderer be identified from the 4 named ones? No.](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--b4-can-an-unknown-renderer-be-identified-from-the-4-named-ones-no)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / B.5 Passes 4..7 — confirmed: one class, four instances](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--b5-passes-47--confirmed-one-class-four-instances)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / B.6 "Elsewhere in the binary" — negative result](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--b6-elsewhere-in-the-binary--negative-result)
- [8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / B.8 Reproduction](#8e1-evidence--the-26-renderers-and-40-managers-source-anno1800referencetestingsrd3d-renderersmd--b8-reproduction)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / How these tables were produced](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--how-these-tables-were-produced)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / CRITICAL CORRECTION: `0x1451f1968` is **not** `CRenderEngine`](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--critical-correction-0x1451f1968-is-not-crenderengine)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / CRenderEngine slot semantics](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--crenderengine-slot-semantics)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / CEngineSettings slot semantics (`0x1451f1968`, 15 slots)](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--cenginesettings-slot-semantics-0x1451f1968-15-slots)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fbff8 - rd3d::CRendererBase (primary base vtable of all 26 renderers)](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fbff8---rd3dcrendererbase-primary-base-vtable-of-all-26-renderers)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fcbe0 - renderer[0x00] - CMiscRenderer](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fcbe0---renderer0x00---cmiscrenderer)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc0f0 - renderer[0x02] - model renderer](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fc0f0---renderer0x02---model-renderer)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc400 - renderer[0x03] - street renderer](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fc400---renderer0x03---street-renderer)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fcc90 - renderer[0x04] - decal renderer](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fcc90---renderer0x04---decal-renderer)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fd108 - renderer[0x05] - cloth-shadow/reflection renderer](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fd108---renderer0x05---cloth-shadowreflection-renderer)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fbd88 - renderer[0x07] - SSAO renderer](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fbd88---renderer0x07---ssao-renderer)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fb800 - renderer[0x08] - water FFT / physical waves compute renderer](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fb800---renderer0x08---water-fft--physical-waves-compute-renderer)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc978 - renderer[0x09] - inland-water SSR renderer](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fc978---renderer0x09---inland-water-ssr-renderer)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fcae8 - renderer[0x0a] - CParticleRenderer](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fcae8---renderer0x0a---cparticlerenderer)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fbe50 - renderer[0x0b]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fbe50---renderer0x0b)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc600 - renderer[0x0c]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fc600---renderer0x0c)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fca20 - renderer[0x0d]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fca20---renderer0x0d)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc890 - renderer[0x0e]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fc890---renderer0x0e)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fce28 - renderer[0x10] - ghost renderer](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fce28---renderer0x10---ghost-renderer)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc4f0 - renderer[0x11]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fc4f0---renderer0x11)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc6d8 - renderer[0x12] - physics renderer](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fc6d8---renderer0x12---physics-renderer)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fd010 - renderer[0x15]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fd010---renderer0x15)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc290 - renderer[0x16]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fc290---renderer0x16)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc1a0 - renderer[0x17]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fc1a0---renderer0x17)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fcef0 - renderer[0x19]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451fcef0---renderer0x19)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451f4990 - manager[0x00]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451f4990---manager0x00)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451f4ca8 - manager[0x03]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451f4ca8---manager0x03)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451f4648 - manager[0x04]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451f4648---manager0x04)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451f4730 - manager[0x05]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451f4730---manager0x05)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451f48e8 - manager[0x06]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451f48e8---manager0x06)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x145208698 - manager[0x0a]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x145208698---manager0x0a)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1452080b8 - manager[0x12]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1452080b8---manager0x12)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x145206ea8 - manager[0x16]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x145206ea8---manager0x16)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x145206f40 - manager[0x18]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x145206f40---manager0x18)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x145207eb0 - manager[0x1c]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x145207eb0---manager0x1c)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x145206678 - manager[0x21]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x145206678---manager0x21)
- [8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451f4830 - manager[0x26]](#8e2-evidence--vtables-source-anno1800referencetestingsrd3d-vtablesmd--0x1451f4830---manager0x26)
- [8.E3 Evidence — rd3d classes, shaders, Python (source `anno1800/archive/testings/RD3D-CLASSES.md`) / First: is the Ghidra setup correct?](#8e3-evidence--rd3d-classes-shaders-python-source-anno1800archivetestingsrd3d-classesmd--first-is-the-ghidra-setup-correct)
- [8.E3 Evidence — rd3d classes, shaders, Python (source `anno1800/archive/testings/RD3D-CLASSES.md`) / Repair workflow used](#8e3-evidence--rd3d-classes-shaders-python-source-anno1800archivetestingsrd3d-classesmd--repair-workflow-used)
- [8.E3 Evidence — rd3d classes, shaders, Python (source `anno1800/archive/testings/RD3D-CLASSES.md`) / CreateDevice - decompiled](#8e3-evidence--rd3d-classes-shaders-python-source-anno1800archivetestingsrd3d-classesmd--createdevice---decompiled)
- [8.E3 Evidence — rd3d classes, shaders, Python (source `anno1800/archive/testings/RD3D-CLASSES.md`) / Shader evidence (shipped files)](#8e3-evidence--rd3d-classes-shaders-python-source-anno1800archivetestingsrd3d-classesmd--shader-evidence-shipped-files)
- [8.E3 Evidence — rd3d classes, shaders, Python (source `anno1800/archive/testings/RD3D-CLASSES.md`) / Python script layer](#8e3-evidence--rd3d-classes-shaders-python-source-anno1800archivetestingsrd3d-classesmd--python-script-layer)
- [8.E4 Evidence — namespaces (source `anno1800/engine/ENGINE-ARCHITECTURE.md`)](#8e4-evidence--namespaces-source-anno1800engineengine-architecturemd)
- [8.E5 Evidence — renderer identity (source `anno1800/engine/ENGINE-RENDERER.md`)](#8e5-evidence--renderer-identity-source-anno1800engineengine-renderermd)
- [8.E5 Evidence — renderer identity (source `anno1800/engine/ENGINE-RENDERER.md`) / Verified object model (2026-11-02, `ghproj`, 37,889,831 instructions)](#8e5-evidence--renderer-identity-source-anno1800engineengine-renderermd--verified-object-model-2026-11-02-ghproj-37889831-instructions)
- [8.E5 Evidence — renderer identity (source `anno1800/engine/ENGINE-RENDERER.md`) / Swapchain](#8e5-evidence--renderer-identity-source-anno1800engineengine-renderermd--swapchain)
- [8.E5 Evidence — renderer identity (source `anno1800/engine/ENGINE-RENDERER.md`) / Present and frame pacing (2026-11-07)](#8e5-evidence--renderer-identity-source-anno1800engineengine-renderermd--present-and-frame-pacing-2026-11-07)
- [8.E5 Evidence — renderer identity (source `anno1800/engine/ENGINE-RENDERER.md`) / Terrain pipeline (from the shipped shaders)](#8e5-evidence--renderer-identity-source-anno1800engineengine-renderermd--terrain-pipeline-from-the-shipped-shaders)
- [8.E5 Evidence — renderer identity (source `anno1800/engine/ENGINE-RENDERER.md`) / Water pipeline](#8e5-evidence--renderer-identity-source-anno1800engineengine-renderermd--water-pipeline)
- [8.E5 Evidence — renderer identity (source `anno1800/engine/ENGINE-RENDERER.md`) / Post-processing](#8e5-evidence--renderer-identity-source-anno1800engineengine-renderermd--post-processing)
- [9. The render contract C1–C5 (source: `engine/ENGINE-RENDER-CONTRACT.md`, 2026-11-14 — leads this document)](#9-the-render-contract-c1c5-source-engineengine-render-contractmd-2026-11-14--leads-this-document)
- [9.6 Implementation checklist (contract §6)](#96-implementation-checklist-contract-6)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 1.1 The cache object](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--11-the-cache-object)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 1.2 The page record, and the mesh object it points at](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--12-the-page-record-and-the-mesh-object-it-points-at)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 1.3 The level count is `(end − begin) / 40`, decoded from an obfuscated magic](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--13-the-level-count-is-end--begin--40-decoded-from-an-obfuscated-magic)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 1.4 What `0x5000000` is compared against — and the two counters that move](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--14-what-0x5000000-is-compared-against--and-the-two-counters-that-move)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 2.3 The `Dispatch` — found](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--23-the-dispatch--found)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 2.4 The draw path: recorded per batch — and where `ExecuteIndirect` must be](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--24-the-draw-path-recorded-per-batch--and-where-executeindirect-must-be)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 2.5 The dispatch chain — two virtual hops, and where it dead-ends](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--25-the-dispatch-chain--two-virtual-hops-and-where-it-dead-ends)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 2.6 The `ExecuteIndirect` call site — NOT FOUND](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--26-the-executeindirect-call-site--not-found)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 3.1 The quadtree predicate (`CreateTerrainQuadNode 0x141de21d0`)](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--31-the-quadtree-predicate-createterrainquadnode-0x141de21d0)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 3.2 `K = 2^bias · 512 / hEff` (`GetTerrainLodPixelScale 0x141de3b60`)](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--32-k--2bias--512--heff-getterrainlodpixelscale-0x141de3b60)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 3.3 `MinMeshLevel` / `MaxMeshLevel` — shipped `.rd3d` fields reached through the node's owner](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--33-minmeshlevel--maxmeshlevel--shipped-rd3d-fields-reached-through-the-nodes-owner)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 3.4 The per-frame chunk cap (`SelectVisibleTerrainChunks 0x141da64b0`)](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--34-the-per-frame-chunk-cap-selectvisibleterrainchunks-0x141da64b0)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 3.5 Inputs, summarised](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--35-inputs-summarised)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 4.3 Render targets: the `RTT_*` enum and the formats that are proven](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--43-render-targets-the-rtt_-enum-and-the-formats-that-are-proven)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 5.3 The reader unpacks the same word](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--53-the-reader-unpacks-the-same-word)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 5.4 Drain → handler dispatch](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--54-drain--handler-dispatch)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 6. Implementation checklist](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--6-implementation-checklist)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 8. Corrections to `ENGINE-PERFORMANCE-2026-11-13.md`](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--8-corrections-to-engine-performance-2026-11-13md)
- [9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 9. What is not established, and what was searched](#9e1-evidence--render-contract-residue-source-anno1800engineengine-render-contractmd--9-what-is-not-established-and-what-was-searched)
- [11. Inventories, viewer rounds, WPF host, assets (detail §11.E1, §11.E2, §11.E4, §11.E3, §11.E5, §8.E3)](#11-inventories-viewer-rounds-wpf-host-assets-detail-11e1-11e2-11e4-11e3-11e5-8e3)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Counts](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--counts)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / The 26 renderers (`+0x230`)](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--the-26-renderers-0x230)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Render targets (29 predefined + 75 resource names)](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--render-targets-29-predefined--75-resource-names)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Device / resource layer](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--device--resource-layer)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Binding model (important correction)](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--binding-model-important-correction)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Texture streaming (recovered budgets)](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--texture-streaming-recovered-budgets)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Terrain baking (recovered)](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--terrain-baking-recovered)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / `cbTerrainBaking` (0xFC bytes, base `node+0x98`)](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--cbterrainbaking-0xfc-bytes-base-node0x98)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Baked outputs](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--baked-outputs)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Interesting negative](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--interesting-negative)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Shader manager (recovered)](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--shader-manager-recovered)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Animation / skinning / cloth (recovered)](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--animation--skinning--cloth-recovered)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Pass state binder (recovered) — corrects the barrier assumption](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--pass-state-binder-recovered--corrects-the-barrier-assumption)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Render-state enums — fully resolved](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--render-state-enums--fully-resolved)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / The PSO state struct is a literal `D3D12_GRAPHICS_PIPELINE_STATE_DESC`](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--the-pso-state-struct-is-a-literal-d3d12_graphics_pipeline_state_desc)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / SDSM (renderer `0x18`, `DAT_1462bc668`, vtable `0x1451fbf50`)](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--sdsm-renderer-0x18-dat_1462bc668-vtable-0x1451fbf50)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Cascade scheme](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--cascade-scheme)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Water (renderer `0x08`, `DAT_1462bc658`)](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--water-renderer-0x08-dat_1462bc658)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Ambient XML → GPU](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--ambient-xml--gpu)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Render-target formats — the mechanism is now known](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--render-target-formats--the-mechanism-is-now-known)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / `.text1` — 320 MB of code, 10 % analyzed](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--text1--320-mb-of-code-10--analyzed)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Render-target formats — resolved](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--render-target-formats--resolved)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Target descriptor (stack-built, per slice)](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--target-descriptor-stack-built-per-slice)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Verified rows](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--verified-rows)
- [11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Five targets are never registered](#11e1-evidence--render-feature-inventory-source-anno1800archivetestingsrender-feature-inventorymd--five-targets-are-never-registered)
- [C.1 Contract corrections to `ENGINE-PERFORMANCE-2026-11-13.md` (contract §8, 2026-11-14)](#c1-contract-corrections-to-engine-performance-2026-11-13md-contract-8-2026-11-14)
- [C.2 Corrections between the merged sources](#c2-corrections-between-the-merged-sources)
- [O.1 From the render contract (§9 of the source)](#o1-from-the-render-contract-9-of-the-source)
- [O.2 Pass inventory (ENGINE-PASS-INVENTORY §8)](#o2-pass-inventory-engine-pass-inventory-8)
- [O.3 Other open items](#o3-other-open-items)
- [N. Not carried](#n-not-carried)
- [Z. Proposed ledger rows](#z-proposed-ledger-rows)
- [Contradictions between merged sources (both sides kept)](#contradictions-between-merged-sources-both-sides-kept)
- [D3D12 device and swapchain](#d3d12-device-and-swapchain)
- [Render pass array](#render-pass-array)
- [Texture format path (BC7)](#texture-format-path-bc7)
- [Renderer core status (gap ledger)](#renderer-core-status-gap-ledger)
- [2.M Engine session, renderers, RTT definitions, passes (merged from former render-engine map)](#2m-engine-session-renderers-rtt-definitions-passes-merged-from-former-render-engine-map)
- [Image / naming evidence](#image--naming-evidence)
- [Corrections recorded by the old doc](#corrections-recorded-by-the-old-doc)
- [CRenderEngine method inventory](#crenderengine-method-inventory)
- [CRenderEngine object layout (0x410)](#crenderengine-object-layout-0x410)
- [CRenderEngine::Create 0x141c3f7b0 sequence](#crenderenginecreate-0x141c3f7b0-sequence)
- [TestDevice / EssentialsLoaded / BeginFrame / EndFrame](#testdevice--essentialsloaded--beginframe--endframe)
- [Graph execution (0x141c41f80 / ExecutePassList 0x141c42170 / 0x141c423d0)](#graph-execution-0x141c41f80--executepasslist-0x141c42170--0x141c423d0)
- [DefineRenderPassIO / RegisterPass](#definerenderpassio--registerpass)
- [RegisterPasses 0x141c389b0 — full pass graph (passId, renderer, callback, name)](#registerpasses-0x141c389b0--full-pass-graph-passid-renderer-callback-name)
- [Pass renderer (pass object) table +0x348](#pass-renderer-pass-object-table-0x348)
- [Renderer table (26, +0x230) and base class](#renderer-table-26-0x230-and-base-class)
- [Per-renderer details (non terrain/water)](#per-renderer-details-non-terrainwater)
- [BSim negative results](#bsim-negative-results)
- [Manager table (40, +0xf0)](#manager-table-40-0xf0)
- [CEngineSettings / ApplySettings](#cenginesettings--applysettings)
- [3.M Device layer: CDevice3D / CDevice3D12 / CDevice3D11 (merged from former device map)](#3m-device-layer-cdevice3d--cdevice3d12--cdevice3d11-merged-from-former-device-map)
- [Source files (log literals)](#source-files-log-literals)
- [Singletons](#singletons)
- [CDevice3D12 (vftable `0x1451f3b70`, size 0x330)](#cdevice3d12-vftable-0x1451f3b70-size-0x330)
- [CDevice3D11 (vftable `0x1451f5210`, size 0x300)](#cdevice3d11-vftable-0x1451f5210-size-0x300)
- [CDevice3D base (vftable `0x1451ec6a0`)](#cdevice3d-base-vftable-0x1451ec6a0)
- [DXGI / adapter / window](#dxgi--adapter--window)
- [Command objects](#command-objects)
- [Descriptors / resources](#descriptors--resources)
- [Format tables](#format-tables)
- [4.M Render pipeline: formats, per-frame constant packing, passes (merged from former render-pipeline map)](#4m-render-pipeline-formats-per-frame-constant-packing-passes-merged-from-former-render-pipeline-map)
- [Render-format ids (RF_*)](#render-format-ids-rf_)
- [cbPerFrame post tail (PackPerFrameConstants 0x141e678a0)](#cbperframe-post-tail-packperframeconstants-0x141e678a0)
<!-- contents: end -->

**Which viewer.** Names like `Dx12Viewer`, `RO-...` and files ending in `.cs` belong to the old viewer (IslandEditor), which is not in this project.
What does that work today: `rust/render/src/renderer.rs`.

Anno 1800 only. Merged from Old docs (migration batches 13 and 37). Labels and src citations are as migrated; old-doc PROVEN/CONFIRMED items are leads to re-verify in Anno1800.exe (AGENTS.md section 3).


## 1.3 The 55 `rd3d` classes (CONFIRMED as names; roles INFERRED from methods)
- top level: `CRenderInterface` (CreateEngine, session/terrain create, EndFrame, FlushCommandLists), `CRenderEngine` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:101
- (0x410 B; BeginFrame/EndFrame, 40 managers, 26 renderers), `CSessionManager` (Create/ReleaseSession) → `CSession` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:102
- (Init, LoadIsland, DoFinalizeLoading, ProcessResource); — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:103
- device: `CDevice3D` (base: Reset, BeginEvent/SetMarker/EndEvent, mip helper), `CDevice3D12` (0x330 B, used here) with — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:104
- `CCommandQueue12`, `CCommandList12`, `CCommandAllocatorPool12`, `CCommandManager12`, `CCommandContext12`, — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:105
- `CommandQueueFenceHandle12`, `CDescriptorHeap12`, `CFrameBuffer12`, `CFence12`, `CConstantBuffer12`, `CTexture12`, — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:106
- `CBreadcrumbBuffer12`, `CCPUDescriptorPool12`, `CPermanentGPUDescriptorPool12`, `CTransientGPUDescriptorPool12`, — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:107
- `CDynamicResourcePool12`, `CStaticResourcePool12`, `CGPUInfo`; `CDevice3D11` (0x300 B) with `CFrameBuffer11`, — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:108
- `CVertexBuffer11`, `CIndexBuffer11`, `CByteAddressBuffer11`, `CStructuredBuffer11`; — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:109
- shaders: `CShaderManager` (InitDirectories), `CShaderManager12` (id 4, 0x260 B, root-sig/PSO cache, effect map), — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:110
- `CEffectFilePass12` (PSO, RT formats, render state, input layout), `CPostSequenceCompiler`/`Lexer`/`Parser`, — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:111
- `CConfigMaterialTransformData`; — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:112
- terrain: `CSessionTerrain` (CreateVegetateMask, GetHeight, BuildHeightTexture, GetTintTexture), `CTerrainIsland` (0x6b8 B); — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:113
- textures: `CStreamedTexture` (0xe0 B), `CTexture12` (Create, CreateResource, CreateViews, Lock/Unlock, DDS loader); — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:114
- renderers (26, `CreateRenderer` id 0..0x19): `CMiscRenderer`, `CParticleRenderer`, `CClothRenderer` (0x05), — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:115
- `CPhoenixRenderer` (0x11), 22 unnamed `Renderer<id>` (§8); — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:116
- scene objects: `CGhostObject`, `CLowPolyData`, `CClothEdgeTessellator`, `CUndiscoveredManager`; — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:117
- presentation/misc: `COutputWindow`, `CBinkMovie`, `CStatisticsManager`, `CGUIFontWin`, `CMessageQueue`, `CAftermath`, — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:118
- `CAmdGpuServices`; game side `rdgs::CDebugRenderManager`. — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:119
- Data layers (ARCHITECTURE): `file.db` → `engine.ini` (DX12, UltraHigh, VSYNC), `enginesettings/` (ViewDistance + — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:121
- LODDistances), `ambientsettings/`, `material_sets/` (`terra_01.xml` → 37 materials, 28 ground + 9 vegetation), island — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:122
- `.a7m` → `rd3d.data`, `gamedata.data`, `normalmaps/*.ctt`, `meshes/*.tmc` (16-byte vertices) → `ANNO1800-07-ISLAND-DOCUMENTS.md`. — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:123
- Runtime log: `rd3d::CSession::LoadIsland: Starting island loading ('data/sessions/islands/pool/moderate/moderate_3rdparty02_01/moderate_3rdparty02_01.a7m|rd3d.data')`. — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:124
- Not covered: `.text1` — 320 MB of code at 10.2 % analysis (`archive/testings/TEXT1-COVERAGE.md`). — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:126

## 1.4 Engine object, settings object and the correction of `0x1451f1968`
- object: `rd3d::CEngineSettings` · size: 0x1b8 · ctor: `0x141c34cd0` (writes `"CEngineSettings"`) · vtable: `0x1451f1968` (15 slots) · created by: `0x141c3f810` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:132
- object: `rd3d::CRenderEngine` · size: 0x410 · ctor: `0x141c376e0` · vtable: `0x1451f5638` (device type 0) / `0x1451f3fb8` (device type 1) · created by: `CRenderInterface::CreateEngine` `0x141c43a10` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:133
- **CONFIRMED** (`ghproj`, 37,889,831 instructions, 2026-11-02): `0x1451f1968` is `CEngineSettings`, not `CRenderEngine` — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:135
- (§C). Layout: 40 manager slots `+0xf0..+0x230`, 26 renderer slots `+0x230..+0x300`; engine vtable slot 2 = — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:136
- `ExecutePassList 0x141c42170`, slot 6 = `CreateRenderer 0x141c3e920` (26 cases), slot 7 = `CreateManager 0x141c3dd70` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:137
- (40 cases). Slot tables: §8.3 and `RD3D-VTABLES.md`; full layout: §2. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:138

## 2. Engine object and the frame entry (digest; detail lines in §2.E2, §2.E1, §3.E2)
- `CRenderEngine` 0x410 bytes: 40 managers at `+0xf0`, 26 renderers at `+0x230`, pass objects id-indexed at `+0x348..+0x350`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:142
- callback-record vectors at `+0x318..+0x320`, enable bits `+0x300`/`+0x304`/`+0x308`, singleton `DAT_1462d7748` (written by ctor — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:143
- `0x141c376e0`). **CONFIRMED** for `+0x230`, `+0x318`, `+0x348` (`RegisterPass 0x141c3d9f0`, `ExecutePassList 0x141c42170`); rest INFERRED. — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:144
- `Create 0x141c3f7b0`, `TestDevice 0x141c40930`, `EssentialsLoaded 0x141c40b60`, `BeginFrame 0x141c40ce0` (no pass execution: — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:145
- sweeps, frame counter, 6 contexts at `+0x28`), `EndFrame 0x141c412f0` (graph entry `0x141c41f80` → `ExecutePassList`). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:146
- Engine vtable identity is disputed: `0x1451f5638`/`0x1451f3fb8` (RENDERER/VTABLES, via `CreateEngine 0x141c43a10`) vs `0x1451f18c0` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:147
- (AGENT-JOB, set at `0x141c376e0`) — §C-14, O-15. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:148

## 2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`)
- > `FUN_1443d5968(0x410)` → ctor `0x141c376e0` → vptr overwritten with `&PTR_FUN_1451f5638` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:155
- > (device type 0) or `&PTR_FUN_1451f3fb8` (device type 1). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:156

## 2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / Ghidra state (important)
- `CRenderEngine::DefineRenderPassIO` · `0x141c3db80` · `0x141c3db80..0x141c3dcc5` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:157
- `CRenderEngine::Create` · `0x141c3f7b0` · `0x141c3f7b0..0x141c402db` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:158
- `CRenderEngine::TestDevice` · `0x141c40930` · `0x141c40930..0x141c40b51` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:159
- `CRenderEngine::BeginFrame` · `0x141c40ce0` · `0x141c40ce0..0x141c412b4` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:160
- The class constructor is `0x141c34cd0..0x141c35108`; it sets vtable `0x1451f1968` — which is — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:161

## 2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 1. Object layout and constructor
- five sub-objects of stride `0x58`, and stores the singleton at `_DAT_1462bc5e8`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:162

## 2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 2. `CRenderEngine::Create`
- calls `FUN_141c40500()` (reset/release of previous state); — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:163
- logs `rd3d::CRenderEngine::Create` and `D:\Projects\Anno7\Source\Components\RenderEngine\Common\RenderEngine.cpp`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:164

## 2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 3. `CRenderEngine::TestDevice`
- `FUN_141c40930` (`0x141c40930..0x141c40b51`): — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:165
- `FUN_141d0e0c0(_DAT_1462d7758);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:166

## 2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 4. `CRenderEngine::BeginFrame`
- logs `rd3d::CRenderEngine::BeginFrame` (`RenderEngine.cpp` line `0x68b`); — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:167
- has a switch over a pass kind (`0..4`) that maps pass IDs `4→6`, `9→0x12`, `8→0x13`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:168
- `0x15→0x14` in one branch, and calls the matching virtual; — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:169
- calls `FUN_141db83c0`/`FUN_141db8459`/`FUN_141db867c`/`FUN_141db877d` for the pass kinds. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:170

## 2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 6. Renderer creation: pass ID → vtable
- `0x0e` (14) · `0x1451fb6e0` · `0x0e,0x0e` · water — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:171
- `0x0b` (11) · `0x1451fb730` · `0x0b,0x25` · SSAO — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:172
- `0x0d` (13) · `0x1451fbd18` · `0x0d,0x14` · sprite / Phoenix — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:173
- `9` · `0x1451fbaa8` · `9,0x1b` · shadow — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:174
- `0x12` (18) · `0x1451fb780` · `0x12,0x25` · misc — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:175
- `8` · `0x1451fb690` · `8,0x1b` · ambient/scattering — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:176
- `2` · `0x1451fb5f0` · `2,0x25` · cloth — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:177
- The IDs line up with the `MT_*` material-type enum order (see below), so the mapping is — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:178

## 2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 8. Render targets
- `RenderTargets0..7` and `RenderTargetContainer`/`RenderTargetManager`/`CRenderTargetBehaviour` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:179

## 2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 12. Full `rd3d` method/message map
- `rd3d::BufferResource12::Map` · `0x1451f8c80` · `0x141d63a75` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:180
- `rd3d::CAftermath::CreateCrashReport` · `0x1451e98b0` · `0x141c734d3` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:181
- `rd3d::CAmdGpuServices::InitLibrary` · `0x145202258` · `0x141df27c0`, `0x141df2939`, `0x141df2aa2` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:182
- `rd3d::CBinkMovie::Suspend` · `0x1451e9ce0` · `0x141c73fa7` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:183
- `rd3d::CBinkMovie::Wakeup` · `0x1451e9d00` · `0x141c74199` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:184
- `rd3d::CBreadcrumbBuffer12::Report` · `0x1451f7db0` · `0x141d38183` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:185
- `rd3d::CByteAddressBuffer11::Create` · `0x1451f75f8` · `0x141d30014`, `0x141d30191`, `0x141d30328`, `0x141d304b9` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:186
- `rd3d::CCPUDescriptorPool12::AllocateCPUDescriptor` · `0x1451f7278` · `0x141d6a8ed`, `0x141d6ab56`, `0x141d6adc6`, `0x141d6b0bf`, `0x141d6b3c9`, `0x141d6b639` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:187
- `rd3d::CCPUDescriptorPool12::Create` · `0x1451f8a10` · `0x141d5f77c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:188
- `rd3d::CClothEdgeTessellator::TessellateEdges` · `0x1451e9e88` · `0x141c7c6c8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:189
- `rd3d::CClothRenderer::ResizeClothSimVertexSB` · `0x1451fdcd0` · `0x141d87f10` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:190
- `rd3d::CClothRenderer::UpdateClothSimVertexSB` · `0x1451fdc78` · `0x141d8790d`, `0x141d87a90` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:191
- `rd3d::CCommandAllocatorPool12::GetNewCommandAllocator` · `0x1451f7ec0` · `0x141d386b2` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:192
- `rd3d::CCommandContext12::CreateBuffer` · `0x1451f7f88` · `0x141d3e818` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:193
- `rd3d::CCommandContext12::CreateTexture` · `0x1451f7fd8` · `0x141d3facd` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:194
- `rd3d::CCommandList12::Create` · `0x1451f8000` · `0x141d43a6e`, `0x141d43be2`, `0x141d43d51` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:195
- `rd3d::CCommandManager12::Create` · `0x1451f8ed0` · `0x141d55f50` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:196
- `rd3d::CCommandManager12::PreCreate` · `0x1451f8ea8` · `0x141d55cfa` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:197
- `rd3d::CCommandQueue12::Create` · `0x1451f8100` · `0x141d43f33`, `0x141d440e6` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:198
- `rd3d::CConfigMaterialTransformData::ValidateMaterialNames` · `0x1451ea2a0` · `0x141c9a2c7` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:199
- `rd3d::CConstantBuffer12::CreateStaticConstantBuffer` · `0x1451f9030` · `0x141d5ec40` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:200
- `rd3d::CDescriptorHeap12::Create` · `0x1451f8988` · `0x141d5fa72` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:201
- `rd3d::CDevice3D11::Create` · `0x1451f6a10` · `0x141d1ff95`, `0x141d20118`, `0x141d202a7`, `0x141d20432`, `0x141d20609`, `0x141d20753` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:202
- `rd3d::CDevice3D11::GetAdapter` · `0x1451f6fc8` · `0x141d224a3`, `0x141d22648` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:203
- `rd3d::CDevice3D11::Reset` · `0x1451f6a88` · `0x141d21308`, `0x141d2147e`, `0x141d21627`, `0x141d2177f` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:204
- `rd3d::CDevice3D11::SetupSwapChain` · `0x1451f6fa0` · `0x141d228fd` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:205
- `rd3d::CDevice3D12::Create` · `0x1451f7ad8` · `0x141d44877`, `0x141d44a1f`, `0x141d44b94` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:206
- `rd3d::CDevice3D12::CreateDevice` · `0x1451f7d78` · `0x141d45fa8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:207
- `rd3d::CDevice3D12::CreateFrameBuffers` · `0x1451f7c70` · `0x141d459cd` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:208
- `rd3d::CDevice3D12::Reset` · `0x1451f7a88` · `0x141d44fc4`, `0x141d4513d`, `0x141d452bb` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:209
- `rd3d::CDevice3D12::SetupSwapChain` · `0x1451f7d08` · `0x141d46397` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:210
- `rd3d::CDevice3D::OnPresentFailed` · `0x1451ec0b0` · `0x141cd11a8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:211
- `rd3d::CDevice3D::Reset` · `0x1451ec098` · `0x141cd0ff3` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:212
- `rd3d::CDynamicResourcePool12::Allocate` · `0x1451f8be8` · `0x141d60636` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:213
- `rd3d::CDynamicResourcePool12::Create` · `0x1451f8b60` · `0x141d60287`, `0x141d603f2` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:214
- `rd3d::CEffectFilePass12::CreateGraphicsPipelineStateObject` · `0x1451f82e0` · `0x141d4be4d` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:215
- `rd3d::CEffectFilePass12::DebugCheckRenderTargetFormat` · `0x1451f8508` · `0x141d4d4a0`, `0x141d4d6b6`, `0x141d4d8cf` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:216
- `rd3d::CFence12::Create` · `0x1451f7a18` · `0x141d4445e` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:217
- `rd3d::CFrameBuffer11::Create` · `0x1451f7728` · `0x141d30e56`, `0x141d30fed`, `0x141d311bb`, `0x141d31363`, `0x141d31504`, `0x141d316b2` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:218
- `rd3d::CFrameBuffer12::Create` · `0x1451f8c10` · `0x141d60cc8`, `0x141d60e65`, `0x141d610a3`, `0x141d61238`, `0x141d613da`, `0x141d61575` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:219
- `rd3d::CGPUInfo::DetermineFastestAdapter` · `0x1451f5ec8` · `0x141d085c5` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:220
- `rd3d::CGUIFontWin::Create` · `0x1451f9320` · `0x141d6b9ed` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:221
- `rd3d::CGUIFontWin::Release` · `0x1451f9378` · `0x141d6bd91` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:222
- `rd3d::CGhostObject::Init` · `0x145209bc0` · `0x141e38c3f` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:223
- `rd3d::CIndexBuffer11::Create` · `0x1451f7880` · `0x141d31a8b`, `0x141d31be4` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:224
- `rd3d::CLowPolyData::Add` · `0x1451ec240` · `0x141cd9b44` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:225
- `rd3d::CMessageQueue::Resize` · `0x1451e3a90` · `0x141c364a0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:226
- `rd3d::CMiscRenderer::UpdateDecalOutlines` · `0x1451fe008` · `0x141d92cd5`, `0x141d92ecd` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:227
- `rd3d::COutputWindow::Create` · `0x1451f6380` · `0x141d0d789`, `0x141d0d941` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:228
- `rd3d::CParticleRenderer::FillParticleStructuredBuffers` · `0x1451ff040` · `0x141d98a71`, `0x141d9926f`, `0x141d99568` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:229
- `rd3d::CParticleRenderer::GetParticlePerConfigBuffer` · `0x1451fee60` · `0x141d98052` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:230
- `rd3d::CParticleRenderer::GetParticlePerConfigDataBuffer` · `0x1451fed68` · `0x141d97d12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:231
- `rd3d::CParticleRenderer::GetParticlePerDrawCallBuffer` · `0x1451feda0` · `0x141d98392` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:232
- `rd3d::CPermanentGPUDescriptorPool12::AllocateGPUDescriptors` · `0x1451f7318` · `0x141d5bee4`, `0x141d5c703` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:233
- `rd3d::CPhoenixRenderer::BeginBackgroundBlur.` · `0x1451fea75` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:234
- `rd3d::CPhoenixRenderer::BeginBlink.` · `0x1451ffe85` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:235
- `rd3d::CPhoenixRenderer::BeginBlur.` · `0x1451ff295` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:236
- `rd3d::CPhoenixRenderer::BeginColorization.` · `0x1451ffa05` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:237
- `rd3d::CPhoenixRenderer::BeginDistanceField.` · `0x1451fe905` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:238
- `rd3d::CPhoenixRenderer::BeginDropShadow.` · `0x1451ff385` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:239
- `rd3d::CPhoenixRenderer::BeginGlow.` · `0x1451ff20d` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:240
- `rd3d::CPhoenixRenderer::BeginIslandShading.` · `0x1451ff6c5` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:241
- `rd3d::CPhoenixRenderer::BeginMatrixTransform.` · `0x1451ff5f5` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:242
- `rd3d::CPhoenixRenderer::BeginRendering.` · `0x1451fe62d` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:243
- `rd3d::CPhoenixRenderer::BeginTextureScroll.` · `0x1451ff4e5` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:244
- `rd3d::CPhoenixRenderer::BeginWorldPositioning.` · `0x1451ff415` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:245
- `rd3d::CPhoenixRenderer::EndBackgroundBlur.` · `0x1451ff815` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:246
- `rd3d::CPhoenixRenderer::EndBlink.` · `0x1451ffe4d` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:247
- `rd3d::CPhoenixRenderer::EndBlur.` · `0x1451ff245` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:248
- `rd3d::CPhoenixRenderer::EndColorization.` · `0x1451ff175` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:249
- `rd3d::CPhoenixRenderer::EndDistanceField.` · `0x1451fe9a5` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:250
- `rd3d::CPhoenixRenderer::EndDropShadow.` · `0x1451ff45d` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:251
- `rd3d::CPhoenixRenderer::EndGlow.` · `0x1451ff3c5` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:252
- `rd3d::CPhoenixRenderer::EndIslandShading.` · `0x1451ff67d` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:253
- `rd3d::CPhoenixRenderer::EndMatrixTransform.` · `0x1451ff715` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:254
- `rd3d::CPhoenixRenderer::EndRendering.` · `0x1451fe5ed` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:255
- `rd3d::CPhoenixRenderer::EndTextureScroll.` · `0x1451ff63d` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:256
- `rd3d::CPhoenixRenderer::EndWorldPositioning.` · `0x1451ff535` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:257
- `rd3d::CPhoenixRenderer::RenderGeometry.` · `0x1451fe5ad` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:258
- `rd3d::CPhoenixRenderer::RenderSprites.` · `0x1451ff7cd` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:259
- `rd3d::CPhoenixRenderer::SetAlphaTest.` · `0x1451feaed` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:260
- `rd3d::CPhoenixRenderer::SetBlendMode.` · `0x1451fe6e5` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:261
- `rd3d::CPhoenixRenderer::SetPretransformedMatrix.` · `0x1451fe875` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:262
- `rd3d::CPhoenixRenderer::SetRenderMode.` · `0x1451fe73d` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:263
- `rd3d::CPhoenixRenderer::SetSoftMaskParams.` · `0x1451fe965` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:264
- `rd3d::CPhoenixRenderer::SetTexture.` · `0x1451fe7bd` · (no direct ref) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:265
- `rd3d::CPostSequenceCompiler::GetGlobalTexture` · `0x14520f568` · `0x141eeb09d`, `0x141eeb28c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:266
- `rd3d::CPostSequenceCompiler::MarkError` · `0x14520f5c8` · `0x141eedfa9` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:267
- `rd3d::CPostSequenceCompiler::ParseDefinesString` · `0x14520f618` · `0x141eece33`, `0x141eed09a`, `0x141eed209`, `0x141eed37b`, `0x141eed4ed`, `0x141eed83e` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:268
- `rd3d::CPostSequenceLexer::MarkError` · `0x14520f970` · `0x141eef817` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:269
- `rd3d::CPostSequenceParser::MarkError` · `0x1452102f0` · `0x141ef2263`, `0x141ef25cc` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:270
- `rd3d::CRenderEngine::BeginFrame` · `0x1451e4a40` · `0x141c40e15`, `0x141c4126b` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:271
- `rd3d::CRenderEngine::Create` · `0x1451e48b0` · `0x141c3f902`, `0x141c3fafa`, `0x141c40041`, `0x141c401a8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:272
- `rd3d::CRenderEngine::DefineRenderPassIO` · `0x1451e3d70` · `0x141c3dc3b` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:273
- `rd3d::CRenderEngine::TestDevice` · `0x1451e4940` · `0x141c40a21` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:274
- `rd3d::CRenderInterface::DumpUGLUTLeaks` · `0x1451e50a0` · `0x141c57509`, `0x141c579e0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:275
- `rd3d::CRenderInterface::ProcessSessionCreate` · `0x1451e5160` · `0x141c6329a` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:276
- `rd3d::CRenderInterface::ProcessSessionCreateEmptyIsland` · `0x1451e52b0` · `0x141c63d1e` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:277
- `rd3d::CRenderInterface::ProcessSessionCreateTerrain` · `0x1451e51f0` · `0x141c6371d` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:278
- `rd3d::CRenderInterface::ProcessSessionDelete` · `0x1451e51a8` · `0x141c634ae` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:279
- `rd3d::CRenderInterface::ProcessSessionDeleteTerrain` · `0x1451e5250` · `0x141c6396f` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:280
- `rd3d::CSession::DoFinalizeLoading` · `0x145201048` · `0x141dbfa14`, `0x141dbff8e` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:281
- `rd3d::CSession::LoadIsland` · `0x1452010a8` · `0x141dbebd2` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:282
- `rd3d::CSession::ProcessResource` · `0x145200fc0` · `0x141dbdf4c`, `0x141dbe207` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:283
- `rd3d::CSessionManager::CreateSession` · `0x14520bd58` · `0x141e96e4c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:284
- `rd3d::CSessionManager::ReleaseSession` · `0x14520beb8` · `0x141e97031`, `0x141e971c2` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:285
- `rd3d::CSessionTerrain::CreateVegetateMask` · `0x145201638` · `0x141dcd8bf` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:286
- `rd3d::CShaderManager12::GetD3DRootSignature` · `0x1451f8f48` · `0x141d5a34c`, `0x141d5a536` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:287
- `rd3d::CShaderManager::InitDirectories` · `0x14520b8c8` · `0x141e9a199`, `0x141e9a5c1`, `0x141e9aba5` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:288
- `rd3d::CStaticResourcePool12::Allocate` · `0x1451f9168` · `0x141d6700e`, `0x141d671cd` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:289
- `rd3d::CStaticResourcePool12::Create` · `0x1451f90d0` · `0x141d66b24`, `0x141d66c8e` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:290
- `rd3d::CStatisticsManager::BenchmarkStopped` · `0x14520c728` · `0x141eb16e2` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:291
- `rd3d::CStreamedTexture::UpdateBaseTextureData` · `0x145201878` · `0x141dd0eaa` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:292
- `rd3d::CStructuredBuffer11::Create` · `0x1451f77f0` · `0x141d342e3`, `0x141d34436`, `0x141d345bf`, `0x141d3474d` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:293
- `rd3d::CTerrainIsland::SerializeBinary` · `0x1452014f8` · `0x141dd791c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:294
- `rd3d::CTexture12::CreateViews` · `0x1451f9258` · `0x141d69273` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:295
- `rd3d::CTransientGPUDescriptorPool12::AllocateGPUDescriptor` · `0x1451f7358` · `0x141d3afa6`, `0x141d3b31b` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:296
- `rd3d::CTransientGPUDescriptorPool12::AllocateGPUDescriptors` · `0x1451f74b0` · `0x141d39a30`, `0x141d39bac`, `0x141d3a585`, `0x141d3a764`, `0x141d5cef0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:297
- `rd3d::CUndiscoveredManager::Create` · `0x14520d350` · `0x141ec2083` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:298
- `rd3d::CVertexBuffer11::Create` · `0x1451f78f8` · `0x141d36de3`, `0x141d36f34` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:299
- `rd3d::CommandQueueFenceHandle12::CommandQueueFenceHandle12` · `0x1451f81d0` · `0x141d6d719` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:300
- `rd3d::IntegrateOrientationTransformer` · `0x1452023c8` · `0x141df3c1a` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:301
- `rd3d::IsRedundantTransformer` · `0x145202310` · `0x141df3507` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:302
- `rd3d::OptimizeCfg` · `0x145202618` · `0x141df59e4`, `0x141df5d05`, `0x141df5e6e`, `0x141df6014` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:303
- `rd3d::OptimizeFileConfig` · `0x145202538` · `0x141df5253` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:304
- `rd3d::OptimizePropContainers` · `0x1452024b8` · `0x141df5499`, `0x141df57fa` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:305
- `rd3d::OptimizeProps` · `0x145202388` · `0x141df4793` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:306
- `rd3d::OptimizeTransformers` · `0x145202448` · `0x141df4ace`, `0x141df4d18` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:307

## 2.E1 Evidence — CRenderEngine (source `anno1800/archive/testings/CRENDERENGINE.md`) / 13. What this proves
- The Python layer exposes `render.benchmark*` and `SessionCameraControl`/`RenderEnableFlagType` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:308

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`)
- Ghidra 12.2, project `ghproj/Anno1800` (272,473 functions), all work done with `-readOnly`. — [LEAD (old doc, unconfirmed; tooling path)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:314
- Raw verbatim decompilations for every function below: `RD3D-DECOMPILED.txt`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:315
- top of the function, e.g. `"rd3d::CRenderEngine::Create"` / — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:316
- `"D:\Projects\Anno7\Source\Components\RenderEngine\Common\RenderEngine.cpp"`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:317
- Everything else is labelled `FUN_xxxxxxxx` plus a role inferred from the code, and the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:318

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 0. Corrections to the earlier notes (evidence-backed)
- `BeginFrame` is the only frame driver · `BeginFrame` `0x141c40ce0` **and** `EndFrame` `0x141c412f0` · `EndFrame` walks the same tables and is called from `0x141c54de8` (`FUN_141c54c40`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:319

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 1. Method inventory
- `0x141c34cd0` · `CEngineSettings::CEngineSettings` · — · `0x141c3f810` (`Create`) · 0x1b8 bytes; writes `"CEngineSettings"`; vptr `0x1451f1968`; quality defaults — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:320
- `0x141c35110` · `CEngineSettings::~CEngineSettings` · 0 · — · clears `DAT_1462bc5e8`, frees 0x1b8 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:321
- `0x141c35170` · `CEngineSettings::LoadDefaultXml` · — · `0x141c3f86x` (`Create`) · loads `data/config/engine/enginesettings/default.xml`, or `extended.xml` when `*(this+0xe5) & 2` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:322
- `0x141c352e0` · `CEngineSettings::ReadXml` · — · `0x141c356d0`→`0x141c35560` · parses `EngineSettings`/`ViewDistance`/`QualityLevel%d`; writes `+0x4c..+0x7c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:323
- `0x141c35560` · `CEngineSettings::LoadFromXmlDocument` · 6 · (virtual) · validates the XML doc, opens `EngineSettings`, calls `ReadXml` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:324
- `0x141c356d0` · `CEngineSettings::Apply` · 11 · (virtual) · calls own vtable `+0x30`, then `FUN_141c42600(engine, this+8, -3)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:325
- `0x141c35770` · `CEngineSettings::SetQualityBlock` · — · `0x141c42600` · clamps 13 quality ints, sets dirty bits in `+0x1b0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:326
- `0x141c376e0` · `CRenderEngine::CRenderEngine` · — · `0x141c43a56`, `0x141c43a87` · 0x410 bytes, vptr `0x1451f18c0`, zeroes all 40+26 slots, creates `CTempAllocatorInternal` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:327
- `0x141c37ab0` · `CRenderEngine::~CRenderEngine` (body) · — · `0x141c37a7f`, `0x141d1d047`, `0x141d37707` · frees vectors at `+0x318`, `+0x330`, `+0x348`, `+0x360` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:328
- `0x141c43a10` · `CRenderInterface::CreateEngine` · — · `0x1400e2518` (`FUN_1400e2320`) · allocates 0x410, chooses backend vtable from `*param_3`, calls `Create`; then builds render-target containers — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:329
- `0x141c43ba0` · `CRenderInterface::ReleaseEngine` · — · `0x141c43a10` · releases the interface's 8 vectors + engine — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:330
- `0x141c402e0` · `CRenderEngine::CopySettings` · — · `Create` · copies the 0x58-byte settings block from `param_2` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:331
- `0x141c40500` · `CRenderEngine::ReleaseAll` · — · `Create`, dtor · releases managers/renderers/sessions — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:332
- `0x141c40930` · `CRenderEngine::TestDevice` · — · `0x141c40d17` (`BeginFrame`) · device test, retry loop with `Sleep(1000)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:333
- `0x141c40b60` · `CRenderEngine::EssentialsLoaded` · — · `TestDevice` · polls 26 renderers `+0x28`, 40 managers `+0x30`, sessions `+0x18`/`+0x20` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:334
- `0x141c40ce0` · `CRenderEngine::BeginFrame` · — · `0x141c5c9e3` (`FUN_141c5c930`), `0x141c618de` (`FUN_141c612b0`) · frame start — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:335
- `0x141c3dcd0` · `CRenderEngine::ApplyRenderScale` · — · `FUN_141c398e0` · scales two ints by the dynamic-resolution factor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:336
- `0x141c3dd70` · `CRenderEngine::CreateManager` (generic) · — · `0x141d1d416`, `0x141d37db7` · 40-case switch — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:337
- `0x141c37c30` · `CRenderEngine::CreatePassRenderers` · — · `0x141c3fe71` (`Create`) · pass id → pass-renderer object — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:338
- `0x141c389b0` · `CRenderEngine::RegisterPasses` · — · `0x141c3fe79` (`Create`) · the whole pass graph, 70 registrations — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:339
- `0x141c398e0` · `CRenderEngine::DefineAllRenderPassIO` · — · `0x141c3fed7` (`Create`) · ~150 `DefineRenderPassIO` calls — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:340
- `0x141c41ad0` · `CRenderEngine::CreatePassRendererEx` · — · `0x141c37c30` · creates pass renderers 1 and 3 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:341
- `0x141c38930` · `CRenderEngine::BindRenderTargets` · — · `0x141c37c30` · links pass renderer `+0x18[i]` to another pass renderer's `+0x18[j]`, appends to `+0x188` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:342
- `0x141c42170` · `CRenderEngine::ExecutePassList` · 2 · (virtual) · iterates a pass object's 0x20-byte records — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:343
- `0x141c423d0` · `CRenderEngine::ExecutePass` · — · `0x141c420e3` · same for one pass — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:344
- `0x141c42600` · `CRenderEngine::ApplySettings` · — · `0x141c3f9f7`, `0x141c3fa0b`, `0x141c35749`, `0x1400e87ae` · settings → device + manager notification — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:345
- `0x141c42b00` · `CRenderEngine::ResetPassTargets` (decompiled: clears `pass+0x90=pass+0x88`, `pass+0xc8=pass+0xc0`, then builds resource-dependency descriptors for the ids in `+0x360`) · — · `0x141c412f0` · **not** a "pass-less path" — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:346
- `0x141c42960` · `CRenderEngine::EndFrameGpuMarkers` · — · `0x141c412f0` · Aftermath/GPU marker flush — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:347

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 2. `CRenderEngine` object layout (0x410 bytes)
- `+0x008` · `std::string` · engine/allocator name (ctor `FUN_1400dce70`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:348
- `+0x0f0 .. +0x22f` · `void*[40]` · **managers**, index = manager id 0..0x27 (`CreateManager`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:349
- `+0x230 .. +0x2ff` · `void*[26]` · **renderers**, index = renderer id 0..0x19 (`CreateRenderer`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:350
- `+0x318/0x320/0x328` · `std::vector<void*>` · per-pass record lists, index = pass id (each entry → `std::vector<PassRecord>`, stride 0x20) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:351
- `+0x330/0x338/0x340` · `std::vector<void*>` · 6 **sessions** (`Create` slot `+0x40` called 6 times) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:352
- `+0x348/0x350/0x358` · `std::vector<void*>` · **pass renderers**, index = pass id 0..0x12 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:353
- `+0x360/0x368/0x370` · `std::vector<int>` · ids of pass renderers that were created — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:354
- `+0x390` · `bool` · deferred GPU marker pending — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:355
- `+0x3b0/0x3b8/0x3bc` ·  · marker name size / x / y — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:356
- `+0x3ec` · `int` · frame counter — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:357

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 3. `CRenderEngine::Create` — `0x141c3f7b0`
- `FUN_14004ee50(&uStack_48);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:358
- Error codes returned: `0x44e` manager-not-ready (line 0x4d9), `0x44f` manager-not-ready — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:359
- (line 0x525), `0x450` renderer-not-ready (line 0x54d), `0x451` session init failed. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:360

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 4. `CRenderEngine::TestDevice` — `0x141c40930`
- Log tag: `"rd3d::CRenderEngine::TestDevice"` (`RenderEngine.cpp`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:361

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 7. `CRenderEngine::EndFrame` — `0x141c412f0`
- 5. If `+0x3c0` (Aftermath) and no explicit pass → `FUN_141d0c390()`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:362
- 7. For each created pass id in `+0x360`: `passRenderer->vtable+0x18(passRenderer)` when its — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:363
- 8. If `(+0x300 & 1) == 0` → `(**…(TLS+0x1560)+0x30)+0x38)()` (UI/Phoenix flush), else — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:364
- 13. If Aftermath and `FUN_141d0bf80()` → `FUN_141c42960`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:365
- frame-time bookkeeping (`+0x3f0`, statistics at `DAT_1462bc818 + 0x36510/0x6e208`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:366
- 16. Reset every pass renderer's `+0xd` flag and its `+0x18..0x38` sub-objects' bit0. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:367

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / `CRenderEngine::RegisterPasses` — `0x141c389b0` (the pass graph)
- 0x0b · Z pre-pass (`Terrain/Streets/Decals/CutOut/Model/Props`) · 6 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:368

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 9. Renderer table — the 26 renderers at `+0x230`
- > * **`CPhoenixRenderer` is renderer 0x11 with vtable `0x1451fc4f0`**, proven by content: slot 2 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:369
- >   `./Logs/PhoenixRendererDumps/PHOENIXDUMP`, and its dtor is `operator delete(this, 0x440)`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:370
- 0x01 · 0x1e0 · `0x1451fc358` · `0x141da4cb0` · terrain renderer · `Terrain (Z Pre-Pass)`, `Terrain Shadow`, `Terrain Reflection`, `Terrain` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:371
- 0x03 · 0x68 · `0x1451fc400` · inline · street renderer · `Streets (Z Pre-Pass)`, `Streets` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:372
- 0x04 · 0xa8 · `0x1451fcc90` · inline · decal renderer · `Decals (Z Pre-Pass)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:373
- 0x07 · 0x38 · `0x1451fbd88` · inline · SSAO · `SSAO` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:374
- 0x0a · 0x1a88 · `0x1451fcae8` · `0x141d95f80` · **CParticleRenderer** · `Wave Particles`, `Early Particles`, `Particles After Transparent`, `Particle Reflection` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:375
- 0x0b · 0x140 · `0x1451fbe50` · inline · sky · `Sky (after opaque)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:376
- 0x0d · 0x30 · `0x1451fca20` · inline · ImGui · `ImGui` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:377
- 0x0e · 0x178 · `0x1451fc890` · inline · light volumes / lens flare · `Transparent Light Volumes`, `Light Lens-Flares`, `Copy SSR Source Targets` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:378
- 0x11 · 0x440 · `0x1451fc4f0` · `0x141d99810` · Phoenix / UI · `Phoenix` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:379
- 0x12 · 0x80 · `0x1451fc6d8` · inline · physics · `Physics Shadow`, `Physics`, `Transparent Physics` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:380
- 0x13 · 0xf8 · `0x1451fd1d8` · inline · borderline · `BorderLine` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:381
- 0x14 · 0x200 · `0x1451fc7c8` · `0x141d90530` · arrows / misc · `Opaque Arrows (e.g. under-water)`, `Misc (Arrows etc.)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:382
- 0x15 · 0xa0 · `0x1451fd010` · inline · environment / cloud · `Transparent Environment`, `CloudLayer, Rain & Snow etc.` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:383
- 0x16 · 0xe8 · `0x1451fc290` · inline · underwater · `Underwater` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:384
- 0x17 · 0x40b0 · `0x1451fc1a0` · inline · undiscovered · `Undiscovered` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:385
- reference (`0x141d92cd5`) lies inside `FUN_141d92a40`, which belongs to the class whose ctor is — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:386
- refs `0x141d8790d`/`0x141d87a90` lie in `FUN_141d87840`, class ctor `0x141d887f0` (renderer 0x0f). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:387

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 10. Pass-renderer table — the objects at `+0x348` (indexed by pass id)
- `0x141c38930(engine, passA, idxA, _, idxB)` links `passRenderer[passA]->+0x18[idxA]` to — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:388
- `passRenderer[0x12]->+0x18[idxB]` by pushing the pointer into `passRenderer[passA]->+0x188` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:389

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 11. Manager table — the 40 managers at `+0xf0`
- 0x00 · 0xb8 · `0x141e52e50`, vtable `0x1451f4990` · variant-0/1 override — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:390
- 0x01 · 0x6e2d8 · `0x141eb06c0` · largest manager — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:391
- 0x02 · 0xf8 · `0x141d2c000` · override — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:392
- 0x04 · 0x290 · `0x141e97670`, vtable `0x1451f4648` · override — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:393
- 0x05 · 0xc0 · `0x141e7a360`, vtable `0x1451f4730` · override — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:394
- 0x06 · 0x360 · `0x141e663e0`, vtable `0x1451f48e8` · override — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:395
- 0x09 · 0x4e38 · `0x141e957a0` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:396
- 0x0a · 0xae0 · vtable `0x145208698` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:397
- 0x0b · 0x60 · vtable `0x1452076a0` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:398
- 0x0c · 0x118 · `0x141e7f150` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:399
- 0x0d · 0x120 · `0x141e7d1f0` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:400
- 0x10 · 0x1e8 · `0x141e52010` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:401
- 0x11 · 0x210 · `0x141e69390` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:402
- 0x12 · 0x78 · vtable `0x1452080b8` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:403
- 0x13 · 0x4600 · `0x141e53930` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:404
- 0x15 · 0x80 · vtable `0x145208750` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:405
- 0x16 · 0x38 · vtable `0x145206ea8` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:406
- 0x17 · 0x400 · `0x141e873e0` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:407
- 0x18 · 0x68 · vtable `0x145206f40` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:408
- 0x1a · 0x10 · vtable `0x145206c48` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:409
- 0x1b · 0x4688 · `0x141ec2320` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:410
- 0x1e · 0xd0 · `0x141e4cef0` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:411
- 0x1f · 0x48 · vtable `0x145207738` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:412
- 0x22 · 0x48 · vtable `0x145206730` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:413
- 0x23 · 0x228 · `0x141e70160` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:414
- 0x24 · 0x88 · vtable `0x1452081e8` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:415
- 0x26 · 0x188 · `0x141e75b40`, vtable `0x1451f4830` · override — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:416
- 0x27 · 0x228 · `0x141e76ab0` · — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:417
- `+0x08` · `IsReady()` (BeginFrame/EndFrame gate) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:418
- `+0x10` · `EssentialsLoaded()` (Create check) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:419
- `+0x18` · `PostInitReady()` (Create check #2) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:420
- `+0x38` · `Init()` (called once after creation) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:421

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / 13. NOT FOUND
- `rd3d::CPhoenixRenderer` code · All 33 `rd3d::CPhoenixRenderer::*` strings at `0x1451fe5ad..0x1451ffe85` have **no RIP-relative reference** in executable memory (`AsciiFind` reports `(no direct ref)`); the class is therefore either dead-stripped or reached only through a vtable built from data. Renderer 0x11 is the best candidate (`Phoenix` pass binds renderer 0x11) but the vtable `0x1451fc4f0` cannot be tied to the name. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:422
- `+0x300..+0x318` gap · The ctor only zeroes `+0x304` and `+0x310` there; no code reads `+0x308`/`+0x30c` in the recovered functions. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:423
- `CRenderEngine` vtable slot 3 and 4 semantics · Slot 3 is a CFG placeholder, slot 4 is a shared trivial stub (`AK::WriteBytesCount::Bytes`); no caller was found for either. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:424

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c34cd0```
- `FUN_14004f460(puVar1,"CEngineSettings",0xf);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:425
- `*(undefined4 *)((longlong)param_1 + 0x14c) = 0x3d4ccccd;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:426
- `if (4 < uVar5) goto LAB_141c35024;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:427
- `FUN_141cfd7d0(plVar8,5);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:428
- `lVar6 = thunk_FUN_14f92d040(uVar5,param_1[0x34],5 - uVar5);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:429
- `thunk_FUN_14f8db090();` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:430
- `thunk_FUN_14f8dcd00();` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:431

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c352e0```
- `FUN_14008b120(param_2,puVar5);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:432
- `FUN_141c72190(lVar11,param_2);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:433
- `FUN_14008b280(param_2,puVar5);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:434
- `FUN_141cf6a00(param_2,0,lVar11);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:435
- `FUN_14004f180(auStack_80);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:436

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c35560```
- `FUN_140074790(&ppuStack_1e8);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:437
- `FUN_14008a4e0(auStack_148);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:438
- `FUN_14008f460(auStack_70,&ppuStack_1e8);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:439
- `FUN_14008a6d0(auStack_148);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:440
- `FUN_14007f3e0();` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:441

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c37c30```
- `if (*piVar4 == 0xe) goto LAB_141c37ced;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:442
- `if (*piVar4 == 0xb) goto LAB_141c37d98;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:443
- `if (*piVar4 == 0xd) goto LAB_141c37e45;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:444
- `if (*piVar4 == 9) goto LAB_141c37ef5;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:445
- `if (*piVar4 == 10) goto LAB_141c37fa5;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:446
- `if (*piVar4 == 0x12) goto LAB_141c38058;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:447
- `if (*piVar4 == 4) goto LAB_141c380ff;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:448
- `if (*piVar4 == 5) goto LAB_141c381a4;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:449
- `if (*piVar4 == 6) goto LAB_141c3824f;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:450
- `if (*piVar4 == 7) goto LAB_141c382f4;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:451
- `if (*piVar4 == 8) goto LAB_141c383e7;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:452
- `if (*piVar4 == 0x10) goto LAB_141c38542;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:453

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c3dd70```
- `DAT_1462bc770 = puVar6;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:454
- `DAT_1462bc7b8 = puVar6;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:455
- `DAT_1462bc730 = puVar6;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:456
- `DAT_1462bc720 = puVar6;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:457
- `DAT_1462bc760 = puVar6;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:458
- `DAT_1462bc7a0 = puVar6;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:459
- `DAT_1462bc6f8 = puVar6;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:460
- `DAT_1462bc7d8 = puVar6;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:461

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c3d9f0```
- `if (uVar7 < (ulonglong)(lVar2 - lVar3 >> 3)) goto LAB_141c3dab7;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:462
- `FUN_140f1e8c0(plVar1,uVar6);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:463
- `FUN_141cf4d80(lVar3,puVar4,&bStack_38);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:464

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c3e920```
- `DAT_1462bc660 = puVar3;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:465
- `DAT_1462bc6c8 = puVar3;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:466
- `DAT_1462bc630 = puVar3;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:467
- `DAT_1462bc6a0 = puVar3;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:468
- `DAT_1462bc678 = puVar3;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:469
- `DAT_1462bc6b8 = puVar3;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:470
- `DAT_1462bc648 = puVar3;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:471
- `DAT_1462bc640 = puVar3;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:472
- `DAT_1462bc6d8 = puVar3;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:473

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c412f0```
- `FUN_1443d62dc();` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:474
- `iVar14 = (*DAT_144ec9420)(&lStackX_10);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:475
- `uVar20 = (ulonglong)(lVar21 * 1000000) / *(ulonglong *)(lVar25 + 0x10);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:476
- `lVar21 = SUB168(ZEXT816(0x624dd2f1a9fbe77) * auVar10,8);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:477
- `*(int *)(lVar25 + 0x6e20c) = *(int *)(lVar25 + 0x6e20c) + 1;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:478
- `FUN_140708a70(lVar25 + 0x6e210);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:479
- `if (100 < *(ulonglong *)(lVar25 + 0x6e230)) {` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:480
- `*(undefined8 *)(lVar25 + 0x6e228) = 0;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:481
- `lVar21 = *(longlong *)(lVar25 + 0x6e2d0);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:482
- `FUN_141f1d580(lVar21,puVar7,&uStackX_18,puVar2,(ulonglong *)(lVar25 + 0x36508));` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:483
- `plVar16 = DAT_1462d7738;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:484
- `if (((*DAT_1462d7738 == 0) \|\| (iVar14 = (*DAT_144ec95d8)(), iVar14 == 0)) && (*plVar16 != 0)) {` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:485
- `FUN_1443e9800(*puVar23);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:486

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c42170```
- `FUN_140138760();` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:487

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c43a10```
- `FUN_141fa5380(puVar1);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:488

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c42600```
- `thunk_FUN_14f92e160(iVar9,&lStack_78);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:489

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141d1d0b0```
- `DAT_1462bc610 = puVar4;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:490
- `DAT_1462bc628 = puVar4;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:491
- `DAT_1462bc620 = puVar4;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:492

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c376e0```
- `(*DAT_144ec95c0)(lVar2);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:493

## 2.E2 Evidence — engine render map (create / begin / end frame, slots) (source `anno1800/reference/testings/RD3D-RENDER-MAP.md`) / ```141c37ab0```
- `(*DAT_144ec95c8)();` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:494

## 3. Device layer, swapchain, present (digest; detail §3.E1 DEVICE12, §3.E2 SESSION, §11.E3, §3.E3)
- `CDevice3D12` vtable `0x1451f3b70` (0x330 B), `CDevice3D11` `0x1451f5210` (0x300 B), base `CDevice3D` `0x1451ec6a0`. Feature level 12_0 (log). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:498
- Device singleton `[0x1462bc820]`. `Present 0x141d453d0` (slot 6): swapchain `[device+0x258]`, `IDXGISwapChain::Present` slot 8, interval — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:499
- `[[0x1462bc5e8]+0x70]`, flags 0 — the only Present in the image; **no frame-latency path** (no `IDXGISwapChain2/3` GUID, no waitable, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:500
- no `Present1`, no sleep). **CONFIRMED** (`141d453e6..141d4542c`). — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:501
- RE-CHECKED 2026-12-27 in the installed Anno1800.exe with `anno_research.exe 1800 code 0x141d453d0` (176 bytes, used once, in the table at `0x1451f3ba0`): **PROVEN** for the Direct3D 12 device. `0x141d453fc | 45 33 C0 | xor r8d,r8d` (flags 0); `0x141d4541e | 4C 8B 48 40 | mov r9,[rax+40h]` (slot 8 of the swap chain, `Present`); `0x141d45422 | 48 8B 05 BF 71 57 04 | mov rax,[1462BC5E8h]` and `0x141d45429 | 8B 50 70 | mov edx,[rax+70h]` (the interval); `0x141d4542c | 41 FF D1 | call r9`. Rule: one call a picture, `Present([[0x1462bc5e8]+0x70], 0)`; nothing in the function waits or sleeps. Before it `[device+0x74] = ([device+0x74] + 1) % [device+0x70]`, and `+0x324`, `+0x328` flip between 0 and 1. Left over: who writes `+0x70` of that structure (lead: the VSYNC level of the settings, it would stand before Object `+0x74`), the call of the Direct3D 11 device, `[device+0xb8].vt14` after it (twice, with `+0x268` and `+0x288`), the swap chain's description: job 58 of `docs/shared/plans/engine-work-plan.md`. Our program does not hand its pictures over this way: `rust/app/src/pace/` is a rule of its own (`docs/shared/fixes/performance.md`, "TEARING").
- Swapchain `SetupSwapChain 0x141d461d0`: size `window+0x64/+0x68`, format `formatTable[dev+0x10]` (`0x1451f5920`), SampleDesc {1,0}, Usage — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:502
- `0x20`, BufferCount 2, Scaling 0, SwapEffect 4 `FLIP_DISCARD`, AlphaMode 3, Flags 2 `ALLOW_MODE_SWITCH`; `MakeWindowAssociation(hwnd, 7)`; — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:503
- resize `ResizeBuffers(2, …)` + both `CFrameBuffer12`. Window styles `0x00CF0000` / `0x00CA0000` / `0x80080000`; `COutputWindow::Create — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:504
- 0x141d0d6b0` (`RegisterClassExW 0x141d0dcb8`, `CreateWindowExW 0x141d0dbce`), no DPI API. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:505
- Frame loop: `PostBeginFrame 0x141c57c90` → `ExecuteBeginFrame 0x141c5c930` → `BeginFrame`; `ProcessEndFrame 0x141c54c40` → `EndFrame` → — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:506
- Present at `0x141c41752`. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:507
- Viewer parity (2026-11-07) already matches buffers/effect/scaling/alpha/flags/association/`Present(vsync?1:0)`; do not add a latency — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:508
- waitable, `DO_NOT_WAIT` or sleep. Viewer rounds 1-9: §11.E3. D3D12 rules digest: §3.E3. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:509

### Job 58 (2026-12-27): hand-over of a finished picture to the screen (PROVEN, installed `Anno1800.exe`)

- **(a) D3D11 Present is the same call.** `CDevice3D11::Present 0x141d21980` (vtable `0x1451f5210` slot 6,
  entry `0x1451f5240`; swap chain `[device+0x2a8]` vs D3D12 `[device+0x258]`):
  `0x141d219be xor r8d,r8d` (flags 0); `0x141d219c7 mov r9,[rdx+0x40]` (slot 8 `Present`);
  `0x141d219cb mov rdx,[1462BC5E8h]; 0x141d219d2 mov edx,[rdx+70h]` (sync interval); `0x141d219d5 call r9`.
  Same as D3D12 `0x141d453d0`: **[`[[0x1462bc5e8]+0x70]`, `0`]**, i.e. `Present(vsyncLevel, 0)`. (The lead
  `0x141d228fd` is in `CDevice3D11::SetupSwapChain 0x141d22760`'s error-log block, not Present.)
- **(b) Who writes `[[0x1462bc5e8]+0x70]`.** `[0x1462bc5e8]` is `rd3d::CEngineSettings*` (ctor `0x141c34cd0`).
  Constructor writes the sentinel `0x7fffffff` at `0x141c34db0 C7 47 70 FF FF FF 7F`. Runtime writer:
  `0x141c35770` at `0x141c35985 89 4B 70 mov [rbx+70h],ecx`, with `ecx = min(1,[arg2+0x30])` (clamped
  `0x141c358c6..cd`; slot 9 = VSYNC). Called by `0x141c42600` at `0x141c4263f` from host tick `0x1400e8640`
  at `0x1400e87ae`. So `+0x70` is the **VSync level 0 or 1** of the settings. Option: asset 500513
  `GraphicSettings` toggle `[Options VSync]`; exe option table `0x145f046a0` index 9 "VSYNC" (`0x1451e9110`),
  max 1; slot `+0x4c+4*9 = +0x70`; shipped UltraHigh preset VSYNC=1; the sentinel stands until first apply.
- **(c) Swap chain description `SetupSwapChain 0x141d461d0`.** Fills `DXGI_SWAP_CHAIN_DESC1` at `device+0x210`
  and `DXGI_SWAP_CHAIN_FULLSCREEN_DESC` at `device+0x240`:
  Width `+0x210=[dev+0x18]`; Height `+0x214=[dev+0x1c]`; Format `+0x218=dword[0x1451f5920+[dev+0x10]*4]`
  (index 6=`0x1c` R8G8B8A8_UNORM; 9=`0x57` B8G8R8A8_UNORM); Stereo `+0x21c=0`; SampleDesc `{Count +0x220=1,
  Quality +0x224=0}` (`mov qword [rbx+220h],1`); BufferUsage `+0x228=0x20` RENDER_TARGET_OUTPUT; BufferCount
  `+0x22c=2`; Scaling `+0x230=0` STRETCH (`mov qword [rbx+22Ch],2` = BufferCount 2 + Scaling 0); SwapEffect
  `+0x234=4` FLIP_DISCARD; AlphaMode `+0x238=3` IGNORE; Flags `+0x23c=2` ALLOW_MODE_SWITCH. Fullscreen desc:
  RefreshRate `{+0x240=[dev+0x20], +0x244=1}`, ScanlineOrdering `+0x248=0`, Scaling `+0x24c=0`, Windowed
  `+0x250=1` then `0x141d464e4..0x141d46501` sets `Windowed = (win+0x6c & 0x10002) != 0x10002`
  (`setne dil; mov [rbx+250h],edi`). Calls `IDXGIFactory2::CreateSwapChainForHwnd` via `[factory+0x78]` at
  `0x141d4631c`; `MakeWindowAssociation(hwnd, 7)` at `0x141d464dd`; exclusive full screen only (mask==0x10002
  and `[win+8] != [win+0x18]`) calls `SetFullscreenState(1,0)` at `0x141d46526` (`call [rax+0x50]`). Borderless
  (`0x10004`) and windowed keep `Windowed=1` and do not call `SetFullscreenState`; DESC1 fields are identical
  in all three. D3D11 mirror `0x141d22760` has the same mask test (`0x141d22a59..6f`) and conditional
  `SetFullscreenState` (`0x141d22a98`).
- **(d) Nothing sleeps or waits between end of drawing and Present; no frame limiter.** Chain: host tick
  `0x1400e8640` → `ProcessEndFrame 0x141c54c40` (`E8 6B C2 B6 01` at `0x1400e89d0`) → `EndFrame 0x141c412f0`
  (`E8 03 C5 FE FF` at `0x141c54de8`) → device slot 6 Present `0x141c41752 FF 50 30`. Just before Present,
  `0x141c41728 FF 50 50 call [rax+0x50]` = device slot 10 `0x14004ee00`, bytes `C2 00 00` (`ret 0`) for both
  D3D11 and D3D12: a no-op. D3D12 Present `0x141d453d0` has no timer/sleep. D3D11 Present reads monotonic
  clocks before (`0x141fc9370`/`0x141fc9320`: ms×1000 or QPC×1e6/freq) and after (`0x141eb3d00`, delta
  accumulated at `[0x1462bc818]+0x36508/+0x6e200/+0x6e204`) for statistics only; EndFrame after Present also
  only records timings. Pacing is `Present(syncInterval, 0)` alone.
- **(e) The two calls after Present on `[device+0xb8]`.** `+0xb8` is `IDXGIAdapter3*`, obtained in
  `CreateDevice 0x141d45e50`: `0x141d45f07 lea rdx,[0x1451f38a8]` (`IID_IDXGIAdapter3`), `0x141d45f0e call [r9]`
  QueryInterface into `+0xb8`. Slot 14 (offset 0x70) is `QueryVideoMemoryInfo(NodeIndex, SegmentGroup, info*)`:
  `0x141d45457 FF 50 70 call [rax+70h]` with `rdx=0, r8d=0` (LOCAL), `r9=&device+0x268`; then
  `0x141d45476 48 FF 60 70 jmp [rax+70h]` with `rdx=0, r8d=1` (NON_LOCAL), `r9=&device+0x288`. Each fills a
  0x20-byte `{Budget, CurrentUsage, AvailableForReservation, CurrentReservation}` block for the memory-info
  dump; neither waits. D3D11 Present has no such calls (uses `0x141eb3d00` statistics).

### Job 59 (2026-12-27): the time of a frame (1800, PROVEN in installed exe)

Game clock = object `clock = q[0x1462bc248]` (class `rdgs::CGameClock`; ctor `0x140723de0`, called at
`0x1400e150e`; reset `0x140724940`, tick `0x1407241d0`/`0x140724510`; `ANNO1800-JOB-SYSTEM-MAP.md`).
Ctor `0x140723de0` clears `+0x40/+0x48/+0x50/+0x58/+0x60/+0x78` and sets `f[+0x88] = 1.0f`
(`0x140723eb0 c7 83 88 00 00 00 00 00 80 3f`) and `f[+0x8c] = 1.0f` (`0x140723eba`). Reset `0x140724940`:
`q[+0x78] = arg3`, `q[+0x60] = arg3`, `q[+0x98] = arg3`, `q[+0x48] = q[+0x50] = 0`, `i[+0x70] = 0`,
`i[+0x88] = 0x3F800000` (`0x140724948..978`).

- **(a) Where the loop takes the time, and where the step lands.** In the gameplay-tick driver
  `0x1400e4940` (`clock = q[0x1462bc248]` loaded at `0x1400e4c13`). Real-time path (`i[clock+0x90] == 0`):
  at `0x1400e4c88..8c` it calls `0x141f7a6e0(clock+8)`; `0x141f7a6e0` calls **`QueryPerformanceCounter`**
  (import thunk `[0x144ec9420]`, IAT `0x5e512ae`; raw `0x141f7a6ee FF 15 ...`) and returns seconds as
  double = ticks / `q[(clock+8)+0x18]` = `q[clock+0x20]` (frequency) (`0x141f7a725..73f`). If
  `b[clock+0x18] != 0`, `d[clock+0x10]` is used instead (`0x1400e4c7b..86`). Then
  `0x1400e4c91..cae`: `t6 = int((now_s - d[clock+8]) * 1000)` (ms timestamp since `d[clock+8]`; constant
  `1000.0` at `0x14550dbf8`), `t7 = t6 - q[clock+0x40]`,
  **`q[clock+0x58] = t7`** (raw frame delta, ms; `0x1400e4caa`), `q[clock+0x40] = t6` (`0x1400e4cae`).
  If `i[clock+0x90] != 0`: `q[clock+0x48] = 1000 / i[clock+0x90]` (unsigned div `0x1400e4c64..79`,
  fixed step ms), clock not read and `q[+0x58]` not updated.
- **(b) What is done to the step before the game uses it.**
  - **Game-speed factor:** real-time path only: `q[clock+0x48] = int(float(t7) * f[clock+0x88] *
    f[clock+0x8c])` (`cvtsi2ss`/`mulss` at `0x1400e4cb5..cc2`, `cvttss2si` `0x1400e4cca`, store
    `0x1400e4ccf`). `f[+0x88]` = game speed: `0x140756f20` and `0x1407579b0` (CPauseManager update,
    called from `0x140756c00` = `CPauseManager::UpdateGameSpeed` at `0x1400e4fce`) write
    `f[q[0x1462bc248]+0x88]` from the speed table `0x145e64ed8` = {0.5, 1, 2, 5} floats, clamped to
    **0.1f .. 5.0f** (lower constant `[0x14550d580] = cd cc cc 3d`, upper `[0x14550dc14] = 00 00 a0 40`;
    clamps `0x14075704d/62`, `0x140757aab/cb`; stores `0x140756ff4`, `0x140757052/067/08e`,
    `0x140757a51..b65`). `f[+0x8c]` = second float factor, default 1.0f; **no writer found** in the
    loop/clock/CPauseManager code → writer **UNKNOWN**. Both multiply `float(t7)`; no other use in the loop.
    **Confirmed/corrected 2026-12-28 (job 102, raw `code`):** scaling/gate/clamp/ctor 1.0 confirmed; **correction:** the table is **6 floats from `0x145e64ed0`** = `{0.25, 0.25, 0.5, 1.0, 2.0, 5.0}` (not 4 from `ed8`), and `0x145e64ed8` (`SlowdownSpeed` default 0.5) is overwritten in the clock ctor `0x140723de0` from asset 140416 `GameSpeedFeature` field `+0x2c`; states 0/1 play/plain (1.0), 2 pause, 3 fast (2.0), 4 faster (5.0), 5 slow (SlowdownSpeed); extra direct script writer `0x140724860` via `0x1416b2700` (table all 6 entries). Additional detail and formulas in "The step of the day" → Job 102 (a). Also `0x14072470a` (not `0x140724705`) is `add qword [rsi+78h],64h`.
  - `TryToStep 0x1407241d0` gate `0x140724429`: `q[+0x78] + 100 <= q[+0x60] + q[+0x48]` (tick only if
    due, else `b[+0x84] = 1`); on tick `0x140724510` does `q[+0x78] += 100` (`0x140724705` — **WRONG address, 2026-12-30 (job 232):** it is `0x14072470a 48 83 46 78 64 add qword ptr [rsi+78h],64h`) and
    `i[+0x80]++` — at most one tick per pass, no catch-up.
  - **Used step `q[clock+0x50]`** (`0x1400e51c4..51f5`): if `i[clock+0x90] != 0` then
    `v = q[clock+0x48]` and the clamp is skipped (`0x1400e51cf jne 0x1400e51ee`). Else
    - min: `q[clock+0x48] < 0` → `0` (`0x1400e51e0..e5`, `rsi = 0`);
    - max: `cap = q[clock+0x78] - q[clock+0x60] + 100` (`sub q[clock+0x60]`, `add 64h` = 100 at
      `0x1400e51d1..d9`); `q[clock+0x48] > cap` → `cap` (`cmp/cmovg` `0x1400e51e7..ea`);
    - `q[clock+0x50] = v` (`0x1400e51ee`), `q[clock+0x60] += v` (`0x1400e51f5`), `i[clock+0x70]++`
      (`0x1400e51f9`). `q[+0x60]` = accumulated step, `q[+0x78]` = target/limit time set at start
      (`0x140724958`): the cap lets the step reach the target plus at most 100 ms (one extra tick).
  - **Ring / mean:** `i[clock+0xa0 + i[clock+0xc8]*4] = v` (32-bit entry) at `0x1400e5203`;
    index `i[clock+0xc8] = (idx+1 < 10) ? idx+1 : 0` (`cmp ecx,0Ah`/`cmovl` at `0x1400e5214..521a`):
    a ring of the last **10** used steps. Who reads the ring (HUD/statistics) is outside this job.
  - So: frame delta (ms) × game speed, clamped to [0, accumulated-limit+100 ms], stored as used step; no
    smallest-step floor (only 0); fixed step = 1000/i[+0x90] when that field is nonzero.
  - The other clock reads in the frame path are statistics only: `0x1400e83b0` (window job) calls
    `0x141f7a6e0(clock+8)` at `0x1400e8418` and computes its own `q[arg1+0x28] =
    -i[arg1+0x30] - int((now - d[clock+8])*-1000)`, added to `q[arg1+0x30]` (`0x1400e8438..3c`);
    EndFrame `0x141c412f0` calls clock `0x141fc9370` (GetTickCount/QPC via `0x141fc9320`, imports
    `0x5e5129e`/`0x5e512ae`) at `0x141c41755` and `0x141c41855/86e`: `t11 = v52 - q[v12+0x3f0]` (µs) →
    `[0x1462bc818]+0x36510`, `/1000` to accumulator `[+0x6e208]` and count `[+0x6e20c]`
    (`0x141c417c9..f3`), then `q[v12+0x3f0] = v52` (`0x141c418e0`); `0x141c44be0` calls it at
    `0x141c44c94` for the HUD clock (`[0x1462d7748]+0x3d0/+0x3d4/+0x3dc`).
- **(c) The camera does not take the loop's `q+0x48`/`q+0x50` step; it takes `q[clock+0x58]`
  (raw delta ms) clamped to 5..100 ms.** Camera tick `0x14030b830` at `0x14030b8e0`:
  `t4 = (q[q[0x1462bc248]+0x58] > 100 ? 100 : q[+0x58]) < 5 ? 5 : (...)` (short formula; raw `cmp`/`cmov`
  branch `0x14030b8c7..8e0`), passed to `q[arg1+0x18].vt11(arg1+0x18, t4)` at `0x14030b951`; the same
  clamp is recomputed for the second control `q[arg1+0x28].vt2(..., t4)` at `0x14030ba35`. `0x14030b830`
  is called from `0x1408f1250` (SessionCameraManager vtable `0x1450e8ef8` slot 19 `+0x98`) with holder
  `manager+0x38`. `0x14030b8b5 45 8d 66 64` (100), `0x14030b8b9 45 8d 6e 05` (5), `0x14030b8c7` loads
  clock, `0x14030b8ce 48 8b 68 58` reads `+0x58`, `0x14030b8d2 49 3b ec 49 0f 4f ec` min 100,
  `0x14030b8d9 49 3b ed 49 0f 4c ed` max 5. `vt11` call is `0x14030b951 ff 50 58`; the transition
  `q[holder+0x28].vt2` at `0x14030ba35` receives the same clamp divided by `1000.0f`
  (`0x14030ba13..2c`, constant `[0x14550df10] = 1000.0f`). The free/zoom controller `0x1413e2210`
  (vtable `0x145170690` slot 11) uses arg2 as ms (`0x1413e28cd`: `f[v17+0x3c]/1000 * float(arg2)/3`)
  and reads the cached clock `+0x48`-area for a fractional remainder (no QPC). So the camera step = raw
  frame delta in **milliseconds clamped 5..100** (0.005..0.1 s), independent of the game-speed scaling
  and of the 10-step ring. (`ANNO1800-CAMERA-MAP.md` line 153 notes the control divides by 1000 inside
  `vtable+0x10` `0x141fb9fb0`; line 346–348 confirmed.)
- **(e) Does anything wait between two frames when VSYNC is 0? No timed wait on the frame path.**
  The only `Sleep` calls in `0x1400e4940` are:
  1. `0x1400e4aee`: `mov ecx,0Ah; call qword ptr [0x144ec9460]` = **`Sleep(10)`** (IAT `0x5e51352` →
  kernel32 `Sleep`; same IAT slot used by `TestDevice`'s `Sleep(1000)` per `ANNO1800-FRAME-PASS-MAP.md`
  line 278). It is inside a readiness spin loop `0x1400e4a20..4af4` (`jmp 0x1400e4a20` at `0x1400e4af4`)
  that exits to `0x1400e4af9` when the job slots `arg1+0x10/0x18/0x20/0x30/0x38` are all ready
  (`byte+8 != 0`, container entries at `0x1400e4a60..aad`). Before looping, at `0x1400e4ab9..bd`:
  `comisd xmm7, xmm6; jbe 0x1400e4af9` with `xmm7 = 10.0` (`[0x14550dae8]`) and `xmm6 =
  0x14033fd50()` = `RtlGetVersion` `dwMajorVersion` (`0x14033fd88..8f`): **on Windows 10 or newer
  (major >= 10) the loop and its Sleep are skipped entirely**; only on older Windows it also requires
  `[[0x1462bc260]+0x2d0]+0x4c < 5` and `b[rsi+0x1a0] != 0` (`0x1400e4abf..ae7`) to keep sleeping.
  2. `0x1400e5240`: `mov ecx,5; call qword ptr [0x144ec9460]` = **`Sleep(5)`**, followed by
  `jmp 0x1400e54a1` (`0x1400e5246`) which skips the render phase calls (`0x1400e54e0`/`0x1400e6340`/
  `0x1400e71b0`). Guard (`0x1400e5220..5240`): only when `b[rsp+31h] != 0` — i.e.
  `q[0x1462d7758] != 0 && b[q[0x1462d7758]+0xab] != 0` — **and** `r12b == 0` — i.e.
  `0x1407241d0(clock)` (`CGameClock::TryToStep`) returned 0 (no game tick due this pass; `r12b` is set
  to 1 only at `0x1400e4fe8` when it is nonzero; when `b[rsp+31h] == 0` the Sleep is skipped and the
  flow continues at `0x1400e5266`). `0x1462d7758` is the output window (`COutputWindow`); its word
  `+0xab` is written in the WM_SIZE handler (`0x141d0e637`: `SIZE_MAXIMIZED` → `0x0100`; `0x141d0e645`:
  `r14==1` → `mov word [rsi+0ABh], 1` = `SIZE_MINIMIZED`, byte +0xab = 1; `0x141d0e661`: `r14==0` →
  0), so **`b[+0xab] == 1` = minimized**. So this Sleep(5) is the minimized/idle wait (passes with no
  game tick while the window is minimized); it is not between an active frame's render and Present.
  EndFrame `0x141c412f0` → ProcessEndFrame `0x141c54c40` contains no Sleep/wait-for-timer call (only
  QPC/GetTickCount, critical-section `Enter/TryEnter/LeaveCriticalSection` via
  `0x5e5168a/0x5e516a2/0x5e516bc`, and `0x141c41a37..aaf`); pump `0x141d0e0c0` uses PeekMessageA
  (non-blocking). D3D11 Present `0x141d21980` → `Present([[0x1462bc5e8]+0x70], 0)` (Job 58) returns
  without any wait or frame limiter (the exe has no FPSLimit/MaxFPS option or constant; Job 58). The
  normal foreground pass re-queues itself at `0x1400e54b6` (`0x1400ca070(pool, loop+0x4c, loop, ...)`)
  and ends; the job wait helper `0x1400c9fe0` (`0x1400ca02e` SleepConditionVariableCS 10 ms) is used
  only for the fixed-rate path (`i[clock+0x90] != 0`, calls at `0x1400e4c32/41/50`), the pass graph
  (`0x141c42069`) and ProcessEndFrame (`0x141c54d7e`) — work synchronisation, not frame pacing.
  Elsewhere `TestDevice 0x141c40930` at `0x141c40970..75` calls `Sleep(1000)` (`[0x144ec9460]`, arg
  `0x3E8`) only when device state is 2 and loops with pump `0x141d0e0c0` + `0x141c40b60` until ready
  (device reset/recreate). **Conclusion: with VSYNC 0 and a normal visible window the Anno 1800 frame
  loop has no wait between frames at all; frame rate follows CPU/GPU work, not a timer.** (Other
  waits: job pool `0x1400d2100` SleepConditionVariableSRW 10 ms; pool shutdown `0x1400c95e0` Sleep(10);
  GPU fence `WaitForSingleObject` IAT `0x144ec9448` at `0x141d57207` — GPU completion, not pacing.)
- **Checked by the main chat (2026-12-27, 17:15; `anno_research.exe 1800 code`, the installed exe), before anything is built on it.**
  Read again, instruction by instruction, and as written: (a) the clock load `0x1400e4c13`, the read `0x1400e4c88..8c`, the raw step
  `0x1400e4c91..cae` (`q[+0x58]` at `0x1400e4caa`), the fixed step `0x1400e4c64..79` (`1000 / i[+0x90]`); (b) the two factors and the
  store `0x1400e4cb5..ccf`, the call of the game speed `0x1400e4fce`, the clamp `0x1400e51c4..51f5`, the ring of 10
  (`0x1400e5203`, `0x1400e5214..521a`); (c) the camera's clamp to 5..100 ms of `q[+0x58]` (`0x14030b8b5..8dc`) and its two calls
  (`0x14030b951`, `0x14030ba35`); (e) `0x1400e4aee` (`Sleep(10)`) and `0x1400e5240` (`Sleep(5)`) are the only two calls of
  `[0x144ec9460]` in `0x1400e4940`, and the pass queues itself again at `0x1400e54b6`. **Corrected above:** seven addresses in (c)
  stood one byte too high (the bytes were right); a reader that checks bytes at the old ones finds nothing. Not read again: what
  `0x141f7a6e0` calls, the speed table and its limits 0.1..5.0, `TryToStep`, the conditions of the two waits, EndFrame, and what the
  camera's controls do with the step.

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`)
- Raw bodies: `RD3D-DEVICE-DECOMPILED.txt` (97 function blocks + disassembly evidence). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:516
- (`*(char**)(log+0xa0) = "rd3d::…"`, with the source path at `log+0xa8` and line number at — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:517
- `log+0xb0`). Functions without such a literal are identified by the vtable slot they occupy — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:518
- `…\RenderEngine\DirectX12\Device3D\Device3D12.cpp` · `CDevice3D12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:519
- `…\RenderEngine\DirectX11\Device3D\Device3D11.cpp` · `CDevice3D11` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:520
- `…\RenderEngine\Common\Device3D\Device3D.cpp` · `CDevice3D` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:521
- `…\RenderEngine\Common\Utilities\Window\OutputWindow.cpp` · `COutputWindow` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:522
- `…\RenderEngine\DirectX12\Command\CommandTypes12.cpp` · `CommandQueueFenceHandle12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:523
- `…\RenderEngine\DirectX12\Command\CommandQueue12.cpp` · `CCommandQueue12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:524
- `…\RenderEngine\DirectX12\Command\CommandAllocatorPool12.cpp` · `CCommandAllocatorPool12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:525
- `…\RenderEngine\DirectX12\Command\Fence12.cpp` · `CFence12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:526
- `…\RenderEngine\DirectX12\Command\BreadcrumbBuffer12.cpp` · `CBreadcrumbBuffer12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:527
- `…\RenderEngine\DirectX12\Command\CommandContext12.cpp` · `CCommandContext12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:528
- `…\RenderEngine\DirectX12\Manager\CommandManager12.cpp` · `CCommandManager12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:529
- `…\RenderEngine\DirectX12\Resources\DescriptorHeap12.cpp` · `CDescriptorHeap12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:530
- `…\RenderEngine\DirectX12\Resources\CPUDescriptorPool12.inl` · `CCPUDescriptorPool12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:531
- `…\RenderEngine\DirectX12\Resources\TransientGPUDescriptorPool12.inl` · `CTransientGPUDescriptorPool12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:532
- `…\RenderEngine\DirectX12\Resources\FrameBuffer12.cpp` · `CFrameBuffer12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:533
- `…\RenderEngine\DirectX12\Resources\Texture12.cpp` · `CTexture12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:534
- `…\RenderEngine\DirectX12\Resources\ResourceTypes12.cpp` · `BufferResource12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:535
- `…\RenderEngine\DirectX12\Resources\DynamicResourcePool12.cpp` · `CDynamicResourcePool12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:536
- `…\RenderEngine\DirectX12\Resources\StaticResourcePool12.cpp` · `CStaticResourcePool12` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:537
- Settings live in `DAT_1462d7758` (a `CConfig`-like object: `vtable[1]()` returns the HWND, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:538
- `+0x4c + 4*i` = 13 int settings). `DAT_1462bc5e8` / `DAT_1462bc5f0` / `DAT_1462bc608` are — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:539

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 1.1 `CDevice3D12` — vftable `0x1451f3b70`, object size `0x330`
- `0x141d445b0` · `CDevice3D12` deleting dtor thunk **(no literal)** · vftable `0x1451f3b70[0]` · calls `FUN_141d445f0` (dtor body `0x141d44d10`), then `operator delete(this, 0x330)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:540
- `0x141d44780` · `rd3d::CDevice3D12::Create` · class-descriptor vftable slot 1 (via engine class registry); no direct `CALL` xref · copies config, enumerates display modes, `CreateDXGIFactory1`, `CreateDevice`, `CreateCommandQueue(DIRECT)`, MSAA enumeration, `SetupSwapChain`, video-memory query, `CheckFeatureSupport(ARCHITECTURE)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:541
- `0x141d44d10` · `CDevice3D12` destructor body **(no literal)** · `0x141d445b0`, vftable slot 2 · releases `+0x78`, swapchain `+0x258`, queue `+0x208`, `ID3D12DebugDevice1::ReportLiveDeviceObjects(7)`, device `+0x1f8`, `IDXGIAdapter3` `+0xb8`, factory `+0xb0`, `agsDeInitialize()` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:542
- `0x141d44e30` · `CDevice3D12` "present settings changed" **(no literal)** · vftable slot 3 · `swapchain->GetDesc1` and compares width/height/windowed/frame-latency with settings; returns 1 = unchanged, 3 = changed, 2 = no swapchain — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:543
- `0x141d45480` · `CDevice3D12` on-present-failed **(no literal)** · vftable slot 7 · calls `rd3d::CDevice3D::OnPresentFailed`, sets bit0 of `+0xa8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:544
- `0x141d454a0` · `CDevice3D12` memory-info dump **(no literal)** · vftable slot 8 · formats local/non-local `DXGI_QUERY_VIDEO_MEMORY_INFO` from `+0x268..+0x2a0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:545
- `0x141d45790` · `CDevice3D12` get back-buffer size **(no literal)** · vftable slot 11 · returns `+0x210`, `+0x214` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:546
- `0x141d457b0` · `CDevice3D12` capture-tool id **(no literal)** · vftable slot 13 · `LoadLibrary` probes: `WinPixCaptureExperiment.dll`→1, `renderdoc.dll`→2, `Nvda.Graphics.Interception.dll`/`nvperfapi64.dll`→4, `shimd3d12_64.dll`→5, AGS `RadeonDeveloperPanel.exe`→3, else `-1` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:547
- `0x141d458d0` · `CDevice3D12` feature check **(no literal)** · vftable slot 16 · `0xa0ff < featureLevel(+0x200)`; bit0 of `+0x320` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:548
- `0x141d45b10` · `CDevice3D12` release framebuffers **(no literal)** · vftable slot 18 · 2 × `vtable[4]` on the embedded framebuffers — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:549
- `0x141d45b60` · `CDevice3D12` msaa/depth active **(no literal)** · vftable slot 25 · `+0x318 >= 2 ·  · +0x31c != 0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:550
- `0x141d45b80` · `CDevice3D12` enumerate MSAA modes **(no literal)** · vftable slot 26; called by `Create` · `ID3D12Device::CheckFeatureSupport(4 = MULTISAMPLE_QUALITY_LEVELS, …)` for sample counts 0..0x20, for the colour and the depth format, inserts the surviving counts into the vector at `+0x40` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:551
- `0x141d45d10` · `CDevice3D12` select msaa mode **(no literal)** · vftable slot 27 · picks entry `i` from `+0x40`, writes `+0x318` (count) / `+0x31c` (quality) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:552
- `0x141d45d70` · `CDevice3D12` fill adapter/device info **(no literal)** · vftable slot 29 · copies `+0x1c0..+0x1d8`, name string from `+0xc0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:553
- `0x141d45e00` · `CDevice3D12` set debug name **(no literal)** · vftable slot 30 · `SetPrivateData(WKPDID_D3DDebugObjectName, 0x104, name)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:554
- `0x141d45e50` · `rd3d::CDevice3D12::CreateDevice` · `0x141d44780` · `D3D12CreateDevice(adapter, 0xc000, IID_ID3D12Device)` + `QueryInterface(IID_IDXGIAdapter3)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:555
- `0x141d46580` · `CDevice3D12` video-memory query **(no literal)** · `0x141d44780` · 2 × `IDXGIAdapter3::QueryVideoMemoryInfo(0, 0/1, &…)` into `+0x268` / `+0x288` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:556

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 1.2 `CDevice3D11` — vftable `0x1451f5210`, object size `0x300`
- `0x141d1fcd0` · `CDevice3D11` deleting dtor thunk **(no literal)** · vftable `0x1451f5210[0]` · sets vtables `0x1451f5210`→`0x1451ec688`, frees 0x300 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:557
- `0x141d1fea0` · `rd3d::CDevice3D11::Create` · class-descriptor vftable slot 1 · `CreateDXGIFactory`, `GetAdapter`, `GetDesc`, `D3D11CreateDevice(…, 0xb000, …)`, MSAA enumeration, `ID3DUserDefinedAnnotation`, `SetupSwapChain`, `CheckFeatureSupport` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:558
- `0x141d20f40` · `CDevice3D11` destructor body **(no literal)** · `0x141d1fcd0` · releases annotation `+0x2e8`, device `+0xb0`, adapter `+0x128`, factory `+0xa8`, swapchain `+0x2a8`, `ID3D11Debug::ReportLiveDeviceObjects`-style call, `agsDeInitialize()` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:559
- `0x141d211b0` · `CDevice3D11` "present settings changed" **(no literal)** · vftable slot 3 · compares `+0x260..+0x298` with settings; 1/2/3 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:560
- `0x141d21240` · `rd3d::CDevice3D11::Reset` · vftable slot 4 · `SetupSwapChain`, `ResizeBuffers(2, w, h, fmt, 0)`, `ClearState` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:561
- `0x141d21890` · `CDevice3D11` fence wait + deferred release **(no literal)** · vftable slot 5 · `WaitForSingleObject(event, 0)` until `WAIT_TIMEOUT`, then `context->vtable[0x1d0](obj, 1)` per queued object — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:562
- `0x141d21980` · `CDevice3D11` Present **(no literal)** · vftable slot 6 · `IDXGISwapChain::Present(syncInterval, 0)`; on failure slot 7 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:563
- `0x141d21a10` · `CDevice3D11` on-present-failed thunk · vftable slot 7 · `thunk_FUN_141cd1130` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:564
- `0x141d21a20` · `CDevice3D11` info dump **(no literal)** · vftable slot 8 · writes `L"DirectX11\n"` then `CDevice3D::` settings dump — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:565
- `0x141d21a60` · `CDevice3D11` get back-buffer size **(no literal)** · vftable slot 11 · `+0x260`, `+0x264` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:566
- `0x141d21a80` · `CDevice3D11` capture-tool id **(no literal)** · vftable slot 13 · annotation `vtable[6]` check, then `renderdoc.dll`→2, `Nvda.Graphics.Interception.dll`/`nvperfapi64.dll`→4, `shimd3d64.dll`→5, else `-1` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:567
- `0x141d21b10` · `CDevice3D11` feature check **(no literal)** · vftable slot 16 · `0xa0ff < featureLevel(+0x120)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:568
- `0x141d21b40` · `CDevice3D11` clear/begin **(no literal)** · vftable slot 17 · `((obj*)(this+0x2b0))->vtable[1](obj, 0)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:569
- `0x141d21b50` · `CDevice3D11` end **(no literal)** · vftable slot 18 · `((obj*)(this+0x2b0))->vtable[2]()` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:570
- `0x141d22040` · `CDevice3D11` msaa/depth active **(no literal)** · vftable slot 25 · `+0x2f0 >= 2 ·  · +0x2f4 != 0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:571
- `0x141d22060` · `CDevice3D11` enumerate MSAA modes **(no literal)** · vftable slot 26; called by `Create` · `ID3D11Device` `vtable+0xf0` `(format, sampleCount, &levels)` for counts 0..0x20, colour + depth format — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:572
- `0x141d22230` · `CDevice3D11` select msaa mode · vtable slot 27 · as D3D12 variant — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:573
- `0x141d22290` · `CDevice3D11` fill adapter/device info · vtable slot 29 · copies `+0x230..+0x250`, name from `+0x130` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:574
- `0x141d22320` · `CDevice3D11` get debug name · vtable slot 30 · `GetPrivateData(WKPDID_D3DDebugObjectName, 0x104, buf)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:575
- `0x141d22370` · `rd3d::CDevice3D11::GetAdapter` · `0x141d1fea0` · `IDXGIFactory::EnumAdapters` by index, or enumerate and match the `DXGI_ADAPTER_DESC` description — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:576
- `0x141d22760` · `rd3d::CDevice3D11::SetupSwapChain` · `0x141d1fea0`, `0x141d21240` · `IDXGIFactory::CreateSwapChain` with `DXGI_SWAP_CHAIN_DESC`, `MakeWindowAssociation(hwnd, 7)`, optional `SetFullscreenState` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:577

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 1.3 Shared base `CDevice3D` — vftable `0x1451ec6a0`
- `0x141cce880` · `CDevice3D` constructor body **(no literal)** · — · initialises the base fields (`+0x1c = 0x7f7fffff`, `+0x20 = 0xff01`, `+0x28 = 0x4000`, flags `+0x6c`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:578
- `0x141cd1120` · `CDevice3D` dtor thunk · vftable slot 3 · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:579
- `0x141cd13c0` · `CDevice3D` settings dump **(no literal)** · `0x141d454a0`, `0x141d21a20` · `"\nResolution: %dx%d\n"`, `"\nSettings:"`, 13 × `" %hs: %d"` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:580
- `0x141cd1540` · `CDevice3D` begin event **(no literal)** · vtable slot 16 (base), 19 (derived) · obtains the annotation object from `DAT_1462bc750->vtable[0xb0]`, `vtable[5](obj)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:581
- `0x141cd1590` · `CDevice3D` set marker **(no literal)** · vtable slot 17/20 · `annotation->vtable[9](obj, 0, 0, 1)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:582
- `0x141cd15b0` · `CDevice3D` end event **(no literal)** · vtable slot 18/21 · `annotation->vtable[6]()`, release — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:583
- `0x141cd1600` · `CDevice3D` mip dimension helper **(no literal)** · slot 9 in the base vtable, slot 12 in both derived vtables · `switch(formatEnum)` → `size`, `size>>1`, `size-1`, `size/3`, `size/5`, `size/6`, `size/7`, `size>>3`, `size/9`, `size/10` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:584
- `0x141cd1730` · `CDevice3D` clear mode list · vtable slot 22 · frees the 0x30-byte entries at `+0x40` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:585
- `0x141cd17b0` · `CDevice3D` mode count · vtable slot 23 · `(end-begin)/0x30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:586
- `0x141cd17e0` · `CDevice3D` insert mode (sorted by `+0x28`) · `0x141d45b80`, `0x141d22060` · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:587
- `0x141d21ee0` · pack RGBA float→`0xAARRGGBB` **(no literal)** · vtable slot 22 of both derived vtables · helper — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:588
- `0x141d21f60` · unpack `0xAARRGGBB`→RGBA float · vtable slot 23 · helper — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:589
- `0x141d21fd0` · pack RGBA float→`R10G10B10A2` · vtable slot 24 · helper — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:590

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 1.4 DXGI / adapter / window
- `0x141d07680` · adapter by index **(no literal)** · `0x141d08aa0`, `0x141d07980`, `0x141d45e50` · indexes the adapter vector built by `0x141d08d20`, `AddRef`s it — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:591
- `0x141d07980` · "is D3D12 usable on adapter N" **(no literal)** · `CRenderEngine` device selection · `LoadLibraryA("d3d12.dll")`, `GetDesc1`, reject software adapter (`Flags & 2`), `D3D12CreateDevice(adapter, 0xc000, IID_ID3D12Device)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:592
- `0x141d07b10` · `rd3d::CGPUInfo::DetermineFastestAdapter` · engine start-up · enumerates adapters, `GetDesc1`, `D3D11CreateDevice(adapter, …)` + 4-pass GPU benchmark, picks the fastest — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:593
- `0x141d08aa0` · enumerate display modes **(no literal)** · `0x141d44780`, `0x141d1fea0` · `EnumOutputs(0)`, `GetDisplayModeList(format, 1, …)`, keeps unique `(width,height)` pairs — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:594
- `0x141d0d6b0` · `rd3d::COutputWindow::Create` · engine start-up · `RegisterClassExW` + `CreateWindowExW` (`WS_OVERLAPPEDWINDOW` `0xcf0000`, or `0xca0000`, or `WS_POPUP · WS_VISIBLE` `0x80080000`), `ShowWindow`, `GetClientRect`, `AdjustWindowRect`, `SetWindowPos` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:595

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 1.5 D3D12 command objects
- `0x141d44390` · `rd3d::CFence12::Create` · `0x141d43e70`, `0x141d55e00` · `ID3D12Device::CreateFence(initial, 0, IID_ID3D12Fence, …)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:596
- `0x141d43e70` · `rd3d::CCommandQueue12::Create` · `0x141d55a80` · type 0 = existing main queue (`device+0x208`); else `CreateCommandQueue(&{Type, 0, 0, 1}, IID_ID3D12CommandQueue, …)`; then `CFence12::Create` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:597
- `0x141d43980` · `rd3d::CCommandList12::Create` · `0x141d38e70` · `CreateCommandList(1, Type, allocator, 0, IID_ID3D12GraphicsCommandList, …)`, then `QI(ID3D12GraphicsCommandList2)`, then `QI(ID3D12CommandAllocator)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:598
- `0x141d38570` · `rd3d::CCommandAllocatorPool12::GetNewCommandAllocator` · `0x141d56a60` and others · reuses (calls `Reset()`) or `CreateCommandAllocator(type, IID_ID3D12CommandAllocator, …)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:599
- `0x141d56a60` · `CCommandManager12` execute **(no literal)** · frame submit · per list: `ID3D12GraphicsCommandList::Close()` (`+0x48`); then `ID3D12CommandQueue::ExecuteCommandLists(count, lists)` (`+0x50`); then `Signal(fence, value)` (`+0x70`); resets lists with `Reset(allocator, 0)` (`+0x50`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:600

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 1.6 D3D12 descriptors / resources
- `0x141d5f960` · `rd3d::CDescriptorHeap12::Create` · `0x141d543d0` · `CreateDescriptorHeap` (`device+0x70`), `GetDescriptorHandleIncrementSize` (`+0x78`), `GetCPU/GPUDescriptorHandleForHeapStart` (`heap+0x48`/`+0x50`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:601
- `0x141d6a830` · `rd3d::CCPUDescriptorPool12::AllocateCPUDescriptor` · many · CPU handle = `base + (index % count) * increment`; `ID3D12Device::CreateConstantBufferView(desc, handle)` (`+0x88`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:602
- `0x141d5bbb0` / `0x141d5c270` · `rd3d::CPermanentGPUDescriptorPool12::AllocateGPUDescriptors` · — · GPU handle allocation + `CopyDescriptorsSimple` (`device+0xc0`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:603
- `0x141d3aea0` / `0x141d3b220` · `rd3d::CTransientGPUDescriptorPool12::AllocateGPUDescriptor` · — · same, single descriptor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:604
- `0x141d397e0` / `0x141d39fb0` · `rd3d::CTransientGPUDescriptorPool12::AllocateGPUDescriptors` · — · batch form — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:605
- `0x141d3e6e0` · `rd3d::CCommandContext12::CreateBuffer` · context vtable · `CreateCommittedResource(DEFAULT, BUFFER, COMMON)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:606
- `0x141d5eb00` · `rd3d::CConstantBuffer12::CreateStaticConstantBuffer` · — · `CreateCommittedResource(DEFAULT, BUFFER, size rounded to 0x100)`, `GetGPUVirtualAddress` (`+0x58`), CBV — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:607
- `0x141d69150` · `rd3d::CTexture12::CreateViews` · — · per-mip/per-slice SRV/UAV/RTV/DSV creation via `0x141d423b0` / `0x141d42600` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:608
- `0x141d60150` / `0x141d60500` · `rd3d::CDynamicResourcePool12::Create` / `::Allocate` · — · `CreateCommittedResource(heap type from pool desc)`, `Map` for the dynamic ring — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:609
- `0x141d669f0` / `0x141d66ee0` · `rd3d::CStaticResourcePool12::Create` / `::Allocate` · — · same shape, static pool — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:610
- `0x141d38060` · `rd3d::CBreadcrumbBuffer12::Report` · crash handling · formats `"[%s, %s] '%s'\n"` / `"[%s, %s] Last started event: '%s'\n"` from the 0x1fd-entry ring — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:611
- `0x141d6d640` · `rd3d::CommandQueueFenceHandle12::CommandQueueFenceHandle12` · — · TLS slot per queue, `CreateEventExW`, `TlsSetValue` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:612

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.1 `rd3d::CDevice3D12::Create` — `0x141d44780`
- `CreateDXGIFactory1(IID_IDXGIFactory2, &this+0xb0)      [DAT_144ec9ff8, 2 args]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:613
- Return codes are the engine's own HRESULT-like ids: `0x4b1`, `0x4b5`, `0x4b7`, `0x4bb`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:614

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.2 `rd3d::CDevice3D12::CreateDevice` — `0x141d45e50`
- `IID_ID3D12Device` = `189819f1-1db6-4b57-be54-1821339b85f7` (bytes at `0x1451f5840`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:615
- `IID_IDXGIAdapter3` = `645967a4-1392-4310-a798-8053ce3e93fd` (bytes at `0x1451f38a8`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:616
- (`D3D12CreateDevice` has exactly two call sites: `0x141d45ecf` and `0x141d07a39`, both `0xc000`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:617

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.3 `rd3d::CDevice3D12::SetupSwapChain` — `0x141d461d0`
- Fills a `DXGI_SWAP_CHAIN_DESC1` in place at `this+0x210` (the object is zeroed, so unwritten — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:618
- fields stay 0) and a `DXGI_SWAP_CHAIN_FULLSCREEN_DESC` at `this+0x240`, then calls — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:619
- `IDXGIFactory2::CreateSwapChainForHwnd` (factory vtable `+0x78`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:620
- `+0x214` · `Height` · `this+0x1c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:621
- `+0x218` · `Format` · `(&DAT_1451f5920)[*(int*)(this+0x10)]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:622
- `+0x21c` · `Stereo` · `0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:623
- `+0x220` · `SampleDesc.Count` · `1` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:624
- `+0x224` · `SampleDesc.Quality` · `0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:625
- `+0x228` · `BufferUsage` · `0x20` = `DXGI_USAGE_RENDER_TARGET_OUTPUT` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:626
- `+0x230` · `Scaling` · `0` = `DXGI_SCALING_STRETCH` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:627
- `+0x234` · `SwapEffect` · `4` = `DXGI_SWAP_EFFECT_FLIP_DISCARD` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:628
- `+0x238` · `AlphaMode` · `3` = `DXGI_ALPHA_MODE_IGNORE` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:629
- `+0x240` · `Fullscreen.RefreshRate.Numerator` · `this+0x20` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:630
- `+0x244` · `Fullscreen.RefreshRate.Denominator` · `1` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:631
- `+0x248` · `Fullscreen.ScanlineOrdering` · `0` = `UNSPECIFIED` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:632
- `+0x24c` · `Fullscreen.Scaling` · `0` = `UNSPECIFIED` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:633
- `+0x250` · `Fullscreen.Windowed` · `1`, later overwritten with `!(settingsFlags & 0x10002) == 0x10002` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:634
- `DXGI_MWA_NO_WINDOW_CHANGES\|DXGI_MWA_NO_ALT_ENTER\|DXGI_MWA_NO_PRINT_SCREEN`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:635

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.6 `rd3d::CDevice3D12` Present — `0x141d453d0` **(no literal)**
- `this+0x70` = number of back buffers (2), `this+0x74` = rotating frame index, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:636
- `this+0x324` = present index used by `Reset`/`SetupSwapChain`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:637

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.7 `rd3d::CFence12::Create` — `0x141d44390`
- `&IID_ID3D12Fence /*0x1451f3c68*/, fence+2);   /* device +0x120 */` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:638

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.8 `rd3d::CCommandQueue12::Create` — `0x141d43e70`
- `d.Type     = (&DAT_1451f3c88)[type];   /* 0 -> DIRECT(0), 1 -> COMPUTE(2), 2 -> COPY(3) */` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:639

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.9 `rd3d::CCommandList12::Create` — `0x141d43980`
- `hr = device->CreateCommandList(1 /*NodeMask*/, (&DAT_1451f3fa0)[type] /*Type*/,` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:640
- `&IID_ID3D12GraphicsCommandList /*0x1451f3b18*/,` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:641
- `list->cmdList->QueryInterface(&IID_ID3D12GraphicsCommandList2 /*0x1451f3b28*/, &list+4);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:642
- `list->cmdList->QueryInterface(&IID_ID3D12CommandAllocator  /*0x1451f3b38*/, &list+6);` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:643
- Type table `0x1451f3fa0` = `{0, 1, 2, 3}` (DIRECT, BUNDLE, COMPUTE, COPY) — engine index 0..2 is — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:644

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.10 `rd3d::CCommandManager12::Create` — `0x141d55e00`
- `device->CreateCommandSignature(&sig, NULL, &IID_ID3D12CommandSignature /*0x1451f3488*/,` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:645

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.12 `rd3d::CDescriptorHeap12::Create` — `0x141d5f960`
- `device->CreateDescriptorHeap(&d, &IID_ID3D12DescriptorHeap /*0x1451f2788*/, heap+2); /* +0x70 */` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:646
- The engine's own descriptor struct (copied to `heap+0..0xc`) is `{?, Type, Flags, NumDescriptors}`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:647

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.13 `rd3d::CFrameBuffer12::Create` — `0x141d60be0`
- `d.Format             = (&DAT_1451f5860)[depthFmt];         /* typeless variant */` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:648
- `D3D12_SHADER_RESOURCE_VIEW_DESC srv = { Format = (&DAT_1451f5a38)[depthFmt],` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:649
- `alt = (&DAT_1451f59d8)[depthFmt];` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:650
- `srv0` at `+0x28`, `srv1` at `+0x30` — the 0x38-byte object matches the stride used by — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:651

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.15 `rd3d::CCommandContext12::CreateTexture` — `0x141d3f8c0`
- `DAT_1462bc5e0+0x24..0x30`), bit `0x10` → clear value from `param_13`/`param_14`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:652

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 2.17 `rd3d::CTexture12::CreateViews` — `0x141d69150`
- Uses `this+0xbc` bit `0x8` (SRV set) and bit `0x4` (UAV set), plus `this+0x188` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:653
- (`this+0xb0` for TEXTURE1D/2D, `this+0xb2` for 3D/cube) it calls `FUN_141d423b0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:654
- (SRV/UAV) or `FUN_141d42600` (RTV/DSV), storing handles in the vectors at `this+0x148` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:655
- (SRV/UAV) and `this+0x160` (RTV/DSV). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:656

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 3.1 Device
- debug interface · `IID_ID3D12DebugDevice1` `a9b71770-d099-4a65-a698-3dee10020f88`, `ReportLiveDeviceObjects(7)` in the destructor · `0x1451f3b48`, `0x141d44d10` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:657
- D3D11 feature level · `D3D_FEATURE_LEVEL_11_0` = `0xB000` requested, `>= 0xB000` enforced · `0x141d20581`, `0x141d1fea0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:658

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 3.2 DXGI factory / adapter / output
- factory creation (D3D12) · `CreateDXGIFactory1(IID_IDXGIFactory2, &factory)` — 2 arguments, IID `50c83a1c-e072-4c48-87b0-3630fa36a6d0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:659
- factory creation (D3D11) · `CreateDXGIFactory(IID_IDXGIFactory, &factory)` — IID `7b7166ec-21c7-44ae-b21a-e2f1d1e4ae72` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:660
- adapter enumeration · `IDXGIFactory::EnumAdapters(index, &adapter)` (`factory+0x38`) in `CDevice3D11::GetAdapter`; the D3D12 paths use the shared adapter-list builder `0x141d08d20` (referenced, not decompiled) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:661
- adapter description · `IDXGIAdapter::GetDesc` (`+0x40`, `DXGI_ADAPTER_DESC`) in D3D11 and in `0x141d07980`; `IDXGIAdapter1::GetDesc1` (`+0x50`, `DXGI_ADAPTER_DESC1`) in `CDevice3D12::CreateDevice` and in `DetermineFastestAdapter` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:662

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 3.3 Swap chain
- Format · `formatTable[settingsFormatIndex]` · same — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:663
- OutputWindow · — · `settings->vtable[1]()` (HWND) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:664

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 3.4 Command objects
- queue types · engine index 0/1/2 → `DIRECT(0)` / `COMPUTE(2)` / `COPY(3)` (table `0x1451f3c88`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:665
- command list QI · `ID3D12GraphicsCommandList2` `38c3e585-ff17-412c-9150-4fc6f9d72a28`, and `ID3D12CommandAllocator` `102ca951-311b-4b01-b11f-ecb83e061b37` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:666
- allocators · `CreateCommandAllocator(Type, IID_ID3D12CommandAllocator)`; recycled with `ID3D12CommandAllocator::Reset()` (`+0x40`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:667
- fences · `CreateFence(initialValue, 0 /*NONE*/, IID_ID3D12Fence)`; `ID3D12Fence` = `0a753dcf-c4d8-4b91-adf6-be5a60d95a76` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:668

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 3.5 Descriptors
- heap increment · `GetDescriptorHandleIncrementSize(Type)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:669
- handle starts · `GetCPUDescriptorHandleForHeapStart` (`+0x48`), `GetGPUDescriptorHandleForHeapStart` (`+0x50`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:670
- views written by the CPU pool · `CreateConstantBufferView` (`device+0x88`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:671
- descriptor heap **types** actually used · NOT FOUND — the type comes from the engine descriptor (`engDesc[1]`), no constant in the device layer — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:672

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 3.6 Resources
- allocation API · `ID3D12Device::CreateCommittedResource` (`device+0xd8`) — **only** committed resources; no `CreateHeap`/`CreatePlacedResource`/`CreateReservedResource` call in any device-layer function — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:673
- buffer desc · `Dimension=BUFFER(1)`, `Width=size` (constant buffers rounded up to `0x100`), `Height=1`, `DepthOrArraySize=1`, `MipLevels=1`, `Format=UNKNOWN(0)`, `SampleDesc={1,0}`, `Layout=ROW_MAJOR(1)` — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:674
- buffer flags · `0`, or `ALLOW_UNORDERED_ACCESS(4)` when the engine flag bit `0x200` is set — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:675
- buffer initial state · `COMMON(0)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:676
- texture desc · `Dimension=TEXTURE2D(3)`, `Alignment=0`, `Width/Height` from the device, `DepthOrArraySize=1`, `MipLevels=1`, `Format` from the format table, `SampleDesc={1,0}`, `Layout=UNKNOWN(0)` — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:677
- depth resource · typeless format from table `0x1451f5860` (`R16_TYPELESS`, `R24G8_TYPELESS`, `R32G8X24_TYPELESS`, `R32_TYPELESS`), `Flags = ALLOW_DEPTH_STENCIL(2)`, initial state `DEPTH_WRITE(0x10)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:678

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 3.7 Engine format enum → `DXGI_FORMAT` (table at `0x1451f5920`, 45 entries)
- The DSV table `0x1451f59d8` and SRV table `0x1451f5a38`/`0x1451f5a20` are indexed the same way. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:679

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 4. GUIDs / IIDs actually referenced by the device layer
- `0x1451f3b58` · `50c83a1c-e072-4c48-87b0-3630fa36a6d0` · `IID_IDXGIFactory2` (also the CDevice3D12 class descriptor head) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:680
- `0x1451f3b18` · `5b160d0f-ac1b-4185-8ba8-b3ae42a5a455` · `IID_ID3D12GraphicsCommandList` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:681
- `0x1451f3cf8` · `6102dee4-af59-4b09-b999-b44d73f09b24` · `IID_ID3D12CommandAllocator` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:682
- `0x1451f4160` · `696442be-a72e-4059-bc79-5b5c98040fad` · `IID_ID3D12Resource` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:683
- `0x1451f2788` · `8efb471d-616c-4f49-90f7-127bb763fa51` · `IID_ID3D12DescriptorHeap` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:684
- `0x1451f3488` · `c36a797c-ec80-4f0a-8985-a7b2475082d1` · `IID_ID3D12CommandSignature` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:685
- `0x1451f5340` · `b2daad8b-03d4-4dbf-95eb-32ab4b63d0ab` · `IID_ID3DUserDefinedAnnotation` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:686
- `0x1451f5350` · `7b7166ec-21c7-44ae-b21a-e2f1d1e4ae72` · `IID_IDXGIFactory` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:687
- `0x145043880` · `429b8c22-9188-4b0c-8742-acb0bf85c200` · `WKPDID_D3DDebugObjectName` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:688
- `0x145043890` · `79cf2233-7536-4948-9d36-1e4692dc5760` · `IID_IDXGIDebug1` (QI is attempted on the D3D11 device and is expected to fail) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:689
- calls go through `DAT_144ec9ff8` / `DAT_144ec9ff0`, which hold **RVAs** (`0x05e5280c`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:690
- `0x05e527f6`) into the `.xtext` block; the import binding is done by the engine's own loader. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:691
- The identification above is by call signature (2 arguments, `REFIID` + `void**`) plus the IID — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:692

## 3.E1 Evidence — CDevice3D12 / DXGI device (source `anno1800/reference/testings/RD3D-DEVICE12.md`) / 5. NOT FOUND (with the evidence that ruled each item out)
- 1. **`rd3d::CDevice3D12::Present` / `CDevice3D11::Present` as literals.** — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:693
- The full `rd3d::*` literal scan (128 entries, `rd3d_strings.txt`) contains no `Present` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:694
- No `D3D12SerializeRootSignature` / `D3D12CreateRootSignatureDeserializer` / — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:695
- No `D3D12_GRAPHICS_PIPELINE_STATE_DESC` or `D3D12_PIPELINE_STATE_STREAM_DESC` fill exists in — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:696
- No `ID3D12GraphicsCommandList::ResourceBarrier` call (vtable `+0xd0`) appears in any — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:697
- `D3D12_DESCRIPTOR_HEAP_DESC.Type`; the only constants in the device layer are — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:698
- `NodeMask = 1` and `Flags = engDesc[2]`. No hard-coded `D3D12_DESCRIPTOR_HEAP_TYPE`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:699
- The format is always `formatTable[*(int*)(device+0x10)]`; `device+0x10` is copied from the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:700
- `+0x260..+0x2a0` but never writes `SampleDesc.Count` (`+0x27c`) or — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:701
- list builder, but it was not decompiled (only referenced). Its exact `EnumAdapters1` loop — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:702
- No constructor function with a `rd3d::CDevice3D12::CDevice3D12` literal exists; the objects — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:703

## 4. EndFrame, GPU submit, job threads (digest; detail §4.E1-§4.E3)
- `CRenderInterface::EndFrame 0x141c54c40` is the per-frame order. `0x141c56340` is **not** a flush/submit (no calls; CPU TRS math) — §C-12. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:899
- Submit: `CCommandManager12` batch `FUN_141d56a60` (`0x141d56cc1 CALL [RAX+0x50]` = ExecuteCommandLists, `0x141d56ce7` Signal), single — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:900
- `FUN_141d56350`, flush-all `FUN_141d56480` (only vtable data refs `0x1451f3590`, `0x159b35b20`). D3D12 interface calls sit **+8 bytes** above — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:901
- public `d3d12.h` for all 8 methods examined (cause UNKNOWN, O-16). One command list per context. — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:902
- Jobs: `DAT_1462bc210` → worker pop loop → engine; `FUN_1400ca250` `vtable+0x20` is a queue-class predicate (render engine slot `0x1451f18e0` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:903
- → `0x140068c00` returns 0) → render jobs go to `jobObj+0x28` (§C-13). Contexts per pass: §5.3. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:904

## 4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`)
- Project: `C:\Users\vadim\AppData\Local\Temp\opencode\annore\ghproj_session` / `Anno1800.exe` — [LEAD (old doc, unconfirmed; tooling path)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:911

## 4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`) / 1. What 0x141c56340 actually is
- (`FUN_141c56340(param_1);` immediately before `FUN_141c412f0();`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:912
- `obj = *DAT_1462bc698` and the container is a `std::vector<void*>` at `obj+0xb8 .. obj+0xc0`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:913
- **The owner object (`*DAT_1462bc698`)** — 0x200 bytes, vtable `0x1451fc7c8`: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:914
- constructor · `FUN_141d90530` (body 141d90530..141d90710); writes `DAT_1462bc698` at `0x141d906c0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:915
- destructor · `FUN_141d90720` — clears `DAT_1462bc698 = 0` (`0x141d90749`), destroys the vector at `+0xb8` via `FUN_140082590(param_1 + 0x17)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:916
- created by · factory `FUN_141c3e920`, `case 0x14`: `FUN_1443d5968(0x200)` then `FUN_141d90530(...)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:917
- class name · UNKNOWN (no assert/type strings; only `PTR_FUN_1451fc7c8` / `PTR_FUN_1451fbff8`) — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:918
- **The record written (`piVar3`), 0x40 bytes — reconstructed from the field accesses:** — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:919
- `+0x00` · int · type tag; the body is processed **only if `*node == 0`** (`0x141c5636x`, `if ((piVar3 != 0) && (*piVar3 == 0))`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:920
- `+0x20` · int · index of transform object **A** (`piVar3[8]`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:921
- `+0x24` · int · index of transform object **B** (`piVar3[9]`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:922
- `+0x28 +0x2c +0x30` · float3 · local offset for A (`piVar3[10..0xc]`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:923
- `+0x34 +0x38 +0x3c` · float3 · local offset for B (`piVar3[0xd..0xf]`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:924
- **So elements `+0x2..+0x7` are NOT a 4x3 matrix.** A 4x3 matrix is 12 floats; exactly **6 floats — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:925
- (2 × float3)** are written, and `+0x28..+0x3c` are *read* as inputs, so they cannot be part of the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:926
- (`*(ulonglong*)(piVar3+2)`, `piVar3[4]`, `*(ulonglong*)(piVar3+5)`, `piVar3[7]`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:927
- **Source transform layout of each object in the `param_1+0x178` array** (read by the function): — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:928
- 1. `n = x²+y²+z²+w²` (`fVar13`), `q' = (w, -x, -y, -z) / n` — the stored quaternion's x,y,z are — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:929
- sign-flipped (`XOR` with `DAT_14550f8c0`, the sign bit constant, at `0x141c56373`) and the whole — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:930
- thing divided by the *squared* norm, i.e. `conjugate(q)/\|q\|²`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:931
- 3. `out = position + rotate_by(q', v)` (the products `fVar25/fVar18/fVar17/fVar28` are the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:932
- `q'⊗v⊗q` sandwich). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:933
- **Consumer of `+0x08..+0x1c`: UNKNOWN.** See the UNKNOWN list; no xref evidence was found. — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:934
- **Other entry points:** besides the direct call from EndFrame (`0x141c54de3`), the function is also — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:935
- referenced from raw data slots `0x145b01a98`, `0x145b01aa8` and `0x159b2be48`, i.e. it is *also* — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:936

## 4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`) / 2. CRenderInterface::EndFrame `0x141c54c40` — authoritative per-frame order
- Body `141c54c40..141c54e0a`. `lVar1 = *(DAT_1462bc740 + 8)`; `param_1` = CRenderInterface. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:937
- 1 · `lVar1 != 0 && *(lVar1+0x98) != 0` · `FUN_141dca050` · early per-frame hook on the "render context" object (`DAT_1462bc740+8`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:938
- 2 · `*(DAT_1462bc7d0+0x4d60) == DAT_1462bc7d0+0x28 && *(lVar1+0x78) != 0` · `FUN_141d0f0f0` · secondary frame hook, only when the job/queue list is in its "empty" state — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:939
- 4 · `lVar1!=0 && *(DAT_1462bc7d0+0x4d60)==DAT_1462bc7d0+0x28 && (*(param_1+0x1cc) & 1)` · `FUN_141c55b80` · flag-gated (bit 0) side pass — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:940
- 8 · `slot = *(uint*)(DAT_1462bc7d0+0x4e30)`, ring `*(DAT_1462bc7d0+0x4e28)`, stride 0x40; if `slot->vec[1..2]` non-empty · `(**(code**)(*plVar4 + 0x10))(plVar4, 0)` · **virtual slot +0x10** on the current frame-slot object; then `+0x4e30++` (ring advance) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:941
- 10 · per frame slot, per element of `slot+0x20..+0x28` · `(*(code*)**(undefined8**)*puVar6)()` · **virtual slot +0x0** on every queued object — drains the deferred-task lists — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:942

## 4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`) / 3.1 The function
- then, for every command list wrapper `plVar2` in the passed vector: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:943
- `CCommandQueue12*` comes from `*(manager + 0xb8 + index*8)`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:944
- 9 · `+0x48` · `ID3D12GraphicsCommandList::Close` · `0x141d56bf6` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:945
- 14 · `+0x70` · `ID3D12CommandQueue::Signal` (2 args, fence+value) · `0x141d56ce7` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:946
- 15 · `+0x78` · `ID3D12CommandQueue::Wait` (2 args) · `0x141d5688x` in `FUN_141d56480` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:947

## 4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`) / 3.2 What array is submitted
- A **thread-local `std::vector<ID3D12GraphicsCommandList*>`** guarded by `DAT_146421ad0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:948
- (thread-local-init guard) with `begin/end = DAT_146421ad8 / DAT_146421ae0`; its capacity end is — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:949
- `DAT_146421ae8`. It is filled in the loop at `0x141d56c00..0x141d56c69` from **`plVar2[0x35]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:950
- `DAT_146421af8 / DAT_146421b00 / DAT_146421b08` collects `plVar2[0x54]` (= `+0x2a0`), the command — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:951
- allocators. The submit only happens if the two vectors have **equal length** (`0x141d56cb6 CMP R9,RAX`), — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:952
- and `R8` at the call still holds `DAT_146421ad8` (it was only used in `SUB R9,R8` at `0x141d56c9c`), — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:953

## 4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`) / 3.3 Who drives it
- **`FUN_141d56480`** — the command manager's per-frame executor (`param_1[0x17]` = `+0xb8` queue — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:954
- array, `param_1[0x1d..0x1e]` = `+0xe8..+0xf0` list wrappers): — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:955
- cross-queue dependency submission: `FUN_141d56a60(...)` at `0x141d56679` and `0x141d566b6` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:956
- (then `queue->Wait(fence,value)` at `+0x78` to sync the two queues); — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:957
- main loop, 4 iterations over the queue-type table `&DAT_1451f4150`, `FUN_141d56a60(param_1, type, vec)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:958
- at `0x141d567a8` for every non-empty per-type vector. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:959

## 4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`) / 4. Is `0x141c56340` on the GPU submission path? — **No (refuted)**
- 4. Its only side effect is writing `node+0x08..+0x1c` (two float3 per node) in a singleton object — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:960

## 4.E1 Evidence — EndFrame and `0x141c56340` (source `anno1800/archive/testings/AGENT-ENDFRAME.md`) / 6. Corrections to prior labels
- `0x141c56340` = **NOT** `CRenderInterface::FlushCommandLists`. The binary contains **no** string — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:961
- `FlushCommandLists`, `SubmitCommandLists`, `CommandManager12` returned only — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:962
- `rd3d::CCommandQueue12::Create`, `rd3d::CCommandManager12::PreCreate`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:963
- `rd3d::CCommandManager12::Create` and the two `.cpp` paths). The label was a guess. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:964
- The earlier "writes a 4x3 matrix to `piVar3[2..7]`" is **wrong**: 6 floats are written — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:965
- (two float3 world points), and `piVar3[0xa..0xf]` are inputs. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:966

## 4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`)
- All addresses are image-virtual addresses in `Anno1800.exe` (Ghidra project `ghproj_dev12`). — [LEAD (old doc, unconfirmed; tooling path)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:972

## 4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / 0. Correction to the inherited notes (important)
- `FUN_1400ca250` @ `0x1400ca250`, body `0x1400ca250..0x1400ca3f9` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:973
- `0x1400ca286  MOV RCX,[R14+0x10]` (R14 = descriptor, so `RCX = descriptor->arg1`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:974
- `0x1400ca28a  MOV RAX,[RCX]` (vtable) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:975
- `0x1400ca290  TEST RAX,RAX` / `0x1400ca293 JNZ 0x1400ca2a5` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:976
- `0x1400ca29e  CALL 0x1400cb2b0` = push descriptor into the container at `jobObj+0x28` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:977
- `0x1400ca2af/0x1400ca2c2` = push descriptor into the `std::vector<desc*>` at `jobObj+0x50` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:978
- `CRenderEngine` vtable = `0x1451f18c0` (set at `0x141c376e0`, `0x141c376e0..0x141c37a67`, which also stores `DAT_1462d7748 = param_1`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:979
- `0x140068c00: XOR EAX,EAX` / `0x140068c02: RET` (2 instructions, 3 bytes) — **always returns 0** — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:980

## 4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / 1. Worker thread procedure (the pop loop)
- Chain, all inside the job-manager module (`0x1400c....`): — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:981
- `FUN_1400ca400  (per pool-entry: start one OS thread)     0x1400ca400..0x1400ca5ee` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:982
- `-> thread body  FUN_1400caca0                         0x1400caca0..0x1400cad09` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:983
- `-> work loop FUN_1400cbca0                       0x1400cbca0..0x1400cc0fb` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:984
- `-> execute  FUN_1400ca810                   0x1400ca810..0x1400ca9f7` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:985
- `0x1400ca482  pcStack_a0 = FUN_1400caca0` (thread entry point stored into the std::thread wrapper allocated at `0x1400ca47x`, size 0x80) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:986
- `0x1400ca4xx` stores `poolEntry+0x18 = wrapper` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:987
- `SetThreadPriority` via `DAT_144ec9468(thread, DAT_14504d2b0[pool+0x10])` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:988
- `SetThreadAffinityMask` via `DAT_144ec9478(thread, pool+0x8 << entryIndex)` (with `pool+0x8 == -1` short-circuit to `-1`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:989
- while (*(char*)(jobMgr + 0x1374) == '\0')          // 0x1400caca0..0x1400cacb0 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:990
- `jobMgr+0x1374` is the "shut down" byte set by `FUN_1400c93b0` (`0x1400c93b0..0x1400c95d7`, `LOCK; param_1[0x1374]=1`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:991
- `poolEntry+0x00` = priority (rejected if `> 7`, `0x1400cbcb2`), `poolEntry+0x08` = this worker's logical mask bit — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:992
- `lVar10 = *(jobMgr + 0x20 + id*8)` = job object; skip unless `(job->mask(+0x8) & ownBit) != 0` (`0x1400cbcbf`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:993
- lock `job+0x20`, then either pop the `job+0x50` vector (`FUN_1400cb160`) or take the next element of the ring at `job+0x28` (`job+0x30` table, `job+0x38` mask, `job+0x40` cursor, `job+0x48` count) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:994
- `0x1400cc0af  CALL 0x1400ca810` (RCX=jobMgr, RDX=descriptor, R8=job) — **this is the execution** — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:995
- `0x1400cc0b4  MOV RDX,[R13+0x40]` then `0x1400cc0c9  CALL 0x1400d2090` (signal global barrier) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:996
- idle path: `0x1400cc08c  CALL 0x1400d2100(poolEvent = pool+0x1d8, ownBit \| 1<<62)` and `0x1400cc098 CALL 0x1400d2100(jobMgr+0x10, ownBit \| 1<<62)` — see §3. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:997
- `FUN_1400d2100(event, mask)` `0x1400d2100..0x1400d217b` = **wait**: loop `while ((event->bits(+0x40) & mask) == 0) cv_wait(event+0x30, event+0x8, 10ms);` then clear the waited bits if `event+0x38 == 0`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:998
- `FUN_1400d2090(event, mask)` `0x1400d2090..0x1400d20f9` = **signal**: `event->bits \|= mask; cv_notify_all(event+0x30)`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:999
- `DAT_144ec9650` = condition-variable notify (referenced from `0x1400ca39c`, `0x1400cc0xx`, `0x1400c905c`, ...); `DAT_144ec95d0/0x144ec95e0` = lock/unlock; `DAT_144ec9648` = cv wait with timeout. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1000

## 4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / 2. What the worker calls with (arg1, arg2) — proof
- `arg1` is the object submitted by `FUN_1400ca070` (`0x1400ca070..0x1400ca1bb`): — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1001
- `0x1400ca167  lVar5 = FUN_1400cc820(jobMgr+0x1310)` (descriptor allocator) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1002
- `0x1400ca184  FUN_1400ca250(jobMgr, jobObj, descriptor)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1003
- `arg1` for the render jobs is `DAT_1462d7748` (see `0x141c42017  MOV R8,RBX` with RBX = engine, and `0x141c4202c  CALL 0x1400ca070`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1004
- string evidence: `rd3d::CRenderEngine::Create` @ `0x1451e48b0`, `rd3d::CRenderEngine::BeginFrame` @ `0x1451e4a40`, `rd3d::CRenderEngine::DefineRenderPassIO` @ `0x1451e3d70` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1005
- +0x00 · `0x141c37a70` · deleting dtor (pairs with `FUN_141c37ab0`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1006
- Cross-check: `ExecutePassList` is never called directly anywhere — `xref 141c42170` returns only data references (`0x1451f18d0` = this vtable slot, plus `0x1451f3fc8`, `0x1451f5648`, `0x145b00e1c/2c/48`). So the only ways it can run are via `vtable+0x10`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1007
- The same slot is also invoked by the **main thread**, directly, at `0x141c4204f` (`CALL [RAX+0x10]`, `RAX = *(RBX)` = engine vtable, `RDX = *(*[RBX+0x330])` = pass context 0) inside `FUN_141c41f80` (see §4). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1008
- What `ExecutePassList` does (`FUN_141c42170`, `0x141c42170..0x141c423ce`): — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1009
- `0x141c42170+` `lVar11 = TLS; *(TLS+0x1560) = param_2` (current pass context per thread) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1010
- iterate `[ctx+0x10, ctx+0x18)` = `std::vector<pass*>` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1011
- if true: walk the engine's per-pass batch vector `(*(engine+0x318))[p->[0x08]]` of 0x20-byte items; per item: `obj = *(engine + 0x230 + item[0]*8)`; if `obj && obj->vtable[8]() != 0` then `(*(item+8))(*(item+0x10))` — i.e. replay the recorded draw call — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1012
- `FUN_141c423d0` (`0x141c423d0..0x141c425f1`) is the identical single-pass body, used for the main-thread-only passes (see §4). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1013

## 4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / 3. Why `vtable+0x20` is called, and where the real wake-up is
- The same predicate is consulted by the worker when both containers are non-empty: `0x1400cbe..` calls `(**(code**)(**(longlong**)(**(longlong**)(job+0x50) + 0x10) + 0x20))()` and prefers the vector when the result is `> 0`. With the constant 0 stub, the vector path is dead for render jobs. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1014
- `0x1400ca2f5..`: if `vector.size + *(job+0x48) != 1` -> return (someone already signalled) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1015
- lock `pool+0x1e0` (the pool mutex; `jobMgr + prio*0x1f0 + 0x520`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1016
- `lVar5 = *(jobMgr + prio*0x1f0 + 0x518)` = `pool+0x1d8` = the per-pool **"Process Event"** created in `FUN_1400c8aa0` (`0x1400c8aa0..0x1400c8b2a`, `FUN_1443f16a0(name,"Process Event")`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1017
- `event->bits(+0x40) \|= job->mask(+0x8)`; then `DAT_144ec9650(event+0x30)` (cv notify) unless `event+0x38 != 0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1018
- unlock; then, if `job+0x18` (the job's completion event) has `+0x38 != 0`, clear its bit 0 (`& ~1`) so the waiter will block again for the next batch — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1019
- A worker sleeping in `FUN_1400d2100(pool+0x1d8, ownBit\|1<<62)` wakes **only** if its own logical bit was OR-ed in, i.e. only the worker whose bit matches `job->mask` wakes. `1<<62` is the shutdown/wake-all bit (`FUN_1400c93b0` ORs `0x4000000000000000` into all pool events and the global barrier, `0x1400c9419`, `0x1400c9460`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1020
- The main thread's completion wait is a different event: `FUN_1400c9fe0(jobMgr, id)` (`0x1400c9fe0..0x1400ca061`) spins on `job->[0x18]` bit 0 with 10 ms cv waits, then clears bit 0. Bit 0 is set by `FUN_1400ca810` at `0x1400ca957..` when `job+0x14 == 0 && job+0x48 == 0 && job+0x50 == job+0x58` (nothing in flight, nothing queued). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1021
- One caveat path: `FUN_1400ca810` can forward a descriptor instead of running it, if `DAT_1462bc230 != 0 && *DAT_1462bc230 == 0` and the descriptor's owning thread id (from `FUN_1400d2c10`) differs from `GetCurrentThreadId()` — then `FUN_1400cc100(jobMgr, descriptor)` is called (`0x1400ca8xx`). This "run on owner thread" feature is only active when that global is configured; the renderer never sets it. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1022

## 4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / Pool layout
- `FUN_1400c8fb0` (`0x1400c8fb0..0x1400c93a5`, job-manager init) builds 8 pools of `0x1f0` bytes at `jobMgr+0x340+i*0x1f0` (array destructor at `0x1400c8f2a` proves stride 0x1f0, count 8). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1023
- `+0x00` configured worker count, `+0x08` affinity mask (init `-1`), `+0x10` thread-priority class index, `+0x18` OR of all worker bits, `+0x20` index of the pool's first worker (shift), `+0x28/+0x30` `std::vector<poolEntry>` of 0x20-byte entries, `+0x40` array of 100 job ids (init to 100 = invalid, `FUN_1400cad60`), `+0x1d0` id count, `+0x1d8` "Process Event", `+0x1e0` mutex, `+0x1e8` counter, `+0x1f0`... (next pool) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1024
- entry: `+0x00` priority, `+0x08` logical mask bit `1<<globalWorkerIndex`, `+0x10` thread id, `+0x18` thread wrapper — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1025
- 0 · +0x340 · `min(3, hw)` · 3 · `0x1400c90dc..0x1400c90eb` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1026
- 1 · +0x530 · 4 · 2 · `0x1400c90f0..0x1400c9100` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1027
- 2 · +0x720 · 1 · 4 · `0x1400c9105..0x1400c9115` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1028
- 3 · +0x910 · 1 · 3 · `0x1400c911a..0x1400c912a` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1029
- 4 · +0xb00 · 1 · 3 · `0x1400c912f..0x1400c913f` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1030
- 5 · +0xcf0 · `max(3, hw-4)` · 3 · `0x1400c9144..0x1400c9153` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1031
- 6 · +0xee0 · 1 · 6 · `0x1400c9158..0x1400c9168` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1032
- **7** · **+0x10d0** · **4** · **5** · **`0x1400c916d..0x1400c917d`** — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1033
- (`hw` = logical processors, from the SYSTEM_INFO at `0x1400c908a`/`0x1400c90bb`, field `+0x20`.) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1034
- `FUN_1400ca5f0` (`0x1400ca5f0..0x1400ca80c`) only *raises* a pool whose configured count is <1 to `hw` and then trims the largest pool until the total is <= 62 — pool 7 is never touched because it is configured to 4. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1035
- => **priority 7 has exactly 4 OS worker threads** (spawned by `FUN_1400ca400` from `FUN_1400c8fb0`'s per-entry loop at `0x1400c91a5..`, the "adopt current thread" branch is taken only for priority 6, entry 0). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1036

## 4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / Job -> worker binding
- Job object (`0x70` bytes, `FUN_1400c9920` `0x1400c9920..0x1400c9b34`): `+0x00` id, `+0x04` priority, `+0x08` mask, `+0x10` owner thread id (prio 6 only), `+0x18` completion event, `+0x20` mutex, `+0x28` ring, `+0x50` vector. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1037
- `pool+0x18` is the OR of all `1<<globalIndex` bits and `pool+0x20` is the pool's first global index (`0x1400c8fb0`, `plVar9[-3] \|= 1<<uVar15`, `plVar9[-2] = uVar15`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1038
- => the four jobs created with masks 1/2/4/8 land on bits `shift+0..shift+3`, i.e. **job i is bound to worker i of pool 7** — 4 distinct threads, running 4 pass contexts simultaneously. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1039

## 4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / Main thread
- `FUN_141c41f80` (`0x141c41f80..0x141c42162`) is the parallel frame path, called from `FUN_141c412f0` at `0x141c41520` (only when `*(engine+0x300) & 1 != 0`, else the frame is not rendered / passes go through the per-pass path). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1040
- `0x141c41fdb  CMP dword [RBX+0x378],-1` / `0x141c41fe8  TEST byte [RBX+0xe4],0x40` — bail out of the parallel path if no job ids or if the "no MT rendering" flag is set. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1041
- `0x141c42010..0x141c4202c`: 4x `FUN_1400ca070(jobMgr, id[i], engine, ctx[i+2], 0)`; `R14` starts at `0x10` and `R9 = *(RBX+0x330)` (ctx vector data), so arg2 = **ctx[2], ctx[3], ctx[4], ctx[5]**. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1042
- `0x141c4203f..0x141c4204f`: the **main thread executes ctx[0] itself** via `CALL [RAX+0x10]` = `ExecutePassList(engine, ctx[0])`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1043
- `0x141c42060..0x141c42069`: 4x `FUN_1400c9fe0(jobMgr, id[i])` — the main thread blocks until each job's completion event fires. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1044
- Afterwards (`0x141c42078..`): passes listed in `engine+0x360/+0x368` (`vector<int>`) are run **sequentially on the main thread** by `FUN_141c423d0` (`0x141c423d0`) when the parallel path was skipped. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1045
- => the main thread is **not** a pool-7 worker. It participates as a worker only for priority 6 (entry 0), and only when the `jobMgr+0` config byte is non-zero (`FUN_1400c8fb0`, the `(iVar5 != 6) \|\| (uVar10 != 0)` branch at `0x1400c919x`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1046
- Job-id creation (given, re-confirmed): `0x141c3f7b0`, loop calling `FUN_1400c9920(DAT_1462bc210, 7, uVar12)` with `uVar12` shifted left each iteration from 1 (=> 1,2,4,8), storing 4 ints at `engine+0x378`; guarded by `(engine+0x8) in {1,2}` and `(engine+0xe4 & 0x40) == 0`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1047

## 4.E2 Evidence — job worker threads (source `anno1800/archive/testings/AGENT-JOB.md`) / UNKNOWN (not provable from what I examined)
- 1. **Pass context index 1** — never dispatched (`0x141c42010` starts at ctx[2]) and never executed inline (`0x141c4204f` uses ctx[0]). `FUN_141c412f0` (`0x141c412f0..0x141c41ac5`) only calls `vtable+0x30` on every element of the ctx vector near the end of its body. Nothing I found executes ctx[1]. UNKNOWN who does. — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1048
- 2. **`descriptor+0x40`** read at `0x1400cc0b4` (`MOV RDX,[R13+0x40]`) and used as the mask for signalling the global barrier `jobMgr+0x10`. The descriptor pool `FUN_1400cc820` (`0x1400cc820..0x1400cc8e3`) allocates **0x28-byte** nodes (stride 5 qwords: `puVar4 + 5`), and `FUN_1400ca070` only initialises `+0x00/+0x08/+0x10/+0x18/+0x20`. So `+0x40` lies outside the descriptor layout — its origin/meaning is UNKNOWN (possibly a benign over-read of the next node's `arg2`). — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1049
- 3. **Purpose of the global barrier** `jobMgr+0x10` ("Scheduler Job Queues Barrier Event", created `0x1400c8fb0`, bits pre-set to `0x3fffffffffffffff` at `0x1400c9045`). Workers wait on it (`0x1400cc098`) and signal it after each job (`0x1400cc0c9`). The rendezvous semantics beyond "wait for bit set" are UNKNOWN. — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1050
- 4. **Meaning of `jobMgr+0x0` / `jobMgr+0x1`** config bytes (`*(undefined2*)DAT_1462bc210 = *param_2` at `0x1400c8fb0` start): `+0` gates "main thread becomes priority-6 worker 0", `+1` selects the pool-size formula. Exact source of the config UNKNOWN. — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1051

## 4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`)
- All addresses are image-base-relative VA in `Anno1800.exe` (Ghidra project `ghproj_passbind`). — [LEAD (old doc, unconfirmed; tooling path)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1057

## 4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 0. Correction to the task premise (important)
- `ID3D12CommandQueue::ExecuteCommandLists` is **not** at `[queue+0x48]` in this binary. Every D3D12 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1058
- `ID3D12Device::CreateCommandQueue` (0x38) · **0x40** · `FUN_141d43e70` (CCommandQueue12::Create) calls `[device+0x1f8]->vtbl[0x40]` with `{Type,Priority,Flags,NodeMask}` desc + `IID_ID3D12CommandQueue` (GUID at `0x1451f3c78` = `0ec870a6-5d7e-4c22-8cfc-5baae07616ed`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1059
- `ID3D12Device::CreateCommandList` (0x58) · **0x60** · `FUN_141d43980` (CCommandList12::Create) calls `[device+0x1f8]->vtbl[0x60]` with `(1, listType, pAllocator, NULL, riid, ppList)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1060
- `ID3D12GraphicsCommandList::Close` (0x40) · **0x48** · `0x141d56bf6`, `0x141d563bf` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1061
- `ID3D12GraphicsCommandList::Reset` (0x48) · **0x50** · `0x141d56dce` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1062
- `ID3D12Fence::SetEventOnCompletion` (0x40) · **0x48** · `0x141d5645a` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1063
- `ID3D12Fence::GetCompletedValue` (0x38) · **0x40** · `FUN_141d56480` (`[queue+0x18]->vtbl[0x40]` result stored to `queue+0x20`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1064

## 4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 1a. Batch path — `FUN_141d56a60` (0x141d56a60..0x141d56f8a)
- `0x141d56c7b`). Its elements are the **raw `ID3D12GraphicsCommandList*`** taken from each — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1065
- context's `ctx+0x1a8` (pushed at `FUN_141d56a60`, decomp: `lStackX_8 = plVar2[0x35]`, i.e. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1066
- `*(ctx+0x1a8)`; `ctx+0x1a8` is the list pointer written by `CCommandList12::Create` — see §2). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1067
- **Count:** number of *dirty* contexts of one queue type, i.e. `(DAT_146421ae0-DAT_146421ad8)/8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1068
- (`0x141d56c99`). A context is dirty when `*(int*)(ctx+0x1c0) != 0` (counter bumped by every — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1069
- state-setting context method, e.g. `FUN_141d39400`, `FUN_141d394b0`, `FUN_141d395a0`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1070
- `FUN_141d39600` all do `*(int*)(param_1+0x1c0) += 1`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1071

## 4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 1b. Single path — `FUN_141d56350` (0x141d56350..0x141d5647f)
- `(**(*plVar3 + 0x50))(plVar3, 1, &lStackX_10)` — call site hit at **0x141d563f1** (`ff 50 50`), — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1072
- So: `ExecuteCommandLists(1, &list)` for exactly one context, then `Signal` (`[queue+0x70]`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1073
- `0x141d56450` area) and, when the caller's flag is set, `SetEventOnCompletion(fence,value,handle)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1074
- at **0x141d5645a** followed by `WaitForSingleObject(handle, INFINITE)` (`(*DAT_144ec9448)(lVar2,0xffffffff)`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1075

## 4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 1c. Who drives it — `FUN_141d56480` (0x141d56480..0x141d56a53) = "flush all queues"
- table at `0x1451f3590` (entry `+0x20` of the table at `0x1451f3570`, whose `+0x08` entry is the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1076
- context factory `FUN_141d56230` and whose `+0x18` entry is `FUN_141d56350`) — i.e. it is reached — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1077

## 4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 2. One command list per context, not a global pool
- `CCommandList12` is an **inline sub-object of the command context**, at `ctx+0x1a0`: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1078
- `this[+0x10]`/`this[+0x18]` (`ctx+0x1b0`/`ctx+0x1b8`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1079
- The context's init (`FUN_141d38e70`, body 0x141d38e70..0x141d38fa8, vtable slot `+0x08` of the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1080
- It also stores the allocator at `ctx+0x1c8` and the queue by type from `device+0xb8`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1081
- `0x141d388d0`: `*param_1 = &PTR_FUN_1451f3d10`); object size is `0x9508` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1082
- (`FUN_141d56230` = `FUN_1443d5968(0x9508)` + `FUN_141d388d0`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1083
- context's `+0x08` vtable slot. The 6 objects at `DAT_1462d7748+0x330` are iterated as a separate — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1084
- RenderEngine.cpp:0x682): `for (puVar10 = *(lVar7+0x330); puVar10 != *(lVar7+0x338); ++puVar10) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1085
- **Reset and reused** (`0x141d56dce`, `0x141d56dd1`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1086

## 4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 3. Where lists are Closed and Reset (reuse)
- (`0x141d56d5c`–`0x141d56d6b`) and from the two allocator pools `device+0x558` (type 2/compute) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1087
- and `device+0x590` (other) at `0x141d56d34`–`0x141d56d4d` — matching the established — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1088
- Context-state reset for a new recording: `FUN_141d392c0` (context vtable `+0x38`) clears the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1089

## 4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 4. Submission order
- 1. Iterate the device's context vector in **vector order**: `0x141d565ea MOV R14,[RDI+0xe8]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1090
- (begin) / `0x141d565db MOV R8,[RDI+0xf0]` (end), loop head `0x141d56610 MOV RBP,[R14]`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1091
- 2. For each context, append it to the batch of its queue type: `DAT_146421a70 + type*0x18` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1092
- (4 vectors of 0x18 bytes; constructed at `0x141d565af`–`0x141d565c5`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1093
- `FUN_1443d612c(&DAT_146421a70,0x18,4,...)`, `MOV EBP,0x4`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1094
- (`0x141d56626`/`0x141d56650`/`0x141d56654 CMP R12D,ECX`), flush the dependency type's batch — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1095
- `0x141d566da MOV RCX,[RDI+0xb8]` (queue array), `0x141d566f5 MOV RDX,[RDX+0x18]` (dependency — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1096
- fence), then `(**(code **)(*plVar5 + 0x78))(plVar5,lVar8,uVar6)` (decomp) = `Wait(fence,value)`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1097

## 4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / 5. Does CCommandQueue12 have a Submit/Execute method?
- `*(int*)this = type` (+0x0), the `ID3D12CommandQueue*` at +0x8, and initializes the fence — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1098
- sub-object at +0x10 via `FUN_141d44390(this+0x10, type)`; the `ID3D12Fence*` lives at — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1099
- `queue+0x18`, the signal counter at `queue+0x28`/`queue+0x30`, the event pool at `queue+0x38` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1100
- (all read at `0x141d56ce3`, `0x141d56cd4`, `0x141d566f5`, `0x141d5645a`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1101
- `FUN_141d56350` — submit one context (Close + `ExecuteCommandLists(1,&l)` + Signal [+ optional — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1102
- `ctx+0x1a8`; then `ExecuteCommandLists(count, vector.data())` on `queue[N].+0x8`, `Signal` the fence, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1103

## 4.E3 Evidence — GPU submit (CCommandManager12) (source `anno1800/archive/testings/AGENT-SUBMIT.md`) / UNKNOWN (and what evidence is missing)
- xrefs** (`xref 141d56230` → only the data entry `0x1451f3578`), and `0x141d56230` is the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1104
- only allocator of the `0x9508` context object (a byte scan for `08950000` → 6 hits, only — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1105
- `mov rax,[rax]; call [rax+0x20]` (`488b00ff5020`) found only 5 hits, none in the rd3d range. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1106
- point at `0x141d392a0`/`0x141d392b0`, which Ghidra does not model as functions — possibly — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1107

## 5.1 Pass objects, pass 0 and pass 16 (digest; detail §5.E1 AGENT-PASS0)
- Pass class: 9 virtual slots + COL; `+0x08` pass id, `+0x0c` manager index (contract: sub id), `+0x0d` active, `+0x18` command list (§9.2). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1113
- Pass 0 vtable `0x1451fb550`, execute `vtable+0x28 = 0x141dab7f0`; `0x14004ee00` empty stub; `DAT_1462d7748+0x300` bit 0 and the `+0x360` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1114
- id vector gate passes; ids 0xc/0xf/0x11 dead; pass 16 execute `0x141dabae0`, activate `0x141dae2b0`. INFERRED unless quoted in §5.E1. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1115

## 5.2 The pass executor `ExecutePassList 0x141c42170` (contract C4, CONFIRMED)
- code: 141c421b0  MOV RDI,[RBX+0x10]        ; pass list begin — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1119
- code: 141c421b4  MOV RSI,[RBX+0x18]        ; end — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1120
- code: 141c421e0  MOV R12,[RDI]             ; pass — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1121
- code: 141c421ec  CMP byte [R12+0xd],0      ; enabled — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1122
- code: 141c42203  MOV RCX,[R12+0x18]        ; pass command list (§9.2) — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1123
- code: 141c4221f  MOV EDX,[R12+0x8]         ; pass kind id — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1124
- code: 141c42224  CALL [RAX+0x248]          ; cmdlist->bind(kind) — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1125
- code: 141c4222a / 141c42231 CALL [RAX+0x28]; pass->execute() -> bool — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1126
- code: 141c42234  TEST AL,AL / JZ next — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1127
- code: 141c42247  MOV R8,[RSP+0x60]         ; engine — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1128
- code: 141c4224c  MOV ECX,[R12+0x8] — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1129
- code: 141c42251  MOV RDX,[R8+0x318]        ; vector<recordVector*> indexed by pass kind — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1130
- code: 141c42258  MOV RAX,[R8+0x320] ; 141c4225f SAR 3 ; 141c42266 CMP / JNC — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1131
- code: 141c4226e  MOV R14,[RDX+RCX*8] — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1132
- code: 141c4227b / 141c42281  (end-begin)>>5   ; 0x20-byte records — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1133
- code: 141c422b7  MOVZX EAX,[RSI+RDI]       ; record+0 renderer index — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1134
- code: 141c422bb  MOV RCX,[R8+RAX*8+0x230]  ; renderer object — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1135
- code: 141c422cb  CALL [RAX+0x8]            ; renderer gate — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1136
- code: 141c422e1  MOV RAX,[RSI+RDI+0x10]    ; record+0x10 per-renderer data — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1137
- code: 141c422f8  CALL [RSI+RDI+0x8]        ; record+0x08 callback — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1138
- A pass is a **bind + state transition**; the draws are the 0x20-byte callback records registered by — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1141
- `RegisterPass 0x141c3d9f0` (`{u8 rendererIdx +0x00, fn +0x08, this +0x10, name +0x18}`, appended to `[[engine+0x348]…]`). — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1142
- One pass id can own many callbacks. — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1143
- Registration is append-only (70 `CALL 0x141c3d9f0` sites, one in a 4-iteration loop = 91 records, 15 pass ids — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1145
- `1,2,3,4,5,6,7,8,9,0xa,0xb,0xd,0xe,0x10,0x12`; **ADOPTED** from the inventory, spot-verified): — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1146
- `141c389cc LEA RAX,[0x1451e3940] "Dynamic vegetation generation"`, `141c389d6 LEA R9,[0x14004ee00]` (stub callback), — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1147
- `141c389e2 MOV EDX,0xe`, `141c389ea CALL 0x141c3d9f0`; `141c389ef [0x1451e3928] "Terrain (Z Pre-Pass)"`, `141c389f9 LEA R9,[0x141c39320]`, — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1148
- `141c38a05 MOV EDX,0xb`, `141c38a0d`; `141c38a12 [0x1451e3978] "Streets (Z Pre-Pass)"`, `141c38a1c LEA R9,[0x141c39330]`, — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1149
- `141c38a28`, `141c38a2d`, `141c38a30`. — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1150
- Pass objects live in an **id-indexed array at `engine+0x348`**: builder `FUN_141c37c30` (805 instructions) allocates — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1152
- `0xf8` bytes per pass, `*pass = &UNK_1451fb6e0`, `pass->vtable[8](pass,id,subId)`, and writes `[engine+0x348]+8·id` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1153
- (`+0x70` id 0x0e sub 0x0e; `+0x58` id 0x0b sub 0x25; `+0x68` id 0x0d sub 0x14 with `+0x48/+0x50` aliased; `+0x90` id 0x12 — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1154
- sub 0x25; `+0x10..+0x40`, `+0x80` ids 2..8, 0x10). Creation order (14, 11, 13, 18, …) ≠ frame order; ascending-id frame — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1155
- order is **INFERRED** (no comparator). Registration ordinals that matter: 2-7 Z pre-pass, 8 SDSM analysis, 16-22 shadow — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1156
- casters, 23-27 reflection, 28 main group (15 sub-steps), then SSAO, particles, water, post. Within one pass id, — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1157
- registration order = draw order. — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1158

## 5.3 `RegisterPasses 0x141c389b0` — the 70 registrations (source: `engine/ENGINE-PASS-INVENTORY.md`, 2026-11-08)
- Produced in `ghproj_renderers` (read-only) with corpus `renderer.c:37049-37127` (decompiled body of `0x141c389b0`), — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1161
- `rg "FUN_141c3d9f0\("` → 71 hits (1 definition + 70 calls), scripts `passinv.py`..`passinv4.py`, evidence files — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1162
- `passinv.dis` (516 instructions), `passinv.out`, `passinv2.out`, `passinv3.out`, `passinv_callbacks.json`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1163
- `passinv_targets.json` (59 callback functions created in memory only; `FUN_141de4c10` and `FUN_141e3b250` are the two — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1164
- scene-walk helpers). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1165
- **PROVEN:** `xrefs_to(0x141c3d9f0) = 73` = 70 CALLs `0x141c389ea .. 0x141c392f4` (all inside `0x141c389b0`) + 3 DATA from — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1167
- `0x145b002bc`, `0x145b002f8`, `0x159b2b8b4` (unwind records — by address only, O-12). Loop: — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1168
- `0x141c38bd5 MOV EDI,4`, `0x141c38be1 MOV ESI,EDI`, `0x141c38c00 LEA R9,[0x141c39400]`, `0x141c38c0f MOV EDX,EDI` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1169
- (passId 4..7), `0x141c38cbd INC EDI`, `0x141c38cbf SUB RSI,1`, `0x141c38cc3 JNZ 0x141c38c00` → 70 − 7 + 28 = 91 records. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1170
- `RegisterPass(engine, int passId, byte rendererIdx, void* callback, char* name)` `0x141c3d9f0` (**PROVEN**): returns if — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1172
- `(engine+0x350 − engine+0x348)>>3 <= passId`; gets per-renderer pass data from `[engine+0x230+idx*8]->vtable[0x80]()` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1173
- (returns if null); stores `[data+8] = [engine+0x348]+passId*8`; record `{+0x00 u8 rendererIdx, +0x08 callback, +0x10 data, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1174
- +0x18 name}`, appended `+= 0x20`. Consequences: `rendererIdx` indexes the 26 renderer slots `engine+0x230..+0x300`; — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1175
- registration order = within-pass order (no sort); a registration is silently dropped if `passId >= passCount` or the — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1176
- renderer's `vtable+0x80` returns null. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1177
- Name strings are single-byte ASCII (ASCII scan finds all 70, UTF-16 none): e.g. `1451e3940 'Dynamic vegetation generation'`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1179
- `1451e3ee8 'SSAO'`, `145075338 'Terrain'`, `1451e3ff8 'Underwater'`, `145059280 'Debug'`, `14507b7ac 'GUI'`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1180
- `1451e4060 'Sky (after opaque)'`; the five shown as `&DAT_…` were just undefined strings (`ENGINE-ATMOSPHERE-IMPL.md` §4 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1181
- had them as unnamed `LAB_…`/`DAT_…`). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1182
- 15 pass ids are used: `1,2,3,4,5,6,7,8,9,0xa,0xb,0xd,0xe,0x10,0x12`; none uses `0`, `0xc`, `0xf`, `0x11`, `0x13`+. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1184
- `FUN_141c37c30` creates pass objects for `0..0xb,0xd,0xe,0x10,0x12` (`ENGINE-PRIORITY.md` §3/§4); line 14 `= 0xe`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1185
- line 129 `= 0x12` (compute/SSAO), line 295 `CONCAT44(..,0x10)` (ocean). No record is orphaned. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1186
- Legend: ours = viewer status (`MISSING`/`PARTIAL`). # = continuous index 1..70 in render order. Callback `a → b` = thunk → body. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1188
- #: 1 · pass: 0xe veg · name: Dynamic vegetation generation · r: 2 · callback: `0x14004ee00` (`RET 0x0`, `_guard_check_icall`; `disasm 14004ee00 14004ee20`) · name str: `0x1451e3940` · what it does: submits nothing · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1192
- #: 2 · pass: 0xb Z · name: Terrain (Z Pre-Pass) · r: 1 · callback: `0x141c39320` → `0x141de4180` · name str: `0x1451e3928` · what it does: if engine `+0x310` bit 15 clear: `FUN_141de4c10(p,2,6)`, `(p,0,5)`, `(p,1,5)`; group→renderer (0 models,1 terrain,2 props) INFERRED · ours: MISSING — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1193
- #: 3 · pass: 0xb · name: Streets (Z Pre-Pass) · r: 3 · callback: `0x141c39330` → `0x141dcb800(p,1)` · name str: `0x1451e3978` · what it does: streets mode 1, 1592-byte body · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1194
- #: 4 · pass: 0xb · name: Decals (Z Pre-Pass) · r: 4 · callback: `0x141c39340` → `0x141ccdf00` · name str: `0x1451e3960` · what it does: reads per-view flags `DAT_145202bb0[index]` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1195
- #: 5 · pass: 0xb · name: CutOut (Z Pre-Pass) · r: 0 · callback: `0x141c39350` → `0x141ed5410` · name str: `0x1451e39a8` · what it does: model mode `(flags>>1)&1` (alpha test) · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1196
- #: 6 · pass: 0xb · name: Model (Z Pre-Pass) · r: 0 · callback: `0x141c39360` → `0x141ed5e10` · name str: `0x1451e3990` · what it does: model mode 5, gated `flags & 0x8000 == 0` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1197
- #: 7 · pass: 0xb · name: Props (Z Pre-Pass) · r: 2 · callback: `0x141c39370` → `0x141f07ce0` · name str: `0x1451e39e0` · what it does: props mode 2, then `FUN_141f08710` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1198
- #: 8 · pass: 0xd · name: SDSM Screen-Space Analysis · r: 24 · callback: `0x141c39380` → `0x141dc1350` · name str: `0x1451e39c0` · what it does: 2518 bytes; cascade analysis from depth · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1199
- #: 9 · pass: 9 · name: Wave Particles · r: 10 · callback: `0x141c39390` → `0x141edfa10(p,1)` · name str: `0x1451e3a10` · what it does: particle layer 1 (layers 0..3) · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1200
- #: 10 · pass: 0xa SSR · name: Model SSR (Z Pre-Pass) · r: 0 · callback: `0x141c393a0` → `0x141ed6170` · name str: `0x1451e39f8` · what it does: model mode 3 · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1201
- #: 11 · pass: 0xa · name: Model SSR · r: 0 · callback: `0x141c393b0` → `0x141ed5fd0` · name str: `0x1451e3a38` · what it does: model mode 2 · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1202
- #: 12 · pass: 0xa · name: Inland Water SSR · r: 9 · callback: `0x141c393c0` → `0x141e42360` · name str: `0x1451e3a20` · what it does: 3 inland sets, `FUN_141e42910(p,set,4)` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1203
- #: 13 · pass: 0x12 compute · name: Water FFT simulation · r: 8 · callback: `0x141c393d0` → `0x141d1a1b0` · name str: `0x1451e3ec0` · what it does: gated on `DAT_1462bc748+0x4658/+0x4660` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1204
- #: 14 · pass: 0x12 · name: Physical waves simulation · r: 8 · callback: `0x141c393e0` → `0x141ec5540(DAT_1462bc748)` · name str: `0x1451e3ea0` · what it does: needs buffers `+0xd0/+0xd8` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1205
- #: 15 · pass: 0x12 · name: **SSAO** · r: 7 · callback: `0x141c393f0` → `0x141dc28d0` · name str: `0x1451e3ee8` · what it does: 1805 bytes, compute; gated `PTR_1462bc5e8->unknown_0E8[0x3c]` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1206
- #: 16 · pass: 4..7 shadow · name: Terrain Shadow · r: 1 · callback: `0x141c39400` · name str: `0x1451e3ed8` · what it does: gated `DAT_1462bc5e8+0x119`; `FUN_141de4c10(p,6,4)`, `(p,5,3)` · ours: PARTIAL — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1207
- #: 17 · pass: 4..7 · name: CutOut Shadow · r: 0 · callback: `0x141c39450` → `0x141ed55c0` · name str: `0x1451e3f00` · what it does: model mode 2 · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1208
- #: 18 · pass: 4..7 · name: Cloth Shadow · r: 5 · callback: `0x141c39460` → `0x141c826d0` · name str: `0x1451e3ef0` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1209
- #: 19 · pass: 4..7 · name: Physics Shadow · r: 18 · callback: `0x141c39470` → `0x141ee2ea0` · name str: `0x1451e3f20` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1210
- #: 20 · pass: 4..7 · name: Ghost Shadows · r: 16 · callback: `0x141c39480` · name str: `0x1451e3f10` · what it does: gated `p+0x10`; `FUN_141e3b250(p,0xe)`, `(p,0x13)` from ghost table `DAT_1462bc6c0` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1211
- #: 21 · pass: 4..7 · name: Model Shadow · r: 0 · callback: `0x141c394c0` → `0x141ed5290` · name str: `0x1451e3f40` · what it does: §9.2 · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1212
- #: 22 · pass: 4..7 · name: Props Shadow · r: 2 · callback: `0x141c394d0` → `0x141f07920` · name str: `0x1451e3f30` · what it does: §9.2 · ours: PARTIAL — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1213
- #: 23 · pass: 8 refl · name: Model Reflection · r: 0 · callback: `0x141c394e0` → `0x141ed5910` · name str: `0x1451e3f60` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1214
- #: 24 · pass: 8 · name: Prop Reflection · r: 2 · callback: `0x141c394f0` → `0x141f07c40` · name str: `0x1451e3f50` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1215
- #: 25 · pass: 8 · name: Terrain Reflection · r: 1 · callback: `0x141c39500` · name str: `0x1451e3f90` · what it does: `FUN_141de4c10(p,3,7)`, `(p,4,8)` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1216
- #: 26 · pass: 8 · name: Cloth Reflection · r: 5 · callback: `0x141c39530` → `0x141c82610` · name str: `0x1451e3f78` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1217
- #: 27 · pass: 8 · name: Particle Reflection · r: 10 · callback: `0x141c39540` → `0x141edfa10(p,0)` · name str: `0x1451e3fc0` · what it does: layer 0 · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1218
- #: 28 · pass: 2 opaque/1 · name: **Terrain** · r: 1 · callback: `0x141c39550` · name str: `0x145075338` · what it does: `FUN_141de4c10(p,2,2)`, `(p,0,0)`, `(p,1,1)`; group identity INFERRED · ours: PARTIAL — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1219
- #: 29 · pass: 2/2 · name: Decals before Streets · r: 4 · callback: `0x141c39590` → `0x141ccdd80` · name str: `0x1451e3fa8` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1220
- #: 30 · pass: 2/3 · name: Streets · r: 3 · callback: `0x141c395a0` → `0x141dcb800(p,2)` · name str: `0x145102b40` · what it does: mode 2 · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1221
- #: 31 · pass: 2/4 · name: Decals after Streets · r: 4 · callback: `0x141c395b0` → `0x141ccde40` · name str: `0x1451e3fe0` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1222
- #: 32 · pass: 2/5 · name: **Debug** · r: 15 · callback: `0x141c395c0` · name str: `0x145059280` · what it does: `FUN_141ccc3e0(p,0)`, `FUN_141ccc760(p,0)` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1223
- #: 33 · pass: 2/6 · name: Models · r: 0 · callback: `0x141c395e0` → `0x141ed5760` · name str: `0x1451e3fd4` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1224
- #: 34 · pass: 2/7 · name: Props · r: 2 · callback: `0x141c395f0` → `0x141f07a90` · name str: `0x1451f18ac` · ours: PARTIAL — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1225
- #: 35 · pass: 2/8 · name: Cloth · r: 5 · callback: `0x141c39600` → `0x141c82490` · name str: `0x1451e3814` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1226
- #: 36 · pass: 2/9 · name: Distance Cluster · r: 25 · callback: `0x141c39610` → `0x141cd48a0` · name str: `0x1451e4008` · what it does: nearest to an LOD pass · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1227
- #: 37 · pass: 2/10 · name: **Underwater** · r: 22 · callback: `0x141c39620` → `0x141def770` · name str: `0x1451e3ff8` · what it does: before sky and water · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1228
- #: 38 · pass: 2/11 · name: Physics · r: 18 · callback: `0x141c39630` → `0x141ee2f10` · name str: `0x1451e4038` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1229
- #: 39 · pass: 2/12 · name: Opaque Ghost Effects · r: 16 · callback: `0x141c39640` · name str: `0x1451e4020` · what it does: `FUN_141e3b250(p,0xd)`, `(p,2)` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1230
- #: 40 · pass: 2/13 · name: **Sky (after opaque)** · r: 11 · callback: `0x141c39680` → `0x141dc2670` · name str: `0x1451e4060` · what it does: bails if `FUN_141d894b0(DAT_1462bc6e8) == 4`; binds `DAT_1462bc710+8/+0x10` via `vtable+0x50` · ours: PARTIAL — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1231
- #: 41 · pass: 2/14 · name: Transparent Models before Water · r: 0 · callback: `0x141c39690` → `0x141ed5ab0` · name str: `0x1451e4040` · what it does: mode 6 if `flags & 0x20` else 0 · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1232
- #: 42 · pass: 2/15 · name: Early Particles · r: 10 · callback: `0x141c396a0` → `0x141edfa10(p,2)` · name str: `0x1451e40a0` · what it does: layer 2 · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1233
- #: 43 · pass: 2/16 · name: Opaque Arrows (e.g. under-water) · r: 20 · callback: `0x141c396b0` · name str: `0x1451e4078` · what it does: `FUN_141ed1380`, `FUN_141ed0cd0(p)`, `FUN_141ed1000(p)` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1234
- #: 44 · pass: 2/17 · name: **Copy Default** · r: 12 · callback: `0x141c396e0` → `0x141ee68f0` · name str: `0x1451e40c8` · what it does: colour+depth copy read by water · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1235
- #: 45 · pass: 0x10 ocean · name: Ocean water rendering · r: 8 · callback: `0x141c396f0` → `0x141d1a460` · name str: `0x1451e40b0` · what it does: 1449 bytes; bails on `== 4`; walks `DAT_1462bc748+0x4658`, `DAT_1462bc740+8`, `DAT_1462bc658+0x28` · ours: PARTIAL — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1236
- #: 46 · pass: 3 transp/1 · name: Render Inland Waters · r: 9 · callback: `0x141c39700` → `0x141e42270` · name str: `0x1451e40f0` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1237
- #: 47 · pass: 3/2 · name: Transparent Models · r: 0 · callback: `0x141c39710` → `0x141ed5c60` · name str: `0x1451e40d8` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1238
- #: 48 · pass: 3/3 · name: Transparent Props · r: 2 · callback: `0x141c39720` → `0x141f07b30` · name str: `0x1451e4120` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1239
- #: 49 · pass: 3/4 · name: Transparent Cloth · r: 5 · callback: `0x141c39730` → `0x141c82550` · name str: `0x1451e4108` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1240
- #: 50 · pass: 3/5 · name: Transparent Physics · r: 18 · callback: `0x141c39740` → `0x141ee2f80` · name str: `0x1451e3be8` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1241
- #: 51 · pass: 3/6 · name: Transparent Light Volumes · r: 14 · callback: `0x141c39750` → `0x141e49170` · name str: `0x1451e3bc8` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1242
- #: 52 · pass: 3/7 · name: Bind ReadOnly Depth · r: 12 · callback: `0x141c39760` → `0x141ee6af0` · name str: `0x1451e3c18` · what it does: read-only DSV · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1243
- #: 53 · pass: 3/8 · name: Render Water Effects · r: 8 · callback: `0x141c39770` → `0x141d1ba30` · name str: `0x1451e3c00` · what it does: at `DAT_1462bc5e0+0x70 == 1` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1244
- #: 54 · pass: 3/9 · name: Transparent Environment · r: 21 · callback: `0x141c39780` → `0x141e32790` · name str: `0x1451e3c50` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1245
- #: 55 · pass: 3/10 · name: Particles After Transparent · r: 10 · callback: `0x141c39790` → `0x141edfa10(p,3)` · name str: `0x1451e3c30` · what it does: layer 3 · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1246
- #: 56 · pass: 3/11 · name: Unbind ReadOnly Depth · r: 12 · callback: `0x141c397a0` → `0x141d9ee30` · name str: `0x1451e3c80` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1247
- #: 57 · pass: 3/12 · name: Ghost Transparent · r: 16 · callback: `0x141c397b0` → `0x141e3b140` · name str: `0x1451e3c68` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1248
- #: 58 · pass: 3/13 · name: Misc (Arrows etc.) · r: 20 · callback: `0x141c397c0` → `0x141ecf6c0` · name str: `0x1451e3cb0` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1249
- #: 59 · pass: 3/14 · name: Transparent Debug · r: 15 · callback: `0x141c397d0` · name str: `0x1451e3c98` · what it does: group 1 + `FUN_141ccd200(p)` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1250
- #: 60 · pass: 3/15 · name: BorderLine · r: 19 · callback: `0x141c39800` → `0x141c74a10` · name str: `0x1451e3cd8` · what it does: lists `DAT_1462bc6d0+0x98..+0xa8`, `+0xb0..+0xb8` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1251
- #: 61 · pass: 3/16 · name: Undiscovered · r: 23 · callback: `0x141c39810` → `0x141df23b0` · name str: `0x1451e3cc8` · what it does: `CUndiscoveredManager` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1252
- #: 62 · pass: 3/17 · name: Light Lens-Flares · r: 14 · callback: `0x141c39820` → `0x141e496a0` · name str: `0x1451e3d08` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1253
- #: 63 · pass: 3/18 · name: CloudLayer, Rain & Snow etc. · r: 21 · callback: `0x141c39830` · name str: `0x1451e3ce8` · what it does: gated `p+0x10`, `DAT_1462d7748+0x360`; `FUN_141e33860`, `FUN_141e33e60`, `FUN_141e34290`, `FUN_141e34820` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1254
- #: 64 · pass: 1 post/1 · name: Post Effects · r: 12 · callback: `0x141c39880` → `0x141ee6030` · name str: `0x1451e3d28` · what it does: 1634 bytes, `default.pfx` sequence · ours: PARTIAL — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1255
- #: 65 · pass: 1/2 · name: Phoenix · r: 17 · callback: `0x141c39890` → `0x141ee0ae0` · name str: `0x14504e730` · what it does: `CPhoenixRenderer`, 2809 bytes · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1256
- #: 66 · pass: 1/3 · name: **GUI** · r: 13 · callback: `0x141c398a0` → `0x141e3d590` · name str: `0x14507b7ac` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1257
- #: 67 · pass: 1/4 · name: ImGui · r: 13 · callback: `0x14004ee00` (`RET 0x0`) · name str: `0x1451e3d1c` · what it does: nothing · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1258
- #: 68 · pass: 1/5 · name: Post-GUI Post Effects · r: 12 · callback: `0x141c398b0` → `0x141ee66a0` · name str: `0x1451e3d58` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1259
- #: 69 · pass: 1/6 · name: Copy Depth After Transparent · r: 24 · callback: `0x141c398c0` → `0x141dc1d30` · name str: `0x1451e3d38` · what it does: `shadow.fx:CopyDepthAfterTransparent`; gated `DAT_1462bc718+0x204 == 4` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1260
- #: 70 · pass: 1/7 · name: Copy SSR Source Targets · r: 14 · callback: `0x141c398d0` → `0x141e4aa90(*(DAT_1462bc798+0x70))` · name str: `0x1451e3d98` · what it does: `posteffect_ssr.fx` · ours: MISSING — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1261
- Totals: 0xe 1/1, 0xb 6/6, 0xd 1/1, 9 1/1, 0xa 3/3, 0x12 3/3, 4..7 7/28, 8 5/5, 2 17/17 (sky = 13), 0x10 1/1, 3 18/18, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1263
- 1 7/7 → **70 sites / 91 records**. `ENGINE-ARCHITECTURE.md`'s "opaque ─ 21 / transparent ─ 19" is wrong (17/18), §C. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1264
- Renderer index map (INFERRED from names; 6 corroborated by engine class names; slot 6 unused): 0 Models, 1 Terrain, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1266
- 2 Props, 3 Streets, 4 Decals, 5 Cloth (`rd3d::CClothRenderer`), 6 —, 7 SSAO, 8 Water/Ocean (`water_ocean.fx`), 9 Inland — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1267
- water, 10 Particles (`rd3d::CParticleRenderer`), 11 Sky (`sky.fx`), 12 Framebuffer copy/post, 13 GUI, 14 Light — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1268
- volumes/flares, 15 Debug, 16 Ghost (`rd3d::CGhostObject`), 17 Phoenix (`rd3d::CPhoenixRenderer`), 18 Physics, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1269
- 19 Border lines, 20 Misc (`rd3d::CMiscRenderer`), 21 Environment/weather, 22 Underwater, 23 Undiscovered — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1270
- (`rd3d::CUndiscoveredManager`), 24 SDSM/depth copy, 25 Distance cluster. Method-body detail per renderer: §8. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1271
- Execution order: `0xe → 0xb → 0xd → 9 → 0xa → 0x12 → 4,5,6,7 → 8 → 2 → 0x10 → 3 → 1`; `FUN_141c37c30` builds the — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1273
- serial id vector `0, 14, 11, 13, 9, 10, 18, 4, 5, 6, 7, 8, 2, 16, 3, 1` (`ENGINE-PRIORITY.md` §4) → registration order == — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1274
- render order. Parallel mode (`ENGINE-PRIORITY.md` §3): `ctx[0]` main 10, 8, 9, 1; `ctx[2]` 2; `ctx[3]` 14, 18, 16, 3; — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1275
- `ctx[4]` 13, 11; `ctx[5]` 4..7. Cross-context GPU ordering **UNKNOWN** (O-10); see also §4.4 (job threads). — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1276
- Viewer state 2026-11-08 (`src/IslandEditor.Viewer/Rendering/Dx12Viewer.cs`, one command list, 2048² shadow map, no — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1278
- prepass): `DrawShadowPass` `6573` ↔ #16/#22 PARTIAL; terrain `6748-6756` ↔ #28; `DrawProps` `6768` ↔ #34; — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1279
- `DrawFailureMarkers` `6774` viewer-only; `DrawSky` `6780` ↔ #40 (`sky.fx` port with `cbScattering`, sparse cloud + night — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1280
- sky boxes; dense cloud box has no shipped texture); water quad `6795-6820` ↔ #45; `DrawPostEffects` `6828` ↔ #64 (six-draw — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1281
- bloom + tone map, dither, gamma, LUT); `DrawTextOverlay` `6833` viewer-only. **0/70 full, 7 partial (#16, #22, #28, #34, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1282
- #40, #45, #64), 63 missing.** (Line numbers are of that date and have moved.) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1283
- Corrections made by the inventory: `ENGINE-PRIORITY.md:99` record layout confirmed (`arg` = renderer `vtable+0x80` pass — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1285
- object); `ENGINE-PRIORITY.md:93` pass-list count — record vectors at `+0x318`, pass-object vector bounding `passId` at — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1286
- `+0x348..+0x350`. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1287
- Roadmap (inventory §7, as of 2026-11-08): (1) Z pre-pass #2-#7 first — callbacks above, modes 6/5/5 vs opaque 2/0/1, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1289
- shader side `terrain.fxh` `TerrainNormalsDepth`/`TerrainNormalsDepthDetailed` (`RTT_NORMALS`, `ENGINE-RENDERER.md:215`); — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1290
- (2) shadow #16-#22 (`ENGINE-SHADOWS.md`, `ENGINE-SHADOW-PASS.md`, `cLastFrameBlend`; viewer `Dx12Viewer.cs:6573`) → — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1291
- `ANNO1800-15-SHADOWS.md`; (3) reflections #23-#27 (renderers 0,2,1,5,10; feeds `cReflectionColorMap`/`cReflectionDepthMap` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1292
- in `constants_water.fxh`); (4) SSAO #15 (`DISABLE_SSAO_SAMPLING`, `cSunAO`, `ENGINE-PROP-SHADING.md:836`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1293
- `ENGINE-SHADOWS.md:485`, `data/shaders/fx/ambient_ssao.fx`, `FORMAT-INVENTORY.md:46`; needs a compute queue); (5) water — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1294
- #13/#14/#45/#46/#53 → `water/ANNO1800-WATER.md`; (6) copies #44/#69; (7) transparent #46-#63 with the #52/#56 read-only depth — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1295
- bracket; (8) post #64/#68 (`Dx12Viewer.cs:1124-1133` six draws; missing AA, DOF, god rays, motion blur, vignette, colorize, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1296
- CAS, SSR) → `ANNO1800-14-LIGHTING-ATMOSPHERE-POST.md`; (9) SDSM #8. **Not passes:** LOD/culling (inside the scene walk — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1297
- `FUN_141de4c10` over `DAT_1462bc670 + group*0x10`, `FUN_141de4da0` per node; none of the 70 names contains LOD/cull); — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1298
- terrain bake/splat (`ENGINE-TERRAIN-SURFACE.md`, `TERRAIN-BAKE.md` → `ANNO1800-10-TERRAIN-MATERIALS-BAKE-TINT.md`). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1299

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 0.1 The pass-object class layout (9 virtual slots + COL)
- A pass object is `malloc(0xf8)` (`FUN_1443d5968(0xf8)`), base ctor `FUN_141dace10` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1306
- (0x141dace10, installs vtable `0x1451fb4d8`), then the derived vtable is written over it. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1307
- +0x00 · 0x141dabbd0 · deleting dtor (`free(this,0xf8)` if flag&1) · body 0x141dabbd0..0x141dabc31 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1308
- +0x08 · 0x141dab710 · `Init(id, managerIndex)` · 0x141c3fdb8 (`Init(0,0)`), 0x141c41bXX in factory — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1309
- +0x10 · 0x141dab5a0 · Release (`+0x60` object) · body 0x141dab5a0..0x141dab5c9 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1310
- +0x18 · 0x141dabc40 · Activate (`+0xd = 1`, ctx `+0x18 \|= 1`) · EndFrame 0x141c412f0 calls `[pass+0x18]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1311
- +0x28 · 0x141dab7f0 · **Execute**, returns bool · 0x141c423d0 (`[*pass+0x28]`), 0x141c3fe26, 0x141c42159 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1312
- +0x30 · 0x141dab810 · EndPass (flush `+0xa0` list, `+0x10 = 0`) · 0x141c423d0 (`[*pass+0x30]`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1313
- +0x38 · 0x141dad040 · Prepare (bind 4 contexts) · 0x141c420c2 (`[RDI+0x38]`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1314
- The 8-byte word at `vtable+0x48` is not a slot: it is the RTTI complete-object-locator of the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1315
- *next* vtable (`0x1451fb598 -> 0x145670030` for the pass-0 vtable, whose next vtable starts at — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1316
- `0x1451fb5a0` = pass id 3). So each of these 0xf8-byte pass classes owns exactly 0x50 bytes of — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1317
- (`?Bytes@WriteBytesCount@AK@@…`, `?Detach@…`, `?GetTimeStamp@Monitor@AK@@…`, …) and the body is — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1318

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 0.2 `+0x08` = pass id, `+0x0c` = **manager index**, `+0x0d` = active flag
- (0x141c3f7b0) later assigns the shader `data/shaders/fx/generate_mips.fx` into `+0xf0+8` for every — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1319

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 1.2 Construction
- (0x141c3fd5x..0x141c3fd83). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1320

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 1.3 Execute = vtable+0x28 = 0x141dab7f0
- `141dab7f0:  return FUN_141dacfc0(this) != 0;      (body 0x141dab7f0..0x141dab802)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1321
- `FUN_141dacfc0` (0x141dacfc0..0x141dad030) — the base-class ExecuteCommon, and for pass 0 the whole — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1322
- 1. `*(u64*)(this+0x10) = (*DAT_144ec9458)()`  — an indirect call through a global function pointer — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1323
- 2. `FUN_141db83c0(this+0x68)` — **submits the pass's own command list** at `+0x68`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1324
- obtained in Init from `DAT_1462d7748->vtable[+0x48]`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1325

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 1.4 When it runs
- Once at creation, immediately after Init: `141c3fe02..141c3fe26` sets — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1326
- (0x141c3fe1a) and then `CALL [pass0+0x28]` (0x141c3fe26). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1327
- after all other passes, `141c4211b` binds `TLS+0x1560 = engine+0x330[0]` (ctx0), `141c42137..3f` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1328
- binds the pass-0 context, `141c4214d` calls `[ctx+0x248](ctx, 0)`, `141c42159` calls — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1329

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 1.5 What it does **not** do
- Its Activate (+0x18, 0x141dabc40) does not iterate anything: it reads `DAT_1462d7748+0x348/+0x350`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1330
- takes **element 0 only**, bails if `id == 0x13`, sets `pass0->+0xd = 1` (0x141dabc6e) and sets — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1331
- bit 0 of `+0x18` on each of the pass's 4 context pointers `+0x18..+0x30` (0x141dabc88). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1332
- (`vtable[+0x40]` = 0x140068c00 = `return 0`), owning the fallback command list at `+0x68`, and it — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1333

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 2.1 The only write
- found exactly **one** hit: 0x141c40efb. Nothing clears it in the scanned encodings. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1334

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 2.2 What must happen before it is set
- all 40 managers at `engine+0xf0` (`engine+0xf0 .. engine+0x230`): `(*(*mgr + 0x28))()` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1335

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 2.3 What it enables
- `CRenderEngine::EndFrame` (0x141c412f0): — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1336

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 3. Full membership of `vector<int>` at `+0x360`
- `+0x360/+0x368/+0x370` = begin/end/capacity of a `vector<int>` of **pass ids that have a pass object**. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1337
- 1 · 0 · 0x1451fb550 · 0 · 0x141c3fdcd/0x141c3fdcf · `Create` 0x141c3f7b0 (inline) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1338
- 2 · 14 (0xe) · 0x1451fb6e0 · 0xe (14) · 0x141c37c65 (vtable LEA 0x141c37ca0) · `FUN_141c37c30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1339
- 3 · 11 (0xb) · 0x1451fb730 · 0x25 (37) · 0x141c37d10 (LEA 0x141c37d4b) · `FUN_141c37c30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1340
- 4 · 13 (0xd) · 0x1451fbd18 · 0x14 (20) · 0x141c37dbb (LEA 0x141c37df8) · `FUN_141c37c30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1341
- 5 · 9 · 0x1451fbaa8 · 0x1b (27) · 0x141c37e68 (LEA 0x141c37ea8) · `FUN_141c37c30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1342
- 6 · 10 · 0x1451fbcc8 · 8 · 0x141c37f18 (LEA 0x141c37f58) · `FUN_141c37c30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1343
- 7 · 18 (0x12) · 0x1451fb780 · 0x25 (37) · 0x141c37fc8 (LEA 0x141c38008) · `FUN_141c37c30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1344
- 8 · 4 · 0x141dad220-ctor (0x168) · 0x14 (20) · 0x141c3807b · `FUN_141c37c30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1345
- 9 · 5 · 0x141dad220-ctor (0x168) · 0x14 (20) · 0x141c38122 · `FUN_141c37c30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1346
- 10 · 6 · 0x141dad220-ctor (0x168) · 0x14 (20) · 0x141c381c7 · `FUN_141c37c30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1347
- 11 · 7 · 0x141dad220-ctor (0x168) · 0x14 (20) · 0x141c38272 · `FUN_141c37c30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1348
- 12 · 8 · 0x1451fb690 (0x4f8) · 0x1b (27) · 0x141c38317 (LEA 0x141c3835c) · `FUN_141c37c30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1349
- 13 · 2 · 0x1451fb5f0 · 0x25 (37) · 0x141c3840a (LEA 0x141c38448) · `FUN_141c37c30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1350
- 14 · 16 (0x10) · 0x1451fbc28 · 0x1b (27) · 0x141c384b8 (LEA 0x141c384f8) · `FUN_141c37c30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1351
- 15 · 3 · 0x1451fb5a0 · 0x25 (37) · 0x141c3854d · `FUN_141c41ad0(engine,3,0x25)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1352
- 16 · 1 · 0x1451fb640 · 0x25 (37) · 0x141c3855d · `FUN_141c41ad0(engine,1,0x25)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1353
- (0x141c41b4f), `Init(id, mgrIdx)`, `+0x348[id] = obj`, push id. Its switch contains **all** ids — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1354

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 4. Passes 12 (0xc), 15 (0xf), 17 (0x11)
- → `+0x348[12]`, `+0x348[15]`, `+0x348[17]` stay NULL, and they never enter `+0x360`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1355

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 5. Pass 16 (0x10)
- Created at 0x141c384f8 (vtable LEA 0x141c384f8 / block starting 0x141c38495), `Init(0x10, 0x1b)` — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1356
- `+0x08 0x1451fbc30 -> 141dab710   Init` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1357
- `+0x10 0x1451fbc38 -> 141dab5a0   Release` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1358
- `+0x18 0x1451fbc40 -> 141dae2b0   Activate` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1359
- `+0x20 0x1451fbc48 -> 14004ee00   empty stub` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1360
- `+0x28 0x1451fbc50 -> 141dabae0   Execute` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1361
- `+0x30 0x1451fbc58 -> 141dab980   EndPass` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1362
- `+0x38 0x1451fbc60 -> 141dad040   Prepare (shared)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1363
- `+0x40 0x1451fbc68 -> 1407d3700   context index = 0x11 (17)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1364
- `+0x48 0x1451fbc70 -> 145670558   (COL, not a slot)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1365

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 5.1 Execute 0x141dabae0
- state) and then a **submit/bind of the display render target** `*(DAT_1462bc780+0x48)` with flags 0. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1366
- run the `[ctx+0x78]` per-layer loop (flags&1) and `[ctx+0x80]` (flags&6). It returns 1 on success, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1367

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 5.2 Activate 0x141dae2b0
- `141dae2cc: JMP 0x141c41f20                     // "ActivatePass(engine, id)" helper` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1368

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 5.3 Records — the premise in the task is wrong
- `vector<vector<record>> +0x318` to `passId+1` entries, gets — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1369
- `record != 0`, appends `{u8 rendererIndex, callback, record, name}` (stride 0x20) to `+0x318[passId]`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1370
- `FUN_141c423d0` later iterates exactly that layout (0x141c423d0: `+0x230[record->byte0]`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1371
- `(*(record+8))(record+0x10)`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1372

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 6. Corrections to earlier anchors
- (0x141c38f9f..0x141c38fbb). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1373

## 5.E1 Evidence — pass objects, pass 0 / 16 (source `anno1800/archive/testings/AGENT-PASS0.md`) / 7. UNKNOWN
- `vtable[+0xa0](ctx)` per context in Prepare, and `vtable[+0xb0](…, toBackbuffer)` at the end of — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1374
- **Semantics of the device vtable calls** used by `FUN_141db83c0` (`+0x178/+0x180/+0x188/+0x190/+0x210`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1375

## 5.E2 Evidence — pass inventory (70 / 91) (source `anno1800/engine/ENGINE-PASS-INVENTORY.md`)
- The engine's complete render-pass registration **function** `CRenderEngine::RegisterPasses` at — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1381

## 5.E2 Evidence — pass inventory (70 / 91) (source `anno1800/engine/ENGINE-PASS-INVENTORY.md`) / 1. What `0x141c389b0` actually is
- So "70 entries" = **70 registration sites**. One of them sits in a `do/while` loop that runs **4 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1382

## 5.E2 Evidence — pass inventory (70 / 91) (source `anno1800/engine/ENGINE-PASS-INVENTORY.md`) / 1.2 The name strings are single-byte ASCII, not UTF-16 — PROVEN
- An ASCII scan of `.rdata` finds all 70; a UTF-16 scan finds none. `passinv3.py` read all 70 pointers — [LEAD (old doc, unconfirmed; tooling path)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1383

## 5.E2 Evidence — pass inventory (70 / 91) (source `anno1800/engine/ENGINE-PASS-INVENTORY.md`) / 2.6 Pass `0x12` (18) — Compute — 3 records
- **New:** entry 15 is the string `"SSAO"` — the pass had been listed as "unnamed" in — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1384

## 5.E2 Evidence — pass inventory (70 / 91) (source `anno1800/engine/ENGINE-PASS-INVENTORY.md`) / 2.11 Pass `3` — Transparent — 18 records
- 63 · 18 · CloudLayer, Rain & Snow etc. · 21 · `0x141c39830` · `0x1451e3ce8` · Gated on `p+0x10` and `DAT_1462d7748+0x360`; `FUN_141e33860`, `FUN_141e33e60(p)`, `FUN_141e34290(p)`, `FUN_141e34820(p)` = cloud layer, rain, snow. · MISSING — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1385

## 5.E2 Evidence — pass inventory (70 / 91) (source `anno1800/engine/ENGINE-PASS-INVENTORY.md`) / 5. What our viewer implements today
- terrain draw (chunked, frustum-culled) · `6748-6756` · pass 2 #1 `"Terrain"` · PARTIAL — terrain only; the engine's record also issues the props and models scene-group draws — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1386
- `DrawFailureMarkers` · `6774` · pass 2 #5 `"Debug"` / #16 `"Opaque Arrows"` · viewer-only diagnostic, not an engine pass — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1387

## 5.E2 Evidence — pass inventory (70 / 91) (source `anno1800/engine/ENGINE-PASS-INVENTORY.md`) / 6. Corrections this inventory makes to existing docs
- `ENGINE-PRIORITY.md:93` · pass-list count from `engine+0x318..+0x320` · the *record* vectors are at `+0x318`; the *pass object* vector that bounds `passId` is at `+0x348..+0x350` (`0x141c3d9f0`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1388

## 6. Pass state binder, IORecord, render states, PSO (digest; detail §6.E1 PASSBIND)
- `IORecord` = 0x40 bytes: `a` binding kind ∈ {0,2,3,4}, `b` EFormat view index ∈ {4,5,8,0x15,0x16}, `c` lifetime/role ∈ {0,1,2,4,6}. Binder — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1392
- family `0x141cdd150` open / `0x141cdd200` close / `0x141cdd240` bind element / `0x141cdd310` unbind; rebind cache `pass+0x30d8/+0x30e0/+0x30e4`; — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1393
- render-state enums `DAT_1451f39a0`, defaults `0x145f248a0..0x145f24924`; PSO desc is a literal `D3D12_GRAPHICS_PIPELINE_STATE_DESC` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1394
- (`CreateGraphicsPipelineStateObject 0x141d4ba70`, PSO cache `0x141d51900`, `SetupRenderTargetFormats 0x141d4c010`, `BuildInputLayout — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1395
- 0x141d4d050`); IO bind loop `0x141edfa10`, one record `0x141ee0090`. The binder issues no barriers (§C-20). INFERRED (dossier 2026-11-03). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1396

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`)
- Scope: the **pass state binder** family (`0x141cdd150/200/240/310`), the pass state-tracking fields — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1403

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 0. Executive summary — three corrections to earlier dossiers
- `IORecord` `+0x10/+0x14/+0x18` = `a`/`b`/`c` · **CORRECT** · `DefineRenderPassIO` writes `param_4/5/6` to `+0x10/+0x14/+0x18`; call sites pass `a,b,c` as args 4,5,6. §5 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1404

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 1. Function table
- `0x141d4d050` · `BuildInputLayout` · `D3D12_INPUT_ELEMENT_DESC[]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1405
- `0x141d51900` · PSO **cache** `GetOrCreate` · hashes the desc, `std::map` lookup, creates on miss — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1406

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 2. `IORecord` — exact layout (0x40 bytes)
- `+0x00` · `int` · `spec[0]` — target/usage spec word 0 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1407
- `+0x04` · `int` · `spec[1]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1408
- `+0x08` · `int` · `spec[2]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1409
- `+0x0c` · `int` · `spec[3]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1410
- `+0x30` · `u32` · `__LINE__` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1411
- Records live in a `std::vector<IORecord>` at `passObject+0xd8 … +0xe0` (`+0xe8` = capacity). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1412
- **`+0x10` is overwritten at bind time.** `0x141ee0090` reads `*(u64*)(record+0x10)` and treats it as a — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1413
- resolved resource object (`if (*(char*)(res+0x19) == 0) return;` then `res+8` / `res+0x10`). So `a` is a — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1414

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 3.1 `a` — binding kind, `a ∈ {0, 2, 3, 4}`
- `(2,4,2)`, `(0,0x15,2)` and `(0,0x15,0)`. So `a` is a *per-declaration* binding mode, not a property of — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1415

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / `0x141cdd150` — open the IO set for `(resource, state)`
- `res+0x58/+0x60` is an array of **IO-set objects indexed by `state`** — i.e. one descriptor set per — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1416

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / What this family is *not*
- three virtual dispatches (`set+0x18`, `elem+0x28`, `elem+0x30`), — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1417
- writes to `ctx+0x128`, `ctx+0x130`, `ctx+0x168`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1418

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 5. State-tracking fields `pass+0x30d8 / +0x30e0 / +0x30e4`
- `pass+0x30e0` · `int` · current **abstract state** selector (`0…3`) · `-1` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1419
- `pass+0x30e4` · `u32` · current **subresource** selector (`0…3`) · `-1` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1420

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / The rebind cache
- `*(u64*)(pass + 0x30e0) = 0xffffffffffffffff;          // both +0x30e0 and +0x30e4 = -1` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1421

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / Where `state` and `sub` come from
- `state` (`iVar12`) is computed from `IORecord` `spec` bits: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1422
- `sub` (`uVar18`) is a 2-bit selector combining the IO-list index (`param_2`, 0…3) with `spec[3]` bits 8 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1423

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 6.1 State keys (1 … 0x21 are consumed by `SetupRenderState`)
- `0x01` · `ZEnable` · `DepthStencilState.DepthEnable` · `+0x1f0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1424
- `0x02` · `ZFunc` · `DepthStencilState.DepthFunc` · `+0x1f8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1425
- `0x03` · `ZWriteEnable` · `DepthStencilState.DepthWriteMask` (`==1` → `ALL`) · `+0x1f4` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1426
- `0x04` · `FillMode` · `RasterizerState.FillMode` · `+0x1c4` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1427
- `0x05` · `CullMode` · `RasterizerState.CullMode` · `+0x1c8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1428
- `0x06` · `AlphaBlendEnable` · `BlendState.RenderTarget[i].BlendEnable` · `+0x80+i*0x28` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1429
- `0x07` · `IndependentBlendEnable` · `BlendState.IndependentBlendEnable` · `+0x7c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1430
- `0x08` · `AlphaToCoverageEnable` · `BlendState.AlphaToCoverageEnable` · `+0x78` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1431
- `0x09` · `SrcBlend` · `RenderTarget[i].SrcBlend` · `+0x88+i*0x28` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1432
- `0x0a` · `DstBlend` · `RenderTarget[i].DestBlend` · `+0x8c+i*0x28` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1433
- `0x0b` · `BlendOp` · `RenderTarget[i].BlendOp` · `+0x90+i*0x28` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1434
- `0x0c` · `SrcBlendAlpha` · `RenderTarget[i].SrcBlendAlpha` · `+0x94+i*0x28` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1435
- `0x0d` · `DstBlendAlpha` · `RenderTarget[i].DestBlendAlpha` · `+0x98+i*0x28` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1436
- `0x0e` · `BlendOpAlpha` · `RenderTarget[i].BlendOpAlpha` · `+0x9c+i*0x28` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1437
- `0x0f` · `StencilEnable` · `DepthStencilState.StencilEnable` · `+0x1fc` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1438
- `0x10` · `TwoSidedStencilMode` · **not consumed** (both faces always written) · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1439
- `0x11` · `StencilFail` · `FrontFace.StencilFailOp` · `+0x204` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1440
- `0x12` · `StencilZFail` · `FrontFace.StencilDepthFailOp` · `+0x208` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1441
- `0x13` · `StencilPass` · `FrontFace.StencilPassOp` · `+0x20c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1442
- `0x14` · `StencilFunc` · `FrontFace.StencilFunc` · `+0x210` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1443
- `0x15` · `StencilRef` · **not consumed** (not PSO state) · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1444
- `0x16` · `StencilMask` · `DepthStencilState.StencilReadMask` (byte, raw) · `+0x200` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1445
- `0x17` · `StencilWriteMask` · `DepthStencilState.StencilWriteMask` (byte, raw) · `+0x201` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1446
- `0x18` · `CCWStencilFail` · `BackFace.StencilFailOp` · `+0x214` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1447
- `0x19` · `CCWStencilZFail` · `BackFace.StencilDepthFailOp` · `+0x218` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1448
- `0x1a` · `CCWStencilPass` · `BackFace.StencilPassOp` · `+0x21c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1449
- `0x1b` · `CCWStencilFunc` · `BackFace.StencilFunc` · `+0x220` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1450
- `0x1c` · `MultiSampleAntiAlias` · `RasterizerState.MultisampleEnable` · `+0x1e0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1451
- `0x1d` · `MultiSampleMask` · **not consumed** (`SampleMask` stays `0xffffffff`) · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1452
- `0x1e` · `ScissorTestEnable` · **not consumed** (scissor is not PSO state) · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1453
- `0x1f` · `SlopeScaledDepthBias` · `RasterizerState.SlopeScaledDepthBias` (float, raw) · `+0x1d8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1454
- `0x20` · `DepthBias` · `RasterizerState.DepthBias` (int, raw) · `+0x1d0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1455
- `0x21` · `ColorWriteEnable` · `RenderTarget[i].RenderTargetWriteMask` (byte, raw) · `+0xa4+i*0x28` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1456
- `0x24` `0x25` `0x26` · `AddressU` `AddressV` `AddressW` · sampler state · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1457
- `0x27` · `MaxAnisotropy` · sampler state · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1458
- `0x28` · `ComparisonFunc` · sampler state · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1459
- `0x29` · `MipLODBias` · sampler state · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1460
- `0x2a` `0x2b` · `MinLOD` `MaxLOD` · sampler state · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1461
- `0x2c` · `BorderColor` · sampler state · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1462

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 6.2 Value enums (index → name → D3D12 value)
- idx · name · D3D12 · `D3D12_COMPARISON_FUNC` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1463
- idx · name · D3D12 · `D3D12_BLEND_OP` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1464
- 21 · `DST_ALPHA` · 7 · `DEST_ALPHA` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1465
- 22 · `INV_DST_ALPHA` · 8 · `INV_DEST_ALPHA` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1466
- 23 · `DST_COLOR` · 9 · `DEST_COLOR` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1467
- 24 · `INV_DST_COLOR` · 10 · `INV_DEST_COLOR` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1468
- (`BLEND_FACTOR` / `INV_BLEND_FACTOR` are **absent** from the engine enum.) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1469
- **Stencil op** (`StencilFail/ZFail/Pass`, `CCWStencilFail/ZFail/Pass`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1470
- idx · name · D3D12 · `D3D12_STENCIL_OP` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1471
- (`INCR_SAT` / `DECR_SAT` are **absent**.) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1472
- idx · name · D3D12 · `D3D12_FILL_MODE` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1473
- **Texture address** (`Address`, `AddressU/V/W`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1474
- idx · name · D3D12 · `D3D12_TEXTURE_ADDRESS_MODE` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1475
- idx · name · D3D12 · `D3D12_FILTER` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1476
- 44 · `POINT` · 0 · `MIN_MAG_MIP_POINT` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1477
- 45 · `LINEAR` · 21 (`0x15`) · `MIN_MAG_MIP_LINEAR` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1478
- 0 · `TRANSPARENT_BLACK` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1479
- 1 · `OPAQUE_BLACK` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1480
- 2 · `OPAQUE_WHITE` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1481

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 6.3 Engine defaults (`DAT_145f248a0 … 0x145f24924`)
- `StencilFail/ZFail/Pass`, `CCW*` · `KEEP` · `KEEP` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1482

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 7. The PSO descriptor is a literal `D3D12_GRAPHICS_PIPELINE_STATE_DESC`
- copies **0x290 bytes** of it into a local `auStack_2b8[82]` (82 × 8 = 0x290). Every field offset matches — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1483
- `+0x000` · `ID3D12RootSignature* pRootSignature` · caller (`lVar7+0x50`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1484
- `+0x008` · `D3D12_SHADER_BYTECODE VS` · caller (`pass+0x2f8`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1485
- `+0x018` · `D3D12_SHADER_BYTECODE PS` · caller (`pass+0x300`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1486
- `+0x028` · `D3D12_SHADER_BYTECODE DS` · caller (`pass+0x308`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1487
- `+0x038` · `D3D12_SHADER_BYTECODE HS` · caller (`pass+0x310`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1488
- `+0x048` · `D3D12_SHADER_BYTECODE GS` · caller (`pass+0x318`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1489
- `+0x058` · `D3D12_STREAM_OUTPUT_DESC` · zeroed — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1490
- `+0x078` · `D3D12_BLEND_DESC` (0x148 bytes) · `SetupRenderState` keys `0x06…0x0e`, `0x21` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1491
- `+0x1c4` · `D3D12_RASTERIZER_DESC` (0x2c bytes) · `SetupRenderState` keys `0x04 0x05 0x1c 0x1f 0x20` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1492
- `+0x1f0` · `D3D12_DEPTH_STENCIL_DESC` (0x34 bytes) · `SetupRenderState` keys `0x01 0x02 0x03 0x0f 0x11…0x1b` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1493
- `+0x228` · `D3D12_INPUT_LAYOUT_DESC` · `BuildInputLayout` `0x141d4d050` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1494
- `+0x268` · `D3D12_SAMPLE_DESC` (`Count`, `Quality`) · `SetupRenderTargetFormats` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1495
- `+0x288` · `D3D12_PIPELINE_STATE_FLAGS` · zeroed — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1496
- `RenderTarget[8]` at `+8` with stride **0x28** — and `0x78 + 0x148 = 0x1c0`, exactly where the code — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1497
- `FillMode`(0) `CullMode`(4) `FrontCounterClockwise`(8) `DepthBias`(0xc) `DepthBiasClamp`(0x10) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1498
- `SlopeScaledDepthBias`(0x14) `DepthClipEnable`(0x18) `MultisampleEnable`(0x1c) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1499
- `AntialiasedLineEnable`(0x20) — the code writes `0` to `+0x1cc` (FrontCCW), `1` to `+0x1dc` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1500
- `FrontFace`/`BackFace` `D3D12_DEPTH_STENCILOP_DESC` pairs at `+0x14` and `+0x24`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1501

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / `CreateGraphicsPipelineStateObject` `0x141d4ba70`
- `"rd3d::CEffectFilePass12::CreateGraphicsPipelineStateObject"`, line `0x180`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1502

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / PSO cache `0x141d51900`
- 3. `std::map` (red-black tree, colour byte at node `+0x19`) lookup at `manager+0x18`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1503
- 4. on hit: `node[10]++` (refcount) and return, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1504
- 5. on miss: `new(0x58)` node, store key, copy the root-signature/name strings, and either — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1505
- `manager+0x28` list. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1506

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / `SetupRenderTargetFormats` `0x141d4c010` — RT and depth format selection
- `targetSpec[0]` selects the mode: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1507
- `2` · **explicit list** · `targetSpec[1…8]` are `EFormat` indices (0 = unused), packed left · `targetSpec[9]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1508
- `1` · **named render-target object** · `targetSpec[1]` indexes `DAT_1462bc750 + 0x2a0`; each sub-target's `+0x38` format is collected (up to 8) · object's `+0x3c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1509
- Every `EFormat` index is translated through `(&DAT_1451f5920)[idx]` (`EFormat → DXGI_FORMAT`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1510
- compares each `RTVFormats[i]`/`DSVFormat` against the formats actually bound on the command list, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1511

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / `BuildInputLayout` `0x141d4d050`
- Builds a `std::vector<D3D12_INPUT_ELEMENT_DESC>` (0x20 bytes per element) from — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1512
- `SemanticName` · `(&PTR_s_SV_POSITION_1451fd4a0)[attr[-2]]` — semantic-name string table (`"SV_POSITION"`, …) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1513
- `SemanticIndex` · `attr[4]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1514
- `Format` · `(&DAT_1451f4f30)[attr[-1]]` — `EFormat → DXGI_FORMAT` (19 entries) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1515
- `InputSlot` · `attr[5]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1516
- `AlignedByteOffset` · `attr[1]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1517
- `InputSlotClass` · `(&DAT_1451f4038)[attr[-3]]` — per-instance flag source — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1518
- `InstanceDataStepRate` · `(attr[-3] != 0)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1519

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 8. Barrier discipline — the answer
- effect is `elem->vtable[0x28](…)`. This directly refutes the earlier claim that — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1520
- `resource->vtable[0x50]` on the source and destination resources, then `device->vtable[0xb0]`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1521
- `(texture, state, subresource)`. It is not a barrier tracker and carries no `D3D12_RESOURCE_STATES`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1522

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / `0x141c389b0` — `RegisterPasses`
- e.g. `"Terrain (Z Pre-Pass)"` (`0xb,1`), `"SDSM Screen-Space Analysis"` (`0xd,0x18`), — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1523
- `"Water FFT simulation"` (`0x12,8`), `"Model SSR"` (`0xa,0`), `"Copy Default"`, `"Bind ReadOnly Depth"`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1524
- `"Unbind ReadOnly Depth"`, `"Copy Depth After Transparent"`, `"Copy SSR Source Targets"`, `"ImGui"`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1525

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / `0x141ce2c30` — state/sampler name table builder
- Registers 44 state-key names into `this+0xa0` (`"ZEnable"` = 1 … `"BorderColor"` = 0x2c) and 47 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1526
- value names into `this+0xb0` (`"FALSE"` = 0 … `"ANISOTROPIC"` = 0x2e), plus 3 border-colour names into — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1527

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / `0x141ee0090` — bind one `IORecord`
- slots `DAT_1462bc6a8 + {0x38/0x40}` or `{0x48/0x50}` selected by `record+0x0e`. Reads width/height as — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1528
- `size / stride` from each resource (`+4` / `+0xc`). Calls `FUN_141ee03d0` (descriptor write), then — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1529
- `resource->vtable[0x40]/[0x48]/[0x50]`, then `device->vtable[0xb0]` with the dimensions, the record's — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1530

## 6.E1 Evidence — pass state binder, IORecord, PSO (source `anno1800/reference/testings/RD3D-PASSBIND.md`) / 11. NOT FOUND
- **Meaning of `IORecord spec[0..3]` (`+0x00…+0x0c`)** · PARTIAL · `spec[0]` low byte is a boolean gate; `spec[3]` carries bits 8, 10, 11 used for `state`/`sub`; `spec[2]` is forwarded to `device->vtable[0xb0]`. The individual field names are not recoverable from these functions. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1531
- **What `0x141cdd150`'s `set->vtable[0x18]` and the element's `+0x28`/`+0x30` actually do** · NOT FOUND (out of scope) · Dynamic dispatch on objects whose class is not identified here. — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1532

## 7.1 The `RTT_*` enum — name table `char*[29]` at `0x145f04be0` (CONFIRMED, bytes; contract §4.3 = RTT-DEFINITIONS §3-§4)
- Techniques name targets symbolically (`prop_simple_pbr.fx:447-459` `technique PropShadow { RenderTarget = RTT_SHADOW; }`, — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1537
- `:461-467` `PropDefault { RenderTarget[0..2] = RTT_DEFAULT }`, `:479-491` `RTT_NORMALS`, `:514-526` `RTT_REFLECTION`). The — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1538
- `RTT_*` literals have **no code references**; the engine indexes the table numerically. — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1539
- idx: 0 · name: `RTT_BACKBUFFER` · string: `0x1451e4828` · idx: 15 · name: `RTT_WATER_PARTICLES` · string: `0x1451e4e10` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1543
- idx: 1 · name: `RTT_DEFAULT` · string: `0x1451e4818` · idx: 16 · name: `RTT_FOAM_PARTICLES` · string: `0x1451e4e58` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1544
- idx: 2 · name: `RTT_DEFAULT_WITHOUT_DEPTH` · string: `0x1451e4848` · idx: 17 · name: `RTT_TERRAIN_BAKE` · string: `0x1451e4e40` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1545
- idx: 3 · name: `RTT_NORMALS` · string: `0x1451e4838` · idx: 18 · name: `RTT_TERRAIN_GRIT_BAKE` · string: `0x1451e4e90` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1546
- idx: 4 · name: `RTT_SHADOW` · string: `0x1451e4d58` · idx: 19 · name: `RTT_TERRAIN_BAKE_COMPRESS` · string: `0x1451e4e70` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1547
- idx: 5 · name: `RTT_REFLECTION` · string: `0x1451e4d48` · idx: 20 · name: `RTT_PROP_VISIBILITY_MAP_BLURRED` · string: `0x1451e4ec0` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1548
- idx: 6 · name: `RTT_SSR` · string: `0x1451e4d78` · idx: 21 · name: `RTT_PROP_DENSITY_MAP` · string: `0x1451e4ea8` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1549
- idx: 7 · name: `RTT_OVERDRAW` · string: `0x1451e4d68` · idx: 22 · name: `RTT_PROP_DENSITY_MAP_BLURRED` · string: `0x1451e4ef8` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1550
- idx: 8 · name: `RTT_DEFAULT_DEPTH_COPY` · string: `0x1451e4d98` · idx: 23 · name: `RTT_SCATTERING_VOLUMES` · string: `0x1451e4ee0` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1551
- idx: 9 · name: `RTT_POST_INTERMEDIATE` · string: `0x1451e4d80` · idx: 24 · name: `RTT_SCATTERING_VOLUMES_DEPTH` · string: `0x1451e4f30` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1552
- idx: 10 · name: `RTT_SSR_BLUR` · string: `0x1451e4dc0` · idx: 25 · name: `RTT_UNDERWATER_BUILDER` · string: `0x1451e4f18` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1553
- idx: 11 · name: `RTT_SKY_CUBEMAP` · string: `0x1451e4db0` · idx: 26 · name: `RTT_EQUIRECTANGULAR_COLOR` · string: `0x1451e4f60` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1554
- idx: 12 · name: `RTT_PHYSICAL_WAVES_COLOR_0` · string: `0x1451e4df0` · idx: 27 · name: `RTT_GI_SAMPLE` · string: `0x1451e4f50` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1555
- idx: 13 · name: `RTT_PHYSICAL_WAVES_COLOR_1` · string: `0x1451e4dd0` · idx: 28 · name: `RTT_UNKNOWN` · string: `0x1451e4f90` — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1556
- idx: 14 · name: `RTT_WATER_REFLECTION` · string: `0x1451e4e28` · name: terminator 0 · string: `0x145f04cc8` — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1557
- Formats a 1800 forward renderer needs (RF ids §7.4; RF→DXGI §7.5): — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1559
- target: `RTT_DEFAULT` (1) · colour: `RF_R8G8B8A8_SRGB` (8) → DXGI 29; HDR `RF_R16G16B16A16F` (27) → 10 · depth: `RF_D32FS8` (3) → 20 · evidence: §7.5 row 1, CONFIRMED — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1563
- target: `RTT_DEFAULT_WITHOUT_DEPTH` (2) · colour: as 1 · depth: none · evidence: CONFIRMED — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1564
- target: `RTT_NORMALS` (3) · colour: `RF_R11G11B10F` (32) → 26 · depth: none · evidence: CONFIRMED; created by `FUN_141e86360` — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1565
- target: `RTT_SHADOW` (4) · colour: none (slot unwritten → 0) · depth: **`RF_D32FS8` (3)** · evidence: `FUN_141ea05d0`: `0x141ea0604 MOV EAX,[R14+0x1e4]` / `0x141ea060b` (size from the shadow object), `0x141ea060e/0x141ea0615` (`+0x1e8`), `0x141ea0618 MOV [RBP-0x49]…,0x2`, `0x141ea061f …,0x1`, `0x141ea0651 MOV [RBP-0x2d],0x3`. CONFIRMED values, INFERRED field mapping (depth-only per `prop_terrain.fx:774-778`) — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1566
- target: `RTT_REFLECTION` (5) · colour: NOT FOUND (colour slice) · depth: `RF_D32FS8` (3) → 20 — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1567
- target: `RTT_OVERDRAW` (7), `RTT_FOAM_PARTICLES` (16), `RTT_UNDERWATER_BUILDER` (25), `RTT_EQUIRECTANGULAR_COLOR` (26), `RTT_GI_SAMPLE` (27) · colour: never registered (`SetupRenderTargetFormats → 0`) · depth: — — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1568
- **1800 is forward-shaded**: no G-buffer; nearest is `RTT_NORMALS` (depth+normal prepass by `TerrainNormalsDepth` / — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1570
- `PropNormalsDepth`, consumed by SSAO). `RTT_SHADOW` is a single depth-only target — — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1571
- `prop_terrain.fx:774-778 renderstateblock sbPropShadow { ColorWriteEnable = 0x0; }`. Multi-target passes declare — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1572
- `RenderTarget[0..2]` (`prop_simple_pbr.fx:463-465`); techniques declare `Topology = TriList`, a `renderstateblock`, a VS/PS — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1573
- pair, no viewport. Anno 117 is deferred (`psTerrainDeferred`) — see `docs/anno117/`. — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1574

## 7.2 Manager, descriptors, registration (digest; detail §7.E1 RTT-DEFINITIONS, §7.E2 TARGETS)
- `DAT_1462bc750` is a pointer to the target manager; `ITextureManager::CreatePredefined 0x141ebe620` writes per-slice descriptors; 75 named — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1578
- global targets come from `DefineRenderPassIO 0x141c3db80` / `DefineAllRenderPassIO 0x141c398e0`; predefined `RTT_*` formats are set in — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1579
- code per creating function, not in the `.fxo` schema (schema RT slot = 40 bytes, `FUN_141f31e80`). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1580

## 7.3 `RF_*` ids (source `engine/ANNO1800-RENDER-FORMAT-IDS.md`, 2026-11-09, **CONFIRMED**)
- `0x141eeb3a0..0x141eebc10` builds `std::map<string,id>`: 44 pairs, ids 1..0x2c contiguous (`rf_table.py`, capstone). Full list §7.E3. — [PROVEN (old doc: section marked CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1584

## 7.4 RF id → DXGI, table `0x1451f5920`
- `u32[46]` (0..45, `[45] = 0`; FEATURE-INVENTORY). DEVICE12 lists 45 entries; ENGINE-RENDERER's 12-entry listing with `[1] R16_FLOAT` is wrong — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1588
- (`[1]` = `D16_UNORM` (55)) — §C-15. Rows: §3.E1. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1589

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`)
- Companion file: `RD3D-TARGETS-DECOMPILED.txt` (verbatim decompilations) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1640

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 0. The answer in one paragraph
- runtime target id through the manager's **FNV-1a `unordered_map`** (`name → u32 id`). 149 records — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1641
- The manager is `rd3d::CRenderTargetManager`, **0x128 bytes**, vtable **`0x1454ca290`** (one virtual — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1642
- subsystem init (`FUN_144233a90`), not by the engine object. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1643

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 1.1 Identity
- class · `rd3d::CRenderTargetManager` (name from the ImGui window title literal `"RenderTargetManager"` @ `0x1454c5328`, used by its debug dump `0x144220320`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1644
- ctor · `0x1442200f0` (`FUN_1442200f0`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1645
- size · **`0x128`** (`operator new(0x128)` in `FUN_14253ade0`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1646
- getter · **`0x14253ade0`** (`FUN_14253ade0`) — lazy create; also `DAT_1462daf38` = "already constructed" flag, `DAT_1462daf28` = thread-safe-init token — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1647
- created by · `FUN_144233a90` @ `0x144233f88`–`0x144233f9a` (render subsystem global init, called once at engine start) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1648
- `0x14253ae03`, `0x14253ae2f` (in the getter itself), `0x144233f91` (init), `0x14426789d`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1649

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 1.2 Layout (proved by the ctor and by every user function)
- `+0x008` · `u32` · `0x100` — size-bucket count (target sizes are bucketed by `size % 0x100`) · ctor; `FUN_144221a60` divides/mods by it — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1650
- `+0x010` · map · **resize cache**: key = frame-in-flight index, node `{+0x10 id, +0x14 realW, +0x18 realH, +0x1c logicalW, +0x20 logicalH, +0x24 bucket}` · `FUN_144221a60` writes it, `FUN_14422e910` inserts — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1651
- `+0x050` · map · **texture descriptor map** keyed by `u32 id`; node `{+0x10 id, +0x14 w, +0x18 h, +0x1c logicalW, +0x20 logicalH, +0x24 flags}`; node stride `0x38` · `FUN_144221e50` (`FUN_14422e910(+0x50,…)`), `FUN_1442227b0` (reads `+0x1c`/`+0x20`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1652
- `+0x068` · `void*` · bucket array of the `+0x50` map · `FUN_1442227b0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1653
- `+0x090` · map `0x40` · **`name → u32 id`**; node `{string key @ +0x10, u32 id @ +0x30}`, node size `0x38`. Map header: `+0x00` load factor `1.0f`, `+0x08` list head, `+0x18` bucket vector, `+0x30` mask `7`, `+0x38` max index `8` · ctor asm `0x144220124`–`0x14422017b`; `FUN_144221850`, `FUN_144227b60`, `FUN_144221e50` (`FUN_14422e600(+0x90,…)`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1654
- `+0x0D0` · map `0x40` · **in-use / enabled flags**; same map header shape, node size `0x30`, node `+0x18` = bool · `FUN_144222c50` (`FUN_14422e330(+0xd0,…)`), ctor asm `0x144220181`–`0x1442201db` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1655
- `+0x0D8` · list · intrusive list of **target behaviours** (head sentinel, `0x30`-byte nodes) · ctor, `FUN_144234330` iterates it — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1656
- `+0x120` · `u32` · **frames in flight** (copied from `FUN_142754b00()+0x64`, which init sets to `4`) · ctor; used as the frame index in create/resize — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1657

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 1.3 Manager API (all non-virtual, manager is arg 1)
- `0x144221850` · `u32 FindIdByName(mgr, std::string* name)` · **name → target id**, `0xffffffff` if absent. FNV-1a hash of the string, lookup in the `+0x90` map, returns node`+0x30`. If the name starts with `"tex_"` (`0x1454c4f64`) it parses the decimal suffix and validates the id in the `+0x50` map instead. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1658
- `0x144221e50` · `u32 CreateDynamic(mgr, int w, int h, u32 format, int overrideW, int overrideH)` · creates a target with **explicit `EFormat` index**, auto-names it `"tex_%d"`, inserts `name→id`, calls the device create `thunk_FUN_14f8e34c0(device, frame, id, w, h, format)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1659
- `0x1442227b0` · `bool GetLogicalSize(mgr, u32 id, u32* w, u32* h)` · reads node `+0x1c` / `+0x20` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1660
- `0x144222c50` · `void SetInUse(mgr, u32 id, bool on)` · writes node`+0x18` in the `+0xd0` map (the `In Use` column of the debug dump) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1661
- `0x144220320` · `void DebugWindow(mgr, ImGuiCtx*)` · the `"RenderTargetManager"` ImGui window: `Render ID / Name / In Use / Real Size / Logical Size`, `rtt_%d`, `tex_%d`, `Textures of size: {} x {}`, `Memory in use: {:.2f} MB` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1662
- `0x144234330` · `void TickBehaviours(mgr, ...)` · per-frame: iterates the `+0xd8` behaviour list, accumulates `dt` into node`+0x28` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1663
- `0x14422f850` · `void SortAndReport(...)` · helper for the debug dump — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1664
- `0x14422d7f0` · `void*` · insert helper for the `+0x110` list — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1665
- `0x14422e910` / `0x14422e600` / `0x14422e330` · `void*` · `unordered_map::try_emplace`-style inserters for `+0x50` / `+0x90` / `+0xd0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1666

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 2.1 Who reads it (complete xref set)
- `0x141ce8a10` · `0x141ce8b6b` · **technique attribute parser** (below) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1667
- `0x141f31e80` · `0x141f31e9b`, `0x141f31ec4` · `RenderTargetsN` FileDB read/write — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1668
- `0x141eb39b0` · `0x141eb3ba6` · `"RENDERER INFOS"` debug overlay: prints `"%hs: %d"` per RTT for all 26 renderers — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1669
- (table end `0x145f04cc8` read at `0x141eb3a67`) ·  · loop bound — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1670

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 3. How a name becomes an id (the lookup mechanism)
- Not a switch, not a hash table baked into `.rdata` — a **runtime `std::unordered_map<std::string,u32>` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1671
- `FUN_144221850` — `FindIdByName`: `FUN_1400b2ac0(mgr+0x90, &name, h)`; hit → `*(u32*)(node+0x30)`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1672
- `FUN_144227b60` — a target *behaviour* ctor: if the requested name starts with `"rtt_"` it parses — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1673
- `FUN_14421f370` + `FUN_141c58040`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1674

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 4.1 The `RenderTargets0..7` slot — 0x28 bytes, per technique
- for each of the eight attributes `"RenderTargets0"`…`"RenderTargets7"` (slots at — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1675

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 4.2 Where the actual `ID3D12Resource` is created
- `9 = B8G8R8A8`, `FUN_144206470`), while for a *predefined* target it is not passed at all. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1676

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 4.3 Why the 29 `RTT_*` formats are not in the EXE
- (`0x141ce8a10`, `0x141f31e80`, `0x141eb39b0`, plus `0x141eb23b0` for the 26-entry `RT_*` renderer — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1677
- array adjacent to the name table — `0x145f04cc8` onward is another `char*[]` name pool (vertex — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1678
- layouts / `MT_*` / renderer names) and a small unrelated `{6,6,0,6,0x00100006,1}` constant block at — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1679
- `0x145f048d0`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1680

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 4.4 The 75 named global targets (the `DefineRenderPassIO` set)
- `(w, h, sizeClass)` from a name→descriptor registry (`DAT_1462d8218`, 0x80-byte object, created — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1681
- lazily; lookup `FUN_141fcdc60`), unpacking `w = v>>4 & 0x3fff`, `h = v>>0x12`, `class = byte[8]`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1682

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 5.1 Layout (proved at the call site by disassembly)
- `0x141c3a244` / `0x141c3a290`: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1683
- `+0x00` · 4 · `io[0]` · caller · dedup key part 1. Values seen: `0,1,2,3,4`. Dedup only fires when this is in `0..4` **and** `+0x08` matches. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1684
- `+0x04` · 4 · `io[1]` · caller · dedup key part 2 (copied, not compared) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1685
- `+0x08` · 8 · `io[2..3]` · caller · dedup key part 3 — compared as one `u64`. Non-zero in every record inspected. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1686
- `+0x20` · 8 · **`const char* name`** · arg 7 · **the resource name** — `"defaultDepth"`, `"ssrMain"`, `"modelMatrices"`, … This is the field that identifies the target. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1687
- The record vector lives at `passRenderer->+0xd8` (begin) / `+0xe0` (end) / `+0xe8` (cap) and is — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1688

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 5.2 Which field indexes the target table — the answer
- (`FUN_141edfa10`, `CEffectFilePass12` range) walks the array in 0x40 steps — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1689
- reads `(char)record[0]` as a validity/enable flag, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1690
- reads `qword@+0x10` as a **resolved texture pointer** — i.e. the engine **patches `+0x10`** after — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1691
- the record is created (this is why `+0x10` holds `a\|b` at creation and a pointer at bind time), — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1692
- tests bit `0x40000000000` of `qword@+0x08` (= byte `+0x0d`, bit 2), — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1693

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 5.3 What `a`, `b`, `c` are — evidence and what remains open
- `a=0` **always** pairs with `b=0x15` (21) — a correlation that rules out "`b` is a per-resource — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1694
- `a=0` records are the "producer/declaration" of a global target, `a=2` a read, `a=3` a — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1695
- read-write/render-target use, `a=4` a UAV use — consistent with the four bind categories in the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1696

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 6. Resize behaviour
- 2. **Behaviour-driven update — `0x1442014f0`** (`CRenderTargetBehaviour::Update`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1697
- 3. **Frame tick — `0x144234330`**: iterates `mgr->0xd8` (behaviour list) and accumulates the frame — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1698
- `FUN_1423c7920()+0x14` and multiplies the logical size by it before the bucketed resize. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1699

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 7. MSAA
- colour + depth format, results into `device+0x40`) — see `RD3D-DEVICE12.md`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1700

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 9. Pass → target wiring (what this unlocks)
- `1` post) owns a 0x40-byte-record vector at `passRenderer+0xd8`; — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1701

## 7.E2 Evidence — render-target manager and descriptors (source `anno1800/reference/testings/RD3D-TARGETS.md`) / 10. NOT FOUND
- clear values · No clear-value constant, colour, or `ClearRenderTargetView`/`ClearDepthStencilView` call is reachable from the target manager, the RTT table, or the IORecord builder. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1702
- `rd3d` symbol for the manager class · Only the ImGui title `"RenderTargetManager"` and the unrelated script-registry strings `"RenderTargetContainer"` / `"CRenderTargetBehaviour"` exist. The C++ class name is not logged, so `CRenderTargetManager` is a *descriptive* name. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1703

## 7.E3 Evidence — RF_* format ids (source `anno1800/engine/ANNO1800-RENDER-FORMAT-IDS.md`)
- `0x1` · 1 · `RF_D16` · `0x141eeb3ef` / `0x141eeb409` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1709
- `0x2` · 2 · `RF_D24S8` · `0x141eeb418` / `0x141eeb432` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1710
- `0x3` · 3 · `RF_D32FS8` · `0x141eeb441` / `0x141eeb45b` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1711
- `0x4` · 4 · `RF_D32F` · `0x141eeb46a` / `0x141eeb484` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1712
- `0x5` · 5 · `RF_R8G8B8X8` · `0x141eeb493` / `0x141eeb4ad` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1713
- `0x6` · 6 · `RF_R8G8B8A8` · `0x141eeb4bc` / `0x141eeb4d6` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1714
- `0x7` · 7 · `RF_R8G8B8A8_SNORM` · `0x141eeb4e5` / `0x141eeb4ff` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1715
- `0x8` · 8 · `RF_R8G8B8A8_SRGB` · `0x141eeb50e` / `0x141eeb528` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1716
- `0x9` · 9 · `RF_B8G8R8A8` · `0x141eeb537` / `0x141eeb551` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1717
- `0xa` · 10 · `RF_A8` · `0x141eeb560` / `0x141eeb57a` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1718
- `0xb` · 11 · `RF_R8` · `0x141eeb589` / `0x141eeb5a3` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1719
- `0xc` · 12 · `RF_R8G8` · `0x141eeb5b2` / `0x141eeb5cc` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1720
- `0xd` · 13 · `RF_R8G8B8` · `0x141eeb5db` / `0x141eeb5f5` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1721
- `0xe` · 14 · `RF_R5G6B5` · `0x141eeb604` / `0x141eeb61e` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1722
- `0xf` · 15 · `RF_R24X8` · `0x141eeb62d` / `0x141eeb647` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1723
- `0x10` · 16 · `RF_R8_UINT` · `0x141eeb656` / `0x141eeb670` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1724
- `0x11` · 17 · `RF_R16` · `0x141eeb67f` / `0x141eeb699` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1725
- `0x12` · 18 · `RF_R16F` · `0x141eeb6a8` / `0x141eeb6c2` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1726
- `0x13` · 19 · `RF_R16_UINT` · `0x141eeb6d1` / `0x141eeb6eb` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1727
- `0x14` · 20 · `RF_R32F` · `0x141eeb6fa` / `0x141eeb714` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1728
- `0x15` · 21 · `RF_R32_UINT` · `0x141eeb723` / `0x141eeb73d` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1729
- `0x16` · 22 · `RF_R16G16F` · `0x141eeb74c` / `0x141eeb766` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1730
- `0x17` · 23 · `RF_R32G32F` · `0x141eeb775` / `0x141eeb78f` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1731
- `0x18` · 24 · `RF_R32G32_UINT` · `0x141eeb79e` / `0x141eeb7b8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1732
- `0x19` · 25 · `RF_R32G32B32F` · `0x141eeb7c7` / `0x141eeb7e1` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1733
- `0x1a` · 26 · `RF_R32G32B32_UINT` · `0x141eeb7f0` / `0x141eeb80a` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1734
- `0x1b` · 27 · `RF_R16G16B16A16F` · `0x141eeb819` / `0x141eeb833` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1735
- `0x1c` · 28 · `RF_R16G16B16A16_UINT` · `0x141eeb842` / `0x141eeb85c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1736
- `0x1d` · 29 · `RF_R32G32B32A32F` · `0x141eeb86b` / `0x141eeb885` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1737
- `0x1e` · 30 · `RF_R32G32B32A32_UINT` · `0x141eeb894` / `0x141eeb8ae` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1738
- `0x1f` · 31 · `RF_R10G10B10A2` · `0x141eeb8bd` / `0x141eeb8d7` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1739
- `0x20` · 32 · `RF_R11G11B10F` · `0x141eeb8e6` / `0x141eeb900` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1740
- `0x21` · 33 · `RF_BC1` · `0x141eeb90f` / `0x141eeb929` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1741
- `0x22` · 34 · `RF_BC1_SRGB` · `0x141eeb938` / `0x141eeb952` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1742
- `0x23` · 35 · `RF_BC2` · `0x141eeb961` / `0x141eeb97b` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1743
- `0x24` · 36 · `RF_BC2_SRGB` · `0x141eeb98a` / `0x141eeb9a4` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1744
- `0x25` · 37 · `RF_BC3` · `0x141eeb9b3` / `0x141eeb9cd` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1745
- `0x26` · 38 · `RF_BC3_SRGB` · `0x141eeb9dc` / `0x141eeb9f6` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1746
- `0x27` · 39 · `RF_BC4` · `0x141eeba05` / `0x141eeba1f` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1747
- `0x28` · 40 · `RF_BC5` · `0x141eeba2e` / `0x141eeba48` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1748
- `0x29` · 41 · `RF_BC6H_UNSIGNED` · `0x141eeba57` / `0x141eeba71` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1749
- `0x2a` · 42 · `RF_BC6H_SIGNED` · `0x141eeba80` / `0x141eeba9a` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1750
- `0x2b` · 43 · `RF_BC7` · `0x141eebaa9` / `0x141eebac3` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1751
- `0x2c` · 44 · `RF_BC7_SRGB` · `0x141eebad2` / `0x141eebaec` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1752

## 7.E3 Evidence — RF_* format ids (source `anno1800/engine/ANNO1800-RENDER-FORMAT-IDS.md`) / Consequences
- Height0 = 0xb `RF_R8`, Gloss0 = 0xc `RF_R8G8` — the viewer's `ShippedBakeFormats` (UNORM: the _SRGB/_SNORM/_UINT — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1753
- The name → DXGI step (e.g. `RF_R8` → `DXGI_FORMAT_R8_UNORM`) is the name itself; the engine's own — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1754

## 8. Renderers, managers, vtables (digest; detail §8.E1 RENDERERS, §8.E2 VTABLES, §2.E2 RENDER-MAP)
- 26 renderers at `engine+0x230` (base `rd3d::CRendererBase 0x1451fbff8`, secondary `0x1451fd280`), vtables `0x1451fcbe0` (0x00 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1758
- CMiscRenderer) … `0x1451fcef0` (0x19); 40 managers (base `rd3d::CManagerBase 0x145207908`). Generated slot tables: source listing and — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1759
- `engine/engine-vtables.tsv` (→ `ANNO1800-20-EXE-MAP-TOOLING.md`); every address kept in §8.E2. Cloth = renderer 0x05 (§C-16). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1760

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`)
- scripts · `Decomp.java`, `Vtables.java`, `Disasm.java` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1766
- raw output · `RD3D-RENDERERS-DECOMPILED.txt` (one `===== FUNCTION AT <addr> =====` block per function) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1767

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0. Method and coverage
- Only one address in the whole set had no function: `0x1451fd4e0`, which is the RTTI COL of — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1768

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 1.1 Renderer base layout
- `0x141da1ac0` · erase `param_2` from `this+8..+0x10`, then `this->vtable[0x98](this, param_2)` · **RemoveChild** — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1769
- `0x141da1a20` · for each child: `child->vtable[0x18](child)` · child stage A — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1770
- `0x141d89c30` · for each child: `child->vtable[0x20](child)` · child stage B — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1771
- `0x141d8cea0` · for each child: `child->vtable[0x28](child)` · child stage C — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1772
- registered pass. The value stored in `PassRecord.target` is therefore *not* the renderer but a — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1773
- `this`. This is why the model pass callbacks write at `this+0x1278..0x12a0` while — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1774
- `CMiscRenderer` itself is only `0x8e8` bytes: the child is `0x1338` bytes. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1775

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 1.2 Vtable slot semantics
- 0 · `0x00` · **deleting destructor** `~Class()` · writes derived vptr, then base vptr `0x1451fbff8`, calls base dtor, `operator delete(this, size)` if flag bit 0 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1776
- 2 · `0x10` · **`Init()` / load resources** · loads `data/shaders/...`, creates constant buffers, returns 1 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1777
- 3 · `0x18` · **`Shutdown()`** · releases the objects created by slot 2, then calls slot 13 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1778
- 5,6,7 · `0x28..0x38` · empty virtuals · all point at `0x14004ee00`, a 3-byte `ret` (ICF-folded with `_guard_check_icall`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1779
- 20 · `0xa0` · getter: `return this+0x68` or `this+0x78` · `0x140a512e0` / `0x14020bc40` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1780

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 1.3 Per-renderer enable bit (`engine+0x304` / `engine+0x308`)
- 0x00 · CMiscRenderer · `141d8bda0` · 7 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1781
- 0x01 · Renderer<0x01> terrain · `141da4c90` · 1 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1782
- 0x02 · Renderer<0x02> props · `141d82980` · 0x0c — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1783
- 0x03 · Renderer<0x03> streets · `141da4230` · 2 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1784
- 0x04 · Renderer<0x04> decals · `141d89970` · 3 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1785
- 0x05 · **CClothRenderer** · `141d86000` · 8 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1786
- 0x0a · **CParticleRenderer** · `141d95f60` · 6 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1787
- 0x0b · Renderer<0x0b> sky · `141da2400` · 9 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1788
- 0x0d · Renderer<0x0d> ImGui · `141d0b8f0` · 0 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1789
- 0x12 · Renderer<0x12> physics · `141d9e250` · 0x0b — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1790
- 0x16 · Renderer<0x16> underwater · `141da71d0` · 0x0d — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1791
- 0x17 · Renderer<0x17> undiscovered · `141da8a00` · 0x0e — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1792
- 0x19 · Renderer<0x19> distance cluster · `141d8a050` · 0x11 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1793
- Bits 0xa, 0xf, 0x10 and 0x12+ are not used by any renderer. Bit 0x0f of `engine+0x310` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1794

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 1.4 Master table
- 0x00 · **CMiscRenderer** · `0x1451fcbe0` · `0x141d93480` · 0x8e8 · 0x1338 / `0x145206438` · models, cutout, decals, SSR, GPU model culling (`model_culler.fx`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1795
- 0x02 · `Renderer<0x02>` props · `0x1451fc0f0` · inline · 0xe8 · 0x80f8 / `0x145205638` · props draw + GPU prop culling (`prop_culler.fx`), source of dynamic vegetation — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1796
- 0x03 · `Renderer<0x03>` streets · `0x1451fc400` · inline · 0x68 · ? / `0x1451fa428` · street segments in 6 material buckets — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1797
- 0x04 · `Renderer<0x04>` decals · `0x1451fcc90` · inline · 0xa8 · 0x4040 / `0x1451ec960` · decal batches, before/after streets — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1798
- 0x05 · **CClothRenderer** · `0x1451fd108` · inline · 0xe0 · 0x538 / `0x1451f08b0` · cloth sim (`UpdateClothSimVertexSB`) + 4 draw modes — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1799
- 0x06 · `Renderer<0x06>` · `0x1451fd2a0` · inline · 0x20 · 0x10 / `0x1451f09e8` · empty sentinel, no passes — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1800
- 0x07 · `Renderer<0x07>` SSAO · `0x1451fbd88` · inline · 0x38 · 0x3e8 / `0x1451fa700` · 6-dispatch compute SSAO — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1801
- 0x0a · **CParticleRenderer** · `0x1451fcae8` · `0x141d95f80` · 0x1a88 · 0x3100 / `0x145206640` · 4 particle phases (reflection/wave/early/after-transparent) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1802
- 0x0b · `Renderer<0x0b>` sky · `0x1451fbe50` · inline · 0x140 · 0x10 / `0x1451fa738` · sky dome + atmospheric scattering — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1803
- 0x0c · `Renderer<0x0c>` copy/post · `0x1451fc600` · inline · 0x138 · 0x198 / `0x145206370` · copy, read-only depth bind/unbind, post effects — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1804
- 0x0d · `Renderer<0x0d>` ImGui · `0x1451fca20` · inline · 0x30 · ? / `0x145208e00` · ImGui draw — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1805
- 0x0e · `Renderer<0x0e>` light · `0x1451fc890` · inline · 0x178 · 0x1268 / `0x145208c28` · point/spot/quad/projector light volumes, lens flares, SSR source copy — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1806
- 0x10 · `Renderer<0x10>` ghost · `0x1451fce28` · inline · 0x1c0 · 0x128 / `0x145208cd8` · ghost/hologram shadows, opaque, transparent — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1807
- 0x11 · **CPhoenixRenderer** · `0x1451fc4f0` · `0x141d99810` · 0x440 · 0xc00 / `0x145206608` · Phoenix sprite/UI renderer + `PHOENIXDUMP` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1808
- 0x12 · `Renderer<0x12>` physics · `0x1451fc6d8` · inline · 0x80 · ? / `0x145206338` · physics debug geometry (3 modes) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1809
- 0x13 · `Renderer<0x13>` borderline · `0x1451fd1d8` · inline · 0xf8 · 0x350 / `0x1451f0980` · border lines / intersecting circles — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1810
- 0x14 · `Renderer<0x14>` arrows/misc · `0x1451fc7c8` · `0x141d90530` · 0x200 · 0x1d38 / `0x145206ab0` · arrows, build grid, terrain lines, misc — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1811
- 0x15 · `Renderer<0x15>` environment · `0x1451fd010` · inline · 0xa0 · 0x61b8 / `0x145209230` · fog/scattering volumes, snow, rain, debris, cloud layer — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1812
- 0x17 · `Renderer<0x17>` undiscovered · `0x1451fc1a0` · inline · 0x40b0 · 0x2040 / `0x1451fa1d8` · undiscovered-map + blur — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1813
- 0x19 · `Renderer<0x19>` distance cluster · `0x1451fcef0` · inline · 0x50 · ? / `0x1451ebfb0` · distance-cluster atlas — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1814
- `?` = the factory calls `FUN_1443d5968()` with no immediate visible in the decompilation, so the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1815

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 2. GPU command vocabulary used by the renderers
- `ctx->vtable[0xa8]` · `(count, start, baseVertex, x)` · `141dcbe40`: `(6*n, 6*first, ibSize/stride, 0)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1816
- `ctx->vtable[0xb0]` · `(count, 0, start, base, instances, 0)` · `141ccc3e0`, `141df23b0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1817
- `ctx->vtable[0x98]` · `(count, start)` · `141ccc760`, `141ed1380` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1818
- `ctx->vtable[0xa0]` · `(count, start, base, ...)` · `141e496a0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1819
- `ctx->vtable[0xc8]` (200) · `(groupsX, groupsY, groupsZ)` — compute dispatch · `141dc4680`: `((w+15)>>4, (h+15)>>4, 1)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1820
- `ctx->vtable[0x140]` (320) · `(dst, src, 0, ...)` — resource copy · `141ee68f0`, `141ee6030` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1821
- `ctx->vtable[0x148]` · `(dst, ..., src, ...)` — sub-region copy · `141ee6030` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1822
- `ctx->vtable[0x150]` · `(..., 1)` — indirect/instanced execute · `141d1a460`, `141ee6030` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1823
- `ctx->vtable[0x178]` · `(view, slot, 0xffffffff, value)` — UAV clear · `141dc1350`, `141dc28d0`, `141e4aa90` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1824
- `ctx->vtable[0x190]` (400) · `(resource, slot, 0xffffffff)` — UAV/SRV set · `141d944d0`, `141dc1350` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1825
- constant block `+0x48/+0x38/+0x40/+0x50` · `(data,size)` then `commit` · `141de4da0`, `141dcbe40` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1826
- `FUN_141cdd150(scene, pass)` / `FUN_141cdd240(...)` / `FUN_141cdd310()` / `FUN_141cdd200()` are — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1827

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 3. Pass graph — all 70 registrations
- block `0x141c39320..0x141c398d0`; a thunk either jumps straight to a renderer method or sets up — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1828
- 0x0b · Terrain (Z Pre-Pass) · 0x01 · `141c39320` · `141de4180` → `141de4c10(t,2,6)(t,0,5)(t,1,5)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1829
- 0x0b · CutOut (Z Pre-Pass) · 0x00 · `141c39350` · `141ed5410` (mode `(e+0x310>>1)&1`, mask `0x40`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1830
- 0x0a · Inland Water SSR · 0x09 · `141c393c0` · `141e42360` → `141e42910(t,i,4)` for 3 chunks — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1831
- 4–7 · Terrain Shadow · 0x01 · `141c39400` · `141de4c10(t,6,4)(t,5,3)` if `t+0x10 != 0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1832
- 4–7 · Cloth Shadow · 0x05 · `141c39460` · `141c826d0` → `141cefe50(ctx,2,0x10,t)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1833
- 4–7 · Physics Shadow · 0x12 · `141c39470` · `141ee2ea0` → `141ee2ff0(t,2)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1834
- 4–7 · Ghost Shadows · 0x10 · `141c39480` · `141e3b250(t,0xe)(t,3)(t,0x13)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1835
- 0x08 · Terrain Reflection · 0x01 · `141c39500` · `141de4c10(t,3,7)(t,4,8)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1836
- 0x08 · Cloth Reflection · 0x05 · `141c39530` · `141c82610` → `141cefe50(ctx,8,...)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1837
- 0x02 · Terrain · 0x01 · `141c39550` · `141de4c10(t,2,2)(t,0,0)(t,1,1)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1838
- 0x02 · Decals before Streets · 0x04 · `141c39590` · `141ccdd80` → `141cf1f60(m,1,...)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1839
- 0x02 · Decals after Streets · 0x04 · `141c395b0` · `141ccde40` → `141cf1f60(m,2,...)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1840
- 0x02 · Cloth · 0x05 · `141c39600` · `141c82490` → `141cefe50(ctx,1,...)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1841
- 0x02 · Physics · 0x12 · `141c39630` · `141ee2f10` → `141ee2ff0(t,1)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1842
- 0x02 · Opaque Ghost Effects · 0x10 · `141c39640` · `141e3b250(t,0xd)(t,2)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1843
- 0x03 · Render Inland Waters · 0x09 · `141c39700` · `141e42270` → `141e42910(t,i,{1,2,3})` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1844
- 0x03 · Transparent Cloth · 0x05 · `141c39730` · `141c82550` → `141cefe50(ctx,4,...)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1845
- 0x03 · Transparent Physics · 0x12 · `141c39740` · `141ee2f80` → `141ee2ff0(t,8)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1846

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x00 — CMiscRenderer (vtable `0x1451fcbe0`, ctor `0x141d93480`, 0x8e8 bytes)
- Name proven by the allocation tag `"rd3d::CMiscRenderer::UpdateDecalOutlines"` in — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1847
- `FUN_141d92a40` (body `0x141d92a40..0x141d9347d`, immediately before the ctor `0x141d93480`); — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1848
- 0 · `141d93670` · deleting dtor (releases the base sub-objects, `operator delete(this,0x8e8)`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1849
- 2 · `141d93740` · `Init` (see below) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1850
- 3 · `141d93c90` · `Shutdown`: frees the 7-target group, walks the maps at `+0xd8`/`+0x200`, releases GPU buffers `+0x8c0..+0x8d8`, calls slot 13 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1851
- 4 · `141d93f50` · ready gate: `this+0xa8` and `this+0x8b8` non-null with `+0x151` set and `this+0x8e0 != 0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1852
- 8 · `141d94110` · per-frame instance/LOD upload for the GPU culler — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1853
- 10 · `141d94490` · trivial — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1854
- 12 · `141d946b0` · trivial — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1855
- 13 · `141d93f90` · per-frame reset: clears every child's `+0x40` vector, `+0x70`/`+0x88` lists, `+0xc0` state, zeroes `+0x210..+0x8a8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1856
- 18 · `141d947b0` · allocates **0x1338** bytes, child vtable `0x145206438` (a ModelRenderContext) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1857
- 20 · `141d948f0` · getter — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1858
- `(this+0x38 - this+0x30)/0x14` items, builds a GPU buffer of `(this+0x98-this+0x90)/0x30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1859
- records via `ctx->vtable[0xa8]`, caches it in `this+0x1b` (map) and stores the handle at — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1860
- `this+0x1d`. `slot 11` (`141d944d0`) then binds the damage texture to target 0 and, when the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1861
- `this+0x1280` = transparent stage, `this+0x1290/+0x1298/+0x12a0` = per-view constant block): — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1862
- CutOut (Z Pre-Pass) · `141ed5410` · mode `(engine+0x310>>1)&1`, `FUN_141f1dff0(ctx, 0x40, viewMask, this, &LAB_141ed6ba0)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1863
- Model Shadow · `141ed5290` · computes cascade `i = (DAT_1462bc718+0x550 - +0x548)/0x30 - 1`; only if the TLS view's cascade id `== i+4`; sets mode 4 and calls `FUN_141f1e400(this, entry[0], entry[1], entry+2)` for each 0x48-byte entry of `this+0x1320` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1864
- `scene->+0x30..+0x38` (per-view list), matches `entry->+4 & categoryMask` and — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1865
- `entry->+8 == view`, then for every node in `scene->+0x48` map calls — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1866

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x01 — `Renderer<0x01>` terrain (vtable `0x1451fc358`, ctor `0x141da4cb0`, 0x1e0 bytes)
- 0 · `141da4e50` · deleting dtor (releases 8 sub-objects) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1867
- 2 · `141da4f80` · `Init` (see below) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1868
- 3 · `141da5010` · `Shutdown`: unregisters `+0x1a0/+0x188/+0x190/+0x198` from their managers, then slot 13 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1869
- 13 · `141da5210` · per-frame reset + priority-queue rebuild — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1870
- 15 · `141da5770` · reload: if `DAT_1462bc5e8+0x1b0 & 0x20`, re-run `141da5990(this,i)` for i=0..2 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1871
- 18 · `141da6340` · allocates a terrain node (vtable `0x1451fa2e8`), zeroes its 0x21-qword state and calls its `vtable[1]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1872
- 20 · `0x145670210` · RTTI COL (not code) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1873
- `FUN_141dcd350()` (frustum test); then walks `this+0xb8..+0xc0` (visible terrain nodes) and calls — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1874
- `FUN_141ddf4c0` per node, then `this+0xd0..+0xd8` and for each node — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1875
- `this+0x100` nodes, empties `+0xe8/+0xf0`, then for each of 7 map entries at `this+0x118` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1876
- `this+0x98` using comparator `*(this+0xb0)`; resets `+0x1ac..+0x1d8`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1877
- targets from `DAT_1462bc758+0x50/0x58/0x60/0x68` to `this+0x90/+0x98/+0xa0/+0xa8`, then walks — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1878
- (light direction `DAT_1462bc670+0x38`, view matrix `node+0xb0`, terrain scale `node+0xa4/0xa8`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1879
- splat weights `node+0x51c/0x528`, `DAT_14550d700`), then per patch: binds — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1880
- `this+0xb0/+0xc0/+0xc8` (albedo/normal/height or similar) and `this+0x20/+0x28`, writes a — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1881
- 0x3c-byte per-patch block at `this+0xd0/+0xe0..+0x108` (layer index, blend weights, UV scale — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1882
- `node+0x80+((char)node[1]*3 + node[9])*4`, `node+0x98+...`), and issues — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1883

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x02 — `Renderer<0x02>` props (vtable `0x1451fc0f0`, ctor inline, 0xe8 bytes)
- 0 · `141da04c0` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1884
- 2 · `141da0540` · `Init`: `data/shaders/include/constants_prop.fxh` + `data/shaders/fx/prop_culler.fx`, define `PROP_CULLER_THREAD_GROUPS_X` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1885
- 3 · `141da0750` · `Shutdown` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1886
- 4 · `141da08d0` · ready gate (`+0x70`, `+0xb8`, `+0xe0`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1887
- 8 · `141da0910` · instance upload: `FUN_1400ca070` ×2 + `FUN_141cecd10` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1888
- 10 · `141da0ad0` · binds `this+0xd0` into target `this+0xe0` slot 3 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1889
- 11 · `141e083f0` · sets `this+0x64 = 1` and calls `FUN_1400c9fe0(manager, this+0x60)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1890
- 13 · `141da0b10` · reset + `FUN_141e065a0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1891
- 15 · `141da0c80` · reload (`FUN_141da0f10`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1892
- 18 · `141da0cb0` · allocates **0x80f8** bytes, child vtable `0x145205638` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1893
- `this+0x8090 != 0`, `FUN_141f087a0(this)`, `iVar5 == cascade+4`, then calls — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1894
- `this+0x80e0`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1895
- `*(scene+0x28) & viewMask`, scans the 0x14-stride table at `scene+0x30..+0x38` for — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1896

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x03 — `Renderer<0x03>` streets (vtable `0x1451fc400`, ctor inline, 0x68 bytes)
- 0 · `141da4350` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1897
- 2 · `141da43d0` · `Init`: loads `data/shaders/fx/street.fx` into `this+0x28`, owner tag `this+0x20` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1898
- 3 · `141da4440` · `Shutdown`: calls slot 13 and unregisters `this+0x28` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1899
- 12 · `141da44c0` · street visibility/LOD update: per node computes `fade = (limit - node+0x54)/node+0x58` for material modes 2/3/5 into `node+0x60`, then submits via `FUN_141dc5040(this, this+0x48, count, ...)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1900
- 13 · `141da49a0` · reset — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1901
- 18 · `141da49f0` · allocates a child with vtable `0x1451fa428` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1902
- 20 · `0x14566f6f8` · RTTI COL — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1903
- `141dcb800` collects street segments into **6 buckets** at `this+0x48/+0x60/+0x78/+0x90/+0xa8/+0xc0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1904
- (keyed by material class `node+0x50`, cutout bits, and LOD), then calls — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1905
- selects the pipeline variant by bucket (`switch(param_3)`: 0/1/3 bind `node+0x78`, 4 binds — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1906
- `node+0x80`, 5 binds `node+0x90`, 6 binds `node+0x78` then sets `param_3 = node[0x5c]+6`); — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1907
- writes per-batch constants at `this+0x20..+0x40` (texture index, UV scale, fade); — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1908
- for bucket 3 computes LOD fade `clamp((DAT_14550dd90 - dist)/DAT_14550dce0, 0, 1)` and — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1909
- `clamp((DAT_14550dde8 - dist)/DAT_14550dd78, 0, 1)`; — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1910
- per segment: binds `node+0x70` (and `node+0x88`), uploads a 0x24/0x40-byte constant block via — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1911

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x04 — `Renderer<0x04>` decals (vtable `0x1451fcc90`, ctor inline, 0xa8 bytes)
- 0 · `141d89990` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1912
- 2 · `141d89a10` · `Init`: `data/shaders/include/constants_decal.fxh` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1913
- 3 · `141d89ad0` · `Shutdown` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1914
- 8 · `141d89b60` · `FUN_1400ca070` instance upload — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1915
- 13 · `141d89c70` · reset (`FUN_1400c9fe0` + clear lists) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1916
- 18 · `141d89dc0` · allocates **0x4040** bytes, child vtable `0x1451ec960` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1917

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x05 — **CClothRenderer** (vtable `0x1451fd108`, ctor inline, 0xe0 bytes)
- **Correction to the inventory**: the `"rd3d::CClothRenderer::UpdateClothSimVertexSB"` literal — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1918
- (`141d866a0` = `thunk_FUN_141d87840`). Renderer 0x0f never calls it. Renderer 0x05 is therefore — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1919
- 0 · `141d86020` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1920
- 3 · `141d861b0` · `Shutdown` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1921
- 8 · `141d863b0` · cloth simulation step: `FUN_141c91530`, `FUN_141d88020`, `FUN_141d88420`, `FUN_141e51d70`, `FUN_1443fce20` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1922
- 10 · `141d866b0` → `141d86740` · second sim stage — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1923
- 13 · `141d86290` · reset — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1924
- 18 · `141d866c0` · allocates **0x538** bytes, child vtable `0x1451f08b0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1925

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x06 — `Renderer<0x06>` (vtable `0x1451fd2a0`, ctor inline, 0x20 bytes)
- 0 · `141d846a0` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1926
- 3 · `141d84700` · calls slot 13 and returns — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1927
- 18 · `141d84710` · allocates **0x10** bytes, child vtable `0x1451f09e8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1928

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x07 — `Renderer<0x07>` SSAO (vtable `0x1451fbd88`, ctor inline, 0x38 bytes)
- 0 · `141da3c00` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1929
- 2 · `141da3c70` · `Init`: `data/shaders/include/constants_ssao.fxh` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1930
- 3 · `141da3cf0` · `Shutdown` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1931
- 4 · `141da3dc0` · ready gate (`+0x28`, `+0x30`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1932
- 15 · `141da3df0` · reload: `FUN_141da3ee0` + `FUN_141dc3db0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1933
- 18 · `141da3e50` · allocates **0x3e8** bytes, child vtable `0x1451fa700` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1934

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x08 — `Renderer<0x08>` water (vtable `0x1451fb800`, ctor inline, 0xe8 bytes)
- 9 · `141daa5b0` · advances the simulation clock: `this+0x40 += (deviceRefresh/DAT_14550df10)*DAT_14550d580` when no explicit pass. **No `.pdata` record** (leaf; slots 3, 4 and 9 all sit in the gap `0x1daa44a..0x1daa600`) — extent from flow, not from `.pdata`; see `docs/audit/CORRECTIONS-2026-11-13.md` §4 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1935
- **Water FFT simulation** `141d1a1b0` — requires `this+0x10/+0x128/+0x150`, the water manager — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1936
- `DAT_1462bc658+0x28` and `DAT_1462bc748+0x90`. If the cascade list `+0x4658..+0x4660` is — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1937
- non-empty it calls `FUN_141d18260(...)`, then binds `this+0x70` (wave-particle map) and — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1938
- `ctx->vtable[0xc8](ctx, 0x10, 0x10, 1)`. Finally `FUN_141d185b0(water,1,...)` and — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1939
- `FUN_141d185b0(water,0,...)` (the two propagation/assemble steps). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1940
- `DAT_1462bc5e8+0xf5` set, `this+0x190` set and the two buffers `this+0xd0/this+0xd8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1941
- valid. Binds `this+0xf8/+0x100/+0x108/+0x110/+0x118` from the ping-pong pair selected by — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1942
- `(this+0x194>>2)&3`, then `ctx->vtable[0xc8](ctx, 16, 16, 1)` per batch. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1943

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x09 — `Renderer<0x09>` inland water (vtable `0x1451fc978`, ctor inline, 0x38 bytes)
- 15 · `141d8cee0` · reload (`FUN_141d8d020`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1944
- `(this,1,3)` for the extra shoreline chunk when `DAT_1462bc7b0+0xe0` is set. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1945
- `141e42910` binds `DAT_1462bc748+0xa8/0xb0/0xb8/0xc0` to `this+0x28/+0x30/+0x38/+0x40`, then — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1946

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x0a — **CParticleRenderer** (vtable `0x1451fcae8`, ctor `0x141d95f80`, 0x1a88 bytes)
- 0 · `141d96380` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1947
- 2 · `141d964a0` · `Init`: `data/shaders/include/constants_particle.fxh` + `FUN_141d96fd0`/`FUN_141d973f0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1948
- 3 · `141d96620` · `Shutdown` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1949
- 8 · `141d96720` · particle simulation: `FUN_141d996f0` ×4, `FUN_141d97be0`, `FUN_141d97f20`, `FUN_141d98260` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1950
- 11 · `141d969c0` · `FUN_1400c9fe0` on the particle manager — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1951
- 13 · `141d96b00` · reset — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1952
- 18 · `141d96b80` · allocates **0x3100** bytes, child vtable `0x145206640` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1953
- 20 · `0x145670be8` · RTTI COL — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1954
- `(texture, layer, sortKey)` at `this+0x30d8/+0x30e0/+0x30e4` and only rebinds when it changes. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1955

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x0b — `Renderer<0x0b>` sky (vtable `0x1451fbe50`, ctor inline, 0x140 bytes)
- 0 · `141da2420` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1956
- 2 · `141da2490` · `Init`: `data/shaders/include/constants_scattering.fxh` + `data/shaders/fx/sky.fx` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1957
- 3 · `141da2570` · `Shutdown` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1958
- 4 · `141da2640` · ready gate — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1959
- 6 · `141da2680` · clears bit 0 of `this+0x13c` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1960
- 9 · `141da2690` · `FUN_1443fe4c0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1961
- 11 · `141da2760` · **sky draw**: binds `this+0x28`, sets `this+0x13c · = 2`, `FUN_141cdd150(scene,0)` / `FUN_141db3080`, builds `this+0x78/+0x80` constants and draws — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1962
- 13 · `141da2e10` · `FUN_141e0d200` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1963
- 18 · `141da2ea0` · allocates **0x10** bytes, child vtable `0x1451fa738` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1964
- `DAT_1462bc638+0x28`. It binds `this+0x18`/`this+0x20`, then per batch — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1965
- `DAT_1462bc7d0+0x4d60+0x4cf9` is set it repeats with `ctx->vtable[0x98](ctx, 4)` (wireframe/ — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1966

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x0c — `Renderer<0x0c>` copy/post (vtable `0x1451fc600`, ctor inline, 0x138 bytes)
- 0 · `141d9e510` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1967
- 2 · `141d9e580` · `Init`: `data/shaders/include/constants_posteffect.fxh` + `data/shaders/fx/copy.fx`; vertex format `P3f_T2f`, `PostEffectQuadVB` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1968
- 3 · `141d9eaf0` · `Shutdown` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1969
- 4 · `141d9ecd0` · ready gate (`+0x28`, `+0x30`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1970
- 7 · `141d9ecf0` · trivial — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1971
- 15 · `141d9edb0` · builds the post-effect enable mask at `this+0xf8` from `DAT_1462bc5e8+0x184..0x189` (bits 2,4,8,0x20,0x4000) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1972
- 18 · `141d9fdb0` · allocates **0x198** bytes, child vtable `0x145206370` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1973
- copies the resolved target; otherwise binds `this+0xf0` and calls — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1974
- `FUN_141ee53d0(...)`; if quality > 0 it also runs the upscale path with — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1975
- **Post-GUI Post Effects** `141ee66a0` — same chain with `FUN_141ee5680` and — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1976

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x0d — `Renderer<0x0d>` ImGui (vtable `0x1451fca20`, ctor inline, 0x30 bytes)
- 0 · `141d8c830` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1977
- 2 · `141d8c890` · `Init`: `data/shaders/include/constants_gui.fxh` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1978
- 3 · `141d8a2a0` · `Shutdown` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1979
- 18 · `141d8c900` · child with vtable `0x145208e00` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1980
- `FUN_141c8b740(ctx)` / `FUN_141c8b7f0(ctx)`, calls `ctx->vtable[0x68](ctx, &param)` to fetch the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1981
- current ImGui draw data and `FUN_141e3d650(this)` to emit it. The second `ImGui` registration — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1982

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x0e — `Renderer<0x0e>` light volumes / lens flare (vtable `0x1451fc890`, ctor inline, 0x178 bytes)
- 0 · `141d8d090` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1983
- 2 · `141d8d180` · `Init`: `data\shaders\fx\light.fx` + `data/graphics/effects/lens/lensflare.psd`; defines `NUM_LIGHT_CONSTANTS`, `CONSTANTS_PER_POINT_LIGHT`, `CONSTANTS_PER_POINT_LIGHT_LENSFLARE`, `CONSTANTS_PER_SPOT_LIGHT`, `CONSTANTS_PER_QUAD_LIGHT`, `CONSTANTS_PER_PROJECTOR_LIGHT` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1984
- 3 · `141d8d4a0` · `Shutdown` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1985
- 7 · `141d8d690` · resolution/scale for light volumes: `this+0x168 = (renderScale/…) * 2*width` using `FUN_141ee3200`, `FUN_144b9b450` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1986
- 9 · `141d8d7c0` · `FUN_141e45020` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1987
- 13 · `141d8d7f0` · `FUN_141ced200` ×5 + `FUN_140f03d80` ×2 (releases the 5 light-type buffers) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1988
- 18 · `141d8ef50` · allocates **0x1268** bytes, child vtable `0x145208c28` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1989
- and `DAT_1462bc6a0+0x28` non-null: for the 0x30-stride light array it calls — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1990
- **Light Lens-Flares** `141e496a0` — skipped when `engine+0x310 & 0x20000020`; binds — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1991
- `DAT_1462bc6a0+0x170` to `this+0x20`, builds a `3*count` vertex buffer, and draws the flare — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1992
- quads with `ctx->vtable[0x98](ctx,count,0)` and `ctx->vtable[0xa0](ctx,4,0,count,...)`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1993
- `(depth, 8, -1, 0)`, `ctx->vtable[0x210](ctx)`, then binds `this+0x78/+0x80/+0x88/+0x90/+0x98` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1994

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x0f — `Renderer<0x0f>` debug (vtable `0x1451fcd60`, ctor `0x141d887f0`, 0x150 bytes)
- 0 · `141d889d0` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1995
- 3 · `141d88ae0` · `Shutdown` (`FUN_141c431f0`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1996
- 8 · `141d88c00` · `FUN_1400831e0` ×2 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1997
- 18 · `141d89530` · allocates **0x1a08** bytes, child vtable `0x1451ec580` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1998
- Passes: Debug = `141ccc3e0(this,0)` + `141ccc760(this,0)`; Transparent Debug = — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1999
- `141ccc3e0(this,1)` + `141ccc760(this,1)` + `141ccd200`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2000
- `this+0x1980 = (node[1]>>9)&1`, uploads a constant block via `FUN_141cf1e70(this+0x18,this+0x10)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2001
- `this+0x1928..0x1984` and calls `ctx->vtable[0x98](ctx, count, 0)` or — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2002

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x10 — `Renderer<0x10>` ghost (vtable `0x1451fce28`, ctor inline, 0x1c0 bytes)
- 0 · `141d8bdc0` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2003
- 2 · `141d8be80` · `Init`: `data/shaders/include/constants_ghost.fxh` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2004
- 3 · `141d8bef0` · `Shutdown` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2005
- 13 · `141d8bf60` · `FUN_141e112e0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2006
- 18 · `141d8c2d0` · allocates **0x128** bytes, child vtable `0x145208cd8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2007
- Ghost Shadows = `141e3b250(this,0xe)(this,3)(this,0x13)`, Opaque Ghost = — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2008
- `141e3b250(this,0xd)(this,2)`, Ghost Transparent = `141e3b140`, which calls — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2009
- `141e3b250(this,id)` for the 19 category ids — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2010
- `{0xf,6,0,1,7,5,8,9,10,0xc,0xb,0x10,0x11,0x12,0x14,0x16,0x15,0x17,0x18}`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2011
- calls `FUN_141f13300(&key,...)` and then `FUN_141e3b350(this, node, key, scene, category)`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2012

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x11 — **CPhoenixRenderer** (vtable `0x1451fc4f0`, ctor `0x141d99810`, 0x440 bytes)
- `./Logs/PhoenixRendererDumps/<PHOENIXDUMP>`, and its deleting destructor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2013
- (`141d99bd0`) calls `operator delete(this, 0x440)` — the size recorded for renderer 0x11. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2014
- 2 · `141d99f50` · `Init`: phoenix GUI constant buffer (see above) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2015
- 3 · `141d9a0c0` · `Shutdown`: releases the CB, clears the node list, `FUN_1402c05c0(this+0x30)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2016
- 13 · `141d9a150` · flush/dump — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2017
- 18 · `141d9cc80` · allocates **0xc00** bytes, child vtable `0x145206608` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2018
- `slot 13` (`141d9a150`) drains the command list at `this+0xc8..+0xd0`; command ids 2/3/4/5/6/7/9/0xb/0xd/0xf/0x11/0x13/0x15/0x17/0x19 each append a typed node to one of 15 vectors at — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2019
- then resets the matrix constants and, if `this+0x430`, writes a `PHOENIXDUMP` file — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2020
- case 2 draws a sprite batch (`ctx->vtable[0x98]` / `[0xa8]` after `FUN_141ee2640` + — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2021
- `FUN_141ee2750`), case 3 uploads four vertex arrays, case 4 binds — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2022

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x12 — `Renderer<0x12>` physics (vtable `0x1451fc6d8`, ctor inline, 0x80 bytes)
- 0 · `141d9e270` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2023
- 2 · `141d9e2e0` · `thunk_FUN_14f97fa80` — **unresolved** (jump into `0x14f9xxxxx`) — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2024
- 3 · `141d9e350` · `Shutdown` (`FUN_1400c9b40`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2025
- 13 · `141d9e390` · `FUN_1400c9fe0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2026
- 18 · `141d9e4b0` · child vtable `0x145206338` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2027
- Physics Shadow = `141ee2ea0` → `141ee2ff0(this,2)`, Physics = `141ee2f10` → `(this,1)`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2028
- Transparent Physics = `141ee2f80` → `(this,8)`. `141ee2ff0` sets — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2029
- `this+0x18 = FUN_141d95570(mode) - 1`, matches the same `(entry+4 & viewMask) && entry+8 == mode` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2030

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x13 — `Renderer<0x13>` borderline (vtable `0x1451fd1d8`, ctor inline, 0xf8 bytes)
- 0 · `141d84790` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2031
- 2 · `141d84940` · `Init`: `data/shaders/fx/borderline.fx` + `MAX_INTERSECTING_CIRCLES`, `NUM_INTERSECTION_AREA_CONSTANTS`, `CONSTANTS_PER_INTERSECTION_AREA` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2032
- 3 · `141d84b10` · `Shutdown` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2033
- 8 · `141d84db0` · reset: clears `this+0xe4`, `FUN_141d858c0`, `FUN_141d85a90` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2034
- 9 · `141d84de0` · builds the border geometry (`FUN_141d828e0`, `FUN_141e06630`, `FUN_141e68d40`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2035
- 11 · `141d850b0` · `FUN_1400c9fe0`, `FUN_141c76120`, `FUN_141d85c60` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2036
- 13 · `141d84bc0` · `FUN_141c758b0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2037
- 18 · `141d85580` · allocates **0x350** bytes, child vtable `0x1451f0980` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2038

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x14 — `Renderer<0x14>` arrows / misc (vtable `0x1451fc7c8`, ctor `0x141d90530`, 0x200 bytes)
- 2 · `141d90840` · `Init`: `data/shaders/fx/misc_arrow.fx` + `data/shaders/fx/misc.fx`; `PointArrowIB`, `TerrainLineVB`, `TerrainLineIB`, `BuildGridVB`, `BuildGridStagingTex`; `NUM_GRID_HIGHLIGHT_CONSTANTS`, `NUM_WIRELINE_VERTEX_CONSTANTS`, `CONSTANTS_PER_BUILD_GRID`, `MAX_BUILD_GRID_CONSTANTS`, `CONSTANTS_PER_BUILD_GRID_STYLE`, `NUM_BUILD_GRID_STYLE_CONSTANTS`, `TERRAIN_LINE_SUBDIVISION_LENGTH` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2039
- 3 · `141d91b60` · `Shutdown` (`FUN_141c431f0`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2040
- 9 · `141d91cd0` · `FUN_141d925b0(this)` then `FUN_141d92a40(this)` (= `CMiscRenderer::UpdateDecalOutlines` — shared decal-outline update) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2041
- 13 · `141d91e70` · reset — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2042
- 18 · `141d921f0` · allocates **0x1d38** bytes, child vtable `0x145206ab0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2043
- `141ed1380` walks the arrow list at `DAT_1462bc698+0xd0`, writes a 0x1000-byte constant block — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2044
- `141ed0cd0` binds `this+0x88`, uploads grid constants and issues — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2045
- **Misc (Arrows etc.)** = `141ecf6c0`: per batch `ctx->vtable[0x98](ctx,count)` then — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2046
- `FUN_141ed19d0`, `FUN_141ed29d0`, `FUN_141ed02f0`, `FUN_141ed1680` (the four misc overlay — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2047

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x15 — `Renderer<0x15>` environment / cloud (vtable `0x1451fd010`, ctor inline, 0xa0 bytes)
- 0 · `141d8a450` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2048
- 2 · `141d8a4d0` · `Init`: `data/shaders/fx/environment.fx`; `SNOW_CELL_SIZE/EXTENDS`, `RAIN_CELL_SIZE/EXTENDS`, `DEBRIS_CELL_SIZE/EXTENDS`, `NUM_FOG_CONSTANTS`, `NUM_SCATTERING_VOLUME_CONSTANTS`, `CONSTANTS_PER_FOG_INSTANCE`, `CONSTANTS_PER_SCATTERING_VOLUME`, `POLLUTION_MAP_RESOLUTION`, `DOWNSAMPLE_FACTOR`, `RT_DOWNSAMPLED_NORMALS`, `RT_DOWNSAMPLED_DEPTH`, `RT_SCATTERING_VOLUME`; shared scattering-volume VB/IB — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2049
- 3 · `141d8b9a0` · `Shutdown` (`FUN_141e0a0f0`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2050
- 9 · `141d8ba60` · `FUN_144c0af48` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2051
- 12 · `141d8bb90` · flips parity `this+0x58 = (this+0x58 - 1) & 1` (double-buffered volume) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2052
- 13 · `141d8bbb0` · children stage C, then reset `+0x80/+0x98` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2053
- 18 · `141d8bc10` · allocates **0x61b8** bytes, child vtable `0x145209230` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2054
- **Transparent Environment** `141e32790` — binds `this+0x58/+0x60` and the downsampled — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2055
- normals/depth `+0x70/+0x78/+0x80`, marker `FUN_141d9ef70(...,6)`, `FUN_141e35010(this)`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2056
- `141e33860` (scattering volume: 4×4×4 ray-march loop, `ctx->vtable[0x98](ctx,1000,0)`), — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2057
- `141e33e60` (cloud/rain layer: `ctx->vtable[0x98](ctx,4)` and `(ctx,48000,0)`), — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2058
- `141e34290` (debris: `ctx->vtable[0x98](ctx,0x40)`), — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2059

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x16 — `Renderer<0x16>` underwater (vtable `0x1451fc290`, ctor inline, 0xe8 bytes)
- 0 · `141da71f0` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2060
- 2 · `141da7280` · `Init`: `data/shaders/fx/underwater.fx` + `NUM_UNDERWATER_NODE_CONSTANTS`, `UNDERWATER_CHUNK_SIZE`, `UNDERWATER_MIN_HEIGHT`, `UNDERWATER_MAX_HEIGHT` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2061
- 3 · `141da74a0` · `Shutdown` (`FUN_141e0d6e0`, `FUN_141e0d740`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2062
- 9 · `141da7530` · `FUN_141ded070` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2063
- 13 · `141da7670` · reset — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2064
- 18 · `141da7750` · allocates **0x2068** bytes, child vtable `0x1451fa240` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2065
- `141def770` (Underwater): for each of the two view lists (`this+0x88` and `scene+0xb8`) it binds — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2066

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x17 — `Renderer<0x17>` undiscovered (vtable `0x1451fc1a0`, ctor inline, 0x40b0 bytes)
- 0 · `141da8a20` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2067
- 2 · `141da8aa0` · `Init`: `data/shaders/fx/undiscovered.fx` + `data/shaders/fx/undiscovered_blur.fx`; `NUM_UNDISCOVERED_NODE_CONSTANTS`, `NUM_UNDISCOVERED_BLUR_CHUNK_CONSTANTS`, `UNDISCOVERED_CHUNK_SIZE` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2068
- 3 · `141da93a0` · `Shutdown` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2069
- 4 · `141da94b0` · ready gate (`+0x30`, `+0x38`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2070
- 9 · `141da94d0` · `FUN_141df0e80`, `FUN_141df1f30`, `FUN_141e14a80`, `FUN_144c0b370` ×8 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2071
- 13 · `141da9930` · reset — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2072
- 18 · `141da9d00` · allocates **0x2040** bytes, child vtable `0x1451fa1d8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2073
- `DAT_1462bc640+0x4058..+0x4060`. Per 16-byte entry it builds a 0x2020-byte constant block — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2074

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x18 — `Renderer<0x18>` SDSM (vtable `0x1451fbf50`, ctor inline, 0xc0 bytes)
- `DAT_1462bc718->vtable[1]()` true, `shadow+0x204 == 4` (4 cascades), a live view and — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2075
- The cascade constant block includes the light-space matrix `FUN_141fb18e0(...)` and a — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2076
- depth-bias term computed from the cascade's near/far and `DAT_14550e138`, `DAT_14550d7c8`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2077
- `DAT_14550d600`, `DAT_14550d7fc`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2078
- `141dc1d30` (Copy Depth After Transparent): clears `cascadeDepth` slot 0x13 and `sceneDepth` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2079

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 0x19 — `Renderer<0x19>` distance cluster (vtable `0x1451fcef0`, ctor inline, 0x50 bytes)
- 0 · `141d8a070` · deleting dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2080
- 2 · `141d8a0f0` · `Init`: `data/shaders/fx/distance_cluster.fx` + `DCLUSTER_ATLAS_WIDTH`, `DCLUSTER_ATLAS_HEIGHT`, `DCLUSTER_ATLAS_PARTITION_SIZE` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2081
- 13 · `141d8a310` · reset — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2082
- 18 · `141d8a350` · child with vtable `0x1451ebfb0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2083
- `141cd48a0` (Distance Cluster): requires a live scene at `DAT_1462bc6d8+0x30`. It binds — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2084
- `DAT_1462bc788+0x170/+0x90/+0x98` to `this+0x20/+0x28/+0x30`, then per batch binds — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2085
- `node+0x38`/`node+0x40`, writes a 0x50-byte constant block at `this+0x38..+0x48` and issues — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2086

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 5. Cross-cutting findings
- `rd3d::<Class>::<Method>` string, so no further method names can be recovered this way. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2087
- drawFn)` (models) and `FUN_141f1ffb0(...)` (props) both match — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2088
- walk the map bucket at `scene+0x48`. The `categoryMask` constants in section 4 are the only — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2089

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 6. NOT FOUND
- The draw-list entry type consumed by `FUN_141dc4680` · it calls `entry->vtable[0x28](entry,0xff,1,0,0)` and then dispatches; the entry class is outside the renderer vtables — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2090

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / 7. Reproduction
- Log lines are prefixed `... Decomp.java> ` on the first line of each `println`; strip the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2091

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / BSim similarity pass
- Can BSim name any of the 22 unnamed renderers from the 4 named ones? · **No.** No unknown renderer is a duplicate or second instance of `CMiscRenderer` / `CClothRenderer` / `CParticleRenderer` / `CPhoenixRenderer`. The strongest anchor pair is 0x04↔0x05 at 0.970 / 0.950 on two slots — and the decompiler shows it is the same algorithm over *different struct offsets*, i.e. two different classes. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2092
- Can BSim name them from the 5,592 log-string-named functions elsewhere in the binary? · **No.** Best score from any renderer/pass method to any named function outside these 39 classes is **0.577**; **zero** matches ≥ 0.70. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2093

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / B.1 Route taken, and what it cost
- Ghidra 12.2 ships `BSimH2FileDBConnectionManager` + `h2-2.2.220.jar`, and the `bsim` tool / the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2094
- shipped `AddProgramToH2BSimDatabaseScript` use exactly that path; I drove the same API from — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2095
- PyGhidra (`CreateDatabase` → `GenSignatures.scanFunctions` → `InsertRequest` → `QueryNearest`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2096
- database · `%TEMP%\opencode\annore\bsim\anno_corpus2.mv.db` (6.8 MB) — [LEAD (old doc, unconfirmed; tooling path)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2097
- template · `medium_64`, `trackcallgraph = true` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2098
- corpus contents · 5,592 functions named from the engine's own log strings (`namescan`) + 255 functions reachable from the 39 vtables + 917 depth-1 callers/callees of those — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2099
- query · `QueryNearest`, `max=600`, `thresh=0.45`, `signifthresh=0.0`, **0.3 s**; 252 bases returned matches, 229 of them above BSim's own self-significance floor of 15 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2100
- **Why not the whole binary.** A calibration run (`bsim_timing.py`, first 400 functions with bodies) — [LEAD (old doc, unconfirmed; tooling path)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2101
- bodies (`stats_final.log`), so a full-binary ingest is **≈ 12.6 h** at the observed rate. That was — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2102
- 2. value — that corpus is 98 % `FUN_…`, so a match to "some unnamed function at `0x141da1234`" — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2103
- **70 vtable slots had no `Function`** (e.g. `0x141d8bda0` = renderer 0x00 slot 1, `0x141dabc40` = — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2104
- pass 0 slot 3, `0x141dad210` = pass 4..7 slot 8). `GenSignatures` silently skips those, which would — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2105
- have left a third of the slots unanalysed. I created them with `CreateFunctionCmd` in — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2106

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / B.2 What the slots are — required to read any score
- 0 · scalar-deleting destructor · `0x141d99bd0` (0x11), `0x141dabbd0` (pass 0) — installs the vtable in the dtor — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2107
- 1 · small engine-facing initialiser; every copy starts `MOV RCX,[0x1462d7748]` (the engine singleton) · `0x141d8bda0` (0x00 and 0x10 share it), `0x141da4c90` (0x01), `0x141d9e250` (0x12) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2108
- 2 · per-renderer, 142–360 B · `0x141da4f80` (0x01), `0x141d99f50` (0x11) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2109
- 3 · per-renderer · `0x141da5010` (0x01) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2110
- 4 · `MOV AL,1; RET` at `0x14006b010` in **17 of 26** (an `IsEnabled` that defaults to true); 9 other renderers have their own body, e.g. `0x141da08d0` (0x02) · bytes at each address — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2111
- 11 · `0x141da1a20` in **17 of 26**; `0x141e083f0` (`CMP byte [RCX+0x64],0`) in 0x02/0x04/0x05/0x12; 5 other bodies · bytes at both addresses — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2112
- 13 · **execute the pass list**: iterates `this+0x8..+0x10` and calls `pass->vtable[0x28]` · `0x141d89c70` (0x04), `0x141d86290` (0x05) — see §B.4 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2113
- 14,15 · `XOR EAX,EAX; RET` at `0x140068c00` · again a wrong symbol: `?Bytes@WriteBytesCount@AK@@UEBAPEAEXZ` is a 3-byte `xor eax,eax; ret` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2114
- 18 · child-object factory: `alloc(n)`, install child vtable, call `child->vtable[1]()` · `0x141d84710` (0x06), `0x141da2ea0` (0x0b) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2115
- 20 · present in only **5** of the 26 vtables; `LEA RAX,[RCX+0x68]` (`0x140a512e0`, 0x12), `LEA RAX,[RCX+0x70]` (`0x141d948f0`, 0x00), `0x14020bc40` (0x02/0x04/0x05) · bytes at each address — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2116
- 8 · **`GetPassId()`** — a 6–7 byte constant getter, or a field read for the multi-instance class (§B.5) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2117

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / B.3 Cross-class matches, strongest real scores
- 0x00 · **CMiscRenderer** · s13 → 0x04 s13, **0.958**; s18 → 0x0a s18, **0.931** — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2118
- 0x01 ·  · s18 → 0x09 s18, **0.915**; s3 → 0x0f s3, 0.862 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2119
- 0x02 ·  · s3 → 0x17 s3, 0.880; s18 → 0x07 s18, 0.853; s13 → 0x05 s13, 0.825 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2120
- 0x03 ·  · s2 → 0x0f s2, **1.000**; s18 → 0x0d s18, 0.930; s13 → 0x15 s13, 0.927 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2121
- 0x04 ·  · s13 → 0x05 s13, **0.970**; s18 → 0x05 s18, **0.950**; s3 → 0x09 s3, 0.818 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2122
- 0x05 · **CClothRenderer** · s13 → 0x12 s13, **1.000**; s18 → 0x04 s18, **0.950**; s3 → 0x0a s3, 0.731 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2123
- 0x06 ·  · s18 → 0x0b s18, **1.000**; s13 → 0x03 s13, 0.908 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2124
- 0x07 ·  · s13 → 0x03 s13, 0.908; s18 → 0x04 s18, 0.898; s3 → 0x08 s3, 0.881 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2125
- 0x08 ·  · s13 → 0x03 s13, 0.908; s3 → 0x0f s3, 0.901; s18 → 0x02 s18, 0.802 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2126
- 0x09 ·  · s18 → 0x19 s18, **0.973**; s13 → 0x03 s13, 0.908; s3 → 0x16 s3, 0.848 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2127
- 0x0b ·  · s18 → 0x06 s18, **1.000**; s3 → 0x07 s3, 0.865; s2 → 0x09 s2, 0.752 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2128
- 0x0c ·  · s13 → 0x03 s13, 0.908; s18 → 0x0a s18, 0.804; s3 → 0x02 s3, 0.759 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2129
- 0x0e ·  · s18 → 0x10 s18, **1.000**; s2 → 0x16 s2, 0.727 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2130
- 0x10 ·  · s2 → 0x0f s2, **1.000**; s18 → 0x0e s18, **1.000**; s3 → 0x16 s3, 0.814 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2131
- 0x11 · **CPhoenixRenderer** · s3 → 0x09 s3, 0.775; s18 → 0x0a s18, 0.761; s2 → 0x13 s2, 0.733 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2132
- 0x12 ·  · s13 → 0x05 s13, **1.000**; s18 → 0x19 s18, 0.724 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2133
- 0x13 ·  · s18 → 0x10 s18, 0.826; s2 → 0x11 s2, 0.733; s3 → 0x05 s3, 0.720 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2134
- 0x14 ·  · s18 → 0x00 s18, 0.812; s3 → 0x02 s3, 0.748 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2135
- 0x15 ·  · s13 → 0x03 s13, 0.927; s3 → 0x18 s3, 0.859; s18 → 0x0a s18, 0.797 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2136
- 0x18 ·  · s18 → 0x10 s18, **1.000**; s3 → 0x15 s3, 0.859; s13 → 0x03 s13, 0.749 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2137
- 0x19 ·  · s3 → 0x10 s3, **1.000**; s18 → 0x09 s18, **0.973**; s2 → 0x16 s2, 0.676 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2138
- 0 · — (below 0.50) · — (0.453) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2139
- 3 · **1.000 → pass 11 s5** · 0.815 → pass 2 s6 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2140
- **4..7** · **— (no match at all)** · **0.842 → pass 2 s6** — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2141
- 8 · — · 0.782 → pass 2 s6 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2142
- 9 · 0.714 → pass 3 s5 · 0.863 → pass 2 s6 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2143
- 10 · — (0.491) · 0.640 → pass 11 s6 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2144
- 13 · 0.623 → pass 18 s5 · — (0.453) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2145

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / B.4 Can an unknown renderer be identified from the 4 named ones? No.
- CMiscRenderer (0x00, `0x1451fcbe0`) · 0x04 s13 0.958 · 0x0a s18 0.931 · 0x12 s13 0.928 · 0x05 s13 0.928 · 0x02 s18 0.846 · 0x14 s18 0.812 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2146
- CClothRenderer (0x05, `0x1451fd108`) · 0x12 s13 **1.000** · 0x04 s13 **0.970** + s18 **0.950** · 0x00 s13 0.928 · 0x0e/0x10/0x16/0x17/0x18 s18 0.869 · 0x02 s13 0.825 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2147
- per-node list cleared · `node+0x30 .. node+0x38` (`plVar4[6]/[7]`) · `node+0x38 .. node+0x40` (`plVar4[7]/[8]`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2148
- trailing vectors cleared · `this+0x78..+0x80` **and** `this+0x90..+0x98` · `this+0x78..+0x80` only — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2149

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / B.5 Passes 4..7 — confirmed: one class, four instances
- BSim alone could only say "these four share vtable `0x1451fbbd8`, and their methods are one code set — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2150
- `0x141dad22f  LEA RAX,[0x1451fbbd8]  MOV [RCX],RAX   in FUN_141dad220  (constructor)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2151
- `0x141dad2a4  LEA RAX,[0x1451fbbd8]  MOV [RCX],RAX   in FUN_141dad290  (destructor)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2152
- `FUN_141dad300` (vtable slot 1 of the 4..7 class) is called by the factory with the pass index: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2153
- In-memory BSim over all 16 pass classes puts 12 and 17 at 0.05–0.32 similarity to everything else — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2154

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / B.6 "Elsewhere in the binary" — negative result
- `0x141d9e4b0` (0x12 slot 18) · `0x141fdcd70 antlr3CommonTokenStreamSourceNew` · 0.577 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2155
- `0x141dab5a0` (pass base slot 2) · `0x14403d000 Reporter__RegisterCrashHandler__…` · 0.542 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2156
- `0x141da0ad0` (0x02 slot 10) · `0x14403d000 Reporter__RegisterCrashHandler__…` · 0.540 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2157
- `0x141d94490` (0x00 slot 10) · `0x14403d000 Reporter__RegisterCrashHandler__…` · 0.540 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2158
- `0x141d8a350`, `0x141d8cf00`, `0x141da49f0`, `0x141da6340`, `0x141d8c900` · `0x141fdcd70 antlr3CommonTokenStreamSourceNew` · 0.508–0.528 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2159
- (`antlr3…`, `Reporter__RegisterCrashHandler`, `__crt_strtox…`) attached to engine code — the same — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2160

## 8.E1 Evidence — the 26 renderers and 40 managers (source `anno1800/reference/testings/RD3D-RENDERERS.md`) / B.8 Reproduction
- Scripts and raw outputs live in `%TEMP%\opencode\annore`: `bsim_final.log`, `bsim_matrix4.log`, — [LEAD (old doc, unconfirmed; tooling path)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2161
- `bsim_tables.md`, `bsim_passmem.log`, `bsim_matches2.json`, `bsim_build2.log`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2162

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / How these tables were produced
- memory block is flagged `DATA/COL` and ends the table: MSVC x64 emits the RTTI — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2168

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / CRITICAL CORRECTION: `0x1451f1968` is **not** `CRenderEngine`
- object, and the last field it touches is `+0x1b4`, exactly inside a 0x1b8 allocation. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2169
- 3. `FUN_141c352e0` (vtable slot 6) parses `"EngineSettings"`, `"ViewDistance"` and — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2170
- 4. The real engine object is **0x410 bytes** and is built by `FUN_141c376e0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2171
- stored to `0x1462bc600`). The shipped `engine.ini` says `"DeviceType": "DX12"` and the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2172

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / CRenderEngine slot semantics
- implementations differ (variant 0 implementations live at `0x141d1d0xx`, variant 1 at — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2173
- `0x141d37xxx`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2174
- 0 · 0x00 · scalar deleting destructor · `FUN_141d1d020` sets `*this = 0x1451f5638`, calls `FUN_141c40500` (release) + `FUN_141c37ab0` (dtor body), frees 0x410 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2175
- 2 · 0x10 · `ExecutePassList(passObject)` · `FUN_141c42170` walks the pass's 0x20-byte render records and invokes each callback — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2176
- 5 · 0x28 · `CreateDevice()` / device init · `CRenderEngine::Create` calls it right after the settings load; `0x141d1d070` allocates 0x300 and ctor `0x141d1fa40` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2177
- 8 · 0x40 · `CreateSession()` · `0x141d1d480` allocates 0x48, vtable `0x1451f40b0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2178
- 9 · 0x48 · `CreateAuxObject()` · `0x141d1d4d0` allocates 8 bytes, vtable `0x1451f4c50` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2179

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / CEngineSettings slot semantics (`0x1451f1968`, 15 slots)
- 6 · 0x30 · `0x141c35560` · `LoadFromXML(document)` → parses `<EngineSettings>` via `0x141c352e0` · reads `param_2+0x38/0x41` (XML doc), calls `FUN_141c352e0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2180
- 11 · 0x58 · `0x141c356d0` · `Apply(device)` — applies settings to the device, calls `0x141c42600` · calls vtable+0x30 then `FUN_141c42600(DAT_1462d7748, this+8, -3)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2181
- 12,14 · 0x60,0x70 · `AK::WriteBytesCount::Reserve` · trivial stubs · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2182

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fbff8 - rd3d::CRendererBase (primary base vtable of all 26 renderers)
- 3 · 0x18 · 0x141d84700 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2183

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fcbe0 - renderer[0x00] - CMiscRenderer
- 4 · 0x20 · 0x141d93f50 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2184

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc0f0 - renderer[0x02] - model renderer
- 1 · 0x8 · 0x141d82980 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2185

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc400 - renderer[0x03] - street renderer
- 1 · 0x8 · 0x141da4230 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2186

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fcc90 - renderer[0x04] - decal renderer
- 1 · 0x8 · 0x141d89970 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2187

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fd108 - renderer[0x05] - cloth-shadow/reflection renderer
- 1 · 0x8 · 0x141d86000 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2188
- 10 · 0x50 · 0x141d866b0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2189

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fbd88 - renderer[0x07] - SSAO renderer
- 3 · 0x18 · 0x141da3cf0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2190
- 4 · 0x20 · 0x141da3dc0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2191

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fb800 - renderer[0x08] - water FFT / physical waves compute renderer
- 1 · 0x8 · 0x141daa1e0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2192
- 3 · 0x18 · 0x141daa450 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2193
- 4 · 0x20 · 0x141daa570 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2194

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc978 - renderer[0x09] - inland-water SSR renderer
- 1 · 0x8 · 0x141d8cd10 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2195
- 3 · 0x18 · 0x141d8ce30 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2196

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fcae8 - renderer[0x0a] - CParticleRenderer
- 1 · 0x8 · 0x141d95f60 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2197

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fbe50 - renderer[0x0b]
- 1 · 0x8 · 0x141da2400 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2198
- 3 · 0x18 · 0x141da2570 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2199
- 4 · 0x20 · 0x141da2640 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2200
- 6 · 0x30 · 0x141da2680 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2201

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc600 - renderer[0x0c]
- 4 · 0x20 · 0x141d9ecd0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2202

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fca20 - renderer[0x0d]
- 1 · 0x8 · 0x141d0b8f0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2203
- 3 · 0x18 · 0x141d8a2a0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2204

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc890 - renderer[0x0e]
- 9 · 0x48 · 0x141d8d7c0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2205

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fce28 - renderer[0x10] - ghost renderer
- 3 · 0x18 · 0x141d8bef0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2206

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc4f0 - renderer[0x11]
- 3 · 0x18 · 0x141d9a0c0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2207

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc6d8 - renderer[0x12] - physics renderer
- 2 · 0x10 · 0x141d9e2e0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2208

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fd010 - renderer[0x15]
- 4 · 0x20 · 0x141d8ba40 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2209
- 12 · 0x60 · 0x141d8bb90 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2210

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc290 - renderer[0x16]
- 1 · 0x8 · 0x141da71d0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2211

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fc1a0 - renderer[0x17]
- 1 · 0x8 · 0x141da8a00 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2212
- 4 · 0x20 · 0x141da94b0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2213

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451fcef0 - renderer[0x19]
- 1 · 0x8 · 0x141d8a050 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2214
- 13 · 0x68 · 0x141d8a310 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2215

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451f4990 - manager[0x00]
- 3 · 0x18 · 0x141d2d140 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2216
- 4 · 0x20 · 0x141d2d160 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2217
- 6 · 0x30 · 0x141d2d170 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2218
- 7 · 0x38 · 0x141d2d180 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2219
- 9 · 0x48 · 0x141d2d190 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2220
- 12 · 0x60 · 0x141d2d1a0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2221
- 13 · 0x68 · 0x141d2d1b0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2222
- 18 · 0x90 · 0x141d2d1c0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2223
- 22 · 0xb0 · 0x141d2d380 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2224
- 25 · 0xc8 · 0x141d2d390 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2225

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451f4ca8 - manager[0x03]
- 2 · 0x10 · 0x141d2ef70 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2226
- 3 · 0x18 · 0x141d2ef90 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2227
- 7 · 0x38 · 0x141ebbce0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2228
- 14 · 0x70 · 0x141ebc2a0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2229
- 19 · 0x98 · 0x141d2f200 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2230
- 25 · 0xc8 · 0x141d2faf0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2231

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451f4648 - manager[0x04]
- 3 · 0x18 · 0x141d2d9e0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2232

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451f4730 - manager[0x05]
- 23 · 0xb8 · 0x141d2d760 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2233

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451f48e8 - manager[0x06]
- 5 · 0x28 · 0x141e67030 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2234

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x145208698 - manager[0x0a]
- 12 · 0x60 · 0x141e4ddc0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2235

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1452080b8 - manager[0x12]
- 3 · 0x18 · 0x141e753a0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2236
- 8 · 0x40 · 0x141e75410 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2237

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x145206ea8 - manager[0x16]
- 5 · 0x28 · 0x141eafe10 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2238

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x145206f40 - manager[0x18]
- 8 · 0x40 · 0x141eafb80 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2239

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x145207eb0 - manager[0x1c]
- 5 · 0x28 · 0x141e77170 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2240

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x145206678 - manager[0x21]
- 5 · 0x28 · 0x141e9e380 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2241

## 8.E2 Evidence — vtables (source `anno1800/reference/testings/RD3D-VTABLES.md`) / 0x1451f4830 - manager[0x26]
- 12 · 0x60 · 0x141e760c0 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2242
- 14 · 0x70 · 0x141e76860 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2243
- 18 · 0x90 · 0x141d2d630 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2244
- 19 · 0x98 · 0x141d2d640 · ? — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2245

## 8.E3 Evidence — rd3d classes, shaders, Python (source `anno1800/archive/testings/RD3D-CLASSES.md`) / First: is the Ghidra setup correct?
- `ProgInfo.java` on the existing project reports the right executable, path, MD5, PE format, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2251
- But `Stats2.java` reports: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2252
- `DEFINED_DATA=1660251` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2253
- `DEFINED_STRINGS=1158` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2254
- "functions" are one-byte placeholders; Ghidra did not disassemble the bodies. `FuncStats.java` shows — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2255
- That is why `Decomp.java` returned an empty body for `FUN_141c40ce0` and why `FindStr2` reported — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2256

## 8.E3 Evidence — rd3d classes, shaders, Python (source `anno1800/archive/testings/RD3D-CLASSES.md`) / Repair workflow used
- `Loaded session terrain has no coarse height map` · `0x141dd7957` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2257
- `Failed creating vegetate mask` · `0x141dcd8e7` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2258
- `Base texture data size` · `0x141dd0ed2` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2259
- After `ForceFunc` the functions have real bodies: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2260
- `CDevice3D12::Create` · `0x141d44780..0x141d44d03` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2261
- `CDevice3D12::Reset` · `0x141d44ef0..0x141d453c2` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2262
- `CDevice3D12::CreateFrameBuffers` · `0x141d45900..0x141d45b06` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2263
- `CDevice3D12::CreateDevice` · `0x141d45e50..0x141d461c6` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2264
- `CDevice3D12::SetupSwapChain` · `0x141d461d0..0x141d46572` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2265
- `CTerrainIsland::SerializeBinary` · `0x141dd6890..0x141dd7c63` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2266

## 8.E3 Evidence — rd3d classes, shaders, Python (source `anno1800/archive/testings/RD3D-CLASSES.md`) / CreateDevice - decompiled
- `FUN_141d45e50` is `CDevice3D12::CreateDevice`. The decisive line: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2267
- `0xc000` is `D3D_FEATURE_LEVEL_12_0`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2268
- `plVar5` is the adapter selected by `FUN_141d07680(param_2)`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2269
- It converts the adapter name to UTF-16 (`MultiByteToWideChar`-style call with code page `0xfde9`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2270

## 8.E3 Evidence — rd3d classes, shaders, Python (source `anno1800/archive/testings/RD3D-CLASSES.md`) / Shader evidence (shipped files)
- `data/shaders/include/terrain.fxh`: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2271
- `data/shaders/include/functions_lighting_base.fxh`: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2272
- `data/shaders/include/constants_light.fxh`: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2273
- `data/shaders/include/constants_terrain.fxh`: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2274

## 8.E3 Evidence — rd3d classes, shaders, Python (source `anno1800/archive/testings/RD3D-CLASSES.md`) / Python script layer
- `data/script/system/__init__.py` imports `Anno6` classes: — [LEAD (old doc, unconfirmed; tooling path)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2275
- `data/script/benchmark/benchmark.py` uses the renderer API: — [LEAD (old doc, unconfirmed; tooling path)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2276
- `data/script/predefs/anno6.pypredef` exposes `Console`, `Game.activateCheat`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2277
- `Cheat.NO_BUILDCOSTS`, `Session.load/save/createDebugWalker/setDebugPPHandle`, `UI.frame`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2278

## 8.E4 Evidence — namespaces (source `anno1800/engine/ENGINE-ARCHITECTURE.md`)
- Every fact of this source is stated above (no row left after de-duplication). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2282

## 8.E5 Evidence — renderer identity (source `anno1800/engine/ENGINE-RENDERER.md`)
- base SDK · **rdsdk** · `rdsdk::CLogger`, `rdsdk::...` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2289

## 8.E5 Evidence — renderer identity (source `anno1800/engine/ENGINE-RENDERER.md`) / Verified object model (2026-11-02, `ghproj`, 37,889,831 instructions)
- `+0x230..+0x300`. `ExecutePassList` is vtable slot 2 (`0x141c42170`); `CreateRenderer(id)` is — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2290
- slot 6 (`0x141c3e920`, 26 cases); `CreateManager(id)` is slot 7 (`0x141c3dd70`, 40 cases). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2291
- Authoritative slot tables: `docs\anno1800\reference\testings\RD3D-VTABLES.md` and `RD3D-RENDER-MAP.md`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2292

## 8.E5 Evidence — renderer identity (source `anno1800/engine/ENGINE-RENDERER.md`) / Swapchain
- `DESC1` fields actually set by `CDevice3D12::SetupSwapChain` (`0x141d461d0`): — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2293
- Width / Height · `window+0x64` / `window+0x68` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2294
- Usage · `0x20` (`RENDER_TARGET_OUTPUT`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2295
- Window styles: `0x00CF0000` resizable, `0x00CA0000` fixed, `0x0080080000` borderless popup. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2296

## 8.E5 Evidence — renderer identity (source `anno1800/engine/ENGINE-RENDERER.md`) / Present and frame pacing (2026-11-07)
- `0x1462d7758+0x6c` (that is the window-mode bitfield). This is the **only** `Present` call in the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2297
- `SetMaximumFrameLatency`, `GetFrameLatencyWaitableObject`, `Present1`, `DXGI_PRESENT_DO_NOT_WAIT`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2298
- or `Sleep` around the frame. Pacing is `Present(SyncInterval)` alone: interval 0 is uncapped, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2299
- (resizable) or `0xCA0000` (fixed), `WS_POPUP` `0x80080000` for borderless; the class name is a — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2300
- match. The only extras are `QueryInterface<IDXGISwapChain3>` and a per-buffer fence wait; the engine — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2301

## 8.E5 Evidence — renderer identity (source `anno1800/engine/ENGINE-RENDERER.md`) / Terrain pipeline (from the shipped shaders)
- `TerrainDefaultDetailed` · tessellated terrain: `SetHullShader(hsTerrain)`, `SetDomainShader(dsTerrain)`, `Topology = Patch4` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2302
- `BRDF_FLAG_DISABLE_CLUSTERED_SHADING` in the simple path, so clustered shading is the default; — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2303
- `OrenNayarLighting()`, `PbrLighting()`, `ApplyPuddles()`; — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2304
- debug modes (`SHOW_NORMAL_PAGE_BOUNDARIES`, `SHOW_TINT_PAGE_BOUNDARIES`). That matches the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2305
- `_gamedata/<island>/normalmaps\|meshes\|tintmaps/<level>/<x>x<y>` layout we decode. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2306

## 8.E5 Evidence — renderer identity (source `anno1800/engine/ENGINE-RENDERER.md`) / Water pipeline
- target and the sky-scattering cube as `RenderOmission` lines (`Water.cs:136-140`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2307

## 8.E5 Evidence — renderer identity (source `anno1800/engine/ENGINE-RENDERER.md`) / Post-processing
- vignette, colorize, colour grade, debug view, overdraw. `posteffect_cas.fx`, `posteffect_ssr.fx`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2308

## 9. The render contract C1–C5 (source: `engine/ENGINE-RENDER-CONTRACT.md`, 2026-11-14 — leads this document)
- Binary `Anno1800.exe`, image base `0x140000000`, sha256 `c323fd6b…50da1e7`, project `ghproj_anim` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2312
- (`info` verdict `OK`, every function recovered on demand via `recover`/`decomp --create`). It is the — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2313
- implementation contract for `docs/audit/ENGINE-PERFORMANCE-2026-11-13.md` §3-§6; corrections to that audit — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2314
- are in §C (rows C-1..C-11). Labels per `docs/RULES.md` rule 7. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2315
- #: C1 · contract: Residency: packed page bytes, 80 MiB signed budget, LOD-aware eviction from the LRU tail · fixes in the viewer: W2 · confidence: **CONFIRMED** (layout, budget, compare, eviction, byte-sum); `node+0x8` byte write **UNKNOWN** · first address: `0x14f993842` — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2319
- #: C2 · contract: Indirect submission: 20-byte `DRAWINDEXED` record, 16-byte input args, per-frame buffers, 512-thread groups, **shadow** cullers, draw past a two-hop virtual dispatch · fixes in the viewer: W3 · confidence: layout **CONFIRMED** (shipped shaders), `Dispatch` **CONFIRMED**, `ExecuteIndirect` **NOT FOUND** (bounded to `[pass+0x18]+0x1a8` → `vtable+0x70`) · first address: `0x141f093b3`, `0x141f079d4` — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2320
- #: C3 · contract: LOD inputs `P = (N/(2·tan·d))/K ≤ 1`, `K = 2^bias·512/hEff`, `hEff = min(h,1200)`, `Min/MaxMeshLevel`, per-frame chunk cap · fixes in the viewer: W4 · confidence: **CONFIRMED** (all four inputs); numerator meaning **UNKNOWN** · first address: `0x141de2c96`, `0x141de3b60`, `0x141de224d`, `0x141da64d5` — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2321
- #: C4 · contract: Pass order + targets: `passList+0x10..+0x18`, `pass+0x8` kind, `pass+0xD` enabled, `cmdlist->vtable[0x248]` bind, `pass->vtable[0x28]` execute, callback records at `engine+0x318` · fixes in the viewer: W1/W5 · confidence: executor **CONFIRMED**; order **ADOPTED**; `RTT_SHADOW` format now found · first address: `0x141c421b0` — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2322
- #: C5 · contract: Message queue: header `opcode \| len<<9 \| flag<<62`, `u32 len`+payload, non-destructive drain, 0..0x152 jump table · fixes in the viewer: W5 · confidence: **CONFIRMED** · first address: `0x141c36620`, `0x141c366e0`, `0x141c36720`, `0x141c4616f` — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2323
- Reading order for a renderer: C1 → C3, then C4, then C2, then C5. C1/C3 detail is primary in — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2325
- `ANNO1800-08-LOAD-SEQUENCE-STREAMING.md` / `ANNO1800-09-TERRAIN-PAGES-MESH.md`; it is kept here because the — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2326
- contract is a single document and its evidence lines must survive the merge. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2327

## 9.6 Implementation checklist (contract §6)
- Reproduce (contract §7) — commands kept verbatim in the source; key ranges: `disasm 0x14f9937f0 0x14f993956`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2569
- `0x141ddcd00 0x141ddcec6`, `hex 0x1526aa0d8`, `0x141dde030 0x141dde0d0`, `0x141f08880 0x141f08c6b`, `0x141f07920 0x141f07a89`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2570
- `verify 141c8b860`, `vtable 0x1451f0590 84`, `decomp 0x141c899c0 --create`, `0x141d3b7d0`, `0x141f09300 0x141f09400`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2571
- `0x141da0540 0x141da074e`, `0x141c3b000 0x141c3b270`, `0x141de2bf0 0x141de2cd0`, `0x141de3b60 0x141de3c10`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2572
- `0x141de2240 0x141de2268`, `0x141da64c0 0x141da64f0`, `0x141da6780 0x141da67e8`, `0x141c42170 0x141c42320`, — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2573
- `0x141c389c0 0x141c38a30`, `hex 0x145f04be0 0x100`, `0x141ea05d0 0x141ea0688`, `0x141c46150 0x141c461c0`; vtable filter — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2574
- `engine-vtables.tsv` `first_slot -match '^0x141[cdef]'` and `slots -ge 74`. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2575
- Scope note: the link between one island document record (opcode `0x83`) and one cull batch is not established. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2577
- Open items of the contract are in §O (O-1..O-9). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2578

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 1.1 The cache object
- in `FUN_141ddc310` links a recycled node in front of `[[cache+0x28]]` (i.e. at the head = MRU). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2585

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 1.2 The page record, and the mesh object it points at
- The mesh object (`page+0x00`): — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2586

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 1.3 The level count is `(end − begin) / 40`, decoded from an obfuscated magic
- (`0x141ddce2c LEA RBP,[RAX+RAX*0x4]` = `5·level`, `0x141ddce33 CMP dword ptr [RSI+RBP*0x8+0x4],R12D` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2587

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 1.4 What `0x5000000` is compared against — and the two counters that move
- (`FUN_141ddc430`: `[param_1+0x24] −= (sum of 5 slots)`), and `cache+0x3088` (in-flight jobs) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2588

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 2.3 The `Dispatch` — found
- counts and the `(n+511)>>9` group arithmetic are **CONFIRMED**. That the first is — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2589

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 2.4 The draw path: recorded per batch — and where `ExecuteIndirect` must be
- `141f07a07  MOV RBP,[RAX+0x28]                      ; the command list (same as 0x141f093ac)` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2590
- (`0x141f079cb JZ 0x141f07a69` → `FUN_141f08710` only clears `[this+0x8040]`, `[this+0x804c]` and — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2591
- **The batch loop sets per-batch constants; it does not draw.** `0x141c8b740/860/7f0` are — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2592
- record into the state (`[p+0x110]=rec[0..1]`, `[p+0x118]=rec[2..3]`, `[p+0x120]=rec[4]`), converts — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2593
- buffer object at `[p+0x148]` (`vtable[0x48](…,0x14)` → `vtable[0x38](…,0x14)` → `vtable[0x40]` → — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2594
- (`0x141ed5322/0x141ed5325`), a "cull ready" byte at `[this+0x11a0]` instead of props' `+0x8090` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2595
- `[[0x1462bc718]+0x220]+0x48+0x50/+0x54`. One generic record type serves both casters, once per — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2596
- virtual on an engine object, not `[COM+disp]`**, and the class of that member is the one link still — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2597

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 2.5 The dispatch chain — two virtual hops, and where it dead-ends
- `ExecutePassList` from `pass->+0x18` (`0x141c4220c MOV qword ptr [RBX+0x28],RCX`), i.e. the object — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2598
- So the real `Dispatch` is `member->vtable[0x70]` where `member = [state+0x1a8]`; the draw family is — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2599

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 2.6 The `ExecuteIndirect` call site — NOT FOUND
- `0x1451fe180`, `0x1451fe1d0`). The **eight** `*GPUCull_*` names have **zero** references outside — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2600
- 4. `CALL qword ptr [reg+0x1c0]` / `[+0x1b8]` byte scans: the only hits inside the prop cull path are — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2601
- data, `0x1454e4d44` is a `{char[4],u32,u32,u32}` id table); `IMUL r,0x14` → 4 hits, all — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2602

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 3.1 The quadtree predicate (`CreateTerrainQuadNode 0x141de21d0`)
- writer is outside the windows traced: `0x141de21d0..0x141de2260` writes only `[RBP-0x4]`). The — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2603

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 3.2 `K = 2^bias · 512 / hEff` (`GetTerrainLodPixelScale 0x141de3b60`)
- `0x14550d868 = 1.0`. **CONFIRMED.** `hEff = min(h, 1200)` — the clamp at `0x141de3bd4/0x141de3bd9` — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2604

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 3.3 `MinMeshLevel` / `MaxMeshLevel` — shipped `.rd3d` fields reached through the node's owner
- **CONFIRMED** as offsets `+0x13c`/`+0xd8`/`+0xdc`/`+0xe4` on `[node+0x00]`, with a `+0xe4` "use shipped — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2605
- The level records `{pagesX, pagesY}` at `mesh+0x48/+0x50` are what the page requests iterate: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2606

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 3.4 The per-frame chunk cap (`SelectVisibleTerrainChunks 0x141da64b0`)
- **CONFIRMED**: cap = `settings+0x170`, per-frame accepted counter = `scene+0x1ac`, per-frame cap copy — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2607
- = `scene+0x1a8`, and the escape hatch is the `scene+0x1d8` byte (→ 9999). The cap is an *accept count*, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2608

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 3.5 Inputs, summarised
- `d` · distance to the quad, floored at `0.001` · computed (`0x141de2c80/0x141de2c8d`) · **CONFIRMED** — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2609
- `tan(fov/2)` · camera FOV `view+0x13c`, `×0.5`, `tanf` · camera state · **CONFIRMED** — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2610

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 4.3 Render targets: the `RTT_*` enum and the formats that are proven
- `prop_simple_pbr.fx:479-491`, `terrain.fxh` techniques per — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2611

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 5.3 The reader unpacks the same word
- `*(u64*)(queue->buf + messageStart) = hdr \| 0x8000000000000000;` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2612

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 5.4 Drain → handler dispatch
- through `FUN_141c36aa0` with `FUN_141e965f0` between messages instead of `queue->vtable[0x48]`; the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2613
- **CONFIRMED**: the opcode table is `0x141c53648`, **0x153 entries**, opcodes `0x00..0x152`, each a — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2614

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 6. Implementation checklist
- 7. **C3** — Keep `MinMeshLevel`/`MaxMeshLevel` sourced from the `.rd3d` header (`island+0xd8/+0xdc`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2615
- `batchCount * 16`, and keep the `cXXXCullNumObjects` / `cXXXCullingEnabled` pair as the only — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2616

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 8. Corrections to `ENGINE-PERFORMANCE-2026-11-13.md`
- 6 · the `Dispatch` **and** `ExecuteIndirect` pair was not decompiled; "capture proves they run, not where they are issued" (§9) · **`Dispatch` found and its receiver identified**: `0x141f093b3 CALL qword ptr [RAX+0xc8]` on the **per-pass command list** (`pass+0x18 = device->vtable[0x90](id,0)`, `0x141dab74f..781`), groups `(count+0x1ff)>>9`, 512 from `PROP_CULLER_THREAD_GROUPS_X`; that class's `+0xc8` tail-jumps to `[cmdlist+0x1a8]->vtable[0x70]` (`0x141d3b7d0`). The batch record `{0,a,b,q}` is a **per-batch constant write**, not a draw (§2.4). **`ExecuteIndirect` itself still NOT FOUND**, with five scans (§2.6) and bounded to that two-hop chain. · §2.3, §2.4, §2.5, §2.6 — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2617
- 7 · `Dx12Viewer.Props.cs:1230` is the per-instance draw · line has moved: `src/IslandEditor.Viewer/Rendering/Dx12Viewer.Props.cs:1270` (`DrawIndexedInstanced(indexCount, 1, 0, 0, 0)`); the only instanced path is `Dx12Viewer.ShippedPlants.cs:924`. `ShadowPass.cs:258/333` are the other single-instance draws. · grep over `src/IslandEditor.Viewer` (§6 item 11) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2618

## 9.E1 Evidence — render-contract residue (source `anno1800/engine/ENGINE-RENDER-CONTRACT.md`) / 9. What is not established, and what was searched
- the `ExecuteIndirect` call site (and the per-pass argument buffer it is given) · **NOT FOUND, bounded to a two-hop virtual chain on the per-pass command list**: `pass+0x18` = `device->vtable[0x90](classId,0)` (`0x141dab74f..0x141dab781`); that object's `+0xc8` (`0x141d3b7d0`) tail-jumps to `[cmdlist+0x1a8]->vtable[0x70]`. The class of `[cmdlist+0x1a8]`, and hence that slot's code, is the only missing link · `find` over `strings,named,imports,functions,sections` for `ExecuteIndirect`, `indirect`, `DrawArgs`, `CommandSignature`, `ArgumentType`, `Cull`; `refs` on all 10 cull-buffer strings (only `cPropGPUCulledInstanceData` @`0x141da182e` and `cModelGPUCulledInstanceData` @`0x141d958b1` have refs); byte scans `80 ?? 58/78/90 80 00 00`; `CALL [reg+0x1b8/0x1c0/0x1c8/0x1d0]` scans; command-signature literal `14 00 00 00 01 00 00 00` (3 hits, none a desc); `IMUL r,0x14` (4 hits, mid-instruction); forwarder thunks `48 8B 41 ?? 48 8B 00 FF A0` / `48 8B 49 ?? 48 8B 09 FF A1` (0 hits); 82-slot vtable filter (3 with 82 slots → the `0x1451f0590` family); `refs 0x141c89b40` (4 slots); `searchbytes "48 8B 81 A8 01 00 00"` (14 hits, different classes) — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2619
- cache fields `+0x38/+0x48/+0x60/+0x68` · **CONFIRMED** · instruction-verified in this revision (`verify 141ddc310`, `disasm 0x141ddc430`) — see §1.1 — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2620
- the producer of the LOD numerator (`N`) · **UNKNOWN (semantics) / CONFIRMED (arithmetic)** · traced `0x141de2bdc..0x141de2c56`; `X = [RBP-0x8]` is a stack local whose writer is outside the traced window, `N_prev` is the recursion's own `[RSP+0x30]`; no shipped field is involved — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2621
- `view+0x3c` (the float the numerator's weight depends on) · **UNKNOWN name** · read at `0x141de2bdc MOVSS XMM0,dword ptr [RBX + 0x3c]` with `RBX` = the same object whose `+0x13c` is the FOV (`0x141de2c04`) — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2622
- the DXGI format of `RTT_SHADOW` · **RESOLVED** (was NOT FOUND): depth format `3 = RF_D32FS8`, colour slot unwritten, size `[shadow+0x1e4]×[shadow+0x1e8]`, 1 mip · `0x141ea05d0` at instruction level; field mapping INFERRED (§4.3) — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2623
- what the `{0,dword,dword,qword}` record at `cmdlist->vtable[0x68]` is · **RESOLVED**: not a draw — it is the **per-batch constant write** (`0x141c899c0`: store to `state+0x110/+0x118/+0x120`, 4 floats at `+0x150`, then 0x14 bytes through `[state+0x148]->vtable[0x38/0x40/0x48/0x50]`), i.e. `cbXxxFast.cXxxBatchDataOffset` · `0x141c899c0` (§2.4) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2624
- which of the two prop dispatches is `PropCullInit` vs `PropCull` · **INFERRED** · counts are confirmed (16-byte records → batches; object count) and the shaders' `SV_DispatchThreadID` usage matches; no instruction names the technique — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2625

## 11. Inventories, viewer rounds, WPF host, assets (detail §11.E1, §11.E2, §11.E4, §11.E3, §11.E5, §8.E3)
- Pipeline inventory (2026-11-07): 26 engine render-target stages, 363 techniques; water reflection the one system absent; running the — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2766
- compiled shaders was tested (its §7.2 corrects §7.1). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2767
- WPF `D3DImage` hosting: §11.E4 (primary `ANNO1800-18-CAMERA-WINDOW-INPUT.md`). — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2768
- Rendering assets outside water (ambient 7, decals 7, lighting 7, particles 3, post 25, shadow 3, sky 2, vegetation 4): §11.E5. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2769

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Counts
- `AddRenderPass` calls · **70** · `RegisterPasses` `0x141c389b0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2776
- device backends · 2 (D3D12 0x330 B / D3D11 0x300 B) · `0x141d37730` / `0x141d1fa40` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2777

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / The 26 renderers (`+0x230`)
- `renderer->vtable[0x80]()` (which is `AddChild`, `0x141da1a60`) as the pass target, so a pass — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2778
- Each renderer also has an enable bit in `CRenderEngine+0x304` (bit `n`), disabled by bit `n+8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2779
- 0x01 · `Renderer<0x01>` terrain · `1451fc358` · terrain quadtree/LOD, 7 layers, `constants_terrain.fxh` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2780
- 0x02 · `Renderer<0x02>` props · `1451fc0f0` · props + GPU prop culler (`prop_culler.fx`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2781
- 0x03 · `Renderer<0x03>` streets · `1451fc400` · 6 street material buckets, `street.fx` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2782
- 0x04 · `Renderer<0x04>` decals · `1451fcc90` · decal batches before/after streets — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2783
- 0x05 · **CClothRenderer** (proven) · `1451fd108` · cloth sim + 4 draw modes — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2784
- 0x06 · `Renderer<0x06>` · `1451fd2a0` · empty sentinel, no passes — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2785
- 0x07 · `Renderer<0x07>` SSAO · `1451fbd88` · 6-group compute SSAO, 16 slices — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2786
- 0x08 · `Renderer<0x08>` water · `1451fb800` · FFT waves, physical waves, ocean surface, water effects — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2787
- 0x09 · `Renderer<0x09>` inland water · `1451fc978` · 3 chunks, SSR + opaque — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2788
- 0x0a · **CParticleRenderer** (proven) · `1451fcae8` · 4 particle phases — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2789
- 0x0b · `Renderer<0x0b>` sky · `1451fbe50` · sky dome + scattering — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2790
- 0x0c · `Renderer<0x0c>` copy/post · `1451fc600` · copy, RO-depth bind/unbind, post effects — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2791
- 0x0d · `Renderer<0x0d>` ImGui · `1451fca20` · ImGui draw — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2792
- 0x0e · `Renderer<0x0e>` light · `1451fc890` · light volumes, lens flares, SSR source copy — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2793
- 0x0f · `Renderer<0x0f>` debug · `1451fcd60` · debug lines/overlays (`constants_debug.fxh`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2794
- 0x10 · `Renderer<0x10>` ghost · `1451fce28` · ghost shadow/opaque/transparent — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2795
- 0x11 · **CPhoenixRenderer** (proven) · `1451fc4f0` · Phoenix sprites/UI, `constants_phoenix_gui.fxh`, `PHOENIXDUMP` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2796
- 0x12 · `Renderer<0x12>` physics · `1451fc6d8` · physics debug geometry, 3 modes — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2797
- 0x13 · `Renderer<0x13>` borderline · `1451fd1d8` · border lines / intersecting circles — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2798
- 0x14 · `Renderer<0x14>` arrows/misc · `1451fc7c8` · arrows, build grid, terrain lines — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2799
- 0x15 · `Renderer<0x15>` environment · `1451fd010` · fog/scattering, snow, rain, debris, cloud — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2800
- 0x16 · `Renderer<0x16>` underwater · `1451fc290` · underwater volume — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2801
- 0x17 · `Renderer<0x17>` undiscovered · `1451fc1a0` · undiscovered map + blur — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2802
- 0x18 · `Renderer<0x18>` SDSM · `1451fbf50` · 5 compute dispatches + copy depth — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2803
- 0x19 · `Renderer<0x19>` distance cluster · `1451fcef0` · distance-cluster atlas — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2804

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Render targets (29 predefined + 75 resource names)
- Manager: ctor `0x1442200f0`, size `0x128`, vtable `0x1454ca290`, singleton `DAT_1462daf30`, getter — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2805
- `0x14253ade0`. It is a **process global**, not one of `CRenderEngine`'s 40 manager slots. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2806
- resolving the exact document path (`RD3D-FXO-SCHEMA.md`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2807

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Device / resource layer
- committed resources, `DEFAULT` heap, `COMMON` state for buffers, `DEPTH_WRITE` for depth — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2808
- descriptor heaps + `CopyDescriptorsSimple`; CPU/GPU handles — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2809
- `ResourceBarrier` is **never called in the device layer** — if barriers exist they are elsewhere — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2810

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Binding model (important correction)
- There is **no static `b0..bN` / `t/s/u` map in the binary**. Root signatures are built per effect — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2811
- `D3D12SerializeRootSignature(v1)`. Constant buffers are resolved **by name** — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2812

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Texture streaming (recovered budgets)
- ctor `0x141dcecf0`, plus `SelectLevel`, `RequestPage`, `OnPageReady`, `UploadMipLevels`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2813
- `BuildMipChain`, `ParseStream`, `LoadFromFileDB`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2814
- 2 · 160 MiB (`0x0a000000`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2815
- 3 · 40 MiB (`0x02800000`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2816
- default · 100 MiB (`0x06400000`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2817

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Terrain baking (recovered)
- `RD3D-TERRAIN-BAKE.md` + `RD3D-TERRAIN-BAKE-DECOMPILED.txt`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2818
- the per-frame-in-flight slot of `cbTerrainBaking` (`vtbl+0x48` Map/Write, fallback `vtbl+0x38` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2819
- Fullscreen passes use the same slot with 6 vertices; compute (`vtbl[0xc8]`) is used only by the mip — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2820

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / `cbTerrainBaking` (0xFC bytes, base `node+0x98`)
- `+0x04/+0x08` · `mat+0xa8` / `mat+0xac` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2821
- `+0x10/+0x14` · `mat+0xf4` / `mat+0xf8` (arctic) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2822
- `+0x30/+0x40/+0x50/+0x60` · four float4 matrix rows from `island+0x44…0x70` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2823
- `+0x70/+0x74/+0x78/+0x7c` · page width / height / scale / valid — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2824
- `+0x80/+0x84` · atlas split ratios — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2825
- `+0xe8..+0xf8` · `desc+0x44..0x54` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2826

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Baked outputs
- 7 arrays at `island+0x680…0x6B0`, named from `island+0x2F8/0x368/0x388/0x3D8/0x3F8/0x448/0x478` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2827
- (`{2,2,fmt=0,w/h=0,0x00010000,\|=0xFFFF00,mips=0,flags&=0xF0}`), so size/format/mips come from the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2828
- Plus 4 per-material arrays at `mat+0x100…0x118`, **4 mips** each, with shipped defaults: — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2829

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Interesting negative
- `"Diffuse"`) and slots 26–27 hold ints. `CTerrainBakeNode::Bake` has no pointer anywhere, so it is — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2830

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Shader manager (recovered)
- `CShaderManager` is **manager id 4**, created by `CRenderEngine12::CreateManager` `0x141d378e0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2831
- Key methods: `Create` slot 3 (`141d57a40`), `Release` slot 4 (`141d57c60`), `Update` slot 12 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2832
- (`141d57d80`, flushes `pso_cache.xml`), `SetShaderModelDefines` slot 15 (`141d581e0`), — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2833
- `CollectStaticSamplers` slot 26 (`141d5a6b0`), `UnloadEffect` slot 27 (`141d5a820`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2834
- are imported but their thunks have no `E8/E9` caller — **dead imports, no runtime HLSL compilation**. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2835
- Disk cache: **`pso_cache.xml`** in the `+0xe0` directory (`<root>data/shaders/`), written only when — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2836
- exists (`141e98090`, invalidator slot 25) and excludes names containing `L"gui"`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2837

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Animation / skinning / cloth (recovered)
- evaluation · CPU per frame (`FUN_142399ea0`), appended into `CMiscRenderer+0xc0` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2838
- GPU buffer · **`ModelMatrixBuffer`**, stride `0x30`, capacity `(bones+0xfff)&~0xfff` (multiple of 4096), Map→memcpy→Unmap each frame (`141d944d0`), bound as SRV slot 3 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2839
- `(pow(k,lod)*k2-k3)-2` iterations of solve+Verlet → pin-to-bind lerp → external force providers → — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2840

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Pass state binder (recovered) — corrects the barrier assumption
- `RD3D-PASSBIND.md` + `RD3D-PASSBIND-DECOMPILED.txt`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2841
- **Correction:** the four `0x141cdd*` functions are **not** a barrier/state translator. They contain — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2842
- **zero D3D12 calls** — only TLS-context field writes (`ctx+0x128/+0x130/+0x168`) and three virtual — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2843
- dispatches. The earlier claim that "the actual `ResourceBarrier` call is inside `0x141cdd…`" is — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2844
- **There is no explicit barrier and no implicit `OMSetRenderTargets` transition.** The binder — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2845
- delegates to `resource->vtable[0x50]`. `pass+0x30d8/+0x30e0/+0x30e4` is a **single-entry — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2846

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Render-state enums — fully resolved
- Built by `0x141ce2c30` as `name → index` maps into `DAT_1451f39a0` (47 entries). Keys are — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2847
- D3D9-style: `ZEnable`=1, `ZFunc`=2, `ZWriteEnable`=3, `FillMode`=4, `CullMode`=5, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2848
- `AlphaBlendEnable`=6, `IndependentBlendEnable`=7, `AlphaToCoverageEnable`=8, `SrcBlend`=9 … — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2849
- Comparison · `NEVER`=2 `LESS`=3 `EQUAL`=4 `LESS_EQUAL`=5 `GREATER`=6 `NOT_EQUAL`=7 `GREATER_EQUAL`=8 `ALWAYS`=9 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2850
- BlendOp · `ADD`=10 `SUBTRACT`=11 `REV_SUBTRACT`=12 `MIN`=13 `MAX`=14 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2851
- Blend · `ZERO`=15 `ONE`=16 `SRC_COLOR`=17 `INV_SRC_COLOR`=18 `SRC_ALPHA`=19 `INV_SRC_ALPHA`=20 `DST_ALPHA`=21 `INV_DST_ALPHA`=22 `DST_COLOR`=23 `INV_DST_COLOR`=24 `SRC_ALPHA_SATURATE`=25 `SRC1_COLOR`=26 `INV_SRC1_COLOR`=27 `SRC1_ALPHA`=28 `INV_SRC1_ALPHA`=29 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2852
- Fill · `SOLID`=38 `WIREFRAME`=39 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2853
- Address · `WRAP`=40 `CLAMP`=41 `MIRROR`=42 `BORDER`=43 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2854
- Filter · `POINT`=44 `LINEAR`=45 `ANISOTROPIC`=46 — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2855

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / The PSO state struct is a literal `D3D12_GRAPHICS_PIPELINE_STATE_DESC`
- `+0x78` · `BlendState` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2856
- pair at `DAT_1462bc600+0x318` (count) / `+0x31c` (quality) is used. So MSAA *is* configurable, but — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2857

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / SDSM (renderer `0x18`, `DAT_1462bc668`, vtable `0x1451fbf50`)
- Pass `0x0d` gates on `shadowmgr->IsEnabled()`, `shadowmgr+0x204 == 4`, effect `+0x151` and — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2858

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Cascade scheme
- (`1/2/4/0x10/8`); per-object masks `{0x10,0x20,0x40,0x2000}`, and with 4 active cascades — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2859

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Water (renderer `0x08`, `DAT_1462bc658`)
- steps `141d185b0(sim,1/0)` = techniques 2/3 (`32×32×1` = 512²), ping-pong — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2860
- `141d14860`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2861
- 2. **Ocean surface** `141d1a460`: 5 SRVs, then `141d1aa10(…,0)` and `(…,1)` = two layers over the — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2862
- 5. **Inland water** (`0x09`): 3 chunk lists at `DAT_1462bc7b0+0x30/0x48/0x60`; `141e42270` uses — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2863
- `watermgr+0xa8/0xb0/0xb8/0xc0` and a 0x38-B per-node block. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2864

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Ambient XML → GPU
- `cbWaterReflection` via `watermgr+0x4678`, `cbParticleWaveConstants` = `{96,96,2304,1/96}`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2865

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Render-target formats — the mechanism is now known
- `pso_cache.xml` · payload is `ID3D12PipelineState::GetCachedBlob()` — **the desc is never stored**; a scan of every 4-byte offset in all 1,588 payloads found 0 `RTVFormats`/`DSVFormat`/`SampleDesc` signatures (`RD3D-PSO-CACHE.md`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2866

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / `.text1` — 320 MB of code, 10 % analyzed
- `.text` · 82,608,128 · 217,630 · 77,152,536 · **93.4 %** — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2867
- **`.text1`** · **320,851,968** · **54,705** · **32,796,683** · **10.2 %** — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2868

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Render-target formats — resolved
- `RD3D-RTT-DEFINITIONS.md` + `RD3D-RTT-DEFINITIONS-DECOMPILED.txt`. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2869
- `CTextureManager` base ctor `FUN_141ebaf30` (`DAT_1462bc750 = param_1`). — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2870
- `case 3` (`new` 0x540 / 0x4d0 → vtable `0x1451f3300` D3D11 / `0x1451f4ca8` D3D12). Its ctor ends — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2871

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Target descriptor (stack-built, per slice)
- `+0x44/+0x48` · `1.0f` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2872

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Verified rows
- 6 · `RTT_SSR` · `SSR_MainColor/Gloss/Depth` (3 MRT) · 3 · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2873
- 9 · `RT_INTERMEDIATE_0` · 6→28 · — · + MSAA — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2874
- 10 · `SSR_Blur0` · 8→29 · — · — — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2875

## 11.E1 Evidence — render feature inventory (source `anno1800/archive/testings/RENDER-FEATURE-INVENTORY.md`) / Five targets are never registered
- call site, no inlined `mgr[0x54+i]` store, and `"RT_OVERDRAW"`, `"RT_FOAM"`, — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2876
- `"RT_EQUIRECTANGULAR"`, `"RT_GI_SAMPLE"` do not exist as strings anywhere in the image. — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2877
- (`"RT_UNDERWATER"` exists but has no reference.) A pass declaring one of them fails — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2878

## C.1 Contract corrections to `ENGINE-PERFORMANCE-2026-11-13.md` (contract §8, 2026-11-14)
- #: C-1 · older claim (audit 2026-11-13): `0x5000000` budget over "compressed mesh payload" · newer claim (contract 2026-11-14): packed (u16 idx, 16-B vertices, `0x70` records, at capacity), no deflate/BC · evidence: `0x141ddc1f7..0x141ddc238`, `0x141ddc260..0x141ddc284` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3031
- #: C-2 · older claim (audit 2026-11-13): level count `uVar7` INFERRED, "obfuscated multiply in `.text1`" · newer claim (contract 2026-11-14): CONFIRMED: `0x1526aa0d8` XOR `0x2e6415376063ed2f` = ÷40 magic; same magic literal at `0x141ddcd93` · evidence: §9.1 — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3032
- #: C-3 · older claim (audit 2026-11-13): "walks the LRU list from the tail" · newer claim (contract 2026-11-14): CONFIRMED + direction: touch inserts at head, scan steps `prev` from tail · evidence: `0x14f993872/0x14f9938a0`, `FUN_141ddc310` — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3033
- #: C-4 · older claim (audit 2026-11-13): `hEff` "floored at 1200" · newer claim (contract 2026-11-14): capped: `hEff = min(h,1200)`, `K ≥ 2^bias·512/1200` · evidence: `0x141de3bcc..0x141de3bd9` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3034
- #: C-5 · older claim (audit 2026-11-13): `prop_culler.fx`/`model_culler.fx` = frame GPU instance culling · newer claim (contract 2026-11-14): shadow-partition cullers (split plane + light clip, ≤4 per object, no camera test) · evidence: `prop_culler.fx:161-257`, `model_culler.fx:159-249`, `functions_prop.fxh:7`, `0x1452104d8`, `0x1451eb688` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3035
- #: C-6 · older claim (audit 2026-11-13): `Dispatch`/`ExecuteIndirect` not decompiled · newer claim (contract 2026-11-14): `Dispatch` found (`0x141f093b3`, per-pass `CCommandList12`, `(n+0x1ff)>>9`); `+0xc8` tail-jumps `[cmdlist+0x1a8]->vtable[0x70]` (`0x141d3b7d0`); batch record is a constant write; `ExecuteIndirect` still NOT FOUND · evidence: §9.2 — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3036
- #: C-7 · older claim (audit 2026-11-13): `Dx12Viewer.Props.cs:1230` per-instance draw · newer claim (contract 2026-11-14): moved to `Dx12Viewer.Props.cs:1270`; `ShadowPass.cs:258/333` also single-instance · evidence: grep `src/IslandEditor.Viewer` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3037
- #: C-8 · older claim (audit 2026-11-13): residency unit "buys many more pages than 80 MiB RGBA" · newer claim (contract 2026-11-14): exact: `2·idx + 16·vtx + 0x70·rec` · evidence: as C-1 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3038
- #: C-9 · older claim (audit 2026-11-13): P numerator called "`error`" · newer claim (contract 2026-11-14): blended scalar `lerp(N_prev,X,w)`; drop the name · evidence: `0x141de2bdc..0x141de2c56` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3039
- #: C-10 · older claim (audit 2026-11-13): `RTT_SHADOW` format NOT FOUND (`RD3D-RTT-DEFINITIONS.md` §6) · newer claim (contract 2026-11-14): found: `FUN_141ea05d0`, size `[+0x1e4]×[+0x1e8]`, kind 2, mips 1, depth `3 = RF_D32FS8`, colour unwritten · evidence: `0x141ea0604..0x141ea0651` — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3040
- #: C-11 · older claim (audit 2026-11-13): pass list = append-only vector in id order (`ENGINE-PASS-INVENTORY.md` §1.1) · newer claim (contract 2026-11-14): pass objects in an **id-indexed array at `engine+0x348`**, created out of order (14, 11, 13, 18, …) · evidence: `0x141c37c30` — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3041

## C.2 Corrections between the merged sources
- #: C-12 · older claim: `0x141c56340` = flush / submit-path step · newer / better claim: CPU TRS math, no calls, not on submit · evidence: AGENT-ENDFRAME §4 (`141c56340..141c56953`) · dates: 11-02 → 11-06 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3047
- #: C-13 · older claim: `FUN_1400ca250` `vtable+0x20` = notify stub · newer / better claim: queue-class predicate; render engine returns 0 (`0x140068c00`) · evidence: `0x1400ca28d`, `0x1451f18e0` · dates: → 11-06 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3048
- #: C-14 · older claim: engine vtable `0x1451f1968` (CRENDERENGINE, RD3D-CLASSES) · newer / better claim: `0x1451f1968` = `CEngineSettings`; engine `0x1451f5638`/`0x1451f3fb8`; AGENT-JOB says `0x1451f18c0` — unresolved · evidence: ctor `0x141c34cd0` literal; O-15 · dates: 11-02 → 11-06 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3049
- #: C-15 · older claim: format table 12 entries, `[1] R16_FLOAT` (ENGINE-RENDERER); "48" (RD3D-SHADERS §7); 45 (DEVICE12) · newer / better claim: `u32[46]`, `[45]=0`, `[1] = D16_UNORM` · evidence: FEATURE-INVENTORY correction · dates: 11-02 → 11-07 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3050
- #: C-16 · older claim: cloth renderer 0x0f (VTABLES) · newer / better claim: 0x05 · evidence: FEATURE-INVENTORY; RENDERERS 0x05 · dates: 11-02 → 11-13 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3051
- #: C-17 · older claim: opaque 21 / transparent 19 (ARCHITECTURE) · newer / better claim: 17 / 18 · evidence: §5.3 · dates: 11-07 → 11-08 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3052
- #: C-18 · older claim: `RTT_SHADOW` format NOT FOUND (RTT-DEFINITIONS §6) · newer / better claim: `RF_D32FS8` (= C-10) · evidence: §7.1 · dates: 11-03 → 11-14 — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3053
- #: C-19 · older claim: ExecuteCommandLists at `[queue+0x48]` · newer / better claim: `+0x50` (uniform +8 shift) · evidence: `0x141d56cc1` · dates: → 11-06 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3054
- #: C-20 · older claim: pass binder issues barriers · newer / better claim: it does not (PASSBIND §8) · evidence: §6.E1 · dates: 11-03 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3055
- Further per-source correction sections (ENDFRAME §6, PASS0 §6, PASSBIND §0, RENDER-MAP §0, VTABLES CRITICAL CORRECTION) are kept verbatim — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3057
- in the §x.E tables under their topic. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3058

## O.1 From the render contract (§9 of the source)
- #: O-1 · item: `ExecuteIndirect` call site + its args buffer · status: **NOT FOUND**, bounded to `pass+0x18` (`0x141dab74f..0x141dab781`) → `+0xc8` `0x141d3b7d0` → `[cmdlist+0x1a8]->vtable[0x70]` · what was tried: string `find`s; refs on 10 cull names (only `0x141da182e`, `0x141d958b1`); byte scans `80 ?? 58/78/90 80 00 00`; `CALL [reg+0x1b8/0x1c0/0x1c8/0x1d0]`; signature literal (3 hits); `IMUL r,0x14` (4); forwarder thunks `48 8B 41 ?? 48 8B 00 FF A0` / `48 8B 49 ?? 48 8B 09 FF A1` (0); 82-slot filter (3 → `0x1451f0590` family); `refs 0x141c89b40` (4); `"48 8B 81 A8 01 00 00"` (14) — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3065
- #: O-2 · item: class of `[cmdlist+0x1a8]` · status: **UNKNOWN**; concrete command-list class has no RTTI record: of 113 RTTI vtables with non-stub `+0x248`, none is in `0x141b00000..0x14230000` (filter `slots>=74`) · what was tried: `refs` on both vtables (own ctors only); `refs 0x141c899c0`, `refs 0x141d3b7d0` (only `0x1451f3dd8`); vtable immediates (0 — RIP-relative only). Next: live read / RenderDoc — [SUSPECT (capture)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3066
- #: O-3 · item: `searchbytes --start/--end` · status: **tooling DEFECT** — `"4C 89 ?? A8 01 00 00" --start 0x141b00000 --end 0x14230000 --limit 30` → 0 hits while unranged finds `0x141d388fa`; list starts at `0x1402aa772`. Re-run unranged and filter by hand · what was tried: reproduced twice — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3067
- #: O-4 · item: byte store `0x14f99382f` on LRU node `+0x8` · status: **UNKNOWN** · what was tried: only site — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3068
- #: O-5 · item: pass-list container ordering · status: **INFERRED** (index order of `engine+0x348`); materialising loop not located · what was tried: `0x141c37c30` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3069
- #: O-6 · item: LOD numerator `X` producer · status: **UNKNOWN** semantics · what was tried: `0x141de2bdc..0x141de2c56` — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3070
- #: O-7 · item: `view+0x3c` name · status: **UNKNOWN** · what was tried: `0x141de2bdc` — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3071
- #: O-8 · item: `submit(flag=1)` second meaning · status: **INFERRED** none · what was tried: reader bit-62 arm only — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3072
- #: O-9 · item: which prop dispatch is `PropCullInit` vs `PropCull` · status: **INFERRED** · what was tried: counts confirmed — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3073

## O.2 Pass inventory (ENGINE-PASS-INVENTORY §8)
- #: O-10 · item: cross-context GPU ordering in the parallel path (`ctx[2]` opaque vs `ctx[4]` Z pre-pass) · status: **UNKNOWN** · tried / next: not investigated; see §4.4 for the fence picture — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3079
- #: O-11 · item: draw-mode integer → effect technique (`FUN_141de4c10(p,group,mode)` → `FUN_141de4da0`; opaque 2/0/1, Z 6/5/5/1, terrain shadow 4/3; 2 means different things per renderer) · status: **UNKNOWN** · tried / next: next: the renderer's `vtable+0x80` pass object — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3080
- #: O-12 · item: the 3 DATA refs to `RegisterPass` (`0x145b002bc`, `0x145b002f8`, `0x159b2b8b4`) are only unwind records · status: **INFERRED** (by address) · tried / next: not decompiled — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3081
- #: O-13 · item: renderer slot 6 — created at all? · status: **OPEN** (RD3D-RENDERERS: a 0x20-byte stub renderer `0x1451fd2a0`, §8) · tried / next: — — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3082
- #: O-14 · item: per-pass render-target attachment lists · status: **OPEN** for most passes; see §6 (IORecords) and §7 · tried / next: — — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3083

## O.3 Other open items
- #: O-15 · item: which vtable is `CRenderEngine` (`0x1451f5638`/`0x1451f3fb8` vs `0x1451f18c0`) · status: OPEN — read the vptr writes in `0x141c376e0` and `CreateEngine 0x141c43a10` — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3089
- #: O-16 · item: why D3D12 vtable calls are shifted +8 · status: UNKNOWN — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3090
- #: O-17 · item: every source's own UNKNOWN / NOT FOUND section · status: kept as rows in the §x.E tables (topics "UNKNOWN", "NOT FOUND", "Open", "Still unresolved") — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3091

## N. Not carried
- `WS_POPUP|WS_VISIBLE` (§3.E1), `a|b` (§7.E2). Framebuffer creation (RD3D-DEVICE12, INFERRED): `swapchain->GetBuffer(i, IID_ID3D12Resource — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3103
- 0x1451f4160, &fb->tex)` with `fb->tex` at `+0x48`, then `FUN_141d6b300(ctx, fb->tex, &rtv, &fb->rtv)` = CreateRenderTargetView. — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3104

## Z. Proposed ledger rows
- item: `ExecuteIndirect` call site for shadow-cull args · state: missing (NOT FOUND) · evidence: §9.2, O-1 · owner: DS — [NOT FOUND] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3110
- item: `RTT_SHADOW` depth-only `RF_D32FS8` in viewer · state: have in exe, viewer to adopt · evidence: §7.1, C-10 · owner: VW — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3111
- item: terrain residency 80 MiB packed budget + LOD-aware eviction · state: have in exe, viewer missing · evidence: §9.1 · owner: VW — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3112
- item: Z pre-pass / reflections / SSAO passes · state: missing in viewer · evidence: §5.3 · owner: VW — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3113
- item: `CRenderEngine` vtable identity · state: open · evidence: O-15 · owner: DS — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3114

## Contradictions between merged sources (both sides kept)
- Swapchain: §3 digest says no `IDXGISwapChain2/3` GUID / no frame-latency path (CONFIRMED `141d453e6..141d4542c`) vs ENGINE-RENDERER excerpt "The only extras are `QueryInterface<IDXGISwapChain3>` and a per-buffer fence wait" — both sides kept; re-verify in exe — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:500 and :2301
- CRenderEngine vtable: `0x1451f5638` (device type 0) / `0x1451f3fb8` (device type 1) via CreateEngine `0x141c43a10` vs `0x1451f18c0` written by ctor `0x141c376e0` (AGENT-JOB, RENDER-MAP §1); older claim `0x1451f1968` is CEngineSettings — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:133, :147, :327, :979, :3049, :3089
- CEngineSettings name literal written by two different objects: rd3d `CEngineSettings` ctor `0x141c34cd0` (0x1b8 B, vtable `0x1451f1968`, singleton `DAT_1462bc5e8`) vs engine.ini config object ctor `FUN_140a6d1a0` (vtable `0x1450fb458`, singleton `DAT_1462bc270`, size >= 0x2e0); CRENDERENGINE dossier attributes `_DAT_1462bc5e8` singleton to the engine-object ctor context — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:132, :161-162, :2640-2642
- Engine format table `0x1451f5920`: 12 entries with `[1]=R16_FLOAT` (ENGINE-RENDERER) vs "48" (RD3D-SHADERS) vs 45 entries (DEVICE12) vs `u32[46]`, `[45]=0`, `[1]=D16_UNORM` (FEATURE-INVENTORY, adopted) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1588, :679, :3050
- Cloth renderer id: 0x0f (VTABLES; RENDER-MAP refs `0x141d8790d` in ctor `0x141d887f0` "renderer 0x0f") vs 0x05 (FEATURE-INVENTORY, RENDERERS correction) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:387, :1918-1919, :2188, :3051
- Renderer 0x02 labelled "model renderer" in VTABLES vs props renderer (prop_culler.fx) in RENDERERS/FEATURE-INVENTORY — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2185, :1796, :2781
- Opaque/transparent record counts: 21/19 (ENGINE-ARCHITECTURE) vs 17/18 (PASS-INVENTORY) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1264, :3052
- `0x141c56340`: earlier "FlushCommandLists"/submit step vs CPU TRS->world-point math, no calls (AGENT-ENDFRAME) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:733, :961-966, :3047
- RTT_SHADOW format: NOT FOUND (RTT-DEFINITIONS §6) vs depth `3 = RF_D32FS8`, colour unwritten, size `[+0x1e4]x[+0x1e8]` (contract, `FUN_141ea05d0`) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1566, :1629, :3040
- ExecuteCommandLists vtable offset: `[queue+0x48]` (task premise) vs `+0x50` (uniform +8 shift over public d3d12.h; cause UNKNOWN) — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:902, :1058, :3054, :3090
- Pass binder: earlier "issues barriers / ResourceBarrier inside 0x141cdd*" vs zero D3D12 calls, delegates to `resource->vtable[0x50]` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2842-2846, :3055
- Pass object vector: append-only in id order vs id-indexed array at `engine+0x348` created out of order (14,11,13,18,...) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1152-1156, :3041
- Render-target manager identity: `DAT_1462bc750` = ITextureManager/CTextureManager (base ctor `FUN_141ebaf30`) vs `rd3d::CRenderTargetManager` 0x128 B, vtable `0x1454ca290`, process-global singleton `DAT_1462daf30`, getter `0x14253ade0` (descriptive name only) — two different objects, relation UNKNOWN — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:1578, :1600, :1642-1647, :2805-2806, :2870
- `BeginFrame` the only frame driver (earlier) vs BeginFrame `0x141c40ce0` and EndFrame `0x141c412f0` both walk the tables; EndFrame called from `0x141c54de8` — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:319
- CPhoenixRenderer: 33 method strings with no RIP-relative ref (NOT FOUND tie of vtable to name) vs renderer 0x11 proven by content (`PHOENIXDUMP` path, delete size 0x440) — [INFERRED] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:369-370, :422, :2013-2014
- Settings-object VSYNC: `Present(settings+0x70,0)` sink confirmed but copy from preset byte 9 to `CEngineSettings+0x70` NOT confirmed; `[[0x1462bc5e8]+0x70]` (interval) vs `0x1462d7758+0x6c` (window-mode bitfield) cited in ENGINE-RENDERER — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:500, :2297, :2751
- Engine-settings `+0x40` double / `+0x48` int vs `0x141c427ed MOV EAX,[RDX+0x48]` dword read — layout contradiction noted in CONFIG-KEYS — [UNKNOWN] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:2704-2705
- LOD hEff: audit "floored at 1200" vs contract "capped min(h,1200)" — [PROVEN (old doc: CONFIRMED, re-verify)] — src: Old docs/anno1800/ANNO1800-16-RENDERER-CORE.md:3034

## D3D12 device and swapchain
- CDevice3D12::CreateDevice at 0x141d45e50 calls D3D12CreateDevice(adapter, 0xC000 = D3D_FEATURE_LEVEL_12_0); no lower feature-level fallback — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RENDER-IMPROVEMENTS.md:13
- CDevice3D12::SetupSwapChain at 0x141d461d0: FLIP_DISCARD, 2 buffers, RENDER_TARGET_OUTPUT, SCALING_STRETCH, ALPHA_MODE_IGNORE, ALLOW_MODE_SWITCH, SampleDesc {1,0}, then CreateSwapChainForHwnd(queue, hwnd, ...) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RENDER-IMPROVEMENTS.md:25
- Same function calls MakeWindowAssociation(hwnd, 7); 7 = DXGI_MWA_VALID (NO_WINDOW_CHANGES|NO_ALT_ENTER|NO_PRINT_SCREEN). Vortice enum: IgnoreAll=1 is NOT 7; Valid=7 is the matching value — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RENDER-IMPROVEMENTS.md:35
- Unresolved: CDevice3D12 root-signature creation — device +0x80 never called; CShaderManager12 owns root signatures — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RENDER-IMPROVEMENTS.md:77
- PSO descriptions owned by CEffectFilePass12 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RENDER-IMPROVEMENTS.md:79
- ResourceBarrier is never called in the device layer — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RENDER-IMPROVEMENTS.md:80
- Descriptor-heap types, MSAA count and swapchain format index are engine-driven, not constants; viewer B8G8R8A8_UNorm is a viewer choice — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RENDER-IMPROVEMENTS.md:81
## Render pass array
- Pass array at *(0x1462d7748)+0x348, 19 slots; vtables: 0 0x1451fb550, 1 0x1451fb640, 2 0x1451fb5f0, 3 0x1451fb5a0, 4..7 0x1451fbbd8, 8 0x1451fb690, 9 0x1451fbaa8, 10 0x1451fbcc8, 11 0x1451fb730, 13 0x1451fbd18, 14 0x1451fb6e0, 16 0x1451fbc28, 18 0x1451fb780; slots 12/15/17 null (as predicted from factory switch) — [SUSPECT (capture)] live ReadProcessMemory, PID 27868; vtables match static map per old doc — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RENDER-IMPROVEMENTS.md:359
- hasWork set on passes 1,5,8,13,14,16 in the sampled frame — [SUSPECT (capture)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RENDER-IMPROVEMENTS.md:376
## Texture format path (BC7)
- 0x141db9090 maps DXGI 98 (BC7) to engine enum 0x2b; ValidateDesc 0x141db9af0 tests block range 0x21..0x2c; CreateResource 0x141d67d10 writes (&DAT_1451f5920)[format] into D3D12_RESOURCE_DESC; no CPU decode of BC textures — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RENDER-IMPROVEMENTS.md:143
- CopyTextureRegion cannot decompress BC7 (E_INVALIDARG); viewer needs a sample pass — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RENDER-IMPROVEMENTS.md:152
## Renderer core status (gap ledger)
- Render command stream: queue, drain, 339 opcodes; 0x8f TERRAIN_SET_NODE_DATA producer NOT FOUND; page residency 80 MiB packed budget, LOD-aware LRU, 3 in flight, 1 .ctt/2 ticks; ExecuteIndirect shadow-cull call site NOT FOUND; CRenderEngine vtable identity OPEN — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:268
- Graphics settings: 13-option slots 0x145f046a0, maxima 0x1451e3780, preset enum 0x145e64f08; QualityLevel record copy +0x90 at 0x14f8db090; ini key -> default 0x140a6d1a0; PostEffects flag bytes +0x184..+0x189; screen-size cull 540.0 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:276
- Camera view/proj LH, depth [0,1], Y-up (0x141fb18e0, 0x141c6d430); camera.xml presets 0x140b502e0, 0x1413e57d0; cTrnIslandMatrix0/1 writer MISSING; .a6cam channel order NOT FOUND — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:285
- Swapchain: R8G8B8A8_UNORM, FLIP_DISCARD x2, no MSAA, Present(settings+0x70, 0); hidden "Invisible" size-source window, WM_GETMINMAXINFO 640x480, DPI-unaware — CONTRADICTION with RENDER-IMPROVEMENTS (format not constant, viewer chose B8G8R8A8) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:291
- Performance: TMMU_ComputeBudget 0x141dec590, sort key 0x141ceeaa0, size 0x141dba420; pass->context split FUN_141c37c30, FUN_141c41f80 (5 contexts, 4 jobs); .ctt upload admission 20 MiB reserve FUN_141d5b340; TryToStep 0x1407241d0 100 ms tick; MinimumObjectSizeInPixels dead in shipped callers — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/audit/ANNO1800-GAP-LEDGER.md:300


## 2.M Engine session, renderers, RTT definitions, passes (merged from former render-engine map)


Map of the Anno 1800 render engine (`rd3d` namespace in Anno1800.exe): session, renderers, render-to-texture
definitions, passes. Facts below were migrated from superseded old docs (batch 35); labels as given there. Old-doc
"PROVEN" items come from Ghidra decompilation and must be re-confirmed in Binary Ninja against disassembly (AGENTS.md 3).
Raw decompilation companions (`RD3D-*-DECOMPILED.txt`) cited by the old notes are missing.


## Image / naming evidence
- Anno1800.exe image base 0x140000000, engine project `Anno7`, renderer namespace `rd3d`; functions named only when a logged literal `"rd3d::Class::Method"` + `__FILE__` (`D:\Projects\Anno7\Source\Components\RenderEngine\Common\RenderEngine.cpp`) is present — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RENDER-MAP.md:9
- No usable MSVC RTTI (`.?AV…` strings are 3–4 char IDs like `.?AVBAB`) so class names cannot come from RTTI — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDER-MAP.md:19 (contradiction: RENDERERS.md:20/406 mentions RTTI COL addresses in vtables, i.e. COLs exist but give no usable names)
- Only 128 `rd3d::` log literals exist in the image; full list given (CMessageQueue::Resize, CRenderEngine::{DefineRenderPassIO,Create,TestDevice,BeginFrame}, CRenderInterface::{DumpUGLUTLeaks,ProcessSession*}, CAftermath::CreateCrashReport, CBinkMovie::Suspend/Wakeup, CClothEdgeTessellator::TessellateEdges, CConfigMaterialTransformData::ValidateMaterialNames, CDevice3D/11/12 methods, CLowPolyData::Add, CGPUInfo::DetermineFastestAdapter, COutputWindow::Create, descriptor pools, CEffectFilePass12::{CreateGraphicsPipelineStateObject,DebugCheckRenderTargetFormat}, CShaderManager12::GetD3DRootSignature, CTexture12::CreateViews, CPostSequenceCompiler/Lexer/Parser, CClothRenderer::{Update,Resize}ClothSimVertexSB, CMiscRenderer::UpdateDecalOutlines, CParticleRenderer::{GetParticlePerConfigDataBuffer,GetParticlePerDrawCallBuffer,GetParticlePerConfigBuffer,FillParticleStructuredBuffers}, 33×CPhoenixRenderer (no xref), CSession::{ProcessResource,DoFinalizeLoading,LoadIsland}, CTerrainIsland::SerializeBinary, CSessionTerrain::CreateVegetateMask, CStreamedTexture::UpdateBaseTextureData, CAmdGpuServices::InitLibrary, Optimize* transformer funcs, CGhostObject::Init, CShaderManager::InitDirectories, CSessionManager::{Create,Release}Session, CStatisticsManager::BenchmarkStopped, CUndiscoveredManager::Create) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:744-790
- Source-tree log-scope path-string addresses (function sets obj+0xa8 = &path before logging): Aftermath.cpp 0x1451e9360, BinkMovie.cpp 0x1451e9c90, GhostObject.cpp 0x145209be0, PostSequenceLexer.cpp 0x14520f9a0, ClothRenderer.cpp 0x1451fdc20, MiscRenderer.cpp 0x1451fdfb0, ParticleRenderer.cpp 0x1451fed10, AmdGpuServices.cpp 0x1452021f0, GPUInfo.cpp 0x1451f5ef0, NuggetsAPIImpl.cpp 0x1451f60b0, DX11 ByteAddressBuffer11 0x1451f76b0 / FrameBuffer11 0x1451f7750 / IndexBuffer11 0x1451f78a0 / StructuredBuffer11 0x1451f7820 / VertexBuffer11 0x1451f7920, DX12 BreadcrumbBuffer12 0x1451f7520 / CommandAllocatorPool12 0x1451f7e30 / CommandContext12 0x1451f7f00 / CommandQueue12 0x1451f8120 / CommandTypes12 0x1451f8210 / Fence12 0x1451f7980 / EffectFilePass12 0x1451f8440 / ConstantBuffer12 0x1451f9070 / CPUDescriptorPool12 0x1451f8a40 / DescriptorHeap12 0x1451f89b0 / DynamicResourcePool12 0x1451f8aa0 / FrameBuffer12 0x1451f8b90 / ResourceTypes12 0x1451f8ce0 / StaticResourcePool12 0x1451f9100, GUIFontWin.cpp 0x1451f9280 (names present in docs, addresses not) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/PERFORMANCE.md:1594-1684

## Corrections recorded by the old doc
- 0x1451f1968 is CEngineSettings vtable, not CRenderEngine; CRenderEngine vtable = 0x1451f5638 (device type 0) / 0x1451f3fb8 (device type 1) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:28
- Engine table +0xf0..+0x22f = 40 managers (CreateManager, 40 cases), +0x230..+0x2ff = 26 renderers (CreateRenderer, 26 cases); earlier notes had them swapped — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:29
- Frame drivers are BeginFrame 0x141c40ce0 and EndFrame 0x141c412f0 (EndFrame called from 0x141c54de8 in FUN_141c54c40) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:30

## CRenderEngine method inventory
- CEngineSettings ctor 0x141c34cd0 (0x1b8 bytes, writes "CEngineSettings", vptr 0x1451f1968, sets DAT_1462bc5e8=this); dtor 0x141c35110 (clears DAT_1462bc5e8); LoadDefaultXml 0x141c35170; ReadXml 0x141c352e0 (tags `EngineSettings`/`ViewDistance`/`QualityLevel%d`, writes +0x4c..+0x7c); LoadFromXmlDocument 0x141c35560 (slot 6); Apply 0x141c356d0 (slot 11 → vtable+0x30 then FUN_141c42600(engine,this+8,-3)); SetQualityBlock 0x141c35770 (clamps 13 quality ints, dirty bits at +0x1b0) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:41-47
- CRenderEngine ctor 0x141c376e0 (0x410 bytes, base vptr 0x1451f18c0, zeroes all 40+26 slots, creates "CTempAllocatorInternal"); dtor body 0x141c37ab0 (frees vectors +0x318,+0x330,+0x348,+0x360); deleting dtor 0x141c37a70 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:48-50
- CRenderInterface::CreateEngine 0x141c43a10 (called from 0x1400e2518 in FUN_1400e2320); ReleaseEngine 0x141c43ba0 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:51-52
- Create 0x141c3f7b0; CopySettings 0x141c402e0 (0x58-byte settings block); ReleaseAll 0x141c40500; TestDevice 0x141c40930; EssentialsLoaded 0x141c40b60; DefineRenderPassIO 0x141c3db80 (~150 call sites from 0x141c398e0); RegisterPass 0x141c3d9f0 (70 call sites, 73 xrefs incl 3 data); ApplyRenderScale 0x141c3dcd0; CreateManager generic 0x141c3dd70, variant0 0x141d1d0b0 / variant1 0x141d378e0 (slot 7, 7 overrides); CreateRenderer 0x141c3e920 (slot 6, thunk 0x141d1d0a0); CreatePassRenderers 0x141c37c30; RegisterPasses 0x141c389b0; DefineAllRenderPassIO 0x141c398e0; CreatePassRendererEx 0x141c41ad0; BindRenderTargets 0x141c38930; BeginShadowFrame/graph entry 0x141c41f80; ExecutePassList 0x141c42170 (slot 2); ExecutePass 0x141c423d0; ApplySettings 0x141c42600; ResetPassTargets 0x141c42b00; EndFrameGpuMarkers 0x141c42960 — [PROVEN (old doc) addresses; names partly INFERRED] — src: Old docs/.../RD3D-RENDER-MAP.md:53-77
- 0x141c42b00 clears pass+0x90=pass+0x88, pass+0xc8=pass+0xc0 and builds resource-dependency descriptors for ids in +0x360; it is NOT a "pass-less path" — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDER-MAP.md:76
- Naming contradiction: RENDER-MAP calls 0x141c42600 `ApplySettings`, SESSION calls it `ApplyFrameParams(0x40-byte record, flags)`; RENDER-MAP calls 0x141c41f80 `BeginShadowFrame`, SESSION calls it "graph entry" — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDER-MAP.md:72,75; RD3D-SESSION.md:126,136
- Function extents from Appendix A: FUN_141c352e0 ends 141c35555 (630 B), FUN_141c35560..141c356cc (365 B), FUN_141c356d0..141c35763 (148 B), FUN_141c37c30..141c38920 (3313 B), RegisterPass FUN_141c3d9f0..141c3db76 (391 B), FUN_141c3dd70..141c3e871 (2818 B), FUN_141c3e920..141c3f746 (3623 B), FUN_141c43a10..141c43b99, FUN_141c42600..141c42834, FUN_141d1d0b0..141d1d42d, FUN_141c37ab0..141c37c21, FUN_141c38930..141c389ac, FUN_141c39500..141c3952c, FUN_141c39550..141c39587 — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RENDER-MAP.md:965
- Manager-construction body FUN_141c3dd70 installs vtables 0x1452030c8, 0x145203e80, 0x1452087e8, 0x1452077d0, 0x145203c70 (helpers FUN_141f107c0, FUN_1400a10f0, FUN_1400d2d80; vector inits via FUN_1443d612c with element sizes 0x18x2 / 0x20x6) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RENDER-MAP.md:1919
- FUN_141d1d0b0 installs vtables 0x1451f4e08, 0x1451f45b8, 0x1451f45c8, 0x1451f1f78, 0x1451f4810 and calls FUN_141d6dce0(+0x2a) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RENDER-MAP.md:3837
- CRenderEngine dtor FUN_141c37ab0 tail: FUN_140094e00(+0x6c), FUN_140082590(+0x69/+0x66/+99), FUN_1400e27a0(+1), resets vtable to 0x145053578 — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RENDER-MAP.md:4137

## CRenderEngine object layout (0x410)
- Singleton DAT_1462d7748; +0x000 vptr; +0x008 std::string name (ctor FUN_1400dce70) / settings copy start (int engine type); +0x0e4 flags (bit 0x40 tested in EndFrame/0x141c41f80); +0x0e5 bit1 = use extended.xml — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDER-MAP.md:95-100; RD3D-SESSION.md:44-47
- +0x0f0..+0x22f void*[40] managers; +0x230..+0x2ff void*[26] renderers — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:101-102
- +0x300 u8 bit0 "essentials loaded" latch; +0x304/+0x308 renderer enable / disable masks (RENDERERS); +0x310 pipeline flags (SESSION: 0x20000 = released, 0x20040000 = impostor bake; bit 15 = global shadow/reflection sub-pass gate; bit 5 light volumes; bit 1 cutout mode) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDER-MAP.md:103-105; RD3D-SESSION.md:50-51; RD3D-RENDERERS.md:142-144
- +0x318 vector<vector<PassRecord>> per pass id; +0x330 vector of 6 sessions / "SessionRenderContext"; +0x348 vector pass renderers (index = pass id, resized to 0x13); +0x360 vector<int> created pass ids; +0x378 int[4] GPU timing / pass handles (cascades) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDER-MAP.md:106-109; RD3D-SESSION.md:52-56
- CONTRADICTION +0x388: RENDER-MAP "BeginFrame param_2 explicit-pass override, 0=normal frame"; SESSION "current session (CSession*)" — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDER-MAP.md:110; RD3D-SESSION.md:57
- CONTRADICTION +0x390..+0x3bc: RENDER-MAP deferred GPU marker flag/name/x/y; SESSION screenshot path wstring + w/h — src: Old docs/.../RD3D-RENDER-MAP.md:111-113; RD3D-SESSION.md:58 — [LEAD (old doc, unconfirmed)]
- CONTRADICTION +0x3c0: RENDER-MAP Aftermath/GPU-crash report handle; SESSION movie/bink object (MFShutdown) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDER-MAP.md:114; RD3D-SESSION.md:59
- +0x3c8/+0x3cc float render-scale X/Y (SESSION: "aspect x/y"); +0x3d0..+0x3e4 frame-time accumulators; +0x3e8 presented frame counter; +0x3ec BeginFrame counter; +0x3f0 last frame time (µs/ticks); +0x3f8 int GPU timing query index (RENDER-MAP) vs requested quality level -1=none (SESSION); +0x408 bool frame in progress / "loading frame" — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDER-MAP.md:115-119; RD3D-SESSION.md:60-66
- PassRecord / RenderRecord 0x20 bytes: +0x00 u8 rendererIdx, +0x08 callback, +0x10 target (= renderer->vtable[0x80]() child, see renderers), +0x18 const char* name — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:121-131; RD3D-SESSION.md:69-76
- +0x300..+0x318 gap: ctor zeroes only +0x304 and +0x310; +0x308/+0x30c unread in recovered functions — [NOT FOUND] — src: Old docs/.../RD3D-RENDER-MAP.md:738 (contradiction: RENDERERS.md:86 says slot 1 reads +0x304/+0x308 masks)

## CRenderEngine::Create 0x141c3f7b0 sequence
- Log tag "rd3d::CRenderEngine::Create", RenderEngine.cpp line 0x4c0 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:137-138
- Order: ReleaseAll; +0x408=0; CopySettings(param_2); alloc 0x1b8 + CEngineSettings ctor; path `data/config/engine/enginesettings/default.xml` or `.../extended.xml` when (*(this+0xe5)&2); LoadDefaultXml; vtable+0x28 (slot 5 create device); DAT_1462bc5e0 device->vtable+8 Create(type); ApplySettings(…,0) and (…,2); 40× vtable+0x38 CreateManager(id); manager vtable+0x10 ready check (fail 0x44e, line 0x4d9); 6× vtable+0x40 CreateSession + session->vtable+8(i) (fail 0x451); pass-renderer vector resized to 0x13, pass 0 created; device vtable+0x88, +0x98; 26× vtable+0x30 CreateRenderer(id); CreatePassRenderers; RegisterPasses; managers vtable+0x78 Init; managers vtable+0x18 check (0x44f, line 0x525); DefineAllRenderPassIO; `data/shaders/fx/generate_mips.fx` loaded into every pass renderer's +0xf0 object via FUN_141e9b9b0(DAT_1462bc728,…); 4 GPU timing indices (FUN_1400c9920(DAT_1462bc210,7,1<<i)) into +0x378 when device type 1/2 and !(+0xe4&0x40); renderers vtable+0x10 ready check (0x450, line 0x54d) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:140-253
- CONTRADICTION boot order: SESSION §4.3 lists RegisterPasses then managers +0x78 PreCreate, +0x18 Create, THEN CreateRenderer ×26 and renderer +0x10; RENDER-MAP decompile shows CreateRenderer ×26 BEFORE CreatePassRenderers/RegisterPasses — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-SESSION.md:517-528; RD3D-RENDER-MAP.md:198-221
- Error codes: 0x44d invalid device type, 0x44e/0x44f manager not ready, 0x450 renderer not ready, 0x451 session init, 0x4b1..0x4bd DXGI/D3D failures — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:252; RD3D-SESSION.md:500-502

## TestDevice / EssentialsLoaded / BeginFrame / EndFrame
- TestDevice 0x141c40930: device vtable+0x18; result 2 → loop Sleep(1000) (_DAT_144ec9460) + FUN_141d0e0c0(DAT_1462d7758) + EssentialsLoaded; 3 → once — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:257-274
- EssentialsLoaded 0x141c40b60: DAT_1462bc820 vtable+0xb0(1,1); renderers +0x28, managers +0x30, sessions +0x18; device +0x20; then sessions +0x20, renderers +0x38, managers +0x30 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:276-295
- BeginFrame 0x141c40ce0: TestDevice gate (log line 0x682); one-shot latch: all managers +0x28 and renderers +0x20 true → log line 0x68b "All managers and renderers finished loading their most essential resources" (literal 0x1451e4990), set +0x300|=1; +0x3f8>=0 → DAT_1462bc5e8+0x84; frame counter +0x3ec++; +0x388=param_2; if param_2==0: device +0x28, +0x408=1, DAT_1462bc750 vector +0x3c0..+0x3c8 each vtable+0x90, DAT_1462bc820+8..+0x10 FUN_141c8b680; else FUN_141db3080(…,0); sessions +0x28; managers (if +8) +0x48; renderers (if +8) +0x38; dynamic resolution — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:297-353; RD3D-SESSION.md:793-846
- Dynamic resolution: base size from DAT_1462bc780+0x48 / device vtable+0x58; divisor by quality level DAT_1462bc5e8+0x7c: case1 DAT_14550d8c8, 2 DAT_14550d908, 3 DAT_14550d970, 4 DAT_14550da48; scaled=round(size/f) (FUN_14499c1dc); +0x3c8 = scaledW/W, +0x3cc = scaledH/H. SESSION claims case1 f=1.0 (value not shown in binary read) — [PROVEN (old doc) addresses; values LEAD] — src: Old docs/.../RD3D-RENDER-MAP.md:338-350; RD3D-SESSION.md:830-834
- EndFrame 0x141c412f0 17-step order (managers +0x50 if no explicit pass; managers +0x40, renderers +0x40,+0x48,+0x50; device +0x48; Aftermath/movie FUN_141d0c390; managers +0x60, renderers +0x58; per created pass id passRenderer vtable+0x18 when manager[+0xc byte] ready; if latch clear → TLS+0x1560 flush else FUN_141c42b00 + 2×FUN_141db83c0 + FUN_141c41f80; managers +0x68, renderers +0x60, sessions +0x30; renderers +0x68, managers +0x70; DAT_1462bc820 vtable+0xb0(0,0,explicit==0) present/statistics; deferred marker → passRenderer vtable+0xe8; Aftermath FUN_141d0bf80 → FUN_141c42960; device +0x50; counter +1000(0x3e8)++, +0x408=0, device +0x30, timing via DAT_1462bc818+0x36510/0x6e208; reset pass renderer +0xd and +0x18..0x38 sub-object bit0; pop nested counters) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:356-380; RD3D-SESSION.md:848-922
- Timing: now = GetTickCount64()*1000 or QPC; dt stored stats[0x36510]; stats[0x6e208] += dt/1000000; stats[0x6e20c]++; 100-sample ring at stats[0x6e210]; +0x3f8>=0 reset to -1 and settings+0x84=-1 at end; frees DAT_1462d7738 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-SESSION.md:1108-1121, 917-921
- Pass renderer +0x0c byte = manager id; +0x0d = "has work this frame"/active flag — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:366-368, 631-632
- 0x141dab785: 141dab74d  JNZ 0x141dab785 — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ENGINE-RENDER-CONTRACT.md:447
- Engine present slot passes 0/0: `0x141c41620 XOR EDX,EDX` / `0x141c4161d XOR R8D,R8D`; the DXGI Present is behind [device_vtbl+0xb0] and the swap-chain creation site was not decompiled, so the SyncInterval handed to DXGI is not visible; meaning "present without waiting, pacing elsewhere" is INFERRED; no frame cap found in BeginFrame/EndFrame — [INFERRED / UNKNOWN] — src: Old docs/anno1800/engine/PERFORMANCE.md:516-526, 1777

## Graph execution (0x141c41f80 / ExecutePassList 0x141c42170 / 0x141c423d0)
- 0x141c41f80: TLS+0x1560 command list vtable+0x38 Begin; if +0x378[0]!=-1 and !(+0xe4&0x40): 4× FUN_1400ca070(DAT_1462bc210, +0x378[i], engine, …) then engine vtable+0x10 ExecutePassList(*engine+0x330) then 4× FUN_1400c9fe0; then for each id in +0x360: pass p with p+8 and p->vtable+0x38 and p+0xd → FUN_141c423d0; finally bind pass 0 and call its vtable+0x28 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:3323-3386; RD3D-SESSION.md:925-947
- ExecutePassList: TLS+0x1560 = passList; for each record p with p+0xd: ctx+0x28=p[3], +0x30=p, +0x38=0; p[3]->vtable+0x248(passIndex) (BindPass); if p->vtable+0x28 (Execute) true, run engine+0x318[p+8] records whose renderer vtable+8 true, setting ctx+0x38=arg, +0x40=name, calling callback(arg); pass id 1 → FUN_141db83c0(DAT_1462bc820+0xa8/+0xa0) (UI flush); ctx+0x30 vtable+0x30 End — [PROVEN (old doc)] — src: Old docs/.../RD3D-SESSION.md:635-686; RD3D-RENDER-MAP.md:3398-3498
- No barrier/fence inside ExecutePassList; barriers are renderer/CEffectFilePass12 business — [INFERRED] — src: Old docs/.../RD3D-SESSION.md:683-684
- 0x141c56340 label "FlushCommandLists" withdrawn: body is TRS→matrix math, no command list; real submit point still being traced — [NOT FOUND] — src: Old docs/.../RD3D-SESSION.md:106, 684-686

## DefineRenderPassIO / RegisterPass
- DefineRenderPassIO 0x141c3db80(engine,passId,int*io,a,b,c,d,e,f): appends 0x40-byte record to passRenderer +0xd8/+0xe0/+0xe8 vector after de-dup on (io[0], io[2..3]); record {u32 id, u32 sub, u64 key, u32 rt0..rt3, u64 data, char* debugName="rd3d::CRenderEngine::DefineRenderPassIO", u32 flags, u32, u32 3, u32 3 (unset sentinels)} — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:386-417
- Pass I/O stores RT indices not names; per-pass target names and the ~150 (passId, io[4], flags) tuples were NOT transcribed — [NOT FOUND] — src: Old docs/.../RD3D-RENDER-MAP.md:709-724, 736-740
- RegisterPass 0x141c3d9f0(engine,passId,rendererIdx,callback,name): grows +0x318 to passId+1, allocs 0x18 vector if null, takes renderer[rendererIdx]->vtable[0x80]() (AddChild) target, writes target+8 = pass renderer, appends PassRecord — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:419-438; RD3D-RENDERERS.md:71-76

## RegisterPasses 0x141c389b0 — full pass graph (passId, renderer, callback, name)
- 0x0e/2/0x14004ee00 "Dynamic vegetation generation" (empty stub); 0x0b Z-prepass: 1/LAB_141c39320 Terrain, 3/141c39330 Streets, 4/141c39340 Decals, 0/141c39350 CutOut, 0/141c39360 Model, 2/141c39370 Props; 0x0d/0x18/141c39380 "SDSM Screen-Space Analysis"; 0x09/0x0a/141c39390 "Wave Particles"; 0x0a SSR: 0/141c393a0 "Model SSR (Z Pre-Pass)", 0/141c393b0 "Model SSR", 9/141c393c0 "Inland Water SSR"; 0x12 compute: 8/141c393d0 "Water FFT simulation", 8/141c393e0 "Physical waves simulation", 7/141c393f0 DAT_1451e3ee8 "SSAO" — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:446-460
- Shadow cascades passes 4..7: 1/FUN_141c39400 Terrain Shadow, 0/141c39450 CutOut Shadow, 5/141c39460 Cloth Shadow, 0x12/141c39470 Physics Shadow, 0x10/FUN_141c39480 Ghost Shadows, 0/141c394c0 Model Shadow, 2/141c394d0 Props Shadow — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:461-468
- Pass 8 reflections: 0/141c394e0 Model, 2/141c394f0 Prop, 1/FUN_141c39500 Terrain, 5/141c39530 Cloth, 0x0a/141c39540 Particle Reflection — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:469-474
- Pass 2 opaque (21): 1/141c39550 DAT_145075338 "Terrain", 4/141c39590 "Decals before Streets", 3/141c395a0 "Streets", 4/141c395b0 "Decals after Streets", 0x0f/141c395c0 DAT_145059280 "Debug", 0/141c395e0 "Models", 2/141c395f0 "Props", 5/141c39600 "Cloth", 0x19/141c39610 "Distance Cluster", 0x16/141c39620 DAT_1451e3ff8 "Underwater", 0x12/141c39630 "Physics", 0x10/141c39640 "Opaque Ghost Effects", 0x0b/141c39680 "Sky (after opaque)", 0/141c39690 "Transparent Models before Water", 0x0a/141c396a0 "Early Particles", 0x14/141c396b0 "Opaque Arrows (e.g. under-water)", 0x0c/141c396e0 "Copy Default" — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:475-492
- Pass 0x10/8/141c396f0 "Ocean water rendering" — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:493-494
- Pass 3 transparent (19): 9/141c39700 Render Inland Waters, 0/141c39710 Transparent Models, 2/141c39720 Transparent Props, 5/141c39730 Transparent Cloth, 0x12/141c39740 Transparent Physics, 0x0e/141c39750 Transparent Light Volumes, 0x0c/141c39760 Bind ReadOnly Depth, 8/141c39770 Render Water Effects, 0x15/141c39780 Transparent Environment, 0x0a/141c39790 Particles After Transparent, 0x0c/141c397a0 Unbind ReadOnly Depth, 0x10/141c397b0 Ghost Transparent, 0x14/141c397c0 Misc (Arrows etc.), 0x0f/141c397d0 Transparent Debug, 0x13/141c39800 BorderLine, 0x17/141c39810 Undiscovered, 0x0e/141c39820 Light Lens-Flares, 0x15/141c39830 "CloudLayer, Rain & Snow etc." — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:495-513
- Pass 1 post: 0x0c/141c39880 Post Effects, 0x11/141c39890 Phoenix, 0x0d/141c398a0 DAT_14507b7ac "ImGui", 0x0d/0x14004ee00 "ImGui" (stub), 0x0c/141c398b0 Post-GUI Post Effects, 0x18/141c398c0 Copy Depth After Transparent, 0x0e/141c398d0 Copy SSR Source Targets — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:514-521
- Contradiction: SESSION shows some registrations "(unnamed)/(no name string)" (pass 0x12 SSAO, 2/Terrain, 2/Debug, 2/Underwater, 1/ImGui first) — they use DAT_ pointers to strings rather than inline literals — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-SESSION.md:709-760
- Unused pass ids: 0x0c, 0x0f, 0x11, 0x13 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDER-MAP.md:543
- Pass callback thunk block 0x141c39320..0x141c398d0 maps pass → renderer method (see renderer section); terrain callbacks call FUN_141de4c10(r,layer,pass): reflection (3,7),(4,8); opaque (2,2),(0,0),(1,1); Z (2,6),(0,5),(1,5); shadow (6,4),(5,3) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:223-294; RD3D-RENDER-MAP.md:78-80

## Pass renderer (pass object) table +0x348
- Created with (passId, managerId): 0 (0xf8, 0x1451fb550, (0,0), in Create); 1 (0,? see contradiction) ; 2 (0xf8, 0x1451fb5f0, (2,0x25)); 3 (1/3 via 0x141c41ad0, (3,0x25)); 4..7 (0x168, ctor 0x141dad220, (i,0x14)); 8 (0x4f8, 0x1451fb690, (8,0x1b)); 9 (0xf8, 0x1451fbaa8, (9,0x1b)); 0x0a (0xf8, 0x1451fbcc8, (10,8)); 0x0b (0xf8, 0x1451fb730, (11,0x25)); 0x0d (0xf8, 0x1451fbd18, (13,0x14)); 0x0e (0xf8, 0x1451fb6e0, (14,14)); 0x10 (0xf8, 0x1451fbc28, (16,0x1b)); 0x12 (0xf8, 0x1451fb780, (18,0x25)) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:612-629, 1393-1697
- CONTRADICTION passes 1 and 3: RENDER-MAP says 0x168 bytes, ctor 0x141dad220 via 0x141c41ad0; BSim §B.5 decompile of 0x141c41ad0 shows case1 0xf8 vtable 0x1451fb640, case3 0xf8 vtable 0x1451fb5a0 and only cases 4..7 use 0x168/0x141dad220; SESSION lists 1→0x1451fb640, 3→0x1451fb5a0 (0xf8) and 4-7 "vtable 0x141dad220" (that is the ctor) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDER-MAP.md:615-617; RD3D-RENDERERS.md:1322-1337; RD3D-SESSION.md:771-789
- 0x141c41ad0 has cases for 12 (0x1451fbb88), 15 (0x1451fbc78), 17 (0x1451fbaf8): classes exist, never instantiated; switch ends at 0x12 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:1398-1406; RD3D-SESSION.md:789
- Pass class 4..7 vtable 0x1451fbbd8: only two installers (ctor 0x141dad22f in FUN_141dad220, dtor 0x141dad2a4 in FUN_141dad290); Init FUN_141dad300 (slot 1) writes this+0x08 passIndex, +0x0c param_3, +0xf8 = passIndex+1 (5..8), +0x160 cascade 0..3; slot 8 0x141dad210 = `8B 81 F8 00 00 00 C3` (mov eax,[rcx+0xf8]) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:1313-1396
- Pass slot-8 GetPassId returns arrayIndex+1 (0 for index 0) with immediates per vtable: 0x1451fb550→0, fb640→2, fb5f0→3, fb5a0→4, fbbd8→[+0xf8], fb690→9, fbaa8→10, fbcc8→11, fb730→12, fbb88→13, fbd18→14, fb6e0→15, fbc78→16, fbc28→17, fbaf8→18, fb780→19 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:1372-1392
- Pass class slots: 0 dtor; 1 Init(passIndex, flag); 2 0x141dab5a0 shared base; 3 86-byte boilerplate (MOV RAX,[0x1462d7748]); 4 RET 0 (0x14004ee00); 5,6 per-class; 7 0x141dad040 shared base; 8 GetPassId — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:1194-1205
- BindRenderTargets 0x141c38930(engine,passA,idxA,_,idxB): pushes passRenderer[0x12]->+0x18[idxB] into passRenderer[passA]->+0x188 vector; called with (0x12,2) and (8) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDER-MAP.md:634-637
- After creation CreatePassRenderers pushes pass objects into session contexts' +0x10 vectors: session[0] ← passes 0x0a,8,9,1; session[2] ← pass 2; session[3] ← 0x0e,0x12,0x10,3; session[4] ← 0x0d,0x0b; session[5] ← 4,5,6,7 — [INFERRED (from verbatim decompile offsets +0x348+8*id)] — src: Old docs/.../RD3D-RENDER-MAP.md:1701-1850

## Renderer table (26, +0x230) and base class
- CreateRenderer 0x141c3e920; base vtable 0x1451fbff8 (rd3d::CRendererBase); table id/size/vtable/ctor: 00 0x8e8 0x1451fcbe0 0x141d93480 CMiscRenderer; 01 0x1e0 0x1451fc358 0x141da4cb0 terrain; 02 0xe8 0x1451fc0f0 props; 03 0x68 0x1451fc400 streets; 04 0xa8 0x1451fcc90 decals; 05 0xe0 0x1451fd108 CClothRenderer; 06 0x20 0x1451fd2a0 empty; 07 0x38 0x1451fbd88 SSAO; 08 0xe8 0x1451fb800 water; 09 0x38 0x1451fc978 inland water; 0a 0x1a88 0x1451fcae8 0x141d95f80 CParticleRenderer; 0b 0x140 0x1451fbe50 sky; 0c 0x138 0x1451fc600 copy/post; 0d 0x30 0x1451fca20 ImGui; 0e 0x178 0x1451fc890 light/lens flare; 0f 0x150 0x1451fcd60 0x141d887f0 debug; 10 0x1c0 0x1451fce28 ghost; 11 0x440 0x1451fc4f0 0x141d99810 CPhoenixRenderer; 12 0x80 0x1451fc6d8 physics; 13 0xf8 0x1451fd1d8 borderline; 14 0x200 0x1451fc7c8 0x141d90530 arrows/misc; 15 0xa0 0x1451fd010 environment/cloud; 16 0xe8 0x1451fc290 underwater; 17 0x40b0 0x1451fc1a0 undiscovered; 18 0xc0 0x1451fbf50 SDSM; 19 0x50 0x1451fcef0 distance cluster — [PROVEN (old doc) sizes/vtables; roles INFERRED] — src: Old docs/.../RD3D-RENDER-MAP.md:570-597; RD3D-RENDERERS.md:151-178
- CONTRADICTION class names: RENDER-MAP table names renderer 0x0f CClothRenderer; RENDERERS proves 0x05 is CClothRenderer (UpdateClothSimVertexSB in FUN_141d87840, reached only from vtable 0x1451fd108 slot 9 thunk 141d866a0) and 0x0f is debug (constants_debug.fxh) — [PROVEN (old doc) correction] — src: Old docs/.../RD3D-RENDER-MAP.md:549-560, 587, 601-602; RD3D-RENDERERS.md:540-546, 1048-1052
- CPhoenixRenderer = renderer 0x11 vtable 0x1451fc4f0 proven by content (slot 2 loads constants_phoenix_gui.fxh, MAX_NUM_PHOENIX_SPRITE_CONSTANTS=0x80, MAX_SIMULTANEOUS_PHOENIX_SOFTMASKS=8; slot 13 writes ./Logs/PhoenixRendererDumps/PHOENIXDUMP; dtor 141d99bd0 operator delete(this,0x440)); 33 rd3d::CPhoenixRenderer::* strings at 0x1451fe5ad..0x1451ffe85 have no RIP-relative xref (method names unmappable) — [PROVEN (old doc) / NOT FOUND (names)] — src: Old docs/.../RD3D-RENDERERS.md:819-827; RD3D-RENDER-MAP.md:732
- Some renderers' factory cases set singletons: renderer 2 → DAT_1462bc688, 3 → DAT_1462bc660, 4 → DAT_1462bc6e0, 5 → DAT_1462bc6c8, 7 → DAT_1462bc630, 8 → DAT_1462bc658, 9 → DAT_1462bc650, 0xb → DAT_1462bc638, 0xc → DAT_1462bc690, 0xe → DAT_1462bc6a0, 0x10 → DAT_1462bc6c0, 0x12 → DAT_1462bc678, 0x13 → DAT_1462bc6d0, 0x15 → DAT_1462bc6b8, 0x16 → DAT_1462bc648, 0x17 → DAT_1462bc640, 0x18 → DAT_1462bc668, 0x19 → DAT_1462bc6d8 (case→global pairing from case order in verbatim CreateRenderer appendix; RENDERERS uses DAT_1462bc638 = sky scene, DAT_1462bc640 = undiscovered list, DAT_1462bc6a0 = lights, DAT_1462bc6d8 = distance-cluster scene) — [INFERRED (case-order reading of appendix)] — src: Old docs/.../RD3D-RENDER-MAP.md:2386-2960
- Renderer base layout: +0x00 vptr; +0x08/+0x10/+0x18 child vector (per-pass render contexts); +0x20 resource-owner sub-object. Base methods: AddChild 0x141da1a60 (vtable[0x90]() then push_back), RemoveChild 0x141da1ac0, child stage A 0x141da1a20 (child vtable[0x18]), B 0x141d89c30 ([0x20]), C 0x141d8cea0 ([0x28]), DeleteChild 0x141d84760 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:47-76
- Renderers are containers; each RegisterPass creates a per-pass child (renderer vtable[0x90] factory); pass callbacks run with the child as `this` (CMiscRenderer 0x8e8 but its child is 0x1338, callbacks write this+0x1278..0x12a0) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:71-76, 1035-1039
- Renderer vtable 21 slots (slot 21 = COL): 0 deleting dtor; 1 IsEnabled; 2 Init/load; 3 Shutdown; 4 essentials gate (0x14006b010 return 1); 5-7 empty (0x14004ee00); 8-13 EndFrame stages 1-6 (11 base child A, 12 base child B); 14 return 0 (0x140068c00); 15 reload; 16 AddChild; 17 RemoveChild; 18 CreateChild; 19 DeleteChild; 20 getter this+0x68/+0x78 — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDERERS.md:78-106
- CONTRADICTION (BSim §B.2 vs §1.2): slot 1 = "small engine-facing initialiser starting MOV RCX,[0x1462d7748]" vs IsEnabled; slot 4 at 0x14006b010 = "IsEnabled default true" (17 of 26) vs essentials gate; slot 13 = "execute the pass list (pass->vtable[0x28])" vs per-frame reset; slot 20 present only in 5 of 26 vtables (0x141d948f0 = LEA RAX,[RCX+0x70] for 0x00) vs getter in many; 0x14004ee00 body `C3 C2 00 00` is a ret, Ghidra symbol `_guard_check_icall` wrong; 0x140068c00 `xor eax,eax; ret` with wrong symbol `?Bytes@WriteBytesCount@AK@@` — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDERERS.md:1174-1192, 83-103
- Manager/renderer per-frame vtable calls used by engine: BeginFrame calls renderer slot 7 (+0x38) when slot 1 true (all empty) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDERERS.md:105-106
- Per-renderer enable bit n in engine+0x304, disable bit n+8 in +0x308: 00 bit7 (141d8bda0), 01 bit1, 02 0x0c, 03 2, 04 3, 05 8, 06/07/0c/0e/0f/13/14/15/18 always 1 (0x14006b010), 08 4, 09 5, 0a 6, 0b 9, 0d 0 (141d0b8f0), 10 7 (shares 141d8bda0), 11 0 (141d0b8f0), 12 0x0b, 16 0x0d, 17 0x0e, 19 0x11; bits 0xa,0xf,0x10,0x12+ unused — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:108-144
- GPU context vocabulary: ctx = *(*(TLS+0x1560)+0x28); vtable 0xa8 draw indexed (count,start,baseVertex,x); 0xb0 instanced; 0x98 draw (count,start); 0xa0; 0xc8 dispatch (gx,gy,gz); 0x140 copy; 0x148 sub-region copy; 0x150 indirect execute; 0x178 UAV clear (view,slot,-1,value); 0x180 clears; 0x190 UAV/SRV set; 0x210; target ->vtable[0x10] bind SRV/RTV (tex,slot,mip,0xff,flags), [0x50] set RT, [0x98] draw; constant block +0x48/+0x38/+0x40/+0x50 — D3D12 API names NOT asserted — [INFERRED / NOT FOUND (API names)] — src: Old docs/.../RD3D-RENDERERS.md:185-206, 1078
- Draw-list cursor: FUN_141cdd150(scene,pass) = batch count, FUN_141cdd240 select next, FUN_141cdd310 close, FUN_141cdd200 end — [INFERRED] — src: Old docs/.../RD3D-RENDERERS.md:208-211
- Child allocation sizes / child vtables per renderer: 00 0x1338/0x145206438; 01 ?/0x1451fa2e8; 02 0x80f8/0x145205638; 03 ?/0x1451fa428; 04 0x4040/0x1451ec960; 05 0x538/0x1451f08b0; 06 0x10/0x1451f09e8; 07 0x3e8/0x1451fa700; 08 0x1f0/0x1451f5368; 09 ?/0x145208be0; 0a 0x3100/0x145206640; 0b 0x10/0x1451fa738; 0c 0x198/0x145206370; 0d ?/0x145208e00; 0e 0x1268/0x145208c28; 0f 0x1a08/0x1451ec580; 10 0x128/0x145208cd8; 11 0xc00/0x145206608; 12 ?/0x145206338; 13 0x350/0x1451f0980; 14 0x1d38/0x145206ab0; 15 0x61b8/0x145209230; 16 0x2068/0x1451fa240; 17 0x2040/0x1451fa1d8; 18 0xb0/0x1451fa6c8; 19 ?/0x1451ebfb0. "?" sizes NOT FOUND (register-materialised) — [PROVEN (old doc) / NOT FOUND] — src: Old docs/.../RD3D-RENDERERS.md:151-181, 1074
- Child factory pattern: alloc 0x10, base vtable 0x1451fbef8, then child vtable, call child vtable[1] (0x06 0x141d84710 vs 0x0b 0x141da2ea0 differ only by vtable const) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:1299-1311
- Renderer-construction body FUN_141c3e920 installs per-renderer primary/secondary vtables at [0], [4], [5], [0xc], [0xd]: 0x1451f9c90/0x1451f9c60, 0x1451fc0c0/0x1451fc0a0, 0x1451fc4d0, 0x1451f9bb0/0x1451f9b80, 0x1451fcfb8/0x1451fcf98, 0x1451f9d70/0x1451f9d40, 0x1451fd0d8/0x1451fd0b8, 0x1451fbd68, 0x1451fb7e0, 0x1451fc958, 0x1451fc788, 0x1451fc938, 0x1451fc870, 0x1451fce08 (+FUN_1443d612c 0x10x0x19 with FUN_141e060f0/FUN_141d8be50), 0x1451f94c8/0x1451f9498, 0x1451fc6a8, 0x1451fd1b8 + 0x1451f96b0 + [0xc]=0x1451f9810, 0x1451fcff0, 0x1451fc248, 0x1451fc270, 0x1451fbf30, 0x1451fced0; base vtable 0x145053578; reads _UNK_14550fb48 — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RENDER-MAP.md:2413

## Per-renderer details (non terrain/water)
- CMiscRenderer (0x00): name from allocation tag "rd3d::CMiscRenderer::UpdateDecalOutlines" in FUN_141d92a40 (0x141d92a40..0x141d9347d, ref 0x141d92cd5); slots 0 141d93670, 1 141d8bda0, 2 141d93740, 3 141d93c90, 4 141d93f50, 8 141d94110, 10 141d94490, 11 141d944d0, 12 141d946b0, 13 141d93f90, 18 141d947b0, 20 141d948f0 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:304-326
- CMiscRenderer Init: FUN_1400c9920(DAT_1462bc210,7,-1) 7-target group at +0x60; format/size table {4,5,8,8,0x800,0x140,0x100,0x10,0x400,0x600,0x10,0x82,0x20,0x80,0x40,0x80,0x80,0x80} → FUN_141e0a460; damage texture `data/graphics/effects/damage/damage_interior_diff.psd` via FUN_141ebca50(DAT_1462bc750,…); define MODEL_CULLER_THREAD_GROUPS_X=0x200 and `data/shaders/fx/model_culler.fx` compute PSO → +0x8b8 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:327-345
- FUN_141d92a40 (UpdateDecalOutlines) is reached from renderer 0x14 slot 9 (141d91cd0), not renderer 0's slots — shared decal-outline update; owner unresolved — [NOT FOUND] — src: Old docs/.../RD3D-RENDERERS.md:900, 1081
- Model pass child fields: +0x1278 draw mode, +0x1280 transparent stage, +0x1288 split flag (device type 1/2 && !(engine+0xe4&0x40)), +0x1290/+0x1298/+0x12a0 per-view CB (DAT_1462bc6b0+0x564+view*4). Modes/masks: CutOut Z 141ed5410 mode (e+0x310>>1)&1 mask 0x40; Model Z 141ed5e10 mode5 0x100; CutOut Shadow 141ed55c0 mode2 0x80; Model Shadow 141ed5290 mode4 cascade-indexed (i=(DAT_1462bc718+0x550-+0x548)/0x30-1, view cascade == i+4, 0x48-byte entries at +0x1320 → FUN_141f1e400); Model Reflection 141ed5910 mode1 0x10; Model SSR Z 141ed6170 mode3 0x400; Model SSR 141ed5fd0 mode2 0x200; Models 141ed5760 mode (e+0x310>>5)&1?6:0 mask1; Transparent before Water 141ed5ab0 +0x1280=1 mask4; Transparent Models 141ed5c60 mask 8 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:357-384
- Model dispatcher FUN_141f1dff0(scene,categoryMask,viewMask,child,drawFn=LAB_141ed6ba0): walks scene+0x30..+0x38 0x14-stride table, matches (entry+4 & mask) && entry+8==view, then map at scene+0x48 calls drawFn(child,node+8,node+4,view); prop counterpart FUN_141f1ffb0 (draw FUN_141f08440) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:386-389, 473-484, 1062-1066
- Props renderer 0x02: Init loads `data/shaders/include/constants_prop.fxh` + `data/shaders/fx/prop_culler.fx`, define PROP_CULLER_THREAD_GROUPS_X; slots 0 141da04c0, 1 141d82980, 2 141da0540, 3 141da0750, 4 141da08d0, 8 141da0910, 10 141da0ad0, 11 141e083f0, 13 141da0b10, 15 141da0c80, 18 141da0cb0, 20 14020bc40; masks Z 8, reflection 0x20, opaque 2, transparent 4 then 0x10; Props Shadow 141f07920 cascade-indexed (this+0x8090, FUN_141f087a0, 0xb-qword entries at +0x80e0 → FUN_141f20550) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:455-484
- "Dynamic vegetation generation" pass is the empty stub 0x14004ee00; vegetation stream produced by prop culler — [PROVEN (stub) / INFERRED (producer)] — src: Old docs/.../RD3D-RENDERERS.md:486-488, 1043-1047
- Streets 0x03: Init `data/shaders/fx/street.fx` → +0x28; slot 12 141da44c0 fade = (limit - node+0x54)/node+0x58 for material modes 2/3/5 into node+0x60; 141dcb800(this,mode 1=Z/2=opaque) collects 6 buckets (+0x48..+0xc0, ids 0,1,3,4,6,5); 141dcbe40 submit with LOD fades clamp((DAT_14550dd90-dist)/DAT_14550dce0) and clamp((DAT_14550dde8-dist)/DAT_14550dd78); draw ctx vtable[0xa8](6*countA,6*countB,ibSize/stride,0) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:490-520
- Decals 0x04: Init `data/shaders/include/constants_decal.fxh`; passes 141ccdf00/141ccdd80/141ccde40 → FUN_141cf1f60(manager,slot 8/1/2,viewMask,this); Z also slot 0x10 when +0x310 bit15 clear — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:522-538
- Cloth 0x05: Init `data/shaders/include/constants_cloth.fxh`; slot 8 141d863b0 sim step; slot 9 → 141d87840 UpdateClothSimVertexSB; slot 10 → 141d86740; passes via FUN_141cefe50(ctx,mode,…): shadow (2,0x10), reflection 8, opaque 1, transparent 4 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:540-562
- SSAO 0x07: Init `data/shaders/include/constants_ssao.fxh`; pass 141dc28d0 gated by DAT_1462bc5e8+0x124 (SSAO enabled) and (~(+0x308>>0x10) & +0x306 & 1); 6 compute groups via FUN_141dc4680 dispatch ((w+15)>>4,(h+15)>>4,1); 16 depth slices — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:577-610
- Particles 0x0a: Init `data/shaders/include/constants_particle.fxh`; one method 141edfa10(this,phase) phase 0 reflection, 1 wave, 2 early, 3 after transparent; draw lists DAT_1462bc6a8+0x90/0xc0/0xf0/0x120; enable bytes this+0x10,+0x30,+0x98,+0x10a8,+0x30b8; phase 3 binds +0x90 refraction target; batches FUN_141ee0090, 1-entry cache at +0x30d8/+0x30e0/+0x30e4 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:666-687
- Sky 0x0b: Init `data/shaders/include/constants_scattering.fxh` + `data/shaders/fx/sky.fx`; slot 11 141da2760 sky draw; pass 141dc2670 requires FUN_141d894b0(DAT_1462bc638)!=4 and sky scene DAT_1462bc638+0x28; wireframe repeat when DAT_1462bc7d0+0x4d60+0x4cf9 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:689-708
- Copy/post 0x0c: Init `data/shaders/include/constants_posteffect.fxh` + `data/shaders/fx/copy.fx`, vertex format P3f_T2f, PostEffectQuadVB; slot 15 builds post-effect mask +0xf8 from DAT_1462bc5e8+0x184..0x189 (bits 2,4,8,0x20,0x4000); Copy Default 141ee68f0; Bind/Unbind RO depth 141ee6af0/141d9ee30; Post Effects 141ee6030 (HDR bind slot 9, FUN_141ee7980(this,1), FUN_141ee53d0, upscale path); Post-GUI 141ee66a0 (FUN_141ee5680, FUN_141ee7980(this,DAT_1462bc7d0+0x4d60+0x4688)) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:710-735
- ImGui 0x0d: `data/shaders/include/constants_gui.fxh`; 141e3d590 FUN_141c8b740/7f0, ctx vtable[0x68], FUN_141e3d650 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:737-751
- Lights 0x0e: Init `data\shaders\fx\light.fx` + `data/graphics/effects/lens/lensflare.psd`, defines NUM_LIGHT_CONSTANTS, CONSTANTS_PER_POINT_LIGHT(_LENSFLARE), CONSTANTS_PER_SPOT_LIGHT, CONSTANTS_PER_QUAD_LIGHT, CONSTANTS_PER_PROJECTOR_LIGHT; Light Volumes 141e49170 (kinds 3 point, 0 spot, 1 quad, 2 projector, cap 0x55 lights, flares kind 2 sub 3); Lens-Flares 141e496a0 (skip when +0x310 & 0x20000020); Copy SSR Source 141e4aa90 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:753-776
- Debug 0x0f: `data/shaders/include/constants_debug.fxh`; 141ccc3e0 / 141ccc760 / 141ccd200 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:778-798
- Ghost 0x10: `data/shaders/include/constants_ghost.fxh`; 141e3b250(this,cat): shadows 0xe,3,0x13; opaque 0xd,2; transparent 141e3b140 over 19 ids {0xf,6,0,1,7,5,8,9,10,0xc,0xb,0x10,0x11,0x12,0x14,0x16,0x15,0x17,0x18} (text says "18 categories" in one place and "19 category ids" in another) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:800-817, 281
- Phoenix 0x11: 15 secondary vtables at param_1[0x1d+7k] (0x1451f9760 … 0x1451fa050); slot 13 141d9a150 drains command list +0xc8..+0xd0 into 15 vectors, PHOENIXDUMP via FUN_1400797b0(L"./Logs/PhoenixRendererDumps", L"PHOENIXDUMP"); pass 141ee0ae0 switch over command ids 0..0x19 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:838-853
- Physics 0x12: slot 2 thunk_FUN_14f97fa80 unresolved (Init contents NOT FOUND); 141ee2ff0(this, 2 shadow/1 opaque/8 transparent) — [NOT FOUND / PROVEN] — src: Old docs/.../RD3D-RENDERERS.md:855-871, 1075
- Borderline 0x13: `data/shaders/fx/borderline.fx`, MAX_INTERSECTING_CIRCLES, NUM_INTERSECTION_AREA_CONSTANTS, CONSTANTS_PER_INTERSECTION_AREA; pass 141c74a10 skipped with explicit pass — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:873-890
- Arrows/misc 0x14: `data/shaders/fx/misc_arrow.fx` + `data/shaders/fx/misc.fx`; PointArrowIB, TerrainLineVB/IB, BuildGridVB, BuildGridStagingTex; defines NUM_GRID_HIGHLIGHT_CONSTANTS, NUM_WIRELINE_VERTEX_CONSTANTS, CONSTANTS_PER_BUILD_GRID, MAX_BUILD_GRID_CONSTANTS, CONSTANTS_PER_BUILD_GRID_STYLE, NUM_BUILD_GRID_STYLE_CONSTANTS, TERRAIN_LINE_SUBDIVISION_LENGTH; arrows DAT_1462bc698+0xd0 0x1000-byte CB; build grid draw vtable[0xa8](0xc0,0,0x31,…) — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:892-913
- Environment 0x15: `data/shaders/fx/environment.fx`; SNOW/RAIN/DEBRIS_CELL_SIZE/EXTENDS, NUM_FOG_CONSTANTS, NUM_SCATTERING_VOLUME_CONSTANTS, CONSTANTS_PER_FOG_INSTANCE, CONSTANTS_PER_SCATTERING_VOLUME, POLLUTION_MAP_RESOLUTION, DOWNSAMPLE_FACTOR, RT_DOWNSAMPLED_NORMALS, RT_DOWNSAMPLED_DEPTH, RT_SCATTERING_VOLUME; slot 12 parity flip +0x58; Transparent Environment 141e32790; CloudLayer thunk: 141e33860 scattering volume (vtable[0x98](1000,0)), 141e33e60 cloud/rain (4, 48000), 141e34290 debris (0x40), 141e34820 fog (4) — [PROVEN (old doc) calls; roles INFERRED] — src: Old docs/.../RD3D-RENDERERS.md:915-936
- Underwater 0x16: `data/shaders/fx/underwater.fx`, NUM_UNDERWATER_NODE_CONSTANTS, UNDERWATER_CHUNK_SIZE, UNDERWATER_MIN_HEIGHT, UNDERWATER_MAX_HEIGHT; pass 141def770 → FUN_141df0010 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:938-952
- Undiscovered 0x17: `data/shaders/fx/undiscovered.fx` + `undiscovered_blur.fx`, NUM_UNDISCOVERED_NODE_CONSTANTS, NUM_UNDISCOVERED_BLUR_CHUNK_CONSTANTS, UNDISCOVERED_CHUNK_SIZE; pass 141df23b0 over DAT_1462bc640+0x4058..+0x4060, 0x2020-byte CB, flush every 0x200 entries via vtable[0xb0] — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:954-970
- SDSM 0x18: `data/shaders/fx/shadow.fx`, Z_REDUCTION_THREADGROUP_DIM/SIZE, Z_REDUCTION_TILE_SIZE, SHADOW_MAP_CASCADE_COUNT, SDSM_LIGHTSPACE_ARRAY_SIZE, NUM_GRID_HIGHLIGHT_CONSTANTS; pass 141dc1350 requires shadow manager DAT_1462bc718 vtable[1] and shadow+0x204==4; 5 dispatches (i 0/2/4 = 1×1×1, else ((w+127)>>7,(h+127)>>7,1)); depth-bias from DAT_14550e138, DAT_14550d7c8, DAT_14550d600, DAT_14550d7fc; Copy Depth After Transparent 141dc1d30 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:972-1013
- Distance cluster 0x19: `data/shaders/fx/distance_cluster.fx`, DCLUSTER_ATLAS_WIDTH/HEIGHT/PARTITION_SIZE; pass 141cd48a0 requires DAT_1462bc6d8+0x30, binds DAT_1462bc788+0x170/+0x90/+0x98 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDERERS.md:1015-1029
- All shader Init calls go through FUN_141e9b9b0(DAT_1462bc728, outSlot, path, defines, …, ownerTag, 0); defines via FUN_141e08cc0 — [INFERRED] — src: Old docs/.../RD3D-RENDERERS.md:340-342, 411-413
- Pass-callback thunk block disassembled over 141c39300..141c39900 — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RENDERERS.md:31
- Damage/model renderer Init: after building 0xb vectors at this+0x100 calls FUN_141d94b90(this, this+0xa8); ends with FUN_141d94d10(this, 0) after the model_culler compute PSO — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RENDERERS.md:336
- Model pass tail releases bound targets via FUN_141d95500(this+0x1270) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RENDERERS.md:383
- Transparent Light Volumes 141e49170 draws each light with FUN_141e49bc0(this, kind, sub, index): kind 3 point, 0 spot, 1 quad, 2 projector; capped at 0x55 lights; lens-flare list at +0x110 with kind 2, sub 3 — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RENDERERS.md:768
- Phoenix renderer ctor installs 15 secondary vtables at param_1[0x1d+7*k]: 0x1451f9760, 0x1451f97b8, 0x1451f9970, 0x1451f99c8, 0x1451f98c0, 0x1451f9918, 0x1451f9ad0, 0x1451f9b28, 0x1451f9a20, 0x1451f9a78, 0x1451f9ef0, 0x1451f9f48, 0x1451f9e40, 0x1451f9e98, 0x1451fa050 (multiple inheritance, 15 interfaces) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RENDERERS.md:839
- Phoenix pass 141ee0ae0 case 0x19 calls FUN_141ee2260(this, node+2) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RENDERERS.md:853
- Physics dispatcher 141ee2ff0 calls FUN_141ee3140(this, node+8, node+4, mode) per matching node — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RENDERERS.md:871
- BorderLine pass 141c74a10: FUN_141c74c80(this, scene), per segment FUN_141c754e0(this, scene, vb, count, seg+8, ...), then FUN_141c75270(this, scene) — LEAD (old doc, unconfirmed) — src: Old docs/anno1800/archive/superseded-2026-11-27/reference/testings/RD3D-RENDERERS.md:889

## BSim negative results
- No unnamed renderer/pass class can be named via BSim (corpus 6,701 functions / 19,268 records, medium_64; best external match 0.577, zero ≥0.70); 0x04↔0x05 0.970/0.950 refuted by different struct offsets (0x141d89c70 vs 0x141d86290); similarity 1.000 = same template, not same class — [NOT FOUND] — src: Old docs/.../RD3D-RENDERERS.md:1126-1311, 1411-1446

## Manager table (40, +0xf0)
- id/size/ctor-or-vtable: 00 0xb8 0x141e52e50 vt 0x1451f4990; 01 0x6e2d8 0x141eb06c0; 02 0xf8 0x141d2c000; 03 0x4d0 0x141ebaf30 vt 0x1451f4ca8 (CTextureManager); 04 0x290 0x141e97670 vt 0x1451f4648; 05 0xc0 0x141e7a360 vt 0x1451f4730; 06 0x360 0x141e663e0 vt 0x1451f48e8; 07 0x30 vt 0x145207358 (CSessionManager); 08 0x2f0 0x141e77c20; 09 0x4e38 0x141e957a0; 0a 0xae0 vt 0x145208698; 0b 0x60 vt 0x1452076a0; 0c 0x118 0x141e7f150; 0d 0x120 0x141e7d1f0; 0e 0x83c0 0x141e8e870; 0f 0x148 0x141e504a0; 10 0x1e8 0x141e52010; 11 0x210 0x141e69390; 12 0x78 vt 0x1452080b8; 13 0x4600 0x141e53930; 14 0x8c8 0x141e9da70; 15 0x80 vt 0x145208750; 16 0x38 vt 0x145206ea8; 17 0x400 0x141e873e0; 18 0x68 vt 0x145206f40; 19 0x248 0x141eb7040; 1a 0x10 vt 0x145206c48; 1b 0x4688 0x141ec2320; 1c 0xe8 vt 0x145207eb0; 1d 0xb8 vt 0x145206d78; 1e 0xd0 0x141e4cef0; 1f 0x48 vt 0x145207738; 20 0x210 0x141e73650; 21 0x1e8 vt 0x145206678; 22 0x48 vt 0x145206730; 23 0x228 0x141e70160; 24 0x88 vt 0x1452081e8; 25 0x360 0x141e83f50; 26 0x188 0x141e75b40 vt 0x1451f4830; 27 0x228 0x141e76ab0. Base vtable 0x145207908. Overrides (variant 0/1) for 0,2,3,4,5,6,0x26 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:641-688
- Manager singletons set in CreateManager: 3 → DAT_1462bc610 (variant B 0x141d1d0b0), 4 → DAT_1462bc628, 6 → DAT_1462bc620, 7 → DAT_1462bc740, 0xa → DAT_1462bc808, 0xb → DAT_1462bc770, 0x12 → DAT_1462bc7b8, 0x15 → DAT_1462bc828, 0x16 → DAT_1462bc730, 0x18 → DAT_1462bc720, 0x1a → DAT_1462bc760, 0x1c → DAT_1462bc7b0, 0x1d → DAT_1462bc710, 0x1f → DAT_1462bc7a0, 0x21 → DAT_1462bc700, 0x22 → DAT_1462bc6f8, 0x24 → DAT_1462bc7d8 — [PROVEN (old doc verbatim appendix)] — src: Old docs/.../RD3D-RENDER-MAP.md:1858-2300, 3786-3938
- Manager virtual interface: +0x08 IsReady; +0x10 EssentialsLoaded (Create check); +0x18 PostInitReady; +0x28 EssentialsLoaded; +0x30 second stage; +0x38 Init (contradiction: Create calls +0x78 as Init); +0x40/+0x48 BeginFrame (contradiction: EndFrame calls +0x40); +0x50/+0x60/+0x68/+0x70 EndFrame stages; +0x78/+0x80 change-notification flags (ApplySettings; also +0x88) — [LEAD (old doc, unconfirmed)] — src: Old docs/.../RD3D-RENDER-MAP.md:690-705, 210
- Manager id → MT_* material type mapping unproven; MT_* string order is not enum proof — [NOT FOUND] — src: Old docs/.../RD3D-RENDER-MAP.md:734
- DX12 vs DX11 engine variant: variant 0 builds 0x300 device 0x141d1fa40 vt 0x1451f5210, variant 1 builds 0x330 device 0x141d37730 vt 0x1451f3b70; which is DX12 not named by logged string (SESSION calls 0x1451f3b70 CDevice3D12) — [NOT FOUND / contradiction] — src: Old docs/.../RD3D-RENDER-MAP.md:735; RD3D-SESSION.md:35
- CRenderEngine vtable slot 3 = CFG placeholder, slot 4 = shared trivial stub (`AK::WriteBytesCount::Bytes`); no callers — [NOT FOUND] — src: Old docs/.../RD3D-RENDER-MAP.md:739

## CEngineSettings / ApplySettings
- CEngineSettings ctor defaults: +0x4c..+0x80 = 0x7fffffff (unset), +0x84 = -1, +0x88 = 100, +0x8c = 1.0f, FUN_141c720f0(+0x90), later block of floats/ints (e.g. +0xf8=0x800, +0xfc=0x100, +0x100=32.0f, +0x108/+0x10c=0x600, +0x110=6, +0x190=160000 …); vector at +0x198 of 0x58-byte quality-level records resized to 5; quality block derived bits at +0x180 (from +0x5c: 0→2,1→1,2→0, dirty 0x40), +0x184..+0x189 bools from +0x6c!=0 (dirty 0x200); +0x1b0 dirty mask, +0x1b4 applied flag — [PROVEN (old doc) code; values are exe immediates — must be read at run time, not copied] — src: Old docs/.../RD3D-RENDER-MAP.md:817-954
- ReadXml 0x141c352e0 reads up to min(5, vector count) `QualityLevel%d` nodes under `EngineSettings/ViewDistance` into 0x58-byte records via FUN_141c72190 / FUN_141cf6a00 — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:964-1079
- SetQualityBlock 0x141c35770: clamps 13 ints with caps from DAT_1451e3780[i] (index 5 capped by device mode count (DAT_1462bc5e0+0x48-+0x40)/0x30-1 max 3) then explicit caps (2,3,4,2,2,3,1,2,1,1,4,4,5); dirty bits 0x80 (+0x60), 0x100 (+0x68), 0x400 (+0x70), 0x800 (+0x74), 0x8000 (+0x7c); writes +0x40..+0x7c — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:1193-1368
- ApplySettings 0x141c42600(engine, settings16, flags): SetQualityBlock; dirty 0x80 → device vtable+0xd8(settings+0x60); 0x400 → device vtable+0xe0(settings+0x70!=0) (vsync); flags&1 → OR of managers +0x78,+0x80, renderers +0x70, managers +0x88, renderers +0x78 → if bit1 or DAT_1462bc728+0x180 set DAT_1462bc728+0x1f8=1; flags&2 → device reset thunk_FUN_14f92e160 with size from settings+0x40/+0x48 or DAT_1462bc5e0[3] — [PROVEN (old doc)] — src: Old docs/.../RD3D-RENDER-MAP.md:3665-3777; RD3D-SESSION.md:958


## 3.M Device layer: CDevice3D / CDevice3D12 / CDevice3D11 (merged from former device map)


Device, swapchain, command, descriptor and format layer of the Anno 1800 renderer (Anno1800.exe). Entries migrated from Old docs are leads until confirmed in the exe and game data (AGENTS.md 2-3).


## Source files (log literals)
- Device3D12.cpp→CDevice3D12; Device3D11.cpp→CDevice3D11; Common/Device3D/Device3D.cpp→CDevice3D; Common/Utilities/Window/OutputWindow.cpp→COutputWindow; DirectX12/Command/{CommandTypes12,CommandQueue12,CommandList12,CommandAllocatorPool12,Fence12,BreadcrumbBuffer12,CommandContext12}.cpp; Manager/CommandManager12.cpp; Resources/{DescriptorHeap12.cpp,CPUDescriptorPool12.inl,TransientGPUDescriptorPool12.inl,FrameBuffer12.cpp,Texture12.cpp,ResourceTypes12.cpp (BufferResource12),DynamicResourcePool12.cpp,StaticResourcePool12.cpp} — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:21-42

## Singletons
- `DAT_1462bc600` = active device singleton: `+0x1f8` ID3D12Device*, `+0x208` main queue, `+0x258` swapchain, `+0x318/+0x31c` MSAA count/quality — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:44-45; Old docs/T/RD3D-PASSBIND.md:604-607
- `DAT_1462d7758` = settings (CConfig-like): `vtable[1]()` → HWND, `+0x64` width, `+0x68` height, `+0x6c` flags, `+0x70` present sync interval, `+0x4c+4*i` 13 int settings — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:46-48
- `DAT_1462bc5e8` / `DAT_1462bc5f0` / `DAT_1462bc608` = other singletons (frame/statistics/command manager); Present reads sync interval from `DAT_1462bc5e8+0x70` — [INFERRED] — src: Old docs/T/RD3D-DEVICE12.md:48-49,292

## CDevice3D12 (vftable `0x1451f3b70`, size 0x330)
- slot0 deleting dtor thunk `0x141d445b0` (delete 0x330); `Create` `0x141d44780` (class-descriptor slot 1, no direct CALL xref); dtor body `0x141d44d10` (slot 2: releases +0x78, swapchain, queue, `ID3D12DebugDevice1::ReportLiveDeviceObjects(7)`, device, adapter3 +0xb8, factory +0xb0, `agsDeInitialize`) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:59-61
- slot3 `0x141d44e30` present-settings-changed (GetDesc1 compare; 1 unchanged/3 changed/2 no swapchain); slot4 `Reset` `0x141d44ef0`; slot6 Present `0x141d453d0`; slot7 `0x141d45480` on-present-failed (calls CDevice3D::OnPresentFailed, sets bit0 of +0xa8); slot8 `0x141d454a0` memory-info dump; slot11 `0x141d45790` back-buffer size (+0x210/+0x214); slot13 `0x141d457b0` capture-tool id; slot16 `0x141d458d0` feature check (`0xa0ff < featureLevel(+0x200)`); slot17 `CreateFrameBuffers` `0x141d45900`; slot18 `0x141d45b10` release framebuffers; slot25 `0x141d45b60` msaa active (`+0x318>=2 || +0x31c!=0`); slot26 `0x141d45b80` enumerate MSAA; slot27 `0x141d45d10` select MSAA; slot29 `0x141d45d70` adapter info; slot30 `0x141d45e00` set debug name — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:62-76
- `CreateDevice` `0x141d45e50`; `SetupSwapChain` `0x141d461d0`; video-memory query `0x141d46580` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:77-79
- Capture-tool probe: WinPixCaptureExperiment.dll→1, renderdoc.dll→2, AGS RadeonDeveloperPanel.exe→3, Nvda.Graphics.Interception.dll/nvperfapi64.dll→4, shimd3d12_64.dll→5, else -1 — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:68
- Create flow: copy cfg[0..6] to +0x08..+0x38 (format +0x10, depth fmt +0x14, w +0x18, h +0x1c, Hz +0x20, adapter idx +0x38); enumerate display modes `0x141d08aa0`; if `+0x3d` → agsInitialize `0x141df2720`; `CreateDXGIFactory1(IID_IDXGIFactory2)` via `DAT_144ec9ff8` (fail 0x4b1); CreateDevice (fail 0x4b5); CreateCommandQueue DIRECT (fail 0x4bb); vtable[26]; SetupSwapChain (fail 0x4b7); QueryVideoMemoryInfo; `CheckFeatureSupport(ARCHITECTURE, 0x3c)` → bit0 of +0x320 from `(a.word@+8 >> 1)&1` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:173-200
- CreateDevice: only feature level `0xC000` (12_0); `D3D12CreateDevice` has exactly two call sites `0x141d45ecf` and `0x141d07a39`, both 0xC000; GetDesc1 into +0xc0 (0x130 B); QI IDXGIAdapter3 into +0xb8 — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:202-222
- SetupSwapChain DESC1 at +0x210: Width=+0x18, Height=+0x1c, Format=`(&DAT_1451f5920)[*(int*)(this+0x10)]`, Stereo 0, SampleDesc {1,0}, BufferUsage 0x20, BufferCount 2, Scaling STRETCH 0, SwapEffect FLIP_DISCARD 4, AlphaMode IGNORE 3, Flags ALLOW_MODE_SWITCH 2; FULLSCREEN_DESC at +0x240: Refresh {+0x20,1}, scanline 0, scaling 0, Windowed = `(settingsFlags & 0x10002) != 0x10002`; `CreateSwapChainForHwnd` (factory +0x78) with pDevice = queue +0x208, out +0x258; `MakeWindowAssociation(hwnd,7)` (+0x40); `+0x260 = settings[0xe]` frame latency; `+0x324 = 0` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:224-256
- Reset: `CDevice3D::Reset`; annotation `+0x80` vtable[0x30]; release FBs; SetupSwapChain; `ResizeBuffers(2,w,h,fmt,0)` (+0x68); CreateFrameBuffers; annotation vtable[0x28] — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:258-271
- CreateFrameBuffers: 2 × `CFrameBuffer12` (0x38 B) at +0x2a8 + i*0x38, `fb->vtable[1](fb,i)` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:273-282
- Present: `frame = (+0x74 + 1) % +0x70`; toggles +0x328/+0x324 parity; `swapchain->Present(DAT_1462bc5e8+0x70, 0)` (+0x40); on hr<0 vtable[7]; then QueryVideoMemoryInfo LOCAL→+0x268, NON_LOCAL→+0x288 (adapter3 +0x70) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:284-300
- Layout: +0x40..0x50 MSAA mode vector (0x30 entries); +0x58..0x68 display modes; +0x78 engine object; +0x88..0xa0 wstring adapter description; +0xb0 IDXGIFactory2*; +0xb8 IDXGIAdapter3*; +0xc0 DXGI_ADAPTER_DESC1; +0x1f8 device; +0x200 feature level; +0x208 queue; +0x210 DESC1; +0x240 FS desc; +0x258 swapchain; +0x260 frame latency; +0x268/+0x288 mem info; +0x2a8/+0x2e0 FB; +0x318/+0x31c sample count/quality; +0x320 caps; +0x324 present index; +0x328 parity — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:614-644

## CDevice3D11 (vftable `0x1451f5210`, size 0x300)
- dtor thunk `0x141d1fcd0` (vtables `0x1451f5210`→`0x1451ec688`); `Create` `0x141d1fea0` (`CreateDXGIFactory`, `D3D11CreateDevice(...,0xb000)`, requires >= 0xB000; `0x141d20581`); dtor body `0x141d20f40`; slot3 `0x141d211b0`; `Reset` `0x141d21240` (ResizeBuffers(2,..), ClearState); slot5 `0x141d21890` fence wait + deferred release; slot6 Present `0x141d21980`; slot7 `0x141d21a10` thunk to `0x141cd1130`; slot8 `0x141d21a20` info dump ("DirectX11\n"); slot11 `0x141d21a60`; slot13 `0x141d21a80` capture id (shimd3d64.dll→5); slot16 `0x141d21b10`; slot17/18 `0x141d21b40`/`0x141d21b50`; slot25 `0x141d22040`; slot26 `0x141d22060` (device vtable +0xf0); slot27 `0x141d22230`; slot29 `0x141d22290`; slot30 `0x141d22320`; `GetAdapter` `0x141d22370`; `SetupSwapChain` `0x141d22760` (DXGI_SWAP_CHAIN_DESC, SwapEffect DISCARD 0, optional SetFullscreenState) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:81-105,512,530-547
- D3D11 SetupSwapChain never writes SampleDesc (+0x27c/+0x280), stays 0 from zeroed object — [NOT FOUND] — src: Old docs/T/RD3D-DEVICE12.md:746-751
- Layout: +0x70 back-buffer count, +0x80 annotation object, +0xa8 factory, +0xb0 device, +0xb8 context, +0x120 feature level, +0x128 adapter, +0x130 ADAPTER_DESC, +0x260..0x2a3 swap desc, +0x2a8 swapchain, +0x2b0 embedded ctx, +0x2e8 ID3DUserDefinedAnnotation*, +0x2f0/+0x2f4 sample count/quality, +0x2f8 caps — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:646-667

## CDevice3D base (vftable `0x1451ec6a0`)
- ctor body `0x141cce880` (`+0x1c = 0x7f7fffff`, `+0x20 = 0xff01`, `+0x28 = 0x4000`); `Reset` `0x141cd0f40` (copies settings +0x64/+0x68 to this+0x18/+0x1c); `OnPresentFailed` `0x141cd1130` (message box "DirectX Error", abort); settings dump `0x141cd13c0`; begin/marker/end event `0x141cd1540`/`0x141cd1590`/`0x141cd15b0` (annotation from `DAT_1462bc750->vtable[0xb0]`); mip dimension helper `0x141cd1600` (format switch → size, size>>1, size-1, /3, /5, /6, /7, >>3, /9, /10); mode list clear/count/insert `0x141cd1730`/`0x141cd17b0`/`0x141cd17e0` (0x30-byte entries sorted by +0x28); colour pack helpers `0x141d21ee0` (RGBA→AARRGGBB), `0x141d21f60` (unpack), `0x141d21fd0` (→R10G10B10A2) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:107-125
- Base vtable has no Present slot; Present is per-API slot 6 — [NOT PRESENT] — src: Old docs/T/RD3D-DEVICE12.md:742-744

## DXGI / adapter / window
- adapter by index `0x141d07680`; D3D12-usable check `0x141d07980` (LoadLibraryA d3d12.dll, reject `Flags & 2` software); `rd3d::CGPUInfo::DetermineFastestAdapter` `0x141d07b10` (D3D11 device + 4-pass GPU benchmark); display modes `0x141d08aa0` (EnumOutputs(0), GetDisplayModeList(fmt,1)); adapter list builder `0x141d08d20` (not decompiled — NOT FOUND); `rd3d::COutputWindow::Create` `0x141d0d6b0` (styles 0xcf0000 / 0xca0000 / 0x80080000) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:127-135,759-762
- CreateDXGIFactory/1 called through engine-patched RVA slots `DAT_144ec9ff0`=0x05e5280c, `DAT_144ec9ff8`=0x05e527f6 in `.xtext`; identified by signature+IID only — [INFERRED] — src: Old docs/T/RD3D-DEVICE12.md:693-697,753-757

## Command objects
- `CFence12::Create` `0x141d44390` (CreateFence +0x120; last=initial, next=+1); `CCommandQueue12::Create` `0x141d43e70` (type 0 reuses device+0x208; else type table `0x1451f3c88`: 0→DIRECT, 1→COMPUTE(2), 2→COPY(3)); `CCommandList12::Create` `0x141d43980` (type table `0x1451f3fa0`={0,1,2,3}; QI GraphicsCommandList2); `CCommandAllocatorPool12::GetNewCommandAllocator` `0x141d38570`; `CCommandManager12::PreCreate` `0x141d55a80` (3 queues, 4×20 allocator pools, residency manager); `CCommandManager12::Create` `0x141d55e00` (fences +0x558 type 2, +0x590 type 0; command signature ByteStride 0x14, 1 DRAW arg, out +0x5d8); execute `0x141d56a60` (Close +0x48 → ExecuteCommandLists +0x50 → Signal +0x70 → Reset +0x50; variant SetDescriptorHeaps(2) +0xe0) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:137-147,302-377

## Descriptors / resources
- `CDescriptorHeap12::Create` `0x141d5f960` (type/flags/num from engine desc `{?,Type,Flags,Num}`, NodeMask 1); `CCPUDescriptorPool12::AllocateCPUDescriptor` `0x141d6a830` (handle = base + (index % count)*inc; CreateConstantBufferView +0x88); `CPermanentGPUDescriptorPool12::AllocateGPUDescriptors` `0x141d5bbb0`/`0x141d5c270`; `CTransientGPUDescriptorPool12` `0x141d3aea0`/`0x141d3b220`, `0x141d397e0`/`0x141d39fb0`; `CFrameBuffer12::Create` `0x141d60be0`; `CCommandContext12::CreateBuffer` `0x141d3e6e0`; `::CreateTexture` `0x141d3f8c0`; `CConstantBuffer12::CreateStaticConstantBuffer` `0x141d5eb00` (size rounded to 0x100); `CTexture12::CreateViews` `0x141d69150`; `BufferResource12::Map` `0x141d639a0` (only usage==2); `CDynamicResourcePool12::Create/Allocate` `0x141d60150`/`0x141d60500`; `CStaticResourcePool12` `0x141d669f0`/`0x141d66ee0`; `CBreadcrumbBuffer12::Report` `0x141d38060` (0x1fd-entry ring); `CommandQueueFenceHandle12` ctor `0x141d6d640` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:149-167,379-496
- CFrameBuffer12 layout: +0x8 tex, +0x10 rtv, +0x18 depthTex, +0x20 dsv, +0x28 srv0, +0x30 srv1; depth resource uses typeless table `0x1451f5860`, flags ALLOW_DEPTH_STENCIL, state DEPTH_WRITE 0x10, clear depth 1.0/stencil 0; SRV tables `0x1451f5a38`, alt `0x1451f59d8` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:395-443,609-612
- CreateTexture engine flag bits (param_9): 0x8 clear colour (default `DAT_1462bc5e0+0x24..0x30`), 0x10 clear from params, 0x40 NodeMask=device+0x318, 0x200 UAV — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:459-465
- CTexture12::CreateViews: `+0xbc` bit 0x8 SRV, bit 0x4 UAV, `+0x188` force all; mips `+0xb8 & 0x3ff`; slices `+0xb0`/`+0xb2`; SRV/UAV handles vector `+0x148`, RTV/DSV `+0x160`; helpers `0x141d423b0`/`0x141d42600` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:479-485
- Only CreateCommittedResource used in device layer (no heaps/placed/reserved) — [NOT PRESENT] (within 97 decompiled funcs) — src: Old docs/T/RD3D-DEVICE12.md:577
- No ResourceBarrier, root-signature creation, or PSO desc fill in the device layer; descriptor heap types come from engine descriptor (no constant) — [NOT FOUND] — src: Old docs/T/RD3D-DEVICE12.md:571,587,701-735
- Root signature getter literal `CShaderManager12::GetD3DRootSignature` @ `0x1451f8f48`, refs `0x141d5a34c`, `0x141d5a536`; `CEffectFilePass12::CreateGraphicsPipelineStateObject` literal `0x1451f82e0`, ref `0x141d4be4d` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:711-719

## Format tables
- Engine `EFormat` → DXGI table at `0x1451f5920` (45 entries): 0 UNKNOWN, 1 D16(55), 2 D24S8(45), 3 D32FS8(20), 4 D32F(40), 5 B8G8R8X8(88), 6 R8G8B8A8(28), 7 R8G8B8A8_SNORM(31), 8 RGBA8_SRGB(29), 9 B8G8R8A8(87), 10 A8(65), 11 R8(61), 12 R8G8(49), 13 B8G8R8X8(88), 14 B5G6R5(85), 15 R24_UNORM_X8(46), 16 R8_UINT(62), 17 R16_UNORM(56), 18 R16_FLOAT(54), 19 R16_UINT(57), 20 R32_FLOAT(41), 21 R32_UINT(42), 22 R16G16_FLOAT(34), 23 R32G32_FLOAT(16), 24 R32G32_UINT(17), 25 R32G32B32_FLOAT(6), 26 R32G32B32_UINT(7), 27 RGBA16F(10), 28 RGBA16_UINT(12), 29 RGBA32F(2), 30 RGBA32_UINT(3), 31 R10G10B10A2(24), 32 R11G11B10F(26), 33..44 BC1,BC1_SRGB,BC2,BC2_SRGB,BC3,BC3_SRGB,BC4,BC5,BC6H_UF16,BC6H_SF16,BC7,BC7_SRGB (71,72,74,75,77,78,80,83,95,96,98,99) — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:589-607
- CONTRADICTION: DEVICE12 says the table has 45 entries; FXO-SCHEMA names table has 46 (index 45 = `NULL`); PASSBIND cites RD3D-SHADERS as "48 values, 0…47" — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:589; Old docs/T/RD3D-FXO-SCHEMA.md:463; Old docs/T/RD3D-PASSBIND.md:765
- Typeless table `0x1451f5860`: {UNKNOWN, R16_TYPELESS, R24G8_TYPELESS, R32G8X24_TYPELESS, R32_TYPELESS, RGBA8_TYPELESS×3} — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:609-611
- IIDs: ID3D12Device `0x1451f5840`; IDXGIAdapter3 `0x1451f38a8`; ID3D12DebugDevice1 `0x1451f3b48`; IDXGIFactory2 `0x1451f3b58`; GraphicsCommandList `0x1451f3b18`; GraphicsCommandList2 `0x1451f3b28`; CommandAllocator `0x1451f3b38` and `0x1451f3cf8` (two different GUIDs listed — second `6102dee4…` is actually ID3D12CommandAllocator, first `102ca951…` unclear); Fence `0x1451f3c68`; CommandQueue `0x1451f3c78`; Resource `0x1451f4160`; DescriptorHeap `0x1451f2788`; CommandSignature `0x1451f3488`; ID3DUserDefinedAnnotation `0x1451f5340`; IDXGIFactory `0x1451f5350`; WKPDID_D3DDebugObjectName `0x145043880`; IDXGIDebug1 `0x145043890` — [LEAD (old doc, unconfirmed)] — src: Old docs/T/RD3D-DEVICE12.md:671-691


## 4.M Render pipeline: formats, per-frame constant packing, passes (merged from former render-pipeline map)


One map for the Anno 1800 render pipeline (formats, per-frame constant packing, passes). Evidence labels per AGENTS.md section 3. Facts migrated from Old docs keep their src citation; Old-doc folder: `Old docs/anno1800/archive/superseded-2026-11-27/engine/`. SUSPECT (capture) lines are leads only, never values for the viewer.

## Render-format ids (RF_*)

- `0x141eeb3a0..0x141eebc10` (.pdata bounds) builds std::map<string,id>: LEA RDX string, insert, MOV dword [RAX],imm; 44 pairs ids 1..0x2c contiguous — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-FORMAT-IDS.md:7
- Ids: 1 RF_D16, 2 RF_D24S8, 3 RF_D32FS8, 4 RF_D32F, 5 RF_R8G8B8X8, 6 RF_R8G8B8A8, 7 RF_R8G8B8A8_SNORM, 8 RF_R8G8B8A8_SRGB, 9 RF_B8G8R8A8, 0xa RF_A8, 0xb RF_R8, 0xc RF_R8G8, 0xd RF_R8G8B8, 0xe RF_R5G6B5, 0xf RF_R24X8, 0x10 RF_R8_UINT, 0x11 RF_R16, 0x12 RF_R16F, 0x13 RF_R16_UINT, 0x14 RF_R32F, 0x15 RF_R32_UINT, 0x16 RF_R16G16F, 0x17 RF_R32G32F, 0x18 RF_R32G32_UINT, 0x19 RF_R32G32B32F, 0x1a RF_R32G32B32_UINT, 0x1b RF_R16G16B16A16F, 0x1c RF_R16G16B16A16_UINT, 0x1d RF_R32G32B32A32F, 0x1e RF_R32G32B32A32_UINT, 0x1f RF_R10G10B10A2, 0x20 RF_R11G11B10F, 0x21 RF_BC1, 0x22 RF_BC1_SRGB, 0x23 RF_BC2, 0x24 RF_BC2_SRGB, 0x25 RF_BC3, 0x26 RF_BC3_SRGB, 0x27 RF_BC4, 0x28 RF_BC5, 0x29 RF_BC6H_UNSIGNED, 0x2a RF_BC6H_SIGNED, 0x2b RF_BC7, 0x2c RF_BC7_SRGB (load/store addresses per row in source, first RF_D16 0x141eeb3ef/0x141eeb409, last RF_BC7_SRGB 0x141eebad2/0x141eebaec) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-FORMAT-IDS.md:12
- SSAO resources: 0x12 RF_R16F, 0x16 RF_R16G16F, 0x0b RF_R8 — [PROVEN (cross-ref)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-FORMAT-IDS.md:73
- Engine RF -> DXGI switch not read; non-obvious mappings (RF_R24X8, RF_R8G8B8) unproven — [UNKNOWN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/ANNO1800-RENDER-FORMAT-IDS.md:74

## cbPerFrame post tail (PackPerFrameConstants 0x141e678a0)

- `PackPerFrameConstants` `0x141e678a0`: block = arg1+0x60 in RDI (`141e678d4`); no-op unless arg1+0x50 != 0 (`141e678b4`/`141e678bb`); upload gated bit0 of [arg1+0x58]+0xe9 (`141e68617..141e6862b`); size 0x2ec to Map [RAX+0x48] (`141e68674`) and pointer getter [RAX+0x38] (`141e6868e`); copy 5x0x80+0x6c (`141e686a5..141e6889f`); unmap [RAX+0x40], submit [RAX+0x50]; 243 stores — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:18
- Shipped constants.fxh:78-207 cbPerFrame sums to 0x2EC (second source) — [PROVEN (shader)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:27
- Sources: `0x1462bc798` (RBX, `141e680dd`) light+post singleton, ctor `0x141e77c20` publishes at `141e77e9c`, vtable `0x145207e18`; `0x1462bc6e8` (RCX, `141e68509`) ctor `0x141d887f0`, vtable `0x1451fcd60` slots PrepareTerrainObjects 0x141da1a20, ReleaseTerrainObjects 0x141d89c30, AddTerrainObject 0x141da1a60, RemoveTerrainObject 0x141da1ac0, DeleteTerrainObject 0x141d84760 (terrain-scene object, not debug overrides); `0x1462d7748` (RSI) frame state (+0x388 RT override, +0x310 flags); `0x1462bc5e0` device, +0x34 gamma — [PROVEN; class name INFERRED] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:33
- Offsets (block -> constant <- source, store): +0xC4 cSSAOOffset 0/1 from two flag tests (`141e67df6`; 0 = on, 1 = off); +0xE8 cSOIntensity literal 0 when [0x1462bc6e8]+0x140 != 0 (`141e685db..141e685e4`); +0xEC cDepthBiasFactor 1.0 or 0.2 (`0x14550d604`) when bit 33 of [0x1462d7748]+0x310 (`141e685fc..141e6860e`); +0x104/+0x108/+0x10C cScreenReflectEnabled/ResFactor ([0x1462bc798+0x70]+0xc)/FrameCounter ([0x1462d7748]+0x3e8) (`141e68100`,`141e6810f`,`141e6811b`); +0x110 cWetness = clamp([ambient+0xba0]+[weather+0x14],0,1) (`141e68045`); +0x114 cRainDensity = clamp([ambient+0xba4]+[weather+0xc],0,1) (`141e68091`); +0x12C cGlowBrightness <- bc798+0x150 (`141e68206`); +0x13C cNightGlowBrightness <- +0x154 (`141e68212`); +0x14C cLgtCamBoundActive byte bc798+0x138 (`141e68250`/`141e68262`); +0x15C cPrefilteredCubeMapLerpFac = 1-(saturate(4(y-0.25))+saturate(2(z-0.5))) of cDayNight (`141e67db3`); +0x170 cLgtAmbient <- bc798+0xe0..0xe8 (`141e682aa`,`141e682b8`); +0x17C cLightingDisplayMode <- bc6e8+0x11c (`141e6859e`); +0x180 cLgtDiffuse <- bc798+0xec..0xf4 (`141e682c6`,`141e682d4`); +0x18C cExposure <- bc798+0x140 (`141e68328`); +0x190 cToneMappingEnabled <- +0x144; +0x194 cToneMappingMaxLinear <- +0x148; +0x198 cToneMappingWhite <- +0x14c; +0x1A4..+0x1AC cUpscaleFactor/MipBias/MipBiasGrad (2.0 = `0x14550da48` at `141e683b4`); +0x250/+0x258/+0x25C cOverrideDiffuseColor/Enabled <- bc6e8+0x124,+0x12c, byte +0x120; +0x260..+0x26C cOverrideGlossinessEnabled(+0x138)/MetallicEnabled(+0x130)/MetallicValue(+0x134)/GlossinessValue(+0x13c); +0x270 cFilmicToneMapEnabled byte bc6e8+0x141 -> 1.0/0.0 (`141e685a4..141e685b1`); +0x274/+0x278 cSunCamAmbientFactor/AngleSharpness <- bc6e8+0x144/+0x148 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:229
- Exposure and tone-map triple, ambient, diffuse copied bit-for-bit (no MULSS/DIVSS/MINSS/MAXSS); no global multiplier/saturate/intensity scale in the function — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:84
- Gamma: cInvGammaAdjusted = 1/(g - 1.0 + 2.2) with g = [0x1462bc5e0]+0x34, cGammaAdjust = inv*2.2; both 1.0 when [RSI+0x388] RT override set (`141e6831e..141e68393`); constants 1.0 `0x14550d868`, 2.2 `0x14550da78`, 0.2 `0x14550d604` (read from exe) — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:89
- Live read recorded g = 1.0 — [SUSPECT (capture)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:115
- Shader: posteffect_aa_bloom.fx:367-394 / 452-478: filmic flag != 0 and cLightingDisplayMode == 0 -> FilmicToneMapping; flag == 0 -> color *= cExposure, then ToneMappingLite if cToneMappingEnabled — [PROVEN (shader)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:152
- Ctor `0x141d887f0`: `141d88962 MOV word [RDI+0x140],SI` zeroes +0x140/+0x141; +0x144 = +0x148 = 1.0 (`141d88969`,`141d88973`); publishes `141d8897d`; 56 refs / 48 functions to 0x1462bc6e8, none writes +0x141 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:170
- Image-wide +0x141 byte stores: `0x14020b0c4` (FUN_14020ac10, writes 1, teardown-shaped, 18 call sites), `0x1403ee812` (FUN_1403ee740 bool param), copies `0x14148d155`/`0x14452d907`, `0x14246a7ea` other object writes 0, stack-local `0x1418ca8e3`, `0x140ca75e6`/`0x140ca775b`; .text 0x140001000..0x144ec8fff and .text1 0x14682d000..0x159a29fff are the only executable sections — [PROVEN exist / INFERRED not on shipped path] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:190
- Verdict: shipped cFilmicToneMapEnabled = 0 — [PROVEN (default) / INFERRED (no other writer reaches it)] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:207
- `cDarkeningFactor` not in cbPerFrame: in cbPostEffect (constants_posteffect.fxh:12,64), used posteffect_aa_bloom.fx:377,461 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:65
- [0x1462bc798]+0xb0..+0x157 zeroed by memset (`141e77d53..141e77d62`, MemsetBytes `0x1443d8b60`, 0xa8) -> exposure/tonemap/glow/ambient/diffuse start 0.0 — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:263
- Producer of bc798+0x140.. NOT FOUND: 22 refs/16 functions; only `UpdateAtmospherePerFrame 0x141e43a90` writes +0x18..+0x40 (`0x141e448df..0x141e44901`, light dir/colours); next: vtable `0x145207e18` slot writing +0x140 — [NOT FOUND] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:274
- Corrections to ANNO1800-CBPERFRAME-FILL.md: 0x1462bc6e8 is terrain-scene not debug; cLgtCamBoundActive source is 0x1462bc798 not bc6e8; +0x18c..+0x198 confirmed; doc omitted cSOIntensity and SunCam pair — [PROVEN] — src: Old docs/anno1800/archive/superseded-2026-11-27/engine/DECODE-CBPERFRAME-POST.md:297

