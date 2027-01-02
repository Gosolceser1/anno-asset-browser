# Anno 117: how the engine makes its data fast

<!-- contents: written by doc_contents.py, follows the headings -->
**Contents**

- [E13: Area lights in Anno 117 — cfg Type 5, 6, 8 (PROVEN, installed exe, 2026-12-26)](#e13-area-lights-in-anno-117--cfg-type-5-6-8-proven-installed-exe-2026-12-26)
- [Lamp brake `0x14251dd80` and the `+0x118` bit 1 (job 5, PROVEN, installed exe, 2026-12-26)](#lamp-brake-0x14251dd80-and-the-0x118-bit-1-job-5-proven-installed-exe-2026-12-26)
- [A texture file missing at the named path, and people folders (job 30, 2026-12-26, installed exe)](#a-texture-file-missing-at-the-named-path-and-people-folders-job-30-2026-12-26-installed-exe)
- [CAssetDataManager (assets.xml values): installed-exe re-read (job 131, 2026-12-27)](#cassetdatamanager-assetsxml-values-installed-exe-re-read-job-131-2026-12-27)
- [Text and audio language, and missing texts (job 50, 2026-12-27, installed exe + shipped files)](#text-and-audio-language-and-missing-texts-job-50-2026-12-27-installed-exe--shipped-files)
- [Loading while the game runs (job 70, 2026-12-27, installed exe, raw `code`; addresses < 0x1478ed000)](#loading-while-the-game-runs-job-70-2026-12-27-installed-exe-raw-code-addresses--0x1478ed000)
<!-- contents: end -->

How each engine makes its data fast (2026-12-22; three readers a game, each claim then attacked by a fourth).

The two lists are independent: nothing in one is evidence for the other game. CHECKED = the second reader confirmed the core in raw code or recounted files; CORRECTED = the text here is the corrected claim; INFERRED = the finder's own label, the reason or link is not proven. 117 addresses are of the analysed exe, which is older than the installed one. No timing was measured in either game. Run-time findings of 2026-12-21 (poses, culling, people) are further up.

The other list is in `docs/anno1800/engine/data-loading-speed.md`. All systems as one numbered list, beside our Rust program, and **how the older addresses here move to the installed exe** (+0x1130 or +0x1150 for most): `managers/ANNO117-OPTIMIZATION-MAP.md`.

**Loading**

- Shipped archives are stored uncompressed, so any byte range can be read directly [CHECKED]: No block in the shipped .rda archives has the compressed (1), encrypted (2) or resident (4) flag; block flags are only 0 or 8 (8 = deleted entry, a tombstone). For every one of 496,123 entries the compressed size equals the unpacked size. The developers spend disk space to avoid decompression and to allow offset+length reads (used by the texture mip-tail loading). Biggest types: dds 135,871 files / 131,343 MiB, bk2 21,741 MiB, fxo 34,579 / 13,625 MiB, rdm 65,689 / 12,281 MiB. Evidence: Counted over all archives in the installed maindata: 496,123 entries, 0 with compressed size != unpacked size; 23,369 entries sit in flag-8 blocks.
- One prebuilt global file index (file_h.db) with patch order already resolved [CHECKED]: maindata/file_h.db (148,949,672 bytes, FileDB) lists 454,149 paths. Each has an 8-byte key plus archive index, position, sizes, flags and time. The key is FNV-1a 64 over the UTF-16 units of the path. There is one winner per path: 44 archives are listed, with the zz_patchfiles_150..302 archives after the base ones, so no patch search happens at run time. Flags: none 430,848; 8 (deleted) 22,958; 1 (compressed) 343. The compressed ones include files nested inside .a7m/.a7t containers, addressed directly in the outer archive, e.g. x.a7t|gamedata.data 592,345 -> 121,070,160 bytes. Evidence: Data: file_h.db parsed; 9,083 sampled keys recomputed as FNV-1a 64 with 0 mismatches. Exe: InitRDAFileSystem 0x140463780 loads the name at 0x1404637f6.
- Synchronous reads: per-thread archive handles, lazy whole-file read, no memory mapping [CHECKED]: Opening a file only looks up the entry; bytes are read at the first Read (decompiler). Each thread keeps its own handle per archive in thread-local storage, created on first use, so threads do not share one file pointer. If the caller asks for the whole file its own buffer is filled directly, without an extra copy (decompiler). ReadFile is called with a null OVERLAPPED, and handles are opened with 0x8000080 = FILE_ATTRIBUTE_NORMAL | FILE_FLAG_SEQUENTIAL_SCAN. A mapping path exists but needs open-flag bit 0x1000, while archives are opened with flag 1. Evidence: 0x1403ddbdd call [0x145346da8] (TlsGetValue) and 0x1403ddc0d call [0x145346db0] (TlsSetValue). ReadFile: 0x1403da515 mov qword [rsp+0x20],0 then 0x1403da51e call [0x145346e48].
- One asynchronous file thread, CFileIO, with a priority queue [CHECKED]: A single global object owns one thread. Priority 0 requests go to a FIFO, priority > 0 to a sorted tree, priority < 0 to a separate queue. The worker empties the tree first, then the negative queue, then the FIFO, and waits 100 ms when idle (decompiler). For an entry with flags 0 and no nested path, the job reads base offset + requested offset directly into memory from the request's own allocator callback, then calls the completion callback. Compressed or nested entries take a slow job on the same thread, so their inflate runs there. Reads are plain blocking reads; 'async' means moved to this thread. Evidence: Start: 0x14223e415 lea rdx,[0x146bd35e0] (string 'CFileIO'), 0x14223e41c lea rcx,[0x1472e23d0], 0x14223e423 call 0x140415a80. Enqueue 0x1403e9780: 0x1403e97fe test r8,r8; 0x1403e9801 jne; 0x1403e9846 jns. Run loop 0x1403e9c50.
- Texture loading: priorities, a 150 MiB in-flight limit and mip-tail reads [CORRECTED]: CTextureManagerFS::LoadTexture maps four handler priorities to file priorities 0, 100, 1000, 1000. It refuses a request when the bytes in flight would pass 150 MiB, so the caller has to ask again. A request that is itself above 150 MiB (or of size 0) is not read: it goes to the 'Loading texture file failed' handler. When fine mips are dropped, the read starts after them, but only for textures with array size 1 and known dimensions, not for types 1, 3, 5 or 7; other textures are read from offset 0. Evidence: 0x1423917f0: 0x142391833 cmp eax,0x95fffff; 0x14239183a mov ecx,[rcx+0x2108]; 0x142391840 add ecx,esi; 0x142391842 cmp ecx,0x9600000; 0x142391848 jbe. Decrement in 0x142393440: 0x142393485 cmp eax,0x95fffff; 0x14239348c sub [rdi+0x2108],ecx.
- Finished textures are uploaded only while they fit the upload buffer, with 20 MiB kept free [CHECKED]: Finished loads wait in a list at manager+0x20a8. Each pass sums their sizes on top of the amount already used and moves an entry to the upload list (+0x20c0) only if used + size <= capacity - 0x1400000 (20 MiB). Entries that do not fit skip the move and stay for a later pass. Entries with a null pointer at +0x48 are moved without a size check. Capacity (+0x4) and used bytes (+0x60) are read from one upload object at run time. A job is queued afterwards (decompiler). Evidence: 0x1423931f0: 0x14239323e mov edx,[rax+0x60]; 0x142393241 mov r10d,[rax+4]; 0x142393257 sub r10,0x1400000; 0x1423932aa cmp qword [r8+0x48],0; 0x1423932b5 add rcx,r9; 0x1423932b8 cmp rcx,r10; 0x1423932bb ja 0x1423933c7.
- imageinfos.dat: size, format and mip count of nearly all textures without opening them [CHECKED]: data/base/config/engine/imageinfos.dat has 151,975 records of 32 bytes: the FNV-1a path hash, then packed fields. h0: format = bits 0-3, width = (h0>>4)&0x3fff, height = h0>>18. h1: depth = h1&0x3fff, mip count = (h1>>14)&0xff, array size = h1>>22. This corrects ANNO117-TEXTURE-RESOLVER.md, which has mips and slices swapped. In the traced load path the engine first asks a lock-free table, then a locked run-time cache, and only then opens the file header (decompiler). Evidence: File size 4,863,200 = 151,975 x 32, all keys distinct; 126,175 of 126,230 live .dds are covered, plus 431 .png; mip values fit the sizes (4096 -> 13, 2048 -> 12, 1024 -> 11, array 1).
- Pre-optimised 'shared/' copies of object configs replace the 'data/' ones [CORRECTED]: With EnableGeneratedConfigs on (engine default and shipped engine.ini), a config request under data/ loads the same path under shared/ when that file exists; a second, earlier swap exists behind bit 49 of engine+0x220, which starts at 0. Live files under shared/: 46,117 (32,732 .rdm, 6,687 .cfg, 6,696 .bfg, 2 .ifo); 6,651 of the .cfg have a data/ original. In my 400 random pairs shared against data had 270 / 2,562 FILE, 437 / 512 MODEL, 2,316 / 1,295 MATERIAL and 638 / 9 PARTICLE nodes. The step from the settings struct (+0x79) to engine+0x81 is inferred from the matching 8-byte shift. Evidence: CConfigManager function 0x142556bf0: 0x142556ed3 mov rcx,0x2000000000000; 0x142556edd test [rax+0x220],rcx; 0x142556ee4 je; 0x142556ef4 call 0x1424203f0 (data/ -> shared/, decompiler). The existence check 0x1403deaa0 before the swap is decompiler only. **[Job 165, 2026-12-29: these are older-exe addresses; installed equivalents: function `0x142557d40`; bit-49 test `0x14255801c..0x142558034`; converter call `0x142558044`; converter `0x142421540`; normal bit-0x20 swap test at `0x1425583fd`/`0x1425584a7`, existence check `0x142558443` → `0x1403acaa0` → `0x1403deaa0`. See ANNO117-07-EXECUTABLE.md "Job 165".]**
- Precompiled shaders and a pipeline cache on disk [CHECKED]: shaders.rda ships 34,579 compiled .fxo files (13,625 MiB, median 471,000 bytes) in data/shaders/cache/windx12, named by four 64-bit hashes; the first two are the same for all files, the third has 114 values and the fourth is unique. At run time the driver's pipelines are also cached per user in shaders/precompiled/pso_cache_dx_agsdk619.xml (34 MB on this machine) with RD_FX_VERSION, Checksum, Size and Data. The cache is read when the library pointer is still null, under a lock, and starts with the version (218). Pipelines are created in a separate Execute step of CPSOCreatorFS that handles several request types (decompiler). Evidence: File names and sizes counted in shaders.rda; the cache file and its fields were read on disk. Exe: name builder 0x142385430 (lea u"pso_cache" at 0x142385477). [WRONG, 2026-12-27 (job 83): 0x142385430 lies inside 0x142385220 (dispatch); the name builder is 0x142386560 (0x1423865b2 call 0x140391720 with "pso_cache" at 0x145580308); the library file is loaded at startup (0x142386b70 from 0x142390b92), not on demand; the cache holds one pipeline-library blob (RD_FX_VERSION 218), not per-PSO records; the file on this PC is 46,721,458 B (2026-12-26 11:04). See the job 83 117 section at the end.]
- Precomputed directory listings for wildcard searches [CORRECTED, INFERRED]: The game ships 463 filebrowsercache/<number>.dat files (9.9 MiB) and a file_browser_patterns.xml with wildcard patterns. That they replace directory walks at load is INFERRED from names and strings; the reader is NOT FOUND so far. Evidence: Archive and xml contents counted and read. The strings 0x145439fb8 and 0x145439fe0 are read at 0x1403e0641 and 0x1404639d7. The code that picks a .dat for a pattern was not traced, and the meaning of the number in the file name was not tested.
- Loading and other work are split over named thread classes; the thread counts in our note were wrong [CHECKED]: The scheduler constructor is called with both option bytes set, so the second mode is the real one: Base = min(logical CPUs, 3), Background 4, UI 1, Game 1, Network 1, AdditionalGame = max(3, physical cores - 2), AI 2, Render 1, AdditionalRender 4. Thread priorities: Background and AI -1, Base and the game and network classes 0, UI +1, Render +2, AdditionalRender 15 (time critical). perf-117.md gives min(CPUs,10),4,1,1,1,1,2,1,4 as the normal mode, which is wrong. Evidence: 0x14223defa mov word [rbp+0x67],0x101; 0x14223df2c call 0x14041fbc0; 0x14041fc96 cmp byte [r13+1],0; AdditionalGame count at 0x14041fcb6..0x14041fcc0; Background at 0x14041fcf9; class values at 0x14041fce5..0x14041fd99;

**Resources in memory**

- Finer model LODs are a cache with a memory limit, use counts and gentle eviction [CHECKED]: Each loaded LOD holds a user count (+0x94, low 31 bits; top bit = loaded), its last-used frame (+0x90) and its GPU bytes (+0x8c). When the last user leaves, the LOD is NOT freed, only stamped with the current frame. Finer LODs are summed in CModelManager+0xd58, the coarsest LODs separately in +0xd5c. When the finer sum passes the budget (+0xda8), a candidate list is built once per frame from LODs with 0 users that were idle for more than 8 frames, sorted, and at most ONE LOD is dropped per call. Order: if both candidates are idle more than 80 frames the bigger one goes first, otherwise the one unused longest. Evidence: Release: 0x1424aa924 mov ecx,[rax+0x338]; 0x1424aa92a mov [r8+0x90],ecx. Budget: 0x1425993b1 mov eax,[rcx+0xda8]; 0x1425993b7 cmp [rcx+0xd58],eax. Idle: 0x142599444 test dword [rax+0x94],0x7fffffff; 0x14259945c lea eax,[rcx+8]; 0x142599461 jae.
- The model LOD budget is 600, 450 or 300 MiB, unless an engine flag halves it [CORRECTED]: With the shipped settings the finer-LOD budget is 300, 225 or 150 MiB (tier 0, 1, 2 or more), and loading of finer LODs stops at 1.25 times that. Only when EnableGeneratedConfigs is off is it doubled to 600, 450 or 300 MiB. The older note's values were right for the shipped configuration. Evidence: 0x14259c87f movzx eax,byte [rdx+0x81]; 0x14259c886 and al,0x20; neg al; 0x14259c891 sbb r8d,r8d; 0x14259c894 add r8d,2; 0x14259c8c5 vmulss xmm1,xmm0,[0x14631f9a0] (= 314572800.0); 0x14259c8d9 vmulss xmm1,xmm1,xmm0; 0x14259c8e2 mov [rcx+0xda8],eax.
- All model geometry lives in a few big shared vertex and index buffers [CHECKED]: ModelVBAllocator hands out pieces of 32 MiB buffers (0x2000000), ModelIBAllocator pieces of 16 MiB buffers (0x1000000), both aligned to 256 bytes. Free pieces are kept sorted by size and found by binary search (best fit); the rest of a split piece goes back in the list and freed neighbours are merged. A request above the allocator's own limit gets its own buffer: default limit 512 KiB (0x80000), switched off for models (0xffffffff), so for them only the page size counts. The last page, when empty for more than 200 frames (0xc8), is given back. Evidence: 0x142594663 mov dword [rbp-0x19],0x2000000 and 0x1425946fb mov dword [rbp-0x19],0x1000000 next to the strings ModelVBAllocator (0x145598250) / ModelIBAllocator (0x145598268); alignment 0x1425946d7 and 0x14259476e mov [rbx+0x18],0x100;
- Freed buffer pieces wait in a three-stage queue before they are reused [CHECKED, INFERRED]: Freeing a mesh only pushes a 16-byte record into the allocator's first waiting list (+0x50). Once per frame the allocator empties the third list (+0x80) for real and rotates the lists +0x50 -> +0x68 -> +0x80. So a piece is reused only after the frames that may still read it, without waiting for the GPU. A flag (+0xb9) allows immediate freeing. Evidence: Decompiler control flow: 0x14a89fda0 (push to +0x50/+0x58, or direct free when +0xb9 is set), 0x1424699c0 (free the +0x80 list, then swap the lists). Called each frame for the model VB and IB allocators at 0x142595684 and 0x142595690.
- Meshes are uploaded exactly as stored, in small packed formats [CHECKED]: The loader copies the vertex and index blocks of the .rdm unchanged into the shared buffers; the stride is computed from the format list in the file. Count over ALL 52,496 shipped .rdm files (64,032 meshes in 50,210 mesh files, 2,286 are animations, one record unreadable): only 20 vertex formats. 51.5 % use 20 bytes per vertex (position 4 half floats, packed normal 4 bytes, UV 2 half floats, colour 4 bytes), 36.7 % use 24 bytes (position half4, normal, tangent, bitangent 4 bytes each, UV half2), 7.7 % use 32 bytes (the same plus 4 bone indices and 4 weights). Full-float positions appear in about 1 % of meshes. Evidence: Upload: 0x142621b7c mov r9,[rbx+0x50] (file vertex block), 0x142621b8b call [rax+0x138]; the same for indices with [rbx+0x58]. Stride: 0x1551dd070 with size table 0x14630e198 = 1,1,2,2. **Job 288, 2026-12-31: "uploaded exactly as stored" confirmed (raw memcpy `0x1555523f0` protected part; raw `vt39` upload `0x142622ccc/cdb`, indices `0x142622df8/e07` in `0x1426229c0`); old addresses `0x142621b7c/0x142621b8b`, `0x1551dd070`, table `0x14630e198 = 1,1,2,2` WRONG today; stride helper is `0x15556c370` protected part, size table `0x146312f08` = 1,1,2,2,4,4,2,4,8,4.**
- The CPU copy of a mesh is thrown away on a worker thread right after upload [CHECKED]: After upload the vertex and index pointers of the file object are set to null and pushed as a pair into a list (CModelManager+0x18c8). Once per frame that list is copied into a job, and a worker thread frees every pair. Evidence: 0x142621870 nulls +0x50 and +0x58 and pushes to +0x18c8/+0x18d0. Job creation: 0x142595285..0x1425952c9 copies the list, 0x1425952f2 lea rcx,[0x145594d58] (job vtable), 0x14259531c call 0x140420e70 (submit). **Job 288, 2026-12-31: behavior (null pointers + push pair to manager+0x18c8/+0x18d0) confirmed; old address `0x142621870` stale — today nulling/push at `0x142622e5e..e64` inside `0x1426229c0`.**
- One file, one object: models, configs, animations and textures are keyed by a cleaned path [CHECKED]: Before every lookup the path is made lower case, back slashes become forward slashes and leading separators are cut, then a 64-bit FNV-1a hash of it is the key. Config: two maps, +0xa0 and +0xe0. Model: map at CModelManager+0x7b8..0x7e8, which compares the full string as well. Texture: +0x1748. Animation: manager+0x610..0x638, full string compared too. A hit returns the existing object; a miss creates it, puts it in the map FIRST and then starts the load, so a second request made while it loads finds the same object. Shipped data shows the gain. Evidence: FNV prime 0x100000001b3 loaded at 0x1425570f2 (config), 0x1425962ea (model), 0x14252858e (animation), 0x142602bba (texture). Config maps 0x142557164 lea rsi,[r13+0xa0] and 0x14255712e lea rdi,[r13+0xe0].
- Animations have a use counter and are released when it reaches zero [CHECKED]: Each animation has a slot number and a 16-bit use count in one flat array. A repeated request only adds 1 and returns the same slot. A release subtracts 1; at 0 the path entry is removed and the slot number goes onto a free list for the next animation. No delay was seen here, unlike model LODs. Evidence: Add: 0x1425285f9 mov rax,[rsi+0x5b8]; 0x142528600 inc word [rax+rbx*2]. Release: 0x1422fb692 mov rax,[rcx+0x5b8]; 0x1422fb69e add word [rax+rdx*2],cx, then the test, map removal and push to the free list at +0x500 (rest of 0x1422fb660, decompiler).
- Skeleton rest data is stored once per mesh path in one long GPU table [CHECKED]: When a mesh LOD finishes loading, its path hash is looked up. If it is unknown, the bones of the skeleton are packed to 16 bytes each and appended to one shared table, and the pair (first bone, bone count) is stored under the hash. If it is known, nothing is added. Every figure with that mesh then needs only the start number. Evidence: 0x1425288d0: map lookup 0x142528a07; start number read 0x142528a8d mov edx,[rdi+0x80c]; append 0x142528c18 lea rcx,[r14+0x818] and 0x142528c31 call 0x142337900; bone total 0x142528c36 add [r14+0x80c],r13d; pair stored through the map at +0xb0 (0x142528c4f).
- GPU memory comes from large heaps by size class, and is defragmented a little at a time [CHECKED]: Resources under 64 KiB go into 16 MiB heaps, 64 KiB up to 16 MiB into 256 MiB heaps, 16 MiB and more get their own allocation. Heap size = class limit x 256, held between 4 MiB and 256 MiB. The allocator also moves resources to close gaps: per heap type at most 4 moves, stopping once 4 MiB have been moved. A heap is worked on only when its second-largest gap is at least 4 MiB and its free space outside the largest gap is at least 8 MiB. The last heap is emptied into the one before it when its content fits there, so a whole heap can be returned. Evidence: Limits at 0x14556d000 = 0x10000, 0x1000000; 0x14239a5ad shl rcx,8; 0x14239a5db mov eax,0x400000; 0x14239a5e8 mov edx,0x10000000. Class choice 0x142398fe4, own allocation 0x142399057. Defragmentation: 0x142359a02 cmp edi,4; 0x142359a1a cmp rsi,0x400000;
- Config and mesh records come from fixed-size pools, allocated in blocks [CHECKED]: The engine keeps a named pool for each config element type (MainConfigDataPool, ModelConfigDataPool, MaterialConfigDataPool and so on; the names go to the pool locks). Getting an object pops a pointer from the free stack. An empty pool allocates one block for many objects: 64 for most types (for example 0x98 or 0x118 bytes each), 2048 for two busy types (0x138 and 0x98 bytes), 4096 for a 0x18-byte type. Model objects (0x68 bytes) and model LOD records (0x98 bytes) use 64-item blocks with a linked free list, and a released record goes straight back to that list. Evidence: Pop per type 0x142555ff0 (0x142556066 and following). Block growth 0x142697400: 0x142697426 mov ecx,0x2608, 0x142697456 mov edx,0x98, 0x14269745b mov r8d,0x40; 0x142696b00: 0x142696b53 mov edx,0x98, 0x142696b58 mov r8d,0x800;
- The names of those pools are the list of all that a `.cfg` can hold: 0x142553270 (called once, at 0x1422b57f2) makes 31 of them. Which kinds the shipped files use, counted in all 19,444 `.cfg` (2026-12-26): ANIMATION 237,902, ORIENTATION_TRANSFORM 125,194, MATERIAL 90,333, FILE 89,033, SEQUENCE 30,327, MODEL 28,104, MAIN 19,444, DAYNIGHT_TRANSFORM 14,315, PARTICLE 12,723, VISIBILITY_TRANSFORM 10,807, ANIMATION_TRANSFORM 9,127, LIGHT 6,683, BONELINK_TRANSFORM 6,083, DECAL 4,311, COLOR_TRANSFORM 3,126, CLOTH 603, COLLISION 354, RENDERFLAG_TRANSFORM 111, OBJECTLINK_TRANSFORM 48, DAMAGE_TRANSFORM 48, DISTANCESCALE_TRANSFORM 23. In no file: LOD_TRANSFORM, DESTRUCTION_TRANSFORM, PHYSICS_TRANSFORM, WATERWAVE_TRANSFORM. The viewer reads every kind that a file uses. [CHECKED, by counting]
- Texture quality skips the finest mips at load, and reads in flight are capped [CORRECTED]: A texture drops max(texture quality, its own minimum) fine mips, never past its last usable mip, at most 4 for array textures, and one less when bit 8 of its flag byte +0xa3 is set. Quality is ignored for type 9 and for type 4 textures with _lod4_ in the name. Reads in flight are capped at 150 MiB: a request that would pass the cap is refused for now, and one larger than the cap ends in the load-failed handler. Skipped mips stay unread only for the non-array texture types described in the LoadTexture claim. Evidence: 0x142606fe0 movzx ebp,byte [rax+0x1e8]; min/max chain 0x14260703d..0x14260708d cmovb; test 0x14260709c; name test lea r8,u"_lod4_" (0x14559de10). In-flight cap: 0x142391833 cmp eax,0x95fffff; 0x14239183a mov ecx,[rcx+0x2108]; 0x142391842 cmp ecx,0x9600000;

**Frame and shipped files**

- Far objects are merged into one small mesh per map tile (distance clusters) [CHECKED]: Every object has a pre-baked low-poly copy in its .bfg file (LowPolyData: Vertices, 16-bit Indices, TextureSets, Materials, BoxMin/BoxMax). Near ClusterStartDistance the engine fades from the real object to one merged mesh per visibility-tree node, and draws clusters out to ClusterViewDistance. Shipped start/view distance per quality level 0-4: 180/400, 200/450, 200/500, 220/575, 240/675. Each cluster is drawn with one vertex/index buffer set, 0x1c bytes of root constants (position, alpha, scale) and one indexed draw [decompiler, INFERRED]. All small textures go into one 2048x2048 atlas of 32-pixel tiles (4096 tiles, computed). Evidence: Reader: 0x1424d3fa0 (LowPolyData string lea 0x1424d4372) calls 0x1424e3290 at 0x1424d43dc. Distances: squares read at 0x14252ec3b and 0x14252ec47 in the fade function 0x14252ebe0.
- Cluster building is limited per frame and by a memory budget [CORRECTED]: One pass builds at most 20 nodes. It is skipped only when BOTH hold: used bytes + 2 MiB reach DClusterCacheSizeFactor x 30 MiB (36 to 60 MiB for quality 0-4), AND the count at +0x288 is at least 85 % of the 16-bit counter at +0x1cc. That counter looks like free cluster slots (INFERRED). The memory budget alone is therefore not a hard ceiling in this function. The gate is tested once before the loop, not for every node. Evidence: 0x14234c8a0: `cmp eax,0x14` at 0x14234c944; budget arithmetic 0x14234c8d6..0x14234c902; `imul edx,eax,0x55` at 0x14234c8f3. INFERRED: sort by squared distance in 0x1423509d0, all-loaded test in 0x14a429be0.
- Draws are grouped by pipeline state, and a material change is one root constant [CHECKED]: The draw loop is nested: pipeline state, then material, then model, LOD and instances. SetPipelineState is called once per outer entry. Topology, root signature and stencil reference are set only when they differ from the last value. Material textures are bindless, so changing material sends one 32-bit constant (the material index). Instances are 16-byte records drawn with one instanced call. A pipeline whose object pointer is still null is skipped for that frame, so the draw loop does not wait for it. Evidence: Function 0x142624d50. SetPipelineState call [rax+0xc8] at 0x1426250f2. Topology compare 0x1426250ca, call 0x1426250e1. Root signature compare 0x1426251c1, call 0x1426251db. Stencil 0x142625277 / 0x14262528b.
- Depth is drawn first, then materials are shaded only where depth is equal [CORRECTED]: The 'Model Depth (G-Buffer)' pass uses pass bit 1 and is registered before 'Model (G-Buffer)' (bit 2); bit 0x80000 is the separate CutOut pass. The depth pass writes depth with colour writes off, and the main pass of the model shaders that define ENABLE_DEFERRED_DEPTH_PREPASS (pbr, grass, plant, tree, tree_experimental) has depth writes off and ZFunc EQUAL. 'Model (Forward PreZ)' uses bit 0x40. Evidence: Callbacks: 0x1422ad190 `mov edx,0x80000` then jmp 0x142624d50; 0x1422ad340 with edx=2; forward early depth 0x1422ad390 (edx=0x40) and clusters 0x1422ad3b0. Shipped shader source: model_common.fxh lines 1377-1399 (ColorWriteEnable 0;
- Pipelines are cached on disk and created through a job [CHECKED]: Compiled pipelines are kept in a D3D12 pipeline library and saved in a file named from 'pso_cache'. Its header holds RD_FX_VERSION, Checksum, Size and Data; if the stored library is rejected, an empty one is made. Each pipeline is looked up under a hex hash name and compiled only if missing, then stored back [decompiler, INFERRED]. CPSOCreatorFS::Execute creates the pipeline, writes its pointer and sets a ready flag, with a counter of open jobs; the draw loop skips it until then. Evidence: Load 0x142385a40: CreatePipelineLibrary call [+0x160] at 0x1423865d7, empty-library fallback 0x142386614. Save 0x142384c20: Serialize call [rax+0x60] at 0x1449923be. Name string ref 0x142385477. [WRONG, 2026-12-27 (job 83): 0x1423865d7 is a text builder; CreatePipelineLibrary [+0x160] calls are at 0x142387707 (retry 0x14238772f, empty 0x142387744); the saver body is 0x142385d50 run as job 0x1423a1ad0 (0x142384c20 lies inside 0x142384a60; 0x14238fd80 is not a function start), Serialize at 0x142386404 call 0x144996fa0; name builder 0x142386560.]
- Each config has a generated companion file with baked results [CORRECTED]: The game ships a .bfg beside 19,443 of 19,444 .cfg files, loaded by swapping the extension and controlled by EnableGeneratedConfigs (true). Over all pairs the .bfg files total 207.0 MB against 706.6 MB of .cfg text, 3.4 times smaller; they are an addition to the .cfg. The same setting also turns on the shared/ config copies. Evidence: Extension swap: 0x14a70d1c0, and 0x14ac5b000 with '.bfg' lea 0x14ac5b070, '.cfg' lea 0x14ac5b08c, replace call 0x14ac5b0c2, then ConfigManager::LoadConfigData 0x1425574b0 called at 0x14ac5b0ee. Setting name: 0x143211bbd (struct +0x36, string at 0x143211bc1).
- Meshes ship as five LODs that also drop materials [CHECKED]: Most static mesh families have lod0 to lod4 as separate files, so a far object need not load the near mesh. In 250 full families the triangle totals are 1,985,147 / 1,400,040 / 974,517 / 488,048 / 51,285, so LOD4 is 2.6 % of LOD0. Draw groups per mesh fall too: 5.23 / 5.0 / 4.56 / 3.64 / 1.99 on average. The gain is mainly in the last two steps; LOD1 still has 71 % of LOD0's triangles. Evidence: Archive count of .rdm by suffix: lod0 7990, lod1 8987, lod2 8848, lod3 8524, lod4 8105, no suffix 10042; 6779 of 9670 families have all five. Triangles from 250 random full families (seed 117).
- Vertices are 20 bytes and indices almost always 16-bit [CHECKED]: The usual static vertex is 20 bytes: half-float position (8), byte normal (4), half-float UV (4), byte colour (4). No tangent is stored in this layout. Skinned meshes add 4 joint and 4 weight bytes; the materials ask for 3 bones per vertex in the skinned shader, 1 in a few, and 0 for the rest. 32-bit indices appear only for meshes with more than 65,536 vertices. Evidence: Random 1200 LOD .rdm files (stopped by a 75 s limit), 1431 meshes: index stride 2 in 1410 and 4 in 21; none of the 21 has 65,536 or fewer vertices. Vertex stride 20 in 919, 24 in 296, 32 in 170, 28 in 22, 44 in 18, 48 in 4, 8 in 2.
- Textures are ready for the GPU, with full mips, in archives stored without compression [CHECKED]: Almost all textures are BC7, including normal and metal maps; height maps are BC4. Nearly all have mips down to 1x1. Only one resolution (_0) is shipped, so there are no separate low-quality files. No archive entry uses the zlib flag, for any type, so textures and meshes need no unzip step. Evidence: Random 2500 of 24,170 .dds under /graphics/: BC7 2202, BC4U 228, half-float RGBA16F 30, DXT1 28, BC7 sRGB 3, DXT5 2; 2452 have the full mip chain. Resolution variants: 38,951 of 38,963 texture stems have only _0.
- Terrain is cut into tiles at several detail levels and loaded a few at a time [CHECKED]: Island terrain is shipped as a pyramid of tiles. Mesh pages have levels 0-10: 24,752 at level 0, 6,188 at level 1, 1,753 at level 2, down to 14 at level 10. Tint and height/normal pages have levels 0-6. Level 0 and 1 mesh pages average the same size, 65,736 bytes. When throttling is on, a new mesh page is not requested once 3 are counted, unless the caller forces it. Evidence: CTerrainMeshClusterTree::LoadMeshCluster 0x1423e8dc0: forced flag `cmp byte ptr [rbp+0x1b8],0` 0x1423e8dfd, throttle flag 0x1423e8e06, `cmp dword ptr [rsi+0x2c],3; jge` 0x1423e8e0c; the count is raised per request [decompiler]. Archive counts: 34,073 .tmc;
- Objects share textures, meshes and animations heavily [CHECKED]: Configs point to shared library files instead of having their own copies. In 4000 random configs, 36,031 texture references go to 7,330 different names (about 4.9 uses each) and 29,308 mesh/animation references go to 4,705 files (about 6.2 each). Common human animations are used by over 100 configs in the sample. Within one config, repeated models are less common: 385 of 3,381. Evidence: 4000 random of 12,757 base-data .cfg under /graphics/ (seed 117), references counted once per config. The texture count includes default textures and 2,941 entries with the value '0', so the real sharing is somewhat lower.
- New objects can be created in small portions with a self-adjusting budget (off in the shipped settings) [CHECKED]: A deferred creation system builds object visuals from a queue, some per tick. The budget starts at 200 (1 or 800 in other modes). It goes down by half of the growth of the render queue. When the queue is empty it grows by a quarter, or at least by 1. Its limits are 100 to 400 in the normal mode. The same flag gates deletions, at most 200 per tick. The flag sits at the offset of the setting OptimizeOutInactiveMeshes: the code default is on, but the shipped engine.ini has it false, so this path is normally not used. Evidence: Setting at struct +0x3a: `lea r8,[rsi+0x3a]` 0x143211745, default 1 at 0x14ec69aeb; seen as config+0x42 and tested at 0x143d646f7, 0x143d64a12, 0x143d64df0. Start value stored 0x143d64781 (0xc8 at 0x143d6477c).

**Corrections to keep in mind**

- Model LOD budget: in the shipped configuration it is 300 / 225 / 150 MiB, not 600 / 450 / 300. The factor 2 applies only when EnableGeneratedConfigs is off (engine+0x81 bit 0x20; set by the constructor at 0x1422ab013 and filled from the setting at 0x1483205a5). **[Job 165, 2026-12-29: installed addresses `0x1422ac143` (ctor word `0x6011`, bytes `66 c7 81 80 00 00 00 11 60`) and `0x1483216f5` (VM bytes, INFERRED); +0x81 bit 0x20 read at `0x1425583fd`/`0x1425584a7` confirmed; see "Job 165".]** The older note was right for normal use.
- shared/ configs: the normal switch is EnableGeneratedConfigs through the second route at 0x1425572ad..0x14255738a, not bit 49 of engine+0x220, which starts at 0. So the running game does use the shared/ copies with shipped settings; only the copy step from the settings struct to the engine object is inferred. **[Job 165, 2026-12-29: installed `0x1425583fd..0x1425584da`; switch bit 0x20 of `[0x14746f0c8]+0x81` confirmed; copy from the settings struct INFERRED (VM bytes); see ANNO117-07-EXECUTABLE.md "Job 165".]**
- LoadTexture: a texture request larger than 150 MiB is not loaded outside the counter; it goes to the 'Loading texture file {} failed' handler (0x142391859 -> 0x142391896 -> 0x142391d50). 7 shipped .dds entries are larger than 150 MiB, all listed ones terrain matalpha.dds at 225 MiB; how those are loaded was not traced.
- Mip-tail reads apply only to textures with array size 1 and known dimensions, not to types 1, 3, 5 and 7.
- Depth prepass: 'Model Depth (G-Buffer)' has pass bit 1 (callback 0x1422ad1a0). Bit 0x80000 (0x1422ad190) is the CutOut pass.
- Cluster building: the 85 % test is on a 16-bit slot counter (+0x1cc against +0x288), not on the memory budget, and building stops only when both the memory test and the counter test fail. The memory budget alone is not a hard ceiling there.
- Texture quality: type 9 textures also ignore the quality setting, and bit 8 of byte +0xa3 lowers the number of dropped mips by one.
- File thread: highest priority first is proven in raw code, and among equal priorities above 0 the newest request is served first.
- Buffer allocator: best fit is per page, with pages tried in order, not over all free pieces.
- .bfg companion files are 3.4 times smaller than the .cfg text over all 19,443 pairs, not 3.75.
- Vertex formats: 19 distinct formats counted, not 20. LOD totals over all 6,779 complete families: LOD1 69 %, LOD4 2.2 % of LOD0 triangles.
- Wildcard listing cache: the files exist (463, 9.9 MiB) but no code that reads them was found, so its effect stays INFERRED.

**The parent of the optimizations (2026-12-24)**

One number stands above the settings: `QualitySetting` in engine.ini (0 Low, 1 Medium, 2 High, 3 VeryHigh, 4 UltraHigh, 5 Custom; names 0x145445520 in the installed exe, 0x145440540 in the older one). DECOMPILED unless marked RAW. Addresses in this part are from the older exe unless they are marked installed.

1. The stored settings are one object (0x1472e0db8). The number is at +0x44. For each of the six presets it holds 28 bytes of single levels at +0x48 + 28 x number; the Custom levels are the sixth record (+0xd4). A reader takes `object + number x 0x1c + 0x48 + index`, index by the names at 0x146bd6250 (Water 0, Lighting 1, Shadow 2, Terrain 3, Texture 4, AA 5, VSYNC 6, Object 7, ViewDistance 8, Raytracing 9), and `FeedbackQualityLevel` (street life) as a 4-byte number at record +0x18.
2. The presets are written by the code, not read from a game file: 0x14ecbea40 in the installed exe (0x14ec69a70 in the older one), six cases of the jump table at 0x143212a24 (0x1432112d4). The object starts with number 2 (High): 0x14ecbeabb. PROVEN in the installed exe (2026-12-25), byte for byte; the table below is what its six cases write. Before the player changes them, the Custom levels are those of the last row.

   | Preset | Water | Lighting | Shadow | Terrain | Texture | AA | VSYNC | Object | ViewDistance | Raytracing | Street life |
   | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
   | Low | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 |
   | Medium | 2 | 1 | 1 | 1 | 1 | 0 | 1 | 1 | 1 | 1 | 1 |
   | High | 3 | 2 | 2 | 2 | 2 | 0 | 1 | 2 | 2 | 1 | 2 |
   | VeryHigh | 3 | 2 | 3 | 2 | 2 | 0 | 1 | 3 | 3 | 2 | 3 |
   | UltraHigh | 3 | 3 | 4 | 2 | 2 | 0 | 1 | 4 | 4 | 3 | 4 |
   | Custom, before the player changes it | 3 | 2 | 2 | 2 | 2 | 0 | 1 | 2 | 2 | 2 | 2 |

3. The game files say what a level means: `enginesettings/default.xml` and `extended.xml` for ViewDistance (point 2 of the next part), asset 2002022 for the street life (`UnitCountFactorByQualitySetting`, `ClippingInfos`), asset 28044 for units. `QualityPresetNames` in assets.xml has six texts and is read for the benchmark window (0x142a719b0). Everything else a level sets is in the code.
4. `rdgs::COptionsManager` (0x147469390, made by 0x142e1b600, the name is in the exe) is the manager in front of it. A new preset comes in through 0x14da80360, called by the settings script (0x14449b710) and the debug panel. A single change first copies the 28 bytes of the active preset into Custom and sets the number to 5 (0x142e1ea20 for the street life, 0x142e1d230 for a whole list, RAW). All of them then leave a finished settings block at the manager (0x14dc05a30, 0x142e81800: +0x1f8, waiting byte +0x26c, RAW) and call `SaveSettings`.
5. The main loop (0x14046e560 (installed exe: `0x14046e630`, looked up again 2026-12-27), RAW) takes the waiting block out once per pass and hands it to the renderer (command 9, `CRenderEngine::UpdateEngineSettings` 0x1422b9da0), which passes only the changed groups to its 49 managers.
6. Some game code reads the active record itself, without the renderer: the unit distances (ViewDistance: 0x143595630, 0x143145a70), the crowd size (street life: 0x14d52f190, 0x143c29e00) and 0x143c27560, which picks 0.3 / 0.5 / 0.75 / 0.85 / 1 by the Object level (RAW for the read; what the factor is used for was not traced).
   **WRONG for Crowds, Drawing (Codex desktop, Astra, Extra High), 2027-01-01.**
   The current actor read is in `0x143c2d470`. The former protected part address
   `0x14d52f190` now XORs RCX with an immediate, which establishes no quality read.
   See [Crowds in Anno 117](runtime/ANNO117-ENGINE-SETTINGS.md#crowds-in-anno-117)
   for the current signatures, controls and viewer consumers.
   **WRONG for the old ViewDistance entry points**, Drawing (Codex desktop,
   Astra, Extra High), 2027-01-01. Current code locates those positions inside
   functions starting at `0x143595580` and `0x1431456f0`. Neither dump showed
   a direct reference to the settings pointer used by the current camera setter.
   Do not use either as evidence for the Rust unit thresholds. Re-identification
   through the clipping records remains open.
7. So there are two parents: the preset above decides how much is drawn, and the frame function 0x1422b80f0 (installed exe: `0x1422b9220`, looked up again 2026-12-27) with its 7 ms budget and manager order (see above) decides when the work is done.

8. The game measures itself with scripts: `data/script/benchmark/benchmark.lua` (named by asset `BenchmarkScripts`) loads a saved game, waits until the assets are there and plays fixed camera flights between `StartBenchmarkRun` and `StopBenchmarkRun`. The part with the comment "load DLC02 savegame (hippodrome)" is switched off there but active in `benchmark_ext.lua`, with `benchmark2.a8s` and two flights (DATA).

UNKNOWN: what `DefaultGraphicsQuality` gives the settings script; its function 0x14445b9a0 jumps into protected code. NOT FOUND: code that picks the preset from the hardware. The functions that name the settings object write the number only on creation, when reading engine.ini, and in the setters of point 4. engine.ini also keeps `GPUVendorID` and `GPUDeviceID`; what they are used for was not traced.

**In Rust (2026-12-25):** `rust/files/src/quality/` (`rules_117.rs`) reads the names, the largest levels, the presets, the usual preset and the place of engine.ini from the installed exe, with the instruction bytes checked, the ViewDistance levels from the two files, and the player's choice from engine.ini, which is JSON and is only read. In the Custom block the game leaves out VSYNC (`cmp ebx, 6` at 0x143213bd0) and takes the lesser of the value and the largest level (0x143213be3); FeedbackQualityLevel is not limited there. Checked against the table above and one real engine.ini. What the levels of the other settings mean is not in it.

**Quality settings and limits (2026-12-23)**

Addresses are of the analysed exe. All of this was read in the decompiler, not checked again in the disassembly, except where RAW is written. "Settings" is the structure filled by 0x1422a92e0. Nothing here was taken from Anno 1800.

> **Installed-exe re-read, 2026-12-26.** The appliers were found and read as instructions: `0x1422aa410`
> (Object, AA, Raytracing, Water, Texture), `0x14a1e7bf0` (Lighting), `0x14a1ebad0` (Shadow) and `0x14a1ed400`
> (Terrain), all called from `UpdateEngineSettings` (`0x1422baed0` -> `0x1422a9320` -> `0x14a1e3be0`).
> Their complete level tables, including fields this section did not name and the macro polarity, are in
> `docs/anno117/engine/runtime/ANNO117-ENGINE-SETTINGS.md` section 3c. Where the two differ, 3c is the
> installed-exe read; the addresses below are leads from the older analysed build.

1. The user's levels: engine.ini is read by 0x143211530, the `Custom` block by 0x143212420, clamped to the table at 0x145714fc0. PROVEN in the installed exe (2026-12-25): the same three are 0x143212c80 (callers 0x1432116b0, 0x143211a50, 0x143211dd0), 0x143213b70 and 0x145719ee0, the level names are at 0x146bdb240, in the same order; QualitySetting (+0x44), the Custom levels (+0xd4) and FeedbackQualityLevel (+0xec) have not moved. 0x143213650 reads only debug switches (EnableDebugValidation, EnableGPUValidation, EnableDRED, EnableBreakOnWarnings, EnableStablePowerState, EnableGPUDebugMarkers). A switch for the eye adaptation is not among the names in these three. Largest levels: Water 3, Lighting 3, Shadow 4, Terrain 3, Texture 2, AA 3, Object 4, ViewDistance 4, Raytracing 4. Upscaling and frame generation have their own blocks; Window has EnableMaxFps and MaxFPS.
2. What a ViewDistance level means comes from `enginesettings/default.xml` or `extended.xml` (choice 0x1422b9ca0, readers 0x1422a7400 and 0x1422f61a0; in the installed exe the choice is 0x1422badd0, which takes extended.xml when its flag, bit 2 of +0x81, is set (`cmove` behind 0x1422bae2a, PROVEN), and the reader of a level 0x1422f72d0). That this flag is `ExtendedCameraDistance` of engine.ini, read to +0x38 at 0x143212e6f, is INFERRED by its name: the way between them was not followed. 0x1422a8590 copies the chosen 0x74-byte record to settings +0xc8.

   | ViewDistance level, default.xml (extended.xml) | 0 | 1 | 2 | 3 | 4 |
   | --- | --- | --- | --- | --- | --- |
   | ViewDistance | 450 (550) | 500 (650) | 550 (800) | 650 (1000) | 750 (1250) |
   | ObjectViewDistance | 375 (450) | 425 (525) | 450 (650) | 525 (800) | 600 (1000) |
   | ClusterStartDistance | 180 | 200 | 200 | 220 | 240 |
   | ClusterViewDistance | 400 (500) | 450 (575) | 500 (725) | 575 (900) | 675 (1125) |
   | Minimum size in pixels | 16 | 15 | 14 | 13 | 12 |
   | LODBias | 0.18 | 0.5 | 1 | 1.5 | 2.5 |
   | DClusterCacheSizeFactor | 1.2 (1.4) | 1.3 (1.6) | 1.5 (1.8) | 1.6 (2.0) | 2.0 (2.4) |
   | TerrainCacheSizeFactor | 1.05 (1.25) | 1.15 (1.4) | 1.25 (1.55) | 1.4 (1.65) | 1.55 (1.75) |
   | FadeDistanceMultiplier | 120 | 50 | 30 | 20 | 20 |
   | LODDistances | 0/0/40/110/375 (450 last) | 0/20/40/130/425 (525 last) | 20/40/70/150/450 (650 last) | 20/50/90/180/525 (800 last) | 30/60/100/200/600 (1000 last) |

   **Table confirmed from installed files, 2027-01-01**, Drawing (Codex desktop,
   Astra, Extra High). **WRONG** for the copy in item 2. The old address is
   inside the XML parser. The live copy is in `0x1422a96c0` (level bounds
   signature `4C 3B D2 73 4F`). The profile selector tests its input byte.
   The persisted camera flag shares the setter's offset. Initial propagation
   is unverified. ViewDistance in this table is file data only. Its direct
   load into the first tier field remains UNKNOWN. See
   [View Distance in Anno 117](runtime/ANNO117-ENGINE-SETTINGS.md#view-distance-in-anno-117)
   for the callers, field map and Rust differences.

3. LOD choice is by screen area x LODBias against LODAreas 0.25 / 0.057 / 0.015 / 0.0045 / 0 (0x1424b4f70), with LODMinDistances 0 / 5 / 10 / 15 / 20 (extended 5 / 10 / 15 / 20 / 30).
   **WRONG as a current function entry**, Drawing (Codex desktop, Astra, Extra
   High), 2027-01-01. That position falls inside another function. See the
   mesh loop in item 4 of the linked View Distance section for the current
   ordered area and squared-distance comparisons, including the bias twice.
4. Object setting: +0xbc = 50 / 60 / 70 / 85 / 100, +0xc0 = 3.0 / 2.5 / 1.8 / 1.4 / 1.0, +0xc4 on for levels 0 to 2. No LOD floor is written here.
   - +0xbc is the percentage of scattered props that stay. **Installed exe (2026-12-26; the old addresses below are +0x150 of these):** `0x142458310` (old `0x1424571c0`) does `0x142458382 mov rax,[0x1472E71B0]`, `0x142458389 imul ecx,[rax+0BCh]`, magic `/100` (`0x142458390..0x142458397`, `0x51EB851F >> 5`) and stores the result in `[rbp+0x258]`; it passes that to `0x14245b610` (old `0x14245a4c0`) at `0x14245846e` (list at own+2F0) and `0x142458611` (list at own+48). The formula is `threshold = floor([[[own+0x10]+0x20] * settings[0xBC]] / 100)`, where `[own+0x10]` is the manager handed over when the helper is made and `[own+0x10]+0x20` is the second percentage (writer not traced in this pass; called a percentage in the older note).
     - `0x14245b610` returns `al=1` = drop, `al=0` = keep (the caller removes the record in both cases and builds a model only for `al=0`). A null prop (`r8==0`, `0x14245b61c..0x14245b629`) returns 1. Kind `edi = [prop+0x38]` (`0x14245b639`); `eax = 1 << kind` (`shlx`); `test eax,33Ch` (`0x14245b642`); kinds outside the mask return 0 (always kept). The mask is bits 2, 3, 4, 5, 8, 9 = kinds 2 grass, 3 bushes, 4 trees, 5 special trees, 8 plants, 9 water (E46 kind table, `0x14abb0b80`).
     - Whole position: `r10d = trunc(float [rdx])` (x), `r11d = trunc(float [rdx+8])` (z) at `0x14245b64d/0x14245b651`; the 0x58-byte record passes `+0x20` (x) and `+0x28` (z) via `lea rdx,[rbx+20h]` (`0x142458467`), the 0x40-byte record passes `+4` and `+0xC` via `lea rdx,[rbx+4]` (`0x14245860a`).
     - **Trees (kinds 4, 5) have a first-come grid rule** (`lea eax,[rdi-4]; cmp eax,1; ja hash` at `0x14245b656..0x14245b65b`): if byte `+0x517` of own is 0 and the bit grid exists and `0 <= x < [own+0x200]`, `0 <= z < [own+0x204]`, it tests bit `x & 31` of dword `[grid + 4*(z*[own+0x208] + (x>>5))]` (`0x14245b661..0x14245b6b5`). Bit clear: the bit is ORed in (`0x14245b708..0x14245b70d`) and the prop is kept (`al=0`). Bit set: falls to the hash rule. If no grid, out of bounds, or `+0x517 != 0`: hash rule. After a hash-rule keep, kinds 4, 5 set the bit too (`0x14245b879..0x14245b8d7`).
     - **The hash rule** (kinds 2, 3, 8, 9 always; 4, 5 only in the cases above) is at `0x14245b723..0x14245b88e`: a 32-bit integer mix of the whole x and z (rounds with `0x9E3779B9`, `0x37FEC15C`, `0x5CBECE94`, `0x7E95761E`, `0x526F8883`), then `ecx = hash % 101` (magic multiply `0x446F8657`, `0x14245b857..0x14245b869`). `test esi,esi; je drop`; `cmp ecx,esi; ja drop` (`0x14245b869..0x14245b873`): with `esi == 0` or `hash % 101 > threshold` the prop is dropped (`al=1`); else kept (`al=0`). So for a threshold of 1 to 100 the keep share is `(threshold + 1) / 101`; threshold 0 drops every thinned prop.
     - **What own+0x210 is:** the data pointer of the bit grid at own+0x1F8 (0x20 bytes: vtable +0x1F8, width +0x200, height +0x204, stride dwords +0x208, data +0x210). It is made by `0x142243c80` (`0x14a9bb2d0`, width = first size arg, height = second >> 3, zeroed) in `0x14a9bb100`, called from the setup `0x142457ad0`. **PROVEN:** these bits are the CPU-side occupancy marks of the tree rule (one bit per cell for kinds 4 and 5), not a hide flag. `own+0x517` has only the reader `0x14245b6b7` (installed; old `0x14245a567`) and no writer in the installed exe; the constructor zeroes the dword at +0x516 (`0x1424574b8`), so the switch is always off and the tree rule always on. (The old check at 2026-12-23 stands in installed addresses.)
     - **Who fills the lists at own+0x2F0..0x2F8:** only `0x14245aa10` appends to it (`lea r13,[rcx+2F0h]`, vector push at `0x14245ab5b..0x14245abb2`; only caller `0x14aa4fb70` at `0x14aa4fbd7`, a thunk `0x14247c100` called by four async island-data callbacks `0x1424a8500`, `0x1424a8740`, `0x1424a92d0`, `0x1424a9510`). The source is the island data's own list object `[[data+0x100]+0x98]` (= `[data+0x198]`, data = `[task+0x20]` from `CSession::LoadIsland` / `LoadVolatileIslandData` jobs); `0x14245aa10` moves the element pointers over, transforms their positions by the island transform at `[data+0xF8]+0x30` via `0x1423fac30` (`0x14245ab3b`, `0x14245acdb`), adds the record counts to `[own+0x500]` (`0x14245ac6d`, `0x14245acfe`), re-reads each `.prp` via `0x142557d40` (`0x14245ae1c`), and empties the source list (`0x14245ae86`). So it holds **the island's own scattered props only** (island data loaded by the session); props of a building's .cfg never enter it. The helper is the 0x520-byte block made by `0x142456d70` at `0x14247a442` in `0x14247a360` (`ProcessSessionCreateEmptyIsland` `0x1422e77f0` / `ProcessSessionCreateTerrain` `0x14a372620`), stored at `[session+0x70]`; the frame slot `0x1425d8450` calls `0x142458310` at `0x1425d8574`. The helper's setup `0x14a9bb100` keeps `[own+0x10] = session`, `[own] = width>>3`, `[own+4] = height>>3`, `[own+8] = 8`, `[own+0x2E0] = min([[session+0x50]+0x260], 8.0)`. Kept props go into the cell grid at own+0x2C8 (`0x142463920`) with cell size own+0x2E0.
   - Trees have one more rule: the first tree on a map cell is always kept, so a wood gets thinner but no covered cell becomes empty. The byte +0x517 of the prop manager turns this rule off. The constructor 0x142455c20 clears it (4-byte zero at +0x516, 0x142456368, RAW), and no instruction in the exe that names +0x517 writes it. Checked again 2026-12-23 for hidden ways: the bytes +0x510 to +0x516 have their own readers and writers, but +0x517 has only the reader 0x14245a567, and in the code of the manager (0x142455000 to 0x142460000) and of its two makers no address nearer than the list at +0x4e8 is passed on. The manager is a block of its own (0x520 bytes, from 0x142479210 and 0x14247a160). INFERRED: the switch is never used, so the rule is always on.
   - +0xc0 is the spacing factor of the props the GPU generates (0x1425c5f30): a larger value means fewer plants.
   - +0xc4 draws particles into a smaller target: 0x1425a4210 creates `RT_PARTICLE_TARGET` with factor 0.5 instead of 1 and adds `RT_PARTICLE_DEPTH`. INFERRED: half width and half height.
5. Texture setting: level 0 / 1 / 2 gives +0x1e8 = 2 / 1 / 0, and the streaming budget 500 / 650 / 1,536 MiB (`CTextureStreaming::UpdateEngineSettings` 0x1423feee0). Mode +0x16dc = 1 takes 150 MiB off; 2 takes the smaller of half and 250 MiB less. Under further conditions a machine with more than 8 GiB gets 1/40, 1/20 or 1/10 of the rest on top. `CTextureManager::UpdateEngineSettings` 0x142602540 then goes through all .dds textures again. The number +0x1e8 is how many of the largest picture sizes (mips) are skipped inside the one file (0x142606f20, first half RAW): at least the texture's own minimum, never more than the file has, none for type 9; `_lod4_` textures follow a rule of their own. Anno 1800 opens a smaller file instead.
6. Shadow setting: +0x16c = +0x170 = 2048 / 2560 / 3072 / 4096 / 5120, +0x17c = 2 / 2 / 3 / 4 / 4, +0x180 = 200 / 250 / 300 / 400 / 500 (0x14a07ab40). PROVEN 2026-12-23: map size, most parts and reach of the sun shadow map, copied to the shadow manager by 0x1425e1c50. +0x178 = 0.25 on every level (it overwrites the constructor's 0.2). +0x188 = 0 / 0 / 1 / 1 / 1: the last part holds the whole view, for the fog. +0x164 = 2 / 2 / 1 / 1 / 1 is the shadow LOD offset used at 0x1425c2af1: at low settings shadows are drawn from a model one level simpler.
7. Terrain setting: +0x1dc = 0 / -0.15 / -0.3 / -0.5, +0x1e0 = 300 / 300 / 360 / 600, +0x1e3 = 2 / 3 / 5 / 8 (0x14a07ae80). INFERRED: +0x1dc is a mip bias. +0x1e0 is the base number of layers of the baked ground textures (`BakedTerrainTexArray`, 0x1425fdeb0): multiplied with 4 to the power of minus the bias and a screen factor, held between 80 and 2,048. +0x1e3 is handed to the update of those baked tiles as a number per update (0x1425feeb0, +0x590); INFERRED: a work limit.
8. Water setting: +0x154 = 0 / 1280 / 1280 / 1440, +0x158 = 16 / 32 / 64 / 128, +0x14c = 0.5 / 0.5 / 0.5 / 1.0 (0x1422a92e0). Ray tracing level 3 switches the bytes at +0x15c off.
9. Lighting setting: +0x148 = 1 / 2 / 4 / 4, but always 1 when anti-aliasing is off (0x14a079c20). Any ray tracing level turns +0x1ec and +0x1ee off. The bytes switch shader names (0x142582440): +0x140 off = `DISABLE_CLUSTERED_SHADING`, +0x141 `ENABLE_LOCAL_SHADOWS`, +0x144 `SHADOW_VOLUME_DAMAGE`; +0x148 is `SHADER_AA_SAMPLES` (0x1425d8d60). 0x1425bcc70 uses three bytes when it sets shader names (RAW): +0x1ed with `DISABLE_GLOBAL_ILLUMINATION_PROBES`, +0x1ec with `DISABLE_LSAO_SAMPLING`, +0x1ee with `DISABLE_LSSO_SAMPLING`; the first two also belong to the irradiance and occlusion probe textures (0x142452750). From other groups: +0x1fc `ENABLE_SSR`, +0x1f3 `ENABLE_RAYTRACED_REFLECTIONS`, +0x1f4 `ENABLE_RTAO`, +0x1f5 `ENABLE_RTGI`. +0x143 (off only at level 0) switches the pass 0x1425879f0: it shrinks the picture step by step in compute shaders and builds a second one from it. INFERRED: bloom and lens flare, from `cBloomInput`, `cBloomOutput` and `cLensFlareBlurred` in the set-up code just before it (0x142585e2d). CORRECTED 2026-12-23 (this was called a grass switch): +0x145 goes to the environment manager for fog, clouds and weather (0x142571be7, +0x7d6, RAW) and becomes mask 4 of `cEnvironmentFlags` (0x1425702e3, RAW). The ten masks set at 0x142570298..0x1425703b3 are the ten `EF_` names of the shipped `data/shaders/fx/environment.fx`; mask 4 is `EF_TEMPORAL_ACCUM_FOG`, and mask 2 (+0x7d7, set to 1 at the same place) is `EF_TEMPORAL_ACCUM_CLOUDS`. When it is on, `csVolumetricFog` computes one pixel of each 2x2 group per frame. 0x14a079c20 sets it to 1 at Lighting 0, 1 and 2, leaves it alone at 3, and then sets it to 0 whenever +0x6c (anti-aliasing) is not 0. So this saving works only with anti-aliasing off.
10. Only changed groups are applied: 0x14a076db0 compares old and new, sets bits in +0x250, and `CRenderEngine::UpdateEngineSettings` 0x1422b9da0 calls the 49 managers.

Street life (asset 2002022, reader 0x1429086f0):

11. Crowd size by quality: UnitCountFactorByQualitySetting 0.3 / 0.6 / 1 / 1.2 / 1.5; the limits are multiplied by the quality factor when the group allows it (0x143d3fa60).
    **Factors confirmed, Drawing (Codex desktop, Astra, Extra High), 2027-01-01.**
    Use the [current callers](runtime/ANNO117-ENGINE-SETTINGS.md#eight-direct-callers-of-the-population-getter)
    for this build. The earlier group address is unverified.
12. Upper limits per group: Inhabitants 3000, Productions 1500, Event 1000, Vehicles 750, Farmfields 750, ProductionsNonScaling 100, Tourists 40. Records of 0x14 bytes at +0x408 of the asset object, seven groups. The limit counts per area, per area and spawn group type, or per spawn group (0x143d3f8f0).
13. Near the limit (0x143d3dd00), only when the area flag at +0x178 is set: when less than (100 - DespawnUnitsOnLimitPercent) per cent of the room is left and the group has more than KeepUnitsCount units, DespawnFactor x the quality factor, rounded up, go at once. Such an area also gets twice the respawn delay. The function is virtual (slot 33 of 21 class tables) and is called by 0x143d3e950, only when the group's own next time (+0x18) has come. CORRECTED 2026-12-23 (an earlier version named the wrong object, 0x142cf4f10): the flag belongs to the area's unit manager, built by 0x143c31230, which starts it at 1 (0x143c31284, RAW); it has the unit table at +0x278 that 0x150a13010 searches for the groups. 0x143c32730 sets it on every run (0x143c32771, RAW) from 0x143c34ff0, and that test proves "out of view": 1 when the squared distance from the camera to the box of the area, times a camera factor (+0x64), is above the square of a limit (+0x16294 of the feedback data: `ClipDistanceMax` of the group `HugeVehicle` in `ClippingInfos` for the chosen quality level, copied by 0x150a589a0 from +0xa8 of asset 2002022; group order from the name table 0x145654740, the farthest of the four groups), or when the box is outside the six planes of the camera view; else 0. Also 1 when there is no loaded world. For an area out of view the wanted number of units is also multiplied by `TargetUnitCountFactor_OutOfFrustum` (+0x4b8, reader 0x1429086f0, name and offset at 0x1429091dc, RAW). It is shipped as 1, so in the shipped game it changes nothing, and the code run only for flag 0 in 0x143c32730 is skipped, among it an update call for every group (slot 3).
14. New units per call are held to a limit given by the caller and to the remaining budget of the area; MaxUnitSpawnPerAreaPerTick is shipped as 75. The caller was not traced.
15. Fade distances per kind (ClippingInfos), by quality level: animals 15-20 up to 50-55, people up to 100-110, vehicles up to 120-150. `HugeVehicle`: 130 / 200 / 400 / 450 / 500, fade range 40, from properties.xml; asset 2002022 does not list this group (INFERRED: it then keeps these defaults).
16. Unit quality (Feature Unit, asset 28044): ClippingDistanceNavalUnits 350 / 600 / 900 / 1200 / 2000, ClippingDistanceElements 128 / 192 / 256 / 384 / 512 (readers 0x1428b5a50, 0x1428b6c50); SchedulerUpdateInterval 3000 (0x142943180). Use: 0x143595630 takes the two values for the current quality level (+0x800 and +0x814 of the data) into +0xc4 and +0xc0 of the unit renderer, and 0x1435b62a9 picks one of them by the kind of unit (kind 2 gets +0xc4). INFERRED: +0xc4 is the naval distance. The interval is compared with the milliseconds since the last run (0x1433ecbf8, RAW): the incident scheduler does nothing until 3,000 have passed.

Game time and engine.ini switches:

17. The simulation runs in fixed ticks of 100 ms of game time. Each pass of the main loop (0x140469a30, clock 0x1472e0d78) adds real milliseconds x game speed (+0xb0) x a second factor (+0xb4). 0x142fb3bc0 allows a tick when the tick time +0x98 + 100 is not later than the game time +0x68 + +0x50 (0x142fb3ce5..0x142fb3cfd, RAW), and `CGameClock::NextGameTick` 0x142fb3e60 adds 100 ms and one to the tick counter. **WRONG addresses, 2026-12-30 (job 232):** those addresses are from an older build; today's loop is `0x140469b00` (`0x140469b40 4C 8B 35 B9 CA E7 06` loads `q[0x1472e6600]`), gate `0x142fb52e0` (`0x142fb5405..5423`), `NextGameTick 0x142fb5580` (`0x142fb59c3/cb`); fixed 100 ms ticks, real ms × `+0xb0` × `+0xb4` into step **confirmed 2026-12-30** at `0x14046a05f..083`.
18. At most one tick per pass, and time beyond the next tick is thrown away, so the game slows down instead of catching up. By arithmetic, speed 1 needs 10 passes a second, speed 2 needs 20 and speed 5 needs 50. The speeds are 1 / 2 / 5 (asset 140416, reader 0x14293efd0); 0x14e0246a0 holds the factor between 0.1 and the fastest speed. **Confirmed 2026-12-30 (job 232):** one tick per pass, excess thrown away, speeds 1/2/5, gate/step clamp at `0x142fb52e0`/`0x14046a5dc..628`; sustained rate `min(passes/s, 10*f[+0xB0]*f[+0xB4])`. **Corrected 2026-12-30 (job 232 refute):** the `[0.1, fastest]` factor clamp is NOT at `0x142fb52e0`/`0x14046a5dc..628`; the below-boundary helper `0x142fb5e40` computes `max(0.1f, min(f[+0x7C],f[+0x84]))` = normal-speed clamp 1.0 shipped and stores `f[clock+0xB0]` (`0x142fb5ebd`), not an arbitrary factor clamp to [0.1,Fastest]; protected mapping UNKNOWN. **WRONG addresses, 2026-12-30:** today's reader of asset 140416 is `0x1429406e0` (fields `+0x7C/+0x80/+0x84`); `0x14e0246a0` is in the protected area (not read); below-boundary clamp of the same bounds is in `0x142fb5e40`.
19. OptimizeOutInactiveMeshes (engine.ini object 0x1472e0db8, +0x42): 0x142c742d0, 0x143760160 and 0x143d646c0 act on it only when the session being worked on is not the active one (0x143d653b0). INFERRED: the meshes of sessions that are not shown are left out. Installed exe (2026-12-26): the object is [0x1472e6638], tested at 0x142c759d4, 0x143763a14, 0x143d67d67, 0x143d68082, 0x143d68460 and 0x143d6abc2; 0x143d68a20 compares the session with the active one; 0x143763a30 then clears flag 0x40 and sets 0x30 at +0x28. The shipped engine.ini has it off.
20. EnableAnimationPruning (+0x3d) is copied by 0x148320350 into bit 0x40 of byte +0x79 of the renderer's start-up options. The options are copied to +8 of the renderer, so the bit is tested at renderer +0x81 (0x14a2627e3 and 0x1422faf40, both RAW). When it is on, the animation manager loads `data/base/config/engine/animations.db`, and 0x1422faa90 (only if the list is not empty) goes through the blocks of each animation it loads: a block that is not in the list for that file is freed. This saves memory; an animation without a list would lose all its blocks, so the list decides what stays (DECOMPILED). Installed exe (2026-12-26): the bit is tested at 0x14a3e18d3 (renderer [0x14746f0c8] +0x81 & 0x40), before the list is read at 0x14a3e1960; shipped on.

NOT FOUND: code that sets +0x517 of the prop manager to 1 (see 4).

**Finding paths (2026-12-23)**

Read in the 117 exe on its own; nothing is taken over from Anno 1800. DECOMPILED in Binary Ninja unless marked. No timing was measured.

1. Two path caches per island (`CPathCacheArea`; 0x14306c160 updates the ones at +0x68 and +0x70). The game's debug panel (0x142cc0690) names them "CurArea (Sync)" (+0x68, 0x142cc3eb6) and "CurArea (Async)" (+0x70, 0x142cc3ed8), RAW. A pair of objects is stored once, the smaller id first, with a flag for the opposite direction (`GetOrRecomputePaths::lambda_1`, 0x142c66a60, entry +0x34).
2. A failed search is remembered: the entry without a path keeps the longest range that was tried (+0x30, valid byte +0x35; no range = the largest float). A later question inside that range is answered "no path" without a search (0x142c66660). A stored path longer than the asked range is refused at once too. Only targets without an answer are searched, all in one run (0x14d238660).
3. When the map changes, the changed rectangles are collected and given to both caches in one go (0x14306c160). `OnPathPlannerUpdateFinished` (0x142c68000) throws away only paths whose bounding box touches a changed rectangle, or, for the other kind of change, paths that could become shorter through it (0x142c6aa50). INFERRED: the two kinds are "blocked" and "free". The distance test counts diagonal steps (longer side + 0.4142 x shorter side), takes 3 off and multiplies with 2/3.
4. Broken paths that somebody has registered a range for are searched again in groups (0x142c68c80): the object with the most broken paths first (0x142ca6070), and in one run all partners whose range is at least half of the longest one. At most 9,999 runs per object (0x2710).
5. Changed map tiles are kept as a set of 8 x 8 tiles. `CPathManager::SessionGameTick` (0x142cbd660 -> 0x142cc5530) swaps the set for an empty one once per tick and handles the whole set, so several changes in one tile count once. What each tile sets off: see 13.
6. Unit paths can be calculated in the background (`IGroupBehavior::CalculateUnitPathAsync`, 0x143b6b4f0, used in the regular group update). `CalculateUnitPathImmediate` (0x143b6b3d0) calculates at once; INFERRED: it is for units standing where they may not be (0x143b6e740). 0x143b6af80 has three modes: 0 = at once on the calling thread, 1 = job through the dispatcher, 2 = job straight to the pool. Mode 2: no caller found; the only two callers of 0x143b6ac30 are the two functions above. The result object has a state: 0 not ready, 1 ready, 2 failed; the unit code looks at it later and does not wait (0x143b6caf0). `CPathPlanner::FindPath3D` (0x142cbdbc0) and `CAIUnitManager::CalculateAttackPath` (0x14313b3b0) use the same dispatcher.
7. Threads: the dispatcher (0x1404dd860) registers both its queues with thread group 5 (0x1404dd8f4 and 0x1404dd907 mov edx,0x5, RAW), named `AdditionalGame` in the table 0x14543bad0. That group gets the number of physical processor cores minus 2, but at least 3 (0x14041fcb1..0x14041fcc0, RAW; cores counted in 0x14041eb60; the start-up flag for this branch is set at 0x14223defa mov word,0x101, RAW). All groups together are kept to 62 threads (0x14826fb40). They run at normal priority. Other work uses this group too, so it is not a pool for paths alone.
8. The switch of the dispatcher (+8) pauses the jobs around a game tick. 0x14046a8f0 (installed exe: `0x14046a9c0`, looked up again 2026-12-27) turns it off, stops the queue and goes through the running jobs before the tick events are sent out (INFERRED: it waits for them); 0x14046c880 turns it on again and sends off the jobs that were kept waiting (0x148479ca0). INFERRED: background searches therefore never see the map while a tick changes it.
9. The search for the path caches (0x14326e190, workspace of 0x1500 bytes from a pool with a lock, 0x14ee17f50):
   - Connected areas first: starts and targets without a common area number are dropped (0x142cc4480 -> 0x1404d5e20). When nothing is left, no search runs.
   - With one start and a range, targets are dropped before the search when distance x 42 is above the limit (0x14326e5b0; the distance function 0x142c65280 was not read).
   - Eight directions. A step costs 64 x the value for the ground of the cell being left (four values at +0xa0), diagonal steps x 1.41421354 (0x143294ac0, 0x14329e710).
   - Without a range: A* with a heap; the estimate is the distance along x plus the distance along y, times 42 (0x2a, +0xe40; 0x143293c90, 0x143293fd0). With a range: a flood without estimate that ends at the first cell above range x 64 (0x143294550, 0x14ee78090). A third variant, also without estimate, runs when the word at +0xdec is 2 (0x143294130); see 16.
   - A cell that is already in the heap is not improved by a cheaper way found later.
10. Area numbers: the low 2 bits of a cell are its state (1 = blocked, 2 = not numbered yet, 0 = numbered), 24 bits above them the number. 0x1404ce890, called from 0x1404c9600, numbers all cells; on a layer with the flag +0x38 only the largest area stays usable.
11. Single units use another search (0x1404cf0c0), with five kinds of map storage. It compares the area numbers first as well (0x1404d5880).

More on the points above, traced 2026-12-23 (DECOMPILED unless marked):

12. Area numbers after a map change:
   - Changed rectangles wait in a queue (planner +0xb0). 0x1404cacd0 merges all rectangles of one island into one; if that is larger than 80 cells (0x50) on a side, it is cut into pieces of at most 80, and only pieces touched by a change are kept (0x1404cb3b0).
   - The queue is worked off in parts: per call at most a quarter of the queue plus 2, or the stored number at planner +0xb8 if that is larger (0x142cbd1b0). A big change is therefore spread over several ticks.
   - For each rectangle the blocked cells are read again, then the areas are renumbered, with the 9 movement layers as parallel jobs (0x14840c1c0, 0x14050dfe0).
   - The longest free stretch along the border keeps its number; the rest is filled again (0x1404cc250, 0x1404cb6f0). On layer 3 a small search, in a window 28 cells larger, first checks whether the other stretches are still connected; if so they get the same number. The whole layer is only numbered again when the numbers run out (above 0xfffffe, 0x1404cef70).
13. Changed 8 x 8 tiles (5): the hidden jumps at the end of 0x142cc5530 only clean up a value (jump table 0x142cc5c94, RAW). For each tile the objects touching it are collected (0x1433a2510), each object only once. Then each one tests its own state again, and only when that changed is more work done (0x14fb56150 -> 0x143721b70).
14. Which unit search runs (11; corrected 2026-12-24, an earlier version described two searches that no map uses):
   - The maps are made in one place only (0x142cbfa50 -> 0x1404cc5e0 -> 0x1404ce580). Its fixed list (RAW, 0x142cbff7a to 0x142cc0508) has ten layers. Layers 3 to 6 are storage kind 2. Layers 1, 2, 7 and 8 are listed as kind 2 but always changed to kind 3 (0x1404cc85f). Layers 9 and 10 are kind 4, views built from layer 1 or 7 together with layer 3. Kinds 0 and 1 are not used.
   - Kinds 1 to 4 share one search class (vtable 0x145445930) that picks its loop by mode (0x148472c20, RAW). Layers 1, 2, 7 and 8 have the flag +0x39 and use mode 2 (0x1404fe210). The others use mode 1 (0x1404fde60), or mode 0 when bit 0 of the request byte +0x75 is set.
   - Mode 0 steps in four directions, mode 1 in eight. A diagonal step is only tried when both cells beside it are free, so units do not cut corners (0x140519090). Mode 2 asks the map for each of the eight directions whether that step is allowed (0x140519810). INFERRED: mode 2 is for streets or other tracks.
   - Costs: 7 straight, 10 diagonally. In modes 0 and 1 occupied cells cost more: cost x count / 10, at most 2 x the cost (0x140521d90). The estimate is 1.125 times the real distance cost (0x7e0 and 0x360, divided by 256), so the search runs more directly to the target and may miss the very shortest path.
   - Not used in this version of the exe: modes 3 (0x1404fe5c0) and 4 (0x1404fea90, whole quadtree blocks while the target is 56 cells or more away). They need the flag +0x38, which is 0 for every layer in the list.
15. The search on the quadtree alone (0x14050eea0 -> 0x1405183a0) belongs to storage kind 0 (vtable 0x145445980, slot +0x30 = 0x1404da390, RAW) and is therefore not used by any map of 14. Its estimate is 1.1 times the distance cost (0x302 and 0x14a, divided by 100). The counts of occupied cells are collected and applied once per tick (0x1404debd0); this part is used by all kinds.
16. The third variant of 9 (mode 2) has no target: it spreads out until the range limit (+0xdf4) and returns everything it reached with its distance (0x143294ef0). Its callers (0x143271600, 0x1432734d0, 0x14d46a220) mark buildings in reach. INFERRED: it is the display of the street range. **[Job 174, WRONG 2026-12-29: in today's exe `0x143294ef0` lies inside `0x143294e20` (unordered_map insert, 670 B); `0x1432734d0` lies inside `0x143272db0` (StreetOverlay highlight list builder); `0x143271600` lies inside `0x143271440` (street connector/overlay helper); `0x14d46a220` lies in protected/partly unfollowed `0x14d467ecd`; `0x143294550` lies inside `0x1432944c0` (text/language map, 757 B). The street-range path steps from this note are INFERRED (not re-read today); do not cite these addresses as the path flood; see ANNO117-OBJECT-CONDITION-BITS.md "Job 174".]**
17. Moved objects: `CPathCacheArea::OnObjectMoved` (0x142c677d0) searches all remembered paths of the object again at once, in groups with several targets per search. Entries that are too far away even in a straight line are stored as "no path" without a search (0x142c6a820). There is no clean-up by age: the functions that remove entries (0x142c67130, 0x142c67e70, 0x142c672e0) have callers in four events only, searched in the whole exe (calls, jumps and stored pointers): an object is deleted (`CPathCacheArea::OnDeleteObject`, `CAreaPathManager::OnDeleteObject`), an object has moved, a map change was worked in (`CPathCacheArea::OnPathPlannerUpdateFinished`, 0x142c68000 -> 0x142c68c80), or nobody asks for a range any more (part of the last two).
18. Moving units: `CUnitSystem::UnitInternalTick` (0x14359c7e0) handles all units one step after the other in each tick of 100 ms.
   - Collisions (0x143b8d680): every unit is compared with every other one, without a grid (0x143beed60). Pairs more than 40 cells apart are dropped by squared distance (1600; 0x143beec04, RAW). The exact test of the remaining pairs runs as parallel jobs, 8 pairs each (0x143be5c60, RAW); the results are applied one after the other.
   - The exact test of a pair (0x143b8df50 -> 0x143b8e1c0, RAW): a unit is a line along its direction with a radius around it (length and radius per unit type, +0x64 and +0x68). First a cheap test with one circle around each unit; then the shortest distance between the two lines must not be larger than the two radii together. Units without a length are tested as circles.
   - The test runs for set moments: once for now (list 0x1472eb3a0: 0), which gives the push that keeps units apart, and three times for steering around each other, at the places the units will have after 0, 1250 and 2500 ms on their path (list 0x1472eb3b8, 0x147e81c00). Each unit type can switch either part off (+0x6d and +0x6c; both units of the pair need it). The strength of the steering depends on the distance of the two units now: it rises from 0 to full at 8, falls again to 0 at 30, and is 0 beyond that (0x143b8e742 to 0x143b8e786). INFERRED: the names push and steering, from the results each part writes.
   - Targets for fighting units (0x14358dd90): here there is a grid with blocks of 16 x 16 cells, and only blocks in reach are looked at. A unit looks for a new target only every 10th tick, extra targets are checked every 5th, both spread by unit id (0x14358ef40, 0x14f9603a0).
19. Load meter: the code of the meter is there, but its counter is empty (corrected 2026-12-24).
   - 0x142cbd1b0 writes average + 5 as a limit (ring +0xf0), and five places ask before they start an optional path: 0x143d350d4, 0x143d481b6, 0x143e2bb52, 0x143e3d359 and 0x150d275c1 (RAW). They create extra moving units, for example up to a wanted number per building (0x143d34af0).
   - All of them, and 0x142cbd1b0 itself, add a fixed 0 where the number of searches should come in. No other code that raises manager +0x4c was found (0x142c60000 to 0x143100000, 0x143b00000 to 0x143e40000, 0x150d00000 to 0x150e20000). The sum therefore stays 0, the limit stays 5, and nothing is ever held back. INFERRED: the counting was removed from the shipped version.
   - The debug panel shows the limit as "Allowed Optional Paths" (0x142cc2fd2, RAW).
20. The timer 0x143b83580 is the battle chant ("Barritus"), a sound, not path finding. Values from the asset "Feature Unit" (28044, SoundConfig; names bound in 0x1428b6440, fields +0x868 to +0x880): a unit that has another unit it is hostile to (INFERRED from the relation check 0x143589900) within 50 (`Barritus_DetectRange`) for 15 s (`Barritus_RequiredIdleTime`) starts the chant, for at most 22.5 s (`Barritus_MaximumChantDuration`), and then waits 60 s (`Barritus_ChantCooldown`). Every 100 ms tick compares each unit with the others of its region until the first one in range is found.

**Assets, texts, sounds, maps, saves and worker threads (2026-12-24)**

What the engine does to handle this data cheaply. DECOMPILED unless marked otherwise; file and asset counts are from the shipped files. No timing was measured.

Assets (one assets.xml, 53,140 `<Asset>` elements, 962 with a BaseAssetGUID):

1. Inheritance is worked out once, while loading. An asset (0x48 bytes) that names a template or base asset gets its own copy of every property of the base (0x1429c5fa0: it walks the base's properties, calls slot +0x40 of each to copy it and stores the copy), then its own values are read over it. Reading a value later never goes up to the base. This costs memory and saves time.
2. Assets are kept in a tree sorted by GUID. Properties of one asset: up to 3 in a small array inside the asset, compared one by one; more in a sorted array with binary search (0x142a90300). Keys are 16-bit numbers, not names.

The asset manager (`rdgs::CAssetDataManager`, constructor 0x143308ce0, created at app start in 0x140461de0; analysed build). PROVEN in code unless marked otherwise, checked on the shipped files (2026-12-24):

- Files. The shipped game reads `data/base/config/export/` in the order properties, templates, assets, audio_generated; developer mode reads `data/base/config/game/asset/` and a baseassets file as well (0x142a30f40, request kinds in 0x142a31bc0). Start options `/loaddlc`, `/loadalldlccontent` and `/loadonlyvanillacontent` choose the folders that are allowed (+0x150).
- Layout. An asset is an `<Asset>` of an `<Assets>` list, inside `Groups`/`Group`; a group can name another file with `FileName` (0x142a2c580). The GUID is the one of the asset's `Standard`. Files are read in pieces and joined (0x142a32c60, 0x142a2df80); a later asset with the same GUID replaces the earlier one.
- Where an asset starts (0x142a2bee0): `Template` first; only without one `BaseAssetGUID`, then `ScenarioBaseAssetGUID` (new asset made from the old one, which is taken away), then `DeletedBaseAssetGUID` (the old one is removed). A base must have been read before, otherwise the asset is dropped.
- Values (0x1429d0dc0). A tag that is not a known property is ignored; a property the base has is written over, any other is created with its defaults (`DefaultValues`, 0x1429c7010). Structs inherit field by field.
- Lists (for example 0x1428681d0, sounds 0x14283d2a0). When the tag is there, the inherited list is emptied first, also when the tag itself is empty. Each `Item` starts as a copy of the inherited item `VectorElement/InheritedIndex`, or as the default item (`DefaultContainerValues`) without a number or past the end. Without the tag the inherited list stays.
- Empty tags. A number keeps the inherited value (0x14042af00); a text becomes empty (0x14042a470).
- Scenarios. LoadScenario (0x143309f50) takes old layers off and puts the scenario's templates and assets on as a layer (0x142a30730, 0x142a30380); RevertScenarios (0x14330a4a0) puts the old assets back (0x142a2d7b0). ReloadAssetData is 0x1433098f0.
- Shipped data: 42,424 assets, 41,462 with a template and 962 with a base, never both, no GUID twice, every base read before it is used, no scenario tags. 54 empty lists take something away, 31 of them `Object/Variations`.
- UNKNOWN: who fills the set of GUIDs to leave out (+0x50), and what the flags +0x4c and +0x4e are for.

Texts:

3. Every language is a file of its own (13 `texts_<language>.xml`). The reader (0x1436a02a0) turns each text from UTF-8 into the 16-bit form once and stores it by LineId. The code that picks the file name was not read; INFERRED: only the chosen language is loaded.

Sounds (Wwise):

4. There is one list of five sound banks (`GlobalSoundbankConfiguration`); no other asset has a SoundBanks list. 19 bank files ship, most of them the same few banks once per spoken language.
5. Changing the list only moves the difference: 0x14459f6f0 (called at 0x142ff843c) compares old and new list, unloads banks that are no longer named and loads only the new ones.
6. A bank can be loaded without its sounds: 0x14459fc10 calls `LoadBank` when a flag is set and otherwise `PrepareBank` with content type 0, which in Wwise means structure only. INFERRED: the flag is LoadMedia; its default is 1 (properties.xml). Both calls return through a callback (0x14459fcc0) and do not wait.

Maps:

7. A map has a small companion file. To list or place a map the engine reads `.a7minfo` instead of the `.a7m` (the name is swapped in 0x1438daa70), at once or through the normal load queue (0x14223f750), chosen by its caller.
8. `gamedata.data` of a map is read whole into memory in one go and parsed there (0x142fc06d0 -> 0x1403f9e20).

Saving:

9. Saving also has three steps: the state is written into memory (0x14334d8c0), packed (0x1433536e0) and written to the file (0x14334e9c0). Packing is zlib at level 9, the highest and slowest (0x144dde040).
10. Packing is not always in the background. When byte +0x60 of the save request is set it is handed to another object (0x14f0fddf0, kept at +0x1b8); else the caller packs it itself. The `Session Backup` save clears the byte (0x14334c092, RAW). It can be cancelled: a set stop mark (+0x1c0) skips writing the file (0x14334c0de, RAW).
11. Autosave: 5, 10, 20, 30 or 60 minutes (AutoSaveIntervals). When the number of autosaves is reached the oldest is replaced (0x1431180b0). The data also has AdaptiveAutoSaveIntervals: 2 saves for 10 minutes, 1 for 30, 4 for 110, 1 for 170, 1 for 290 and 5 more without a time. INFERRED: recent saves are kept close together and older ones thinned out, so the disk does not fill up.

Worker threads:

12. The pool (0x14223de30 -> 0x14041fbc0) has nine queues, each with its own threads and priority:

    | Queue | Threads | Priority |
    | --- | --- | --- |
    | Base | logical processors, at most 3 | normal |
    | Background | 4 | below normal |
    | UI | 1 | above normal |
    | Game | 1 | normal |
    | Network | 1 | normal |
    | AdditionalGame | physical cores - 2, at least 3 | normal |
    | AI | 2 | below normal |
    | Render | 1 (the main thread itself) | highest |
    | AdditionalRender | 4 | time critical |

    AdditionalGame counts real cores (0x14041eb60, `GetLogicalProcessorInformationEx`), not logical processors. The total is held to 62 (0x14826fb40). The numbers and priorities are RAW (0x14041fcb1 to 0x14041fd9f, table 0x14543b788). A second mode exists (Base up to 10, AdditionalGame 1); which one the game picks was not checked.
13. The computer players have a queue of their own with low priority, so their thinking gives way to the game.
14. `CSessionGameJob::DoSessionGameTick` (0x14046fdc0) hands out the jobs of its list (+0x28 to +0x30) and returns without waiting for them (0x140470290 to 0x1404702ec, RAW). Without area work it starts the closing job 0x14046fd80 directly. INFERRED: otherwise the last job of the list starts it.

**When each drawing step runs (2026-12-24)**

The list of steps is in `docs/shared/engine/shaders-117-1800.md` ("Render pipeline"). 0x1422ab8e0 registers 162 steps, 3 of them only when a path tracer exists. The runner is 0x1422b99d0. No timing was measured.

1. Every step has a flag word (+0x28 of its record). The runner leaves a step out by these rules (RAW, 0x1422b9ab4 to 0x1422b9bc3):

   | Flag | The step runs only when |
   | --- | --- |
   | 0x1 | path tracing is on in the main view |
   | 0x2 | path tracing is off |
   | 0x4 | path tracing is off, or bit 0x400 of the path tracer's word +0xe94 is set |
   | 0x8 | this is the main view (+0x3c0; set by BeginFrame, cleared at the end of the frame). INFERRED: other views are small pictures such as portraits |
   | 0x10 | the deferred path is chosen |
   | 0x20 | the forward path is chosen |
   | 0x40 | also while byte +0x305 is set; then all other steps are left out. Set by `UpdateEngineSettings`. INFERRED: only the user interface is drawn while new settings load |
   | 0x80 | also when its renderer is not ready |

2. The game has two complete ways to draw, and the anti-aliasing setting (+0x6c) picks one (0x1422a93f6 to 0x1422a9480, RAW). Level 0 = deferred: surfaces are stored first and lit once per pixel. Levels 1, 2 and 3 = forward: each object is lit while it is drawn (+0x13c = 1, +0x13e = 1, 2, 3: PROVEN 2026-12-26, 2, 4 and 8 samples per pixel, `ANNO117-ENGINE-SETTINGS.md` 3c). So this setting changes far more than the edges. Never both: steps with 0x10 and 0x20 exclude each other.
3. Ray tracing level (+0x7c, 0x1422a94a2 to 0x1422a9587, RAW): 0 = off; 1 and 2 = ambient light and shading (+0x1f5) in quality 1 and 2; 3 = quality 3 plus reflections (+0x1f3); 4 = +0x1f1 and +0x1f2 without the other two. Level 4 is path tracing (0x1425a9930, see 'Open points of the last rounds, third part', 2). With ray traced reflections the screen reflections (+0x1fc) are switched off, and any level switches off two of the baked probe lookups (0x14a079c20), so the work is not done twice.
4. Lighting setting 0 switches SSAO off (+0x198); screen reflections (+0x1fc) are on from level 2. Screen space shadows depend on +0x194 (Shadow setting, 0x14a07ab40), water effects on +0x15e.
5. Every step then checks for itself whether there is something to do. Examples: animations stop without animated objects (0x142624390); model steps stop on empty lists (0x142624d50); ray tracing data is built only when asked for (0x1425cf260); outlines, desaturation, undiscovered area, rain and grass only when present. Water simulation, screen shadows and water effects belong to the main view only.
6. Upscaling (0x1426536f0) runs only in the main view and picks DLSS, XeSS or the third kind by +0x80. The sharpening step is skipped when an upscaler is on.
7. Recording is spread over four worker jobs (0x1422b95f0): the engine starts four, works on its own list meanwhile and then waits for all four. Bit 1 of +0x81 turns this off.
8. Four steps are empty: `Infinite Ground` (twice), `Debug Overlays` and `ImGui`.

**Work around the drawing steps in each frame (2026-12-24)**

Anno 117 has no separate renderers: 49 manager slots do both jobs. Their names stand in the exe (table 0x145569390, MT_COMMAND to MT_GRADIENT_CIRCLE). Four slots have no case in either factory (0x1422b44d0, 0x142359340): MT_STREET, MT_HOUDINI, MT_SIMPLYGON, MT_PROTOTYPE. DECOMPILED unless marked otherwise; no timing was measured.

1. Order. BeginFrame 0x1422b7ac0: finish work for the main thread, managers +0x78, then +0x80 (only while +0x3c1 is set). Frame function 0x1422b80f0 (installed exe: `0x1422b9220`, looked up again 2026-12-27): first the engine's slot +0x40 (0x1422b8810), which calls managers +0x50, +0x58, +0x60 and +0x68; then managers +0x70, +0x90, the drawing steps, +0x98, +0xa0. CORRECTED 2026-12-24: the first four slots were missing here. 42 functions hang on them; see 'First stage of the frame, per manager' and, for light, 'Light and shadows in each frame'.
2. There is a time budget per frame for work that may wait: 7 ms (constructor 0x1422aaf90, RAW; in the installed build 0x1422ac0c0, written at 0x1422ac226, PROVEN 2026-12-26). Time used is counted in +0x3a8 with the exact system clock (0x1403b1140), the budget is +0x3b0. A command can change it; 0 sets it back to 7 (0x1422c00c5 to 0x1422c00d8, RAW). Three users share it, in this order (two more use it too: materials, 'First stage of the frame, per manager', 3, and shaders, 'The basic managers in each frame', 3):
   - finished jobs that need the main thread (0x14041a510): what does not fit stays in the queue for the next frame,
   - the cfg manager's clearing up (0x1425558b0),
   - the ghost manager, which shows buildings while they are placed (0x142578a30).

   The time is checked after each piece of work, so one large piece can go over the budget.
3. Work is prepared on worker threads and collected late. Model changes go out as one job (0x142595220) and distance clusters as another (0x14256cd30). Before drawing, the managers for particles (0x14259e8b0), cloth (0x14ab90490), decals (0x14ac9b410), physics (0x1425af3b0), animation (0x1425281d0) and border lines (0x14252b710) wait for their own jobs. INFERRED: a thread that waits helps with jobs of the same queue (0x148263090).
4. Some updates have a clock of their own: one list of the running session handles one entry about every 100 ms (0x1425d7300), one value of the environment is sent every 250 ms (0x142571a30). What the two are for is UNKNOWN.
5. The light of the sky is computed again only when something asks for it (marks +0x3cdd and +0x3d08 of the scene), not in every frame (0x1425efb40).
6. The ray tracing manager does nothing outside the main view or without ray tracing (0x1425c8430). Distance clusters do nothing when byte +0x1ef is off.
7. Buffers for SSAO, shadows, light and environment are rebuilt only when the picture size changes (0x1425f43e0, 0x1425e26e0, 0x142581650, 0x142571a30).
8. Managers without work of their own use three shared functions that only pass the call on to their shaders (0x142524e90, 0x142391440, 0x142389e90).

**Light and shadows in each frame (2026-12-24)**

What limits their cost. How they look is in `docs/shared/fixes/rendering-and-materials.md`. DECOMPILED unless marked otherwise; no timing was measured.

1. Sun shadow, number of parts (0x1425e4530, RAW). t = ((h + 1) / 1.3) squared, held between 0 and 1; parts = t / [+0x1f0], rounded up, at least 1, at most [+0x1f4] (the Shadow setting). h is the larger height part of the camera direction and of the ray through the middle of the upper picture edge. From two parts on, one more is added when +0x200 is on. +0x1f0 is 0.25 (setting +0x178) and +0x200 is the part for the fog (setting +0x188); both copied at 0x1425e1c86 to 0x1425e1c9e (RAW). The angles are those of Anno 1800, from this game's own constants. The usual view from above therefore needs few parts. Byte +0x968 forces the largest number; its writer was NOT FOUND.
2. The parts are computed again for every view (0x1425e26e0). No rule that keeps a far part from an earlier frame was found.
3. Lamps are sorted into 8,192 cells of the view (0x142581fe0 gathers, 0x1425193e0 sorts; light manager slot +0x60). No job is started in it. A surface looks only at the lamps of its own cell.
4. Hard limits per view (RAW, 0x14251a680): 6,000 point lamps (0x1770), 512 spot lamps (0x200), 819 decals (0x333). The cells share one table of 512 x 256 = 131,072 entries (0x142580639).
5. Far or weak lamps are faded out and then left out: x = value of 0x14ab27140 (reach, colour and 1,024, divided by max(0.1, distance - 30)); brightness factor = (x - 0.1) / 0.9, held between 0 and 1 (0x14251a00b, RAW).
6. Lamp shadows (0x14247ceb0, local shadow manager slot +0x58). One depth picture of 4,096 x 4,096 for all lamps; a lamp gets six squares, a spot one, of 512, 256 or 128 pixels by importance. Limits per frame (RAW, 0x142588a09 to 0x142588a45): at most 4 lamps or 12 squares are newly started, at most 8 squares are drawn again because something moved, the most important first. A shadow that does not change stays in the picture. Fades take 500 ms. When the picture gets full, all lamps get smaller squares.
7. Glow in the air: the change from flat square to half sphere is at 128 pixels (0x142583d70).
8. The pictures for bloom and lens flares are rebuilt only when the size changes (0x142581650).

**First stage of the frame, per manager (2026-12-24)**

The engine slot +0x40 (0x1422b8810) calls all managers at +0x50, then all at +0x58, +0x60 and +0x68. 42 functions hang on these slots; the five for light, lamp shadows and particles are described above. DECOMPILED unless marked otherwise; no timing was measured. Eleven of the 15 entries without a function in the database are jumps to code that has one; the other four are a few instructions long (RAW).

1. Jobs start in this stage and are collected later (list above, point 3). Decals (+0x58, 0x1425691e0), physics (+0x58, 0x1425af3a0) and cloth (end of 0x14ab9c220) use one shared starter, 0x142540e00, which makes one job per entry of the manager's list and none when the list is empty. Border lines start theirs in packets of 16 (0x14252af40), models in 0x142626690 and particles in 0x14259e5b0. Animation is the exception: its jobs start earlier, at the end of the frame before (`CRenderInterface::EndFrame` 0x1422ca560 (installed exe: `0x1422cb690`, looked up again 2026-12-27) to 0x1425d6840 to 0x14252a270, handle +0x898, RAW).
2. Cloth has a limit for all pieces together (0x14ab9c220, RAW 0x14ab9c466). Cost of a piece = max(4, about 3 x 1.3^level - 1) x a count of its level (+0x180); level is at most 10. When the sum is over 320,000 (0x4e200), every piece goes down one level, once per call. A lower level is coarser; how it is chosen: 'Open points of the last rounds, followed up', 6. It waits for its own earlier job first. The second set of cloth jobs (+0x68, 0x142531f50) is packed so that one job holds about 10,000 (0x2710) of that cost, 16 jobs per call (RAW 0x142532184, 0x1425321c1).
3. Materials that wait to be finished (0x14258a820) use the time budget of 7 ms too: +0x3a8 against +0x3b0, only in the first pass of a frame (+0x3c1, RAW 0x14258a9db). They use it besides the three above. The time is checked after each material, so at least one per list is handled in every frame.
4. Physics (0x1425aeec0) uses the Jolt library. The ground exists only around one point: 3 x 3 squares of 15 m, each from 32 x 32 heights 0.5 m apart, and squares are made again only when the point enters another square (0x14242b950). Loose pieces move with a step of at most 0.1 s (0x1425b0550, RAW 0x1425b0605), so a slow frame does not become one large step. Finished pieces leave the list.
5. Water (0x14260d040): a mark for new work is set at most once every 33 ms of game clock (0x21); after a gap of 165 ms (0xa5) or more the missed steps are dropped instead of made up (RAW 0x14260d0dc to 0x14260d112). INFERRED: this is the wave simulation, about 30 steps per second. **WRONG on address, 2026-12-30 (job 232):** `0x14260d040` is inside `0x14260c8d0`, a texture load (`call 0x142603cb0` for caustics/foam); the wave step gate is `0x14260e190` (`0x14260e235..260`: `cmp eax,0A5h`, `add ecx,21h`), phase clock `0x14260e607..631`; the 33 ms/165 ms game-clock rule is **confirmed 2026-12-30**; refined 2026-12-30 (job 232 refute): gap <165 runs catch-up loop `while (due+33 <= now) due += 33; due += 33` (`0x14260e250..257`), gap ≥165 resets `due=now+33` and drops missed steps (not just "advance by 33"). The main processor also reads 393,216 bytes (0x60000) back from the graphics card when they are ready (0x142352d40). INFERRED: wave heights.
6. Terrain (0x1425f9ae0) does its work once per frame, not once per view: it takes over finished texture parts and starts one split loading of a streamed texture. 0x1425f9c00 asks for the textures of terrain pieces in use.
7. Sky (0x1425ef3b0) makes the cube map of a sky once per file name and keeps one that is no longer used for 5 frames (RAW 0x1425efa16).
8. Ray tracing (0x1425c8580) frees old data only 2 frames after its last use (RAW 0x1425c85ff), and only in the main view.
9. Border lines (0x14252b280): at most 20 (0x14) lines get this drawing work per call (RAW 0x14252b3b7), and a line is rebuilt only when it is marked as changed (+0x68).
10. Models (0x142595450) empty two lists of waiting models (+0x15a0, +0x1588; what separates them is UNKNOWN) and hand them to jobs. At most 15 effects at randomly picked models start per call (0x1424baeb0; INFERRED: effects) (RAW 0x142595790), fewer when the list is short (a tenth of it plus one).
11. Work for the main view only (+0x3c0): config fades (0x142555580), environment (0x142570df0), gradient circles (0x14257aec0), light probes (0x1425bc800), outlines of the post effects (0x1425b5520), spline upload (0x1425f2700, only when marked as changed), undiscovered area (0x142608250), session terrain (0x1425d74e0), water. INFERRED: portraits and other small views skip it.
12. The visibility map of a session is updated only for objects on its waiting list (0x1425d74e0, text `UpdateVisibilityMap {}`). The coarse terrain picture is made once, when all parts of the terrain are there (0x142478730).
13. A picture of the misc manager is thrown away after 5,000 ms (0x1388) without use (0x1425914b0, RAW). INFERRED: 'without use'; the code only compares a time stamp (+0x70).
14. Shaders: while new settings load, byte +0x305 leaves out nearly all drawing steps ('When each drawing step runs', flag 0x40). 0x1425d8920 clears it as soon as three waiting lists of the shader manager are empty (RAW).
15. The sun shadow function (+0x50, RAW 0x1425e2a80) does nothing while byte +0x1d9 is off, and it is off in a normal game (debug picture, see 'Open points of the last rounds, second part', 3); otherwise it runs 0x1425e5690.
16. Small ones: ghost (0x142578a00), debug (0x14ac8c120) and distance clusters (0x14aca3af0) only free old buffers (0x1424699c0); scene (0x1425d6010) stores the frame number; sprites (0x1425f4000) clear two pointers; inland water (0x14acdc800) sorts its areas by visibility into three lists; decals (0x14ac9a3b0) pick their LOD; 0x142563260, 0x142595b00 and the end of cloth +0x60 bind one buffer.

**The basic managers in each frame (2026-12-24)**

Command, statistics, buffer, texture, shader, material, constants and GUI come from the second factory 0x142359340. Their tables: command 0x14556b328, statistics 0x14556bcd0, buffer 0x14556b490, texture 0x14556bae8, shader 0x14556b668, material 0x14556b7e8, constants 0x14556b210, GUI 0x14556b9a8. All slots called per frame (+0x50 to +0x80, +0x90, +0x98, +0xa0) were listed from these tables. DECOMPILED unless marked otherwise; no timing was measured.

1. Nothing that the graphics card may still use is freed or used again before 2 frames have passed. Command lists and their memory (0x142389aa0, 31 (0x1f) x 3 waiting lists), buffer pools (0x1423b52b0, RAW 0x1423b52f6; 0x14239f580, nine lists) and replaced shader pipelines (0x1423840f0) all test 'frame of release + 2 <= current frame'. So the main processor does not wait for the card here.
2. Buffers (0x142387e80): only in the first pass of a frame (+0x3c1). A ring of buffers moves on by one place; a second ring (INFERRED: the old one after the ring grew) is given back when it is empty and at least half of the first ring is free.
3. Shaders (0x1425d8960): finished shader files are taken over at most 64 per frame (engine +0x7c, constructor 0x1422aaf90 (installed exe: `0x1422ac0c0`, looked up again 2026-12-27) writes 0x40, RAW; a command can change it, 0x1422c0387) and within the shared budget of 7 ms (RAW 0x1425dffb5 to 0x1425dffcf). So five parts of the engine share that budget. At least one is taken over per frame. [marked 2026-12-28 (job 92): today's value is raw `0x1422ac13c C7 41 7C 40 00 00 00 mov dword ptr [rcx+7Ch],40h` in constructor `0x1422ac0c0`; the command writer read in today's exe is `0x1422c14b7 89 48 7C mov dword ptr [rax+7Ch],ecx` in replay handler `0x1422c0ae0` (preceded by `0x1422c14b0 mov rax,[14746F0C8h]`); `0x1422c0387` lies in `0x1422bf5e0` and is not a writer of `+0x7C`. See Job 92.]
4. Shader pipelines (0x1423840f0, from the shader manager's +0x90): made by jobs. At most 3 x 64 = 192 run at the same time (RAW 0x142384205) and at most 16 are started per call (RAW 0x14238428d), which means per drawn view. INFERRED: this keeps new materials from stopping the picture. See 'What is drawn while a shader pipeline is missing'.
5. The pipeline file on disk (pso_cache) is written by a job (0x14238fd80) only when nothing is loading or waiting any more, something has changed, and at least 30,000 ms (0x7530, RAW 0x14238fe8a) have passed since the last time. INFERRED: that this job writes the file. [WRONG, 2026-12-27 (job 83): 0x14238fd80 is not a function start; the save-job object mgr+0xa8 (vtable 0x145571f10 slot +0x10 = 0x1423a1ad0) calls writer 0x142385d50, which serializes the library (0x142386404 call 0x144996fa0) and writes <PSOCache>; the trigger is frame slot +0x90 0x142390eb0, 30,000 ms confirmed (0x142390fba add rax,7530h / 0x142390fc3 jb).]
6. Textures, +0x78 (0x1423915c0), once per frame: if the copy work of the last round is not finished on the card, nothing new is done. If it is finished, the textures of that round are switched to ready (0x142393440, which also gives their size back to the 150 MiB read cap, RAW 0x142393485) and the next round is started as a job (0x1423931f0). A round is filled newest first up to the size of the upload buffer minus 20 MiB (0x1400000, RAW).
7. Textures, +0x80 (0x142601d50): the four waiting lists by priority, see the refused texture request in the open list.
8. Textures, +0x70 (0x142602310), once per frame: the texture atlas table is sent only when it changed; the feedback buffer, in which the card notes which textures it needs, is cleared on the card (0x1424022c0).
9. Textures, +0xa0 (0x142607350): objects of two lists (+0x1848, +0x1858) that were not used for more than 10 frames (RAW 0x1426073ac) give their buffers back (0x14a26a620). They are films, see 'Open points of the last rounds, followed up', 7.
10. Pictures whose size depends on the screen are made again only when that size changes (0x1426019d0).
11. Materials (0x14238c9e0), once per frame: first the waiting materials within the time budget (0x14258a820), then the index table and the material tables are sent to the card, each only when it is marked as changed (+0x195c; +0x3c of a table, 0x14261a440).
12. Constants (0x142563260) only bind one buffer.
13. GUI: buffers that were not used for more than 300 steps (0x12c, RAW 0x14250b9c1) are freed, one per call and window list (0x14250b980). The counter (+0xc0) was never seen to rise, see 'Open points of the last rounds, followed up', 8. The drawing records of a frame go back to a store and are used again (0x14257ca50), so no memory is asked for each time.
14. Statistics (0x1423913e0) only set a counter to zero in the main view. The buffer manager's +0x98 (0x142388000) only reads four values and does nothing with them (RAW).

**What is drawn while a shader pipeline is missing (2026-12-24)**

Short answer: nothing. The draw is left out for that frame and the engine does not wait. No stand-in shader was seen. DECOMPILED unless marked otherwise; no timing was measured.

1. A pipeline record holds the pointer (+0), a kind (+0x14: 0 = drawing, 1 = compute, 2 = ray tracing) and a ready byte (+0x15). `CPSOCreatorFS::Execute` (0x1423867c0) builds the pipeline, writes the pointer and then sets the byte (RAW 0x142386850).
2. The step that applies a shader (0x14237b260, slot +0x28 of the pass table 0x14556c1e0) returns 'no' when the record is missing, the byte is 0 or the pointer is empty (RAW 0x14237b294 to 0x14237b2ab). It has no wait. The common entry 0x1424e8720 hands that 'no' on; it has 193 call sites. Of these, the model step and the texture feedback step were read; both then draw nothing. So a drawing step or a compute step whose pipeline is missing falls out for that frame.
3. Models have the same test once more in the draw list (0x142624d50, RAW 0x142625065 to 0x142625083). INFERRED: a new object appears a little late, and each pass (depth, shadow, colour) appears when its own pipeline is ready.
4. Who decides 'now' or 'later': the fifth argument of `CShaderManager::LoadEffectFile` (0x1425dd9f0), kept in byte +0x156 of the shader. The three request functions 0x1423b2260 (drawing), 0x1423b25d0 (compute) and 0x1423b28a0 (ray tracing) read it:
   - 0: the pipeline goes on a waiting list and is made by a job (at most 192 at once, 'The basic managers in each frame', 4).
   - 1: it is built at once by the calling thread. If it is already on the waiting list, the thread takes it out and builds it itself; if a job is building it, the thread waits for the running pipeline jobs (0x140420ab0, RAW 0x1423b26cc). These are the places where a stutter can come from.
5. Of the 87 places that load a shader, 49 pass 0, 35 pass 1 and 3 pass a variable. With 1 (needed for every picture or for the data of other steps): among others copy.fx, composite.fx, upscaling.fx, eye_adaptation.fx, desaturation.fx, gui_font.fx, phoenix_gui.fx, particle_bindless.fx, prop_visibility.fx, model_data_updater.fx, process_mesh.fx, terrain_compress.fx, texturefeedback.fx. With 0: among others light.fx, shadow.fx, deferred_shading.fx, model_culler.fx, animation.fx, sky.fx, terrain_baking.fx, water_ocean.fx, ssr.fx, raytrace_gi.fx, posteffect_fsr.fx. INFERRED: the ones with 1 are loaded when the managers start, so not while playing.
6. Materials pass bit 3 of their byte +0x8c (0x142612000, RAW 0x142612723 to 0x142612766). `GetMaterialThreadSafe` (0x14258e4e0) clears it, so materials asked for while objects load are built by jobs. Code that sets the bit was NOT FOUND, see 'Open points of the last rounds, followed up', 2.
7. After a change of settings all pipelines may be made again. Then byte +0x305 of the shader manager holds back nearly all drawing steps, and new views (0x1422b9460), until the waiting lists for shader files are empty ('First stage of the frame, per manager', 14). So a change of settings gives one longer pause instead of many missing objects.
8. A pipeline is asked for by a hash first (0x140b5d3a0). The same pipeline used by many materials is therefore built only once, and the pso_cache file saves the work for the next start.

**Open points of the last rounds, followed up (2026-12-24)**

DECOMPILED unless marked otherwise. No timing was measured.

1. Loading a session and shader pipelines: `CSessionLoaderJob::UpdateState` (0x142fbc9b0 (installed exe: `0x142fbe0d0`, looked up again 2026-12-27)) has 13 states (0 to 0xc) and runs either in the main loop's frame function (0x14046a8f0 (installed exe: `0x14046a9c0`, looked up again 2026-12-27), call 0x14046ad7c) or in a second function (0x14d9a8210), depending on the low two bits of its +0x38. States 9 and 0xb run only from the second one. No state itself tests shader pipelines. The two pointers to the shader manager (0x147469d58, 0x147469a18) are loaded by 95 functions, all in the address ranges of the renderer. INFERRED: loading does not wait for pipelines. Not excluded: a check inside a function called by a state, or a result handed over by the renderer.
2. Material bit 3 (+0x8c, 'build pipelines at once'): in the whole exe no instruction was found that sets it. All writes at this offset were listed by their bytes; the ones in the material code clear it (0x14ae667e0, 0x14258e4e0, 0x14ae79120, 0x142612000) or change other bits (1, 2, 4 and 0x10). INFERRED: materials never build their pipelines at once in this exe.
3. While the engine settings are applied, `UpdateEngineSettings` (0x1422b9da0) sets byte +0x3c5 of the engine to 1 and back to 0 at the end (RAW 0x1422ba100, 0x1422ba27b). In that time `LoadEffectFile` uses 'at once' instead of the caller's choice (RAW 0x1425dda2a to 0x1425dda47) for the shader object written at 0x1425de066.
4. Pass kind +0x3bc is an argument of the renderer command 6 (sent by 0x1422ce080, received in 0x1422ca380):
   - 1: the normal frame of the main loop (RAW 0x14046eb96, in 0x14046e560 (installed exe: `0x14046e630`, looked up again 2026-12-27)).
   - 2: a frame with its own target number (+0x130 of its object), sent by 0x1491ae170 (RAW 0x1491ae182). It is a 3D scene inside the interface, see 'Open points of the last rounds, second part', 2. Many steps test for 2, among them `ComputeScreenSpaceShadows` (0x142480d70) and the model step (0x142624d50).
   - 0: the picture atlas for distant objects, GENERATE_IMPOSTOR_ATLASES (0x142427650 (installed exe: `0x1424287a0`, looked up again 2026-12-27)).
   Cloth wind and decal LOD, which test for 1, therefore run only in the normal frame.
5. Shadow byte +0x1d9: at the start 0x1425e1c50 copies 32 bytes of the settings (object in 0x1472e1930, +0x160) to +0x1d8 (RAW 0x1425e1c86). So +0x1d9 is settings byte +0x161, and +0x1d8 is +0x160. The constructor 0x14ada9520 sets the first of them to 1. It is a debug switch, see 'Open points of the last rounds, second part', 3.
6. Cloth level, 0x14abac3a0, once per call for each visible piece:
   - Wanted level = 7 x (1 - clamp((distance - 20) x view factor / 60, 0 to 1)), cut to a whole number (RAW 0x14abac573 to 0x14abac59c; the numbers are read at 0x14631f604, 0x14631f6e8 and 0x14631f548). Near cloth gets 7, far cloth 0, so a higher level is finer.
   - The level moves toward it by one step, and only when the counter +0x228 is 0. It counts up and returns to 0 at 8 (INFERRED: every 8th call).
   - The next level (+0xc8) is set to 0 first (0x1425332f0) and then chosen again here; pieces that share one cloth take the highest. So the cut by the limit of 320,000 ('First stage of the frame, per manager', 2) lasts for that call only, and the piece can go up again at once.
   - A finer level that does not exist yet is made by a job, one at a time (list +0x190).
7. The two lists of the texture manager hold films: 0x142603490 sends names ending in .bik or .bk2 to 0x1426044d0. +0x1848 is a tree sorted by name (one film is shared), +0x1858 holds films that were asked for as not shared. The film object 0x1422fc140 knows folders for fhd and 4k. So the 10-frame rule of 'The basic managers in each frame', 9, gives back the buffers of films that are not shown.
8. GUI counter +0xc0: the constructor sets it to 0 (RAW 0x14257bff7). A buffer copies it when it is filled (RAW 0x1423a9598) and 0x14250b980 compares. No instruction that raises it was found among the functions that load the GUI pointer 0x1472e1a08 or in the GUI manager's code range. INFERRED: it stays 0, so the '300 steps' rule never frees a buffer in this exe.

**Open points of the last rounds, second part (2026-12-24)**

DECOMPILED unless marked otherwise. No timing was measured.

1. When a cloth level takes effect: 0x14230fae0, which works out the shape of one piece, copies the next level (+0xc8) to the current one (+0xc4) at its end and clears the 'to do' bit 0x40 of +0xaa (RAW 0x14231093f to 0x14231095b). So a new level counts from the moment the piece was calculated with it. Before that, the job starter 0x142531f50 has the levels that are still missing made, up to level 10 (0x14230d830 to 0x14a2d4530).
2. Pass kind 2 is a small 3D scene inside the interface. The sender 0x1491ae170 is slot +0x18 of a table (0x1454caad8) of one manager object (global 0x1474695a0, constructor 0x14919eb10). It names its lock RenderTargetSceneCreate, its scenes scene_rtt_{} (0x1491af900) and its pictures rtt_%d (0x1491aafa0). So steps that test for 2 are left out or changed in such pictures. Its users lie in four address groups (0x140b58xxx, 0x140be3xxx, 0x14461xxxx and 0x14462xxxx, 0x1448b4xxx). Which windows of the game they are is NOT FOUND: the class names are scrambled in the exe and these functions hold no readable names.
3. Shadow byte +0x1d9 is the debug picture of the sun shadow map, not a game setting. When it is on, 0x1425e1c50 makes a texture named RT_SHADOW_DEBUG at +0x240. Settings byte +0x161 is 0 from the constructor (word 1 at +0x160, RAW 0x1422a6def) and again on every Shadow level (0x14a07ab40, RAW 0x14a07ab5c). A direct write of 1 was not seen. So the function at +0x50 (0x1425e2a80) does nothing in a normal game.
4. The list at +8 of each manager holds one helper object per drawing step, not shaders (this corrects the earlier wording 'own shader objects'). 0x1422ab8e0 enters the drawing steps by name; 0x1422b4040 then asks the step's manager for an object: slot +0xc0 (0x142589460) makes it (slot +0xd8) and adds it to the list; +0xc8 takes it out again.
   - The manager slots +0x90, +0x98 and +0xa0 call the slots +0x18, +0x20 and +0x28 of all these objects (0x142389d40, 0x142389df0, 0x142389e90).
   - All 26 object types behind the manager tables that use 0x142589460 were read. +0x20 is empty in all of them. +0x18 is used by one (0x14558b358: it counts vertices and indices of a list and gets buffers that are large enough, 0x14aa66510). +0x28 is used by two (0x14558f860 and 0x145581ad0): both only set their lists back to empty.
   - Viewer impact: none. These calls cost next to nothing.

**Open points of the last rounds, third part (2026-12-24)**

DECOMPILED unless marked otherwise. No timing was measured.

1. Loading and the renderer: the loading code raises the renderer's time budget per frame (+0x3b0) instead of waiting. 0x142fbdad0 sets it to 40 ms (0x1422ce910, RAW 0x142fbdd3a to 0x142fbdd47); loading state 8 in UpdateState sets it back with 0, which means 7 ms (RAW 0x142fbce51 to 0x142fbce60). A second pair does the same: 0x140e85d00 sets 40, 0x140e81f70 sets 0. So pipelines and materials get more time per frame while a session loads. The large functions of the loading job hold no direct call to a renderer wait; calls further down were not all followed.
2. Path tracing: the path tracer (global 0x1472e1a00, 0xf08 bytes) is made in 0x1422b44d0 only when the device answers yes to feature 2 (slot +0x108, RAW 0x1422b4e25 to 0x1422b4e35). 0x1425a9930 switches it (+0xe9c): on when ray tracing level +0x7c is 4 and settings byte +0x13c is off, or as a caller orders. This proves that level 4 is path tracing. The effect file data/shaders/fx/pathtrace.fx is loaded only when it is switched on. The runner 0x1422b99d0 reads the same byte for the step flags 0x1, 0x2 and 0x4. The step 'Path Tracing Screenshot Accumulation' (0x1425a6400) returns at once unless a picture is being collected (+0xeac is not -1); at the end it writes pttest.dds.
3. Area lights: 0x142583d70 keeps up to 10 pictures. A new picture takes the first place that is empty or whose counter (+0x320, 40 bytes per place) is 20 or more (RAW 0x1425854b0 to 0x1425854ce); with no such place the light gets none. 0x1425872c0 copies the picture with a compute shader in groups of 8 by 8 (AddAreaLightsTex) and 0x142587520 filters its smaller levels (AreaLightsTmpFilterTarget). This is done when a picture is new, not in every frame. What raises the counter was not followed.
   - E13 (in progress, read 2026-12-26 in the installed exe): `0x142584EC0` is the
     lamp upload. In the block at `0x142586459..0x142586679` it tests the owning object's
     `+0x80` pointer and byte `+0xAC`; a picture slot at `+0x2F8` is created with a
     `0x400`-word descriptor and named `AreaLightsTex` (`0x142586514`), then each of
     `+0x300` slot entries is 40 bytes (`+0x320` counter, limit `0x14` = 20; at most
     `0x0A` = 10 slots). It calls `0x142588410` (`AddAreaLightsTex`) at
     `0x142586668`; this is the area-light buffer path.
   - The shipped `data/shaders/include/functions_light.fxh` (13,711 bytes,
     `shaders.rda`) defines `AreaLight` as 5 float4s per light (80 bytes): Position+Type,
     Data1+Flags, Data2+Range, Color+TexSlot and one `asuint` shadow-slot float4. Its
     `Type` constants are QUAD=1, ELLIPSE=2, SPHERE=3, STAR=4, LINE=5. This is the
     **shader's** area-light enum, not yet tied to the `.cfg` LIGHT `Type` values 5, 6
     and 8. The buffer fields/formulas for those cfg types remain open.
4. Shadow byte +0x968: the constructor 0x14ada9520 writes 0 (RAW 0x14ada9887). When it is on, 0x1425e4530 always takes the full number of shadow parts (+0x1f4). A direct write of 1 was NOT FOUND, so the number follows the camera (INFERRED).
5. Lamp fading 0x14ab27140 (RAW): fourth root of (red + green + blue), times the three factors handed in, times 1,024 (0x14631f848), divided by the larger of 0.1 (0x14631eb74) and distance - 30 (0x14631f670).
6. The drawing steps that were not read (stubs in 0x1422ad200 to 0x1422adb10):
   - Decals before and after streets (0x14aa7bf90, 0x14aa7c5a0), debug (0x1424db900), cloth (0x14a2c4690, reflection 0x14230d230) and physics (shadow 0x14ae8fa30, transparent 0x14ae92080) compare the kind of the present pass with a mask of what the lists hold, and leave at once when nothing fits.
   - Inland wetness mask (0x142514fe0), ocean wetness mask (0x142358e40), apply wetness (0x14ab0c100) and inland reflection mask (0x14ab09e80): they run only in the main view or when their list and shader exist. Inland water is drawn by one function, 0x1425156c0, with a number for the kind of pass.
   - Inland water that holds back the ocean (0x142514e70) and the ocean reflection mask (0x142358af0) also need their feature switched on. Ocean (0x14264da80) and inland water (0x14264e0c0) first copy the picture or the depth, then draw.
   - Water effects (0x142357440), decal outline (0x142632fd0) and transparent debug (0x14250a460) leave at once when their list or shader is missing.
   - SSR (0x1425241b0) returns at once when byte +0x1c9 is off.
   - Read only as far as the conditions and the first calls, not to the end.

**How the Coliseum and the Hippodrome are handled (2026-12-24)**

Coliseum = asset 3621 (`MonumentEventBuilding`), Hippodrome = asset 152714 (`HippodromeBuilding`, race settings in asset 153946). RAW = read in the raw code, DATA = counted in the shipped files, DECOMPILED = only in the readable text of Binary Ninja. No timing was measured and nothing was recorded in the running game.

Why it stays fast, in short: few different meshes are placed many times; the audience is a few animated figures that the graphics card repeats at stored places; parts of the building are dropped one by one by size and distance; a rank change shows or hides parts and makes the audience figures again. The expensive moment is the change of the Coliseum's version, which takes all components of the building down and builds them again.

What each wonder puts into the engine (DATA, all nested files followed, depth 3, naumachia 4):

| Whole building | Nested files | Models | Materials | Particles | Lights | Decals | Cloth | Sequences | Different cfg / meshes |
|---|---|---|---|---|---|---|---|---|---|
| coliseum_no_event | 1,068 | 917 | 1,138 | 210 | 111 | 4 | 0 | 3 | 126 / 115 |
| coliseum_small | 1,232 | 1,012 | 1,241 | 391 | 194 | 4 | 8 | 12 | 139 / 123 |
| coliseum_large_02 | 1,224 | 1,011 | 1,241 | 367 | 186 | 4 | 8 | 12 | 148 / 132 |
| coliseum_naumachia | 1,377 | 1,152 | 1,469 | 425 | 201 | 6 | 9 | 267 | 193 / 171 |
| hippodrome, data/ files | 2,489 | 3,040 | 3,394 | 446 | 213 | 1 | 19 | 99 | 150 / 139 |
| hippodrome, shared/ files | 1,336 | 1,250 | 1,735 | 446 | 213 | 1 | 19 | 99 | 88 / 83 |

The numbered parts:

1. **Loading.** Each file and mesh is one object per path (see 'Resources in memory'), so 917 to 3,040 placed models need 83 to 171 meshes. The Hippodrome also has shared/ copies with 1,250 instead of 3,040 models; the Coliseum has none (DATA).
2. **Audience, places.** A crowd model carries its places in the `.bfg` beside its cfg: `EntityTransforms` (48 bytes each) and `EntityColors` (4 bytes each), read by 0x1424bdde0 (today's exe, confirmed 2026-12-27: 0x1424bef30, `EntityTransforms` at 0x1424bf0bb, `EntityColors` at 0x1424bf490) into +0x120 of the model config as 64-byte entries. DATA: in all 1,123 place lists of the 92 crowd files the colour list has the same count. The csv names in `EntitiesFileName` (reader 0x1424bd470, +0x100; today's exe, confirmed 2026-12-27: 0x1424be5c0, the name at 0x1424be69b) are not shipped; no use of the name was found.
3. **Audience, drawing.** A config with places switches on the shader variant `ENABLE_MODEL_ENTITIES` (0x1424bd350; today's exe, confirmed 2026-12-27: 0x1424be4a0, asked at 0x1424be533, the name at 0x1424be543). All places are in one buffer `ModelEntities` on the graphics card (0x14259c520; starts with 1,024 (0x400) places of 64 bytes, and is copied over when it is made larger). The draw call asks for instances x places, and the vertex shader puts the place between the world matrix and the bones (`model_base.fxh`, UnpackModelEntityID and ApplyEntityTransformations). So one figure with 400 places is one object for the CPU, with one pose and one mesh level for all 400 (from the shader).
4. **Audience, numbers (DATA).** Coliseum: 13 figures; no event 329 spectators, small 881, medium 2,322, large and naumachia 4,161. Hippodrome: 28 places with 12 groups of files; by lowest building rank 1 / 2 / 3 / 4 at most 3,784 / 4,220 / 4,760 / 5,376 spectators, from at most 364 figures. The viewer draws them all since 2026-12-24 (`docs/shared/fixes/assets-and-packages.md`).
5. **Audience of the Hippodrome, control (RAW).** The tick 0x1436364a0 has timers of 100 ms and sends an animation order only when the sequence changed. 0x143636b30 takes one file per group, by the highest `MinBuildingRank` reached and the race flags, and makes one object per place; 0x143636a20 removes them. Fades last 3,000 ms (`CrowdFadeInDuration`, `CrowdFadeOutDuration`).
6. **Animation (DECOMPILED).** The CPU advances the clips and blend weights (0x142527200, 0x142526ed0) and sends 32 bytes per skeleton and 16 per bone and clip (0x142526970); the card makes the poses (`animation.fx`). A figure is registered when its model is created (0x1424b24c0 -> 0x1424ba340 -> 0x142529b30) and taken out when it is deleted or its mesh changes (0x1424ba5f0 -> 0x142529d90). (Checked 2026-12-25 in the installed exe: 0x142525430, 0x142526970, 0x142526ed0, 0x142529b30 and 0x142529d90 are addresses of the older build. The loop is now 0x142526580, the sending 0x142527ac0; see `managers/ANNO117-OPTIMIZATION-MAP.md` 3.4.) The loop takes every registered skeleton and has no test for visibility: a figure outside the picture is still posed as long as it exists. INFERRED: the same is true for a figure that is only hidden by a condition.
7. **Dropping parts (0x14234f580; other view kind 0x14234fb70).** The whole object is tested first (0x142350280), then every part alone with its own box: too far (limit at +0xd4, fading from 0.8 of it) or too small on the screen (radius / (distance x 0.3936) x 540 against the least size at +0xf0, fading up to 1.25 times it) (constants RAW). So of the 1,000 to 3,000 parts only near or large ones reach the drawing. Parts with flag 1 stay with the object.
8. **Shadows (shader).** The card tests every model again for each sun shadow part and drops it when it is outside or too small (`model_culler.fx`). An audience figure passes or fails with all its places together. DATA: 73 of 432 light entries cast shadows.
9. **Mesh levels.** Chosen per placed model (0x1424bccc0, 0x1424b60c0); a level that is not loaded falls back to the next loaded one. All places of a figure share its level. A stand of a building goes by the size of ONE person at the stand's origin (0x1424bc960, PROVEN); a crowd that is an object of its own goes by the box around all its places (0x1425976f0, PROVEN 2026-12-27). Why, and with which addresses: `managers/ANNO117-OPTIMIZATION-MAP.md` 3.3, "Two ways of a mesh into the picture". (Until 2026-12-27 this point had addresses of the older build: 0x1424bbb70, 0x1424b4f70, 0x1424bb810, 0x142596d90, 0x1424c0b90.) The viewer does the first since 2026-12-24.
10. **Particles.** Config reader 0x1424c7070 (in an older build 0x1424c5f20): `WorstLoDDistance` (+0x114) and `WorstLoDDensity` (+0x118), packed for the card by 0x1425a44d0 (at 0x1425a4d89; earlier noted as 0x1425a3380, which is no function in the installed exe). The whole rule: `managers/ANNO117-OPTIMIZATION-MAP.md` 7.5. The files of both wonders use 40 m and 0.3: in `particle_bindless.fx` the number of particles falls in 10 steps, and beyond 40 m 30 % are left.
11. **Version of the Coliseum (RAW).** 0x143614300 picks one of the whole-building files at random: during an event a new one after a random time between `MinDuration` and `MaxDuration`, without an event the normal one and a random other one in turn. The change goes out as a command that all players carry out at the same time (0x143382230 or 0x1433823a0). The same version again does nothing. A new one takes the building out of the map grid, sets the new config (0x1433826f0), puts it back and restarts all its components (0x1433aa690, 0x1433ab2d0). Files and meshes come from the path cache, but objects, lights, particles, sounds and figures are made again.
12. **Rank of the Hippodrome (RAW).** 0x143706290 goes through `RenderConditionsPerRank` and changes one bit in the condition mask of the mesh component (+0x14). Parts are shown or hidden; the audience is made again for the new rank (see 'Open' below, the audience renewal).
13. **Event and race.** The event tick 0x143613590 only counts time. 0x14360e450 starts an event and, for event type 1, the race. The race 0x14396ad60 (DECOMPILED) runs only in states 2 to 6 and with racers, one step per call with the elapsed game time; 0x14396b5a0 sends the countdown and finish events and moves the chariots.

Who does the work:

| Part | CPU | Graphics card | RAM | Video memory |
|---|---|---|---|---|
| Meshes | placing, part test, level choice | drawing | mesh copy dropped after upload | shared 32 / 16 MiB buffers, finer levels 150 to 300 MiB |
| Audience | one object per figure | repeats it at each place | place lists in the config | 64 bytes per place |
| Poses | clip time, blend weights | bones | clips with a use count | one bone buffer |
| Shadows | list of models | test per shadow part | - | shadow maps |
| Particles | groups | movement, thinning, drawing | configs | particle buffers |
| Cloth | jobs, 320,000 limit for all | drawing | simulation state | vertices |
| Textures | requests by priority | feedback of what is needed | 150 MiB in flight | heaps by size class |
| Race, event, rank | all of it | - | component state | - |

The limits in this table are described in the sections above. 'Particles' and the RAM and video memory cells without an address there are INFERRED from the buffers seen.

The 49 managers of table 0x145569390, sorted by what the two wonders use (INFERRED from the manager names and the counts above; no manager was traced back to a wonder's file one by one):

- Used by the files of the wonders: MODEL, MATERIAL, TEXTURE, SHADER, ANIMATION, PARTICLE, LIGHT, LOCALSHADOW, SHADOW, DECAL, CLOTH, CONFIG, PROP, PROBEGRID, DISTANCECLUSTER. PROP and DISTANCECLUSTER: INFERRED.
- Used by every picture, nothing special for the wonders: COMMAND, STATISTICS, BUFFER, CONSTANTS, SESSION, CAMERA, SCENE, AMBIENT, SSAO, SKY, ENVIRONMENT, POSTEFFECT, GUI, MISC, TERRAIN, UNDISCOVERED, RAYTRACE (only when switched on).
- No entry of theirs was found in the wonders' files: PHYSICS, COLLISION, GHOST, DEBUG, SPRITE, SPLINE, WATER, INLANDWATER, BORDERLINE, PATHTRACE, PHOENIX, POLYGON, GRADIENT_CIRCLE. The naumachia has its own water file (coliseum_naumachia_water.cfg); which manager draws it was not read.
- No case in the factories 0x1422b44d0 and 0x142359340: STREET, HOUDINI, SIMPLYGON, PROTOTYPE.

Open:

- Change of the Coliseum's version, answered 2026-12-24 (DECOMPILED): no fade between the old and the new version was found. Message 6 reaches the mesh component in slot +0x08 of its table 0x14574c628 (0x143755bd0). It calls 0x1437580c0, which first takes the old graphics object away when there is one (+0x10 is not -1, 0x14fe854f0) and then makes the new one in the same call, with no fade time handed over. Not read: slot +0x40 of the same table (0x1437561f0, gets message 7 before the change); the database has no function there.
- The box used in point 7 for an audience figure, answered 2026-12-24, mended 2026-12-27 (PROVEN, installed build): 0x1424c1ce0 makes one box around all places of the figure and keeps it at config +0x16c. Its last argument 1 asks for the other form, the size of one single figure at the centre of that box; who asks for which form, and when: `managers/ANNO117-OPTIMIZATION-MAP.md` 3.3. INFERRED: a stand is not dropped at the edge of the picture while a part of it can be seen, because the object is tested with the first form.
- The audience renewal 0x1436363f0 at a rank change, answered 2026-12-24: it is the callback 0x143635590. 0x143705c60 sets a building's rank (+0x44), shows or hides the parts (0x143706290) and sends the event `CPropertyBuildingRank::BuildingRankChanged` to the list at 0x1474c7b08, with the building, the old and the new rank. The race track signs up for the same event object (0x1474c7b00) in 0x143630460 -> 0x1436717e0. Its callback compares the building with its own and then renews the audience: all figures are removed (0x143636a20) and made again (0x143636b30) for the new rank. The other callers: 0x143637c80 is the start of a race (`StartRace` 0x143634370, `StartTrainingRace` 0x1436347b0, and 0x144136b70, a received command); 0x1436315e0 is a slot of the component's table (+0x20) for message values 0 and 1. INFERRED: those are the start of the component and the loading of a saved game.
- Cloth `UniqueSimulation`, answered 2026-12-24 (RAW 0x1425307d5 to 0x142530813): with 0 the game makes at most 3 simulations per cloth config (+0xc0 of the cloth manager 0x1472e1968, set at 0x14ab8aa15). The first three pieces of cloth with that config get one each; every further piece takes one of the three in turn and shows the same movement. With 1 a piece always gets a simulation of its own. 0x14231a980 asks for it again on messages 0x5c and 0x5d. The key is the cloth config itself, so one entry of one .cfg. As soon as a second piece joins, the simulation's matrix is set to the identity (0x1425308ed) and no longer follows a piece (0x14abac66b, RAW): the wind then blows along the cloth's own axes. In each frame the first drawn piece that shows a simulation gives it the wind at its place and the colliders (0x1425332f0) [confirmed 2026-12-27 in the installed exe but for this sentence: 0x142531780, three of them from +0xc0 (0x14acbb891), identity 0x142531a45. WRONG here: the first piece gives the colliders and the place, the LAST one drawn gives the wind, 0x1425345bf and 0x1425345d8], and the game's limit of 320000 edge passes counts every simulation once (0x14ab9c220). The viewer does the same since 2026-12-24 (`cloth_sharing_117.py`). DATA: 361 of the 603 cloth entries in all .cfg files have 0, 242 have 1; in the files of the two wonders 3 and 3.
- Particle `AlwaysVisible` (+0x100), answered 2026-12-24 (RAW 0x1424c5512 to 0x1424c5544): such a group skips the test 0x1424c5690, which otherwise fades it out and drops it. That test uses a limit of 200 (+0x4d8 of the model manager, 0x14259d345) and starts to fade at 0.6 of it; INFERRED: the distance from the camera, measured on the ground. The switch for this exception (+0x4ea) is on from the constructor (0x14259d36a). Groups with a limited life are still dropped when their time is over. DATA: 67 of 12,723 particle entries have 1, only one of them in the files of the two wonders.
- UNKNOWN: who uses `ExcludeFromMerging` (0x14a34c730, +0x3d). INFERRED: the tool that makes the shared/ files, not the game.
- The people walking in and around a building (feedback files): read 2026-12-24, see 'People of a building, from file to picture'. Not read: the crowd sounds.

### People of a building, from file to picture (2026-12-24)

DECOMPILED in the analysed exe; what is marked RAW was also read in the machine code. These are the people of the building's own `.fc` file ("local feedback"), not street life and not the audience figures.

1. **One description per building file.** `0x14338fe20` keeps one object of 0xc48 bytes per file name (64-bit hash of the name, under a lock). The first request makes it; a second thread that wants the same one waits until it is read (`Sleep(0)` loop). It is filled by `0x143392da0`: first the `.ifo` (`0x143394250`), then the `.fc` (`CGUIDVariation::LoadFcFile`, `0x1433943f0`), whose three parts are DummyRoot, SplineData and FeedbackDefinition (`0x14f1d83c0`). The people part ends up at +0x250. So a hundred equal buildings read and parse their people once. INFERRED: the file is read on the thread that asks; no job was seen in this path. [marked 2026-12-28 (job 91), read again in today's exe: `CGUIDVariation::LoadFcFile` is `0x143395c40` (log string `0x1457306e0`), **not** `0x1433943f0` (which lies in `0x1433942c0`, 311 B); the `.fc` root reader called at `0x143395d5f` (via `0x143399a10`) is `0x14f243e80` (816 B, readable `short`/`code`; old note `0x14f1d83c0`), which reads `DummyRoot` -> `+0x238` (`0x1433b2550`, `0x14f243ee4`), `SplineData` -> `+0x240` (`0x1433e20a0`, `0x14f243f54/fdb`) and allocates `FeedbackDefinition` (vtable `0x1457c4d58`) storing `+0x250` at `0x14f244025`; `+0x250` is zeroed in ctor `0x14f242e00` at `0x14f242f51`. Without `.fc` the open fails at `0x143395cc9` (`LoadFcFile`), the root reader is not called, `+0x250` stays 0, component tick `0x1437238a0` skips at `0x143723988` and spawner `0x143c2d470` returns at `0x143c2d473`. Old `0x14338fdb0`/`0x143392da0` not read again here; see `docs/shared/fixes/assets-and-packages.md` Job 91.]
2. **The building's list.** The people component (`0x143720db0`) makes one small manager and `0x143c29e00` one record ("track") per person: 0x70 bytes with pointers to the shared description and no model. `CreateChance`, the number of actors and `MultiplyActorByDummyCount` are decided here.
3. **Quality.** An actor that is not "always there" (flags +0xa4 & 5) is kept with a chance of 0.2, 0.6 or 1 (RAW `0x143c29e5c` to `0x143c29eb4`), picked by the setting `FeedbackQualityLevel` (settings record +0x18, RAW `0x143c29e4c`; its name in the reader `0x143212420`). Levels above 2 count as 2. The viewer shows everybody, which is the highest level.
   **WRONG location and viewer status, Drawing (Codex desktop, Astra, Extra High), 2027-01-01.**
   `0x143c29e5c` now calls another routine (`E8 BF B5 00 00`). Retire the old track
   and quality addresses as evidence for the actor test. The viewer already applies it.
   See [Crowds in Anno 117](runtime/ANNO117-ENGINE-SETTINGS.md#crowds-in-anno-117).
4. **When the clock runs.** The component's tick `0x143720020` runs at every call when the last run was at most 100 ms ago, else only at every seventh 100 ms step, shifted by the building's own number (`0x14371fbb0`, `0x14371fae0`, RAW), so that not all buildings wake in the same step. It then asks whether the building may show people (`0x143386a60`) and whether the camera is near enough (`0x1437209c0`): the distance to the building's box, squared, against the largest distance for a person, or for a huge vehicle when the `.fc` asks for that (RAW `0x143720d7f` to `0x143720d96`).
5. **A person is made on that tick, not while loading.** `rdlf::CFeedbackTrack::TickFeedback` (`0x144572540`) makes the body only when the track has none (slot +0x38 of the manager, `0x143c299d0`): an object of 0x180 bytes (RAW `0x143c29c17`). Its model is ordered from the renderer with one command: file name, place and a new number (`0x143c2db70` -> `0x1422d0920`, command 0x53). Nothing waits for an answer. The renderer makes the placed object from the config it keeps per path (`0x1422dfa90` -> `0x14255ac20`), so mesh, textures and clips are those already there, or they are loaded and the person appears when they are ready (see 'Resources in memory').
6. **The script.** What a person does is turned into timed steps only when that part begins (`0x144569d60`), one loop at a time. Records and scripts come from stocks that grow by 64 at a time (0x1e00 / 0x40 and 0x3200 / 0x40 bytes, `0x144576d80`, `0x144576f90`) and go back there after use.
7. **Fading.** All people of a building are stepped in one loop (`0x143c2a420`). Each one fades by the distance of the building's box (`0x143e2ae90`, RAW): its own limit lies between `ClipDistanceMin` and `ClipDistanceMax` at one of 37 steps, taken from its address in memory, so that they go one after another; the fade begins `FadeRange` before it. Besides, visibility moves by 15 of 255 per tick, and a third fade by 30 of 255 per tick; the change to another list takes 8 ticks. A person who is out of reach is no longer moved.
8. **The distances (DATA, `ClippingInfos` of asset 2002022; reader `0x150a589a0`, RAW).** Four kinds of 12 bytes from +0x16268 of the settings object: small animal, person, vehicle, huge vehicle, each FadeRange, minimum, maximum. The level is the byte "ViewDistance" of the graphics settings (record +8). Person, minimum to maximum: High 50 to 60, VeryHigh 80 to 90, UltraHigh 100 to 110, fade 3; Medium has the maximum 40. Before the file is read all are 50 (`0x143c41f50`).

What the viewer does differently, and what follows for its loading:

| | the game | the viewer |
|---|---|---|
| description of the people | once per building file | read again for every opened building |
| a person | record + order "this file, here" | its corners are written out and unpacked again for every person |
| when | first tick near the camera | before the building is complete |
| their script | when it begins | all of them before the picture |
| the camera | does not ask the people | measures every person in four moments of the loop |

UNKNOWN: whether a body that is out of reach is deleted after a time (`DeleteInactiveSessionUnitsAfter` 60000 exists; its use for these people was not followed); Slot +0xd8 of the manager (`0x143c2c2a0`, DECOMPILED later) gives an actor with flag 1 (`MainObject`) the building itself instead of a body. The caller of the component's tick and the time it takes were not measured.

### Which variant of a part an object shows (2026-12-24)

A FILE entry of a .cfg carries `VisibleFlags` (0 = always). PROVEN in the analysed exe: the entry is there only when it shares a bit with the variant mask the object was made with.

- The mask comes from the asset: `Mesh` +0x5f / +0x60 (reader `0x1429ae380`) -> `0x14337d260` -> the building's component +0x98 (`0x1433787c0`; the ghost under the mouse +0x90, `0x143504320`) -> `0x1437580c0` -> `0x14fe82120` -> `0x14375d000` / `0x14fe80800` -> create command `0x1422d1ec0` -> `0x1422e2dc0` -> `0x1424aacb0`. It ends in the state record at +0x40 and the FILE loop `0x14232b720` hands it on.
- That record: position +0x00, turn +0x0c, scale +0x1c to +0x24, a word +0x28, colours +0x2c and +0x34, draw flags +0x38, conditions +0x3c, variant mask +0x40; the placed object holds it at +0xb8.
- DATA: only FILE entries carry flags other than 0, in 77 CFGs (37 under data/). The app gives a house its first variant (`variant_flags_117.py`). UNKNOWN: why `0x143c28d10` writes 0xffffffff at the mask's place.

### Pieces of a field and their workers (2026-12-24)

- The pieces of a field (vines, olive trees, wheat) are placed by the polygon system `0x142635ff0` to `0x1426420e0`: `0x142637880`, `0x142641770`, `0x1426418c0`. A `ModulePolygonField` asset names their folders (28 in the shipped data; reader of its polygon part `0x14276e270`, accessor `0x14c4b1ca0`), the field manager is `0x14306e930` to `0x1430785e0`.
- Message 0x71 makes a piece (`0x14a118b70` from `0x142c75f80`) with variant mask 0 and message 0x73 updates it (`0x142c7a990`) with condition bits 4, 0x400 and 0x800 only.
- So the workers inside 14 pieces of the vineyard, whose FILE entries ask for variant 512, 1024 or 2048, never show in the game. The app leaves them out too. Checked in the installed exe: `0x142c77718`, `0x142637279`, `0x142638ea8`, `0x14a29e75a`, `0x142c7c6ab`.
- People who do work on fields come from `FarmFieldConfig` in FeedbackDescription assets (readers `0x142918b10`, `0x14291aab0`, `0x142911d70`, `0x1429117a0`, `0x142911670`; `WorkerAmount` `0x14290c930`, `0x14290cba0`). NOT DONE: the code that uses them was not decoded, so a field shows without its workers. How a whole field is put together from its pieces is not decoded either.

**Open (UNKNOWN / NOT FOUND)**

- The second shared/ swap (bit 49, 0x2000000000000 at engine +0x220) looks off in a normal run [INFERRED, 2026-12-23]: the engine constructor 0x1422aaf90 (installed exe: `0x1422ac0c0`, looked up again 2026-12-27) clears +0x220. The features-on function 0x1422ce270 (renderer command 0xd) and features-off function 0x14a0973b0 (0xe) are only called with bits 16, 35 and 51; the direct writers found set bits 17, 18, 31 or 53. Bit 53 (command 0x182, 0x142da8c20, `CAutomatedTestManager`) is a different switch, do not mix them up. The EnableGeneratedConfigs swap described above is not affected.
- Reader for .bfg, FOUND 2026-12-23: 0x14ac5b000 (called through 0x142557900 from 0x1426b2300 and 0x1426b7ba0) replaces .cfg by .bfg and calls `CConfigManager::LoadConfigData` with type 1 (decompiler). 0x14a70d1c0 and 0x1425e8610 build the same name.
- imageinfos.dat, FOUND 2026-12-23: the constructor of `CImageInfos` (0x14a04b180, string used at 0x14a04b30d) opens it; it is made from 0x1426005e0 and 0x1426052f0.
- Inflate code, FOUND 2026-12-23: 0x14044a530 calls 0x140571170 with an input and an output callback and a 0x8000 window; that code uses zlib's error texts ('invalid block type', 'invalid distance too far back', 0x140571214 to 0x140571ec5). So it is zlib's own `inflateBack`, built into the exe; no zlib-ng, libdeflate or zstd text is in the exe.
- A refused texture request is simply tried again, FOUND 2026-12-23 (decompiler): 0x142601d50 keeps four waiting lists and works them from priority 3 to 0, newest entry first. It calls the texture request (slot +0xf8) and removes the entry only on success; at the first refusal it stops that list and goes on with the next. It runs once per new frame: it is slot +0x80 of the texture manager's table (0x14556bae8), and `CRenderEngine::BeginFrame` (0x1422b7ac0) calls that slot on all 0x31 managers when +0x3c1 is set. Upload buffer from which 20 MiB is reserved: 200 MiB (0xc800000) [INFERRED]. The upload heap class has only two creators, 0x14a48fba0 and `CBufferManagerFS::InitFallbackUploadHeap` (0x142388f60), and both pass 0xc800000; that the object read in 0x1423931f0 is the first one was not followed.
- Island load order, FOUND 2026-12-23 (decompiler): `CSession::LoadIsland` (0x142479570) adds the island to the session list, raises the pending counter at session +0xd0 and starts an asynchronous file read. When the bytes are there, `LoadIsland::lambda_4` (0x142479950) parses them, reads the terrain (0x1423e34e0: version, size, MaterialSetFileName, ActiveMap, then height data) and frees the parsed file. `LoadVolatileIslandData` (0x142479c40) reads a second set the same way. `CSession::DoFinalizeLoading` (0x14247b660) then loads the terrain material sets and builds the rest of the session. A failed read sets a flag at island +0x10. The condition that starts DoFinalizeLoading, FOUND 2026-12-24 (decompiler): 0x1425d7300 looks at every session. When no read is pending any more (+0xd0 is 0), byte +0xd4 starts the full run (argument 1: terrain and material sets too) and otherwise byte +0xd5 the smaller one (argument 0); the byte is cleared afterwards. 0x14a8f1cf0 sets +0xd5 just before it asks for the second set of island data (0x14a8f1d11, RAW). The finished reads lower the counter (0x1424a73b0, 0x1424a75f0, 0x1424a7640, 0x1424a7ab0, 0x1424a7cd0). NOT FOUND: the instruction that sets +0xd4, in the ranges searched. UNKNOWN: the order of objects against terrain.
- NOT FOUND: DirectStorage; the exe has no dstorage.dll text either (2026-12-23). CreateThreadpoolIo is used for network sockets only, FOUND 2026-12-23: its one call site is in 0x1406eff90, which opens a datagram socket and sets socket options (setsockopt); the import scan finds no other direct user.
- engine+0x81 bit 0x20, which halves the model LOD budget (0x14259c87f), is ON by default, FOUND 2026-12-23: the engine constructor writes the word 0x6011 to +0x80 (0x1422ab013, RAW). No later direct write was found among the functions that load the engine pointer 0x147469840 (installed exe: `0x14746f0c8`, looked up again 2026-12-27); a write through the settings reader (engine.ini) is not excluded.
- GPU defragmentation 0x142359970 runs every new frame, FOUND 2026-12-23: `CRenderEngine::BeginFrame` (0x1422b7ac0) calls slot +0x48 of the engine's table 0x14556cfa8 (0x1422b7dd5, RAW). Byte +0x3c1 is set by `PrepareNextFramePass` (0x1422b7490) when the frame number changed, so a second pass in one frame skips it. The mode +0x3a0 starts at 1 = always (0x1422ab0de, RAW). Per heap it makes at most 4 moves and stops after 4 MiB (0x400000).
- NOT FOUND: a stand-in mesh or stand-in texture shown while the real one loads. Read: model request 0x142596080, LOD load 0x142598d00, texture request 0x1423917f0, texture creation 0x142602b60. default_diffuse.png, default_height.png and default_terrain_spec.png are not loading stand-ins, FOUND 2026-12-23: 0x1423f8b30 takes them (table 0x145581a00) only for a terrain material layer whose file name is empty.
- Who frees configs that nothing uses, answered 2026-12-24 (DECOMPILED): nobody during play, as far as was found. Removing a placed object (0x1425565b0) only takes it off the lists; its config stays in the cache by path (+0xa0 and +0xe0 of the config manager 0x1472e1a50). The function that frees a config, 0x142559770, is called for MAIN and ROOT configs in two cases only: 0x1425544d0 empties the whole manager (a slot of its table, 0x1455945a8), and 0x142559f90 drops one file by name (callers 0x1422bf9b0 (installed exe: `0x1422c0ae0`, looked up again 2026-12-27), 0x1425e78e0, 0x1425e8610; INFERRED: to read a changed file again). Its other callers were not read one by one; INFERRED: they free the parts inside a config that is being freed.
- Whole model objects: only LOD release (0x142620ad0, from 0x14259c280 when a LOD was not used in the last frame) and animation release (0x1422fb660) were traced. The list of model objects (+0x7e0 of the model manager) is touched only by the constructor, the request 0x142596080, the LOD release, the function 0x1425976e0 (not read to the end) and 0x142594d70, which lets go of everything the manager holds. INFERRED: the small object stays and only its meshes are dropped. `CConfigManager::MakeConfigUnhandled` (0x14255bdc0), read 2026-12-23, only takes a placed object out of the visibility tree and update lists.
- What repeats a texture request refused by the 150 MiB read cap: found, see the refused texture request above.
- CTempAllocatorInternal is memory for one frame, FOUND 2026-12-23: the frame end 0x1422b80f0 (installed exe: `0x1422b9220`, looked up again 2026-12-27) takes it from 0x1474697a8 (0x1422b8762), sets its used counter at +0x20 to 0 (RAW) and walks its block lists to reset them. So temporary data is dropped in one step instead of piece by piece. It is created in the engine constructor (0x1422ab364) and has only these users of the global: 0x1422ab3a3, 0x1422ab416, 0x1422ab50c and 0x1422b8762.
- Shared memory for pictures of one frame, answered 2026-12-24 (this replaces the entry of 2026-12-23): two pictures do use the same bytes at different times in a frame. PROVEN from the code; it was not watched in the running game.
  - Who may take part: 0x142398fc0 asks 0x142397ad0 first and makes a normal allocation when it refuses. It accepts only requests with a name, only when the heap flags are of the same kind as those of the first request, and only when engine number +0x358 is 0, 1 or 8, or is 7 with setting +0x250 on (RAW 0x142397af5 to 0x142397b22). A request carries the first and the last stage of the frame in which the picture is needed (+0x19, +0x1a); there are 30 stages, 0x1e means none.
  - Layout, 0x142397e60: it adds up the sizes per stage, sorts the stages with the largest sum first (0x1423c3cf0), and gives each picture the lowest aligned place that no other picture uses in any stage it lives in. The highest end is the size of one single heap, named GPUMemoryAlias (0x14a52da20, kept at +0x2d8), and each picture is made inside it at its place. So the heap is as large as the fullest moment of the frame needs, plus gaps, not as large as all pictures together.
  - Stages that are counted as one: 0x142399390 and 0x1423993f0 replace some stage numbers by a common one.
  - Changes: a new request sets a byte (0x142397cb8, RAW; +0x36c of the object in 0x147469a38). When it is set, 0x142359a70 frees the old heap, lays everything out again and clears it. That function is slot +0x50 of the engine's table 0x14556cfa8, next to the defragmentation in slot +0x48. Whether a dropped request sets the byte too was not followed.
  - Use: 0x1423a55c0 starts a stage and calls 0x1423986a0, which sends an aliasing barrier for each picture whose first stage this is. INFERRED: it then tells the graphics card to discard the old contents (command list slot +0x198).
  - UNKNOWN: which pictures take part, the names of the 30 stages, and how many MiB this saves. The names are handed in through function tables; a measurement in the running game would show them.
- Occlusion culling in the main view: FOUND 2026-12-23 for terrain pieces and water tiles, done on the CPU (this replaces the earlier NOT FOUND). The 'Hierarchical Z Generation' pass (callback 0x1422ad450) makes minZReadback. 0x142643cd0 maps that copy when it is 3 frames old, copies the coarse mip levels to CPU memory (object at +0x940 of 0x1472e1a70), and 0x142644170 builds the matrix from the old camera to the new one. 0x1426459d0 takes a box, enlarges it by 1.05 and compares it with the depth there. It gives no answer when the box moved too far on screen since that frame, or when it leaves the screen. Exactly two callers were found: 0x1423f1170 (terrain; at 0x1423f01fc a hidden piece only loses the value 4 in its view mask, RAW, so other views keep it) and 0x14260f290 (water; a hidden tile is not drawn, 0x142610023). Threshold: result below -0.00001 (0x14631fa08). Switch: byte +0xbe0, set to 1 in 0x1425b3f80. The same depth copy gives the distance at the screen centre in 0x1425b7da0 [INFERRED: automatic focus]. Occlusion culling of buildings and other props: NOT FOUND, no such caller. cHiZBuffer on the GPU was only seen in the screen-space reflection function 0x142522190.
- Animation or simulation update rate by distance: NOT FOUND. Searched 2026-12-23 in all exe strings for update rate, frame skipping, throttling and animation LOD: only network texts and general UpdateInterval names. The code itself was not searched as a whole.
- Simpler shadow models, answered 2026-12-24 (this replaces the entry of 2026-12-23, which called the kinds 'light types'; they are kinds of object). RAW unless marked:
  - INSTALLED exe (PROVEN 2026-12-26): setter 0x14abb0b80, words 0x14556deb0, tree words 0x14556de70, reader 0x142628ee0. The addresses below are of the older build.
  - The kind is the word at +0x38 of the object's config. 0x14aa50b20 sets it from the path of the .cfg file: it looks for the 15 words of table 0x145568f50 anywhere in the path, capitals ignored, and the first match in table order wins. The words: 0 default, 1 marshveg, 2 grass, 3 bushes, 4 trees, 5 (empty, skipped), 6 rocks, 7 quay, 8 plants, 9 water, 10 detail, 11 units, 12 portrait, 13 world_map, 14 mud_decal. No match gives 0. A tree (4) whose path also holds a word of table 0x145568f10 (ash, beech, birch, elm, oak, olive, laurus, strawberry) becomes kind 5. The game's own debug window prints this word as 'File Type: {}' (0x1424afe58).
  - 0x142627d90 (called from 0x142626bf0) goes up from the model to its MAIN or ROOT object and reads the kind. For kinds 1 to 5 and 8, so for plants only, the shadow offset is +0x837c. That is settings +0x164, which the Shadow level sets to 2 / 2 / 1 / 1 / 1. The offset of the other passes is +0x8378, which is 0: the constructor clears it (0x14ad52752, an 8-byte write at +0x8374, which is why the search of 2026-12-23 missed it), and no other write by this offset was found in the exe. **A file inside another goes by its own kind (PROVEN, installed exe, 2026-12-26):** the climb stops at the first scene node whose slot +8 returns 0 (`0x145590e20` -> `0x140394c00`) or 9 (`0x1455913e0` -> `0x14050c810`) and FILE nodes return 1 (`0x14556bfb0` -> `0x1403d4d80`); a nested .cfg loaded through `0x14232d330` -> `0x142557d40` gets its own +0x38 kind from `0x14abb0b80` and its own file-root scene node via `0x14232c7a0` / `0x142557600`. Details in `ANNO117-OPTIMIZATION-MAP.md` 3.3.
  - Every other kind (buildings, units, rocks, quays and so on) takes +0x220 of the shadow manager 0x147469d50 as its shadow offset. The constructor 0x14ada9520 sets it to 0 (0x14ada95f6). No other write was found in the functions around its users that were searched, not in the whole exe. INFERRED: these objects cast the shadow of the level that is drawn.
  - Level = the smaller of the mesh's coarsest level and (present level + offset). With two different levels the mesh is handed over twice: with mask 0x8000 at the shadow level and with 0xff7fff at the normal one; with equal levels once with 0xffffff. 0x8000 is the shadow pass (0x1424b4b60, 0x14259a5d0).
  - DATA, all .cfg paths of the shipped files put through this rule: 1,633 of 19,444 are plants (marshveg 31, grass 172, bushes 181, trees 583, kind 5 248, plants 418). Of the 914 plant meshes with numbered _lod files (by the mesh's own path) 824 reach _lod4, so the offset has levels to work with. In the Hippodrome and Coliseum files 4 of 160 are plants (all grass), so this rule saves next to nothing there.
- Location of the pso_cache file on disk, FOUND 2026-12-23 (decompiler): 0x142385430 joins a folder at +0xf8 of the object in 0x147469d58, the name pso_cache with a version part, and .xml. `CShaderManager::InitDirectories` (0x1425da660) fills +0xf8 with <exe folder>/data/shaders/precompiled/, or <configured folder>/precompiled/ if one is set. INFERRED: 0x147469d58 is that shader manager. No such file is on this PC. [WRONG, 2026-12-27 (job 83): 0x142385430 lies inside 0x142385220; builder 0x142386560 (folder q[q[0x14746f5e8]+0xf8] length +0x108; "pso_cache" + "_dx" + "_agsdk" + "619" + optional "_vil"/"_nouplay" + ".xml"); InitDirectories today 0x1425db7b0 (+0xf8 appended "precompiled" at 0x1425dc4d6); the file IS on this PC: C:\Users\vadim\OneDrive\Documents\Anno 117 - Pax Romana\shaders\precompiled\pso_cache_dx_agsdk619.xml, 46,721,458 B, 2026-12-26 11:04.]
- Object type that uses the second LOD selector 0x1424dddf0: decals [INFERRED, 2026-12-23]. One caller, 0x14ac9a3b0, is reached through 0x1425690e0, a slot of the table set in 0x142567f50, the constructor that names its lock DecalUpdateContextPool. The other, 0x14aa7ec40, puts the object into a list at +0x2d8, the offset 0x14ac9a3b0 also updates.
- Whether CPSOCreatorFS::Execute runs on worker threads: answered 2026-12-24. 0x1423840f0 hands the waiting pipelines to the job system (0x140420b40, RAW call 0x142384326) with the creator as the object to run; INFERRED: the job calls slot +0x10 (Execute 0x1423867c0). The three request functions also call this slot directly when a pipeline is needed at once (0x1423b2260, 0x1423b25d0, 0x1423b28a0).
- Path finding (2026-12-24): the open points of 2026-12-23 are answered in 14, 15, 17, 18, 19 and 20. These findings are for the analysed exe, which is older than the installed one.
- Game data (2026-12-24), still open: which code picks the text file of the chosen language; the code that uses AdaptiveAutoSaveIntervals (reader 0x14294a7f0) NOT FOUND; which saves set byte +0x60 and whether the object at +0x1b8 packs on a worker thread; which mode of the worker pool the game picks; how the sound files are read while they play (Wwise's own stream manager); the videos were not looked at.
- Drawing steps (2026-12-24), still open: only the conditions at the start of each step were read here, not its whole work. The steps without a function in the database were read up to their conditions, see 'Open points of the last rounds, third part', 6. Also open: real time per step (needs a measurement in the running game).
- Work around the drawing steps (2026-12-24), still open: the longer manager functions were read only at the start (model, environment, water, terrain); the inside of the path tracer (0x1425a80c0); real time per function (needs a measurement in the running game).
- Light and shadows (2026-12-24), still open: what raises the counter of an area light picture; which objects are left out of a shadow part; real time (needs a measurement in the running game).
- First stage of the frame (2026-12-24), still open: which functions these managers call were followed only where a limit, a timer or a job start was seen, not all the way down; which windows of the game use the small 3D scenes of pass kind 2 (NOT FOUND, names are scrambled); real time per function (needs a measurement in the running game).
- Basic managers (2026-12-24), still open: real time (needs a measurement in the running game).
- Missing pipelines (2026-12-24), still open: whether a function further down in a loading state waits for the renderer; how many frames a new pipeline takes (needs a measurement in the running game).

### How the engine keeps many people cheap (2026-12-25)

PROVEN by reading the exe unless marked. What the viewer does with it: `docs/shared/fixes/performance.md`, "PEOPLE WHO WALK".

1. **Steps of 100 ms.** Building tick 0x143720020: last run at most 100 ms ago -> every tick, else every 7th. 0x143c2a420 steps
   all tracks for the time 100 ms ahead (0x144572540); opacity +-15 of 255, with distance +-30, a step.
2. **Two poses, two times.** Helper 0x1433a1170 / 0x1433a1890 / 0x1433a1350 sends command 0x8d through 0x1422d1fd0 (pose now, pose
   at now + 100) only while a counter that a change sets to 3 runs. Per picture 0x14046e100 (installed exe: `0x14046e1d0`, looked up again 2026-12-27) replays the list of the last step
   (0x1422bde00, 0x1422bf6b0); case 0x8d of 0x1422bf9b0 (installed exe: `0x1422c0ae0`, looked up again 2026-12-27) mixes in 0x1422cc570: place and size straight, direction linear with a
   change of sign (0x142348f30).
3. **Bones on the card** (`animation.fx`). The processor writes 32 bytes per figure and 16 per bone and clip (0x142526580,
   0x142527ac0; installed exe), for every registered figure, seen or not.
4. **Left out or simpler per picture**: 0x14234f580 (outside, too far, too small); mesh level 0x142596d90 -> 0x1424bbb70 -> 0x1424b4f70.
5. **Draw list** 0x142624d50: one 4-byte number per material, then per mesh one instanced draw of what is seen (0x142625360, 0x142625870).
6. **Sun shadows** sorted into their parts on the card (`model_culler.fx`, `functions_shadow_cull.fxh`): box, ball, 32 x 32 occupation
   map, and nothing under `cShadowCullSize` map dots (its place in the exe: `managers/ANNO117-OPTIMIZATION-MAP.md`, 3.5).
7. **Lamp shadows** 0x14247ceb0: one 4096 map; at most 4 lamps or 12 squares begun and 8 redrawn a picture, the rest stays.
8. **Lamps** in cells: 0x142581fe0, 0x1425193e0. **7 ms** for what may wait: 0x1422aaf90 (installed exe: `0x1422ac0c0`, looked up again 2026-12-27). Draw lists by four jobs: 0x1422b95f0.
9. **Hidden behind something**: only terrain and water are tested (0x142643cd0, 0x1426459d0); for buildings NOT FOUND.

UNKNOWN: 0x1424cd290 (mixing of the opacity); the thread that runs 0x14046e100 (installed exe: `0x14046e1d0`, looked up again 2026-12-27); frames in flight; sizes of the side pictures.

## E13: Area lights in Anno 117 — cfg Type 5, 6, 8 (PROVEN, installed exe, 2026-12-26)

All addresses installed `Anno117.exe`. The lamp upload `0x142584ec0` (called for each
lamp by `0x142583130` at `0x142583203`) switches on the render light `Type` dword at
`[light+0xA0]` (`cmp eax,8`, jump table at `0x1425868c4`, 9 entries):

| cfg LIGHT Type | case | shader `AreaLight.Type` | shader name |
|---:|---|---:|---|
| 5 | `0x14258639f` (store at `0x1425863e5`) | 1 | `AREA_LIGHT_TYPE_QUAD` |
| 6 | `0x1425866c8` (store at `0x142586709`) | 2 | `AREA_LIGHT_TYPE_ELLIPSE` |
| 7 | `0x14258674f` (store at `0x142586790`) | 3 | `AREA_LIGHT_TYPE_SPHERE` |
| 8 | `0x1425867ad` (store at `0x1425867ee`) | 5 | `AREA_LIGHT_TYPE_LINE` |

Types 0 (point), 2 (spot) and 1/3/4 are other cases in the same table. The
record is allocated from the manager vector at `+0x200` by `0x142664eb0` (record size
`0x68`; zeroed; defaults `+0x11 = 1`, color fractions `+0x18..+0x20 = 1`, `+0x24 = 1`,
`+0x28 = 1`, `+0x2C = 0xFFFF`, shadow entries zero, `+0x54 = 1`, `+0x64 = 1`).

- **Record written by the upload (`0x142584ec0`):**
  - `+0x00..+0x08` = light world position (`[rsp+0x60..0x68]`), `+0x0C` = shader Type.
  - `+0x10` = byte `[light+0xED]` (becomes `AREA_LIGHT_FLAG_DOUBLE_SIDED`, bit 1);
    `+0x14` = byte `[light+0xEC]` (becomes `AREA_LIGHT_FLAG_NO_FOG`, bit 4).
  - `+0x18/+0x1C/+0x20` = normalized color fractions `R/M, G/M, B/M`, `+0x24 = M`,
    where `R,G,B = 3 * Diffuse.r/g/b` (loaded by `0x142330490`, times `3` at
    `0x14258510e..0x14258511e`) and `M = max(R,G,B)` (`0x14258683b..0x142586861`);
    `+0x28 = [light+0x7C]` (range/intensity input).
  - `+0x30..+0x38` = first shape vector, `+0x3C..+0x44` = second shape vector:
    QUAD and ELLIPSE copy `[light+0x64..0x6C]` and `[light+0x70..0x78]`; SPHERE writes
    `Data1 = (x,x,x)` from `[light+0x64]` (Data2 zero); LINE writes
    `Data1 = [light+0x64..0x6C]`, `Data2.x = [light+0x70+4]` (the y component), Data2.y/z = 0.
  - `+0x2C` = area-picture slot (`0..9`) or `0xFFFF`; `0x142586459..0x142586670`
    creates/uses `AreaLightsTex` (`0x142586514`) and calls `0x142588410`
    (`AddAreaLightsTex`) at `0x142586668`; `+0x48..+0x50` and `+0x58..+0x60` get the
    two 16-byte shadow entries copied via `0x142484ac0` when the picture slot is valid
    (different from `0xFFFFFF`).
- **Per-frame packing (`0x14251a530` -> `0x14251af30` -> `0x14251b7d0`):**
  `0x14251a530` passes the manager vectors `+0x188/+0x1A0/+0x200` (point / spot / area
  upload records) to `0x14251af30`, which produces CPU lists at `+0x28` (64-byte point
  records), `+0x40` (148-byte spot records) and `+0x58` (100-byte area records; max
  `0x333` = 819 area lights, count clamp in `0x14251b7d0`). `0x14251b7d0` at
  `0x14251bfd0..0x14251c13c` converts each 100-byte area record into the 80-byte GPU
  `AreaLight` in the `cAreaLights` constant buffer (`[manager+0xA0]`, stride `0x50`):
  - GPU `+0x00/+0x04/+0x08` = Position x/y/z; `+0x0C` = float(Type);
    `+0x10/+0x14/+0x18` = Data1 x/y/z; `+0x1C` = float(Flags); `+0x20/+0x24/+0x28` =
    Data2 x/y/z; `+0x2C` = Range; `+0x30/+0x34/+0x38` = Color rgb; `+0x3C` =
    float(TexSlot); `+0x40..+0x4F` = four packed 16-bit shadow words (static/dynamic).
  - CPU 100-byte record `+0x1C` Flags: bit0 if `+0x2C != 0xFFFF` and TexSlot `+0x40 =
    +0x2C`; bit1 if byte `+0x10`; bit2 (NO_SPECULAR) if byte `+0x12`; bit3 (NO_DIFFUSE)
    if byte `+0x13`; bit4 (NO_FOG) if byte `+0x14` (`0x14251b549..0x14251b59d`).
  - CPU `+0x2C/+0x30/+0x34` = fade * (R,G,B), `+0x3C` = fade * `[input+0x28]` (Range),
    `+0x38` = raw v. The fade is the same lamp distance rule as the other lights:
    `v = [light+0x7C] * fourthroot(R+G+B) * [view+0x694] * 1024 / max(0.1, distance -
    30)` (`0x14251b42e..0x14251b4bc`), `fade = clamp((v - 0.1)/0.9, 0, 1)`, and a light with
    fade 0 is not emitted (`0x14251b4c0..0x14251b4df`).
- **Shader (`fx/include/functions_light.fxh:82-110, 240-267` and
  `fx/include/functions_area_lighting.fxh`):**
  `cAreaLights` is a 4096-float4 cbuffer at CB_REG3; `GetAreaLightAbsolute` reads
  `cAreaLights[idx*5 + 0..4]`. `AreaLight` fields/flags/enum are in `functions_light.fxh`;
  `GetAreaLighting` (lines 697-930) and `ComputeVolumetricAreaLight` (lines 962-1120)
  implement:
  - `distFac = smoothstep(light.Range, 0.8*light.Range, distance(light.Position, P))`;
    surface factor `PI*PI*distFac*shadow`, volumetric factor `distFac*PI/2`.
  - **QUAD (Type 5):** corners `center ± Data1 ± Data2`; surface LTC `EvaluateLTCQuad` /
    `EvaluateLTCQuadDiffuse`; volumetric solid angle 2 triangles; if Flag bit0 (`TEXTURED`)
    samples `cAreaLightTex[luv, TexSlot, lod]` with `lod = ComputeAreaLightLod(distance, area)`
    and `area = length(cross(x,y))`.
  - **ELLIPSE (Type 6):** `LTCDisk{Center=Position,T1=Data1,T2=Data2}`; surface
    `EvaluateLTCDisk`; volumetric `r=length(Data1)`, `d=max(length(Position-sample),0.001)`,
    `solidAngle=2*PI*(1-cos(atan(r/d)))`.
  - **LINE (Type 8):** `dir=Data1`, `thickness=Data2.x`; surface
    `thickness * EvaluateLTCLine(N,V,minv,center-dir,center+dir)`; volumetric line segment
    `center ± dir`, point-line distance `d`, `thick = thickness/(1+d)`,
    `solidAngle = clamp(thick * acos(dot(n0,n1)), 0, 2*PI)`.
  - SPHERE (Type 7) is `Data1.xyz` radius and uses `LTCDiskFromSphere`; STAR (Type 4) is
    implemented in surface/volumetric code but no cfg Type maps to it in this table.
- The lead `4*Width*Height` etc. is not a stored scalar in these functions: the quad's
  four-area follows from `Data1`/`Data2` half-extents in the LTC/solid-angle math, the
  line's reach from `thickness` and `Data1`; no separate area value was found in the
  records. **Solved 2026-12-26 (PROVEN, installed exe):**
  - **Reader `0x1423311c0` and defaults (`0x142330eb0`):** `Width` -> config `+0xD0` (float,
    default `1.0f` written at `0x142330f5d`), `Height` -> `+0xD4`, `AnimateOffset.x/y/z` ->
    `+0xD8/+0xDC/+0xE0` (read by `0x1404fbe60`), `AnimateSpeed` -> `+0xE4` (float, default
    `1.0f` at `0x142330f79`), `NoFog` -> byte `+0xEC`, `DoubleSided` -> byte `+0xED` (both
    default 0, `mov word [rbx+0xEC], di` at `0x142330f8d`). `light+0xEC/+0xED` are read
    straight into upload record `+0x14/+0x10` at `0x142586679..0x142586690`.
  - **Update `0x14232f890` fills `light+0x64..+0x78` and `+0x7C`:** `xmm11` is the largest of
    the light place's three scale floats `[rdi+0x1C..+0x24]` (`0x14232fac4..0x14232fad7`).
    The first switch on cfg Type (`0x14232fb12..0x14232fb26`, table `0x142330448`: Types
    0-4 -> `0x14232fb28`, 5/6 -> `0x14232fe6b`, 7 -> `0x14233009a`, 8 -> `0x1423300b5`)
    writes the two half-extent vectors:
    - Type 5/6 (QUAD/ELLIPSE, `0x14232fe6b..0x142330095`): `Data1` (`light+0x64..+0x6C`) =
      the light's rotated local X axis × (`xmm11 * Width`); `Data2` (`+0x70..+0x78`) = the
      perpendicular local axis × (`xmm11 * Height`), both turned by the light place's
      rotation `[rdi+0x0C..+0x18]`.
    - Type 7 (SPHERE, `0x14233009a..0x1423300b0`): `Data1 = (r,r,r)` with `r = xmm11 * Width`
      (Width, not Height); `Data2` ignored.
    - Type 8 (LINE, `0x1423300b5..0x142330222`): `Data1` = rotated local X × (`xmm11 * Width`);
      `Data2 = (0, xmm11 * Height, 0)` (the thickness rides in `Data2.y`, which the upload
      moves to the shader's `Data2.x`).
    `light+0x7C` is the computed reach (not cfg `Range`): the second Type switch (table
    `0x14233046C`) picks a `metric` — Types 0/2: `xmm11²`; Types 1/3/4: `1.0`; Types 5/6:
    `4*|Data1 × Data2|` (`0x142330231`, cross length ×4 = full quad area); Type 7:
    `2π * Data1.x²` (`0x142330323`); Type 8: `4π * |Data1| * |Data2.y|` (`0x1423302C9`).
    Then `0x142330342..0x142330389`: `reach = sqrt(metric * strength[cgf+0xB8] *
    [render+0x130] / [render+0x12C])` and stores it at `light+0x7C` (the change flag is set
    when it differs by > 0.1). Cfg `Range` (`+0xA4`) is only `light+0x80 = xmm11 * Range`
    (`0x14232fade`) used for culling; **[Job 190, address WRONG, 2026-12-29: store light+0x80 is `0x14232faef` (`C5 FA 11 83 80 00 00 00`), multiply `0x14232face`; 0x14232fade is not that store; reach formula 0x142330342..0389 confirmed; see "Job 190".]** upload record `+0x28` = `light+0x7C` is the shader's
    Range. This matches `rust/files/src/lamp_light_117.rs`.
  - **AnimateOffset / AnimateSpeed are only in `0x1423307A0`** (called from upload at
    `0x142585109`): copies the light's world position `[light+0x40..+0x48]` to the output; if
    any of `[config+0xD8/+0xDC/+0xE0]` is non-zero, takes time `t` from the root/MAIN object
    (`[root+0x44] & 0x1000` -> `[0x14746F0C8]+0x320`, else `[0x14746F610]+0x3DC8` -> `+0x2C`),
    computes `φ = fmod(t * AnimateSpeed / 1000, 2π)` (`fmodf` at `0x142330885`), and adds
    `(x*sinφ, y*sin(φ+π/2), z*sin(φ+π)) = (x sinφ, y cosφ, -z sinφ)` (`0x142330896..0x1423308ed`).
    So the sway moves only what shines (the upload/area record), not the lamp's own `+0x40`.
  - **`AddAreaLightsTex` (`0x142588410`) and `0x142588670`:** called from the upload
    (`0x142586668`) after the manager creates its `AreaLightsTex` descriptor once
    (`[manager+0x2F8]==0`, `0x142604710`, record 0x400 words, name `0x14559C260`) and finds
    one of 10 slots whose 40-byte key matches the owner's +0x50 key or whose counter is >= 20
    (`0x142586590..0x142586620`); the chosen slot index goes into upload record `+0x2C`.
    `0x142588410` guards on descriptor ready byte `+0xAC != 0`, slot index < 10, manager
    `+0x518 != 0`, manager `+0x180` valid with byte `+0x155 != 0`, and `0x1424E9790(...,5)==1`;
    it binds the slot's picture (`descriptor+0x90` width, `+0x92` height, `+0x9F` slices/mips),
    dispatches the "AddAreaLightsTex" compute in 8x8 groups (`(w+7)/8, (h+7)/8`, slot*
    slices at `0x14258859C..0x1425885B7`), then calls `0x142588670` that creates
    `AreaLightsTmpFilterTarget` (`0x14559BFF8`) and dispatches a filter pass per level from
    full size halving to 1x1 (`0x142588910..0x142588A96`). It runs on upload when a slot was
    assigned, not every frame (matches the counter note above). The sign of the sine
    (`sin(φ+π) = -sinφ`) and the exact local axis choice for `Data2` should be copied from
    the listed instructions when implementing.

### E13b: Local lights and area lights in the cluster grid (job 98, PROVEN, installed exe, 2026-12-27)

Area lamps (cfg Type 5/6/7/8) are **not** put into the point or spot lists and are not
approximated as points: they are local lights of their own kind in the cluster grid, evaluated
with LTC shapes. This closes the open part of job 98 ("wide lights act as points").

- **Manager and frame call.** MT_LIGHT is manager id 9, vtable `0x145598150` (ctor `0x142581110` ->
  `0x14ae3b910`). Vtable slot `+0x60` is `0x142583130` (lifecycle loop `0x1422b9940`, called
  before `PRERENDER (MANAGERS)`; see `ANNO117-MANAGER-MAP.md` 4.7). It walks the active lights,
  calls the upload `0x142584ec0` for each one, then calls
  `0x14251a530(this, this+0x188, this+0x1a0, this+0x200)` at `0x1425832df` (`E8 4C 72 F9 FF`;
  `lea r9,[rsi+0x200]`, `lea r8,[rsi+0x1a0]`, `lea rdx,[rsi+0x188]` at `0x1425832c5..0x1425832df`).
  The three vectors are the per-frame point / spot / area upload lists.
- **Upload type switch (`0x142584ec0`).** It reads the cfg LIGHT Type at `[config+0xa0]` and
  jumps at `0x14258515b..0x142585174` (bytes `0F 87 59 17 00 00 ... FF E2`): 0 -> point case
  `0x142585176` (vector `+0x188`), 2 -> spot case `0x142585487` (vector `+0x1a0`),
  5 -> `0x14258639f`, 6 -> `0x1425866c8`, 7 -> `0x14258674f`, 8 -> `0x1425867ad` (all four
  allocate in vector `+0x200`), 1 -> skip. Case 5 allocates through `0x142664eb0(this+0x200)` and
  stores shader `AreaLight.Type = 1` at `0x1425863e5` (`BA 01 00 00 00 89 50 0C`); case 6 stores 2
  at `0x142586709`; case 7 stores 3 at `0x142586790`; case 8 stores 5 at `0x1425867ee`
  (`C7 40 0C 05 00 00 00`, bytes checked). The 104-byte (`0x68`) area upload record is compacted
  by `0x14251af30` from `this+0x200` (stride `0x68`) into a 100-byte (`0x64`) list at `this+0x58`
  (line `0x14251b0b8`: `(arg4+8-arg4)/104` -> `0x14253a4d0(arg1+0x58, t5)`), with the 819 cap
  `0x14251b7aa..0x14251b7b5` (`BA 33 03 00 00` = `0x333`, call `0x14253a4d0(arg1+0x58,819)`). Its
  fade/length rule is the third loop already noted above (no lamp brake B; `0x14251b42e..4df`).
- **Cluster cells.** `0x14251a530` clears the 8,192 cell records at `manager+0xb8` (stride
  `0x48`; three u16-index lists: point at cell `+0x00`, spot at `+0x18`, area at `+0x30`), calls
  `0x14251af30`, `0x14251b7d0` (100-byte area list -> 80-byte GPU `cAreaLights`, manager `+0xa0`),
  then the three cell builders:
  - `0x14251c3c0` (point list `arg1+0x28`, 64-byte records),
  - `0x14251cb50` (spot list `arg1+0x40`, 148-byte records),
  - `0x14251d5e0` (area list `arg1+0x58`, 100-byte records): appends each 16-bit area-light index
    to cell `+0x30` through `0x14253ffe0(q[arg1+0xb8]+v83+0x30, &home_10)` at `0x14251dc70`
    (`E8 6B 23 02 00`; loop increments `+0x48` per cell).
  Finally `0x14251dd80` compacts all cells (full description in "Lamp brake" below): bytes at
  `0x14251ddd5..0x14251ddfa` read the three counts — point `word[cell+0x10] & 0x7ff`, spot
  `word[cell+0x28] & 0x3ff`, area `word[cell+0x40] & 0x7ff` — and pack
  `((areaCount << 10 | spotCount) << 11) | pointCount` into the cell's second dword; it copies
  the 16-bit indices in order point, spot, area, so a cell entry is
  `(startIndex, counts)` exactly as the shader reads it.
- **Shader side (shipped source).** `functions_light.fxh` defines `ClusterLights`
  (`IndexStart`, `NumPointLights = cell.g & 0x7ff`, `NumSpotLights = (cell.g & 0x1ff800) >> 11`,
  `NumAreaLights = (cell.g & 0xffe00000) >> 21`; lines 31-37, 113-129). `GetAreaLight` (lines
  240-268) takes `IndexStart + NumPointLights + NumSpotLights + i` and reads 5 float4 per light
  from `cAreaLights` (`constants_light.fxh`: `FLOAT4_PER_AREA_LIGHT 5`, max 819).
  `functions_lighting_base.fxh` `PbrLighting` calls `GetPointLighting`, `GetSpotLighting` and
  `GetAreaLighting` for every lit pixel when clustered shading is on and
  `BRDF_FLAG_DISABLE_CLUSTERED_SHADING` is clear (lines 205-207, 285-301). `GetAreaLighting`
  (lines 697-730) loops `NumAreaLights`, optionally applies local shadows (6 samples, radius 4),
  and calls `ComputeAreaLighting` (`functions_area_lighting.fxh:712-926`) for QUAD/ELLIPSE/LINE
  LTC with `distFac = smoothstep(Range, 0.8*Range, distance)` and `factor = PI*PI*distFac*shadow`.
  There is no point fallback for area lights in the shader.
- **Shipped census (installed 117 data, all 19,444 `.cfg`).** 6,683 LIGHT entries; Type 0 =
  6,532, Type 2 = 57, Type 5 = 21, Type 6 = 25, Type 8 = 48 (no shipped Type 1/3/4/7). Area
  lamps: 94 LIGHT entries = 39 in 37 portrait files (`data/base/graphics/portrait/hdri/` 37
  entries in 36 files + `portrait/narrative/rival_athr_iorgwyn/rival_athr_iorgwyn_testscene_02.cfg`
  2 entries), 26 in `data/base/graphics/library/modular_level_kits/stone_henge_island/stone_henge_mold_01.cfg`,
  26 in the same path under `shared/base/...` (a second shipped copy; file bytes differ), and 3
  Type 5 entries in `data/base/graphics/ui/3d_objects/world_map/token/{token_albion,token_colosseum,token_egypt}.cfg`.
  Counting the `stone_henge_mold_01` asset once gives **68 lights** (39 portrait + 26 mold + 3
  tokens), 39 portrait — the numbers of the old job line.
- **Switched off as shipped (checked by the renderer chat, 2026-12-27).** PROVEN: the body of `GetAreaLighting` stands in
  `#ifdef ENABLE_AREA_LIGHT`, and `functions_lighting_base.fxh:56` has that `#define` commented out. The exe adds the definition
  in `0x142583590` only when the byte `[MT_LIGHT+0x148]` is not 0 (`0x1425835cd`, `40 38 B1 48 01 00 00`; `je` past it at
  `0x1425835d4`). The constructor sets it to 0 (`0x14ae3b922` `31 FF`, `0x14ae3bc85` `40 88 BB 48 01 00 00`). NOT FOUND: a direct
  write of that byte in the functions of the light manager (searched by pattern and in those that `short` was asked about; a write
  through another base register or in a scrambled function would not be seen). So INFERRED: the lamps are uploaded and put into the
  cells, and no pixel is lit by them. The compiled shaders (`.fxo`) were not looked at.
- **Viewer impact.** The engine never treats wide lamps as points; the old Python lamp path did
  (scene_markers.light_spot returns no cone unless Type 2, lamp_grid has no type filter), which is
  what "wide lights act as points" described. The Rust viewer currently drops kinds other than 0
  and 2 (`lamp_light::Rules::knows`) and prints `NOT DRAWN: N lamps that shine with an area`;
  implementing the engine's area path needs the `cAreaLights` buffer, cluster area entries and the
  shipped LTC textures (`cLTC0Tex`/`cLTC1Tex`). Renderer chat deliberately left area lamps out as
  low value (68 unique lights, 39 in portrait scenes); no point approximation should be used.

## Lamp brake `0x14251dd80` and the `+0x118` bit 1 (job 5, PROVEN, installed exe, 2026-12-26)

### What `0x14251dd80` returns and does

It returns **nothing** (`void`; no return register is written and 0x14251a6dc ignores
it). It updates the persistent float **B** in the current local view/context:
`B = [[0x14746F610]+0x3DC8]+0x3D10` (`0x14251e042` reads it, `0x14251e05b` stores it).
The constructor `0x14aa1d9c0` (called at 0x1424742c1) initialises `+0x3D10` to `1.0f`:
`0x14aa1deb mov eax,881C050Fh; 0x14aa1dcf0 sub eax,[0x154ffef24]; 0x14aa1dcf6 mov [rsi+3D10h],eax`;
the dword at `0x154ffef24` is `0x489C050F`, so `0x881C050F-0x489C050F = 0x3F800000`
(1.0f).

`0x14251a530` calls `0x14251af30` (which reads B at `0x14251b051`), then calls
`0x14251dd80` at `0x14251a6dc` with `rcx = manager` and `rdx` = the temporary buffer
returned by the view's slot `+0xA0` (freed immediately afterwards via slot `+0xA8`).
So a change made by `0x14251dd80` is seen by the **next** call/frame of `0x14251af30`.

`0x14251dd80` rebuilds the manager's cell table and then computes the new B:

- The 8,192 cell records at `[manager+0xB8]`, stride `0x48`, each have three lists of
  `u16` indices. List counts are at cell `+0x10`, `+0x28`, `+0x40`; when a count is <= 8
  the data is inline at cell `+0x00`, `+0x18`, `+0x30`, otherwise the qword at `+0x00`,
  `+0x18`, `+0x30` is a heap pointer (`0x14251dddc..0x14251de36`). For each cell it
  packs the three 11/10/11-bit counts into a dword (`0x14251ddd5..0x14251ddfc`) and
  writes the 64-bit pair `(start offset in shared u16 array, packed counts)` into the
  8-byte-per-cell destination buffer (`0x14251de0a`). If
  `start + lenA + lenB + lenC >= [manager+0x10] * [manager+0x14]` (`0x14251de1a cmp edx,r14d;
  0x14251de1d jae`), it leaves the lists uncopied; otherwise it appends them to
  `[manager+0xC0]` (u16 array) and advances `[manager+0xC8]` (total used entries).
- Fullness of the frame:
  `full = max( N_point / 6000.0, total_cell_entries / (W * H) )`, where
  `N_point = ([manager+0x30] - [manager+0x28]) >> 6` is the number of 64-byte point
  records built by `0x14251af30`, `6000.0` is `[0x14632463c]`, and
  `W * H = [manager+0x10] * [manager+0x14]` is the shared cell-table size (512 x 256 =
  131,072 per the light-grid notes). Instructions: `0x14251df4e..0x14251dfc0`.
- Per-call factor `k` from `full` (`0x14251dfc4..0x14251e028`):
  - `full > 0.8` (`[0x146323be0]`):
    `t = clamp((full - 0.8) / 0.2, 0, 1)` (`0.2 = [0x1463239a0]`);
    `k = (1 - t) * 0.99 + t * 0.5` (`0.99 = [0x146323c88]`, `0.5 = [0x146323af0]`).
    `k` runs from `0.99` just above 0.8 down to `0.5` at 1.0.
  - `full <= 0.8`:
    `t = clamp((full - 0.8) / -0.8, 0, 1)` (`-0.8 = [0x146324868]`, i.e. `1 - full/0.8`);
    `k = (1 - t) * 1.01 + 2 * t` (`1.01 = [0x146323cd0]`). `k` runs from `1.01` at
    0.8 up to `2.0` at 0 (`0x14251e004..0x14251e028`).
  There is a jump at 0.8: `1.01` from the low branch versus `0.99` just above it.
- Persistent update: `B_new = clamp(B_old * k, 0.001, 1.0)` (`0.001 = [0x1463237a4]`,
  `1.0 = [0x146323cb0]`; `0x14251e033..0x14251e05b`). In practice B stays saturated at
  1.0 whenever fullness is below 0.8 (k > 1 there), and only decays while > 80 % of
  either the 6,000 point lamps or the 131,072-entry cell table is full (the old note's
  "few lamps of one building stay at the upper end" is thus proven, not inferred).

**How B multiplies lamp worth (`0x14251af30` -> `0x14251e070` -> `0x14ac5c750`).**
`0x14251b051 vmovss xmm8,[rcx+3D10h]` loads B; the point loop passes it on stack slot
`[rsp+28h]` (6th argument) to `0x14251e070` at `0x14251b13a/0x14251b156`; the spot
loop does the same at `0x14251b259/0x14251b276`. `0x14251e070` is `jmp 0x14ac5c750`
(readable 249-byte function; the old note called it protected). At entry `sub rsp,68h`,
so `[rsp+0x90]` = argument F (`view+0x694`), `[rsp+0x98]` = argument B. The body
(`0x14ac5c750..0x14ac5c848`) computes:

```
bright = fourthroot(color.x + color.y + color.z)       // two sqrts at 0x14ac5c799..c7cb
reach  = xmm2                                           // point: [lamp+0x0C]; spot: length of [lamp+0x20..0x28]
far    = max(0.1, sqrt((eye-lamp)^2) - 30)              // 0x14ac5c7e9..c828
v      = B * F * reach * bright * 1024 / far            // 1024 = [0x1463245c8]; returns xmm0
```

Then both loops apply `fade = clamp((v - 0.1) / 0.9, 0, 1)` and drop lamps with
`fade == 0` (`0x14251b15b..0x14251b178` for point, `0x14251b27b..0x14251b298` for
spot). The third (100-byte area-light) loop uses its own copy of the formula at
`0x14251b42e..0x14251b4bc` with F but **without B** (it never calls `0x14251e070`).

### Who sets bit 1 of object `+0x118`, and what the shadow-lamp decision reads

The read is not inside visibility `0x14247f660` and it is not on a lamp record: it is
inside the lamp-shadow decision `0x14247d860` at `0x14247dc74`:

- `0x14247dc07..0x14247dc25`: takes the current view/context
  `[[0x14746F610]+0x3DC8]`, gets the lamp's reach box through the lamp/view vtable
  slot `+0x68`, then walks the object vector at context `+0x3D18..+0x3D20`.
- Per object `rcx`: `0x14247dc67 test byte [rcx+0FCh],80h` (the `.cfg`
  `RenderPropertyFlags` bit 7 propagated to `+0xFC` by `0x1424adcf0` at
  `0x1424addda..0x1424addee`); if set, `0x14247dc74 mov eax,[rcx+118h]; shr eax,1;
  0x14247dc7c test al,1` checks bit 1. Then it builds the box
  `center = +0x100/+0x104/+0x108`, `extent = +0x10C/+0x110/+0x114` (min/max = center ±
  extent, `0x14247dc84..0x14247df?`), tests overlap against the reach box, and pushes
  the object pointer with `0x1403f38e0` (`0x14247dd13..0x14247dd1a`).
- Thus bit 1 is a general **object render-state** flag, not a property written by a
  lamp. Its sole writer is **`0x1424adb10`** (341 bytes, 96 call sites incl. protected
  ones; called whenever an object's render record/visibility changes, e.g.
  `0x14255c2b0` at `0x14255c4c7`, `0x14255c680` at `0x14255c807`, `0x1424abe00` at
  `0x1424abe3f`, `0x142458310` at `0x1424588bd`, `0x142460560` at `0x142460710`).

`0x1424adb10(obj)` works as follows (`PROVEN`, instruction bytes):

```
if ((*(u32*)(obj+0x44) & 0x200) == 0) {          // not loaded
    *(u32*)(obj+0x118) &= ~2;                    // 0x1424adb22
    return 0;                                    // 0x1424adb29
}
bool a = (*(u32*)(obj+0xE4) & 0xFF000000) != 0;   // 0x1424adb31..3d
bool b = ((*(u32*)(obj+0xF0) & 0x2A1A7FA0) != 0) // 0x1424adb37..55
      && ((*(u32*)(obj+0xEC) & 0xFF000000) != 0);
bool bit = (*(u32*)(obj+0xF0) & 0x40) == 0 && (a || b); // 0x1424adb5d..71
u32 old = *(u32*)(obj+0x118);
if (bit != ((old >> 1) & 1)) {
    *(u32*)(obj+0x118) = (old & ~2u) | (bit ? 2u : 0u) | 1u; // 0x1424adb88..a2
    if (bit) 0x1424b0090(obj); else 0x1424b00f0(obj);        // 0x1424adbaf/b6
    // toggle bit 3 (0x08) of the object's draw record byte +0x0C:
    //   base = *(u64*)( *(u64*)(*(u64*)(obj+0xA8)+0x20) + [obj+0x98]*80 )
    //   index = ([obj+0xB0] & 0xFFFFFF) * 16
    //   byte [base + index + 0x0C] bit 3 = bit     // 0x1424adbbb..c07
    for (child in [obj+0x18] .. [obj+0x18]+[obj+0x20]*8)
        (*child->vtable[0x58])(child, bit);         // 0x1424adc30..c44
}
return (*(u32*)(obj+0x118) >> 1) & 1;              // 0x1424adc55..c64
```

The field at `obj+0xE4` (and `+0xEC`) are packed dwords whose top byte is an alpha
byte in the object's 72-byte render record at `obj+0xB8` (record `+0x2C` and `+0x34`);
`0x1424adcf0` clamps the `+0x2C` top byte to `[obj+0xB3]` (`0x1424adf38..0x1424adf73`),
and the fade/thinning code writes the alpha (`0xFF000000` or computed 0..255) into
`+0xE4` (`0x1424588b0`, `0x1424589cc..9d9`, `0x142460703`, `0x14246075b..76b`).
`obj+0xF0` (record `+0x38`) is the render-flags dword (`0x0A00E0` used by
`0x1424afe60`, `0x2A1A7FA0` / `0x40` here, bit 31 set by `0x1424abfb0` at
`0x1424ac4fa`). No other instruction writes bit 1 of `+0x118`: all other `+0x118`
writers touch bit 0, 2, 4, 5, 6, 7 or the kind bits 25..31 (e.g. `0x1424afef0` sets
bits 4/5, `0x1424addba` clears bit 6, `0x1424adcf0` sets bit 7, `0x1424b0150` clears
bit 0).

**Consequence for lamp shadows:** a lamp's moving-shadow tile is requested when its
reach box contains at least one object that has both `+0xFC & 0x80` (cfg
`RenderPropertyFlags` bit 7) and `+0x118 & 2` (i.e. loaded, not
`+0xF0 & 0x40`, and either alpha of `+0xE4` is nonzero or flags `+0xF0 & 0x2A1A7FA0`
with nonzero `+0xEC` top byte). Bit 1 is cleared again only when the object leaves the
loaded state (`[+0x44] & 0x200 == 0`) or its render record stops satisfying that
condition. 

## A texture file missing at the named path, and people folders (job 30, 2026-12-26, installed exe)

Question: what the texture loader does when the file a `.cfg` material names is not shipped (another path, a stand-in texture and which, or none), and whether the folder of a people is ever exchanged in a path. All addresses are of the installed `Anno117.exe`.

- **Material path -> texture manager (PROVEN plain code).** A MATERIAL config input of type `0x0E` (string) holds a wide path read by the value reader `0x1426193a0` (case `0x0E` reads the tag string by `0x140400350`); the config's slot `+0x18` (`0x1424b1a90` -> `0x142614740` -> `jmp 0x14afcca60`, protected, not read) turns such input into a texture request through `0x1426045e0`. Slot `+0x50` (`0x1424b1f70` -> `0x1424b2900`) also sends a type-`0x0E` string to `0x1426045e0` (`0x1424b2a03`/`0x1424b2a5c`). `0x1426045e0(manager, &path)`:
  - length 0 (`cmp qword [rdx+8],0` at `0x1426045e4`) returns 0 (no texture object);
  - a path ending `.bik` or `.bk2` goes to `0x142605620` (video, not a texture);
  - otherwise it builds the descriptor (`0x1426046af..0x1426046f8`: `[rsp+40h]=0`, `+44=0x10000`, `+48=0x7FFFF`, `+4C=0x400`, `+51` byte `(old&0xDE)|0x5E`, `+52=0x1E`, `+53&=0xF0`) and calls `0x142603cb0([0x1472E7300], &path, &desc, 0)` at `0x1426046fe`.
- **One path, cleaned, never rewritten by folder (PROVEN).** `0x142603cb0` first copies/normalises the wide path through `0x140413ea0` (`0x142603ce0`): ASCII `A..Z` made lowercase (`0x140413f30..f4a`), `\` replaced by `/` (`0x140413f5d`), and leading separators stripped unless the string starts with `//` (`0x140413f6f..0x1404140bf`). It then hashes that one string with FNV-1a 64 (`0x142603cfa..0x142603d32`), looks in the cache map `manager+0x1748` (`0x142603d78..0x142603d8a`), and on a miss allocates a texture object, stores the descriptor at `+0x90/+0xA0`, copies the cleaned path to object `+0x50`, puts the name that `0x142607f30` makes of it at `+0x70` (corrected by Claude, 2026-12-26: `ANNO117-TEXTURE-RESOLVER.md` 2.4), and asks `0x1403ded60` ("is this file there?", call at `0x1426041e3`) for that second name. If the answer is false, the size field object `+0xA4` gets 0 (`xor ecx,ecx; test al,al; cmovne ecx,[rbp-29h]; mov [rdi+0xA4],ecx` at `0x1426041e7..0x1426041ef`). The one other candidate, the cleaned name itself, is put there before this test if the made one is not shipped and an option is on; nothing is tried after it.
- **What LoadTexture does with size 0 (PROVEN).** `rd3d::CTextureManagerFS::LoadTexture` `0x142392920` reads `esi = [request->texture + 0xA4]` at `0x14239295a`; `lea eax,[rsi-1]; cmp eax,0x95FFFFF; ja 0x142392989` treats size 0 (and size > 150 MiB) as "not read" (`xor esi,esi`). At `0x1423929c2` `test esi,esi; jne 0x1423929ee`: the zero-size branch calls `0x142392e80` (the `rd3d::CTextureManagerFS::LoadTexture::<lambda_3>` failure logger) with an empty record instead of reading bytes. `0x142392e80` formats `"Loading texture file {} failed\n"` (`0x14557fe88`, `0x142392f6a..0x142392fa4`) and pushes an empty result into the ready list at `manager+0x20A8` (`0x142393042..0x14239309b`). The DDS/reader path (`0x1423929ee..`) is skipped. So for a missing file the loader does not try another path and reads nothing; it logs one failure and produces a texture object with no resource/view.
- **The stand-in is the engine's DefaultTexture, not a shipped file (PROVEN).** The device object `[0x1472E71C0]` has DefaultTexture at `+0x298`, built by `0x142388520`: it zeroes a `0x180`-byte buffer (`0x142388533..0x142388539`, `call 0x1451e6bb0` with `r8d=0x180`) and creates the texture at `0x1423886c6` with format byte 5 (`r8b=5` at `0x142388698`, data buffer `[rsp+40h]=rsp+60h`), storing it at `[rbx+0x298]` (`0x1423886cb`). The bytes are all zero and format 5 is R8G8B8A8_UNORM (proven in `docs/shared/fixes/rendering-and-materials.md`, the same code in the installed exe). When material textures are bound to the 0x8000-entry bindless table, `0x142401c30` gets the default texture's view by `0x1423a5910([device+0x298], 0xFF, 0xFF)` (`0x142401cea..0x142401cff`; that helper returns `[default+0x90]`) and for every material texture slot looks at `[tex+0x140]`: if `tex` is null or `[tex+0x140]` is null, it binds the default view instead (`0x142401d07..0x142401d27`). `0x142403130` also fills all `0x8000` slots with the default view (`0x142403174..0x142403182`, loop `0x1424032d6..0x14240331f`). So a missing (or empty) texture draws the zero DefaultTexture; nothing white or paged from an alternate path is substituted.
- **People folder is never exchanged in a path (NOT FOUND in plain code; protected part named).** No plain code replaces a culture folder segment. The only plain path-normalisation is `0x140413ea0` above (lowercase, slashes, leading slash only). The only plain path-resolution rule for material texture names is `0x142416ec0` (called six times by the OBJ/MTL exporter `0x142414300` at `0x142415250`, `0x142415305`, `0x1424153b7`, `0x142415465`, `0x14241550b`, `0x1424155a8`; it reads the tag value via `0x1403aa0f0`, normalises it with `0x1403ec720`/`0x140457aa0` and the constant `"."` at `0x146be94f0`): if the result ends in `.dds` (`0x1424171d5..0x142417209`) it is kept as is; else it is kept as is if `0x1403deaa0` says that exact original file exists (`0x142417289`); otherwise the last `.` is cut (`0x144f237d0` at `0x14241730e`) and `_0.dds` is appended (`0x142417393..0x1424173a0` or `0x1424173af..0x1424173d1`). Only the extension changes; the folder is untouched. The strings `roman_celtic`, `celtic`, `egypt` in the exe are game-data paths/asset names (e.g. only one `roman_celtic` cfg-path string at `0x1456ebfd0`, used at `0x142dce20e`), not a folder-exchange table; `roman_egypt` does not occur in the exe at all. The protected material initializer `0x14afcca60` (and the protected texture loader targets `0x14afa5ab0`, `0x1480ece30`, `0x14a6ddde0`) were not read; inside plain code no culture branch exists.
- **Shipped example.** `shared/base/graphics/roman_celtic/buildings/public/forum/forum_01.cfg` names `data/base/graphics/roman_celtic/buildings/public/forum/maps/public_roman_forum_fountain_floor_diff.tga` (line 118). The archives ship only `data/base/graphics/roman/buildings/public/forum/maps/public_roman_forum_fountain_floor_diff_0.dds` (`graphics_roman.rda`, 5,592,580 bytes); no `roman_celtic` file of that name exists. `data/base/graphics/roman/environment/props/vegetation/grass/grass_01_a/maps/grass_01_a_diff_0.dds` is shipped while the `.cfg` names `.../grass_01_a_diff.psd`, so the `_0.dds` extension rule is the normal path; no culture folder is exchanged for forum_01, and the game's own data leaves those 73 textures missing (they become the zero DefaultTexture). The Rust `of_another_people` guess (`rust/files/src/game.rs`) is not an engine rule.
- **What goes without our guesses (counted 2026-12-27 over the 12,793 .cfg that the game loads).** 23 files, 267 references, no other file is found in place of any.
  *Named by no settings file:* forum_01 (roman_celtic, 34 textures here; the log and the Debug report count 30, the difference was not looked into) and ivory_casket (dlc03 `egypt`, 13; assets.xml names the one under `roman_egypt`): colour maps too, so walls go;
  the three modules of the white flagship (`skin_05_white`): the dye mask, which is on. *Named by assets.xml:* meadow_beehives (roman and dlc03 `roman_egypt`): 3 metal maps each;
  mountain_copper_ore_workarea (celtic and dlc03 `roman_egypt`): the height map of a ground decal; base_station_neutral_01 (celtic): a height map whose switch is off, so nothing. The other 13
  skin files name a dye mask whose switch `DYE_MASK_ENABLED` is 0: nothing changes.
  **INFERRED: the game shows them the same way.** For it: no plain code changes the folder, a missing file becomes the zero texture, and what the used ones lack is small maps, a shipped
  fault that nobody sees. Open: what the calls into protected code do (`0x14afcca60`, `0x14afa5ab0`, `0x1480ece30`, `0x14a6ddde0`; not read).

## CAssetDataManager (assets.xml values): installed-exe re-read (job 131, 2026-12-27)

All addresses are of the installed `Anno117.exe` unless marked "protected" (`>= 0x1478ed000`:
recorded as UNKNOWN, never used as proof here). The shipped counts were measured from
`config.rda` of the installed game on 2026-12-27; the older `ANNO117-05-CONFIG.md` numbers
(46,440,056 B, 52,994 `<Asset>`, 42,359 records) no longer match the installed files
(see table below). The "Assets, texts, sounds..." section above is from the analysed build;
its addresses are leads. Several old addresses are instruction sites, not function starts:
the installed constructor is `0x14330a510` (old `0x143308ce0`), the copy routine is
`0x1429c76b0` (old `0x1429c5fa0` lands in an unrelated vector destructor `0x1429c5f80`),
and the key lookup is `0x142a91a10` (old `0x142a90300` lands in an unrelated property
reader `0x142a8ffe0`).

### 1. Class, globals, vtables and methods

- **Name and source.** `rdgs::CAssetDataManager` is the logger/string name in
  `0x14330b780`/`0x14330b120`/`0x14330bcd0` (`0x145720c70`, `0x145720d20`, `0x145721860`);
  the same functions log source path `0x145720c20`
  `...\GameSession\AssetData\AssetDataManager.cpp` (ReloadAssetData at source line 384,
  RevertScenarios at 532). No factory id/manager slot was found: the object is created
  directly at app start and also by the protected lazy getter target `0x14f0249a0`
  called through wrapper `0x14330a850` (169 B; target UNKNOWN).
- **Manager object: 0x70 B, constructor `0x14330a510` (766 B):**
  `+0x00` vtable `0x145722bd0` (slot 0 = destructor `0x140472a30`), `+0x08` vtable
  `0x145722bc0` (slot 0 = `0x143349994`); `+0x10..+0x30` zeroed; `+0x18` = 400 B
  loader object created by `0x142a31280`; `+0x38` dword 0; `+0x40` qword 0; `+0x48`
  dword 0 (passed as argument to `0x142a31a90` by LoadScenario); `+0x4c` dword
  initialised `0x01000000` (bytes `+0x4c=0, +0x4d=0, +0x4e=1`); `+0x50` = empty 32 B
  tree sentinel (`alloc 32` at `0x14330a56e`, inserted `[+0x50]` at `0x14330a584`;
  the set of GUIDs to leave out); `+0x58` qword 0; `+0x60` inline lock object with
  vtable `0x14556e208`, `+0x68` qword 0.
- **Flags set at app start `0x140461eb0` (932 B, called from `0x140464603` in
  `0x140464290`).** `0x140461ed4` allocates `0x70`; `0x140461ee5 e8 26 86 ea 02`
  calls `0x14330a510`; `0x140461eeb 48 89 05 36 47 e8 06` stores the pointer in
  **`[0x1472e6628]`**; `0x140461ef2` clears byte `[0x1472e6620]`. Start options
  `/loaddlc` (`0x145443158`), `/loadalldlccontent` (`0x1454430c8`),
  `/loadonlyvanillacontent` (`0x145443108`) are tested through `0x140467870`.
  `+0x4d` selects the path mode: at `0x1404621ed 88 48 4d` it is set to
  `(flag[arg1+0x28] != 0 || byte[opts+0x62] != 0) ? 1 : 0`; normal play sets 1
  (export paths), the developer mode sets 0 (game/asset paths). `+0x4c` is set to 1
  at `0x1404621ce c6 40 4c 01` when app flag `arg1+0x29 != 0`. `+0x4e` is cleared at
  `0x1404621ae c6 40 4e 00` when `opts+0x60 != 0 || opts+0x61 == 0`, followed by
  `0x142a318b0` (`e9 9b 78 e9 09`, a 5-byte jump thunk to protected `0x14c8c9150`,
  UNKNOWN); otherwise `data/console` (`0x145442c58`) is appended to the allowed
  folders at `0x14046212b`. The nine default allowed-folder
  strings are built by the loader constructor `0x142a31280` at
  `0x142a314dc..0x142a31653`: `data/base`, `data/dev`,
  `data/unscheduledlivecontent`, `data/cdlc01`, `data/dlc01`, `data/cdlc02`,
  `data/dlc02`, `data/cdlc03`, `data/dlc03`. The later use of `+0x4c/+0x4e` is not
  traced (UNKNOWN).
- **Loader object at manager+0x18: 400 B, constructor `0x142a31280` (1,108 B):**
  vtable `0x145686fc0` (15 slots: slot 0 destructor `0x142a316e0`, slot 5 = completion
  dispatch `0x142a332d0`, slot 13 = `0x142a33370` (`[arg1+0x4c]++`), the rest generic
  memory/container helpers such as `0x14228a240`/`0x14228a2d0`; base table
  `0x145561600`). Fields proven by writers/readers: `+0x40` pointer to the 25,904 B
  (0x6530) asset-data object, stored at `0x142a327c3`; `+0x48` queued request count;
  `+0x4c` completed count; `+0x50` refcount/mutex helper; `+0x58` tree; `+0x68` byte;
  `+0x118` vector of 0x28 B path entries (`+0x20` flag byte); `+0x130` rolling hash;
  `+0x138` path-mode byte (= manager+0x4d); `+0x150` allowed-folder vector;
  `+0x168/+0x170` ref-counted observer (`0x1457227f0`); `+0x178` dword request kind,
  `+0x17c` byte scenario-layer-active flag.
- **Asset data object `[0x14746f648]`: 0x6530 B (25,904 B), vtable `0x145687a30`
  (13 slots), created in `0x142a32650` (alloc/zero at `0x142a326af..0x142a326ca`,
  vtable object stored at `0x142a326c3`, pointer stored at loader+0x40 at
  `0x142a327c3`, global `[0x14746f648]` stored at `0x142a32856`, allocator
  `0x144f1cbf0`).** Layout proven in code: `+0x148` subobject vtable `0x145687a00`
  (5 slots, properties/defaults handler), `+0x190` template map subobject vtable
  `0x1456879e0` (slot 0 `0x142a30d40`; sentinel at `+0x198`), `+0x1b0` GUID→asset
  tree (slot 3 lookup `0x142a2e550`: returns node `+0x28` at `0x142a2e58f`),
  `+0x1d8` 1057×0x18 table, `+0x6340/+0x6348/+0x6350` vector of 0x38 B group
  file references, `+0x6380` test-file vector, `+0x63a8` file hash, `+0x6508/
  +0x6510/+0x6518` vector of 0x48 B scenario layer records, `+0x6520` tree used
  for GUID insert/replace, `+0x64f8` tree. `0x145687a30` slots: 0 `0x142a2d470`,
  1 `0x140a86910`, 2 `0x140c3f570`, 3 `0x142a2e550`, 4 `0x1417030f0`,
  5 `0x142a2fd80`, 6 `0x142a2fd60`, 7 `0x142a2fe70`, 8 `0x142a2fec0`,
  9 `0x142a301f0`, 10 `0x142a30090`, 11 `0x142a30330`, 12 `0x142a2fd30`.
- **Methods (installed):**
  - `0x14330a900` (142 B): starts base load; `0x14330a918 e8 33 7d 72 ff` calls
    `0x142a32650(loader, b[manager+0x4d])`; calls protected `0x149b33570` with
    `(data+0x6520, q[manager+0x50], manager+0x50)` (UNKNOWN); increments loader+0x48;
    queues properties path with kind 0 through `0x142240880` at `0x14330a97e`.
  - `0x14330a990` (954 B): waits for `0x4c >= 0x48` while polling `0x142240330`
    and sleeping 50 ms (`0x6b9d662(50)` at `0x14330aa13`), at most 20,000 ms
    (`0x14330aa22`, 0x4e20), then calls `0x142a32a30(loader)` at `0x14330aa37`
    (reset/cleanup); afterwards does post-load global lookups.
  - `ReloadAssetData` `0x14330b120` (1,363 B): locks manager+0x60 (`vt1` at
    0x14330b25f), calls `0x142a31f10(loader, 1)` at 0x14330b269 (releases old
    data: sets `[0x14746f648]=0`, detaches, posts cleanup via `0x140420f40`, then
    cleanup `0x142a32a30`), calls `0x14330a900` at 0x14330b271, `0x14330a990` at
    0x14330b279, unlocks, emits `AssetDataReloadEvent` (`0x145720d08`) through the
    event system (`0x1403906a0`/`0x142ca1040`).
  - `LoadScenario` `0x14330b780` (1,349 B): `0x142a31e40(loader)` at 0x14330b8b5
    (remove old layer), `0x142a31a90(loader, manager+0x48)` at 0x14330b8c2 (queue
    scenario file), `0x14330a990` at 0x14330b905, event.
  - `RevertScenarios` `0x14330bcd0` (1,348 B): returns at once if loader byte +0x17c
    is 0 (`0x14330bcfb`); else locks/release (`vt28`/`vt46`), calls `0x142a31e40`
    at 0x14330be43/0x14330be66, `0x14330a990` at 0x14330be8e, event.
  - Scenario helpers: `0x142a31e40` (208 B) sets loader+0xb0=1, +0x17c=0, calls
    `0x142a2eec0(data)` (pops/restores 0x48 B layer records at data+0x6508..+0x6510,
    using `0x142a2f940`/`0x142a2f690` and template map data+0x198; returns whether a
    layer was restored); if restored shifts the 1057×0x18 table at data+0x1d8,
    calls protected `0x14c8a98b0` (UNKNOWN), looks up asset 2001270 (`0x1e8976`)
    via data vt3, calls protected `0x14c603af0` (UNKNOWN) and stores result at
    `[0x14746f618]`. `0x142a31a90` (942 B) reads scenario path prefix
    `scenario/config/export/main` or `scenario/config/game` (strings `0x14568a520`/
    `0x14568a498`), copies `i[arg2]` into loader+0x178, uses job kind 4
    (`0x142a31deb` calls `0x142240880` with arg4=4), increments +0x48/+0x4c.
- **Tables.**
  - Property-name table `0x14568f7e0`, 1057 entries × 16 B `{char *ptr; u64 len}`;
    entries 0..3: `AudioTextPool` (`0x145639d38`,13), `Position` (`0x14543f830`,8),
    `Standard` (`0x14547b860`,8), `Text` (`0x14547f5f0`,4). Global name→ordinal map
    pointer `0x1472eef20` is built by `0x1429d2100` (976 B) on first use; loop limit
    1057 at `0x1429d23a0` (`if v4+1 < 1057`). Keys are 0-based ordinals into this table.
  - Property factory `0x1429c8720` (39,380 B): jump table at `0x1429d1070`
    (`cmp eax,420h` at `0x1429c879a`, cases 0..0x420 = 1057).
  - Property object base constructor `0x1429c73d0` (627 B): vtable
    `0x145687af0`; initialises 0x48 B property containers; named template
    objects are 0x68 B (`alloc 104` at `0x142a30f9c`) with vtable `0x1456879b0`
    (slots: 0 `0x142a30c10`, 1 `0x142a30c60`, 2 `0x1403d4d80`, 3 `0x141b29c60`,
    4 `0x1429d26b0`). Container vtables: `0x145687af0` (5 slots: 0 `0x1429c7650`
    destructor wrapper, 1 `0x1429d24d0` values reader, 2 `0x1404c2a80`,
    3 `0x1429c83a0`, 4 `0x1429d26b0`), `0x1456879b0`.

### 2. File pipeline, request kinds, XML reader

- **Path initialisation `0x142a32650` (978 B).** `b[loader+0x138] = arg2` at
  `0x142a32679`. Export mode (arg2=1): `+0xb8` `data/base/config/export/properties.xml`
  (`0x145442e10` at 0x142a32934), `+0xd8` `templates.xml` (`0x145442ec0` at
  0x142a3294d), `+0xf8` empty, vector `+0x118` gets `assets.xml` (`0x14543fe00`
  at 0x142a32993, flag byte +0x20=1) then `audio_generated.xml` (`0x14568a650` at
  0x142a329e2, flag=0). Developer mode (arg2=0, from manager+0x4d=0):
  `data/base/config/game/asset/properties.xml` (`0x14568a3e0`), `templates.xml`
  (`0x14568a5f0`), `+0xf8` `baseassets.xml` (`0x14568a590`), vector gets
  `assets.xml` (`0x14568a6b0`); no audio file. The developer files are **NOT PRESENT**
  in shipped archives (`files config/game/asset` = 0 files).
- **Request queue `0x142240880` (1,350 B).** Stores path, callback object
  (`job+0x48 = arg3` at 0x14224093e) and request kind (`job+0x50 = arg4`, instruction
  `44 89 6f 50` at `0x142240949`). `0x14330a900` queues properties with kind 0;
  `0x142a31f90`/`0x142a320e0` queue paths from the nested file lists and increment
  loader+0x48; `0x142a320e0` stores the path-entry flag in `job+0x38`.
- **Completion dispatch `0x142a332d0` (vtable slot 5).** Reads
  `mov r10d,[rdx+50h]` (`44 8b 42 50` at 0x142a332d4); bytes
  `74 67 83 e8 01 74 4b 83 e8 01 74 22 83 e8 01 74 1d 83 f8 01 75 67`:
  - kind 0 → `0x14c8ccb10` (**protected >=0x1478ed000, UNKNOWN**). Old note says
    the properties file is parsed there and `templates.xml` (kind 1) is queued
    next; that chain is not proven in plain code (the plain caller only queues
    kind 0 with path `+0xb8`). Any other kind falls through returning `kind-3`.
    **Correction, Drawing (Codex desktop, Astra, Extra High), confirmed 2027-01-01.**
    `44 8B 42 50` loads **R8D**, then `0x142a332db` copies it to EAX.
    The kind 0 jump at `0x142a33359` uses `0x142a33380` to reach the protected
    part. At `0x14c8ccb31–b3b` (protected part) loader+0x40's data and the buffer
    and length enter the jump at `0x142a2e5a0`. On parse success, in the protected
    part `0x14c8a6d22–d34` calls the data+0x148 defaults object's slot 1 with
    data+8. Vtable `0x145687a00` selects `0x142a30b30`, which jumps to
    `0x14c8c13f0` (protected part, find by Properties and the 1057-key loop).
    Back in the kind 0 handler, `0x14c8ccd4c–d95` (protected part) reads the
    templates path from loader+0xd8, sets R9D to 1 and calls the request queue.
    The kind 1 path `0x142a33333–345` sends buffer, length and a false flag to
    `0x142a33610`. See [D317 effective owner](rendering/ANNO117-06-ATMOSPHERE.md#d317-effective-owner-and-omitted-strengths-for-the-three-shipped-ash-phases)
    for the resulting parent chain. The viewer does not use this dispatch.
  - kind 1 → `0x142a33610(loader, buf, len, 0)`.
  - kind 2 or 3 → `0x142a339e0(loader, buf, len, job, kind==2)`.
  - kind 4 → `0x142a33610(loader, buf, len, 1)` (scenario file).
- **Kind 1/4 `0x142a33610` (964 B).** Calls `0x142a2e680(data, buf, len, arg4)`:
  XML root `Templates` (`0x14547b980` at 0x142a2e904); `0x142a30e90` walks nested
  `Group` (`0x756f7247`+0x70 compare) and `Template` (`0x6574616c706d6554` compare):
  each `Template` allocates a 0x68 B object, sets vtable `0x1456879b0`, calls
  `0x142a30c60` (reads `Name` into +0x48 and child `Properties` → `0x1429d24d0`),
  and registers it through data vtable slot 11 (`ff 50 58` at `0x142a31159` →
  `0x142a30330`, 731 B). Then updates rolling hash (+0x130); if arg4=0 (templates
  done) it queues every vector `+0x118` entry with kind 3 (or dev `+0xf8` with
  kind 2 if non-empty) via `0x142a31f90` (0x142a33946/0x142a33971) and increments
  loader+0x4c; if arg4=1 (scenario done) it clears the 1057×0x18 table at
  data+0x1d8, calls protected `0x14c8a98b0`/`0x14c603af0` (UNKNOWN), sets
  loader+0xb0=0.
- **Kind 2/3 `0x142a339e0` (1,255 B).** Parses via `0x142a2eaf0` → `0x142a2dc90`
  (2,202 B): root `AssetList` (`0x145687ee0`); `0x142a2dc90` handles `Groups`
  (`0x145492e74`), `Group` (`0x14547b688`), `FileName` (`0x14543f820`), `GUID`
  (`0x145448250`), `GroupType` (`0x145687ef0`), `Assets` (`0x14547b584`) and
  `Asset`; each `Asset` calls `0x142a2d5f0`. Group file references are collected
  in data+0x6340 (0x38 B records) and queued with `0x142a320e0` kind
  `(arg5^1)+2` (kind 2 stays 2, kind 3 stays 3). Hash is written to data+0x63a8.
- **Completion barrier `0x142a323b0` (665 B).** Marks `job+0x39=1`; if
  `loader+0x4c + 1 == loader+0x48` (last outstanding file; `0f 85 39 02 00 00` at
  0x142a323df) it either (kind 2/baseassets) queues vector `+0x118` entries with
  kind 3, or calls finalizer `0x142a34370(loader, 0)` (when loader+0xa8==0) or
  drains the pending ring `+0x70` into kind 3 requests; then loader+0x4c++ at
  `0x142a3261e` (`ff 43 4c`). `0x142a34370` (820 B) walks the pending tree
  loader+0x58, checks paths against loader+0x180 via protected `0x1482c22e0`
  (UNKNOWN), calls `0x142a2f2a0`, then protected `0x14c8a98b0`/`0x14c603af0`
  (UNKNOWN) and may queue another scenario file (`0x142a31a90` at 0x142a34668).
  There is no piecewise file buffer joining in the plain code: files are read as
  whole buffers and the nested `FileName` files are separate requests. The old
  addresses `0x142a32c60`/`0x142a2df80` as raw addresses land in the cleanup
  `0x142a32a30` and group reader `0x142a2dc90`, and are not evidence of a join step.
- **Cleanup `0x142a32a30` (2,199 B)** resets the loader after wait/timeout:
  clears loader+0x4c/+0x48, frees pending job records, drops `[0x14746f648]` and
  resets counters (called from `0x14330a990` at 0x14330a990..0x14330aa37 and
  `0x142a31f10` at 0x142a31f89).

### 3. Asset start, inheritance, values, defaults, lists, storage and getters

- **Asset start and precedence `0x142a2d5f0` (1,695 B, called from `0x142a2dc90` at
  0x142a2e4eb).** Reads child `Template` (`0x14547b870`, lea at 0x142a2d64a `48 8d 05
  1f e2 a4 02`; string via `0x140402050`) and looks up the template map
  `0x142a30df0(data+0x190, name)`. If found (rsi=template object) it makes a new
  0x48 B container from it (`r14b=1, r15b=1`) and skips all base tags. Only without
  a template: `BaseAssetGUID` (`0x14547bb88`, lea 0x142a2d69f) read via
  `0x140402180`; if non-zero, asset GUID lookup by data slot 3 (`ff 50 18` at
  0x142a2d8a5 → `0x142a2e550`, tree data+0x1b0) followed by pending tree check;
  found → new container copied from base, base kept (`r14b=1,r15b=1`); not found →
  return null (asset dropped). Else `ScenarioBaseAssetGUID` (`0x145687ec8`, lea
  0x142a2d71e): look up base, new container copied from base, `r15b=0` so call
  `0x142a2f940` at 0x142a2d93e removes the old asset GUID; not found → dropped.
  Else `DeletedBaseAssetGUID` (`0x145687eb0`, lea 0x142a2d7df `48 8d 05 ca a6 c5 02`):
  look up base, `r14b=0,r15b=0` → no new container, `0x142a2f940` removes the old
  GUID; not found → return null. If a new container exists (`0x142a2d901 33 c0`...):
  alloc 0x48 (`0x142a2d90c`) + `0x1429c73d0(new, base, 1)` at 0x142a2d923; find child
  `Values` (`0x145440b3c`, lea at 0x142a2d950) and call container vtable slot 1
  (`ff 50 08` at 0x142a2d98d = `0x1429d24d0`) to overlay its own values; get
  `Standard` via `0x1429dacf0` at 0x142a2d993, read GUID dword `[rax+0x10]`
  (`44 8b 48 10` at 0x142a2d9a5, `4c 8b 45 67`...), and insert/replace in tree
  data+0x6520 via `0x142a2f690` at 0x142a2d9f3 (`e8 98 1c 00 00`; later asset with
  the same GUID replaces the earlier one; shipped data exercises neither duplicate
  nor scenario/deleted: 0 duplicates, 0 overlap with audio_generated). Any base
  must already exist in the loaded trees, otherwise the record is dropped.
- **Inheritance copy `0x1429c76b0` (2,252 B), called by constructor `0x1429c73d0` at
  0x1429c741d.** Sets `[this+0x40] = base` at 0x1429c76df; if base non-null and
  copy flag arg3 != 0, walks the base's property entries: first pass calls
  `[property.vtable+0x20]` at 0x1429c78a3 (`ff 50 20`), second pass calls
  `[property.vtable+0x40]` at **0x1429c7c21 (`ff 50 40` byte-verified)** to copy
  each property, stores the copies in the new container and registers the base
  override bookkeeping at this+0x38. After load, a value read does not walk to
  base (`0x142a91a10` never reads +0x40).
- **Property container layout (0x48 B) and getter API.** `+0x00` vtable
  (`0x145687af0` asset, `0x1456879b0` template); property map at `+0x08`:
  `b[+0x30] == 0` → small inline array, up to 3 entries: 16-bit keys inline at
  `+0x08` (words), 64-bit property pointers at `+0x10..+0x20`, count qword at
  `+0x28`; `b[+0x30] == 1` → sorted vector of 16-byte entries (`int16 key`, pad,
  `qword value`), begin at `+0x08`, end at `+0x10`; `+0x38` base-override
  bookkeeping pointer; `+0x40` base/template pointer. **Lookup `0x142a91a10` (335 B)**:
  inline linear scan at 0x142a91a50 for mode 0; lower-bound binary search at
  0x142a91af0 (`48 8b d1 48 d1 ea 4c 8b d2 4d 03 d2 66 43 39 1c`) for mode 1;
  returns a descriptor `{found/index or entry pointer, bool at +0x20}`. **Getter
  `0x1429dacf0` (314 B)** looks up fixed key word 2 (`mov eax,2` at 0x1429dad03)
  and returns the property pointer; entry 2 of table `0x14568f7e0` is `Standard`,
  so this returns the `Standard` property; `0x142a2d5f0` reads its GUID at
  `+0x10`. Other property readers call `0x142a91a10` with their own 16-bit key.
- **Values reader `0x1429d24d0` (476 B, container vtable slot 1) and factory
  `0x1429c8720`.** Walks child tags of the XML node; for each tag looks up the
  lower-cased name in the global map pointer `0x1472eef20` (built from 1057-entry
  table `0x14568f7e0`), ignores unknown tags (skip branch at 0x1429d25f1:
  `0f 84 83 00 00 00`), creates a property object through section 1 factory with
  the 16-bit ordinal, stores it in the container map and calls its vtable slot 1
  to read the XML into the new property; own values overlay the inherited copies.
- **Defaults.** Property node reader `0x142a308e0` (581 B) reads child tags:
  - `DefaultContainerValues` (`0x145687e10`, compare at 0x142a30991) → calls
    31,304 B registrar `0x1429d2ba0` at `0x142a3099d` (`e8 fe 21 fa ff`). That
    function dispatches tag names to property default constructors (e.g. tag at
    `0x1456914a0` → `0x14284a690`; full list not enumerated here; many callees
    are protected >=0x1478ed000, UNKNOWN).
  - `DefaultValues` (immediate compare qwords `0x56746c7561666544`/`0x65756c61`+
    `'s'` at 0x142a309a7..) → calls `0x1429d24d0` at `0x142a309e8`.
  - `Group` → recurses `0x142a308e0` (0x142a30ab6).
  Generic property readers then consume the resulting default property objects.
- **Empty tags.** Numbers keep the inherited value: integer parser `0x14042ad30`
  (488 B; old `0x14042af00` is inside it) writes the destination only after a full
  successful parse (`mov dword ptr [rsi], edx` at 0x14042ae51, error/failure path
  skips the store). Text becomes empty: string tag reader `0x140402050` calls
  `0x14042a540`, which overwrites the output string via `0x140391e20(out, src, len)`
  at 0x14042a5a9 (length 0 → empty). (Old `0x14042a470` as a raw installed address
  lands in destructor `0x14042a200`, stale address.)
- **Lists.** Generic vector property reader `0x1428698e0` (6,671 B; old
  `0x1428681d0` + 0x1710): if the `Vector` tag (`0x145661b48`) is present, clears
  the previous list even when the tag is empty; items are `Item` (`0x14547bbdc`;
  also accepts `Item ` prefix `0x14563efd0`); `VectorElement` (`0x14563efc0`) /
  `InheritedIndex` (`0x14563ef58`) copies the inherited item N; an item without
  index starts from the `DefaultContainerValues` default item; without the tag the
  inherited list stays. Larger reader `0x1428445a0` (15,006 B; old `0x14283d2a0`
  raw address is in another function `0x14283cdb0`; old+0x1710 = 0x1428449b0 at
  +0x410, `OBJ_Active`) has the same `Item`/`VectorElement`/`InheritedIndex`
  handling for its structure (old "sounds list"). `shared/fixes/assets-and-packages.md:208`
  confirms the list rule from 117 data (1,334 lists, 319 with only an index, none
  past the end; item without number starts from `DefaultContainerValues`).

### 4. Shipped counts (installed `config.rda`, measured 2026-12-27)

| File (under `data/base/config/export/`) | bytes | records / content |
|---|---:|---|
| `properties.xml` | 433,102 | 91 `Group`, 87 `DefaultValues`, 87 `DefaultContainerValues`, 85 distinct group `Name` values |
| `templates.xml` | 903,456 | 1,045 `Template` definitions (1,045 distinct names; regex `<Template>\s*<Name>…</Name>(<Description>…</Description>)?\s*<Properties>`), 1,280 `<Template>` open tags (235 nested property refs), 100 `Group` |
| `assets.xml` | 46,557,274 | 53,140 `<Asset>` open tags = **42,424 records** (direct children of `Assets`) + **10,716 nested asset references**; 41,462 records carry `Template` (579 distinct names, all 579 defined in `templates.xml`); 962 carry `BaseAssetGUID`; all 962 base GUIDs appear earlier in the file; 0 `ScenarioBaseAssetGUID`/`DeletedBaseAssetGUID`; 42,424 `Standard/GUID` values, 0 duplicates; 2,472 `<Groups>`, 7,309 `<Group>`; 34 empty `<Variations />` (31 parent `Object`, 3 parent `ShipRenderConfiguration`) |
| `audio_generated.xml` | 15,872,361 | **17,202 records**, 9 templates: `Audio` 16,448, `StateChoice` 224, `SwitchChoice` 220, `WwiseBus` 132, `GameParameter` 74, `StateGroup` 61, `SwitchGroup` 37, `SoundBank` 5, `WwiseTrigger` 1; 17,202 `Standard/GUID`, 0 duplicates, 0 overlap with `assets.xml`, no `BaseAssetGUID`; 1,923 `<Group>`, 499 `<Groups>` |
| `data/base/config/console/console.xml` | 17,656 | 21 records/21 `Template` refs (console option path; `data/console` allowed when app start condition holds; not part of the base export order unless allowed) |

Loaded order in plain code: `assets.xml` then `audio_generated.xml` (vector order
`+0x118`; kind 1 queues them as kind 3; completion barrier waits all 0x48 vs 0x4c
then finalizer). The properties→templates step is the protected kind-0 target
(UNKNOWN), old note says properties, templates, assets, audio_generated. Total base
export records = 42,424 + 17,202 = **59,626** (plus 21 console records when console
content is allowed). The old 54 empty-list total is not re-derived; 34 empty
`Variations` (31 under `Object`) are confirmed.

### 5. Modules that read assets.xml (or its companions) with their own code

Read-only audit of the repository (2026-12-27). "Bypass" = parses game XML/raw text
itself instead of using the manager's single load, template/base copy, property
keys and default/list rules. All of these bypass `CAssetDataManager`'s loaded data
object; the gaps below are concrete missing engine rules.

| Module / file (lines) | What it reads | Concrete gaps / bypass |
|---|---|---|
| `rust/files/src/assets.rs` (13, 148-200, 244-283) | Raw tag scanner for every Rust XML consumer: `<Asset>` ranges, GUID from first `Standard/GUID`, `Template` and `BaseAssetGUID` only in first 400 chars (`HEAD=400`), tag bits | Own byte scanner (also exposed to Python via `lib.rs`); no nested `Group/FileName` file requests, no `ScenarioBaseAssetGUID`/`DeletedBaseAssetGUID`, no duplicate-GUID replacement/order check, no property/inheritance/default/list semantics; leading 400-char limit can miss tags. Used by all below |
| `rust/files/src/facts/mod.rs` (137-163), `facts/entry.rs` (78-168, 198-243) + `facts/rules_117.rs`/`rules_1800.rs`, `homes.rs`, `hosts.rs`, `links.rs` | Info panel facts/names/descriptions/goods/links: parses assets.xml entries, `templates.xml` (`Properties`), `properties.xml` (`DefaultValues` only, gathered globally at entry.rs:157-169), `texts_english.xml` | Own `Node` XML parser; inheritance = own `Values` → `BaseAssetGUID` chain → template `Properties` → all `DefaultValues` if owner property present; **no `DefaultContainerValues`**, **empty-text rule not followed** (`value` line 219 and `items` line 236 skip empty text, so an empty tag inherits instead of clearing text), no list default item from `DefaultContainerValues` (InheritedIndex only into already-built list), no Scenario/Deleted tags, no `Group/FileName`, no audio_generated |
| `rust/files/src/catalogue.rs` (28-42, 147-205, 257-271, 335-400, 403-469, 675-705) | Names/groups/icons/CFG→asset map/facing/plans/destroyed/struck/owner colour/lasts/falls/sequence IDs from assets.xml + templates.xml + properties.xml + texts_english.xml | Own scanner + `Node`; `inherit()` (180-205) copies only non-empty template/menu/icon/files + fall/destroyed/struck/lasts along `BaseAssetGUID`, not engine property inheritance; treats all empty text as absent; no `DefaultValues`/`DefaultContainerValues` generic application except field-specific helpers (`destroyed_1800`, `struck_117`, `plans`); drops groups by typed names `AutoCreateTemplates`/`Editor` (266-267); hard-coded export paths (28-42); no audio_generated, no Group FileName, no Scenario/Deleted, no duplicate replacement |
| `rust/files/src/people/assets.rs` (108-113, 176-234, 236-333, 335-350, 496-523) | Appearance/feedback states/movement/walking/night/clipping/sequence events from assets.xml, templates.xml, properties.xml, datasets.xml | Own raw `<Template>` splitting (236-247) and `Node` parse; `Said::of`/`first` picks first non-empty at any depth (empty tags fall through, no clearing); `chain` only BaseAssetGUID; only `Datasets::events` gathers `DefaultContainerValues` (498-502); no general defaults/lists/InheritedIndex, no Scenario/Deleted/Group FileName/audio_generated |
| `rust/files/src/regions.rs` (91-105, 107-151, 154-207, 255-274), `clock.rs` (23, 64-94, 170-175), `wind.rs` (35-45), `ships.rs` (12, 44-200), `destroyed_1800.rs` (34-99), `placed.rs` (13-16, 46+), `shakes_117.rs` (156+), `plans.rs` (86+), `facing.rs` (41-118), `people/reach.rs` (46+) | Field-specific snippets of assets.xml/templates.xml/properties.xml: regions/ambient/clock/weather, ship module rules, destruction delays/sounds, condition IDs, screen shakes, build plans, facing, feedback reach | Each has its own raw string/`Node` reader and hand-written fallback for its field(s): e.g. `regions.rs` splits raw `<Template>` blocks and defaults by first matching tag; `clock.rs` reads `DayNightFeature` default blocks itself; `ships.rs` reads `properties.xml` `DefaultContainerValues` and own `InheritedIndex` merging; `placed.rs`/`shakes_117.rs` scan raw text. No generic property store, templates inheritance, empty-tag rule, Scenario/Deleted, Group FileName or audio_generated |
| `rust/files/src/health_117.rs` (135-175), `mounts.rs` (157-188), `phases.rs` (157-190), `options_menu.rs` (114-150), `slots.rs` (12-33), `variants.rs` (61-80), `owner_color.rs` (55+) | Condition bits/health, turrets/ship mounts/stands, volcano phases/effects, settings menus, 1800 slot buildings, 117 variant flags, owner colour | Own `assets::entries`/`split`/`Node` parsers; field-specific inheritance only (e.g. health base lookup by own chain); no manager property/default/list rules; no group file includes or scenario/deleted; `options_menu` scans `<Asset>` blocks by `match_indices`; `phases` splits raw `<Asset>` strings |
| `rust/files/src/game.rs` (220-260), `people/assets.rs` callers (`find_owned`, `state`, etc.), `people/reach.rs` | Variant/slot/owner colour/phases/placed lookups via the modules above | No direct XML parse here; it exposes cached wrappers over the field-specific parsers above, so inherits their gaps |
| `rust/sound/src/index.rs` (1-298), `rules_117.rs` (185-314), `rules_1800.rs` (27-240) | Sound lists of objects (`SoundEmitter`), audio assets (`audio_generated.xml`: `Standard/GUID`, `Name`, `WwiseID`, `IsLooping`, 9 templates), banks, sequence/emitter config | Own `Index`/`Said`/`Lists` over `assets::entries`; inheritance BaseAssetGUID (first 400 chars) → template → properties.xml; **117 passes only `["defaultvalues"]` (rules_117.rs:295), not `DefaultContainerValues`**; list items only `Sound` or `InheritedIndex` (index.rs:84-92), no default-item fallback from `DefaultContainerValues` and out-of-range index → `Nothing`; audio_generated parsed with raw template split and `<WwiseStandard>` tag filter (no Group FileName/scenario/duplicate-GUID handling); 1800 uses both default blocks (rules_1800.rs:233) but same own parser |
| `rust/app/src/artillery.rs` (32-33, 117-181, 306, 343), `airship.rs` (289), `burn/troop.rs` (67) | Own `Assets` struct over `assets::entries`: 1800 `<TurretCfg`/`ProjectileAsset`/`ShotAngle`/`ProjectileSpeed`/`EmitProjectileTimeAfterStartAnimation`, 117 `<ProjectileGUID` and `<AttackBehaviorTorch` projectile fields | Own `Node` scan; `projectile()` walks only `BaseAssetGUID` chain (`entry.base`) for first non-empty `filename/shotangle/projectilespeed`; no template/defaults fallback at all for projectiles; no empty-tag/Scenario/Deleted/Group FileName |
| `rust/app/src/thrown.rs` (16, 59-69) | `properties.xml` raw `split_once("<DestructionDelayPerFloor>")` default for 1800 | Own raw split, ignores group structure, `DefaultContainerValues` vs `DefaultValues`, base/template overrides; no manager |
| `rust/app/src/naming/people.rs`, `desk/*` | Consume `anno_files::facts` (`Home`) or mention paths only | Not own parsers; they inherit `facts/*` gaps above |
| **Python legacy (app/)** `asset_entries.py` (1-145) | Entry ranges/GUID/template/base (UTF-16 ignored), used by browser and `asset_facts` | Calls Rust `files` scanner; same gaps as `rust/files/src/assets.rs`; pure-Python fallback same limits (400 chars, no includes/scenario/deleted) |
| `app/asset_facts.py` (54-289), `asset_facts_117.py`, `asset_facts_1800.py`, `asset_facts_shelf.py` | Facts/names/descriptions/goods/links from assets/templates/properties/texts | Own ET parse; BaseAssetGUID→template→`DefaultValues` only; filters empty text (`value` 85-88, `_item` 157-158), no `DefaultContainerValues`, no Scenario/Deleted/Group FileName/audio |
| `app/anno_asset_browser.py` (989-1096, 7751-7850, 11339-11412) | `_asset_guid_index_from_xml`: ET.iterparse of assets.xml for CFG identity map, icons, turrets, ships, stands; `_assets_xml_pass`: one shared pass building feedback/region/night/phase/day/owner/weather/variant tables; `_asset_movement_values`: movement defaults | Own ET/raw passes, duplicate of Rust `catalogue.rs`/field readers; `_asset_movement_values` resolves BaseAssetGUID→template→`DefaultValues` with depth 16, no empty tags/DefaultContainerValues/lists; no Scenario/Deleted/Group FileName; `_template_blocks` raw split; `_small_game_xml` caches whole properties/templates text |
| `app/emitter_index.py`, `sounds_117.py` (61-64, 125-230), `sounds_1800.py` (50-52, 90-190), `emitter_sounds.py` | Sound lists and audio assets from assets/templates/properties/audio_generated | Own ET; same as Rust sound: 117 `build_template_index` uses `DefaultValues` only (no `DefaultContainerValues`), items only Sound/InheritedIndex with no default-item fallback; audio_generated ET iterparse with raw template checks; no includes/scenario/duplicate |
| `app/owner_colour.py`, `daytime.py`, `weather_117.py`, `weather_1800.py`, `phase_effects_117.py`, `region_ambients.py`, `night_people.py`, `feedback_state_117.py`, `sequence_events.py`, `product_links.py`, `cfg_hosts.py`, `asset_icons.py`, `asset_search.py`, `archers_117.py`, `artillery_assets.py`, `ground_limits_117.py`, `ship_modules_117.py`, `ship_placement_117.py`, `ships_1800.py`, `audience_117.py`, `camera_shakes_117.py`, `variant_flags_117.py`, `prop_assets.py`, `cfg_text.py`, `sequence_names.py` | Field-specific raw regex/ET snippets from assets.xml/templates.xml/properties.xml/audio_generated.xml | Each bypasses the manager: hand-written regex/tag extraction and per-field BaseAssetGUID fallbacks; no generic empty-tag/default/list/InheritedIndex rules, no Scenario/Deleted/Group FileName; e.g. `ground_limits_117.py` regex-scans `SteepnessMaxHeightDiff` within `<Asset>` and walks `BaseAssetGUID`; `ship_modules_117.py` merges only its list tags with raw `InheritedIndex`; `daytime.py`/`weather_117.py` read `DefaultValues` by raw regex; `owner_colour.py` scans raw `ParticipantColors`. Many are reused by `anno_asset_browser.py`'s shared pass and are legacy Python to migrate with the Rust readers |

Existing `docs/shared/engine/hand-written-values.md` already flags rows for these modules
(`files/assets.rs` HEAD 13/PART 15, `files/regions.rs`, `files/people/assets.rs`,
`sound/index.rs`, `artillery.rs`, `burn/troop.rs`, `thrown.rs`, etc.) and
`docs/shared/fixes/animation-and-feedback.md:569,586,616` records the
`DefaultContainerValues`/`DefaultValues` layering as INFERRED beyond the shipped data
proof. No code was changed by this audit.

### 5b. What of it shows in our window (counted 2026-12-27 over the 42,424 records of the installed `assets.xml`)

2,755 records name a `.cfg`, themselves or through what they come from (template or base); 167 of them have a base.

| Rule of the game | Ours before | Records |
|---|---|---:|
| `Text/OasisId` stays that of the base when the asset says none (3.) | list: the makers' name instead (`Egyptian ModularShip Penteconter` for "Penteconter"); info panel: right | 111 |
| a value comes from the template when neither the asset nor a base says it | list: `BuildingCategoryName` not taken, so another group than in the building menu (137 `OrnamentalBuilding`, 30 `MilitaryWall`, 22 `PublicServiceBuilding`, ...) | 273 |
| the same | list: `IconFilename` | 2 |
| the same | list: `OasisId` | 11 |
| the same | files of the template not taken (looked at: `placeholder.cfg`, `empty_render_object_01.cfg`, `patrol.cfg`): stand-ins, left out on purpose | 247, 31 of them with an empty list of their own |
| an empty text tag empties what is inherited | `value` skips it | 2 (`AssociatedRegions` of two harbour slots), 0 at the other 14 paths checked |
| `Template` or `BaseAssetGUID` behind the first 400 characters | not found | 0: one of them is the first child in all records |
| scenario and deleted bases, an asset that comes twice | not read | 0 |
| default items of lists | not read | 0 at the seven lists checked, but `Maintenance/Maintenances` (`PerUnitLengths` 1), which the panel does not show |

`audio_generated.xml` and nested file lists have no names for the window; sounds have their own reader and were not counted.

### 6. Residual UNKNOWNs (protected targets and open points)

- Protected (`>= 0x1478ed000`) targets, not proven here: `0x14f0249a0` (lazy
  singleton getter target of `0x14330a850`; its lazy init/store to `[0x1472e6628]`
  is UNKNOWN), `0x14c8ccb10` (kind-0 target of `0x142a332d0`; whether it parses
  properties and queues templates kind 1 is old note/INFERRED only), `0x14c8c9150`
  (target of jump thunk `0x142a318b0` called at `0x1404621b6`), `0x149b33570`
  (call at `0x14330a92f` with data+0x6520 and manager+0x50), `0x1482b2be0`/
  `0x1482c1f70`/`0x1482b6c70`/`0x1482b6ee0`/`0x1482c22e0` (XML parser/node helpers
  called by plain readers), `0x14c8a98b0` (called from scenario/finalize paths),
  `0x14c603af0` (called with the lookup result of asset 2001270 in scenario/
  finalize paths), `0x148108050`/`0x14810aea0` (called by `0x142a95ce0` for the
  path-list insert), targets called by `0x14330a510` (`0x14f486590`, `0x1501cb660`,
  `0x14d31c4a0` and others that lie above the boundary), and the per-type callees
  inside property factory `0x1429c8720` / defaults registrar `0x1429d2ba0` that lie
  above the boundary.
- Who fills the manager+0x50 exclusion tree: constructor only allocates an empty
  32 B sentinel; `0x14330a900` hands it to protected `0x149b33570`; no plain writer
  found (UNKNOWN).
- Exact meanings/consumers of manager fields `+0x4c` and `+0x4e` beyond their app
  start initialisation and protected helper call; `+0x48` scenario/request argument
  semantics; `+0x10..+0x30` zeroed fields; `+0x60/+0x68` lock layout.
- Full list of the 1057 property classes, their XML schemas, defaults registrar
  entries and per-type virtual slot +0x20/+0x40 implementations (only the generic
  container, factory table, copy call and lookup were read; per-type readers remain
  for later passes).
- `DefaultContainerValues` exact layering over `DefaultValues`/template/base for
  every property type (only the generic tag dispatch and shipped data proof are
  known; see `animation-and-feedback.md` open line).
- Whether any developer-mode `data/base/config/game/asset/*.xml` files are ever
  present (NOT PRESENT in installed archives; mode path proven in code),
  and whether scenario layer files ship anywhere (`scenario/config/...` path proven
  in code; 0 scenario tags in shipped assets.xml; no shipped scenario files were
  found in `data/base/config/export/`).
- Old doc claims not re-proven in plain code: "files read in pieces and joined"
  (no join routine found; whole-buffer requests + nested `FileName` requests),
  old "0x142a30f40/0x142a31bc0/0x1429c5fa0/0x142a90300/0x14283d2a0" raw addresses
  (they land in other functions; the installed equivalents are listed above),
  and the exact `54` empty-list count (only 34 empty `Variations`, 31 under
  `Object`, were recounted).

## Text and audio language, and missing texts (job 50, 2026-12-27, installed exe + shipped files)

**Exe and boundary.** Installed `tools\Anno117.exe`, SHA-256
`4FCB96B3706A1126615B8BEC855A00610F8E66C89C4C323BEBAD2FB73B9D9F65`. Everything below is read
from plain code below `0x1478ed000` and from shipped `config.rda` files; bodies at or above
`0x1478ed000` were **not** inspected and are listed as UNKNOWN in section 8. All paths below
are under `data/base/config/` unless stated. One correction to the job lead: in `0x1427695d0`
the `TextLanguage` lea is at **`0x14276961c`** (`lea rbx,[0x145646f80]`), and `AudioLanguage`
at **`0x1427696b5`** (`lea rbx,[0x145646f70]`); `0x142769623` is the middle of that lea/immediate,
not an instruction. That function reads `PlatformBalancing/LanguagePerRegion` allow lists
(asset 8607; `LanguagePerRegion` 0x145646f90) and builds two 12-bit masks at `arg1` (text) and
`arg1+4` (audio) from semicolon-separated names mapped by `0x1427bd990`; it is not the player's
choice.

**Short answer.**
- `(a)` The choice is two `u16` language numbers in `CLanguageManager` (`base = [0x14746eca0] - 8`):
  **`+0x42` TextLanguage** and **`+0x44` AudioLanguage**, persisted by the manager's vtable slot
  22 (`0x142deb7e0`, vtable `0x1456e45d0`) under the keys **`"TextLanguage"`** and
  **`"AudioLanguage"`** (and a third `u16` `+0x40` under `"SelectedFirstPartyLanguage"`). If no
  stored value is valid, plain defaults are chosen: text = first permitted id `0..11`
  (`0x142dec880`; English `0` on a full install), audio = first id whose `AudioLanguageType`
  equals the id, whose `LanguagePack` is usable and whose archive `maindata/<AudioLanguage>.rda`
  exists (`0x142deca60`; English `0` on a full install). The script setter `SetFixedLanguage`
  (`0x14439d1c0`) writes **`+0x46`** and, when `<= 11`, overrides both choices everywhere.
- `(b)` The 12 languages are ids `0..11` in the order of the 12 names in table `0x145657830` =
  the 12 child names of asset 51206 `LanguageConfig/Languages`; text files are
  `data/base/config/gui/texts_<lowercase name>.xml` (all 12 ship; table in section 3).
- `(c)` A missing text is **not** blank: the getter `0x143005e80` looks in the chosen language's
  map, then in the fallback map at `CTextManager+0x80` (loaded from `texts_english.xml` by the
  protected loader — INFERRED, see section 4), and if that also lacks the id it creates, caches [WRONG/UNPROVEN, 2026-12-27 (job 72): the +0x80 map being texts_english.xml is NOT proven; plain code has no writer of q[CTextManager+0x80]; see new section "Job 72: the name the game shows when the chosen language has no text for it".]
  and returns the literal **`"{0:08X} missing."`** (wide string `0x1456f8ac0`) with the LineId
  in uppercase hex. All 12 shipped text files contain all 44,400 metadata LineIds; missing ones
  are `<Text />` (self-closing) entries, which the plain XML callback skips. **Confirmed 2026-12-29 (Job 159, ANNO117-07-EXECUTABLE.md):** the whole-file fallback to `texts_english.xml` is only in protected `0x14fd082d0` when the language file is absent (`0x14fd083c7`/`0x14fd083d8`), not per-text; the `+0x80` fallback map's filler remains UNKNOWN (job 72 stands).
- `(d)` `texts_metadata.xml` is a catalogue and variation table, not text: `CTextMetaData::LoadTexts`
  (`0x1436a4280`) builds maps of LineId/Name/FolderId/MasterId/VariationId in `CTextMetaData`
  (264 B at `CTextManager+0x88`), logs `"Couldn't find LineId {}."` for inconsistent records, and
  the getter uses its map at `+0x80` to resolve a `(LineId, VariationId selector)` pair to the
  concrete LineId before looking up text.
- `(e)` Audio language is key **`"AudioLanguage"`** -> `+0x44`; writer `0x142debd30` at
  `0x142debd66`; validator is protected `0x14d9dac00`; fallback picker `0x142deca60`; the sound
  engine (`0x142ffa600`) picks `+0x46` if `<= 11` else `+0x44`, reads that entry's `AudioLanguage`
  string and gives the folder to `rdse::CSoundEngine::Init` `0x1445a3070`. Of the 12 languages only
  English (`en_us`), German (`de_de`), French (`fr_fr`) and Simplified_Chinese (`zh_cn`) pass the
  `AudioLanguageType == id` test; the other eight speak English (their `AudioLanguage` is `en_us`).

### 1. CLanguageManager fields proven in plain code

`base = [0x14746eca0] - 8` (the global points at `base+8`, so plain code that holds
`[0x14746eca0]` reads `w[ptr+0x3a]`, `w[ptr+0x3c]`, `w[ptr+0x3e]` for `base+0x42`, `base+0x44`,
`base+0x46` — they are not separate fields):

| Field (base+) | Kind | Meaning / writer (PROVEN) |
|---|---|---|
| `+0x40` | u16 | `SelectedFirstPartyLanguage`; written only through slot 22 callback `0x142deb7e0` (and cleared/set in protected paths, UNKNOWN); plain readers: none besides `0x142deb7e0` |
| `+0x42` | u16 | `TextLanguage` id 0..11; writer `SetTextLanguage` `0x142deb920` at `0x142deb9be` (`66 89 73 42`); also repaired at `0x142f798d0` before the setter call |
| `+0x44` | u16 | `AudioLanguage` id 0..11; writer `SetAudioLanguage` `0x142debd30` at `0x142debd66` (`66 89 7b 44`); also repaired at `0x142f79902` |
| `+0x46` | u16 | fixed/first-choice language (`SetFixedLanguage`, script); writer `0x14439d1c0` at `0x14439d220` and `0x14439d2bd` (`66 89 77 46`); when `<= 11` it wins over `+0x42` and `+0x44` everywhere below |

`SetTextLanguage` `0x142deb920` (938 B): `0x142deb94a e8 c1 0b 00 00` calls validator
`0x142dec510`; `0x142deb951 je 0x142debc70` (rejects, leaves `+0x42` unchanged). Loads asset
**51206** via `[0x14746f648].vt3(0xc806)` (`0x142deb961 ba 06 c8 00 00`, `0x142deb966 ff 50 18`),
gets the LanguageConfig entry base with `0x14c5d58a0` (`0x142deb975`), reads the entry's **Locale**
string at `base + id*0x50 + 0x18` (entry offset `+0x08`; `0x142deb983 lea rcx,[rsi+rsi*4]`,
`0x142deb987 shl rcx,4`, `0x142deb98b add rcx,18h`, call `0x14d3984b0` at `0x142deb997`) and
passes it to `0x14d0dda50` when `q[q[0x14746f658]+0x38] != 0` (`0x142deb9af`). If the id differs
from `+0x42`, it writes `+0x42` at `0x142deb9be`, queues `TextLanguageChangedEvent` (`0x1456ed620`;
`0x142debac5 call 0x1403906a0` with `r8d=0x18`) and calls listeners through `0x1474ca208`
(`0x142debbba..0x142debc3a`, `call rax` at `0x142debc3a`). (The field read here is Locale, not
the audio name; `AudioLanguage` is read at `base + id*0x50 + 0x28` below.)

`SetAudioLanguage` `0x142debd30` (675 B): `0x142debd4f e8 0c 06 00 00` calls thunk
`0x142dec360` (`e9 9b e8 be 0a` -> protected `0x14d9dac00`); `0x142debd56 je` rejects;
`0x142debd60 je` skips if same id; `0x142debd66 66 89 7b 44 mov word ptr [rbx+44h],di` writes
`+0x44`; event `AudioLanguageChangedEvent` `0x1456ed600` at `0x142debe84`; listeners through
`0x1474ca228` at `0x142debf9a`.

### 2. (a) The keys, the store transfer, and the default when none

**Slot 22 callback `0x142deb7e0`** (308 B, vtable `0x1456e45d0 + 0xb0`, entry `0x1456e4680`).
It runs for request type `[r8+0x10] == 9` or `5` (`0x142deb7fc 83 f8 09`, `0x142deb801 83 f8 05`,
`0x142deb804 jne return`), arguments `rcx = CLanguageManager base`, `rdx = store`,
`r8 = request`. It transfers three `u16` fields through the store helper **`0x142e57650`** with
key descriptors `{u32 hash; char* name; u64 len}` and default argument `r9d = -1` (`u16 0xFFFF`):

| Field | Key string (data address) | Hash / length | Instruction bytes / call |
|---|---|---|---|
| `+0x40` | `"SelectedFirstPartyLanguage"` `0x1456ed9c8` | `0x58400754h` / `0x1A` | `0x142deb829 48 8d 05 98 21 90 02`; `0x142deb830 c7 45 c0 54 07 40 58`; `0x142deb840 mov qword [rbp-30h],1Ah`; `0x142deb857 call 0x142e57650` |
| `+0x42` | `"TextLanguage"` `0x145646f80` | `0xFA6EE59Ch` / `0x0C` | `0x142deb87e 48 8d 05 fb b6 85 02`; `0x142deb885 c7 45 c0 9c e5 6e fa`; `0x142deb89b mov qword [rbp-30h],0Ch`; `0x142deb8b5 call 0x142e57650` |
| `+0x44` | `"AudioLanguage"` `0x145646f70` | `0xDDF815CFh` / `0x0D` | `0x142deb8c8 48 8d 05 a1 b6 85 02`; `0x142deb8cf c7 45 c0 cf 15 f8 dd`; `0x142deb8e5 mov qword [rbp-30h],0Dh`; `0x142deb8ff call 0x142e57650` |

When `b[store+0x40] != 0` and the stored `SelectedFirstPartyLanguage` changed, the callback
returns at `0x142deb86a`/`0x142deb904` before touching `TextLanguage`/`AudioLanguage`
(`0x142deb85c cmp byte [rdi+40h],0`; `0x142deb866 cmp word [rbp+20h],ax`).

**Store helper `0x142e57650`** (673 B; key struct hash at +0, string at +8, len at +0x10).
It has two modes on `b[store+0x40]`: map lookup by hash `0x1404281e0` + predicate
`0x1403f9c40` + protected `0x14d9d2110` (when `!=0`), or insert/update by `0x140427d80` /
`0x1403f7790` / vector `+0x58` / counters `+0x70/+0x74/+0x78` (when `==0`). When the value is
still the default `0xFFFF`, it tries `0x142deb3a0` kinds `0,1,2` (`0x142e576e9`, `0x142e577b9`,
`0x142e578c2`): kind 0 = key `"value"` (`0x1454419d4`, hash `0x425ED3CA`, len 5, reads/writes
`u16`); kind 1 = key `"Language"` (`0x145652eb8`, hash `0x9A73DB9Bh`, len 8) through
`0x142deafe0`, which converts between the stored string and a language id through the 12-name
table `0x145657830` (`0x1427bd990`, call at `0x142deb0c2`); kind 2 = thunk `0x142deb260` ->
protected `0x14d9d2110`. If none gives a value, the out word stays **`0xFFFF`**
(`0x142e5780e w[arg3]=arg4` / `0x142deb4bb w[out]=arg4`).

**Which file holds the store.** Plain code proves the three key names and that they are read/
written through the slot-22 callback into a key-value store object (layout: byte `+0x40`, map
`+0x48`, vector `+0x58`, counters `+0x70..+0x78`, vector `+0x88/+0x90`). Plain code does **not**
name the file: the only related string is the wide **`"accountdata"`** at `0x14571b038`, whose
only code reference is protected `0x14ecc93d0` (`0x14ecc9412`, not inspected). So the exact
file name, extension and on-disk format (likely account data, as in the lead) are **UNKNOWN**
(protected wall). The keys themselves are PROVEN.

**What counts when there is none (PROVEN plain path).** `0xFFFF` fails the validators, so the
plain repair block in `0x142f79450` (called via `0x142eae3b0`, table `0x1456e57e8`, and from
protected `0x14d955570`) replaces both values and calls the setters:

- `0x142f798bb e8 50 2c e7 ff` calls `0x142dec510(base, w[base+0x42])`; if false
  (`0x142f798c2 jne` not taken) `0x142f798c7 e8 b4 2f e7 ff` calls **`0x142dec880`**, stores its
  result into `+0x42` at `0x142f798d0` (`66 44 89 66 42`) and calls `SetTextLanguage` at
  `0x142f798dc`.
- `0x142f798ed e8 6e 2a e7 ff` calls `0x142dec360` (protected audio validator); if false
  `0x142f798f9 e8 62 31 e7 ff` calls **`0x142deca60`**, stores result into `+0x44` at
  `0x142f79902`, and calls `SetAudioLanguage` at `0x142f7990e`.

**Text default picker `0x142dec880`** (465 B): loops id `0..11` (`0x142dec8b0 66 83 fb 0b`;
loop back `0x142deca1a`). If `w[base+0x46] <= 11` (`0x142dec8ba 41 0f b7 46 46`,
`0x142dec8bf 66 83 f8 0b`, `0x142dec8c3 77 0b`, `0x142dec8c5 66 3b d8 0f 94 c0`) only that id is
returned. Otherwise for each id it returns the first allowed by the platform / `LanguagePack`
test: `q[q[0x14746f658]+0x28].vt+0x38` (`0x142dec8e1 ff 50 38`, if true allowed), else
`0x1432f03d0()`, `q[q[0x14746f658]+0x40].vt+0x50` (`0x142dec960 ff 50 50`), LanguageConfig base
from `0x14c1708a0`/`0x142996240`, `LanguagePack` dword at `base+id*0x50+0x30` (entry `+0x20`;
`0x142dec9c0 8b 54 ca 30`), entitlement lookup `0x14effb000` via thunk `0x143302af0`
(`0x142dec9cf`) and `vt+0x60` (`0x142dec9eb 41 ff d0`); if allowed returns that id
(`0x142deca4c movzx eax,bx`), else after id 11 returns **0**.

**Audio default picker `0x142deca60`** (670 B): loops id `0..11` (`0x142deca94`; back
`0x142decc7d`/`0x142deccca`). If `w[base+0x46] <= 11` it returns `+0x46` when the loop reaches
it (`0x142decaa3/0x142decaa8`); otherwise for each id:
1. Load asset 51206 (`0x142decac8 ff 50 18`), `0x14c5d58a0`; **requires
   `w[LanguageConfig base + id*0x50 + 0x34] == id`** (`0x142decb15 66 39 74 ca 34`,
   `0x142decb1a jne skip`) — i.e. the entry's **`AudioLanguageType`** (entry `+0x24`) equals
   the id.
2. Platform / pack checks: `0x1432f03d0()`, `q[q[0x14746f658]+0x40].vt+0x50`, base from
   `0x142996240`/`0x14c1708a0` (`0x142decbb0`); inner loop `v7=0..11` looks for an entry whose
   `AudioLanguageType` equals the id (`0x142decbeb 66 41 3b 74 dc 34`, `0x142decbf1`), checks
   platform flag `q[q[0x14746f658]+0x28].vt+0x38` (`0x142decc05`), `LanguagePack` at
   `r12 + v7*0x50 + 0x30` (`0x142decc10 41 8b 54 dc 30` = entry `+0x20`), entitlement tree
   `[0x1432f03d0()+0x2200]` via `0x14effb000` (`0x142decc1d..`), and `vt+0x60` (`0x142decc6f
   ff 50 60`).
3. If `q[0x1472e6558]` says archives exist (`0x1403db860 > 0`, `0x142deccab..`), requires
   **`0x142dec610(langmgr, id)`** true (`0x142deccbb e8 50 f9 ff ff`, `0x142dec610` = archive
   existence check); first id passing all is returned; if none, returns **0** (`0x142deccd7
   movzx eax,bx`, `0x142deccfd ret`).

`0x142dec610` (609 B) builds the wide path `"maindata/{}{}.rda"` `0x1456ed590` with the
entry's **`AudioLanguage`** string at `base + id*0x50 + 0x28` (entry `+0x18`; `0x142dec69a 48 8b
4c d0 28`, `0x142dec6e5`, second `{}` = 0 at `0x142dec66e`) and tests it with
`0x1403deaa0(..., 0x8000000)` (`0x142dec7dd`).

**Permission predicate `0x142dec510`** (81 B): `0x142dec51a 66 83 ff 0b` (id `> 11` -> `al=0`,
`0x142dec520 xor al,al`); `0x142dec528 0f b7 41 46` reads `+0x46`; `0x142dec52c 66 83 f8 0b`;
`0x142dec530 77 0c` if `+0x46 <= 11` then `0x142dec532 66 3b f8 0f 94 c0 sete al` (only id
`== +0x46` is allowed). Otherwise platform check (`0x142dec54c ff 50 38`; true -> allowed),
`0x1432f03d0`, `q[q[0x14746f658]+0x40].vt+0x50`, LanguageConfig `LanguagePack` at
`base+id*0x50+0x30` (`0x142dec5ab 8b 54 c8 30`) and entitlement lookup `0x143302af0` ->
`0x14effb000` (`0x142dec5cf`). It performs **no archive/file check** for text.

**Platform locale default (plain helper, protected caller).** `GetFirstPartyDefaultLanguage`
`0x142decd00` (1499 B) gets the platform locale string via `q[q[0x14746f658]+0x38].vt+0x14`
(when null uses empty), loads asset 51206 (`0x142decfc7 ba 06 c8 00 00`, `0x142decfcf ff 50 18`,
`0x142decfda`/`0x142a02b90` -> `0x14c5d58a0`), loops id `0..11`, compares the entry **Locale**
at `base + id*0x50 + 0x18` (entry `+0x08`; `0x142ded019 48 8b 4c ca 18`) with the locale via
`0x1451e6f50` (`0x142ded048`; `-1` if none) and logs `"Found Language '{}' for Locale '{}'"`.
Its plain callers are only protected `0x14d9d43a0` (which also calls `0x142dec880` at
`0x14d9d44f3`, UNKNOWN how it sets a default), so how platform locale / `+0x40` feed a fresh
profile is protected UNKNOWN.

### 3. (b) The 12 languages: number, name, text file

**LanguageConfig asset 51206** (`data/base/config/export/assets.xml` lines 209449–209604;
`GUID 51206`, `Name LanguageConfig`, template `LanguageConfig`). `Languages` has 12 children in
this order. The field layout is proven by reader `0x142995c70` (873 B; tags `LocalizedName`
0x1456829a0, `Locale` 0x145682880, `OasisLanguage` 0x145682888, `AudioLanguage` 0x145646f70,
`LanguagePack` 0x1456704f8, `AudioLanguageType` 0x145682898, `AudioBinkTrackID` 0x1456828b0,
`AdditionalInteractionTime` 0x1456828c8, `SteamLanguageId` 0x1456828e8, `Ps5Locale` 0x1456828f8,
`EpicLocale` 0x145682908) and the base pointer returned by `0x14c5d58a0` has a 0x10-byte header
(entries start at `base+0x10`, 0x50 B each; confirmed by `0x142995e2d` writing `AudioLanguageType`
to entry `+0x24` = `base+id*0x50+0x34`, and by `0x142dec69a` reading `AudioLanguage` at
`base+id*0x50+0x28`). Entry offsets: `+0x00` LocalizedName (i64 text id), `+0x08` Locale (char*),
`+0x10` OasisLanguage (char*), `+0x18` AudioLanguage (char*), `+0x20` LanguagePack (u32),
`+0x24` AudioLanguageType (u16 id), `+0x28` AudioBinkTrackID, `+0x30` AdditionalInteractionTime,
`+0x38` SteamLanguageId, `+0x40` Ps5Locale, `+0x48` EpicLocale.

The 12 names are also literal strings in table **`0x145657830`** (12 qwords; function
`0x1427bdaa0` returns the name for id 0..11, `"invalid"` for `0xFFFF`, `"count"` for 12;
`0x1427bd990` maps a name string back to its index via collate compare `0x14045ec80`, with
`"[NONE]"`/`"invalid"` -> `0xFFFF`). The shipped text files in `config.rda` are
`data/base/config/gui/texts_<lowercase name>.xml`; every stem matches the lowercase of the
table/asset child name and none of the other LanguageConfig fields (OasisLanguage, SteamLanguageId,
Locale, AudioLanguage). The file name is formatted in protected `0x14fd082d0` with wide
`"data/base/config/gui/texts_%hs.xml"` (`0x14574ec80`) and wide
`"data/base/config/gui/texts_english.xml"` (`0x14574ecf0`); the lowercase conversion itself is
in that protected function (INFERRED; no lowercase names exist as literals).

`Text` columns: shipped `config.rda` files (size bytes); unique LineIds = 44,400 in every
file (44,530 `<Text>` records each: 130 LineIds repeat); "texts" = unique LineIds whose `<Text>`
is not self-closing (`<Text>...</Text>`); "lacks vs English" = of the 44,327 English texts,
how many are `<Text />` in that language (matches the job's 3,774–5,389 range). Metadata
(44,400 records) has the identical 44,400 LineId set as every language file.

| id | Name (table `0x145657830`; string addr) | text file under `data/base/config/gui/` (bytes) | texts (of 44,400) | lacks vs 44,327 English | `AudioLanguage` (entry +0x18) | `AudioLanguageType` (entry +0x24) | audio archive in `maindata/` |
|---:|---|---|---:|---:|---|---|---|
| 0 | English (`0x1454424d0`) | `texts_english.xml` (6,959,228) | 44,327 | 0 (73 own `<Text />`) | `en_us` | English (0, from `properties.xml` default) | `en_us0.rda` (554,058,531) |
| 1 | German (`0x1454424e8`) | `texts_german.xml` (7,181,365) | 40,553 | 3,774 | `de_de` | German (1, asset) | `de_de0.rda` (614,225,449) |
| 2 | Spanish (`0x1454424f0`) | `texts_spanish.xml` (6,913,723) | 38,940 | 5,387 | `en_us` | English (0, default) | none needed (speaks English) |
| 3 | French (`0x1454424c8`) | `texts_french.xml` (7,274,021) | 40,548 | 3,779 | `fr_fr` | French (3, asset) | `fr_fr0.rda` (590,044,029) |
| 4 | Italian (`0x145442558`) | `texts_italian.xml` (6,838,877) | 38,938 | 5,389 | `en_us` | English (0, default) | none needed |
| 5 | Japanese (`0x145442518`) | `texts_japanese.xml` (9,312,818) | 38,939 | 5,388 | `en_us` | English (0, default) | none needed |
| 6 | Korean (`0x145442510`) | `texts_korean.xml` (8,348,377) | 38,938 | 5,389 | `en_us` | English (0, default) | none needed |
| 7 | Polish (`0x1454424e0`) | `texts_polish.xml` (7,016,014) | 38,940 | 5,387 | `en_us` | English (0, default) | none needed |
| 8 | Brazilian (`0x145652e80`) | `texts_brazilian.xml` (6,866,795) | 38,938 | 5,389 | `en_us` | English (0, default) | none needed |
| 9 | Russian (`0x1454424d8`) | `texts_russian.xml` (8,666,944) | 38,939 | 5,388 | `ru_ru` | English (0, default) | no `ru_ru0.rda` shipped; skipped by `0x142deca60` |
| 10 | Simplified_Chinese (`0x145652e90`) | `texts_simplified_chinese.xml` (8,059,303) | 40,546 | 3,781 | `zh_cn` | Simplified_Chinese (10, template `templates.xml` line 16274) | `zh_cn0.rda` (564,247,679) |
| 11 | Traditional_Chinese (`0x145652f58`) | `texts_traditional_chinese.xml` (7,924,253) | 38,938 | 5,389 | `en_us` | English (0, default) | none needed |

Sources of the `AudioLanguageType` values: `properties.xml` `DefaultContainerValues` lines
4479–4483 set `LanguageConfig/Languages/AudioLanguageType = English` (id 0);
`templates.xml` Template `LanguageConfig` (around line 16271–16282) sets
`Simplified_Chinese/AudioLanguageType = Simplified_Chinese` (id 10); asset 51206 sets German (1)
and French (3) explicitly. Hence only ids 0, 1, 3, 10 satisfy `AudioLanguageType == id` in
`0x142deca60`.

### 4. (c) What is shown when the chosen file lacks a text

**How text gets into the maps (plain callbacks).** `CTextManager` (vtable `0x145707e80`, base [WRONG, 2026-12-27 (job 72): vtable base is 0x145707e78; 0x145707e80 is slot 1; slot 0 is destructor 0x143005920; init 0x143005a20 is slot 1; 0x143005ba0 slot 2; slot 11 (+0x58) thunk 0x143005cc0 -> protected 0x14e21a320.]
`[0x14746eca8]-8`): slot 0 `0x143005a20` registers callbacks, reads current text id as
`w[base+0x46] <= 11 ? +0x46 : +0x42` (`0x143005b4d..0x143005b53`), calls protected
`0x14e21c020` via thunk `0x143005ce0` (`e9 3b 63 21 0b`), calls `0x143007140` (creates
`CTextMetaData` 264 B at `CTextManager+0x88`, ctor `0x1430a20f0`, and runs metadata LoadTexts),
then calls protected `0x14e22a0b0` via thunk `0x143007300` (`e9 ab 2d 22 0b`) with
`w[manager+0x90]` (current text language id).
The plain XML callback for `texts_<lang>.xml` is **`0x1436a3b20`** (1689 B; called from
protected `0x14fddb490`): recognises `TextExport` (`0x14574ed40`) / `Texts` (`0x145640ff4`) /
`Text` (`0x14547f5f0`) / `LineId` (`0x14574ed4c`), converts the `<Text>` value from UTF-8
(`cp 65001`, call of `MultiByteToWideChar` `0x6b9d280` at `0x1436a3f86`) and inserts
LineId -> wide string into the target object's map at **`+0x20`** (`0x1436a401f lea rcx,[rdi+20h]`,
call `0x1436e4500` at `0x1436a4034`). If the converted length is `<= 0` (`0x1436a3f8f test eax,eax`,
`0x1436a3f91 0f 8e ed 00 00 00 jle 0x1436a4084`) it skips the insert — that is how every
self-closing `<Text />` and empty `<Text></Text>` becomes absent in the engine map. **Confirmed 2026-12-29 (Job 159):** callback reads `LineId` (compare `0x1436a3dc2`), child `Text` (`0x1436a3e42`), UTF-8→UTF-16 cp 65001, skips converted length `<= 0` (`0x1436a3f91`), inserts at `0x1436a401f`/`0x1436a4034`; duplicate LineId in one file: first wins (`0x1436e4500` returns the existing node at `0x1436e45d7`, value only moved on new key at `0x1436e4659`).
The protected text-file loader is `0x14fd082d0` (thunk `0x1436a37d0` `e9 fb 4a 66 0c`; its
only direct caller is `0x14e22a195` in protected `0x14e22a0b0`); it references both
`texts_%hs.xml` (`0x14fd0833a`) and `texts_english.xml` (`0x14fd083d0`). Body UNKNOWN. **Body read 2026-12-29 (Job 159):** formats `data/base/config/gui/texts_%hs.xml` from `0x145657830[langid]` (`0x14fd08342`), lowercases via `0x1403e2e30` (`0x14fd0834b`), checks VFS `0x1403deaa0` (`0x14fd083be`); if `langid > 11` (`0x14fd08322`) or absent, uses whole `data/base/config/gui/texts_english.xml` (`0x14fd083c7`/`0x14fd083d8`); stores path and calls `0x14fd08d60` → `0x1403ab250` with callback `0x1436a3b20`. This is the whole-file stand-in only; no per-text fallback.**

**The getter and fallback chain `0x143005e80`** (637 B, called directly from >200 UI functions;
arguments `rcx = CTextManager base`, `rdx = LineId/id`, `r8b = allowMissingMarker`, `r9w =
language id`):
1. `0x143005e99 movzx esi,r9w`; if `rdx == 0` returns 0 (`0x143005eaa je`).
2. Optional id override: looks `id` up in map at `[0x1432f03d0()] + 0x98` (`0x143005ecb call
   0x140b5d640`); if found replaces `id` by `q[node+0x18]` (`0x143005edd`).
3. Variation resolution: calls `0x1436a41c0(q[manager+0x88], &resolved, id, selector)`
   (`0x143005f0c`), selector = `0xa03677464479f8f7` if `0x14382e550()` is nonzero else
   `0x8010f99b4be4f3d2` (`0x143005ef6`/`0x143005f02`); if no entry and controller/input state
   `[rax+0x10]==1` retries with `0xa01c3be5ac2bd2c9` (`0x143005f2a..0x143005f42`); if still
   none uses `id` itself (`0x143005f52 cmove rbx,rdi`). These three selectors are exactly
   `VariationId` values in shipped `texts_metadata.xml` (see section 5).
4. Chosen-language lookup: hash table at `CTextManager+0x40` keyed by `u16(language id)`
   (`0x143005f56..0x143005f88`: buckets `[r14+0x58]`, mask `[r14+0x70]`, end `[r14+0x48]`,
   key `w[node+0x10]` at `0x143005f9f`). If found, takes `q[node+0x18]` = per-language text-map
   object and looks the resolved LineId up in its map at **`+0x20`** (`0x143005fcf lea rcx,[r11+20h]`,
   call `0x140b5d640` at `0x143005fdb`). If found, returns the wide string pointer
   (`0x143005fea lea rax,[r8+18h]`; `0x143005ff1 jne return`).
5. Fallback map: only if `u8(allowMissingMarker)` (`r15b`) is nonzero and
   `q[CTextManager+0x80] != 0` (`0x143006000 49 8b b6 80 00 00 00`, `0x14300600a je return 0`):
   `0x143006016 call 0x1436a39a0(rsi, resolvedId)` looks the resolved LineId up in
   `q[manager+0x80]+0x20` (map object at +0x20); if found returns that wide string
   (`0x14300601e test rax,rax`, `0x143006021 jne return`).
6. Made-up text: otherwise it formats the wide literal **`"{0:08X} missing."`** (`0x1456f8ac0`;
   `0x14300602b lea rax,[0x1456f8ac0]`; formatting call `0x1404fcc60` at `0x143006067` with the
   resolved LineId), **inserts it into the fallback map at `q[manager+0x80]+0x20`** (key =
   resolved LineId; `0x143006071 lea rcx,[rsi+20h]`, call `0x1436e4500` at `0x143006080`) and
   returns the stored string (`0x143006085..0x14300608d add rdi,18h`). If `allowMissingMarker`
   was 0 it returns null (`0x1430060ce xor eax,eax`).

**Is the fallback map English?** PROVEN: the getter falls back to `CTextManager+0x80` map at
`+0x20`; PROVEN data: protected loader `0x14fd082d0` holds `texts_english.xml` `0x14574ecf0`
(only use of that string in the exe) alongside `texts_%hs.xml` `0x14574ec80`, and the manager
has only these two lookups; INFERRED (strong): `CTextManager+0x80` is the map filled from [WRONG, 2026-12-27 (job 72): +0x80 being the English map is still unproven. Plain code has no writer of q[CTextManager+0x80] (field 0x80 --in 0x143005000 0x143007000 = 2 reads only: getter 0x143006000, destructor 0x143005961); the +0x80 object is 0x68 B with map at +0x20; its allocation/fill is in protected code (plain thunk 0x1430056d0 jmp 0x14e2181d0); no list of other languages exists.]
`texts_english.xml`, while `+0x40` holds per-language maps filled from `texts_%hs.xml`. Which
protected function fills `+0x80` and when is UNKNOWN. Consequences for the shipped data: for [confirmed 2026-12-27 (job 72): still UNKNOWN; the "returns the English text" consequences below are INFERRED only.]
the 3,774–5,389 ids where a language has `<Text />` but English has text, the game returns the
English text; for the 73 ids where English itself has `<Text />` (and any resolved variation id
missing in the fallback map too), the game shows the made-up **`<uppercase hex LineId> missing.`**
and caches it inside the fallback map (so the same string is returned next time). Nothing is
blank unless the caller passes `allowMissingMarker = 0`.

**Shipped missing counts (counted 2026-12-27):** every `texts_<lang>.xml` has 44,530 `<Text>`
records = 44,400 unique LineIds (130 repeated) = the 44,400 metadata LineIds; values are present
(non-self-closing) as in the table in section 3; e.g. German 40,553 present / 3,847 `<Text />`
(3,774 of them English-present), Brazilian 38,938 present / 5,462 `<Text />` (5,389
English-present). English itself has 73 `<Text />` (44,327 present). A few files have 2
single-space values (`<Text> </Text>`) which are non-empty and therefore inserted.

**Checked again 2026-12-27, 13:40 (optimization chat): "the second list is the English file" is NOT proven, and the code speaks
against it.** The file loader `0x14fd082d0` has one caller (`0x14e22a195` in `0x14e22a0b0`, through `0x1436a37d0`), and that
one hands it the entry of the asked language in the map at `CTextManager+0x40`, never `+0x80`. `texts_english.xml` is opened
only when the file of the language itself is not in the archives (`0x14fd083be call 0x1403deaa0`; `0x14fd083c5 jne`;
`0x14fd083cd lea rdx,[0x14574ecf0]`): PROVEN, and it is a stand-in for a whole file, not for one text. The name is made of the
table 0x145657830 (`0x14fd0832c`) and turned to small letters by `0x1403e2e30` (`0x14fd0834b`). What makes and fills `+0x80`:
UNKNOWN (one more caller of `0x143007300` lies in scrambled code, `0x14e21a335`, not read). `+0x94` is no language but a test of [confirmed/corrected 2026-12-27 (job 72): callers of 0x143007300 = plain 0x143005a20, 0x143005df0, 0x1430078d0 and protected call sites 0x14e21a334 in 0x14e218423, 0x14e21c093 in 0x14e21c020; +0x94 toggle 0x143005df0 confirmed; getter fallback path raw confirmed; no plain writer of q[+0x80].]
translations (0 to 3, `0x1430074b0`; 3 puts "-" for each letter outside of braces). So for a text that a language lacks the viewer
shows the English one as its own choice, and counts it (`rust/files/src/language_117.rs`).

### 5. (d) What `texts_metadata.xml` is for

- **File and loader.** `data/base/config/gui/texts_metadata.xml` (wide path `0x14574ec30`,
  length 0x27; shipped 7,898,151 B in `config.rda`). Read by **`0x1436a4280`**
  (`rdgs::CTextMetaData::LoadTexts`, name `0x14574ec10`, 1097 B; call at `0x1430071ea` in
  `0x143007140`; also file-watch callback `0x1436a4270`). It clears four maps of `CTextMetaData`
  at `+0x00`, `+0x40`, `+0x80`, `+0xc0` (`0x1436a42b5/42be/42ca/42d6`) and parses the XML
  (`0x1403ab250`; `0x1436a42f5 lea rdx,[0x14574ec30]`).
- **Object layout** (`CTextMetaData`, ctor `0x1430a20f0`, 0x108=264 B, stored at
  `CTextManager+0x88`): four hash maps at `+0x00` (map init `0x14dc93500`), `+0x40` (map init
  `0x1430c8950`), `+0x80` (manual init `0x1430a213b..0x1430a21c6`), `+0xc0` (map init
  `0x1407779f0`), plus dword `+0x100 = -1`. Each map has 16-byte buckets, mask at map+0x30, count
  at map+0x10, end sentinel at map+0x08; lookup helper `0x140b5d640`, insert helpers
  `0x1436e4500`/`0x1436e4780`/`0x1436ebcb0`/`0x1431b2db0`/`0x142687db0`.
- **Plain per-entry callback `0x1436a46d0`** (2562 B; called from protected `0x14fddaaf0` at
  `0x14fddab2f`) reads the tags **`LineId`** (`0x14574ed4c`), **`Name`** (`0x14543f9a8`, lea at
  `0x1436a48d3`), **`FolderId`** (`0x14574ecc8`), **`MasterId`** (`0x14574ecd8`),
  **`VariationId`** (`0x14574ebd0`) under `TextExport/Texts/Text` and fills:
  - `+0x40`: key qword LineId -> wide `Name` (`0x1436a4d70 call 0x1436e4780`; 56 B node, key
    `+0x10`, wstring `+0x18`);
  - `+0x80`: 16-byte key -> qword resolved LineId (`0x1436a4ee2 call 0x1436ebcb0`, value stored
    at `node+0x20` at `0x1436a4eea`), used by the getter for variation selection;
  - `+0xc0`: key -> qword with count at value+0x18 (`0x1436a4ec0 call 0x1431b2db0`, increment at
    `0x1436a4ec8`);
  - `+0x00`: key -> vector at value+0x18 (`0x1436a4f12 call 0x142687db0`, append at
    `0x1436a4f28 call 0x1403f38e0`).
- **Variation resolution (used by the text getter).** `0x1436a41c0(metadata, &out, id, selector)`
  hashes the 16-byte key `(id, selector)` (`0x1436ebbb0`, FNV-1a/0x9e3779b9 mix), finds the node
  at map `+0x80` (`buckets [arg1+0x98]`, mask `[arg1+0xb0]`, end `[arg1+0x88]`), compares
  `q[node+0x10]==arg3` and `q[node+0x18]==arg4` (`0x1436a4224`/`0x1436a422a`), and returns
  `q[node+0x20]` (`0x1436a4249`), else 0. The three selector constants used in
  `0x143005e80`/`0x140b906f0` (`0xa03677464479f8f7` = `-6902198235218446089`, 650 occurrences;
  `0x8010f99b4be4f3d2` = `-9218593991838862382`, 1378; `0xa01c3be5ac2bd2c9` =
  `-6909581870671080759`, 42) are `VariationId` values in shipped `texts_metadata.xml`. So
  metadata lets a Master/variation reference pick the concrete LineId whose text is shown.
- **Consistency log.** After parsing, `0x1436a4280` walks the nodes of map `+0x80` (`q[arg1+0x88]`
  sentinel), takes `q[node+0x10]` and probes map `+0x40` (buckets `+0x58`, mask `+0x70`, end
  `+0x48`; FNV-1a of the qword); if missing, it logs wide **`"Couldn't find LineId {}.\n"`**
  (`0x14574ebe0`, lea at `0x1436a457c`, length 0x19 at `0x1436a4587`, logger call
  `0x1403d5d50` with level `edx=0x0C` at `0x1436a45af/0x1436a45b7`). That is a metadata
  self-consistency check; it runs before the language text file is loaded (order in
  `0x143005a20`: `0x143007140` metadata, then `0x143007300` text).
- **Shipped content and role.** 44,400 `<Text>` records, 44,400 unique LineIds (0 duplicates),
  44,400 Folders, 44,325 `<Name>` values (75 are `<Name />`), 2,189 with `MasterId` and
  `VariationId` (always paired); the LineId set equals the 44,400 unique LineIds in every one
  of the 12 `texts_<lang>.xml` files. It is not a fallback text source: it supplies names,
  folders, master/variation links and the variation lookup used before text lookup, plus the
  missing-LineId log.

Also note `0x1436a3520` (682 B, called from `0x142c81690` at `0x142c81a82`) and `0x1436a5be0` (1780 B) are
text-formatting helpers (the latter covers tags 0x39B..0x3A9: bold/italic/colour `<font
color='0xFF...'>`/`</font>` etc.; strings `0x14574eb88`/`0x14574eba8`), not language loading.

### 6. (e) The AUDIO language

- **Key and field.** Key **`"AudioLanguage"`** (`0x145646f70`, hash `0xDDF815CF`, len 0x0D) via
  slot 22 `0x142deb7e0` -> `CLanguageManager+0x44` (same store transfer as section 2). Writer
  `SetAudioLanguage` `0x142debd30` at `0x142debd66 66 89 7b 44`; event
  `AudioLanguageChangedEvent` `0x1456ed600`; listeners `0x1474ca228`. `+0x46` (`SetFixedLanguage`)
  comes first wherever the audio id is read or validated.
- **Validator.** `0x142debd4f` calls thunk `0x142dec360` -> protected **`0x14d9dac00`** (invalid
  -> reject, `0x142debd56 je 0x142debfc0`). The body is protected UNKNOWN; its callers are
  `0x142f798ed` (repair), `0x142e2c5d7` (options list "unavailable" marker), script
  `SetAudioLanguage` `0x14439d0d6` and protected code; `0x14d9dac00` calls `0x142dec610` at
  `0x14d9dada1` (archive check, per tool call list).
- **Default when none.** `0x142deca60` (section 2): fixed `+0x46` if `<= 11`; else first
  id `0..11` with `AudioLanguageType == id` (`0x142decb15`), platform/`LanguagePack` usable,
  and `maindata/<AudioLanguage>.rda` existing (`0x142dec610`; `0x142dec69a` reads the
  `AudioLanguage` string at entry `+0x18` = `base+id*0x50+0x28`, path format `maindata/{}{}.rda`
  `0x1456ed590`, check `0x1403deaa0(...,0x8000000)` at `0x142dec7dd`). If none passes returns 0.
  On the shipped install with all packs available the default is id **0 English** (`en_us0.rda`
  present). French id 3 (`fr_fr0.rda`), German id 1 (`de_de0.rda`) and Simplified_Chinese id 10
  (`zh_cn0.rda`) are the only other possible picks; Russian id 9 fails both the
  `AudioLanguageType == id` test (its type defaults to English 0) and has no `ru_ru0.rda`.
  `0x142f79450` repairs an invalid `+0x44` with this picker (section 2).
- **How it reaches speech and files.** `rdse::CSoundEngine` init `0x142ffa600`: loads asset 51206
  (`0x142ffa650 edx=0xc806`), gets entry base via `0x14c5d58a0` (`0x142ffa664`); at
  `0x142ffa675 0f b7 4b 46` reads `w[base+0x46]`, `0x142ffa679 66 83 f9 0b` compares `<= 11`,
  `0x142ffa67f 0f b7 4b 44` reads `w[base+0x44]` if not; computes `base + 0x28 + id*0x50`
  (`0x142ffa68f 48 83 c2 28`, `0x142ffa693 48 03 d1`), copies the narrow `AudioLanguage`
  string with `0x140b5d160` (`0x142ffa69b`), loads asset 9899005 and calls
  `rdse::CSoundEngine::Init` `0x1445a3070` at `0x142ffa6fd`. That string becomes the sound bank
  and speech-media language folder (`data/sound/GeneratedSoundBanks/Windows/<lang>/` and
  `Media/<lang>/`, job 129 in `docs/shared/fixes/sound.md`); a missing `.bnk`/`.wem` is logged/
  silent with no English fallback. Therefore people speak the chosen audio language only for
  ids 0/1/3/10 (`en_us`/`de_de`/`fr_fr`/`zh_cn`); ids 2,4,5,6,7,8,11 speak `en_us` because their
  `AudioLanguage` field is `en_us`; id 9 would name `ru_ru` but cannot be selected by
  `0x142deca60` and its folder/archive do not ship.
- **Options list.** `0x142e2b240` builds the "Text Language:" / "Audio Language:" combo boxes
  (`0x142e2c4b6` permission test `0x142dec510`, `0x142e2c5d7` protected audio validator,
  `0x1427bdaa0` names, `" (unavailable)"` `0x1456efcd8`); selection calls `0x142e22250` for text
  (it reads the manager's available-language vector via protected `0x14d9d7db0`, finds the
  current index via `0x142e22190` and calls `0x142deb920` at `0x142e22316`) and protected
  `0x14dadf850` for audio.
- **`+0x46` fixed language writer (was unknown).** `0x14439d1c0` (374 B, script binding built by
  `0x14439c1c0` at `0x14439ccbd` as `"SetFixedLanguage"` `0x1457bd538`): at `0x14439d220 66 89
  77 46 mov word ptr [rdi+46h],si` and again at `0x14439d2bd 66 89 77 46`; if the id is `<= 11`
  it also calls `SetTextLanguage` (`0x14439d230`/`0x14439d2cd`) and `SetAudioLanguage`
  (`0x14439d23b`/`0x14439d2e7`). No plain caller other than the script registration was found;
  no plain code initialises `+0x46` (constructor is protected); when `+0x46 <= 11` it is checked
  first in `0x142dec510`/`0x142dec880`/`0x142deca60`/`0x142e22250`/`0x143005a20`/`0x142ffa600`.
  Two plain debug entries `0x1410063b0`/`0x1410063f0` (in tables `0x1454f7458`/`0x1454f7450`)
  force text *and* audio to 0 or 1 with no check; role INFERRED (debug/cheat), not normal play.

### 7. Viewer status and gaps (counted in the tree 2026-12-27)

- `rust/files/src/catalogue.rs` lines 34 and 40 still hardcode
  `texts_english.xml` (`data/config/gui` for 1800, `data/base/config/gui` for 117); the
  whole catalogue, `facts/entry.rs` (`texts_english.xml` parser) and `options_menu.rs` (menu
  scan) therefore always read English, regardless of the language chosen in the game or stored
  in `CLanguageManager`. This matches the job's observation.
- To match the engine, the text source must: (1) read `TextLanguage` from the manager/option or
  the stored key (`TextLanguage` -> `+0x42`, default first permitted id; `+0x46` fixed if
  `<= 11`); (2) map id through the 12-name table / LanguageConfig asset 51206 and load
  `data/base/config/gui/texts_<lowercase name>.xml` (all 12 ship in `config.rda`; e.g. German
  `texts_german.xml`, Simplified_Chinese `texts_simplified_chinese.xml`); (3) treat
  `<Text />`/empty as absent, fall back to English, and if English also lacks the id show the
  made-up uppercase hex + `" missing."` (or nothing if the caller disables the marker);
  (4) follow variation resolution via `texts_metadata.xml` (`MasterId`/`VariationId` +
  `0x1436a41c0`) if Master/variation ids are encountered; (5) for sound, replace the typed
  `LANGUAGE = "en_us"` in `rust/sound/src/rules_117.rs` line 36 with the chosen audio id mapped
  through asset 51206 `AudioLanguage` (ids 0 en_us, 1 de_de, 3 fr_fr, 10 zh_cn; 8 others
  en_us), using `0x142deca60`'s rule.
- What has no plain-code answer for the viewer: the persistent file behind the keys (protected
  `"accountdata"`), and the exact way protected `0x14fd082d0` builds filenames/lowercases names
  and fills `CTextManager+0x80`. None of these was worked around with guessed values.
  **WRONG, 2026-12-27 (job 66): the persistent file is `accountdata.a8s` under
  `<Documents>\Anno 117 - Pax Romana\accounts\<account-guid>\` — its folder and `.a8s` suffix are
  built in plain code (`0x143214560`/`0x143214830`/`0x143113d00`) and the disk file carries the
  three keys; protected `0x14ecc93d0` only joins `"accountdata"` + `".a8s"`. The a8s format and
  stored numeric values remain UNKNOWN; see 7a below.**

### 7a. The file of the player's language choice — `accountdata.a8s` (job 66, 2026-12-27, installed exe + file read)

- **Holder and caller path (PROVEN today):** `0x142deb7e0` has **0 direct calls**; it is vtable
  slot 22 (`+0xb0`) of **`CLanguageManager`** vtable `0x1456e45d0` (class string `0x1457bd430`,
  source `LanguageManager.cpp` `0x1456ed680`), ctor `0x142deb700` (slot 0, thunk `0x142ea8d70`
  with `arg1-8`) clears global `[0x14746eca0]` at `0x142deb72d`; `base = [0x14746eca0] - 8`. The
  vtable is written only in protected `0x14d9d43a0` (`0x14d9d44bc`) which also stores the global
  (`0x14d9d442d`) -> UNKNOWN (WRONG, 2026-12-27: `0x14d9d43a0` is the constructor and plain code, read in
  the last bullet of this section). Slot 22 runs for request type 5 or 9 (`0x142deb7fc/0x142deb801`),
  `rcx`=base, `rdx`=a key-value **store** object, `r8`=request; transfers three `u16` fields
  through store helper `0x142e57650` with default `r9d=0xFFFFFFFF` (`u16 0xFFFF`):
  `+0x40` `"SelectedFirstPartyLanguage"` `0x1456ed9c8` hash `0x58400754` len `0x1A`
  (`0x142deb830/40`, call `0x142deb857`); `+0x42` `"TextLanguage"` `0x145646f80` hash
  `0xFA6EE59C` len `0x0C` (`0x142deb885/9b`, call `0x142deb8b5`); `+0x44` `"AudioLanguage"`
  `0x145646f70` hash `0xDDF815CF` len `0x0D` (`0x142deb8cf/e5`, call `0x142deb8ff`). Store byte
  `+0x40` selects read vs write (`0x142deb85c`, `0x142e57679`); when `0xFFFF`, helper
  `0x142e57650` tries `0x142deb3a0` kinds: `"value"` `0x1454419d4` hash `0x425ED3CA` len 5
  (`0x142e5771e/25`), `"Language"` `0x145652eb8` hash `0x9A73DB9B` via `0x142deafe0`
  (`0x142deb3eb`, `0x142deb04d/05a`, name->id through table `0x145657830` at `0x142deb0c2`),
  protected kind 2 via `0x142deb260`; else stays `0xFFFF` (`0x142e5780e`).
- **The store's file: `accountdata.a8s`.** Exe strings: wide `"accountdata"` `0x14571b038`, its
  only code use is protected `0x14ecc93d0` (`0x14ecc940f`); `".a8s"` `0x1456ec168` in the same
  protected function (`0x14ecc9527`) -> bodies UNKNOWN (2026-12-27: `0x14ecc93d0` is plain code too;
  confirmed there `0x14ecc9409 41 B8 0B 00 00 00 mov r8d,0Bh`, `0x14ecc940f 48 8D 15 22 1C A5 F6 lea
  rdx,[0x14571b038]`). Plain folder/path builders: **`0x143214560`**
  copies `"Anno 117 - Pax Romana"` `0x1456f7e98` len 21 (`0x1432145a5 48 8D 15 EC 38 4E 02 lea
  rdx,[0x1456f7e98]`; call `0x140391720` at `0x1432145b0`), takes the base path string from
  `q[0x14746ede0] - 8 + 0x40` (`0x1432145b6..0x1432145d0`), calls **`0x143214830`** at
  `0x1432145ee`; `0x143214830` adds `"accounts"` `0x14571b020` len 8 (`0x1432148af`) and joins
  with `0x148213a60` (`0x1432148c1/d1`). **`0x143113d00`** appends `".a8s"` `0x1456ec168` len 4
  (`0x143113df7 48 8D 15 6A 83 5D 02 lea rdx,[0x1456ec168]`; call `0x140391720` at `0x143113e02`),
  calls `0x143214560` at `0x143113ef2`, joins filename at `0x143113f03`; its caller `0x1442beed0`
  is a `CSavegameManager` weak-ref wrapper. Full path: **`<Documents>\Anno 117 - Pax Romana\accounts\
  <account-guid>\accountdata.a8s`**. (Separate build literal `"Anno 117 - Pax Romana"` `0x1456eebe0`
  in `0x142e11330` is a product-info struct; registry
  `HKLM\SOFTWARE\WOW6432Node\Ubisoft\Anno 117 - Pax Romana\Language` `0x1456c34e0` is read only by
  protected `0x14d0e4150`; `config\engine.ini` has no language key.)
- **File on this PC (read-only, 2026-12-27):** exists at
  `C:\Users\vadim\OneDrive\Documents\Anno 117 - Pax Romana\accounts\1e7f9888-89fe-47f5-ab3b-b30d42221cd3\accountdata.a8s`
  (305,800 bytes, mtime 2026-12-26 11:08:22, SHA-256 prefix `A0D6C49E0FB584B9...`). ASCII keys
  present: `"LanguageManager"` at 304588, `"SelectedFirstPartyLanguage"` 304760, `"AudioLanguage"`
  304940, `"TextLanguage"` 305276 (no UTF-16 copies). The stored numeric values and the a8s
  container format are **UNKNOWN** (not decoded here); no secrets inspected. **Answered 2026-12-27:
  the last bullet of this section.**
- **(b) Entry names, numbers:** `"TextLanguage"` -> `CLanguageManager+0x42`; writer
  `SetTextLanguage` `0x142deb920` (`0x142deb94a` validator `0x142dec510`, asset 51206 `0x142deb961`,
  store `0x142deb9be 66 89 73 42`, event `0x1456ed620`). `"AudioLanguage"` -> `+0x44`; writer
  `SetAudioLanguage` `0x142debd30` (`0x142debd4f` thunk `0x142dec360` -> protected `0x14d9dac00`,
  store `0x142debd66 66 89 7B 44`, event `0x1456ed600`). Number = language id `0..11` in the
  order of the 12 names of asset 51206 `LanguageConfig/Languages` / table `0x145657830`
  (**WRONG for the file, 2026-12-27: this is the number in memory, `+0x42` and `+0x44`. The file
  holds another number for each language, by the list `0x145657808`: the last bullet of this
  section**):
  0 English, 1 German, 2 Spanish, 3 French, 4 Italian, 5 Japanese, 6 Korean, 7 Polish,
  8 Brazilian, 9 Russian, 10 Simplified_Chinese, 11 Traditional_Chinese (text file
  `data/base/config/gui/texts_<lowercase name>.xml`). `+0x46` fixed language (script
  `SetFixedLanguage`) wins over both when `<= 11` (`0x142dec528`, `0x142dec8ba`, `0x142deca9a`).
  For **speech** the picker `0x142deca60` additionally requires `AudioLanguageType == id`
  (`0x142decb15 66 39 74 CA 34`), platform/entitlement (`0x142decc6f`), and archive
  `maindata/{}{}.rda` built by `0x142dec610` from the entry's `AudioLanguage` string
  (`0x142dec69a`, `0x142dec6de` `0x1456ed590`, file test `0x142dec7dd`) — only ids 0, 1, 3, 10
  pass `AudioLanguageType == id`; the other 8 speak English (`en_us`).
- **(c) Missing or not installed:** absent/unreadable key yields `0xFFFF` and fails validators.
  Repair block in `0x142f79450` (caller `0x142eae3b4`, and protected `0x14d95558b`):
  `0x142f798bb call 0x142dec510`; if false `0x142f798c7 call 0x142dec880` (text picker), store
  `+0x42` at `0x142f798d0`, `0x142f798dc call 0x142deb920`; audio: `0x142f798ed call
  0x142dec360` (protected validator), if false `0x142f798f9 call 0x142deca60`, store `+0x44` at
  `0x142f79902`, `0x142f7990e call 0x142debd30`. Text validator `0x142dec510`: id > 11 false
  (`0x142dec51a`); `+0x46 <= 11` only `id == +0x46` (`0x142dec528/532`); else platform
  `vt+0x38` (`0x142dec54c`), `vt+0x50` (`0x142dec593`), `LanguagePack` at `base+id*0x50+0x30`,
  entitlement `0x142dec5c8` -> no file/archive check. Text picker `0x142dec880` loops 0..11
  (`0x142dec8b0`, back `0x142deca16`), honours `+0x46` (`0x142dec8ba/bf`), else returns the
  **first permitted** id (full install English 0; not hard-coded English), else 0
  (`0x142deca20`). Speech picker: first id passing `AudioLanguageType == id` + entitlement +
  `maindata/<AudioLanguage>.rda` exists, else 0 (`0x142deccd7`); e.g. Russian id 9 is skipped
  (no `ru_ru0.rda`). Protected: `0x14ecc93d0` (joins `accountdata`+`.a8s`), `0x14d9d43a0`
  (vtable/global install), `0x14d0e4150` (registry), `0x14d9dac00`, `0x14d9d2110`, `0x14effb000`,
  `0x14d955570` -> UNKNOWN (**WRONG, 2026-12-27, for `0x14ecc93d0`, `0x14d9d43a0` and
  `0x14d9d2110`: they lie above `0x1478ed000` but are plain code, which `anno_research 117 code`
  reads; the other four were not looked at.** The repair block, the validator `0x142dec510` and the
  picker `0x142dec880` of this bullet: confirmed 2026-12-27 by the optimizations chat). Lead: job 50 section below confirmed today (keys, hashes, fields,
  pickers, writer bytes); its "backing file UNKNOWN" is now filled as above (format still
  UNKNOWN).
- **Format, stored numbers and the whole rule (PROVEN 2026-12-27 by the optimizations chat: the exe
  with `anno_research 117 code` and `short`, the file with our tag file reader, read only).**
  - *Container.* `accountdata.a8s` is a plain tag file (FileDB) of the marked layout: its last
    eight bytes are `08 00 00 00 fd ff ff ff`, before them the offsets of the two name tables
    (on this PC 304456 and 305504; 77 names, 5,420 nodes). `rust/files/src/filedb.rs` reads it as
    it is. The three keys are TAGS below `GameManager/LanguageManager`, each with one attribute
    `id` of two bytes; the file has the tag `TextLanguage` once. On this PC all three are
    `00 00`.
  - *The number in the file is not the language id.* The store helper `0x142e57650`, when it
    reads (`b[store+0x40] != 0`), looks the key up (`0x1404281e0`), goes into its tag
    (`0x1403f9c40`) and calls **`0x14d9d2110`** (plain): `0x14d9d2129 4C 8D 35 D8 56 C8 F7 lea
    r14,[0x145657808]`, a list of twelve `u16`: `0, 5, 4, 1, 12, 9, 10, 2, 13, 3, 7, 8`. It reads
    the attribute `"id"` (`0x145441c30`, hash `0x37386AE0`, length 2; `0x14d9d2150`, call
    `0x1403f7a20` at `0x14d9d2195`); a negative number gives `0xFFFF` (`0x14d9d21a5 78 22 js`);
    else the loop `0x14d9d21b0 66 41 39 14 46 cmp [r14+rax*2],dx` .. `0x14d9d21b9 83 F8 0C cmp
    eax,0Ch` finds the PLACE of the number in the list, and that place (0 to 11) is the language
    id (`0x14d9d21c6`); a number that the list does not have gives the default that was handed
    in (`0x14d9d21be`), here `0xFFFF`. When it writes (`0x14d9d21ce`) it stores
    `w[0x145657808 + 2*id]` for an id up to 11 (`0x14d9d21e0 41 0F B7 04 46`), else `0xFFFF`.
    So German (id 1) stands in the file as 5, Italian (id 4) as 12. Only English is 0 in both,
    which is why this PC's file fits either reading.
  - *Where the language comes from.* The constructor **`0x14d9d43a0`** (plain) sets
    `q[+0x40] = -1` (`0x14d9d44d1`), asks `0x142decd00` at `0x14d9d44d9` (its own log text names
    it `rdgs::CLanguageManager::GetFirstPartyDefaultLanguage`, `0x1456ed888`: the platform object
    `[[0x14746f658]+0x38]` gives a locale at `0x142decd42`, asset 51206 is fetched at
    `0x142decfcf`, and `0x1451e6f50` gives the id at `0x142ded048`; the body of that last one was
    not read), checks the answer with `0x142dec510` (`0x14d9d44e7`), else takes `0x142dec880`
    (`0x14d9d44f3`), and stores that one id three times: `+0x40`, `+0x42`, `+0x44`
    (`0x14d9d44fb`, `0x14d9d44ff`, `0x14d9d4503`). So `+0x40` `SelectedFirstPartyLanguage` is the
    language of the platform, and text and speech begin as it.
  - *When the file counts.* Slot 22 `0x142deb7e0`, reading: it reads the file's
    `SelectedFirstPartyLanguage` into a local that begins as `w[+0x40]` (`0x142deb812`, call
    `0x142deb857`) and returns at `0x142deb86a` when the two differ, before `TextLanguage` and
    `AudioLanguage` are read (the paragraph above the store helper in the job 50 part says the
    same: confirmed 2026-12-27). So what the player picked counts only while the platform has
    the language that it had when the file was written; after a change of the platform's
    language the game shows that one and saves all three anew.
  - *In the viewer:* `rust/files/src/account_117.rs` (names, list and attribute read from the
    exe at these instructions; `Languages::in_account`). It takes `TextLanguage` as the game
    saved it last, from the account file that was written last. Not known outside the running
    game, and said so there: which account is signed in (`0x1432145b6`) and the platform's
    language now.

### 8. Residual UNKNOWNs (protected walls, addresses >= 0x1478ed000; none inspected)

- The backing file/format of the key-value store that carries `"SelectedFirstPartyLanguage"`,
  `"TextLanguage"`, `"AudioLanguage"`: wide **`"accountdata"`** `0x14571b038` is used only in
  `0x14ecc93d0` (`0x14ecc9412`), body UNKNOWN; likely account data (INFERRED from the lead) but
  not proven; no extension/format/key serialisation proven. Also who constructs the store and
  when the slot-22 callback `0x142deb7e0` runs (request types 9/5) is in protected code.
  **Partly resolved 2026-12-27 (job 66): the file is `accountdata.a8s` under
  `Documents\Anno 117 - Pax Romana\accounts\<account-guid>\` (plain builders `0x143214560`,
  `0x143214830`, `0x143113d00`; the disk file carries the three keys, see 7a). The a8s format and
  its stored numbers, and protected `0x14ecc93d0`'s body, remain UNKNOWN.**
  **Answered 2026-12-27 (optimizations chat): a plain tag file; the numbers go through the list
  `0x145657808`; `0x14ecc93d0` is plain code. See the last bullet of 7a.**
- Text file loader `0x14fd082d0` (protected): exact filename formatting/lowercasing from the 12
  names, which call loads `texts_english.xml` into `CTextManager+0x80` and when, XML parsing
  details, and reload after `SetTextLanguage` (`0x142e22316`), `TextLanguageChangedEvent` or
  `0x143005df0`/`0x1430078d0` (both call protected `0x14e22a0b0`) — UNKNOWN.
- Protected `0x14e21c020` (sets `CTextManager+0x90` current text language id) and `0x14e22a0b0`
  (loads text file for that id; calls `0x1436a37d0` at `0x14e22a195`) — bodies UNKNOWN.
- Protected audio validator `0x14d9dac00` (thunk `0x142dec360`), manager load/save slot 1
  `0x142deb770` -> `0x14d9d7220` (reads/writes `+0x42` and `+0x44`), `0x14d9d43a0` (calls
  `GetFirstPartyDefaultLanguage` `0x142decd00` and `0x142dec880`), and `0x14d9d2110` (store
  fallback) — bodies UNKNOWN. (2026-12-27: `0x14d9d43a0` and `0x14d9d2110` are plain code and
  were read: the last bullet of 7a. The other two were not looked at.)
- Protected XML tag handlers `0x14fddb490` (calls plain text callback `0x1436a3b20`) and
  `0x14fddaaf0` (calls plain metadata callback `0x1436a46d0`) — bodies UNKNOWN; the plain
  callbacks' behaviour is proven, the protected dispatch/order is not.
- `+0x46` initial value and whether normal play ever calls `SetFixedLanguage`: only writer in
  plain code is `0x14439d1c0`; its registration is the script table `0x14439c1c0`; a script or
  console command could call it, not followed in shipped scripts.
- `+0x40` `SelectedFirstPartyLanguage` semantics beyond its key name (written by slot 22; no
  plain reader); relation to platform locale result is in protected code UNKNOWN (answered
  2026-12-27: the constructor stores the platform's language there, and slot 22 compares the
  file's with it, see the last bullet of 7a). The
  `PlatformBalancing/LanguagePerRegion` masks (`0x1427695d0`) are read from asset 8607
  (`SIEE`/`SIEA`/`SIEJA` allow lists) and not tied in plain code to `+0x42/+0x44`.
- Exact consumer of `Locale` passed to `0x14d0dda50` by `SetTextLanguage` (reaches
  `[0x14746eba8]` virtual call `0x1487a2fc0` via `0x142c186b0`) not followed; it does not
  change the stored `AudioLanguage` string.

### 9. Checked instruction/data index (installed exe)

| What | Address / bytes |
|---|---|
| `SetTextLanguage` validate / asset 51206 / write `+0x42` / event | `0x142deb94a e8 c1 0b 00 00`; `0x142deb961 ba 06 c8 00 00`, `0x142deb966 ff 50 18`; `0x142deb983 lea rcx,[rsi+rsi*4]`, `0x142deb987 shl rcx,4`, `0x142deb98b add rcx,18h`; `0x142deb9be 66 89 73 42`; `0x142debac5 call 0x1403906a0` (`TextLanguageChangedEvent` 0x1456ed620); `0x142debc3a ff d0` |
| `SetAudioLanguage` validate / write `+0x44` / event | `0x142debd4f e8 0c 06 00 00` (thunk `0x142dec360 e9 9b e8 be 0a` -> `0x14d9dac00`); `0x142debd66 66 89 7b 44`; `0x142debe84 call 0x1403906a0` (`AudioLanguageChangedEvent` 0x1456ed600); `0x142debf9a ff d0` |
| slot 22 callback / keys / hashes | `0x142deb7e0`; `0x142deb829` `0x1456ed9c8` `0x58400754` len 0x1A; `0x142deb87e` `0x145646f80` `0xFA6EE59C` len 0x0C; `0x142deb8c8` `0x145646f70` `0xDDF815CF` len 0x0D; store calls `0x142e57650` at `0x142deb857`/`8b5`/`8ff` |
| store resolver / fallbacks | `0x142e57650`; `0x142deb3a0` kinds 0/1/2 (`"value"` 0x1454419d4 hash 0x425ED3CA len5; `"Language"` 0x145652eb8 hash 0x9A73DB9B len8 in `0x142deafe0` at `0x142deb04d`/`0x142deb061`); `0x142deb260` thunk -> `0x14d9d2110` |
| default picker text `0x142dec880`: loop / fixed `+0x46` / LanguagePack at base+id*0x50+0x30 | `0x142dec8b0 66 83 fb 0b`; `0x142dec8ba 41 0f b7 46 46`; `0x142dec8c5 66 3b d8 0f 94 c0`; `0x142dec9c0 8b 54 ca 30`; `0x142dec9cf call 0x143302af0`; `0x142deca4c movzx eax,bx` |
| default picker audio `0x142deca60`: AudioLanguageType == id / LanguagePack / archive | `0x142decb15 66 39 74 ca 34`, `0x142decb1a jne`; `0x142decbeb 66 41 3b 74 dc 34`; `0x142decc10 41 8b 54 dc 30`; `0x142deccbb e8 50 f9 ff ff call 0x142dec610` |
| archive check `0x142dec610` | `0x142dec69a 48 8b 4c d0 28` (AudioLanguage at base+id*0x50+0x28); `0x1456ed590` `"maindata/{}{}.rda"`; `0x142dec7dd call 0x1403deaa0` flag `0x8000000` |
| validator `0x142dec510` | `0x142dec51a 66 83 ff 0b`; `0x142dec528 0f b7 41 46`; `0x142dec52c 66 83 f8 0b`; `0x142dec530 77 0c`; `0x142dec532 66 3b f8 0f 94 c0`; `0x142dec5ab 8b 54 c8 30` |
| repair in `0x142f79450` | `0x142f798bb call 0x142dec510`; `0x142f798c7 call 0x142dec880`; `0x142f798d0 66 44 89 66 42`; `0x142f798dc call 0x142deb920`; `0x142f798ed call 0x142dec360`; `0x142f798f9 call 0x142deca60`; `0x142f79902 66 44 89 66 44`; `0x142f7990e call 0x142debd30` |
| first-party locale default `0x142decd00` | `0x142decfc7 ba 06 c8 00 00`; `0x142decfda call 0x142a02b90`->`0x14c5d58a0`; `0x142ded019 48 8b 4c ca 18` (Locale); `0x142ded048 call 0x1451e6f50`; `0x1456ed8e8` `"Found Language '{}' for Locale '{}'"` |
| text getter `0x143005e80` fallback / made-up text | `0x143005ecb call 0x140b5d640`; `0x143005f0c call 0x1436a41c0`; selectors `0xa03677464479f8f7`/`0x8010f99b4be4f3d2` (`0x143005ef6`/`0x143005f02`), `0xa01c3be5ac2bd2c9` (`0x143005f2a`); `0x143005f9f 66 41 3b 73 10`; `0x143005fcf lea rcx,[r11+20h]`; `0x143006000 49 8b b6 80 00 00 00`; `0x143006016 call 0x1436a39a0`; `0x14300602b lea rax,[0x1456f8ac0]` (`"{0:08X} missing."` UTF-16); `0x143006067 call 0x1404fcc60`; `0x143006080 call 0x1436e4500` (insert into `+0x80` map at +0x20) |
| text file XML callback `0x1436a3b20` | `0x1436a3f81 mov ecx,0FDE9h` + `0x1436a3f86 call [0x14534bf18]` (UTF-8 -> UTF-16); `0x1436a3f91 0f 8e ed 00 00 00` (skip empty); `0x1436a401f lea rcx,[rdi+20h]`; `0x1436a4034 call 0x1436e4500`; tags `0x145640ff4` `Texts`, `0x14547f5f0` `Text`, `0x14574ed4c` `LineId` |
| metadata LoadTexts `0x1436a4280` / callback `0x1436a46d0` | `0x1436a42f5 lea rdx,[0x14574ec30]` (0x27 chars); map clears `0x1436a42b5`/`42be`/`42ca`/`42d6`; callback tags `Name` 0x14543f9a8 (`0x1436a48d3`), `FolderId` 0x14574ecc8, `MasterId` 0x14574ecd8, `VariationId` 0x14574ebd0; map inserts `0x1436a4d70`, `0x1436a4ec0`, `0x1436a4ee2`, `0x1436a4f12`; log `0x1436a457c lea rax,[0x14574ebe0]`, `0x1436a45af ba 0c 00 00 00` |
| variation lookup `0x1436a41c0` | `0x1436a41f0 call 0x1436ebbb0`; `0x1436a4218` bucket; `0x1436a4224`/`0x1436a422a` key compare; `0x1436a4249 mov [rdx],q[t3+20h]` |
| text manager init `0x143005a20` | text id `w[base+0x46]<=11 ? +0x46 : +0x42` (`0x143005b4d..53`); thunk `0x143005ce0 e9 3b 63 21 0b` -> `0x14e21c020`; `0x143005b5e call 0x143007140`; thunk `0x143007300 e9 ab 2d 22 0b` -> `0x14e22a0b0` (`0x143005b79`) |
| CTextMetaData ctor `0x1430a20f0` | alloc 0x108; maps at `+0x00` (`0x14dc93500`), `+0x40` (`0x1430c8950`), `+0x80`, `+0xc0` (`0x1407779f0`); `+0x100 = -1` |
| sound init `0x142ffa600` | `0x142ffa650 ba 06 c8 00 00`; `0x142ffa664 call 0x142a02b90`; `0x142ffa675 0f b7 4b 46`; `0x142ffa679 66 83 f9 0b`; `0x142ffa67f 0f b7 4b 44`; `0x142ffa68f 48 83 c2 28`; `0x142ffa69b call 0x140b5d160`; `0x142ffa6fd call 0x1445a3070` |
| `SetFixedLanguage` `0x14439d1c0` (`+0x46` writer) | `0x14439d220 66 89 77 46`; `0x14439d2bd 66 89 77 46`; setters `0x14439d230`/`0x14439d23b`/`0x14439d2cd`/`0x14439d2e7`; registration `0x14439ccbd` in `0x14439c1c0` (`"SetFixedLanguage"` 0x1457bd538) |
| data strings | `"SelectedFirstPartyLanguage"` 0x1456ed9c8; `"TextLanguage"` 0x145646f80; `"AudioLanguage"` 0x145646f70; `"accountdata"` wide 0x14571b038; `texts_metadata.xml` wide 0x14574ec30; `texts_%hs.xml` wide 0x14574ec80; `texts_english.xml` wide 0x14574ecf0; `"{0:08X} missing."` wide 0x1456f8ac0; `"Couldn't find LineId {}.\n"` 0x14574ebe0; 12-name table 0x145657830; LanguageConfig asset 51206 `assets.xml` lines 209449–209604 |
| `PlatformBalancing` LanguagePerRegion parser `0x1427695d0` | `0x14276961c 48 8d 1d 5d d9 ed 02` (`TextLanguage`), `0x1427696b5 48 8d 1d b4 d8 ed 02` (`AudioLanguage`); name mapping `0x1427bd990` at `0x142769863`/`0x1427699d3`; masks at `arg1`/`arg1+4` (id must be `< 12`) |


## Loading while the game runs (job 70, 2026-12-27, installed exe, raw `code`; addresses < 0x1478ed000)

- **(a) Who asks for an object's files while the game runs, and on which threads they are read and unpacked.**
  - **CFileIO: one file thread for every asynchronous read.** Created in `InitRDSdk 0x14223ef60`: `0x14223f545 48 8D 15 94 90 99 04 lea rdx,[0x146bd85e0]` (`"CFileIO"`), `0x14223f54c lea rcx,[0x1472e7c50]`, `0x14223f553 call 0x140415b50` (CreateThread) — one thread object `0x1472e7c50`, run loop **`0x1403e9c50`** (vtable `0x14543f410`). Enqueue **`0x1403e9780`**: priority 0 → FIFO `+0xa0`, negative → ring `+0xc8`, positive → sorted tree `+0x118`; loop serves positive tree first, then negative ring, then FIFO; idle sleeps 100 ms (`0x1403e9ce3 48 81 C3 00 E1 F5 05 add rbx,5F5E100h`). Fast path `0x1403e0ef0` → `0x1403da170`/`0x1403e9780`; slow job **`0x1403ab250`** (also called synchronously by config) opens via `0x1403dcc60`, reads via `0x1403aaae0`, invokes success callback `arg2.vt2` at `0x1403ab48b`. **All completion callbacks (parsing) of async reads run on the CFileIO thread; synchronous calls run them on the calling thread.** Synchronous archive reads use per-thread handles in TLS (`0x1403ddbdd/0x1403ddc0d call [0x14534bda8]/[0x14534bdb0]`) and plain ReadFile with null OVERLAPPED (`0x1403da515`, call `[0x14534be48]`); shipped `.rda` blocks are uncompressed (older counted evidence; compressed/nested entries take `0x1403ab250` on the same thread, inflate site not re-confirmed today → UNKNOWN).
    - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe): the one thread `0x1472e7c50`, its three queues and their order, both ways into it (`0x1403da316` and `0x1403ab023` call `0x1403e9780`), and that the job with its callback runs on that thread (`0x1403e9f84`). The idle loop waits up to 100 ms on a condition, it does not sleep blindly.
  - **Worker scheduler (not a setting).** `InitRDSdk 0x14223ef60` hardcodes mode word `0x14223f02a 66 C7 45 67 01 01` (`0x101`), allocates 5480 B at `[0x1472e65d0]` and calls pool setup **`0x14041fc90`** at `0x14223f05c`. Counts come from OS topology, not `engine.ini`/config (no thread key in shipped schema): **Base = min(3, logical CPUs)** (`0x14041fd6d..7c`), **AdditionalGame = max(3, physical cores − 2)** (`0x14041fd81 call 0x14041ec30`); nine queues via `0x14041f7c0` at `0x14041fdbd..fe6f`: Base (min(3,logical), prio 3), Background 4 (prio 2), UI 1 (prio 4), Game 1 (prio 3), Network 1 (prio 3), AdditionalGame (max(3,physical−2), prio 3), AI 2 (prio 2), Render 1 (prio 5), AdditionalRender 4 (prio 6). Name strings at `0x1454407d8..816` (`AdditionalGame` `0x145440808`). **Old `0x1404dd860` is WRONG** as dispatcher in installed exe; installed `0x1404dd810` begins `jmp 0x14845dfe0` (protected) → its thread-group use UNKNOWN.
    - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe): `0x14041fd66` to `0x14041fe6f`, all nine counts and priorities. The core count `0x14041ec30` leads to a system call that I did not name.
  - **What asks for files:** **config** request `0x142557d40` → `LoadConfigData 0x142558600` → direct synchronous `0x1403ab250` at `0x1425589df` on the caller's thread; success handler `0x1426b3450` parses `.cfg` at `0x142558e40` (then protected `.bfg` `0x14ad9c9d0`, UNKNOWN). **Model LOD** `0x1424b6290` → `CModelManager::LoadModelObjectLOD 0x142599e50` at `0x1424b6428` with arg4=0 (async) → `0x142665900` at `0x14259a229` → `0x1403aadb0` at `0x142665cbb` (priority 0 = FIFO from zeroed local block) → CFileIO thread; success handler `0x1426b3010` parses `.rdm` via `0x14497b800/0x14497b8a0/0x144984980` and calls `0x1425984c0` → `CModelObject::InitLOD 0x1426218b0`; for async reads this parse/upload runs in the completion callback **on the CFileIO thread**. **Texture** `CTextureManagerFS::LoadTexture 0x142392920` (priority byte table `0x1455728e0` = 0,100,1000,1000 read at `0x142392c17`; request builder `0x1423b4050` at `0x142392cce` → `0x1403aadb0` at `0x1423b4288`) → CFileIO thread; DDS parse success handler `0x142393920`. **Animation** `0x142335100` → `0x1403aadb0` at `0x1423352f2/53b`, handlers protected UNKNOWN. **Config path is synchronous on the caller; LOD/texture/animation reads are asynchronous on the single CFileIO thread (priority queue), parsed there in the completion callback.** [WRONG on config, 2026-12-27 (checks/job 70 corrections): config is normally asynchronous on the CFileIO thread too. `0x142557d40` calls `0x142558600` twice with arg4=0 (`0x1425584cd`/`0x142558546` xor r9d,r9d; arg3=0 too); in `0x142558600`, arg4=0 and `byte[manager+0x7CCC]==0` take `0x14255867f 84 DB test bl,bl / 0x142558681 jne 0x142558838`, `0x142558687 41 38 9E CC 7C 00 00 cmp byte [r14+7CCCh],bl / 0x14255868e jne 0x142558838` -> `0x14255882e call 0x1426625e0`, which queues with `0x1403aadb0` at `0x1426629c8` and `0x142662e23`; completion `0x1426b3450` then runs `.cfg` parse `0x142558e40` at `0x1426b34a2` and `0x14ad9c9d0` at `0x1426b34ab` on the CFileIO thread. The direct `0x1403ab250` at `0x1425589df` runs only when arg4 != 0 (handed on by `0x14ad9c9d0` at `0x14ad9ca9a` from `b[config+0x34]`) or while `byte[manager+0x7CCC]` is 1 (set at `0x1422e0324`, `0x1422e055f`, `0x14255faea`; cleared at `0x1422e034f`, `0x1422e0573`, `0x14256082b`; init 0 at `0x142554181`).] Protected UNKNOWNs: scheduler ctor `0x148263df0`, queue helper `0x148266f30`, LOD name builder `0x14ae67bc0`, initial coarsest load `0x14ae68680`.
    - WRONG, 2026-12-27: "config path is synchronous on the caller". `0x142558600` has two ways. With arg4 = 0 and `byte [manager+7CCCh]` = 0 (`0x14255867f` to `0x14255868e`) it goes to `0x1426625e0` (`0x14255882e`), which queues the read with `0x1403aadb0` (`0x1426629c8`, `0x142662e23`): **asynchronous on the CFileIO thread, like meshes and textures**. Both calls in `0x142557d40` hand over arg4 = 0 (`0x1425584cd`, `0x142558546`: `xor r9d,r9d`). The direct read at `0x1425589df` is the other way only: arg4 set (it can be handed on by `0x14ad9ca9a`), or the byte, which is set for a while by `0x1422e0180`, `0x1422e03d0` and `0x14255fa20`.
    - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe): finer mesh levels (`0x1424b6425` clears arg4, `0x1424b6428`, `0x14259a229`, `0x142665cbb`), the handler `0x1426b3010` with the .rdm reader and `0x1425984c0` -> `0x1426218b0`; the texture request with its priorities 0, 100, 1000, 1000; the animation request `0x1423352f2`. Added: `0x142599e50` has a direct way too (arg4 set, `0x14259a105`). The coarsest level comes through `0x14ae68680` (it can be read), which hands on the flag of its caller: set at `0x1424c004f` and `0x142598be8`, at `0x142597652` only when `r12b` is 3 (not followed further). So the coarsest level can be read at once by the thread that asks.
    - NOT read again: on which thread the texture handler `0x142393920` runs.
- **(b) Who makes the card's texture and buffers, and per-picture limits.**
  - **Render thread drives uploads in BeginFrame.** `0x1422cb300` calls `0x1422b8bf0` at `0x1422cb3fa`; it walks the 49 managers and calls slot `+0x78` at `0x1422b9082` (then `+0x80` if `engine+0x3c1` at `0x1422b90ab`). MT_TEXTURE slot `+0x78` = **`0x1423926f0`**, once per frame on the render thread, only if `[0x14746f0c8]+0x3c1 != 0` (`0x14239270c`); fence test on `[[0x1472e71d0]+0x428]` vt8 (`0x142392728..747`): if last round's copy is not finished on the card, nothing new is started; returns texture size to the 150 MiB read cap (`0x142394570` → `0x1423945b5 cmp eax,95FFFFFh`/`0x1423945bc sub [rdi+2108h],ecx`); then **upload round `0x142394320`** at `0x14239278d`.
    - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe): `0x1422cb3fa`, `0x1422b9082`, `0x1422b90ab`, `0x1423926f0` whole (gate `+3C1h`, the wait for the last copy, one round).
  - **Upload round `0x142394320`:** finished loads wait in vector `+0x20a8..0x20b0` (0x60-byte entries); capacity/used from runtime upload object (`0x142394352..36e`); **20 MiB kept free is an immediate, not a setting:** `0x142394387 49 81 EA 00 00 40 01 sub r10,1400000h`; per entry `used + size <= capacity − 20 MiB` (`0x1423943e1..eb`, `ja 0x14239444f7`), else it stays for a later pass; null pointer entries move without a size test (`0x1423943df`); fitting entries move to `+0x20c0..+0x20c8`; at `0x14239454c call 0x140420f40(q[0x1472e65d0], i[q[0x1472e65e0]+8], rbx+0x2090, 0, 0)` — **the copy/upload work is a job on a worker queue (group 0 = Base queue)**. At most **one round per frame**, gated by the GPU fence and `+0x3c1`; size bounded by upload-buffer capacity − 20 MiB. Mesh: async `.rdm` completion `0x1426b3010` calls `InitLOD 0x1426218b0` (fills shared 32 MiB VB / 16 MiB IB pages from docs; exact installed inner upload call not re-read → partly UNKNOWN); CPU copies dropped by a per-frame job 0x142595220 per older doc (installed equivalence not re-read → UNKNOWN). No mesh-specific per-frame count/byte cap found.
    - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe): the 20 MiB (`0x142394387`), the size test for each entry, the job at `0x14239454c`. The walk goes from the last entry to the first, so the newest go first. NOT read again: that group 0 is the Base queue, and the mesh part. `0x142595220` is no start of a function (it lies in the 32 bytes of `0x142595210`).
  - **Shared per-frame time budget 7 ms:** engine `+0x3a8` accumulated time vs `+0x3b0` budget; ctor `0x1422ac0c0` writes `0x1422ac226 48 C7 81 B0 03 00 00 07 00 00 00 mov qword [rcx+3B0h],7`; checked after each piece (a large piece may overrun). Shared by finished main-thread jobs `0x14041a510`, cfg cleanup, ghost, materials `0x14258a820`, and shader completion `0x1425e1000` (`0x1425e1054` clock, `0x1425e111a` compare). Loading raises it to 40 ms via `0x1422ce910` (docs; not re-shot). [WRONG on addresses, 2026-12-27 (checks/job 70 corrections): finished main-thread jobs are run by `0x14041a5e0` (called at `0x1422b8ff2`, clock `0x14041a63c call 0x1403b1140`, loop `0x14041a66a call [rax+8]`, compare `0x14041a67d`), not `0x14041a510` (inside `0x14041a500`, no budget); `0x14258a820` lies in a 60-byte lookup, budget compares are in `0x14258b970` (`0x14258bb39`, `0x14258bcc1`) and `0x14258d950` (`0x14258e172`); the setter is `0x1422cfa40` (`0x1422cfb09 mov edx,7`, `0x1422cfb10 cmovne edx,ebp`, `0x1422cfb1a 48 89 90 B0 03 00 00 mov [rax+3B0h],rdx`; 0 gives 7), called with 40 at `0x140e8606b` and `0x142fbf467`, with 0 at `0x140e8224b` and `0x142fbe580`; `0x1422ce910` is mid-instruction. Budget reset to 0 at frame start `0x1422b8fb8`; shader compare `0x1425e1113`.] **Texture read-in-flight cap 150 MiB** raw: `LoadTexture 0x142392920`: `0x142392963 cmp eax,95FFFFFh` / `0x142392972 cmp ecx,9600000h` / `0x142392978 jbe`; over-cap requests go to LoadTexture-failed handler.
    - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe): 7 at `0x1422ac226`, set to 0 at the start of each frame (`0x1422b8fb8`), the shader part `0x1425e1113`; the 150 MiB (`0x142392963`, `0x142392972`).
    - WRONG, 2026-12-27: three addresses. The finished main-thread jobs are run by `0x14041a5e0` (called at `0x1422b8ff2` with the budget, compared after each job at `0x14041a67d`), not `0x14041a510`, which lies in a function without a limit. `0x14258a820` lies in a 60-byte lookup; the compares near it are in `0x14258b970` (`0x14258bb39`, `0x14258bcc1`) and `0x14258d950` (`0x14258e172`). The setter is `0x1422cfa40` (`0x1422cfb1a`; 0 gives 7), called with 40 at `0x140e8606b` and `0x142fbf467` and with 0 at `0x140e8224b` and `0x142fbe580`; `0x1422ce910` is no start of an instruction.
- **(c) What is drawn of an object until its files are there.**
  - **Nothing until the coarsest LOD is parsed; then the next coarser loaded LOD is kept while finer levels load; no placeholder/stand-in mesh.** Selector `0x1424b60c0` returns level 5 (= not drawn) for too-small screen size (`0x1424b6150..5c`), null model node, or null mesh data `[config+0x150]` (`0x1424b6169..79`). Wrapper **`0x1424bccc0`** (`0x1424bcd26 call 0x1424b60c0`): wanted 5 → not drawn (`0x1424bcd31`); null mesh → 5 (`0x1424bcd4b..55`); **coarsest still loading `byte [M+3] != 0` → 5** (raw `0x1424bcd5b 45 38 68 03 cmp byte [r8+3],r13b` / `0x1424bcd5f jne 0x1424bce06`, `0x1424bce06 mov edi,5`); clamp wanted to `[word[M]&7, (word[M]>>3)&7]` (`0x1424bcd65..91`), ≥5 → 5; walk upward (coarser) to coarsest level record `[M+level*8+8]` with loaded bit 31 of `[rec+0x94]` and RDM data `[rec+0x18] != 0` (`0x1424bcda3..dc5`), none → 5 (`0x1424bcdd9..e06`). Level change only if selected != displayed and node bit 20 (`0x1424bce2f..4c` → `0x1424b6290`). No bounding-box/stand-in path exists in these functions.
    - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe): `0x1424bccc0` as described, and `0x1425984c0` clears the byte +3 when the coarsest level has come.
    - **Job 221, added 2026-12-30 (below `0x1478ed000`, confirmed):** selector `0x1424b60c0`, wrapper `0x1424bccc0`, the `byte [M+3] != 0` coarsest-pending gate (`0x1424bcd5b`), clamp to `byte[M]&7` / `(byte[M]>>3)&7` (`0x1424bcd65..91`), upward walk to a record with `+0x94` bit 31 and `+0x18 != 0` (`0x1424bcdab..be`), no stand-in mesh, and `0x1425984c0` clearing `byte+3` when coarsest arrives (`0x14259850b`) are all re-read as written. **Add:** `byte+3` is also cleared on failure by `0x14259a290` at `0x14259a498` when failed level == `(w[M]>>9)&7`; `0x1426218b0` sets `+0x18` (`0x1426218fa`) and `+0x94` bit 31 (`0x14262197c`/`0x142621b71`) and adds `+0x8c` bytes to manager `+0xd5c` (coarsest) or `+0xd58` (other); level records are 0x98 B; `0x142599e50` skips levels whose `b[M+2]` bit is 0. In the wrapper clamp-≥5 branch (`0x1424bcdfe`) the register pair becomes 0 (null record), not literal 5; literal level 5 is `0x1424bce06`. Details/table: `docs/shared/fixes/animation-and-feedback.md`, "Job 221" Anno 117 piece.
  - **LOD streaming budget/cache:** finer levels requested one at a time non-blocking by `0x1424b6290` → `0x142599e50` at `0x1424b6428` (returns immediately); gate: coarsest-only flag `[manager+0xda6] != 0` skips request while finer bytes `+0xd58` > `+0xdac` (`0x1424b634c..5c`); **`0x14259d9c0`** computes `+0xda8` = base `314572800.0` (300 MiB, constant **`0x146324728`** at `0x14259da15`) × tier factor 1.0/0.75/0.5 (`[renderer+0x3bd]`, `0x14259d9e8..da0f`) × (1 if engine `+0x81` bit 0x20 set (shipped EnableGeneratedConfigs on), else 2), store `+0xda8` at `0x14259da32`, then **`+0xdac = trunc(1.25 × +0xda8)`** (raw `0x14259da43 vmulss xmm0,xmm0,[0x146323d40]`=1.25, `0x14259da50 mov [rcx+0DACh],eax`) → **300/225/150 MiB** shipped. Eviction **`0x14259a4f0`** only if `+0xda6 != 0` and `+0xd58 > +0xdac` (`0x14259a4f4..50d`) [WRONG on the compare, 2026-12-27 (checks/job 70 corrections): eviction compares `+0xd58 > +0xda8` (1.0x budget): raw `0x14259a501 8B 81 A8 0D 00 00 mov eax,[rcx+0DA8h]`, `0x14259a507 39 81 58 0D 00 00 cmp [rcx+0D58h],eax`, `0x14259a50d 0F 8E CF 02 00 00 jle`; request gate uses `+0xdac` (1.25x): `0x1424b634e` mov eax,[r11+0DACh], `0x1424b6355` cmp [r11+0D58h],eax, `0x1424b635c jg 0x1424b6469`. Levels are asked up to 1.25x budget and thrown out from 1.0x on.]; candidates 0 users (`[rec+0x94]&0x7fffffff==0` at `0x14259a594`) and idle >8 frames (`0x14259a5ac..b1`), sorted `0x14259a632`, exactly one record released `0x14259a798..7ab`. Legacy note corrections: **`+0xdac` is not "jobs under way" but 1.25 × the budget** (old `ANNO117-01-CONTAINER.md` line 154 WRONG); old constant `0x14631f9a0` is WRONG for installed exe (now `0x146324728`); old `+0x1150` shift does not fit 0x143d65.. region.
    - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe): `0x14259d9c0` whole (300 MiB, 1 / 0.75 / 0.5, 1.25) and the gate `0x1424b6345` to `0x1424b635c` against `+0xdac`.
    - WRONG, 2026-12-27: the eviction compares with `+0xda8`, not `+0xdac`: `0x14259a501 mov eax,[rcx+0DA8h]`, `0x14259a507 cmp [rcx+0D58h],eax`. So levels are asked for up to 1.25 times the budget and thrown out from 1.0 times on.
  - **Textures before fine mips:** material textures begin at coarsest allowed mip (docs 0x142603cb0/0x142604200..22a, 2048→64 px; not re-shot today); finer mips by GPU feedback/budget; null texture pointers bind device zero `DefaultTexture` `[0x1472e71c0]+0x298` (zero RGBA8, not shipped stand-in; docs). **Deferred creation** of object visuals is gated by setting `OptimizeOutInactiveMeshes` at `[0x1472e6638]+0x42`; shipped `engine.ini` has it **false**, so that path is off (debug strings `"Deferred Creation"` `0x145781400`, `"RenderEngine Queued"` `0x145781340` at `0x143d6ab69`; installed flag test sites `0x142c759d4`, `0x143763a14`, `0x143d67d67`, `0x143d68082`, `0x143d68460`; old numeric self-adjust algorithm 200/100..400 not relocated exactly → UNKNOWN).
    - NOT read again, 2026-12-27: the part marked "docs", and the setting of the deferred creation.
- **(d) Shaders: start or first use, and on which thread.**
  - **Precompiled `.fxo` ship in `shaders.rda` (34,579 files, 13,625 MiB); startup only runs `CheckForPrecompiledShaders 0x1425e0390`** (`0x1422b71d7..de`; logs missing precompiled shaders, does not build pipelines). Effects are requested on first use through **`CShaderManager::LoadEffectFile 0x1425deb40`**; default async: queued at manager `+0x220` and job started via `0x1426698f0` at `0x1425df6e1`; while `engine+0x3c5` is set by `UpdateEngineSettings` loads run at once (doc). Completion drain is on the **render thread in BeginFrame**: manager slot `+0x80` = `0x1425d9ab0` → `0x1425e1000`; raw: `0x1425e1047` checks `engine+0x3c1`; up to `[engine+0x7c]` = **64 requests/frame** in ctor `0x1422ac0c0`; within shared 7 ms budget (`0x1425e1054` clock, `0x1425e111a` compare `+0x3b0`); completion calls `0x1425e1150`. At least one per frame.
    - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe): 64 (`0x1422ac13c`), `0x1425e1000` whole, at least one a frame. WRONG, 2026-12-27: `0x1426698f0` is called at `0x1425df714`, not `0x1425df6e1`; it queues the read on the CFileIO thread (`0x142669b3c`).
  - **Pipeline (PSO) creation is lazy/first-use by worker jobs:** PRERENDER loop `0x1422b9220` calls MT_SHADER slot `+0x90` = `0x142390eb0` (`0x1422b9378`), which calls **`0x142385220`** (`0x142390f18`): **max 16 jobs started per call** (raw `0x1423853bd 49 83 F8 10 cmp r8,10h`, `0x1423853c1 jae`), **max active 3 × [engine+0x7c] = 192** (`0x142385332 mov ecx,[rax+7Ch]`; `0x142385335 lea edi,[rcx+rcx*2]`; compare at `0x1423853ae`), batch submit `0x140420c10` at `0x142385456`; worker executes **`CPSOCreatorFS::Execute 0x1423878f0`** (writes pointer and ready byte `+0x15`: raw `0x142387974`, `0x142387980 xchg cl,[rax+15h]`). Request functions `0x1423b2260` (drawing), `0x1423b25d0` (compute), `0x1423b28a0` (ray tracing) honor load-now flag: 0 = waiting list/job (most, 49 of 87 sites), 1 = built at once by calling thread (35 sites; core effects like copy/composite/upscaling/eye_adaptation/gui_font/particle_bindless), 3 variable. Missing/not-ready pipeline → that draw is skipped, no wait, no stand-in shader (docs; `0x14237b260`, model draw list `0x142624d50` re-test).
    - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe): 16 a call, 3 x 64 = 192 under way, `0x142385456`, and the ready byte `+15h` set by `0x1423878f0`.
    - WRONG, 2026-12-27: `0x1423b2260`, `0x1423b25d0` and `0x1423b28a0` are not the request functions in this exe: they lie inside `0x1423b2020`, `0x1423b2560` and `0x1423b27c0`, which keep a table of keys. Where the request functions are today: UNKNOWN. So the counts "49 of 87" and "35" stand on an old note only. [job 70 corrections: the three functions are key-table maintenance: test `b[arg1+0x40]`, lookup via `0x1404281e0(q[arg1+0x48],...)`, `0x1403f9c40` + protected `0x14d9d2110` or insert/update `0x140427d80`, call `0x1423c9b80` / `0x1423bbb60` / `0x1423bbd00`, then FNV (`0x811c9dc5`, `0x14543b5b5`) into `0x1423c33e0`. Real request functions remain UNKNOWN.]
  - **pso_cache** loaded on demand (0x1423859c0, old lead `0x142385a40` lies inside; not at startup), D3D12 library load `CreatePipelineLibrary` `[+0x160]` at `0x1423865d7`; [WRONG, 2026-12-27: `0x1423865d7` is a text builder; `CreatePipelineLibrary` is called in `0x142386b70` at `0x142387707 FF 90 60 01 00 00 call [rax+0x160h]`, retry on fault `0x14238772f`, empty `0x142387744`; `0x142390b92` calls it from `0x142390840` (908 B); the save trigger is `0x142390eb0`.] saved by worker job **`0x14238fd80`** [WRONG, 2026-12-27: `0x14238fd80` is no start of a function or instruction; it lies in the 676-byte span `0x14238faf0`, a 5-byte protected thunk `E9 8B 42 2C 08 jmp 0x14a653d80` followed by non-code; save trigger `0x142390eb0` (raw `0x142390fc3`, `0x142390fd4 call 0x1424dfc20`, sets `b[+0xa8+8]=1` at `0x142391007`, submit `0x14239101f call 0x140420f40(q[0x1472e65d0], i[t1+0xc4], q[t1+0xa8], 0, 0)`); save-job body protected/UNKNOWN: job 83 2026-12-27 finds mgr+0xa8 vtable 0x145571f10 slot +0x10 = 0x1423a1ad0 calls writer 0x142385d50] only when all wait lists idle, something changed, and at least **30,000 ms** since last save (raw `0x142390fba 48 05 30 75 00 00 add rax,7530h`; `0x142390fc0..c3`; `0x142390fd4`; submit `0x140420f40` at `0x14239101f`).
    - confirmed 2026-12-27 (`checks`, read again with `code` in today's exe): the 30,000 ms (`0x142390fba`) and the save as a job (`0x14239101f`).
    - WRONG, 2026-12-27: `0x1423865d7` puts texts together. `CreatePipelineLibrary` is called in `0x142386b70` (`0x142387707`, on a fault `0x14238772f` or empty `0x142387744`), which `0x142390840` calls. `0x14238fd80` is no start of a function: the body of the save job is UNKNOWN.
  - **Installed-offset corrections to old leads in this doc:** old `0x1423931f0` → **`0x142394320`**; old `0x1423915c0` → **`0x1423926f0`**; old `0x142393257` → `0x142394387`; old `0x14223defa` → `0x14223f02a`; old CFileIO start `0x14223e415` → installed `0x14223f545/553`; old ReadFile IAT `0x145346e48` → `0x14534be48`; old pso_cache loader `0x142385a40` → inside `0x1423859c0`; old `ANNO117-MANAGER-MAP.md` FS-table address `0x142392860` is wrong (inside `0x1423926f0`). Old line 16/21/352/353/354/355 claims confirmed with these installed addresses. **Remaining UNKNOWN/protected:** worker-side texture upload job target (`manager+0x2090` = `0x142343590 -> 0x146dd2b00` resolved, D3D12 upload call not traced), mesh handler callback thread in installed exe, pso_cache save-job body `0x14238fd80`, protected `0x14ae67bc0`, `0x14ae68680`, `0x14ad9c9d0`, animation handlers `0x14a5b0870/0x14a5ac2f0`, scheduler ctor `0x148263df0`, queue helper `0x148266f30`.

## Job 72: the name the game shows when the chosen language has no text for it (2026-12-27, installed exe, raw `code`; addresses < 0x1478ed000)

- **(a) The function that finds a text by its number in the table of the chosen language: `0x143005e80`** (637 B, 335 direct call sites; note: this is the text getter, separate from the metadata variation lookup). Arguments: `rcx` = `CTextManager` base (global `[0x14746eca8]`, callers do `sub rcx,8`), `rdx` = LineId/id, `r8b` = allowMissingMarker, `r9w` = language id. Raw: `0x143005e99 41 0F B7 F1 movzx esi,r9w`, `0x143005e9d 45 0F B6 F8 movzx r15d,r8b`, `0x143005ea1 48 8B FA mov rdi,rdx`, `0x143005ea4 4C 8B F1 mov r14,rcx`; **id 0 returns 0:** `0x143005ea7 48 85 D2 test rdx,rdx / 0x143005eaa 0F 84 1E 02 00 00 je 0x1430060ce`.
  - **Optional id override:** `0x143005eb0 call 0x1432f03d0`, map at object+0x98, lookup `0x143005ecb call 0x140b5d640`, end `[r11+0xa0]` at `0x143005ed4`; hit replaces id by `q[node+0x18]` at `0x143005edd` (`49 8B 78 18 mov rdi,[r8+18h]`).
  - **Variation resolution:** `0x143005f0c call 0x1436a41c0` with `rcx=q[manager+0x88]`, `rdx=&resolved` (`[rbp+38h]`), `r8=id`, selector = `0xa03677464479f8f7` if `0x14382e550() != 0` else `0x8010f99b4be4f3d2` (`0x143005ef6` / `0x143005f02`). If result 0, calls `0x140b5e120`; if non-null and `dword [rax+0x10] == 1`, retries with selector `0xa01c3be5ac2bd2c9` (`0x143005f42`); if still 0 uses the id itself (`0x143005f52 48 0F 44 DF cmove rbx,rdi`). `0x1436a41c0` hashes `(id, selector)` via `0x1436ebbb0`; metadata map at +0x80 uses buckets `[arg1+0x98]`, mask `[arg1+0xb0]`, end `[arg1+0x88]`; hit writes `q[node+0x20]` to `*arg2` (`0x1436a4249`), miss writes 0 (`0x1436a424e`).
  - **Chosen-language lookup, inline in `0x143005e80`:** map at `CTextManager+0x40` uses buckets `[r14+0x58]`, mask `[r14+0x70]`, end sentinel `[r14+0x48]`; the key is the u16 language id, hashed FNV-1a 64 over its two little-endian bytes: `0x143005f56 40 0F B6 CE movzx ecx,sil`, `0x143005f5a mov rax,0xcbf29ce484222325`, xor, `0x143005f67 mov rdx,0x100000001b3`, imul, `0x143005f75 0F B6 45 49 movzx eax,byte ptr [rbp+49h]` (high byte of the u16 language id), xor, imul, `0x143005f80 49 23 4E 70 and rcx,qword ptr [r14+70h]`, `0x143005f84 48 C1 E1 04 shl rcx,4`, `0x143005f88 49 8B 46 58 mov rax,[r14+58h]`. Node key `w[node+0x10]` compared (`0x143005f9f 66 41 3B 73 10`), node value object `q[node+0x18]` (`0x143005fc7 4D 8B 5B 18`). The per-language text map is at **object+0x20**: `0x143005fcf 49 8D 4B 20 lea rcx,[r11+20h]`, lookup `0x143005fdb call 0x140b5d640` with key = resolved LineId (`0x143005fcb mov [rbp+38h],rbx`), end `[obj+0x28]` at `0x143005fe4`; **hit returns the wide string at node+0x18:** `0x143005fea 49 8D 40 18 lea rax,[r8+18h]`, `0x143005fee test rax,rax`, `0x143005ff1 0F 85 D9 00 00 00 jne 0x1430060d0`.
  - **Language id absent from `+0x40` map:** `0x143005fc2 4C 3B D9 cmp r11,rcx / 0x143005fc5 74 30 je 0x143005ff7` -> skips the per-language lookup and enters the same miss path. **Resolved LineId absent in the per-language map:** `0x143005fe8 74 0D je 0x143005ff7` -> same miss path. There is no English lookup and no scan of other languages in this function.
- **(b) What it hands back when the number is missing in the chosen-language table** (order: single fallback map `q[CTextManager+0x80]` -> generated/cached marker -> NULL):
  - **confirmed 2026-12-27** (checks, read again in the installed exe): `0x143005e80` looks only into the table of the chosen language, then into `CTextManager+0x80`, and without that one it gives back nothing (`0x143005ffa`, `0x14300600a`, `0x1430060ce`). The constructor sets `+0x80` to 0 (`0x14e2183d2`).
  - **2026-12-27, looked for writers of `+0x80` the other way too:** the global `0x14746eca8` is the manager + 8, so from there it would be `+0x78`. In the 239 functions that use the global nobody touches `+0x78` or `+0x80` through the register it was loaded into (looked at up to 40 lines on). So as far as can be seen the map is never there, no "`... missing.`" is made, and the getter gives nothing; that nobody at all writes it stays INFERRED.
  - **What one sees then, PROVEN 2026-12-27 for one caller:** `0x140a5b3d0` takes the empty text in place of nothing (`0x140a5b552`; `0x149072850` gives the constant at `0x146bdad10`, length 0). The name is empty there, not English and no number. The other callers were not read.
  - **Caller says no marker / no fallback map:** `0x143005ff7 45 84 FF test r15b,r15b / 0x143005ffa 0F 84 CE 00 00 00 je 0x1430060ce` -> **NULL** if `allowMissingMarker == 0`; `0x143006000 49 8B B6 80 00 00 00 mov rsi,[r14+80h] / 0x143006007 test rsi,rsi / 0x14300600a 0F 84 BE 00 00 00 je 0x1430060ce` -> **NULL** if `CTextManager+0x80 == 0`. The NULL epilogue is `0x1430060ce 33 C0 xor eax,eax` / return at `0x1430060e3 c3`.
  - **Lookup in the single fallback map:** `0x143006010 48 8B D3 mov rdx,rbx` (resolved LineId), `0x143006013 48 8B CE mov rcx,rsi`, **`0x143006016 E8 85 D9 69 00 call 0x1436a39a0`**. `0x1436a39a0` (58 B): `0x1436a39b1 48 83 C1 20 add rcx,20h`, `0x1436a39ba call 0x140b5d640` looks the resolved LineId up in the map at `[+0x80]+0x20` (end sentinel `[r11+0x28]` at `0x1436a39c4`); hit returns `0x1436a39d1 49 8D 40 18 lea rax,[r8+18h]`, miss `xor eax,eax`. **Fallback hit returns its wide string:** getter `0x14300601b mov rdi,rax / 0x14300601e test rax,rax / 0x143006021 0F 85 A2 00 00 00 jne 0x1430060c9` -> `0x1430060c9 48 8B C7 mov rax,rdi` -> return.
  - **Fallback map also misses: the game makes and caches a text from the number.** `0x143006027 48 89 5D 38 mov [rbp+38h],rbx` (key = resolved LineId); **`0x14300602b 48 8D 05 8E 2A 6F 02 lea rax,[0x1456f8ac0]`** = wide literal **`"{0:08X} missing."`**; length scan `0x143006040..0x14300604b`; **format call `0x143006067 E8 F4 6B 4F FD call 0x1404fcc60`** with `&[rbp+38h]` (the resolved LineId) -> resolved LineId in uppercase hex, at least 8 digits, then `" missing."`; **insert into the +0x80 map:** `0x143006071 48 8D 4E 20 lea rcx,[rsi+20h]`, `0x143006080 E8 7B E4 6D 00 call 0x1436e4500` (key `[rbp+38h]`, wide value); return the stored string `0x143006085 48 8B 7D D0 mov rdi,[rbp-30h]`, `0x143006089 48 83 C7 18 add rdi,18h`, `0x1430060c9 mov rax,rdi`. So the made-up name is `<uppercase hex of the resolved LineId> missing.`, inserted into the same `+0x80` map so later calls get it from the fallback lookup first.
  - **No other fallback:** the getter never returns the bare number, never returns English through a language branch, and never consults a language list. Caller evidence: all 33 call sites shown by the tool (24 functions) pass `allowMissingMarker` nonzero (27 literal `1`; 6 `with_low(...,1)`, e.g. `0x140a5b3d0`: `0x140a5b513 mov rcx,[0x14746eca8]`, `0x140a5b52e sub rcx,8`, `0x140a5b53c 44 0F B7 89 90 00 00 00 movzx r9d,word [rcx+90h]` = `w[CTextManager+0x90]`, `0x140a5b544 41 B0 01 mov r8b,1`, `0x140a5b54a call 0x143005e80`). The remaining ~302 call sites were not shown by the tool -> whether any caller ever passes 0 is **UNKNOWN**.
- **(c) Where the list of other languages to try comes from: there is none in plain code; the only second lookup is one map object at `CTextManager+0x80`.**
  - **Plain code has exactly two accesses to `[CTextManager+0x80]` in the manager methods, both reads, no writer** (`anno_research 117 field 0x80 --in 0x143005000 0x143007000`: 2 hits): getter `0x143006000 49 8B B6 80 00 00 00 mov rsi,[r14+80h]` and destructor `0x143005920` at `0x143005961 48 8B BB 80 00 00 00 mov rdi,[rbx+80h]`. The destructor shows the object: `0x143005968 test rdi,rdi / je`, then members `+0x38` (`0x14300596d lea rcx,[rdi+38h]`, `0x143005971 call 0x1403b11d0`), `+0x28` (`0x14300597a call 0x142679460`), `+0x00` (`0x143005982 call 0x140391480`), and free size `0x143005987 BA 68 00 00 00 mov edx,68h` / `0x14300598f call 0x144f1c9a0` (`0x14072bba0`); its text map is at `+0x20`.
  - **Who allocates/fills `+0x80` is protected/UNKNOWN.** No plain function writes the pointer. The plain thunk `0x1430056d0 E9 FB 2A 21 0B jmp 0x14e2181d0` (called from `0x142eae6c0` at `0x142eae9f3`) leads into protected `0x14e2181d0`; `refs 0x145707e78` lists `0x14e2182ec` in `0x14e2181d0` (sets the `CTextManager` vtable) and the destructor `0x14300592f`. The ctor body is >= 0x1478ed000 and was not inspected. So whether `+0x80` holds English, another language, or nothing but cached missing markers at runtime is **UNKNOWN / NOT PROVEN** from plain code.
  - **No language list anywhere in the paths read:** `LanguageConfig` asset 51206 / 12-entry table `0x145657830` (stride 0x50; fields `LocalizedName +0x00`, `Locale +0x08`, `OasisLanguage +0x10`, `AudioLanguage +0x18`, `LanguagePack +0x20`, `AudioLanguageType +0x24`, `AudioBinkTrackID +0x28`, `AdditionalInteractionTime +0x30`, `SteamLanguageId +0x38`, `Ps5Locale +0x40`, `EpicLocale +0x48`) has **no fallback-language field**; init `0x143005a20` only registers callbacks (`0x143007840`/`0x143007860`/`0x1430078d0`), calls `0x143007140` (writes only `+0x88` CTextMetaData, `0x143007173 q[arg1+0x88]=...`) and thunk `0x143007300` -> `0x14e22a0b0` with `w[manager+0x90]` (current text language id); reload callback `0x1430078d0` at `0x1430078ef` and translation-test toggle `0x143005df0` at `0x143005e30` (cycles `i[+0x94] = (i[+0x94]+1)&3`, `0x143005e07..e1b`) also call it with `w[+0x90]`; `0x1430074b0` applies the `+0x94` 0..3 test and touches only map `+0x40`. No plain loop over language ids exists around the getter or the fallback. `texts_english.xml` (`0x14574ecf0`) is referenced once in the whole exe, at `0x14fd083cd` inside protected loader `0x14fd082d0` — the old note's whole-file stand-in, not a per-text fallback path reachable in plain code. Callers of `0x143007300` (thunk `e9 ab 2d 22 0b` -> protected `0x14e22a0b0`) are plain `0x143005a20` (`0x143005b79`), `0x143005df0` (`0x143005e30`), `0x1430078d0` (`0x1430078ef`) and protected call sites `0x14e21a334` in `0x14e218423`, `0x14e21c093` in `0x14e21c020`; callers of `0x143005ce0` (thunk -> protected `0x14e21c020`) are plain `0x143005a20` (`0x143005b56`) and `0x143007840` (`0x143007844`).
- **Old facts re-read / marks (2026-12-27, job 72):**
  - Getter/fallback raw chain in §4 lines 1616-1644 **confirmed**. The old vtable statement is **WRONG (off by one)**: `CTextManager` vtable base is **`0x145707e78`**; `0x145707e80` is slot 1. Slots: 0 destructor `0x143005920`, 1 init `0x143005a20`, 2 `0x143005ba0`, 11 (`+0x58`) thunk `0x143005cc0` -> protected `0x14e21a320`. The old caller address `0x14e21a335` lies inside protected `0x14e21a320`; the `0x143007300` caller in protected code is at `0x14e21a334` in `0x14e218423` (plus `0x14e21c093` in `0x14e21c020`).
  - "`CTextManager+0x80` is the map filled from `texts_english.xml`" remains **INFERRED / NOT PROVEN** (the later note stands): plain code never writes the pointer; its allocation/fill is protected/UNKNOWN. `+0x94` as translation test 0..3 (`0x1430074b0`) confirmed; old `+0x80` "English map" consequences for the shipped data are INFERRED only.
- **Viewer impact:** `rust/files/src/catalogue.rs` `stands_in()` currently shows the English text for an id missing in the chosen language's file (its own comment says this is our choice); `rust/files/src/language_117.rs` has `missing: None`. Plain code of the game does not do an English per-text lookup in this getter: on a chosen-language miss it returns the wide string in the single `+0x80` map if there is one, else creates and caches the resolved LineId in uppercase hex plus `" missing."` (`"{0:08X} missing."` at `0x1456f8ac0`). What fills `+0x80` is behind protected code, so whether the game's real fallback for e.g. German `<Text />` is English cannot be proven from plain code; the official made-up marker format is proven.
- **UNKNOWN / not found (job 72):** allocator/filler of `q[CTextManager+0x80]` (protected `0x14e2181d0` ctor candidate, `0x14e21a320`, `0x14e21c020`, `0x14e22a0b0`, loader `0x14fd082d0`); whether any of the ~302 unlisted getter call sites passes `allowMissingMarker = 0`; meaning of `+0x80` object fields `+0x28`/`+0x38` beyond destructor calls; whether `+0x80` ever holds real language texts (vs only cached made-up markers) at runtime; protected addresses >= 0x1478ed000 not inspected.

**Addendum, job 72: protected functions read with `short`/`code` (2026-12-27; main chat: functions that look protected can be read with short).**
- **Ctor of `CTextManager` `0x14e2181d0` (594 B, plain thunk `jmp 0x14e2181d0` at `0x1430056d0`, called at `0x142eae9f3`):** raw `0x14e2183d2 4C 89 B3 80 00 00 00 mov qword ptr [rbx+80h],r14` (= 0, r14 is zero there) and `0x14e2183d9 ... [rbx+88h],r14`; `0x14e2183e0 66 44 89 BB 90 00 00 00 mov word [rbx+90h],r15w` (= 0xFFFF); `0x14e2183e8 ... [rbx+94h],r14d`; `0x14e2183ef/3f6/3fd ... [rbx+98h/0a0h/0a8h],r14`; vtable `0x145707e78` written at `0x14e2182f4 48 8B 03`-region (`q[arg1]=0x145707e78`, `q[arg1+8]=0x145707e68`), global `q[0x14746eca8]=arg1+8` at `0x14e218260`. So **`+0x80` starts NULL**.
- **Language map loader `0x14e22a0b0` (439 B, plain thunk `0x143007300`):** `0x14e22a0cf E8 EC 5B E7 F4 call 0x14309fcc0 -> 0x14e496840(arg1+0x40, &langid)` looks up the chosen language id in map `+0x40`; `0x14e22a0df E8 0C 2B CF F6 call 0x144f1cbf0` allocates a **0x68-byte map object** (same layout as the +0x80 object: `+0x20` map initialized by `0x1430c8950` at `0x14e22a11e`, `+0x10=0`, `+0x18=7`, `+0x60=-1`, zeroed by `0x14e22a0f2..0x14e22a114`), inserts it into map `+0x40` via `0x14e22a142 E8 E9 41 E6 F4 call 0x14308e330 -> 0x14e430990`; on success calls loader **`0x14e22a195 E8 36 96 47 F5 call 0x1436a37d0` -> `0x14fd082d0(q[s_28+0x18], langid, ...)`** (the language's own map object); then `0x14e22a1a4 E8 07 D3 DD F4 call 0x1430074b0(arg1)` (translation test) and event `0x14e22a1b3 call 0x142e4eb10(0x1474ca8d0, langid)`; on failure removes the language id via `0x14e22a1c3 call 0x14e496840(arg1+0x40, &langid)`; then deduplicates `langid` in u16 vector `+0x98..+0xa0` (`0x14e22a1e3..0x14e22a237`), returns `+0xa0` or `0x1493cc8d0(0x1474ca8f0)` at `0x14e22a255`. **No access to `+0x80` in this function.**
- **File loader `0x14fd082d0` (480 B, thunk `0x1436a37d0`):** builds `"data/base/config/gui/texts_%hs.xml"` from table `0x145657830[langid]` low-cased (`0x14fd08342 call 0x140457ce0`, `0x14fd0834b call 0x1403e2e30`); checks existence with `0x14fd083be call 0x1403deaa0` / `0x14fd083c3 test al,al / 0x14fd083c5 jne 0x14fd083de`; **if absent:** `0x14fd083c7 mov r8d,26h / 0x14fd083cd lea rdx,[0x14574ecf0]` (`"data/base/config/gui/texts_english.xml"`), `0x14fd083d8 call 0x14038fed0` (builds the English path), then parses into the same `arg1` (the chosen language's map object) via `0x14fd083e5 call 0x14038fff0` and `0x14fd08429 call 0x14fd08d60` / callback `0x1436a39e0` at `0x14fd0844d` (`0x14fd08469 i[arg1+0x60]=-1`, `0x14fd08476 call 0x1403f0bf0`). So `texts_english.xml` is the whole-file stand-in for a missing language file, loaded into that language's `+0x40` map entry, never into `+0x80`. None of these three touches `+0x80`; `+0x80` remains NULL after ctor and is never written in the loader path read so far.

**Addendum, job 70 corrections (2026-12-27, subagent verified with `code`; addresses re-read by me: `0x14255867f..8e`, `0x14259a501..50d`):**
- Protected targets re-read with `short`/`code` (no longer UNKNOWN): `0x14ae67bc0` (537 B, model LOD file-name builder `"{}_lod{}.rdm"`, looks for `"_lod0."`, parses existing `_lodN` and new level, `0x1403aea40` at `0x14ae67c28`, `0x1403aeb00` at `0x14ae67c53`, `0x14038fed0`, returns wide string, failure `0x144f3b534`); `0x14ae68680` (299 B, initial/coarsest LOD load: `0x14ae686a4 mov byte [rdx+3],1`, probe `0x142621ea0`/`0x14aff67e0`, writes `w[arg2]`, releases records `0x142621c20`, requests missing levels via `0x142599e50(arg1,arg2,v3,u8(arg3),0)` at `0x14ae68764`); `0x14ad9c9d0` (316 B, config-ready + `.bfg` request: `0x14ad9c9fb call 0x142559980`, calls `0x142558600(q[arg1+0x28], &path, 1, b[arg1+0x34], b[arg1+0x35], q[arg1])` at `0x14ad9ca9a`); animation success `0x14a5b0870` (146 B: clears `q[arg2+0x40]` at `0x14a5b0890`, context init `0x1403ac210`, work item `0x142338d20` at `0x14a5b08e1`) and fail `0x14a5ac2f0` (86 B: `0x142338c20` at `0x14a5ac330`); scheduler ctor `0x148263df0` (594 B: zero header, alloc 48 B `0x155c4f8a4(obj,26,"CSchedulerBarrierHandling"@0x145440888)` at `0x148263e49`, `0x144f1cfdc(arg1+0x330,496,9)`, `"ThreadSafeManualResetPool"` at `+0x14b0` vtable `0x145440a80`, `"ThreadSafePool"` at `+0x14f8` vtable `0x1454409d0`, `+0x1528` vtable `0x145440a28`); queue helper `0x148266f30` (364 B: job record allocator `mov [rbx],r15d` at `0x148267007`, `mov [rbx+4],r13d` at `0x14826700a`, `[rbx+8]` masked `(arg3 << b[arg1+16*arg2+0x360]) & q[arg1+16*arg2+0x358]` at `0x148267029`, byte `+0x10=0`, max 100 jobs at `+0x1558`, not a config/model function).
- `0x142343590` is 8 B: `0x142343590 48 8D 05 69 F5 A8 04 lea rax,[0x146dd2b00] / 0x142343597 C3 ret`; `0x146dd2b00` is `.impdata` (import stub, only use at `0x142343590`), body not readable -> D3D12 upload call stays UNKNOWN.
- `0x142595210` is 32 B (`0x14259521d call 0x1403b11d0(arg1+0x18)`, `0x14259522b call 0x14267bb20(arg1+8)`); old `0x142595220` lies inside it, no per-frame job there.
- Remaining UNKNOWN in job 70: worker texture upload D3D12 call inside `.impdata` stub `0x146dd2b00`; pso_cache save-job body; real pipeline request functions (`0x1423b2020/2560/27c0` are key tables, not requests); mesh handler callback thread re-trace; exact setting start for `+0xDC` in 1800 not in this game; 42 call sites not recounted.

**Job 72 final (c): no non-null writer of `q[CTextManager+0x80]` found; type/layout matches the 0x68-byte language object, filler UNKNOWN/protected.**
- `field 0x80 --in 0x143005000 0x143008000` gives only two reads: getter `0x143006000 49 8b b6 80 00 00 00 mov rsi,[r14+80h]` and destructor `0x143005961 48 8b bb 80 00 00 00 mov rdi,[rbx+80h]`. Intersecting all 424 refs of global `0x14746eca8` (manager+8, 239 functions) with all `[reg+80h]` writes leaves only the ctor write (NULL) and stack writes; protected ranges checked: `0x14e200000..0x14e240000` only ctor write plus one obfuscated MBA read/write pair in blob `0x14e218423` (`0x14e219fcf mov rcx,[r15+80h]`, `0x14e21a007 mov [r15+80h],rcx`; r15 accesses `+0xc8`/`+0xa8`, not the 0xb8-byte CTextManager); `0x14fd00000..0x14fd10000` only unrelated stack/generic copy pairs, loader `0x14fd082d0` never touches `+0x80`; `.xcode` checked 0 hits.
- Ctor `0x14e2181d0` sets `q[+0x80]=NULL` (`0x14e21820d 45 31 F6 xor r14d,r14d`; `0x14e2183d2 4C 89 B3 80 00 00 00 mov [rbx+80h],r14`; also `+0x88=0`, `w[+0x90]=0xFFFF`, `+0x94=0`, `+0x98/+0xa0/+0xa8=0`, `b[+0xb0]=1` at `0x14e2183d9..0x14e218404`).
- The only allocator/init of the 0x68-byte language object type is `0x14e22a0b0` (`0x14e22a0d4 B9 44 B8 72 5B mov ecx,5B72B844h`; `0x14e22a0d9 03 0D BD B7 47 06 add ecx,[0x1546a589c]` = `0x68`; `0x14e22a0df call 0x144f1cbf0`; init `0x14e22a0ec..0x14e22a144`: string at +0, map at +0x20 via `0x1430c8950`, `+0x10=0`, `+0x18=7`, `dword[+0x60]=-1`; inserted **only** into map `+0x40` at `0x14e22a142` -> `0x14e430990(rsi+0x40,...)`; loader `0x14fd082d0` fills that object's map `+0x20`, using `texts_%hs.xml` or whole-file `texts_english.xml` at `0x14fd083c7..0x14fd083d8` when absent); it never touches `+0x80`. Map destructor `0x1430c6c40` destroys 0x68-byte objects of map `+0x40` (`0x1430c6c73..91`), so `+0x80` is not a plain alias.
- `0x1436e4500` (map insert) has only two callers: getter at `0x143006080` (`lea rcx,[rsi+0x20]` on `q[+0x80]`, raw `0x143006071 48 8D 4E 20 ... E8 7B E4 6D 00`) and XML text callback `0x1436a3b20` at `0x1436a4034` (`0x1436a402f 48 8D 54 24 70`, call with `t3+0x20` of parser target). No function copies a language map into `q[+0x80]`; who sets it non-null remains **UNKNOWN/protected** (blob `0x14e218423` 15357 B is obfuscated, tool reports only `0x14e218492` reached; not proven to touch the manager). So `+0x80` may only ever hold cached `"{0:08X} missing."` markers at runtime, or real fallback texts from a protected writer — not proven from plain or readable code.
- Slot 11 (`+0x58`) thunk `0x143005cc0` -> `0x14e21a320` raw: `0x14e21a320 48 8b 81 a0 00 00 00 mov rax,[rcx+0xa0] / cmp [rcx+0x98],rax / je +9 / movzx edx,word ptr [rax-2] / 0x14e21a334 E9 C7 CF DE F4 jmp 0x143007300 / ret` — takes the last u16 of vector `+0x98..+0xa0` and reloads that language into map `+0x40`; no `+0x80`.

## Job 83: how Anno 117 keeps the picture from standing still for a shader it meets for the first time (2026-12-27, installed exe raw `code`/`short`; subagent + own `code` re-reads of `0x142387707/2f/44`, `0x1423853ac/3ae`, `0x14237c3cd/3d5`, `0x1423865b2/5d7/617`, `0x142386404`, `0x142390fba..fd4`)

- **Old leads marked in place above (job 83, 2026-12-27):** confirmed `CheckForPrecompiledShaders 0x1425e0390` only checks/logs missing `.fxo`, no pipelines; `LoadEffectFile 0x1425deb40`; `engine+0x3c5` forces load-now (`0x1425deb97`); flag stored at `CEffectFile+0x156` (`0x1425df1b6`, `0x1425df765`); `CPSOCreatorFS::Execute 0x1423878f0` writes handle/ready (`0x142387974 48 89 01 mov [rcx],rax`, `0x142387980 86 48 15 xchg cl,byte [rax+15h]`; compute/RT `...9d6/9e2`, `...a52/a5e`). **WRONG/stale:** old name builder `0x142385430` is inside `0x142385220`; real builder `0x142386560`. **WRONG:** "pso_cache loaded on demand `0x1423859c0`" — `0x1423859c0` is FNV-1a hash of the RT descriptor (called at `0x14237e8cd`); the library is loaded at **startup** by `0x142386b70` (`0x142390b92`). **WRONG:** old "Save `0x142384c20`" (inside `0x142384a60`) — writer is `0x142385d50` via job `0x1423a1ad0`; old `0x14238fd80` is not a function. **WRONG:** old requests `0x1423b2260/25d0/28a0` — real graphics `0x1423b3700`, compute `0x1423b3390`, RT `0x1423b39d0`. **WRONG/stale:** old apply-check `0x14237b260` (inside `0x14237a260` generated-shader code) — installed apply/bind `0x14237c390` (table `0x145571258`); installed model draw list `0x142625ea0` (old `0x142624d50` lands inside `0x142623320`). Installed shifts: old Execute `0x1423867c0` -> `0x1423878f0`; old LoadEffectFile `0x1425dd9f0` -> `0x1425deb40`; old per-frame pipeline step `0x1423840f0` -> `0x142390eb0` (MT_SHADER slot +0x90, from PRERENDER `0x1422b9220` at `0x1422b9378`); slot +0x80 `0x1425d9ab0` is the shader-file drain/retry.
- **(a) Where built pipelines are kept between starts — one D3D12 pipeline library blob, no per-PSO XML.**
  - **Filename/folder builder `0x142386560`** (1538 B; callers only `0x142385dc7` saver, `0x142386bdf` loader): `0x1423865b2 E8 69 B1 00 FE call 0x140391720` with `"pso_cache"` at `0x145580308`; `0x1423865d7 E8 44 B1 00 FE call 0x140391720` with `0x14543b140`; inserts `"_dx"` at `0x145580320` (6 wide chars at offset 3 via `0x142386617 E8 F4 FE E5 02 call 0x1451e6510`, else `0x1403a9280` at `0x14238662d/642`); appends `"_agsdk"` (`0x145580328`, `0x142386681`/`0x1423866ac`); appends decimal `619` (`0x1423866b1 lea r9,[rbp+29h]`, converter `0x1423866fb call 0x1403b0260` tail `0x148070d80`, append `0x14238674c`/`0x14238676d`); if `0x1424dfc20()==8` appends `"_vil"` (`0x145580338`, `0x1423867b5`/`0x1423867f2`); if `(b[[0x14746f0c8]+0x82] & 1)!=0` appends `"_nouplay"` (`0x14238682f`/`0x14238686b`); folder prefix = wide `q[q[0x14746f5e8]+0xf8]` length `+0x108` (`0x1423868f2 call 0x1403957b0`, `0x14238690e call 0x1403a93d0`); `0x142386952 call 0x1403a93d0` with `".xml"` (`0x14543fc50`); returned `0x142386ae6`. Result `pso_cache_dx_agsdk619.xml` (+ `_vil`/`_nouplay` by the two conditions). The `+0xf8` folder is the shader manager's **`precompiled`** directory, built in `InitDirectories 0x1425db7b0` (base `data/shaders/` at `0x1425dc274/289`, `+0xf8` append `"precompiled"` at `0x1425dc4d6`, separator `0x1425dc588`). **Real file on this PC (own check 2026-12-27):** `C:\Users\vadim\OneDrive\Documents\Anno 117 - Pax Romana\shaders\precompiled\pso_cache_dx_agsdk619.xml`, 46,721,458 B, 2026-12-26 11:04; content `<PSOCache><RD_FX_VERSION>218</><Checksum>16309819115068289753</><Size>46721344</><Data>CDATA[...]` — one blob, zero `<PSO>` tags (the per-PSO `<CachedPSOs>` format is Anno 1800's own file). `0x142386560` has only these two callers, so there is no second per-PSO XML path.
  - **Reader `0x142386b70`** (3442 B), called once during startup init wrapper `0x142390840` at `0x142390b92` (PSO manager alloc `0x142390aff`, ctor `0x142384ca0`, stored `engine+0x5f0` at `0x142390b07`; two job queues `0x142390b2a/b51`; save job object `0x142390b66..b81`): path `0x142386bdf call 0x142386560`; exists `0x142386c57 call 0x1403deaa0`; open `0x142386cdb call 0x1403dcc60`; XML parse `0x1482b2be0`/`0x1482c1f70`, root `PSOCache` (`0x142386d6a..d90`); `RD_FX_VERSION` must be **218** (`0x14238757a jne 0x142387618`); `Checksum` must equal `q[mgr+0xb0]` (`0x14238758c jne`); reads `Size` (`0x1423b3c90`) and `Data` CDATA (`0x142387613 call 0x142244950`); only size guard > `0xffffffff` skips alloc (`0x1423876c3 77 0E`); allocs 32-B wrapper (`0x14238768c call 0x144f1cbf0`), copies blob, calls **`CreatePipelineLibrary`** `0x142387707 FF 90 60 01 00 00 call [rax+160h]`; if ret != 1 retries with `(nullptr,0)` at `0x14238772f 41 FF 92 60 01 00 00`, empty/missing also `(nullptr,0)` at `0x142387744`; stores wrapper `0x14238777c mov [rax+48h],rdi`. The whole library is loaded **at startup**, not on demand.
  - **Writer/save job `0x142385d50`** (2059 B), run by 16-B job at `mgr+0xa8` (vtable `0x145571f10`, slot +0x10 = `0x1423a1ad0`: loads `[0x14746f2a0]+0x5f0`, `call 0x142385d50`, clears busy byte with `xchg`): `0x142385d99 je 0x142386503` (skip if library `mgr+0x48==0`); `0x142385dad jne` (skip if `(engine+0x81 & 0x10)!=0`); path `0x142385dc7 call 0x142386560`; write mode `0x142385e30 mov dword [rbp+10Ch],2`; open `0x142385e41 call 0x1403dcc60`; root `PSOCache` (`0x142385f1b`); `RD_FX_VERSION` text `"218"` (`0x14238613a..170`); `Checksum` = `q[mgr+0xb0]` (`0x1423863cf call 0x1423b3c90`); blob size `0x1423863df call [rax+58h]`; buffer `0x1423863f2 call 0x14041eea0`; **serialize** `0x142386404 E8 97 0B 61 02 call 0x144996fa0` (`m_PipelineLibrary->Serialize(data, sizeInBytes)`); `Size` `0x142386432 call 0x14042dec0`; `Data` `0x142386462 call 0x142244950`; end node `0x142386485 call 0x14042abe0`; frees/closes `0x140395560`, `0x1403dd4e0`. **Cap/prune: none** in saver or loader — whole file overwritten each save, no per-PSO trimming, no size cap (only 4 GiB loader guard `0x1423876c3`).
  - **Save trigger/frequency:** frame slot +0x90 `0x142390eb0` (after waiting lists idle): `0x142390f71 jne` (`+0x78==0`), `0x142390f80 jne` (`+0xc8==0`), `0x142390f90 je` (`+0xcc==0` skip), `0x142390fa4 jne` (save job busy `[job+8]!=0`), `0x142390fba 48 05 30 75 00 00 add rax,7530h` / `0x142390fc3 72 5F jb 0x142391024` (`[engine+0x320] < [mgr+0xb8]+30000 ms` = **30,000 ms**), `0x142390fc7 xchg al,[rbx+0Ch]` clears changed, `0x142390fcd mov [rbx+0B8h],rcx` last-save time, `0x142390fd4 call 0x1424dfc20`; `0x142390fd9 cmp eax,1 / 0x142390fdc je` (skip if ==1); `0x142390fe8 je`, `0x142390ff1 jne`; sets busy, submits `0x14239101f call 0x140420f40(q[0x1472e65d0], i[mgr+0xc4], job, 0, 0)`. So at most once per 30 s, only when changed and idle.
- **(b) When the pipelines an object needs are built.** **No startup prewarm/precompile job** (only `.fxo` check/logging; library loaded at startup). Requests originate only from `CEffectFilePassFS::CreatePipelineStateObjects 0x14237d720` (310 instr; string `rd3d::CEffectFilePassFS::CreatePipelineStateObjects` at `0x14557f908`, `0x14237d83e`), reached from pass vtable entries `0x145571248` -> `0x14237c2b0` (166 B) -> `0x14a61a4f0` (198 B) -> `0x14237d720` at `0x14a61a584`, and `0x145571278` -> `0x14237ca80` (36 B) -> `0x14237d720`; also high/protected `0x150d74475` -> `0x14a61a4f0`. So per pass, on demand. `0x14237d720`: kind-7 -> graphics request `0x1423b3700` at `0x14237db5e` with load-now byte `b[q[q[pass+0x10]+8]+0x156]`; kind-8 -> `0x14237e2f0` at `0x14237da46` -> RT `0x1423b39d0` at `0x14237e90e` (key hash `0x1423859c0` at `0x14237e8cd`); kinds 0/1/3/5 -> `0x14237dd00` (568-B desc via `0x1548651d0`, `0x14237f2e0`, `0x14237f9f0`, `0x144989d90`) -> compute `0x1423b3390` at `0x14237df3f`. **Cache vs build:** request funcs look up record in `mgr+8` (`0x140b5d640` at `0x1423b3746`); ready record returned as-is; new/not-ready with load-now==0 -> 24-B record (`+0x14` kind, `+0x15` ready) + 80-B item (`+0x48` kind) pushed on ring `mgr+0x58` (`0x1404233c0` at `0x1423b3999`). Graphics build `0x142385480`: name `"%llX"` from `0x144e49200` (`0x142385509`), library lookup vt10 (`0x14238553b`): **hit = existing pipeline returned, no compile**; miss = `0x14499b830` creates (`0x142385582`) and library vt8 stores (`0x14238559e`). Variants already in the loaded pso_cache blob hit; new ones compile async and are stored in the library for the next save.
- **(c) What is drawn while a pipeline is not ready — nothing, no wait, no stand-in, no older level.** Apply/bind `0x14237c390` (table `0x145571258`): `0x14237c3b1` shader+0x10 null -> 0; `0x14237c3c7 je` record null -> 0; `0x14237c3cd 41 0F B6 46 15 movzx eax,byte [r14+15h] / 0x14237c3d5 0F 84 91 02 00 00 je 0x14237c66c` ready byte 0 -> 0; `0x14237c3db 49 83 3E 00 cmp qword [r14],0 / 0x14237c3df je` null pipeline -> 0; returns 1 at `0x14237c66b` else 0 at `0x14237c680`; caller skips that pass for the frame. Model draw list `0x142625ea0` (24 direct callers `0x1422ae2c0`...): null record check `0x1426260a7`; `0x1426261b5 if b[q[v9+0x10]+0x15]==0 goto 0x142626458`; `0x1426261c9 q[v9+0x10]==0 -> skip`; `0x1426261d3 q[q[v9+0x10]]==0 -> skip`; skip target `0x142626458` advances (`0x142626463 -> 0x1426260a0`). Skipped entries draw nothing until ready.
  - **confirmed 2026-12-27** (checks, read again in the installed exe): `0x14237c3bc..0x14237c3df`: no pipeline, not ready (`+0x15`) or none made: nothing is drawn with it.
- **(d) How many at once, which threads, blocking.** `0x142390eb0` calls `0x142385220(q[mgr+0x5f0])` at `0x142390f18` each frame. `0x142385220`: **max 16 jobs/call** (raw `0x1423853bd 49 83 F8 10 cmp r8,10h`, `0x1423853c1 jae`), **max active 3 × [engine+0x7c] = 192** (`0x142385332 mov ecx,[rax+7Ch]`; `0x142385335 lea edi,[rcx+rcx*2]`; `0x1423853ac 3B C7 cmp eax,edi`; `0x1423853ae 0F 83 A7 00 00 00 jae`); pops item pointers from ring `mgr+0x60` (head `+0x70`, count `+0x78`, mask `+0x68`), batch submit `0x140420c10(q[0x1472e65d0], i[mgr+0xc0], &ptrs, &count)` at `0x142385456`. Worker runs `mgr` vtable slot +0x10 = `0x1423878f0` (`rd3d::CPSOCreatorFS::Execute`, string `0x145580378`): calls `0x142385480` (graphics, kind 1) / `0x144996b10` (compute, kind 0) / `0x144997030` (RT, kind 2) by `byte[item+0x48]`; writes record ptr and ready byte (`0x142387974 48 89 01`, `0x142387980 86 48 15 xchg cl,[rax+15h]`; compute/RT `...9d6/9e2`, `...a52/a5e`), decrements active `mgr+0xc8` at `0x142387b80`, sets `mgr+0xcc`. Two queues via `0x148266f30`: `i[mgr+0xc0]=0x148266f30(engine,1,1)` at `0x142390b2a` (pipelines), `i[mgr+0xc4]=0x148266f30(engine,1,-1)` at `0x142390b4c` (save). Worker thread group is **UNKNOWN** (engine job system `[0x1472e65d0]`). **Load-now sync subset:** only when pass shader `+0x156` set (`LoadEffectFile` arg6=1, or `engine+0x3c5==1` during `UpdateEngineSettings`; set `0x1422bb230`, cleared `0x1422bb3ab` per docs): new record built directly on calling thread (`0x142385480` at `0x1423b3912`, compute `0x144996b10` at `0x1423b35cc`, RT `0x144997030`); already-queued item removed from ring (`0x14a740b20` at `0x1423b351b/[0x1423b3878]`) and `Execute` on calling thread (`mgr.vt2` at `0x1423b3886`/`0x1423b3529`); if jobs active waits queue `mgr+0xc0` via `0x140420b80` (`0x1423b37fc`/`0x1423b349f`). No timing measured; first-ever create blocks the caller inside `0x14499b830` plus queue wait.
  - **confirmed 2026-12-27** (checks): the library from the file, else an empty one (`0x142387707..0x142387744`); looked up before anything is built (`0x14238553b`); written again at the earliest 30,000 ms after the last time and only when something changed (`0x142390fa6..0x142390fc7`, `0x142386404`); 16 for each call (`0x1423853bd`) and a limit under way (`0x1423853ac`). That this limit is 192 rests on the value 64 of `[engine+0x7c]`, which is set while the game runs: INFERRED. Not read again: the draw list `0x142625ea0` and the load-now cases. [PROVEN, 2026-12-28 (job 92): 64 is a constant written in the engine constructor `0x1422ac0c0` at `0x1422ac13c C7 41 7C 40 00 00 00 mov dword ptr [rcx+7Ch],40h`; the constructor stores its object into global `0x14746f0c8` at `0x1422ac249 48 89 0D 78 2E 1C 05 mov qword ptr [14746F0C8h],rcx`; `0x142385220` does `0x14238532b mov rax,[14746F0C8h]`, `0x142385332 mov ecx,[rax+7Ch]`, `0x142385335 lea edi,[rcx+rcx*2]`, compare `0x1423853ac 3B C7 cmp eax,edi` / `0x1423853ae 0F 83 A7 00 00 00 jae 0x14238545b`. See Job 92 below.]
- **UNKNOWN / not found (job 83 Anno 117):** exact virtual call site/timing of pass entries `0x145571248`/`0x145571278` (effect-completion `0x1424e8bd0` calls pass `vt4` vs first draw); no global prewarm found; whether compute/RT builders `0x144996b10`/`0x144997030` also use the pipeline-library lookup/store; thread group of queues `+0xc0/+0xc4`; meaning of `0x1424dfc20()` (1/8; `_vil` suffix, save skip) and of `engine+0x81 & 0x10` skip bit; record-map eviction/pruning; old 49/35/87 LoadEffectFile call-site counts not re-counted today; no timings measured.

### Job 92 (Anno 117): how many shader pipelines are made at once in the background (the "192" of job 83) (2026-12-28, installed exe raw `code`/`short`; 1800 comparison in `docs/anno1800/engine/resources/ANNO1800-STREAMING-MAP.md` Job 92)

- **(a) Where the limit is set in the Anno 117 exe and its value.** `0x142385220` reads it every call: `0x14238532b mov rax,[14746F0C8h]` (engine object), `0x142385332 mov ecx,[rax+7Ch]`, `0x142385335 lea edi,[rcx+rcx*2]` = **3 × i[engine+0x7C]**; compare `0x1423853a5 mov eax,[rbx+0C8h]` (active count), `0x1423853ac 3B C7 cmp eax,edi`, `0x1423853ae 0F 83 A7 00 00 00 jae 0x14238545b` (stop starting more). `[engine+0x7C]` is **a constant typed in the exe, not a setting and not a processor count**: the engine constructor **`0x1422ac0c0`** (1066 B; called once at `0x140466513` in `CGClientWindow` rendering setup `0x140465c80` — raw `0x140466510 mov rcx,rax` / `0x140466513 E8 A8 5B E4 01 call 0x1422ac0c0`) writes **`0x1422ac13c C7 41 7C 40 00 00 00 mov dword ptr [rcx+7Ch],40h`** (64 decimal) and stores itself into global `0x14746f0c8` at `0x1422ac249 48 89 0D 78 2E 1C 05 mov qword ptr [14746F0C8h],rcx`. So the limit is **3 × 64 = 192** active pipeline jobs. The only other writer of `[0x14746f0c8]+0x7C` found is the render-command replay handler `0x1422c0ae0` at `0x1422c14b0 48 8B 05 11 DC 1A 05 mov rax,[14746F0C8h]` / `0x1422c14b7 89 48 7C mov dword ptr [rax+7Ch],ecx` (a replayed render command can set it; not a shipped setting); teardown `0x1422ac530` clears the global at `0x1422ac64a 4C 89 25 77 2A 1C 05 mov qword ptr [14746F0C8h],r12`. Old `ANNO117-ENGINE-MAP.md` call-site `0x140466443` is **WRONG, 2026-12-28**: today `0x1422ac0c0` is called once, at `0x140466513`.
  - confirmed 2026-12-28 (`checks`): read again in the installed exe: `0x14238532b..ae` (three times `[engine+7Ch]`, compared with the active count), `0x1422ac13c` (40h), `0x1422ac249`, the one caller `0x140466513`, the other writer `0x1422c14b7`, the count down `0x142387b80`. Not read again: (c).
- **(b) The same place in Anno 1800 (comparison, each game from its own exe):** see `docs/anno1800/engine/resources/ANNO1800-STREAMING-MAP.md` Job 92. Dispatch `CPSOCreator12::Tick 0x141d51410` (called from `0x141d57d80` at `0x141d5806f`) computes the same shape **3 × i[[0x1462d7748]+0xDC]** (`0x141d5179b mov rax,[1462D7748h]`, `0x141d517a2 mov ecx,[rax+0DCh]`, `0x141d517a8 lea edi,[rcx+rcx*2]`, `0x141d517ab mov eax,[r15+80h]`, `0x141d517b2 cmp eax,edi`, `0x141d517b4 jae 0x141d518e1`). In 1800 the field `[CRenderEngine+0xDC]` is a hardcoded **1**: settings-block ctor `0x1400dce70` writes block+0xD4 = 1 at `0x1400dcf30` (`C7 81 D4 00 00 00 01 00 00 00 mov dword ptr [rcx+0D4h],1`), copied by `CRenderEngine::Create` `CopySettings 0x141c402e0` at `0x141c403ea` into engine+8+0xD4 = engine+0xDC; runtime command opcode 0x18 `RENDERENGINE_SET_SHADER_INITS_PER_FRAME` writes it at `0x141c46a79` but no sender was found. So 1800 limit = **3 × 1 = 3** PSO jobs under way (and 1 shader finalize/frame by the same field at `0x141e981ac`), while 117 = 3 × 64 = **192** (and 64 shader files/frame at `0x1425e1000`).
- **(c) What waits when the limit is reached (Anno 117).**
  - **The frame loop does not wait; the queued requests wait.** `0x142385220` is called per frame by slot `+0x90` `0x142390eb0` at `0x142390f18` (from PRERENDER loop `0x1422b9220` at `0x1422b9378`). At `i[mgr+0xC8] >= 3 × [engine+0x7C]` the `0x1423853ae jae 0x14238545b` branch returns at once: no blocking, no sleep, no submission. Up to 16 jobs are started per call (`0x1423853bd cmp r8,10h` / `0x1423853c1 jae 0x14238541b`); each popped item decrements ring count `q[mgr+0x78]` (`0x1423853ed`) and increments `i[mgr+0xC8]` (`0x142385401 lock inc dword ptr [rbx+0C8h]`); the batch is submitted via `0x140420c10(q[0x1472e65d0], i[mgr+0xC0], &ptrs, &count)` at `0x142385456`. Workers run `CPSOCreatorFS::Execute 0x1423878f0` and decrement active count at **`0x142387b80 F0 FF 8E C8 00 00 00 lock dec dword ptr [rsi+0C8h]`**. Requests made while 192 are active stay in the pending ring at `mgr+0x58` (blocks `+0x60`, mask `+0x68`, head `+0x70`, count `+0x78`; pushed by the request functions, e.g. graphics `0x1423b3700` -> `0x1423b3999 call 0x1404233c0`) and are started on later frames as active drops below 192.
  - **What one sees:** passes/model draws whose pipeline is not yet ready are skipped each frame (job 83 (c): bind `0x14237c3cd/3d5` ready byte `+0x15==0` -> 0, caller skips pass; draw list `0x142625ea0` at `0x1426261b5` skips when `b[q[v9+0x10]+0x15]==0`, `0x1426261c9`/`1d3` skip null record/pipeline). Nothing is drawn with it; no stand-in, no older level, no wait.
  - **Load-now path is the only wait on pipeline jobs:** with pass shader `+0x156` set (force load, during `UpdateEngineSettings`/`LoadEffectFile` arg6), request `0x1423b3700` builds immediately or removes an identical queued item from ring `mgr+0x58` and executes it on the calling thread (`0x14a740b20` at `0x1423b3878`, `call qword ptr [rax+10h]` at `0x1423b3886`); if the key exists but is not ready and not queued, and `i[mgr+0xC8] != 0`, it calls `0x140420b80(q[0x1472e65d0], i[mgr+0xC0])` at `0x1423b37fc`, which waits on the queue's done flag (`0x140420b80`: loop `0x140420bc0..bdb` with `0x6b9d868(...,10)` = 10 ms waits) until the active jobs finish. Normal requests never take this wait.
  - **pso_cache save also waits:** `0x142390eb0` submits the save job only when `q[mgr+0x78]==0` (`0x142390f71 jne` skips), `i[mgr+0xC8]==0` (`0x142390f80 jne`), changed byte set, save job idle, and >= 30,000 ms since last save (`0x142390fba..fc7`).
- **Old marks (job 92, 2026-12-28):** job 83 line `INFERRED` for 192 is now **PROVEN** (see above and the mark at the end of the old sentence); `0x142385220` 16/call and 3× field confirmed raw; old `0x1423b2260/25d0/28a0` remain WRONG as in job 83.


## Job 286 — Anno 117: how an asset setting group reaches the code that uses it (subagents 117/list/class/refute + parent 2026-12-31)

Scope: Anno 117 only, installed `Anno117.exe` (`anno_research 117 short/code/bytes/refs/callers/class/schema/about/tag`). Addresses ≥`0x1478ed000` marked **(protected part)** (user word 22:50/23:15: everyone may read; instruction-level high confidence, semantics medium-high). 1800 half in `docs/anno1800/engine/data-loading-speed.md` Job 286.

### (a) The lookup `0x142a91a10(store=asset+8, out, &u16 number)` — 335 B, open part

- Starts `48 89 5C 24 08 57 48 83 EC 40 49 8B F8 4C 8B DA 4C 8B C9 48 85 C9 0F 84 9F 00 00 00 80 79 28 00`. **1102 direct callers** (541 open, 561 protected; no table/vtable use; one call site per caller), `refs 0x142a91a10`. Returns `rax=out`. Read-only on store; never reads asset+0x40.
- **Store layout at `asset+8`** (proved by lookup, `0x142a91760`, `0x142a948b0`, `0x142a947d0`): `byte [store+0x28]` kind: `0` inline, `1` sorted vector, `-1` moved-from (recognised `0x142a947d0` at `0x142a94842..57`); other kind → `0x1403a7a90` (49-B assert/throw) + `int3`. Kind 0: `u16 keys[3]` at `+0,+2,+4`; `qword valuePtr[3]` at `+8,+0x10,+0x18`; `qword count` at `+0x20`. Kind 1: `begin=q[+0]`, `end=q[+8]`, `cap=q[+0x10]`, entries 16 B `{int16 key +0; 6 pad; qword valuePtr +8}`, count `(end−begin)>>4`. `0x142a91760` find-or-insert (681 B) appends inline while count<3; on 4th key (`cmp rcx,3; jae` `0x142a917be..c2`) builds sorted temporary (binary insert `0x140bced70`), converts store via `0x142a947d0` (`0x142a919bd`) and calls `0x142a948b0` (474 B sorted insert/get returns `&entry+8`). Valid kind 0 always count≤3.
- **Result struct `LookupResult` (32 B + kind byte +0x20):** kind 0 (`0x142a91a36..c9`): linear `i=0..count−1`, `(u16)[arg3]==(u16)[store+i*2]`; hit out `{+0=i, +8=store, +0x10=key word, +0x18=q[store+i*8+8], +0x20=0}`; miss `{+0=3, +8=store, +0x10=0, +0x18=0, +0x20=0}` (`mov qword [rsp+20h],3` at `0x142a91a63`); extra branch count>3 puts `w[store+6]`/count at +0x10/+0x18, UNKNOWN/unreachable in valid state. Kind 1 (`0x142a91ad5..b58`): signed-int16 **lower_bound**: `n=(end−begin)>>4`; `lo=begin`; while `n>0`: `h=n>>1`, `p=lo+h*16`; if `(i16)[p] < (i16)key` then `lo=p+16; n=n−h−1` else `n=h`; after loop `found = (lo!=end) && ((i16)key >= (i16)[lo])` (code `lea rax,[r8+0x10]; cmp r8,rax; jne` always-taken redundant; with lower_bound = signed equality); miss → `lo=end`; writes only `out+0=lo`, `out+0x20=1` (+8/+0x10/+0x18 not written; stale stack). **No such group never null:** returns miss descriptor (kind0 index 3; kind1 end pointer/kind1); getters turn into null pointer. Null store jumps to kind check which derefs `[rcx+0x28]` → not usable (no caller passes null; proven oddity).
- **Every second form:** `0x142a91b60` (124 B, only caller factory `0x1429c8720` at `0x1429c8755`): end/not-found descriptor for store without search (kind0 same miss layout; kind1 out+0=[store+8] end, +0x20=1); `0x142a91200` (75 B): compare two descriptors (0 equal/1 different: kinds must match; kind0 equal iff same store ptr +8 and index +0; kind1 equal iff same entry ptr +0); `0x142a911d0` (44 B): descriptor → 16-B slot record (kind0 → `&out+0x10` key+value; kind1 → out+0 entry ptr value at +8); `0x142a91180` (8 B) `return q[arg1]!=0`; `0x142a91be0` (11 B) `return (q[+8]−q[+0])>>1`; `0x142a91760` find-or-insert; `0x142a947d0` convert/move to kind1 (sets kind −1, frees old); `0x142a948b0` kind1 sorted insert/get; `0x142a90570` (296 B) sibling lower_bound over **8-B** `{int16 key; int32 value}` sorted vector `(end−begin)>>3` (binary search `0x142a90594..d3`, returns `v1+4`), used on `asset+0x38` in factory (`0x1429d1051`), not the 16-B property store.
- **Name table/factory:** registrar `0x143ad9d00` (33,497 B open; caller `0x143acece0` at `0x143acfe84`) calls `0x140b8ff00(...,"Properties"@0x145687e00,&s_50,4)` at `0x143ad9d51`, then 1057 chained `0x143ae8d00(prev,"<Name>",&number_local)` (`0x143ae8d00` 170 B loads `i[arg3]` via `mov r8d,[r8]`, `0x140e788b0`, `0x140b8fe20`); helper also used by 7 other `"rdgs"` enum registrars (excluded). **1057 entries, numbers 0..1056 (`0x420`), no gaps/duplicates**; full TSV in job286_list scratch (number, name, string VA, call VA); 729 RFX raw `0x143adf6ac`/`0x143adf6b6` (`bytes 0x14563df68 = "RFX\0"`). Factory `0x1429c8720` (39,380 B) switches on 16-bit ordinal 0..0x420 (1057); `0x1429d2100` builds ordinal map `[0x1472eef20]`; values reader container slot 1 `0x1429d24d0` lowercases tag, looks up ordinal `[0x1472eef20]`, calls `0x1429c8720(container,ordinal)` at `0x1429d2601`, stores result `0x142a91760(container+8,&ordinal)` at `0x1429d2622`, calls property slot 1 `vt1(vt1,arg2)` at `0x1429d2656`; factory starts with `0x142a91a10` + helpers `0x14291200`/`0x142911d0`; whether first path reuses cloned property or always builds new NOT fully read (UNKNOWN). Ten+ checked examples: Position 1, Standard 2, Text 3, ObjectFilter 6, ComponentLocation 7, LocationFilter 9, ActionList 290, ModuleOwner 346, Villa 367, Street 424 raw `0x143add07b mov dword [rbp+5B4h],1A8h`, RFX 729; plus 338 Blocking, 364 TileConnector, 403 Mesh, 410 Pausable, 854 Factory7, 857 FreeAreaProductivity, 859 LogisticNode.
- **Shipped tags via readers:** note `0x1429d24d0` lowercases XML tag names to find ordinal; name table gives canonical group names.

### (c) Class of a group (Anno 117) and layering order

- **Class table family:** Trailer `0x1456688f8` 9 slots, **936 tables like it** (`differ 0x1456688f8 0x145649ef0 0x14564a080 0x14564a170 0x14564a498` → only slots 0,1,3,8 differ; 2,4,5,6,7 identical). Base table `0x145687aa0` (9 slots, 1077 tables like it): slot0 `0x1426f4a30`, slot1/3 `0x144f36f50`, slot2 `0x140394bf0` no-op, slot4–7 `0x140392b10` false, slot8 `0x140394c00` return 0.
- **Trailer table slots:** 0 `0x142894bb0` destructor (writes own table; frees vectors `+0x30`,`+0x18` via `0x1427a1570`; base table; `if(arg2&1) 0x14072bba0(this)`); 1 `0x142894cf0` (2749 B) reader: first `arg1.vt3(arg1)` at `0x142894d20` (`48 8b 01 ff 50 18`), then `0x1428957b0(this)` base-property helper, then tags TrailerType +0x10 word, TrailerCount +0x14 int, TrailerMiddlePartCfgVariations vector +0x18, TrailerEndPartCfgVariations +0x30, Stiffness +0x48 float; 2 stub; 3 `0x142894c10` (215 B) inherit-from-base: helper reads `[this+8]` owner, `[owner+0x40]` base container, calls protected getter `0x14c5485b0` (Trailer 421=0x1A5, **(protected part)**) on base else base's base; found copies word/0x10, int/0x14, vector +0x18 (`0x1427a76f0` count `(end−begin)>>4`), vector +0x30, dword +0x48; none zeroes; 4 `0x1403d4d70` true; 5–7 false; 8 `0x142895850` (183 B) clone: `0x144f1cbf0(80)`, `[new+8]=arg2`, `[new]=0x1456688f8`, copies fields/vectors/0x48; returns new. Ctor `0x142894b80` (44 B; factory call `0x1429cbe11` inside `0x1429c8720`): `q[+8]=arg2`, `q[0]=0x1456688f8`, zeroes `+0x18..+0x40`; size 0x50 = **80 B** for Trailer (each class own size; 1800 Walking 168 B). Container class vtable `0x145687af0` 5 slots (0 `0x1429c7650`, 1 values reader `0x1429d24d0`, 2 `0x1404c2a80`, 3 `0x1429c83a0`, 4 `0x1429d26b0`), ctor `0x1429c73d0` (627 B, sets vtable, zeroes map, calls copy `0x1429c76b0`), 0x48 B.
- **Layering order asset start `0x142a2d5f0` (1695 B; called from `0x142a2dc90` at `0x142a2e4eb`):** (1) **Template first**: `0x140402050` reads Template, template map lookup `0x142a30df0(data+0x190,&name)`; if found jumps to `0x142a2d901`, bypassing all BaseAssetGUID/Scenario/Deleted reads. (2) **Only without template**: `BaseAssetGUID` (`0x140402180` at `0x142a2d75a` or child scan); found → clone flag r14b=1, keep r15b=1; not found returns null/dropped at `0x142a2dc1f`. (3) `ScenarioBaseAssetGUID`: found → clone r14b=1, r15b=0, removes old asset GUID `0x142a2f940` at `0x142a2d93e`. (4) `DeletedBaseAssetGUID`: found → r14b=0,r15b=0 (no clone, removes old GUID). (5) Clone/overlay: if clone flag `0x144f1cbf0(72)` alloc 0x48 B, `0x1429c73d0(new,base,1)` at `0x142a2d923`; `0x1429c76b0` sets `[new+0x40]=base` at `0x1429c76df`, first pass calls slot4 `[vtable+0x20]` at `0x1429c78a3`, second pass calls slot8 `ff 50 40` at `0x1429c7c21` to clone each property into new container; then if container exists checks tag `Values` (`0x14042b7a0` at `0x142a2d977`) and calls container slot1 `v41.vt1(v41,arg2)` at `0x142a2d98d` = `0x1429d24d0` overlays own tags over clone; each reader starts `vt3` before first tag read (`0x142894d20` / `0x142894d75`). (6) **Lists (Trailer reader `0x142894cf0`):** presence check `0x14042c1b0(arg2,"TrailerMiddlePartCfgVariations")` at `0x142894df0`; if present **clears inherited vector** via `0x1427a0e70(this+0x18)` at `0x142894dfd`; then reads list `0x14042b7a0(arg2,tag,0)` at `0x142894e1b`; tag absent → keeps vector copied by `vt3`; items accept `Item`/`Item ` prefix (`0x14045ec80`), check `VectorElement` at `0x142894f08`; if present read `InheritedIndex` (two parser modes `0x142894f8e`/`0x1428950d6`): index < base vector count → copy base item `base+0x18+index*16`; out of range → `0x142894950()`; no VectorElement uses default item `[0x1474bba20]`; chosen source item copied (`0x140bc4e40` or append `0x1427ac360`), then item reader `0x1428948a0` reads child tags over it (`0x1428951dc`). Second list repeats clear/presence pattern `0x14289526a..295`. **Refutations:** template+base both applied false; own-tags-first false (clone `0x142a2d923` before Values `0x142a2d98d`, vt3 first); getters walk base false (`0x142a91a10` never reads +0x40; base pointer +0x40 used only at load by slot 3).
- **Note 1800 same pattern** (own 1800 doc): template first skips GUID tags; clone 0x141fea4e0/0x141fea4b0; own tags overlay; lists clear when tag present (old note; 117 clear call proven in Trailer reader).

### (d) Typed getter vs every other caller (Anno 117)

- **Getter signature:** single-purpose function (`rcx`=object whose `+8` is store; fixed getter ignores rdx; generic takes number in rdx). Steps: `mov eax,IMM16` → word stored at `[rsp/r11+8]` (open getter `0x1429dacf0` for 2: `mov eax,2` / `home_8=2` at `0x1429dad0f`; protected `0x14c54cd10` 424: `0x14c54cd23 b8 a8 01 00 00`, word `0x14c54cd2f`; protected `0x14c4ec090` 346: `0x14c4ec0a3 b8 5a 01 00 00`; generic protected `0x14c2880e0`: `home_10=arg2` at `0x14c2880e7`, 318 B); `call 0x142a91a10(obj+8,&desc,&key)` (`0x1429dad18`, `0x14c54cd38`, `0x14c4ec0b8`, `0x1429d...`); fallback (~200 B identical open/protected): read `b[store+0x28]` and `b[desc+0x20]`; build store's own miss descriptor (kind0 index3/store ptr; kind1 end `[store+8]`); compare kinds + both-miss identity (kind0 same store+index; kind1 same entry ptr); if both miss return 0; else kind0 `q[desc+0x18]`, kind1 `q[entry+8]`; other kind `0x1403a7a90`. Result: **group-object pointer or 0**. Protected 424 getter hides sentinel 3: `mov edx,[0x14de11014]; sub edx,0x489C050C` at `0x14c54cd53..59`; `[0x14de11014]=0x489C050F` → 3.
- **Tell getter from other caller:** getter body only steps 1–3 (no loop/field reads), size ~314–330 B (open 314 B; protected 314/318/330 B with junk), called direct or via 5-B `E9` stub; callers store/handle returned pointer opaque. **Consumer without getter:** larger function inlines fallback and loops, key still compile-time word in stack slot: open `0x14271b4a0` (519 B, key 910 MovementUpgrade) loops asset pointers, calls `0x142a91a10(q[v5]+8,&s_98,&home_8)` at `0x14271b52a`, inlines fallback, reads fields `f[q[v15+8]+0x3c]`, `+0x40`, sums `v6 + f[v5+8]*f[value+0x3c]`; siblings open `0x1428a7e70` key 917 UnitUpgrade, `0x14292f1b0` key 892 FactoryUpgrade, `0x14295eac0` key 888 HealthUpgrade (all 519 B same shape, different field offsets); protected copies `0x14c1ca7d0` key 911 MaintenanceUpgrade (519 B), `0x14bb90ed0` key 917 (532 B). Told apart by ~520 B + arithmetic/field use instead of returning pointer. **Factory/loader callers (dynamic key):** factory `0x1429c8720` `home_10=arg2` at `0x1429c8725`, passed `&home_10` at `0x1429c8748`; parsed word `0x1429d26b0` passes `&home_18` with `home_18=w[v17+0x40]` (`0x1429d2601..261d`); `0x1429da860` obtains slot record ptr `v9` and passes `w[v9]` pointer as key.
- **Number storage forms before call (arg3 always pointer to u16; lookup reads only 2 B):** (1) immediate word stored to stack (`mov eax,IMM16; mov word [..],ax` / `home_N=IMM`) — fixed getters and constant consumers; (2) function argument copied to stack word (`home=arg2`) — generic getter/factory; (3) word loaded from data/record field into stack word/pointer (`w[v17+0x40]`) — loaders/readers; (4) pointer to existing record word (descriptor slot `v9` first word key) — generic map helpers. All 1102 uses are direct calls.

### (f) Protected part: same lookup, getters and consumers

- **No second lookup:** `0x14c54cd10` **(protected part, 328 B, key 424)** and `0x14c4ec090` **(protected part, 328 B, key 346)** are instruction-for-instruction same logic as open `0x1429dacf0` (314 B, key 2), only prologue/epilogue/junk differ. **561 of 1102 lookup callers are protected** (`0x14b..`–`0x14c..` up to `0x151..`), 541 open (start `0x1427..`). Both getters (~314–330 B) and 519-B consumers were relocated (open `0x14271b4a0` 910 vs protected `0x14c1ca7d0` 911; open `0x1428a7e70` 917 vs protected `0x14bb90ed0` 917 532 B with junk). Protected copies keep same body; protected add junk writes/dead registers (examples `i[0x147d89f38] = 0x7ddb4d55+0x6f6f5df1` at `0x14bb90fa7`; `w[0x156a81c35] = 32372&6047` at `0x14c2a4ebd`; `sub r10b,[0x156a81d78]` at `0x14c54cdac`; `mov r10d,[0x156a81a42]; mov [0x156a81a8f],r10` at `0x14c4ec125/12c`; `q[&s_30+(−0x3c5df00e+0x3c5df01e)+8]` == `+0x10+8` at `0x14c2881f9`).
- **Trampolines:** protected getters reached directly from open calls mostly (`0x14c891c00` key 1043 ← `0x142a2c210`; `0x14c8a4f60` key 1052 ← `0x142a2cd50`; `0x14c2a4e20` key 16 ← `0x1429dbe50`); 424 and 346 have **5-B `E9` stubs in open part**: `0x1429fbc50 E9 BB 10 B5 09` jmp `0x14c54cd10` (called open funcs `0x14285a8f0`, `0x142d10600`, `0x142ee1330`, `0x1432fdd20`, protected `0x14df1d650`); `0x1429f5ad0 E9 BB 65 AF 09` jmp `0x14c4ec090` (called by `0x1437198d0`, 31 callers). Factory case 512 ctor `0x1429b0690 E9 EB 20 8A 09` jmp `0x14c252780` **(protected part)**; reader stub `0x1429b0860 E9 FB 60 8A 09` jmp `0x14c256960` **(protected part)**.
- **Tooling caveat:** protected function-boundary database unreliable for some clean functions (`0x14b956a80` Street ctor 48 B folded into bogus 52 KB `0x14b94ce9d`; `0x14ca23290` AudioTextPool ctor; `0x14b552950` Position ctor) — read with `bytes` and decode by hand.
- **Readers in protected part:** `0x14c256960` **(protected part, 522 B)** = reader of group 512 MeshGraphBalancing (vtable `0x145674020` slot1 `0x1429b0860`→jmp): reads `PerType` and `SingleTileBuildToolOffset` (+0x40 via `0x140402180` at `0x14c256b5a`), and for each PerType entry calls **open** reader `0x1429b04e0` at `0x14c256a4e` with `(v8+0x10,node)`; `0x1429b04e0` (108 B) reads `BridgeLengthMin`→+0 and `BridgeLengthMax`→+4 with `0x140402180`. Protected readers therefore call open helper readers directly; no lookup/getter involved in tag reading. Protected code also calls protected XML close helper `0x1482b6ee0` at `0x14c256a94`/`0x14c256b14`.

### (e) Part of a placed object asked by number — same number space

- 117 uses CGameObject vtable base `0x1457254e0` **slot 2 (+0x10) = `0x14337bc60` (149 B)**, the twin of 1800 slot 3; call at `0x143270dfe` for 364 TileConnector (r8b=1) and `0x143270e21` for 338 Blocking (r8=0). Body: asset `q[obj+0x20]`; `0x1429c72c0(asset,u16 id)` binary-searches `asset+0x38` (8-B `{i16 key, i32 index}`, vector +0x18..+0x20 in that struct), −1 if absent; bounds vs `(q[q[asset+0x38]+0x18..+0x20])>>1`; `block=q[q[obj+0x18]][index*8]`; verification: `rdx=q[[block]+0xB0]` (slot 22), call, compare return with sign-extended id, mismatch→0; returns block or 0. **Third argument dead** (incoming r8b overwritten at `0x14337bc8b`; 1 vs 0 identical). Examples confirmed: 338 Blocking, 364 TileConnector, 346 ModuleOwner, 424 Street, 403 Mesh, 857 FreeAreaProductivity, 859 LogisticNode, 854 Factory7, 410 Pausable. `0x143774f20` at `0x143774f51..76` is NOT this getter: searches global/manager hash map +0x58 for nodes whose `[+0x10]==0x359 (857)` and iterates all component-857 items (different all-objects access path). **Same u16 id space as setting groups** (Numbers from 0x143ad9d00 Properties), though `vt2` returns placed instance block (created by factory) and lookup returns asset-declared setting block; same numbers different containers/lifetimes.

### Address table (Anno 117; (P) = protected part)

| Address | What code does | Finder / bytes | Viewer use |
|---|---|---|---|
| `0x142a91a10` | u16 property lookup store=asset+8; inline ≤3 or sorted lower-bound 16-B entries | entry bytes above; 1102 calls | not used yet; target for map/consumers |
| `0x142a91b60`/`0x142a91200`/`0x142a911d0`/`0x142a91180`/`0x142a91be0` | end descriptor / compare descriptors / descriptor→slot ptr / non-null / vector count | called from factory `0x1429c8720` | factory helpers |
| `0x142a91760`/`0x142a947d0`/`0x142a948b0`/`0x142a90570` | find-or-insert / convert kind0→kind1 mvf / sorted insert-get / 8-B lower_bound for asset+0x38 | calls/cmp `0x142a917be` | container ops |
| `0x143ad9d00`/`0x143ae8d00` | registrar builds 1057 `"Properties"` number→name entries; insert helper | `0x143ad9d51`; `0x143add07b` Street; 1057 calls | name table / research map |
| `0x1429c8720` | property factory by ordinal 0..0x420 (39,380 B) | `0x1429d2601` call; `0x1472eef20` map | class dispatch |
| `0x1429d24d0` | container slot1 values reader lowers tags, looks up ordinal, factory, vt1 reader | `0x1429d2656` | tag reading |
| `0x1456688f8` | Trailer class table 9 slots (0 dtor,1 reader `0x142894cf0`,2 stub,3 base copy `0x142894c10`,4 true,5–7 false,8 clone `0x142895850`); ctor `0x142894b80` 44 B; size 80 B; 936 tables | `slots`, `differ` | generated property readers |
| `0x145687aa0` / `0x145687af0` | base class table 9 slots (1077 tables) / container vtable 5 slots, ctor `0x1429c73d0` 627 B 0x48 B | class | class family |
| `0x142a2d5f0` | asset start layering: template first else GUID/base/scenario/deleted; clone 0x1429c73d0; values overlay slot1; lists clear+InheritedIndex | call `0x142a2e4eb`; bytes above | exact inheritance/layering rule |
| `0x14c54cd10` (P) | getter Street 424 (328 B), hides sentinel via `[0x14de11014]=0x489C050F−0x489C050C=3` | `0x14c54cd23 b8 a8 01 00 00`; thunk `0x1429fbc50` | runtime group getter |
| `0x14c4ec090` (P) | getter ModuleOwner 346 (328 B) | `0x14c4ec0a3 b8 5a 01 00 00`; thunk `0x1429f5ad0` | runtime group getter |
| `0x14c256960` (P) | reader MeshGraphBalancing 512 (522 B); calls open `0x1429b04e0` per type | stub `0x1429b0860`; call `0x1429b04e0` at `0x14c256a4e` | bridge length reader |
| `0x14337bc60` | component by number on placed object (vtable `0x1457254e0` slot2); third arg dead | calls `0x143270dfe`/`0x143270e21` | placed component by id |

### Gaps / UNKNOWN (Anno 117)

- Lookup/factory second forms: factory first path property reuse vs always-new UNKNOWN; 7 `"rdgs"` enum registrars not extracted; 1057 names complete but no shipped-file census of every name (10+ checked via about/tag).
- Layering/lists: clear call proven for Trailer lists; whether every list reader clears inherited vector and full template/base list merging across all classes not exhaustively checked; 1800 old note "inherited list emptied first" awaiting clear call there.
- Protected part: 561 callers not individually listed; tooling boundary caveat (some clean ctors in giant pseudo-functions); exact semantics of junk writes ignored.
- No viewer code reads these tables yet (`rust/files` asset loader direct tags; `rust/research` map/consumers waits for this).
