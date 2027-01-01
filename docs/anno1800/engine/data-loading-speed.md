# Anno 1800: how the engine makes its data fast

How each engine makes its data fast (2026-12-22; three readers a game, each claim then attacked by a fourth).

The two lists are independent: nothing in one is evidence for the other game. CHECKED = the second reader confirmed the core in raw code or recounted files; CORRECTED = the text here is the corrected claim; INFERRED = the finder's own label, the reason or link is not proven. 117 addresses are of the analysed exe, which is older than the installed one. No timing was measured in either game. Run-time findings of 2026-12-21 (poses, culling, people) are further up.

The other list is in `docs/anno117/engine/data-loading-speed.md`. All systems as one numbered list, beside our Rust program: `managers/ANNO1800-OPTIMIZATION-MAP.md`.

**Loading**

- Archives are memory-mapped whole; a read is a memcpy from the mapping [CHECKED]: At boot every archive named in file.db is opened once with mode flags 0x1001. Bit 0 = read, bit 12 = map. CreateFileW gets flags 0x8000080 (FILE_FLAG_SEQUENTIAL_SCAN + NORMAL). If bit 12 is set, CreateFileMappingW is called with size 0 (whole file, page protection 2 = read only), then MapViewOfFile with access 4 (read), offset 0, length 0. The view pointer goes to file object +0x80. The read method tests +0x80 first and copies from the view; ReadFile is used only when there is no view (loose files). Seek only moves a cursor. No overlapped read was seen in this path: ReadFile is called with a null OVERLAPPED argument. Evidence: 0x14007c8a8 mov r8d,0x1001 then call [rax+0x40]; 0x14007c494 mov dword [rsp+0x28],0x8000080; 0x14007595e bt eax,0xc; 0x1400759b4 call [0x144ec94f8]=CreateFileMappingW; call through 0x144ec9500=MapViewOfFile (access from 0x140075a03 cmove ebp,r14d with r14d=4);
- Each thread has its own cursor per archive, all sharing one mapping [CORRECTED]: Each thread keeps its own file object per archive (handle, mapping, view), but the read position belongs to a temporary copy on the stack made for each read. The copy is made after the archive lock is released, so threads read the same mapping in parallel with no shared cursor. Evidence: 0x14007c899 call [0x144ec95a8]=TlsAlloc; 0x14007f967 call [0x144ec95b8]=TlsGetValue; 0x14007f972 mov ecx,0x98; 0x14007f998 call [0x144ec95b0]=TlsSetValue; 0x14007f9c7 call 0x140075830 (copies +0x58,+0x78,+0x80,+0x88);
- Shipped archive data is stored uncompressed, in path order [CHECKED]: All live files in data0..data33 have stored size equal to uncompressed size: 370,520 files, 0 differ. A read is therefore a straight copy. The inflate path exists (entry flag bit 0, accepts only header 78 01, 1 MiB chunks) and runs on the calling thread; older notes list only 695 map members that use it. Files inside an archive lie in almost perfect path order, so the _0/_1/_2 levels of a texture and the files of one building are neighbours. Evidence: work/engine/scan/rda-index.tsv (1,076,562 entries, highest archive wins, deleted removed): dds 160,374 / 39.2 GB, fxo 56,832 / 9.2 GB, ctt 52,547 / 3.6 GB, tmc 26,339 / 2.7 GB, rdm 23,790 / 1.35 GB, compressed != uncompressed 0 in every type.
- One merged index file replaces reading archive directories, and small config files live in it [CHECKED]: maindata/file.db holds the final path -> (archive number, position, sizes, flags) for all archives. Patch order is already resolved in it, so 38 archives are opened without parsing their directories. Lookup is a tree split at path separators. Files with flag 4 (resident) are copied from a RAM buffer: base +0x3f0 plus position, no archive access. Flag 8 = deleted, refused. Resident live files: 2,910 .ifo, 1,866 .cfg, 497 .fc, 5 .bfg = 5,278 files, 40.4 MB. Evidence: 0x140077148 test dil,8; 0x140077152 test dil,4; 0x140077158 mov rdx,[rcx+0x3f0]; 0x140077195 add rdx,rbp; 0x140077198 call memcpy. Counts from rda-index.tsv (block flag 4, live). file.db 589,185,296 bytes on disk.
- Loading has three stages: one read thread, worker jobs, then the main thread [CORRECTED]: The three stages are right. Of 32 owner classes, 8 allow Process on any Base worker. 19 use the shared empty Process, and one more (0x141e913c0) only reads a byte and returns. The Base pool has min(3, cores) threads only if the job system's threading byte is on; otherwise 0 workers. Evidence: Thread created at 0x141f76ded call 0x1400b0c20 on 0x1462bd3d0; body 0x140087900 (wait 0x140087990, run task 0x1400879d5 call [rax+0x10]); queue push 0x141f7946d/0x141f79474. — confirmed 2026-12-27 (job 71): stages confirmed raw; pool 0x141f769f0->0x1400c8fb0 mode word hardcoded 0x101 at 0x141f76a7a (no engine.ini setting; pool byte +1 = 1); Base = min(logical CPUs,3) raw 0x1400c9098..a6; read thread 0x141f76ded call 0x1400b0c20 on 0x1462bd3d0, body 0x140087900, push 0x141f79474 call 0x1400875e0.
- Main-thread finishing has no general time budget; limits exist per data type [CHECKED]: The per-frame pump handles every finished request until the queue semaphore is empty (WaitForSingleObject with timeout 0). There is no count or millisecond limit in that loop. Limits sit in the owners instead: the texture load queue moves on at most 3 items per call; texture upgrades allow at most 5 in flight and only inside the memory budget; on-demand island mesh pages (.tmc) allow fewer than 3 in flight. A blocking load waits in the same pump and sleeps between tries. Evidence: 0x141f77e5f xor edx,edx / 0x141f77e61 call [0x144ec9448]=WaitForSingleObject / 0x141f77e67 cmp eax,0x102 / je exit; caller 0x14033ccce with rdx=0. Textures 0x141e377b6 cmp ebp,3 / jge. Upgrades 0x141decead cmp rax,5 / jae and 0x141decee8 cmp rcx,[rbx+0xf8]. — confirmed 2026-12-27 (job 71): pump 0x141f77dd0 called at 0x14033ccce with rdx=0, WaitForSingleObject [0x144ec9448], no count/ms cap; 0x141e377b6 cmp ebp,3; 0x141decead cmp rax,5; no shared frame ms budget found in 1800 (search NOT FOUND; 7 ms is 117 only).
- The value 0x70/0x60 in load requests is a flag set, not a priority; reads run first in, first out [CHECKED]: The 6th argument of the request function is flags. Bit 0 = wait for the result, bit 1 = suppress the handler-wide wait flag, bit 2 = load directly on the calling thread, bit 3 = the request owns its buffer (always set), bit 4 = skip two owner notifications. Bits 5 and 6 were not decoded. The 7th argument must be below 4 and is stored at +0x78; no reader of it was found, and the job's own priority method returns 0. The read thread's queue has a sorted list as well, but resource requests pass key 0 and use the plain first-in first-out list. 0x141f781d0 is release/cancel: it looks up the owner in a map and sets a cancel flag; Evidence: 0x141f784ce movzx r12d,[rbp+0xb0] / cmp r12b,4 / jae reject; 0x141f784e0 esi=[rbp+0xa8]; 0x141f784ed test sil,4; 0x141f78509 or esi,1; 0x141f78519 or esi,8. Job slot 4 = 0x140068c00: xor eax,eax / ret. — confirmed 2026-12-27 (job 71): flags raw 0x141f784ed test sil,4; direct 0x141f785d8 call 0x141f78c80; async 0x141f787da call 0x141f79320 -> 0x141f79474 call 0x1400875e0; queue key 0 FIFO, nonzero key sorted tree +0xf0 (0x140087653..716).
- Textures load small first, then upgrade in the background within the budget [CORRECTED]: For streamable textures, with the global streaming bit on and quality option 0 or 1, the engine first loads the coarsest available file up to _2. Later it requests the file of the chosen quality level (the full _0 only at option 0), with fewer than 5 upgrades pending and only inside the memory budget. The global bits are on as shipped, only `DisableTMMU` takes one away, and the default description of a texture sets the streamable flag (PROVEN 2026-12-27: `managers/ANNO1800-OPTIMIZATION-MAP.md`, "How a texture and a mesh begin"). Evidence: 0x141ec1891 mov edi,2; 0x141ec188b mov ebx,[rax+0x180] (quality option); file-exists bytes 0x141ec18a7 and 0x141ec192e movzx ecx,[rax+rbp+0x38]; request in 0x141ec0ee0 with flags 0x72 (decompiler); — confirmed 2026-12-27 (job 71): 0x141ec1877 test byte [rax+0xd0],1; 0x141ec1891 mov edi,2; scan loop 0x141ec18a0; caller 0x141ec0ee0 -> 0x141ec1109 call 0x141f78490 flags 0x72; upgrade gate 0x141dece80 (0x141deceb1 cmp rax,5; budget check 0x141decee8; request 0x141decfca flags 0x62).
- DX12 textures are copied on a worker straight into upload memory [CORRECTED]: The read thread first copies the file from the archive mapping into a normal buffer. A worker then copies it once more into a buffer from the pool at +0x4a0 (probably a staging pool, INFERRED), for files up to 300 MiB. If no pool buffer is free, the job queues itself again. The main thread only records the later GPU copy. Evidence: Ready 0x141d5acab cmp eax,0x12bfffff; 0x141d5acb2 mov rcx,[rcx+0x4a0]; 0x141d5acbc call [rax+0x18]; test rax / return 0. Requeue 0x141fbf289 jne, 0x141fbf2b1 call 0x1400ca070. Copy 0x141d5ad42 / 0x141d5ad48 jmp memcpy. — confirmed 2026-12-27 (job 71): Ready 0x141d5ac90, 300 MiB guard 0x141d5acab cmp eax,12bfffffh; pool +0x4a0; copy 0x141d5ad48 jmp 0x1443d82b0; worker job is 0x141fbf250, WRONG: old name 0x141fbf240 is ret inside 0x141fbf1d0; worker then calls [owner+0x70] -> 0x141ebd710 parses DDS on the worker (0x141ebd80c call 0x141db9090); main thread 0x141d5ad50 only pushes pending entries to mgr+0x4b8; admission round 0x141d5b340 (0x141d5b3c1 sub r14,1400000h, used+size <= budget-20MiB 0x141d5b3f6..fc), submits job 0x141d5b564 (body UNKNOWN).
 [WRONG in part, 2026-12-27 (`checks`): the worker job reads no DDS; the DDS reader 0x141db9090 runs in the upload job 0x141d5ae30 (at 0x141d5aee0) on the queue Background. See ANNO1800-STREAMING-MAP.md, job 71, (b).]
- Configs are cached by path hash and load together with a precomputed twin file [CORRECTED]: A .cfg request is normalised (lower case, / separators) and looked up in a hash table with 64-bit FNV-1a, so each config is loaded and parsed once and then shared. For a new config the engine queues two files: X.cfg and X.bfg. The object becomes ready only when both have been handled (bits 1 and 2 in +0xa0). CORRECTION: As stated, but the two done bits are in byte +0x14 of the config object used as the request key. Each bit is set when its request is finished, without checking whether the file was found, so a missing .bfg does not block the config. Evidence: 0x141e59210: hash multiply 0x100000001b3, table masks +0x78/+0xb8, .cfg -> .bfg replacement, two calls to 0x141f78490 at 0x141e599bc (type 0) and 0x141e59ac3 (type 1); 0x141e5a810 sets bit 1 / bit 2 and calls ready when (x & 3) == 3 (decompiler control flow);
- PreloadConfigs: building configs are fetched one at a time while the renderer is idle [CHECKED, INFERRED]: engine.ini option PreloadConfigs (settings record +0x30, default 1 according to older notes) switches on a preload manager. It keeps a queue of config paths, taken from a global list when no session is running, or from the asset records of the participant's buildings in another mode, and a set of paths already done. Each update it asks the renderer for its load state (message 0x116). When nothing is outstanding it sends one new path to the renderer as message 0x66 (OBJECT_PRELOAD), which calls the normal config loader. It pauses in one session state. Evidence: Option test proven: 0x140758bfa mov rax,[0x1462bc270] / 0x140758c01 cmp byte [rax+0x30],r15b. Rest from decompiler: 0x140758bd0 (queue +0x60, outstanding +0x80, done set +0x70), 0x141c5b4b0 (0x116), 0x141c597c0 (0x66), handler case 0x141c4a446 -> 0x141c60e30.
- Two shader caches: shipped compiled effects and a per-user pipeline cache [CORRECTED]: 56,832 compiled .fxo effects ship in data/shaders/cache, named by three 32-digit hashes, so no HLSL compile is needed for those variants. In addition pso_cache.xml in the user's shader folder keeps finished D3D12 pipeline states. New pipelines are looked up by a 64-bit key in a live table with a use count. CORRECTION: As stated, but pso_cache.xml is rewritten only when at least 10 seconds (10,000 ms), not 10,000 frames, have passed since the last save. Which entries are cut first was not verified. Evidence: rda-index.tsv: 56,832 .fxo, 9.2 GB, all in one folder. 0x141d57d80: add rax,0x2710 / cmp rcx,rax / jb, string 0x1451f8628 pso_cache.xml, job submit. 0x141d53b80 cmp [rbx+0x78],0x640 and cmp rbx,0x5dc; read cap 0x141d51e90 cmp [rsi+0x78],0x640. — confirmed 2026-12-27 (job 71): 56,832 .fxo; startup PreCreate 0x141d57a40 -> 0x141e97d00 and pso_cache.xml load 0x141d51e90 cap of 1600 entries (0x141d52312 cmp [rsi+0x78],640h), prune to 1500 (0x141d53cba cmp rbx,5dch); save wait 0x141d5811b add rax,2710h (10,000 ms); effects first use 0x141e98e30 (flag bit0 inline 0x141e98f16 call 0x141e9ca70 else job 0x1400ca070), finalized drained in 0x141d57d80; PSO miss direct 0x141d51b53 call 0x141d534c0 / ready byte 0x141d51b5b mov byte [rdi+54h],1, or job 0x141d51b99 call 0x1400cb2b0; no per-frame cap found.

**Resources in memory**

- One parsed CFG per path; every placed object holds only a light instance that points to it [CHECKED]: CConfigManager keeps two hash maps (at +0x48 and +0x88). The key is the normalised path (lower case, backslash to slash), hashed with FNV-1a 64 over the UTF-16 bytes. On a hit, the already parsed config is used. On a miss, one config object is taken from a pool and one load request is issued. The factory 0x141e571b0(type, config, parent) then makes an instance from a per-type pool and stores only the parent at +8 and the config pointer at +0x10. Meshes, materials and other file data therefore stay in the shared config, and per-object state stays in the instance. Evidence: Raw instance binding: 0x141e58648 `mov [rbx+8],r15`, 0x141e5864c `mov [rbx+10h],r12`. Raw hash 0x141f1af00: 0x141f1af32 `mov r10,0CBF29CE484222325h`, 0x141f1af41 `mov rcx,100000001B3h`, 0x141f1af58 `xor`, 0x141f1af5b `imul`.
- Many users waiting for one file share one waiting list, and only about 500 instances are initialised per call [CHECKED]: If the config is not loaded yet, a new instance is put in a map {config -> set of waiting instances} (+0xc8). The manager's update slot 0x141e56a30 checks which configs report loaded (vfunc +0x20), calls the instance's init (vfunc +0x48) for the waiting ones, and stops when the counter reaches 500 (0x1F4). The rest continue on the next call. If the config is already loaded, the instance is initialised at once (0x141e58790). Evidence: Raw 0x141e56adc `cmp ebp,1F4h` followed by 0x141e56ae2 `jae`; the same compare at 0x141e56b73 and 0x141e56c49. The insert into map +0xc8 is in 0x141e58790 and 0x141e570d0, and removal on delete is in 0x141e58890 (control flow from the decompiler).
- Mesh cache: one model object per path, shared by all configs [CHECKED]: CModelManager 0x141e7da50 normalises the path and looks in an ordered map (+0x88), then in the pending queue (0x141e37a40). Only if both miss does it take a 0x380-byte model object from a pool, initialise it and queue it (0x141e37950). Requests for a mesh that is still loading therefore get the same object. No reference count was found. The map was only seen cleared in the manager's release-all slot 0x141e7d640, so models appear to stay in memory until then (INFERRED). Evidence: Raw calls in 0x141e7da50: 0x141e7de58 `call 141E37A40` (pending lookup), 0x141e7df13 `call 141ED3620` (init), 0x141e7df53 `call 141E37950` (enqueue). Object stride 0x70 qwords = 0x380 bytes is from the decompiler.
- Finished loads are taken over at most 3 per call [CHECKED]: Models, textures and props use the same queue template. A worker job does the file-existence check (0x141e37950 submits it). The consumer 0x141e37750 then walks the waiting map and moves at most 3 entries per call before starting the next stage for them. Each queue has its own limit. Evidence: Raw in 0x141e37750: 0x141e377b6 `cmp ebp,3`, 0x141e377b9 `jge`, 0x141e377e7 `inc ebp`; next stage call 0x141e37880 `call [rax+10h]`. Users: model slot 0x141e7d980, texture lookup 0x141ebca50, prop lookup 0x141e913d0 (decompiler and xref). — confirmed 2026-12-27 (job 71): 0x141e377b6 cmp ebp,3 / jge 0x141e37848; worker job 0x141f23df0 -> 0x141e37b10 existence probe.
- Mesh data goes to the GPU as shipped, one vertex and one index buffer per submesh, then the CPU copy is freed [CHECKED]: 0x141ed45d0 creates one '(ModelVB)' and one '(ModelIB)' per submesh from the file bytes. The stride comes from the file's vertex descriptor and the index size from the table at 0x1454daf50. Nothing is repacked and there is no single shared big vertex buffer. After upload both CPU arrays are freed, unless the path contains 'rail', 'bridge', 'channel' or 'splinemesh', whose vertices are kept. Evidence: Raw: 0x141ed4855 `mov r12,[rcx+98h]` with 0x141ed4997 `call r12` (VB), 0x141ed4ae7 `mov r15,[rcx+0A0h]` with 0x141ed4c22 `call r15` (IB), both on the buffer manager [0x1462bc810]. — confirmed 2026-12-27 (job 71): main-thread pump -> owner 0x141e7e880 -> 0x141ed3b70, .rdm reader 0x142397ba0 called at 0x141ed3bc5, VB/IB builder 0x141ed45d0; no worker job and no per-frame cap found in 0x141ed3b70.
- Block pools for almost every small engine object [CHECKED]: One pool template is used across the renderer. Objects are allocated in blocks and all put on a free list; taking one is a pop. Each object stores its index in the active list, so release is a swap with the last active object plus a push on the free list, with no search. An offline pattern scan found 175 block allocators: 100 use 64 objects per block, 11 use 512, 7 use 2048, 3 use 1024, 1 uses 4096 and 1 uses 16384. Another 44 use 4 and may be false matches. The largest is the prop pool with 16384 objects of 0x98 bytes. CConfigManager has pools per config and instance type; Evidence: Prop pool raw 0x141f197cd `mov qword ptr [rdx],4000h`, 0x141f197dd `mov ecx,260008h`, 0x141f1980a `mov edx,98h`, 0x141f1980f `mov r8d,4000h` (0x4000*0x98+8 = 0x260008). GPU buffer wrapper pool 0x141d7240d `mov qword ptr [rdx],200h`, 0x141d7244a `mov edx,140h`.
- Per-thread scratch memory in 2 MiB blocks, emptied in one step [CHECKED]: CTempAllocatorInternal gives each thread its own current block, reached through thread-local storage at 0x1590. An allocation is an add and a compare. When the block is full, the thread takes the next 2 MiB block from a shared list, or allocates one if none is left. Requests above 2 MiB are allocated separately. 0x141c412f0 resets everything: the block counter goes to 0, oversize blocks are freed, every thread's block is cleared, and the 2 MiB blocks are kept for reuse. The only direct caller found is the animation pose blend 0x14239a920, which takes bone count x 64 bytes from it. Evidence: Raw 0x141c72c50: 0x141c72c63 `mov r15d,1590h`, 0x141c72d31 `lea rax,[rcx+rbp]`, 0x141c72d35 `cmp rax,[rdi+10h]`, 0x141c72d57 `cmp rbp,200000h`, 0x141c72e48 `mov ecx,200000h`.
- Dynamic GPU data goes through big, permanently mapped upload rings [CHECKED]: Each D3D12 context gets one upload buffer used as a ring: context 0 gets 400 MiB, context 1 300 MiB, contexts 2 and 5 160 MiB, context 3 40 MiB, others 100 MiB. An allocation aligns the head, wraps at the end and fails if the space is still in use; constant buffers use 256-byte alignment. Space is handed back through a queue of (fence value, position) entries. Shader-visible descriptors are also split per context: 300,000, 80,000 or 30,000. Evidence: Sizes raw in 0x141d69df0: 0x141d69f15 `19000000h`, 0x141d69f0c `12C00000h`, 0x141d69efa `0A000000h`, 0x141d69f03 `2800000h`, 0x141d69eca `6400000h`; state 0x141d69ed2 `0AC3h`.
- Deleting is safe during loading: a pending request is cancelled, not waited for [CORRECTED, INFERRED]: Release never waits. A request that is still queued or loading only gets a cancel flag; it is still read and processed, and the main thread then calls the owner's discard method (+0x38) instead of Finalize. A request already processed but not finalised is removed at once. So it saves main-thread waiting and the finalize step, not the disk read or the worker time. Evidence: Decompiled control flow of 0x141f781d0: lookup in the map at +0x90, flags at +0x41 (still open) and +0x42 (cancelled). Direct callers: 0x141e5cae1 (config release 0x141e5c300) and 0x141ec15df (texture release 0x141ec12c0).

**Frame and shipped files**

- Far objects are merged per 16 m grid cell into one mesh and one draw [CORRECTED]: Objects sit in an octree: 8 children per node, path-compressed, root 4096 units, smallest cell 16 units. Only level-0 cells can be clustered. A cell uses its cluster when dist^2 > ClusterStart^2 and dist^2/zoom <= ClusterView^2. Crossfade: margin = cell*0.7*sqrt(2). CORRECTION: As stated, except: object fade-out depends only on distance and does not wait for the cluster to be ready in this function. Beyond ClusterView neither the cluster nor lists 0 and 1 are drawn. Lists 0 and 1 are still walked for specially flagged objects when the cluster's +0x64 bit 0 is set. Evidence: Root: 141dbd51a movss xmm3 = 4096.0, 141dbd522 movss xmm2 = 16.0, call 0x141d10490. Decision 0x141d136d0: 141d13732 cmp dword ptr [rbx],0; 141d1375f movss xmm0,[rdx+0xa4] + comiss; 141d13776 divss [rax+0x6f8]; 141d1377e comiss xmm0,[rdx+0xac];
- Each cfg ships a baked far version in a .bfg file [CHECKED]: The .bfg beside a .cfg holds LowPolyData: one merged mesh for the whole object, plus one tiny embedded colour/alpha image (1,360 bytes) and one gloss/metal image (680 bytes) per texture set. All 7,598 texture sets have exactly these sizes. The cluster builder uses this data instead of the full model. The same file holds the baked occlusion and irradiance probe grid, which is 72% of all bfg bytes. Evidence: 7,786 .bfg files read, 3,706 with LowPolyData; 7,849 of 7,886 have a cfg with the same name. Ratio from 1,120 matched files: 165,801 low-poly against 1,402,922 LOD0 triangles, props not counted.
- Mesh LODs are baked files, and small meshes use tight vertices [CORRECTED]: LODs are separate _lodN.rdm files. Median triangles for LOD0-4 are 505/351/214/130/72 (mean 1746/1122/660/383/192). Each level keeps a median 0.67, 0.58, 0.50, 0.455 of the previous one, while draw groups stay about 1.4 per mesh. The main vertex is 24 bytes: half4 position, 4-byte normal, tangent and binormal, half2 UV. CORRECTION: Same finding with these numbers: means 1746/1122/660/365/186; 24-byte vertices 70.2%, 28-byte one-joint 7.2% (2,301 meshes), 16-byte 14.8%, 56-byte 5.1% (152 meshes), 32-byte 2.3%; 24,171 meshes have 16-bit and 1,190 have 32-bit indices; 0 bones in 18,696 materials, 1 in 4,697, 15 or 16 in 32. Evidence: 1,500 random families of the 3,744 with several LODs. All 23,856 .rdm files: 24-byte vertices are 69.6% of vertices, 28-byte one-joint 7.9% (2,349 meshes), 16-byte decal details 14.8%, 16-influence 56-byte 5% (152 meshes), 32-byte vertex colour 2.25%.
- Archives are stored uncompressed, and textures come in half-size copies [CORRECTED]: 370,520 live files in 34 data archives, none compressed; 5,278 resident small files; 160,374 dds, 36.5 GiB (39.2 GB). Bytes per step: _0 21.06 GiB, _1 5.14, _2 1.29, _3 0.26, _4 0.06. Families: 9,315 with 0-4, 8,677 with 0-3, 2,864 with 0-2. Evidence: 373,002 live files: compressed size equals full size for every type and the compressed flag is never set. 160,543 dds, 37.9 GB. Bytes per step: _0 21.6 GB, _1 5.3, _2 1.3, _3 0.27, _4 0.06. Families: 9,321 with 0-4, 8,683 with 0-3, 2,894 with 0-2.
- Props, materials and textures are heavily shared [CHECKED]: Repeated detail is stored as references to a small set of props, and one mesh or texture serves many cfgs. Shared neutral textures stand in where a map is not needed. Evidence: 6,002 graphics cfgs: 49,587 prop placements use 1,968 unique .prp (median 8 per cfg with props, max 435; lightpost_01.prp is in 372 cfgs). 2,231 of 5,592 rdm and 3,762 of 8,672 textures are used by more than one cfg.
- The exe contains a cfg optimizer that merges equal parts [CHECKED, INFERRED]: rd3d::OptimizeCfg inlines nested FILE cfgs, then merges props with equal material and mesh into one mesh with baked transforms for all 5 LODs, and removes redundant transformers. It is called from one place, a property handler, and the result is then written out. That suggests an authoring step rather than game-time work. Whether it was run on the shipped cfgs is unknown. Evidence: Decompiler: OptimizeCfg 0x141df5940, only caller 0x141cc7830 from case 0x12 in 0x141cc7590; OptimizeFileConfig 0x141df5130, OptimizePropContainers 0x141df53a0, OptimizeProps 0x141df4470, merge 0x141df3d90, writer 0x141e5edf0.
- A depth pre-pass runs for terrain, streets, decals, cut-outs, models and props, and props opt in [CORRECTED]: Pass 0x0b registers separate Z pre-pass callbacks for each kind. The main shaders have an EQUAL depth state, so hidden pixels never run the costly material shader. Props opt in through ForceZPrePass; the shader comment says most props have no pre-pass and use LESS_EQUAL. CORRECTION: As stated for props, with ForceZPrePass 1 in 472, 0 in 2,551 and absent in 382 of 3,405 live .prp; the skip bit is set in 5 of 6,001 cfgs. That the other main shaders also use EQUAL was not checked. Evidence: RenderPasses_Register 0x141c389b0: 141c38a4b mov edx,0xb with names loaded at 141c38a35, 141c38a5b, 141c38a7d, 141c38a9c. Callbacks lead to 0x141ed5410 (cut-out), 0x141ed5e10 (model), 0x141f07ce0 (props). prop_simple_pbr.fx sbPropEqual ZFunc = EQUAL.
- Models are drawn in material order; transparent ones are not depth-sorted [CHECKED]: Each pass bucket is a sorted map with a key of (pointer, pointer, bits), material first. All model passes, including both transparent passes, walk that map in order with no distance sort. Before a draw the engine compares the effect with the last one and skips the bind if it is equal. An effect whose pipelines are not ready is skipped for that frame rather than waited for. Evidence: Walk 0x141f1dff0: 141f1e052..141f1e0e3 is the tree-successor loop, 141f1e087 call rsi. Key compare 0x141e11170: 141e111b5 cmp qword ptr [rax+0x20],r9. Users: 0x141ed5c60 (transparent), 0x141ed5ab0 (before water) and the opaque and shadow passes.
- Constants are compared before upload, and model instances go straight into one mapped buffer [CHECKED]: If a constant buffer was already written this frame, the new data is compared with the CPU copy and the upload is skipped when equal. On DX12, models write 16-byte instance records into one per-frame buffer and each batch passes only an offset as a root constant. The other path is limited to 280 instances per constant buffer. Shaders group resources by how often they change: one shared global table, per-context descriptors and per-draw root constants. Evidence: Compare in 0x141d5f4f0 (vtable 0x1451f26b0 slot 9): 141d5f5aa cmp esi,ebp; 141d5f5c0 call 0x1443d8d00; 141d5f5c5 test eax,eax / je. Reading that call as memcmp is inferred. Instance writer 0x141f2a730 (decompiled).
- Pipeline states are cached by hash, built in jobs and saved to disk [CHECKED]: The 656-byte pipeline description is hashed (FNV, pointers replaced by content) and looked up in a map. A miss is created at once or queued as a job object. The list is saved as pso_cache.xml when it has changed and at least 10 s have passed, so later starts can create the states early. The game also ships its compiled shaders. Evidence: 0x141d51900; hash 0x141d53ea0 with 0x811c9dc5 / 0x1000193. Queue path: 141d51b61 mov ecx,0x2a8, 141d51b99 call 0x1400cb2b0; direct path: 141d51b53 call 0x141d534c0. Read at 0x141d51f9c. Save in 0x141d57d80: 141d5811b add rax,0x2710. — confirmed 2026-12-27 (job 71): 0x141d51900, direct 0x141d51b53 call 0x141d534c0, job 0x141d51b61 mov ecx,0x2a8 / 0x141d51b99 call 0x1400cb2b0; save condition 0x141d58111..24 add rax,2710h; cap 1600 0x141d52312; prune to 1500 0x141d53cba. [corrected 2026-12-27 (job 71): 0x1400cb2b0 only inserts the job pointer into the hash set at creator+0x28 (rehash 0x1400cc600 at 0x1400cb2ee; node alloc 0x1443d5968(16) at 0x1400cb336); the jobs are dispatched by 0x141d51410 (call at 0x141d5806f) while creator+0x80 < 3 * [[0x1462d7748]+0xDC] (0x141d517a2..b4), submitted at 0x141d518cd call 0x1400ca070, job 0x141d53300 on queue Background (0x141d57b8b edx=1); 0x141d53300 decrements +0x80 at 0x141d53498; setting +0xDC set at 0x141c46a79, start value UNKNOWN.]
- Cloth has its own detail level, stepped slowly and held under a frame budget [CHECKED]: Target level = 7*(1 - clamp((distance-20)*zoom value/60, 0, 1)), limited by the levels loaded. The level moves by at most 1, and only when a counter that runs 0-7 returns to 0, so once every 8 updates. A cost is then summed over the visible cloths: max(2, int(pow(constant, level)*3 - 1)) times a per-mesh count at +0x180. If the sum exceeds 320,000, every cloth drops one level that frame. A higher level is requested through one job slot at a time. A cloth not seen in the previous frame has its state set up again instead of being simulated while hidden. Evidence: 0x141d88420: 141d88430 inc [rcx+0xc8], 141d88441 cmp eax,8; constants 20.0, 60.0, 7.0 at 141d88483, 141d88490, 141d8849e; mulss [rbx+0x6f4]; 141d88643 lea ebx,[rcx-1] / 141d8864a lea ebx,[rcx+1].
- Animations ship as sparse keys, not one pose per frame [CHECKED]: Each joint track stores only the keys it needs, with times, 32 bytes per key. Tracks in one clip have different key counts. Evidence: 700 random files of the 2,454 .rdm with 'anim' in the path: 667 parsed, 33 hold no animation. 700 records, 18,197 tracks, median 28 joints and 5.7 s. 3,254,990 keys stored against 5,437,728 if dense. No track has only one key.

**Corrections to keep in mind**

- pso_cache.xml save wait is 10,000 milliseconds (10 s), not 10,000 frames: +0x3d0 is written from QueryPerformanceCounter at 0x141c44ce5. The two claims contradicted each other; the 10 s one is right. — confirmed 2026-12-27 (job 71): 0x141d5811b add rax,2710h / 0x141d58121 cmp rcx,rax / 0x141d58124 jb; "frames" is WRONG.
- Cancelled loads are still read and processed. Request byte +0x41 means 'processed', not 'still open'; +0x42 (cancel) is tested only in the main-thread pump at 0x141f77f14.
- Distance clusters: 0x141d136d0 does not keep the single objects visible until the cluster is ready. Object alpha comes from distance only, and beyond ClusterView neither is drawn.
- 19 of 32 load owners use the shared empty Process, not 21.
- Config ready bits are at +0x14 of the config key object (0x141e5a823, 0x141e5a82f), not +0xa0.
- Archive reads use a per-read copy of the thread's file object on the stack; the cursor is not kept per thread.
- DX12 textures are copied twice on the CPU: mapping to a normal buffer on the read thread, then to the pool buffer on a worker. — confirmed 2026-12-27 (job 71): read-stage copy from mapping on read thread, worker 0x141fbf250 copies into pool +0x4a0 buffer 0x141d5ad48 jmp 0x1443d82b0, worker parses DDS 0x141ebd710, main thread 0x141d5ad50 push + 0x141d5b340 admission.
 [WRONG in part, 2026-12-27 (`checks`): the worker job reads no DDS; the DDS reader 0x141db9090 runs in the upload job 0x141d5ae30 (at 0x141d5aee0) on the queue Background. See ANNO1800-STREAMING-MAP.md, job 71, (b).]
- Texture streaming also needs a global bit ([0x1462d7748]+0xd0 bit 0, on as shipped: 0x1400dcf12), and the later upgrade loads the file of the chosen quality level, which is _0 only at quality 0.
- All file counts in the 'frame-and-files' area came from a list that ignored deletions. Correct live totals: 370,520 files, 34 data archives (plus 4 language archives), 160,374 dds, 23,790 rdm, 7,885 bfg, 3,405 prp, 5,278 resident files.
- The census of 175 block allocators was not reproduced; only the individually listed pools are proven.
- Cloth cost uses pow(1.3, level), read at 0x14550da28.

**Quality settings and limits (2026-12-23)**

RAW = instruction bytes read as disassembly. DECOMPILED = read only in the decompiler, store widths not checked again. Numbers marked XOR are hidden in the exe (a stored word XOR a code constant) and were decoded from its bytes. "Settings" is the object behind 0x1462bc5e8.

1. The user's levels: engine.ini is read by 0x140a6f7a0; the preset name is compared at 0x140a70370; 0x140a70580 reads 13 settings for each of six presets and clamps them to the table at 0x1451e3780 (names 0x145f046a0). Largest levels: Water 2, Lighting 3, Shadow 4, Terrain 2, Texture 2, Anti-Aliasing 3, SMAA 1, Shader 2, PostEffects 1, VSYNC 1, Object 4, ViewDistance 4, FSRUpscaling 5. FeedbackQualityLevel is a separate number. DECOMPILED.
2. What a ViewDistance level means comes from `enginesettings/default.xml`, or `extended.xml` when bit 1 of the creation flags is set (0x141c3f7b0). RAW 2026-12-25: that bit is `ExtendedCameraDistance` of "Gameplay - default values" in engine.ini: read to settings +0x140 (0x140a6fb91), `movzx eax, [rdx+140h]` to bit 1 of +0xdd (0x1400e2c9b), copied to the renderer (0x141c404a1), `test cl, 2` picks the file (0x141c3f835). Record reader 0x141c72190, 0x58 bytes a level, distances stored plain and squared.
   **Presets (RAW, 2026-12-25).** 0x140a6ee10 fills them by the jump table 0x140a6f138, 13 bytes each, zeros at first (0x140092240), then FeedbackQualityLevel at settings +0xd0 + 4 x preset. A new game has preset 2, High (0x140a6f254). The levels in the order of point 1; FSRUpscaling is never written and stays 0:

   | Preset | Levels | FeedbackQualityLevel |
   | --- | --- | --- |
   | Low | 0 0 0 0 0 1 1 0 0 1 0 0 0 | 0 |
   | Medium | 1 1 1 1 1 1 1 1 1 1 1 1 0 | 1 |
   | High, Custom | 2 2 2 2 2 1 1 2 1 1 2 2 0 | 2 |
   | VeryHigh | 2 2 3 2 2 1 1 2 1 1 3 3 0 | 3 |
   | UltraHigh | 2 3 4 2 2 1 1 2 1 1 4 4 0 | 4 |

   The game then reads the block of every preset in engine.ini, not only Custom (0x140a6f930). **In Rust:** `rust/files/src/quality/` (`rules_1800.rs`) reads all of this from the installed exe with the instruction bytes checked, and the player's file, which is only read. Checked with one real engine.ini: its UltraHigh block has the levels above.
3. The chosen level is copied whole to settings +0x90 (0x14f8db090, RAW: `imul rax, r10, 0x58`, six moves). So the shipped `LODDistances`, squared, do reach +0xd4 and the LOD selector 0x141e50380.

   | ViewDistance level, default.xml (extended.xml) | 0 | 1 | 2 | 3 | 4 |
   | --- | --- | --- | --- | --- | --- |
   | ViewDistance | 450 (550) | 500 (650) | 550 (800) | 650 (1000) | 750 (1250) |
   | ObjectViewDistance | 375 (450) | 425 (525) | 450 (650) | 525 (800) | 600 (1000) |
   | ClusterStartDistance | 180 | 180 | 190 | 200 | 200 |
   | ClusterViewDistance | 400 (500) | 450 (575) | 500 (725) | 575 (900) | 675 (1125) |
   | MinimumObjectSizeInPixels | 12 | 12 | 10 | 8 | 6 |
   | DClusterCacheSizeFactor | 1.0 (1.2) | 1.1 (1.4) | 1.2 (1.65) | 1.4 (2.0) | 1.6 (2.4) |
   | LODDistances (default.xml) | 0 0 40 110 375 | 0 20 40 130 425 | 20 40 70 150 450 | 20 50 90 180 525 | 30 60 100 200 600 |

4. LOD choice: first level whose squared distance is larger than the camera's; settings +0x80 is the lowest level allowed, +0x84 forces one level, 5 = not drawn; objects smaller than the pixel minimum are dropped (0x141e50380). The size is that of a screen 1080 lines high, whatever the real resolution: 540 / (distance x 0.3936) x scale x size (0x141cbf770, RAW up to the division; 0x141c90dc0 with the longest edge of the bounding box, DECOMPILED). In 0x141cbf770 a part fades in between 1 and 1.3 times the minimum (constants 0x14550ded8, 0x14550d68c, 0x14550d8c8). +0x84 is not a user setting: a numbered-message handler (0x141c46150) loads the settings pointer and stores it (0x141c465b7, RAW); it is command number 0xa. No code that sends it was found (NOT FOUND, whole exe searched for the fixed number). Checked again 2026-12-23: of the 193 places that begin a command on the outgoing queue (+0x70), ten hide the number behind an XOR; the decoded numbers, with four more such places, are 0x2, 0x20, 0x49, 0x4c, 0x57, 0x83, 0x89, 0xa4, 0xa7, 0x132, 0x134, 0x13c, 0x141 and 0x14b, none is 0xa. INFERRED: a leftover. 0x141c6bad0 also sends a number 0xa, but into the reply queue, which has its own numbering.
5. Object setting, LOD floor: Object 0 / 1 / 2 / 3 / 4 gives +0x80 = 2 / 1 / 0 / 0 / 0 (0x14f8da980, RAW, XOR). At the lowest setting LOD0 and LOD1 are never used.
6. Object setting, share of scattered objects: +0x88 = 50 / 60 / 70 / 85 / 100 per cent (0x14f8da980, RAW, XOR). 0x141efd6b0 passes it to 0x141efffd0, which hashes the object's position (first and third number) and keeps the object when hash % 101 <= the percentage. Which props are thinned depends on their file path, not on the `.prp` `Type`: 0x141f06470 (RAW) looks for the words of the table 0x1451f17c0 in the path and stores the first hit at +0x1c: 0 `grass`, 1 `bushes`, 2 `trees`, 3 `rocks`, 4 `quay`, 5 `water`, none = 6. Only grass, bushes, trees and water are thinned (test at 0x141efffdc, RAW); rocks, quay props and everything else always stay. The choice is the same every run.
   The same setting also writes +0x8c = 3.0 / 2.5 / 1.8 / 1.4 / 1.0: the spacing factor of the ground plants the GPU generates (0x141e952a0: radius = +0x8c x the value of the plant record, column step 2 x radius). Their number therefore falls with its square: about 1/9, 1/6, 1/3, 1/2 and all of them. 0x141da0f10 sizes the prop culling buffer from +0x78, +0x88 and +0x8c together. DECOMPILED.
7. Texture setting: Texture 0 / 1 / 2 gives +0x180 = 2 / 1 / 0, the number in the file name `<name>_<n>.dds` (0x141c35170; name built by 0x141ec11f0 with "%ls_%u.dds"). 0x141ec1830 takes that file, or the next lower number that exists. A low setting therefore opens a smaller file; it does not read the big one and drop levels. At 2 the later upgrade to a better file is off (0x141ebc2b0, 0x141ec0ee0). DECOMPILED.
8. Texture memory target: the larger of 30 % of the memory figure the graphics device reports and (3 - n) x 512 MiB + 256 MiB, so at least 1,792 / 1,280 / 768 MiB for n = 0 / 1 / 2; a second mark sits at two thirds (0x141dec590, DECOMPILED). INFERRED: that the figure is the card's own memory.
9. Distance-cluster memory: DClusterCacheSizeFactor x 50 MiB. Above it the oldest clusters are thrown out (0x141e71c50); at most 20 waiting clusters are taken per call, and only with 2 MiB of room or when a counter at [0x1462bc6d8]+0x48 is below 85 % of the number of cached clusters (0x141d12360; INFERRED: clusters in use). DECOMPILED.
10. Shadow setting: +0x108 = +0x10c = 2048 / 2560 / 3072 / 4096 / 5120 and +0x120 = 2 / 2 / 3 / 3 / 4 for Shadow 0 to 4 (0x14f8dcd00, RAW, XOR). PROVEN 2026-12-23: map size and most parts of the sun shadow map; 0x14f9b28a0 copies them to the shadow manager (+0x1e4, +0x1fc). +0x110 = 6 (parts fitted by the shader) and +0x11c = 0.25 on every level.
11. Terrain setting: +0x164 = 75 / 160 / 200 MiB, +0x168 = 15 / 20 / 25 MiB, +0x16c = 0 / -0.15 / -0.3 (0x14f8dd560, DECOMPILED, XOR). INFERRED: caches and a mip bias.
12. Water setting: +0xf8 = 0 / 1536 / 2048, +0xfc = 32 / 64 / 128, +0xf0 = 0.5 / 0.5 / 1.0 (0x14f8dc270, DECOMPILED, XOR). +0xfc is the number of cells along the edge of the grid whose indices 0x141ec6cb0 builds.
13. Lighting setting (0x14f8db900, DECOMPILED, XOR). The shader names come from 0x141e78ef0:

    | Lighting | 0 | 1 | 2 | 3 |
    | --- | --- | --- | --- | --- |
    | +0xe8, clustered shading (off = `DISABLE_CLUSTERED_SHADING`) | off | off | on | on |
    | +0xe9, `HDR_ENABLED` | off | on | on | on |
    | +0xea, `USE_COMPLEX_LIGHTING` | off | on | on | on |
    | +0x124, ambient occlusion (0x141dc28d0; `SSAO_THREAD_GROUPS_X` in 0x141da3ee0) | off | on | on | on |
    | +0x154 / +0x158 / +0x15c / +0x160, its values | - | 6 / 2 / 2 / 0 | 8 / 4 / 4 / 1 | 8 / 4 / 4 / 1 |
    | +0x194, occlusion probe texture (0x141ef8640) | off | off | on | on |
    | +0x195, irradiance probe textures (0x141ef8640) | off | off | off | on |

    PostEffects is one switch: 0x141c35170 sets all six bytes +0x184..+0x189 together, on for level 1 and off for level 0. 0x141d9edb0 turns five of them into bits of the post-effect pass; a set bit switches the effect off (0x141ee7980: flags & ~[+0xfc]). The bit number is the place in the list of shader variables registered by 0x141d9f4c0 (+0x68, 4 bytes each). All RAW except 0x141ee7980:

    | Setting byte | Bit | Effect |
    | --- | --- | --- |
    | +0x184 | 0x2 | `cDof`, depth of field |
    | +0x185 | 0x4 | `cLensFlare` |
    | +0x186 | 0x8 | `cMotionBlur` |
    | +0x187 | 0x20 | `cGodRays` |
    | +0x189 | 0x4000 | `cMirage` |

    CORRECTED 2026-12-23: +0x189 is bit 14 (`bts eax, 0xe`), not 0x100. For +0x188 only the setter was found, no reader (NOT FOUND).
14. FSR draws the frame at 1 / 1.3, 1 / 1.5, 1 / 1.7 or 1 / 2.0 size for levels 1 to 4; levels 0 and 5 stay at full size (0x141c40ce0, DECOMPILED).
15. Only changed groups are applied: each apply function sets its own bit in +0x1b0, and 0x141c42600 asks the managers to react to those bits.

Street life (asset 2002022, reader 0x142212c30):

16. Crowd size by quality: UnitCountFactorByQualitySetting 0.3 / 0.6 / 1 / 1.2 / 1.5, returned by 0x140ee4340 and multiplied with every target count in 0x141888370 (RAW).
17. Upper limits per group: Inhabitants 2750, Productions 2000, Vehicles 750, Tourists 40. The limit counts per area, per area and spawn group type, or per spawn group, by its Category (0x14188a640).
18. Near the limit: only for an area out of view. When less than (100 - DespawnUnitsOnLimitPercent) per cent of the room is left and the group has more than KeepUnitsCount units, DespawnFactor units go at once (RAW for the comparison). At most SpawnFactor units come per call.
19. At most 75 new units per area and tick (MaxUnitSpawnPerAreaPerTick, 0x140ed9390). An area out of view also gets twice the respawn delay, and TargetUnitCountFactor_OutOfFrustum (shipped as 1, so no change).
20. Units of a session that is not shown are removed after 60,000 (DeleteInactiveSessionUnitsAfter; INFERRED: milliseconds).
21. Fade distances per kind (ClippingInfos): animals 15-20 up to 25-30, people up to 100-110, vehicles up to 120-150, by quality level.

Game time:

22. CORRECTED 2026-12-23 (an earlier version said there is no fixed step). The simulation runs in fixed ticks of 100 ms of game time. Each pass of the main loop (NJH::vfunc2 0x1400e4940, clock 0x1462bc248) computes real milliseconds since the last pass x game speed x a second factor (+0x58, +0x88, +0x8c, result +0x48; a set frame rate at +0x90 replaces it with 1000 / rate). `CGameClock::TryToStep` 0x1407241d0 allows a tick only when the tick time +0x78 + 100 is not later than the game time +0x60 + +0x48 (0x140724429..0x14072443c, RAW). **Confirmed 2026-12-30 (job 232):** loop `0x1400e4940`, raw delta `q[+0x58]` × factors `f[+0x88]` × `f[+0x8c]` → `q[+0x48]` (`0x1400e4cb5..ccf`: `q[+0x48]=trunc(float(raw_ms)*f[+0x88]*f[+0x8c])`, fixed rate `1000/i[+0x90]`; corrected refute #13: +0x58 is raw delta, not a factor), gate `q[+0x78]+100 <= q[+0x60]+q[+0x48]` (`0x140724429..43c 7E 0C`), 100 ms tick `0x14072470a`, used step `min(q[+0x48], max(0, q[+0x78]−q[+0x60]+100))` (`0x1400e51d1..51f5`).
23. At most one tick per pass, and no catching up: time beyond the next tick is thrown away (+0x50 is held to +0x78 - +0x60 + 100). So the game slows down instead of piling up work. By arithmetic, speed 1 needs 10 passes a second, speed 2 needs 20 and speed 5 needs 50. The speed is held between 0.1 and 5; the four stored speeds are 0.5, 1, 2 and 5 (0x145e64ed8). DECOMPILED. **Confirmed 2026-12-30 (job 232):** one tick per pass, no catching up, sustained rate `min(passes/s, 10*f[+0x88]*f[+0x8c])` (10/20/50 passes/s at 1×/2×/5×), clamp `[0.1, 5.0]` (`0x14550d580`/`0x14550dc14`). **WRONG, 2026-12-30:** the four-speed table at `0x145e64ed8` is wrong — the table is **6 floats at `0x145e64ed0`** `{0.25, 0.25, 0.5, 1.0, 2.0, 5.0}`, and `0x145e64ed8` (0.5 default) is overwritten in the clock ctor `0x140723de0` at `0x140723f74` from asset 140416 `GameSpeedFeature/SlowdownSpeed` (shipped 0.5).
24. A tick is split into jobs per session (0x1400e92c0) and per area (0x1400dd1d0). Not everything runs every tick: a squad skips its update until 1,000 ms of game time have passed (`ISquad::GameTickSkippable` 0x1418dc630, DECOMPILED). Jobs that skip ticks by counting them (tick number modulo a constant; divisor and test RAW, purpose from the decompiler or from names nearby):

    | Every n ticks | Game time | Function | What |
    | --- | --- | --- | --- |
    | 5 | 0.5 s | 0x1413ef700, 0x141400f00 | INFERRED: first-person walk mode (0x1413ef700 holds the text `FirstPerson Debug Mode`). Both hand a walker's position to 0x140efb530; 0x141400f00, called from `CParticipantManager` 0x1409b7dd0, does so for the other players |
    | 7 | 0.7 s | 0x140d55c80 | start check for the people and animals of an object, spread by object number (13 x number + tick, divisible by 7), FOUND 2026-12-23 (decompiler). Once they run (+0x3b set), they are updated on every call |
    | 10 | 1 s | 0x14084e190 | trade routes, each route on its own tick |
    | 10 | 1 s | 0x1408e4100 | part of the selection manager |
    | 12 | 1.2 s | 0x140d35d70 | command queue of a unit, spread by object number |
    | 15 | 1.5 s | 0x1413f3e10 | same mode, called at 0x1413ef88f: adds circles around the walker, sized by walking speed, to a list of the animal manager (0x140868990 returns it; its class RGP has the texts `HerdGrid` and `Animals`). CORRECTED 2026-12-23, first noted as people. INFERRED: animals nearby react |
    | 20 | 2 s | 0x141881f80 | squad state (class name scrambled), spread by address |
    | 50 | 5 s | 0x140bee7d0, 0x1418c49f0 | part of a game object; part of the squad code |
    | 51 | 5.1 s | 0x1407b60b0 | area object manager, spread by area |
    | 99 | 9.9 s | 0x141b067e0 | a quest condition that counts objects again and compares with the required amount (class table 0x1451d1b70 slot 33, texts `RequiredAmount`, `ObjectFilter`, `BuildingCount`), spread by an id |
    | 100 | 10 s | 0x14099f120 | economy statistics: totals and shares per participant (class table 0x1450f4248, constructor 0x14099c3c0 with the text `EconomyManager`) |
    | 100 | 10 s | 0x1409c5c90 | quest start check, only while a flag (0x200) is set |

    0x1409c34d0 handles one entry of its list per tick instead. The list holds what a whole-exe search for this pattern finds; jobs that keep their own timer, as squads do, are not in it.

25. Jobs with a timer of their own: they compare the time of the running tick (+0x518 of the job, else the clock +0x78 + 100) with a stored time. Times are game time. The comparisons are RAW; the purposes come from names:

    | Waits | Function | What |
    |---|---|---|
    | 0.3 s | 0x14186a2f0 | movement of a walking or driving figure (class WMM, slot 26 through 0x14186ae80): hands its position and a size, longer when it moves, and those of the parts attached to it to 0x140efb530, the same function the first-person walker uses. INFERRED: so that figures avoid each other |
    | 0.5 s | 0x141047590 | next to `CPropertyIncidentResolver::SendSpecialForces`; INFERRED: incident units |
    | 1 s | 0x1418dc630 | `ISquad::GameTickSkippable` |
    | 1 s | 0x142e99660 | decree buttons (text `decreebutton`) |
    | 5 s | 0x141b03fe0 | a quest condition asks `CAreaPathManager::GetOrRecomputePaths` again; between two runs it gives the stored answer |
    | 5 s | 0x1418e0200 | `ISquad::TickRouteState` |
    | 10 s | 0x1413f4140 | renews a stored object list; caller 0x1413f2c30 not read |
    | 20 s | 0x1418de3d0 | `ISquad::TickDefenseTask` |

    The other 13 places with the same comparison were read 2026-12-23. Most do not skip work; they ask how long ago something was:

    | Time | Function | What |
    |---|---|---|
    | 1 s | 0x140beba30 | street figures of a building (class SSL): a waiting entry is dropped when its place in the list 0x140ef6e00 is still open after 1 s |
    | 1 s | 0x1413e2992 | camera (class CJP, presets `Normal` and `Simple`): a factor that follows the time during the first second. INFERRED: a soft start |
    | 5 s | 0x141401270 | first-person mode: for 5 s after the last greeting the other players' walkers are not looked for (callers 0x141400580, 0x141400a00). 0x141400c10 writes the time (0x141400e72, RAW) when an input arrives while a walker near you was marked in the last 100 ms; it also stops the running voice, starts asset 230576 (a spoken line, name `Play_AI_DRYMALE6...`) and alerts the animals there. "Greeting" is INFERRED from the voice line |
    | 10 s | 0x140bef4e0 | street figures (class SSL): an entry with the mark +0x29 adds no new figure until 10 s after the last time |
    | 10 s | 0x140cfa870 | attacker property (id 0x13c): "active in the last 10 s"; asked by `ISquad::TickExploreTask` and 0x140d2e0f0. INFERRED: in a fight |
    | 18 s and 5 s | 0x14086ccd0 | animal manager (class RGP, slot 48): starts one sequence exactly 18 s and another exactly 5 s before the end time of an entry, and drops the entry after it |
    | 20 s | 0x140c04e70 | workforce transfer (`WorkforceTransferManager`): is the next time of this area more than 20 s away |
    | 60 s | 0x140c019a0 | visitors (`VisitorManager`): the same question with 60 s |
    | 90 s | 0x140be8ee0 | visitors (class SSZ): is it less than 90 s since the stored time +0xa8 (written at 0x140be96a7, among others); asked while figures are made and by the walk to an `entrance` (0x1418673d0) |
    | 1 s | 0x14031d6d0 | debug drawing only: fades out a line or text |
    | 10 s | 0x1413b36a0 | debug view only: shows a text for 10 s |
    | 0.5 s | 0x141072e70 | debug text of the military AI only: marks a fresh change |
    | 0.5 s | 0x141491510 | debug text of the construction AI only: the same |

    The search covers only a fixed wait compared shortly after the time is read; waits read from the game data or a stored next time are not in this list.

NOT FOUND: a reader of +0x188 (searched again 2026-12-23: the six functions that read a byte +0x188 without loading the settings themselves, such as 0x141c01554 and 0x141d0e99b, are not called with the settings either; of all functions that load the settings pointer 0x1462bc5e8 only the setter 0x141c35170 names +0x188, while 0x141d9edcd..0x141d9ee04 reads its neighbours +0x184 to +0x187. INFERRED: set but never used), a sender of the forced-LOD command (see 4).

**Finding paths (2026-12-23)**

DECOMPILED in Binary Ninja unless marked RAW. No timing was measured.

1. Two path caches per island (`CPathCacheArea`, held by `CAreaPathManager` at +0x70 and +0x78). `GetOrRecomputePaths` (0x1407bb990) asks the first, the second, or the first and then the second only for the targets the first did not find (last argument 0 / 1 / 2). Every question goes through 0x140210720.
2. A pair of objects is stored once, the smaller id first (0x140210720, lookup 0x14020edf0: hash on the first id, binary search on the second). A path from B to A is the stored path from A to B with a flag "read it backwards".
3. A failed search is remembered with the range it covered (entry +0x58, valid byte +0x5c). A new question with the same or a shorter range is answered "no path" without searching. A stored path that is longer than the asked range is also refused at once. A question without a range searches again.
4. Only the missing targets are searched, all of them in one run from the one start (0x14020f770).
5. Before a search, starts and targets that lie in no common connected region are dropped (0x1408d0680 -> 0x141be95b0: the region number is read per cell and the two lists are compared). When nothing is left, no search runs (0x140c6ea10). So an unreachable target does not make the search flood the island.
6. Two searches on a grid of cells, four directions (table 0x1452a4708 = (-1,0), (1,0), (0,-1), (0,1), RAW), the cost taken from the ground type of the cell entered (64-byte records, +0x28 cost, +0x34 bit 0 passable):
   - without a range: A* with a heap; the estimate is the distance along x plus the distance along y, times 8 (0x140c848d0, 0x140c85580);
   - with a range: a flood without estimate that ends at the first cell above the limit (0x140c84e60, 0x140c8e670). The limit is the range times 12 (0x14020f83e, `mulss` with the float at 0x14550dca4, RAW).
   - A cell that is already in the heap is not improved by a cheaper way found later: both step functions skip cells with one of the two low state bits.
7. The search workspace (0x14f8 bytes, with its heap and cell array) is taken from a list of free ones under a lock and given back (0x140c71010, 0x140c71130). It keeps its memory, only the cells needed are cleared.
8. When the map changes, the changed rectangles are collected and given to both caches together (0x140247520). `OnPathPlannerUpdateFinished` (0x140212370) keeps two kinds of change apart. INFERRED from their use: bit 2 of word +0x10 = cells became free, bit 2 of word +0x14 = cells became blocked.
   - Blocked: only paths whose bounding box touches the rectangle are thrown away.
   - Free: a path is thrown away only when a way through the rectangle could be shorter than it is. The test 0x140213af0 adds the distances from the rectangle to both ends, takes 3 off and multiplies with 2/3. Remembered failures are cleared the same way.
9. Broken paths that somebody has registered a range for are searched again at once, in groups (0x140212ac0): the object with the most broken paths first, and in one run all partners whose range is at least half of the longest one. At most 9,999 runs per object (0x2710). Paths nobody has registered are only removed.
10. A cleaning run every 1,800 ticks (3 minutes of game time at 100 ms per tick, see 22 above) removes the entries of one path table whose key is no longer in use (0x1408cbaa0 -> 0x141bfdd10). The tick is shifted by session number x 3 mod 101, so sessions do not clean in the same tick (0x1408cbdf3..0x1408cbe24, RAW).

Moving units (0x141c0de60, once per session tick):

11. Neighbours are found through a grid with cells of 8 units, filled anew for each movement layer, so a unit is compared with nearby units only (0x141c0f250). The two search radii are 20 or 40, and 60 for a unit that follows a way (0 for others). A cell holds 4 to 16 units; the number is set from the fullest cell of the pass before, and units above it are left out of the test.

More on the points above, traced 2026-12-23 (DECOMPILED):

12. Connected areas (5): every movement layer keeps an area number for each cell. The low 2 bits of a cell are its state (1 = blocked, 2 = free but not numbered yet, 0 = numbered), the bits above them the number. When an island is loaded, all free cells are numbered by flood fill (0x140895610 -> 0x141be1110 -> 0x141be4550). On a layer with the flag +0x38 only the largest area stays usable; the smaller ones are marked as blocked.
13. After a map change only the changed rectangle is rewritten (0x141be1430 -> 0x141be1550 -> 0x141be2330). Then 0x141be5a40 looks at the cells along its border: the longest free stretch keeps its number and passes it to the changed free cells; the other stretches are numbered again by flood fill. Layers with the flag +0x38 use 0x141be6170. Only when the numbers run out (above 0xffffffe) is the whole layer numbered again (0x141be4920).
14. `CPathManager::SessionGameTick` (0x1408cbaa0) does this once per tick, before its other work: it goes through the collected changes (manager +0xc8), skips a rectangle already done in this tick (hash set +0x1d0), rewrites the layers named in its bit mask and then tells the listeners. This is where the rectangles of 8 come from. The list for the path caches is at +0x58 of `CAreaPathManager`; besides 0x140247520, slot 47 of its table (0x1407baa10 -> 0x1407bc5b0) hands it to both caches and empties it.
15. The two caches of 1: `AddTrack` (0x1407baef0), `RemoveTrack` (0x1407bb4d0) and the look-up without search (0x1407bb380) use only the one at +0x70. The game's own debug panel (`CPathManager::vfunc37`, 0x1408cd4a0, RAW) names them: +0x70 is "CurArea (Sync)" (0x1408d02b4), +0x78 is "CurArea (Async)" (0x1408d0308). An entry counts as "Tracked" when its value at +0x50 is not 0, otherwise as "NonTracked". INFERRED: +0x70 holds lasting connections, for example between buildings, and is kept up to date (9); +0x78 holds the answers to single questions, which are only dropped when broken. The names alone do not prove background threads.
16. Single units use a second search, 0x141be4a70, on layers stored as a quadtree. It also compares the area numbers first (0x141be8fe0). Its estimate is (770 x longer side + 330 x shorter side) / 100 in one class (0x141bef410) and (840 x longer + 360 x shorter) / 100 in the other (0x141bf1a80); INFERRED: these units also move diagonally.
17. Who hands the changes to the caches (14): `CAreaGameJob::DoAreaGameTick` (0x1400dd1d0) calls slot 47 of the island's own object (area +0x50) once per island tick. That object first sends out the waiting events and then calls slot 47 of every manager in its list (0x1400e9cf0, list +0x28 to +0x30, RAW). INFERRED: the path manager of the island is in that list. All islands are put into the job system and tick side by side, while the session thread helps and waits (`CSessionGameJob::DoSessionGameTick`, 0x1400e92c0).
18. The skip test 0x1408cb890 means "there are map changes that are not worked in yet". It is true when the list of changes (+0xc8) is not empty and touches the asked movement layer (bit mask +0xd0) or the asked island (sorted ids +0xd8). Then the hand-over waits for a later tick, so a cache is never cleaned against an old map. Two others wait in the same way: 0x1407ac9f0 (street reach of an island; a feature bit also limits it to every 20th tick) and 0x141888fa0 (transporter units).
19. The mode of `GetOrRecomputePaths` (0x1407bb990) says which cache is used. All callers found:
   - 0, only +0x70: fire fighters and other help (0x1407a04b0, 0x141047850, 0x141047fb0), and choosing pairs of buildings by path length (0x140ef29a0, 0x140ef3220).
   - 1, only +0x78: a single yes/no question whether a building is in street range (0x1408ad1c0).
   - 2, first +0x70, then +0x78 for what is missing: creating a moving unit on a path (0x141890e20, 0x1418913b0) and 0x141046ee0.
20. The 20-value average in 0x1408cb990 is a load meter that holds back optional paths (corrected 2026-12-24; an earlier version said that only the debug panel reads the limit).
   - Counted is every path search that is started: the planner counter +0x210 goes up by one at each start, for example just before the unit search 0x141be4a70 (0x1408cc2bc, RAW) and in the building searches (0x141bfcfe0, 0x141c07100, 0x141c07980, 0x141c082d0). The work inside a search is not measured, so a long path counts as much as a short one.
   - Each call of 0x1408cb990 writes average + 5 as the limit for the next one (ring +0xe0) and sets the sum of the running tick (manager +0x3c) back to 0.
   - Five places ask before they start an optional path: 0x140bf1835 (`SSV::vfunc2`), 0x141867771 (`WMB::vfunc26`), 0x14187ae2d (`WMH::vfunc26`), 0x141881150 (in 0x1418810d0) and 0x14188a0df (in 0x14188a080, only when its caller marks the request as optional) (all RAW). Each one first moves the planner counter into +0x3c and ring +0x40, adds one to ring +0x90 (how often somebody asked) and then goes on only when the sum is below the limit. Otherwise it starts nothing.
   - All other searches ignore the limit. They do use it up: after many necessary searches in a tick the optional ones wait. INFERRED: the optional ones belong to moving units that are only decoration.
   - The debug panel of 15 shows the limit as "Allowed Optional Paths" (0x1408cf74a, RAW); a count above its limit is shown in red.

**Assets, texts, sounds, maps, saves and worker threads (2026-12-24)**

What the engine does to handle this data cheaply. DECOMPILED unless marked otherwise; file and asset counts are from the shipped files. No timing was measured.

Assets (assets.xml, 104,190 `<Asset>` elements in the main file, 556 with a BaseAssetGUID):

1. Inheritance is worked out once, while loading. An asset (0x48 bytes) that names a template or base asset gets its own copy of every property of the base (0x141fea8e0: it walks the base's properties, calls slot +0x40 of each to copy it and stores the copy), then its own values are read over it. Reading a value later never goes up to the base. This costs memory and saves time.
2. Assets are found by GUID in a balanced tree (`BAJI::vfunc3` 0x142035620), not by going through a list. `BAJI::vfunc5` 0x142037130 returns a ready list by a small number (0x18 bytes per entry). INFERRED: one list per kind of asset.
3. Properties of one asset: up to 3 are kept in a small array inside the asset and compared one by one; more go into a sorted array with binary search (0x14209ef50). Keys are 16-bit numbers, not names. **[confirmed 2026-12-31, Job 286: lookup 0x14209ef50 308 B; inline mode 0 byte holder+0x28=0 with u16 keys[3] at +0, value ptrs[3] at +8, count q[+0x20], up to 3; sorted mode 1 vector 16-B {i16 key +0, qword valuePtr +8}, lower-bound binary search; other mode aborts via 0x1408418d0; convert helper 0x14209ead0; full section "Job 286" below.]**
4. A scenario does not reload the assets. Its own files are a layer that is put on (0x142046dc0) and taken off again (0x142036440, called by LoadScenario 0x140a69584 and RevertScenarios 0x140a69eb4). Corrected 2026-12-24: 0x142036440 is the taking off, not the putting on.

The asset database (`BAJI`, loader `rdto::CToolOneDataLoader`, used by `rdgs::CGameToolOneDataHelper`). PROVEN in code unless marked otherwise, checked on the shipped files (2026-12-24):

- Files (0x142047740). The shipped game reads `data/config/export/main/asset/` properties, templates and assets; developer mode reads `data/config/game/asset/`. There is no baseassets or audio file as in 117. The steps are in `BAJH::vfunc5` 0x1420481e0, the end in FinalizeLoad 0x1420479f0.
- Layout. `Groups`/`Group` with `FileName`, `GUID`, `GroupType` and `Assets` (0x142034ae0). The GUID is the one of the asset's `Standard`.
- Where an asset starts (0x142034350): `Template`, only without one `BaseAssetGUID`, then `ScenarioBaseAssetGUID`, then `DeletedBaseAssetGUID`. A base that is not in the same piece of the file is also looked for in the pieces already read (+0x56f0).
- Values are read over a copy of the base (0x141fea4b0, 0x141fea8e0). Defaults are in 0x142037d10, `DefaultContainerValues` for the items of a list.
- Lists (for example 0x142051760, sounds 0x1420dcee8). When the tag is there, the inherited list is emptied first, also when the tag itself is empty. Each `Item` starts as a copy of the inherited item `VectorElement/InheritedIndex`, or as the default item without a number or past the end.
- An empty number keeps the inherited value (0x14008b900 writes nothing). An empty text: the reader 0x14008a830 always writes what it got, so INFERRED: the text becomes empty.
- Shipped data: 96,102 assets in the main file, 556 with a base, none with a template and a base. 2,920 empty lists take something away, 2,761 of them quest rewards. Scenario assets files (main file aside): eoy21, scenario02, scenario03 and scenario04, with 278, 327, 344 and 377 `ScenarioBaseAssetGUID` and 115, 15, 1 and 0 `DeletedBaseAssetGUID`.
- NOT DONE in the app: scenario layers. It shows the main game's assets.
- UNKNOWN: the exact handling of a GUID that comes twice in one file (the shipped main file has none), and the middle part of FinalizeLoad, which was only searched for its texts and calls.

Texts:

5. Every language is a file of its own (13 `texts_<language>.xml`). The reader (`0x144027b20`) turns each text from UTF-8 (code page 65001) into the 16-bit form once and stores it by GUID (`0x14402a4c0`), so showing a text needs no conversion. The file-name rule and `TextManager` language path are now decoded (job 46, below).

### Anno 1800 text language and TextManager (job 46, 2026-12-27, installed exe)

All addresses are in the installed `Anno1800.exe`; files were checked in the shipped archives.

- **Shipped files (PROVEN).** 13 files: `data/config/gui/texts_brazilian.xml` (data0.rda, 2,687,148 B),
  `texts_portuguese.xml` (data19.rda, 3,183,639 B), and in data33.rda `chinese`, `english` (8,527,337 B, 58,682
  `<GUID>` entries), `french`, `german`, `italian`, `japanese`, `korean`, `polish`, `russian`, `spanish`, `taiwanese`.
  The engine's language-name table has only **11** entries (ids 0..10), so `brazilian` and `portuguese` cannot be
  selected by this path (UNKNOWN why they ship).
- **Language ids and file name (PROVEN).** `0x144029540` builds the wide path `data/config/gui/texts_%hs.xml`
  (string `0x145499f70`, passed to the FileDB path builder `0x140052fe0` at `0x1440295a4`). The name is table
  `0x1452d0f60[id]`: 0 English, 1 French, 2 Polish, 3 Russian, 4 Spanish, 5 German, 6 Chinese, 7 Taiwanese,
  8 Japanese, 9 Korean, 10 Italian. Guard: `0x144029570 41 83 f8 0a 76 15` (if id <= 10 use it) else
  `0x14402957b..0x144029580 66 41 83 f8 0a 76 09` (else use `w[engine+0x20]` if <= 10); if both are out of range
  it points to `0x14504cb43`, an empty string (`texts_.xml`). `0x144029592` loads the table entry
  (`49 0f bf c0 4c 8d 05 ca 79 2a 01 4d 8b 04 c0`). There is no name for Portuguese/Brazilian in the table.
- **AccountSettings holds the choice (PROVEN).** Settings reader/writer `0x140226670` reads/writes
  `TextLanguage` into word `+0xe` (`0x1402266f2` lea string `0x145070610`, call `0x140245c60` at `0x1402266fc`),
  `AudioLanguage` into word `+0x12` (`0x140226712`), and `SelectedUplayLanguage` into `+0xa`
  (`0x1402266bb`). If a valid SelectedUplayLanguage differs from the current value, `+0xe` and `+0x12` are both
  set to `+0xa` (`0x140228220` region; writes at `0x1402289f7` `66 45 89 65 0e` and `0x140228bf4`
  `66 45 89 65 12` after the table check). `rdgs::CAccountSettings::InitializeTextAndAudioLanguage` is
  `0x1402284b0` (name string `0x145070a80`, AccountSettings.cpp line 1746): it maps a language name through the
  11-entry table (entries at `[0x1462da328] + id*64`, name pointer at `+0x508`) to the id word at `+0xa`
  (`0x1402287c0` writes `66 45 89 75 0a`), falls back to the OS/platform language (`[0x1462bc250]` string at
  `+0x128`, compared with `"[NONE]"`, then `0x142148b90` to convert the locale name), and resolves the audio
  language the same way (`+0x108` string). The same 11 languages are the `Languages` array of asset 2001270
  `GlobalBalancing` (11 x 0x40 bytes from `+0x508`, reader `0x14225baf0`; see `ANNO1800-OPTIMIZATION-MAP.md`
  lines 485-487): `0x1440284c0` reads the name pointer (`0x1440284d2..0x1440284e3` looks up asset `0x1e8976`,
  `0x144028507 48 8b 94 01 08 05 00 00` loads `[id*64 + lang + 0x508]`) and passes it to `0x140069de0`
  at `0x144028572`, which constructs a `std::locale` (bad-name string `0x14504cb68`).
- **Setting a language at run time (PROVEN).** `0x140225ff0` (`SetTextLanguage`): checks availability with
  `0x140727ee0` (`<= 10`, platform/store check, otherwise keeps the old id), logs the chosen language name,
  updates AccountSettings `+0xe` and notifies through `0x14077caf0` (`0x14022617d..0x140226193`).
  `0x140727f90` pushes the live choice to `TextManager`: when the requested word differs from
  `w[[0x1462d5b80]+0x48]` (= `TextManager+0x50`) it stores it at `0x140727ff8` (`66 89 59 20`, `t2 =
  [0x1462d5b80] = TextManager+8`) and calls `0x144029e50([0x1462d5b80]+0x28, old)` = `CTextEngine+0` at
  `0x140727ffc`.
- **TextManager object (PROVEN).** The session constructor `0x1402a4d80` allocates 0xf8 bytes and calls
  `0x140774780` at `0x1402a4f01` (`0x1402a4eeb b9 f8 00 00 00`). Constructor `0x140774780`: primary vtable
  `0x1450d9028` (slots `+0x00 0x140774940`, `+0x08 0x140774a50`, `+0x10 0x14004ee00` = empty, `+0x18 0x140774e10`,
  ...), secondary vtable pointer at `+8` = `0x1450d9018`, global `[0x1462d5b80] = this+8`, name `"TextManager"` at `+0x10`
  (`0x1450c9978`), length 11 at `+0x18`, byte 0 at `+0x20`; a hash/vector state at `+0x30..+0x58`; hash map at
  `+0x60`; the available-language vector at `+0xa0..+0xb0` is filled with ids 0..10 (`0x14077489f..0x1407748e6`);
  at `+0xe8` it allocates a 560-byte object via `0x144025190`. `TextManager+0x30` is the embedded `CTextEngine`
  state (its text maps, active language word at `CTextEngine+0x20`, observers at `+0xa0`).
- **Loading and changing language (PROVEN).** `0x140775930` (slot `0x140774a50`, task `0x140774e10`): rebuilds
  the available id list (loop 0..10 at `0x140775970`, checks the word `[id*64 + langData + 0x520]` and the
  platform gate), sets `TextManager+0x50` to the chosen id (`0x140775ba9 66 45 89 65 50`), calls
  `0x1440284c0(TextManager, id)` at `0x140775bb2` (locale for the chosen language), reloads the text source
  through `0x144028d30(TextManager+0x30)` at `0x140775bbb`, then runs the second text pass `0x144029b80`.
  `CTextEngine`'s active language word `+0x20` is set by `0x144029930` (writes `w[arg1+0x20]`, notifies the
  observers in `+0xa0..+0xa8`, calls `0x144029e50`); reload `0x144028f30` calls
  `0x144029540(engine, path, 0xffffffff)` at `0x144028f60` (the `0xffffffff` selects the current id in
  `engine+0x20`), removes an old source with the same path, allocates a 136-byte text-source object
  (vtable `0x14549a080`, `0x144028fde 48 8d 05 9b 10 47 01` / stored at `0x144028fe5`), parses the XML and keeps
  the source in the engine's list; a language change therefore loads the chosen language's file (proven from
  the selection code; the full reload chain is in `0x144028d30`/`0x144028f30`).
- **XML reader `0x144027b20` (PROVEN).** Root `TextExport` (`0x145499e28`), child `Texts` (`0x1452e5d1c`), repeated
  child `Text` (`0x145066534`), inside each child `GUID` (`0x1450580ec`) and child `Text` (value). The GUID is
  read as `%d` (format `0x145050934` via `0x141e2a370`), the value is converted UTF-8 -> UTF-16 by
  `MultiByteToWideChar(65001)` once and inserted with `0x14402a4c0` into the map at `CTextEngine+0x28`
  (`0x144027fda e8 ...` call, then stores the std::wstring at node+0x18); a GUID seen twice in one file is an
  error (`FindGUIDCollisions`, `0x144028f30`). The shipped English file uses the expected shape
  `<TextExport><Texts><Text><GUID>24921</GUID><Text>...</Text></Text>` (234,733 lines).
- **Viewer impact (PROVEN).** `rust/files/src/catalogue.rs` `sources()` hardcodes
  `data/config/gui/texts_english.xml` for 1800 (line 34; line 40 is the 117 file) and never reads AccountSettings
  `TextLanguage`, GlobalBalancing `Languages`, or any of the other 12 files; so asset names/descriptions always
  appear in English. The viewer needs a chosen language id (0..10) mapped by the table above to
  `texts_<English|French|...>.xml` (and its own setting), not a fixed English file. 117 is a separate engine
  (its own language config, asset 51206 `LanguageConfig`).
- **Checked again in the exe, 2026-12-27: which language is chosen, in which order (PROVEN).** `0x1402284b0`: (1) the text at
  `[0x1462bc250]+0x128`, when there is one (`[NONE]` gives no language; a name that is not in the table gives English, id 0; who
  fills it: UNKNOWN); (2) the language of the store, the word `+0xa` (`0x1402289f7`); (3) when the store names none,
  `TextLanguage` of `engine.ini` in the user folder `Anno 1800/config` (path `0x140a71800`), section `Gameplay - default values`: `0x140a6f7a0` reads it at
  `0x140a6fb76` into `+0x100` of the object `[0x1462bc270]` (constructor `0x140a6d1a0`), `0x1402288d4` takes it from there and
  `0x142148b90` finds its id in the table `0x1452d0f60`. `AudioLanguage` stands beside it (`0x140a6fb8c`, `+0x120`).
- **Where the player's own choice is kept.** `accountdata.a7s` (`0x140a70cd0` joins the folder, `accountdata` `0x1450ffa78` and `.a7s`
  `0x1450ffb60`), written by `0x1402fce70`: it calls slot 21 of the account object (`0x1402fd74c`), and slot 21 of the table
  `0x1450c3898` is `0x1402fc430`, which hands over to AccountSettings `0x140226670` with `TextLanguage` `+0xe`. PROVEN by the
  code; INFERRED that the object at `[0x1462bc250]` has this table. No such file was read: there is none on this PC.
- **A text that is missing (PROVEN).** `0x1440285e0` (texts by GUID, 775 calls) looks through the maps of the loaded sources only.
  If none has it, the text `TextID %d Added` (`0x145499e48`, `0x14402876e`) is made and stored under the GUID (`0x144028788`).
  English does not stand in. Counted in the shipped files: English 58,682 texts, each of the other ten 58,648, so 34 are missing.
  `brazilian` has 21,185 and `portuguese` 23,770: unfinished, which fits that the table has no name for them.
- **UNKNOWN / not decoded further.** Exact role of the availability/platform callbacks (`vt10`/`vt12` on
  `[0x1462bc268]`, `0x14074cbc0` in `0x140225ff0`), the return value use of `0x1440284c0` beyond setting C
  locale, the fields of a GlobalBalancing language entry other than name `+0` and word `+0x10`/`+0x520`, and why
  the Brazilian/Portuguese text files ship though the table cannot select them.

Sounds (Wwise):

6. Sound banks are loaded per region. The region assets have a SoundBanks list each (for example `Region Moderate` and `Arctic Region`), next to one global list (`GlobalSoundbankConfiguration`).
7. Changing the list only moves the difference: 0x14076c9a0 builds the new list and 0x14401eef0 compares it with the old one, unloads banks that are no longer named and loads only the new ones. Banks in both lists stay.
8. Loading does not wait: `LoadBank` is called with a callback (0x14401f350 -> 0x14401f4a0) and a counter (+0x50) of banks under way. A language change (0x1440213f0) unloads and loads banks again after `SetCurrentLanguage`; that it is limited to spoken banks (SoundBankLocalized) is INFERRED.
9. 39 of the 48 sound bank assets have LoadMedia 0. INFERRED: such a bank holds only the events and the sound itself stays in its .wem file (70,997 shipped) until it is played. The place in the exe that uses LoadMedia was NOT FOUND.

Maps:

10. A map has a small companion file. To list or place a map the engine reads only `.a7minfo` (or `mapinfo.info`), not the `.a7m` (0x1411710e0; the name is swapped in 0x141188cf0). 0x141188cf0 can do this at once or through the normal load queue (0x141f78490), chosen by its caller.
11. `gamedata.data` of a map is read whole into memory in one go and parsed there (0x14072f230, `CInOutBinary::ReadFromFile`), not piece by piece from disk.

Saving:

12. Saving has three steps, so the game stops only for the first (0x140a89400): the state is written into memory (0x140a8d7d0; parts meta, header, gamesetup, data); packing runs as a job on the Base worker queue (0x140a91c90, on by default, 0x140aa6de0); when it is done the file is written (0x140a8e330).
13. Packing is zlib at level 9, the highest and slowest (0x141fa6d80; the level is RAW at 0x1401693c2). It can afford that because it is not on the game thread.
14. Autosave: 5, 10, 20, 30 or 60 minutes (AutoSaveIntervals), measured in real time and put off while the queue 0x1462d6820 is not empty or saving is not allowed (0x140a891d0). When the number of autosaves is reached the oldest is replaced (0x1409d40e0).

Worker threads:

15. The pool (0x141f769f0 -> 0x1400c8fb0) has eight queues, each with its own threads and priority, so slow work cannot hold up fast work:

    | Queue | Threads | Priority |
    | --- | --- | --- |
    | Base | processors, at most 3 | normal |
    | Background | 4 | below normal |
    | UI | 1 | above normal |
    | Game | 1 | normal |
    | Network | 1 | normal |
    | AdditionalGame | processors - 4, at least 3 | normal |
    | Render | 1 (the main thread itself) | time critical |
    | AdditionalRender | 4 | highest |

    Processors are logical ones. The total is held to 62 by taking threads from the largest queue (0x1400ca5f0). The numbers and priorities are RAW (0x1400c90dc to 0x1400c9182, table 0x14504d2b0).
16. Threads are not tied to processor cores by default (mask -1). A worker without work takes a job from another worker of the same queue (0x1400cbca0).
17. Waiting is used for work: `DoSessionGameTick` (0x1400e92c0) hands out one job per area and then runs waiting jobs itself (0x1400c9820) until all areas are done.
18. The main loop (0x1400e4940) starts game tick, user interface, network and drawing as separate jobs; only the short exchange of data between them waits for all.

**When each drawing step runs (2026-12-24)**

The list of steps is in `docs/shared/engine/shaders-117-1800.md` ("Render pipeline"). Recounted: 0x141c389b0 has 70 registration calls; the seven shadow steps stand in a loop of four, so 91 steps are registered. The start of every step function was read for its conditions. DECOMPILED unless marked otherwise; no timing was measured.

1. Two gates stand before the steps (0x141c423d0). A whole group is left out unless it was switched on for this frame (+0xd of the group) and its own test (slot +0x28) succeeds. Then each step is left out when its renderer says it is not ready (slot +8).
2. Groups switched on only when needed (slot +0x18 of the group class; group numbers as in the list):

   | Group | Runs only when |
   | --- | --- |
   | 8 reflections, 0x10 ocean | the water manager has water work this frame (list +0x4658 to +0x4660 not empty). So a view without water draws no reflections (0x141dabf90, 0x141dae2b0) |
   | 4 to 7 sun shadow | the shadow manager lists that section (kinds 0x10, 0x20, 0x40, 0x2000 at +0x560, 0x141dad3f0). INFERRED: as many as the Shadow setting asks for (item 10 of the settings). No rule that redraws a far section less often was seen in this function |
   | 0xA local reflections (SSR) | the SSR object exists and its byte +8 is on (0x141dadf20) |
   | 9 wave particles | water setting byte +0xf5 is on and there are such particles (0x141dae410) |

   Groups 2, 0xB, 0xD, 0xE and 0x12 switch on without a condition.
3. Steps then leave early by themselves. Models (all kinds) stop when their list is empty; terrain, streets, cloth, distance clusters, physics, ghosts and decals stop when they have nothing to draw. By setting: SSAO needs +0x124 (Lighting 1 or higher, 0x141dc28d0), physical waves +0xf5 (0x141ec5540), water effects +0xf4 (0x141d1ba30).
4. The screen analysis for the shadows (0x141dc1350) runs only in shadow mode 4 (+0x204 of the shadow manager).
5. Model Shadow (0x141ed5290) and Props Shadow (0x141f07920) are registered for all four sections but work only in the last one in use. INFERRED: they are drawn once for all sections together.
6. `Dynamic vegetation generation` is an empty function (0x14004ee00).

**Work around the drawing steps in each frame (2026-12-24)**

What the 40 managers and 26 renderers do every frame, apart from the drawing steps themselves. Lists come from the two factories (0x141c3dd70 managers, 0x141c3e920 renderers) and the frame functions BeginFrame 0x141c40ce0 and EndFrame 0x141c412f0. DECOMPILED unless marked otherwise; no timing was measured. "Empty" means the slot points to 0x14004ee00, which only returns.

1. Order. BeginFrame: managers +0x48, renderers +0x38. EndFrame: managers +0x50 (main view only), managers +0x40, renderers +0x40, +0x48, +0x50, managers +0x60, renderers +0x58, the drawing steps, managers +0x68, renderers +0x60 and +0x68, managers +0x70. In nearly all of these loops an object that is not ready (slot +8) is skipped.
2. The start of a frame is almost free: 24 of 26 renderers and 29 of 40 manager classes have an empty slot there. The heavy preparation stands directly before the drawing steps.
3. Building the draw lists runs on worker threads. Seven renderers start jobs at +0x40 (0x1400ca070) and wait for them only at +0x58 (0x1400c9fe0), so the main thread does its other preparation meanwhile: models 0x141d94110, props 0x141da0910, decals and physics 0x141d89b60, cloth 0x141d863b0, particles 0x141d96720, border lines 0x141d84db0. If there is nothing to draw, no list job is started.
4. There is one list job per kind of list. Each job walks all objects, keeps those whose flags fit the list and sorts them into groups by a key (0x141e0a2e0 models, 0x141e08410 props, 0x141e09790 decals). INFERRED: objects with the same key are drawn together.
5. Preparing the objects is split by number (RAW for the numbers): models one job per 50, at most 12 jobs (0x141d9421b, 0x141d94227); props one job per 20,000, at most 4 (0x141da0a14, 0x141da0a2d).
6. Cloth has a limit for the whole picture: when the cost of all cloths together is above 320,000 (0x4e200, 0x141d865a5, RAW), every cloth above level 0 goes down one level in that frame. The simulated time step is at most 66 ms (0x141d864a0, RAW), so a slow frame does not cause more work.
7. Waves of ships and shores (setting +0xf5) are not computed in every frame. A new step is due only when more than 1/30 second of game time, divided by [0x1462bc5e0]+0x70, has passed since the last one, and only with water in view (0x141ec5410).
8. Clearing up is spread out: the cfg manager removes at most 500 objects per frame (0x1f4, 0x141e56a30); one texture list keeps entries for a few more frames before it frees them (0x141e84880); one manager frees its textures after 5,000 ms without use (0x141e7c6c3, RAW).
9. Buffers and textures that depend on the picture size are rebuilt only when that size changes (0x141eafe20, 0x141ebbe70).
10. A frame time budget as in Anno 117 was NOT FOUND in the functions read here.

**Light and shadows in each frame (2026-12-24)**

What limits their cost. How they look is in `docs/shared/fixes/rendering-and-materials.md`. DECOMPILED unless marked otherwise; no timing was measured.

1. Sun shadow, number of parts (0x141ea5510, constants and compare RAW). t = ((h + 1) / 1.3) squared, held between 0 and 1; parts = t / [+0x1f8], rounded up, at least 1, at most [+0x1fc] (the Shadow setting). h is the height part of a view direction: the larger of the camera direction (camera +0x34) and the ray through the middle of the upper picture edge (INFERRED from the matrix columns). With +0x1f8 = 0.25 (setting +0x11c, copied by 0x14f9b28a0): one part when even that ray points down by about 20 degrees or more, two down to about 5 degrees, three up to about 7 degrees above the horizon, and four beyond that. So the usual view from above is the cheap case.
2. This path is the one the shipped settings use (mode 6, active mode 4): the graphics card fits the parts to the visible picture. The trapezoid builders on the processor (0x141ea1380) are not used with them.
3. 0x141e9e3a0 computes the parts again in every frame, for every view. No rule that keeps a far part from an earlier frame was found. When byte +0xb8 of the analysis object [0x1462bc668] is on, the largest number of parts is taken (0x141ea56c6).
4. Cloud shadows are only a moved texture (four offsets at +0x650), no drawing of their own.
5. Lamps are gathered as the visible objects are walked (0x141d8d990) and sorted into 32 x 16 x 16 = 8,192 cells of the view (0x141e45020, called from renderer slot +0x48 by 0x141d8d7c0). This runs on the calling thread; no job is started in it. A surface then looks only at the lamps of its own cell.
6. Hard limits per view (RAW, 0x141e462d0): 2,048 point lamps, 1,365 spot lamps, 819 decals. More are cut off in list order; no sorting by importance was seen there.
7. The cells share one table of 512 x 128 = 65,536 entries (0x141e78153). When it is full, the entries of further cells are not written (0x141e48e1c, RAW).
8. Far or weak lamps are faded out and then left out of the cells. x = reach x camera factor x fourth root of (r + g + b) / max(0.1, distance - 30); brightness factor = (x - 0.01) / 0.09, held between 0 and 1 (0x141e48f40, 0x141e45c79; RAW). At 0 the lamp is dropped.
9. Glow in the air: a point lamp of 128 pixels or less on the screen is drawn as a flat square, a larger one as a half sphere (0x141d8d990). At most 85 lens flares of lamps are drawn (0x55, 0x141e4976b, RAW).
10. Lamp shadows: NOT FOUND in the light and shadow managers of this game.
11. The sun values (direction, colours, glow; 0x141e79570) are a short calculation once per view.

**Open (UNKNOWN / NOT FOUND)**

- ResourceDataAllocator (class BAIS), decompiler, CORRECTED 2026-12-23: it can hand out memory blocks up to a total of 0x57800000 = 1,400 MiB, but the file loading path read here does not take its buffers from it (next point). Asking for memory (0x141fcfab0) first looks for the smallest free block that is big enough and reuses it. If the limit would be passed, it frees all unused blocks and tries again; if that is not enough it returns nothing. Giving memory back (0x141fcfcf0) keeps the block for reuse. 0x141fcf9e0 frees a block after more than 100 update steps without use (0x141fcfa4b cmp rax,0x64, RAW). Type 0 (class BAIP) has only the limit and no reuse. NOT FOUND: a caller that asks it for memory; scans of the resource code found only calls that give memory back (slot 4, e.g. 0x141fbf250).
- Total limit on pending file requests: NOT FOUND, neither on their number nor on their memory (decompiler, 2026-12-23; this replaces the earlier text that named 1,400 MiB as the limit). Read: the request function 0x141f78490, the read queue 0x1400875e0, the reader 0x1400750c0, the read-done function 0x141f78b30 and the pump 0x141f77dd0. The reader asks for one buffer of the whole file size through a function object; the request sets it to 0x14006bf20, a plain jump to `operator new` (RAW), and its partner 0x14006bef0 frees it with `free` (RAW). `operator new` does not return nothing; when memory runs out it throws. A failed read logs "Resource '{}' load error", tells the owner (slot +0x68) and marks the request as finished (0x141f78910). The per-type limits reported above still apply.
- Priority of the dedicated read thread: normal (Windows default), FOUND 2026-12-23. CreateThread in 0x1400b0c20 passes none and the thread start 0x1400b0ed0 sets none. The engine sets priorities only in its job system, 0x1400c8fb0 and 0x1400ca400 (worker threads, table 0x14504d2b0); the other uses of SetThreadPriority are not in this path.
- Lazy parsing: NOT FOUND for world data. forceLazyLoading (0x145095780) is a user interface debug switch, FOUND 2026-12-23: both places that use it (0x14035b6ce, 0x1415ef6b0) register it in one list with dumpFontManagerBitmap, showChatWindowScene and toggleDistanceFieldManager.
- assets.xml, properties.xml and templates.xml are also opened at boot for a checksum test against .checksum files (0x1400e0db0 -> 0x1400e01a0, decompiler). That read is not reused, FOUND 2026-12-23: the bytes go into a local buffer of 0x1400e01a0 that is only used for the checksum and freed at its end. So the later load reads the files again;
- Pooling of whole units or feedback people: NOT PRESENT for feedback people, FOUND 2026-12-23. `CFeedbackTrack::TickFeedback` (0x144033e10) asks its owner for a unit (slot +0x38). In both owner classes (vtables 0x145133ff0 and 0x145134330) that is 0x140ed45f0, which makes each unit with a plain `operator new` of 0x158 = 344 bytes (0x140ed4925 mov ecx,0x158, RAW). The deleting destructor (slot 0, argument 1) removes it again. Only the movement plan of a unit (200 bytes) is reused, from a list of ready objects at +0x13b8 of the feedback system; 0x144035750 makes a whole block of them when the list is empty. Gameplay objects, ships included, ARE pooled, FOUND 2026-12-23 (decompiler). Both places that make a `rdgs::CGameObject` (class STA; 0x1407b9720 for a new one, 0x1407b99e0 for a copy) take the memory from a pool (0x140cba0f0): one entry is 0x68 = 104 bytes (0x140cba16a add rbx,0x68, RAW) and one block holds 0x1f4 = 500 entries (0x140cbb020). A new block is made only when the free list is empty; the entry is cleared to zero before use. The area object manager has two of these pools (+0x548 and +0x550, made in 0x1407b5770). Ships: `CGameSessionManager::SpawnStartShips` calls 0x140cb8d90 at 0x140892277, which leads through 0x14088ae60 and 0x1407b9660 to 0x1407b9720 (call chain found by a scan of direct calls). The parts of an object (its properties) are made by one factory per property type (`CGameObject::AllocateNewProperty` 0x140c0e690). The factory read here (TVO) has the same kind of pool, and its release function 0x140cc9430 puts the part back on the free list for reuse; 146 other functions use the same pool cleanup 0x140cba270, so INFERRED that most property types are pooled the same way. Session wide objects (0x1409a78a0, `CMetaGameObjectManager::CreateGameObject`) come from a third pool with entries of 0xb0 = 176 bytes (0x14f47c0c0). NOT FOUND: the code that puts a removed CGameObject itself back on the free list; INFERRED that it does, because each entry stores its place in the list of used entries (+0x60), as the parts do.
- Reference count for configs, models or textures: NOT FOUND. Read: 0x141e5c300, 0x141e58890, 0x141e7da50 and 0x141ec12c0 in the decompiler. The only 'ref_count' names in the exe strings belong to the built-in Chromium browser (2026-12-23).
- Placeholder while loading: NOT FOUND for textures. default_diffuse.png, default_height.png, default_terrain_spec.png and default_normal.png are not loading stand-ins, FOUND 2026-12-23: 0x141ddba60 takes them (table 0x145f04e58) only for a terrain material layer whose file name is empty. default_height.png is also a fixed texture of the decal system (0x141e697d0, +0x208).
- D3D12 queues and contexts, FOUND 2026-12-23: `CCommandManager12::PreCreate` (0x141d55a80) makes three queues; their types come from the table 0x1451f3c88 = 0, 2, 3, so queue 0 is graphics, 1 is compute and 2 is copy (`CCommandQueue12::Create` 0x141d43e70). Context 1 is the copy context: its upload ring uses the counter at +0x558 (0x141d69df0), the one 0x141d38e70 picks for queue 2. Contexts 0 and 2 to 5 use the counter at +0x590. A context records for the queue given by its list type: types 0, 1, 2, 3 go to queues 0, 0, 1, 2 (table 0x1451f4150), so only type 2 uses the compute queue. PreCreate makes allocator pools for all four types and 20 context numbers. The compute queue is used, FOUND 2026-12-23 (this replaces the earlier UNKNOWN; the earlier scan looked at the wrong slot): render pass 18 (class ZMS, vtable 0x1451fb780, made in 0x141c41ad0) asks for a context of type 2 when it is set up (0x141dab4f0; 0x141dab587 mov r8d,2, RAW), with context number 19 (0x1407d4c90 mov eax,0x13, RAW). Its begin function 0x141dab630 makes that context the current one (slot +0xc8 = 0x141d56f90) and its end function 0x141dab660 goes back to the graphics context (slot +0xd0). Three steps are registered for pass 18 in 0x141c389b0: `Water FFT simulation`, `Physical waves simulation` and `SSAO`. No condition or setting was seen in these functions. Waiting between the queues, FOUND 2026-12-23 (decompiler): at the end of the frame 0x141d56480 goes through the contexts in order and collects their lists per type. A context can name others it has to wait for (list at +0x188). If such a context has another type, its lists are submitted first and signal a fence (0x141d56a60), then the lists collected so far for the current type are submitted, and then the queue of the current type gets a GPU wait on that fence. Only 0x141c38930 was found adding to that list, and it is called exactly twice (0x141c37c30, once at start up): the compute part of pass 18 waits for the graphics part of the same pass (0x141c3856a mov edx,0x12, 0x141c38576 call, RAW), and the graphics part of pass 8, the reflections, waits for the compute part of pass 18 (0x141c38586 lea edx,[r8+8], 0x141c3858d call, RAW). So water simulation and SSAO may run beside graphics work submitted between those two points; no other wait between the two queues was found. The compute list is submitted at the latest when pass 8 needs it. Not measured: how many milliseconds really overlap; that depends on the graphics card and cannot be read from the exe.
- Mesh vertex and index buffers: `CCommandContext12::CreateBuffer` (0x141d3e6e0) makes a committed resource in GPU memory (device slot +0xd8, heap type 1). Its four callers (0x141d5d520, 0x141d61b84, 0x141d67710, 0x141d69914) are methods of buffer objects; 0x141d67710 (class ZGI) sizes the buffer as count times stride. Buffer manager slots +0x98 and +0xa0 (0x141d54de0, 0x141d54f90) take a buffer object from a pool and reuse returned ones, FOUND 2026-12-23. INFERRED: mesh buffers come this way; which class each pool holds was not followed.
- String interning (one stored copy per name): NOT FOUND. Paths are stored as ordinary strings in the cache objects read here. The exe strings hold no string pool, string table or interned string name (2026-12-23). The reader of config data finds a tag by comparing its name letter by letter with each child element (0x14008c250, decompiler), so it uses no shared or numbered names either. Not read: the rest of the gameplay code.
- Hardware or hierarchical-Z occlusion culling: NOT FOUND. Searched all exe strings for occlusion cull/query, hi-z, hzb and predication, and 156 shipped shader sources.
- Bindless textures: NOT FOUND in the exe strings or the shipped shader sources. Shaders bind fixed registers through a global table.
- OptimizeOutInactiveMeshes: NOT PRESENT in the Anno 1800 exe strings.
- EnableAnimationPruning (engine.ini object [0x1462bc270], +0x36, default 0 at 0x140a6d3b5): read from the file at 0x140a6f8df, used by nobody that was found (2026-12-26). 0x1400e2b00 hands the neighbours on to the renderer (+0x31 at 0x1400e2c49, +0x32, +0x33, +0x34, +0x37, and +0x35 at 0x1400e2eb2), not +0x36, and none of the 30 functions that load the object names +0x36. The exe has no text "animations.db" either, though the archives ship `data/config/engine/animations.db`. NOT FOUND, not proven absent: a function that is given the object by another one was not looked at. The viewer needs nothing.
- Skeletal animation update rate by distance: NOT PRESENT in the bone calculation, FOUND 2026-12-23 (decompiler; replaces the older note). An object with a skeleton adds itself to a list (+0x88 of the renderer 0x1462bc6b0) in its callback 0x141cab300, and the list is emptied again by 0x141d93f90. The renderer step 0x141d94110 takes every object of the list, without a test of distance or frame number, and splits the work into jobs: one per 50 objects, at most 12 (0x141d9421b mov ebx,0xc, RAW). Each job calculates the bones for the game clock time (0x141cabde0 -> 0x141cac500 -> 0x142399c10). What saves work: objects not in the list are not calculated; the bones are those of the current mesh LOD (bits 1 to 3 of +0x5c, 0xa0 bytes per LOD), so a LOD with fewer bones costs less; an object with no running animation gets one matrix copied to all bones. Bit 26 of the config word +0x38 (0x141caa3a0) picks between two versions of the calculation: not set (most configs) = blend two ready poses from a table with one entry per 0.1 s; set = calculate from the keys. The word is `RenderPropertyFlags` of the cfg (reader 0x141cc5e30, stored at +0x38); INFERRED only that the object at hand is that config (docs/shared/engine/game-data-scan.md, "Skeleton root renamed by the clip"). Only objects that the visibility search returned get there, FOUND 2026-12-23 (decompiler; replaces the older INFERRED): 0x141c55b80 asks the octree (0x141d12360) for the visible objects and hands each one to 0x141e966a0. That puts them in batches (weight 0x32 = 50 each, a batch is sent as a job at 0x3a98 = 15,000, so 300 objects; 0x141e9674e cmp eax,0x3a98, RAW). For each object the update function 0x141caa610 (ZDG slot 11) runs its checks (among them the size on screen) and, if they pass, adds the object's part at +0x30 to the result list of the batch. INFERRED: the batch job is what calls slot 11 and passes that list; the job function itself was not read. When all jobs are done, 0x141c54c40 goes through the result lists and calls slot 0 of each entry (0x141c54dc6, RAW), which for a skeleton object is the callback 0x141cab300. So an object that is not visible gets no bone calculation.
- Whether OptimizeCfg was run on the shipped cfgs: UNKNOWN. It is an on-demand command, FOUND 2026-12-23: its only direct call is 0x141cc7830, where a config object receives message 0x31 with a file name (0x141cc7590). No call from the cfg loading code was found; who sends the message was not traced.
- Path finding (2026-12-24): what the load meter counts and who obeys it is answered in 20. Still open: what the five optional places are in the game (their class names are scrambled in the exe). Background threads for searches: NOT FOUND; all callers read run the search directly and use the result right after the call. The lock in 7 belongs to a pool named ThreadSafeManualResetPool, so it is no proof of threads.
- Game data (2026-12-24), still open: which code picks the text file of the chosen language; what uses LoadMedia; what the waiting queue 0x1462d6820 holds that puts off an autosave; how the sound files are read while they play (Wwise's own stream manager); the videos were not looked at.
- Drawing steps (2026-12-24), still open: only the conditions at the start of each step were read here, not its whole work; what fills the section list +0x560; real time per step (needs a measurement in the running game).
- Work around the drawing steps (2026-12-24), still open: the longer manager functions were read only at the start (particles, terrain 0x141efd6b0, vegetation 0x141e814d0); the real names of about 20 managers (their class names are scrambled); what the cloth cost counts exactly; real time per function (needs a measurement in the running game).
- Light and shadows (2026-12-24), still open: the camera factor in the lamp fade (8); what a surface shows when the cell table is full; which objects are left out of a shadow part; real time (needs a measurement in the running game).

### How the engine keeps many people cheap (2026-12-25)

PROVEN by reading the exe unless marked. Anno 117 differs in points 3, 4 and 6; its own list is in
`docs/anno117/engine/data-loading-speed.md`.

1. **Steps of 100 ms.** 0x140d55c80 (not running: every 7th tick) steps for the time 100 ms ahead through 0x140ed4fb0; opacity
   +-15 of 255, with distance +-30, a step.
2. **Two poses, two times.** Helper 0x140cb0dc0 / 0x140cb1230 / 0x140cb0f40 sends command 0x57
   OBJECT_SET_RENDER_PROPERTIES_INTERPOLATED (0x141c59370); 0x141c55780 mixes it on the processor (direction 0x141420b10). The list
   is played by 0x141c45f30; who fills list 0 is NOT READ.
3. **Bones on the processor**: 0x141d94110, visible objects only, those of the present level only (0x141cab980), in count/50 + 1
   jobs, at most 12. No animation shader ships.
4. **Mesh level** per root object: 0x141cc1f90 with the distance of 0x141d14520, limits in `enginesettings/default.xml`. For people who
   walk freely NOT DECODED, so the viewer draws them with the finest mesh.
5. **Too small**: 0x141cbf770, 0x141c90dc0, people too (`managers/ANNO1800-OPTIMIZATION-MAP.md` 2.2) (12/12/10/8/6 pixels by quality, fading over 1 to 1.3 times the distance).
6. **Sun shadows** sorted into their parts on the card (`model_culler.fx`): box and ball; no size rule and no occupation map. Number of
   parts by the camera's height: 0x141ea5510.
7. **Lamps** in 32 x 16 x 16 cells, at most 2,048 round and 1,365 spot ones: 0x141e45020. They have no shadows.
8. **How many people**: 0x140ee4340, 0x141888370 (0.3/0.6/1/1.2/1.5 by quality).

The function that draws the sorted models is 0x141f1dff0, one entry 0x141f1e100 (PROVEN 2026-12-25,
`managers/ANNO1800-OPTIMIZATION-MAP.md`, 2.3). UNKNOWN: the mesh level in shadows; a time budget NOT FOUND.
Told by the makers (Ubisoft Mainz and Intel, 2019), not read in the exe: fog in boxes of 1/16 of the picture, a fifth mesh level added late.

## Joining transformers of a .cfg (Anno 1800, counted 2026-12-25)

The exe has the makers' tool that makes configs smaller (texts used by 0x141df5940, 0x141df3050, 0x141df3680, 0x141df4970, 0x141df5130; INFERRED from
the texts, the code was not read). Not worth building for our reading: of 7,927 .cfg with 54,455 transformers 41 orientation transformers follow another one,
34 with the same conditions. The one that hides is not first in 794 files, but we look for it by its type, so its place costs nothing.
`monument_01_03.cfg` with all files in it: 123 transformers, 0 to join; the places take 0.2 ms of about 28 ms to find all parts (149 ms the first time: 110 of them are `game.shaders()`, once per game, which `shelf.rs` reads while the game opens).

## Asset database (assets.xml, templates.xml, properties.xml): scenario layers and module audit (job 49, 2026-12-27, installed exe + shipped data)

This finishes the open part of the 1800 asset-database line: **scenario layers** were still marked "NOT DONE in the app"
in the 2026-12-24 section above, and several modules still read the XML files themselves. The installed
`tools/Anno1800.exe` (430,808,600 B) was rechecked by bytes for the scenario-layer functions below.

### 49.1 Scenario layers (PROVEN addresses, flow partly INFERRED)

- **Layer object setup/fetch `0x142046dc0`** (753 B; callers `0x140a695c1` inside `LoadScenario 0x140a69160`
  and `0x142047546` inside `0x142047430`): initializes counters/flags at `+0x48`/`+0x4c` (layer part count /
  completed count), `+0x118`, `+0xb0=1`, `+0x121=0`; resolves the two scenario file names through
  **`0x142039e80`** and **`0x142039ef0`** (asset lookup by id using global `[0x1462da330]`, reading the scenario
  asset's property `0x398` fields) into strings **`+0xd8`** and **`+0xf8`**; if byte **`+0x120`** is set it
  prepends the two shipped scenario path prefixes **`scenario/config/game`** (`0x1452b1130`) and
  **`scenario/config/export/main`** (`0x1452b1058`) via `0x1400525b0` (`0x142046f4d..700e`); stores the
  scenario/source id at **`+0x178`**, sets `+0x17c = 1`, increments `+0x48`, and enqueues an async read with
  **`0x141f78490([0x1462da2d8], path+0xd8, layer, 3, path+0xd8, 112, 0)`** (`0x142047084`, returns a handle).
- **Layer load completion / settlement `0x142047430`** (1,891 B): marks the request loaded (`b[arg2+0x39]=1`),
  checks `i[layer+0x4c]+1 == i[layer+0x48]` (all parts of the layer finished), then works on the pending load
  queue (`layer+0x50`) and the request tree (`layer+0x58`, calling `0x14fb461e0(node+0x20+0x40)` and
  `0x14fb47330(layer+0x40)`), calls **`0x142046d20`**, and when another part is due calls `0x142046dc0(layer,
  &id)` again (`0x142047546`). The internal queue/tree ordering is not fully decoded (UNKNOWN).
- **Taking a layer off `0x142036440`** (300 B; called by **`LoadScenario 0x140a69160` at `0x140a69584`** and
  **`RevertScenarios 0x140a69a80` at `0x140a69eb4`**): the asset database keeps a stack/vector of applied
  scenario layers at **`DB+0x5780..+0x5788`**, each record **0x48 bytes**; the function pops the last record
  (`0x142036534..54c`) and undoes it in three parts:
  1. vector of 4-byte asset ids at `record+0x18..+0x20`: for each id calls
     **`0x142036c40(DB, DB+0x70, 0, id)`** (`0x14203648a`), which removes/restores the asset entry;
  2. vector of pointers at `record+0x30..+0x38`: for each pointer `p = q[v]`, calls `0x141ffa5b0(p)` and
     **`0x142036960(DB, DB+0x70, 0, i[r1+0x10], p)`** (`0x1420364cb`), restoring the overridden property;
  3. vector of 32-byte strings at `record+0x00..+0x08`: copies each and calls
     **`0x140134700(DB+0x58, string)`** (`0x142036507`), removing the string-table override;
  then destroys the three vectors (`0x140082590`, `0x140094e00`, `0x140054310`), subtracts 0x48 from
  `DB+0x5788` and returns.
- **Main asset database functions (re-verified bytes, same installed build)**: asset start rule
  `0x142034350` (`Template` only without `BaseAssetGUID`, then `ScenarioBaseAssetGUID`, then
  `DeletedBaseAssetGUID`; tags `0x1452b0158`/`0x1452b0260`/`0x1452b0278`), GUID lookup `0x142035620`
  (balanced tree), files/list setup `0x142047740`, layer map/undo helpers above, global data helper
  `[0x1462da330]`.
- **Shipped scenario files** (extracted installed archives): all four are
  `config/game/assets/scenario/config/export/main/asset/assets.xml` overlays using
  `<ScenarioBaseAssetGUID>` and `InheritedIndex` items (not standalone copies):
  - `data/eoy21/.../assets.xml`: 913,720 B, 522 `<Asset>` tags;
  - `data/dlc10/scenario02/.../assets.xml`: 934,474 B, 450 `<Asset>` tags (327 `ScenarioBaseAssetGUID`);
  - `data/dlc11/scenario03/.../assets.xml`: 892,959 B, 409 `<Asset>` tags;
  - `data/dlc12/scenario04/.../assets.xml`: 901,659 B, 419 `<Asset>` tags.
  The main file `data/config/export/main/asset/assets.xml` is 289,292,488 B with **104,190 `<Asset>`** tags
  (106,101 `<GUID>` tags including nested references), matching the earlier count. There are no separate
  1800 `audio_generated.xml`/base-assets files like 117.
- **Viewer status:** neither the Rust nor the Python program applies scenario layers — a search of `rust/`
  for scenario assets/layers finds no code, and `app/anno_asset_browser.py` reads only the main
  `data/config/export/main/asset/assets.xml` (`lines 706-707`, `742-743`, `7771-7809`). Scenario overlays
  (`eoy21`, `scenario02..04`) are therefore NOT shown; main-game assets are shown with main-file inheritance.

- **Where the files of the scenarios are (PROVEN 2026-12-27, installed exe and files).** The asset of a scenario names `ScenarioAssetFile` (four in the main file). `0x142046f41` and `0x142046f53` take the
  texts `scenario/config/game` and `scenario/config/export/main`, and `0x1400525b0` puts the second in the place of the first, each time it is found. The four ways that come out are the four shipped files.
- **What only they have (counted 2026-12-27):** 27 of their assets name 59 `.cfg` files that no asset of the main file names: 23 in scenario02 and 4 in eoy21; scenario03 and scenario04 none. Six have a `TextOverride` of their own
  (114456 for the goat farm that lies over the cattle farm 101269). Written, not installed: `rust/files/src/scenarios_1800.rs` and `of_scenario` in `catalogue.rs` put them into the list by the name that they have there.
  The info panel has nothing about them: what a building costs in a scenario is another number than in the main game.

### 49.2 Modules that still read assets.xml / templates.xml / properties.xml themselves (read-only audit)

The 2026-12-24 section says facts and sound lists follow the database rules; these modules nevertheless open
the XML files directly with their own parsers or lookup code and do not share the scenario-layer stack:

| module | what it reads / does | gap |
|---|---|---|
| `rust/files/src/assets.rs` (337 lines) | locates entries in assets.xml and scans mentions | own XML location/mention scanner; no scenario overlays, no inherited defaults |
| `rust/files/src/facts/mod.rs` (289), `facts/entry.rs` (340), `facts/homes.rs` (72), `facts/hosts.rs` (104), `facts/links.rs` (109) | object name/description/facts, who lives where, hosts and production links; reads assets.xml/properties.xml (entry defaults from properties) | main assets.xml only; own inheritance/default subset; no `DefaultContainerValues`/scenario layers |
| `rust/files/src/catalogue.rs` (825, constants lines 31-32) | asset/template catalogue and categories from assets.xml + templates.xml | direct files; no scenario layer, no engine template layering |
| `rust/files/src/people/assets.rs` (577), `people/reach.rs` (152) | looks, movements, feedback events/states, reach texts from assets/properties/templates | direct files; default/override subset |
| `rust/app/src/artillery.rs` (428, `ASSETS_1800` line 32), `airship.rs` (317, Assets::read line 289), `thrown.rs` (153, `DEFAULTS_1800` line 16), `naming/people.rs`, `desk` references | live viewer features that parse assets.xml/properties.xml directly | repeated reads, main file only; scenario overlays absent |
| `app/anno_asset_browser.py` (15,790 lines; path constants 706-707, 742-743; whole-file reader 7752-7761; cache 7771-7809), `app/asset_entries.py`, `app/asset_facts.py`, `app/sounds_1800.py`, `app/sounds_117.py` | legacy Python browser/facts/sounds XML readers | own full-file/streaming readers; only main assets.xml; scenario layers, defaults/inheritance may differ from the engine |

No module in `rust/` or `app/` reads `data/eoy21`, `scenario02`, `scenario03`, `scenario04` or a
`scenario/config/...` path (searched). To finish the line, these readers have to be routed through one
Rust asset-database layer that mirrors the main file plus the layer stack; until then they keep working on
the main game's data but can differ for scenario content and for properties resolved through the engine's
copy/default rules.

### 49.4 Where our list differs from the game's reading (counted 2026-12-27, Anno 1800's own files)

**How the game names an asset (PROVEN, installed exe).** The Text of an asset (property 4, vtable `0x1452c1228`, reader `0x1420fbf20`) has `TextOverride`
at `+0x24` (`0x1420fc0ad`). `0x142044390`, which the TextManager calls (`0x140774dee`, `0x140775cc4`), goes through all assets that have a Text. Where
`+0x24` is not 0 (`0x1420443fa`) it keeps, under the asset's own number, the other number (`0x14204441c`). So the override comes before a text of the asset's
own number. The copy of a Text copies `+0x24` (`0x1420fc1ec`), so a base or a template hands it on. INFERRED: all lookups of names go through that map.
It takes a second list of pairs from asset 2001271 (`+0x240`) when byte `+0x15b0` is set: not followed.

Counted over the 96,102 assets of the main file; 5,142 of them name a `.cfg` themselves or by their base:

| Rule of the game | Our list up to v0.0.10 | Assets | Three of them |
|---|---|---|---|
| the text is that of `TextOverride` | the makers' name, no text at all | 454 | 5187 `CDLC09 TowerSquare Big` = "Square Tower"; 5191 "Town Gatehouse"; 5194 "Enchanting Tower" |
| the same, and the asset's own number has a text too | that other text | 30 | 105538 "Clipper" = "Paddle Steamer"; 1388 "Mineral Mine" = "Iron Mine"; 25926 "Tree-Top" = "Boardwalk" |
| `BuildingCategoryName` comes from the template | the kind of the template as the group | 489 | 1010343 `residence_tier01` = "Residence"; `FactoryBuilding7` (114) = "Production"; `CultureModule` (79) = "Culture" |
| a picture that only the template has | - | 0 | no template has one |
| a text or `TextOverride` that only the template has | - | 0 | |
| an inherited value that an empty tag takes away (name, picture, group, override) | - | 0 | |
| a template that is not in `templates.xml` | - | 0 | |

1,642 assets have no text in the game either (the first five are of the kind `Skin`): the makers' name stays, as there is no other. 243 assets have no file themselves, but their template names one (the first six are `PositionMarker`; six other templates name the smoke of a damaged building): they are not in the list. The info panel had the right name already (`facts/rules_1800.rs`); it asks for the asset's own text before an
inherited override, which no shipped asset has. The mend stands beside that of Anno 117 in `rust/files/src/catalogue.rs` (`text_tag`, `of_templates`), each game with
its own tag and its own test. Tested on both installed games, NOT installed yet. The list of 1800 goes from 4,096 to 4,076 rows, that of 117 from 1,913 to 1,841. Scenario layers are not in it (49.1).

### 49.3 Residual UNKNOWNs (job 49)

- Exact semantics of `0x142046dc0`'s two property lookups (`0x142039e80`/`0x142039ef0`, property `0x398` and
  the second id) and of the `+0x120` scenario-prefix mode (which caller sets `+0x120`).
- Internal structure and ordering of the pending-load queue/tree in `0x142047430` (`+0x50`, `+0x58`,
  `0x14fb461e0`/`0x14fb47330`/`0x142046d20` bodies).
- How `0x142036c40`/`0x142036960` restore entries when one asset/property was changed by several stacked
  scenario layers (undo record layout proven only at the vector/record level, semantics INFERRED).
- Full bodies of `LoadScenario 0x140a69160` and `RevertScenarios 0x140a69a80` beyond their calls to
  `0x142046dc0`/`0x142036440` (including how a scenario is selected and when layers are re-applied).
- Whether all 4 scenario files share one registry/ordering or each scenario has its own stack position; shipped
  asset counts inside scenario files are tag counts, not resolved final record counts.


## Job 286 — Anno 1800: how an asset setting group reaches the code that uses it (subagents 1800/list/class/refute + parent 2026-12-31)

Scope: Anno 1800 only, installed `Anno1800.exe` (`anno_research 1800 short/code/bytes/callers/refs/schema/class/slots/tag/about`). No protected restriction in 1800; no repo code changed; no game run. This section is the 1800 half of Job 286 (117 in `docs/anno117/engine/data-loading-speed.md`).

### (a) The lookup `0x14209ef50(container=asset+8, out, &u16 number)` — 308 B

- **Inputs/return:** `rcx` = asset property-container pointer (`asset+8`), `rdx` = pointer to a **0x28-byte result struct** (iterator/out), `r8` = pointer to a **u16 property number** (`movzx r8d, word [r8]` at `0x14209ef7c`). Returns `rax=out`. Read-only on container.
- **Result struct bytes:** `out+0x00` qword: mode 0 index `0..2` or `3` = not-found sentinel; mode 1 pointer to found 16-B entry or `container.end` = not found. `out+0x08` qword: mode 0 container ptr (`arg1`); mode 1 untouched. `out+0x10` u16: mode 0 key found, or `0` / `w[container+6]` when not found (bytes +0x12..+0x17 padding); mode 1 untouched. `out+0x18` qword: mode 0 value pointer `q[container+8+i*8]`; not-found `0` or `count` if `count>3`; mode 1 untouched. `out+0x20` byte: **tag/mode** `0` inline small, `1` sorted array.
- **Container layout at `asset+8`** (ctor `0x141fea4b0` zeroes `+8..+0x27`, `q[+0x28]=0`, `b[+0x30]=0`, `q[+0x38]=0`): mode 0 (`b[container+0x28]==0`): `u16 keys[3]` at `+0,+2,+4`; `i64 valuePtrs[3]` at `+8,+0x10,+0x18`; `qword count` at `+0x20`; `byte mode` at `+0x28`. Mode 1 (`b[+0x28]==1`): `begin=q[+0]`, `end=q[+8]`, `cap=q[+0x10]`, elements 16 B `{i16 key +0, pad, qword valuePtr +8}`, count `(end−begin)>>4`. Any other mode byte → failure `0x1408418d0` builds message/calls `0x1443d81d4`, `int 3` (`0x14209f07e`). Null `rcx` jumps to the mode compare which still reads `[rcx+0x28]` → null deref, not a graceful "no group"; no caller passes null.
- **Search:** mode 0 linear `i=0..count−1`, compare `w[container+i*2]` with key; found → `{index=i, container, key, q[container+8+i*8], tag=0}`; not found → `{3, container, (count>3 ? w[container+6] : 0), (count>3 ? count : 0), tag=0}` (`0x14209ef92..eff7`; count>3 impossible for normal holder: reserve `0x14209ead0` converts to mode 1 when requested capacity >3, `cmp arg2,3` at `0x14209eb07`, move `0x1420a7330` at `0x14209ec64`). Mode 1 lower-bound binary search (`n=(end−begin)>>4`, `mid=(lo+hi)/2; if i16(w[begin+mid*16]) < i16(key) lo=mid+1 else hi=mid`; loop `0x14209f020..0x14209f04f`): found if `ptr!=end && key >= i16(w[ptr])` (equal) → out+0=ptr, tag=1; else out+0=end, tag=1 (`0x14209f051..706c`); only +0 and +0x20 written.
- **No such group:** never null return; out tag 0 index 3 or tag 1 end pointer; typed getter turns that into null value pointer; raw caller tests tag/sentinel.
- **Second forms:** only one lookup function exists (973 call sites in 973 functions, `refs 0x14209ef50`). Around it (same container): reserve/convert `0x14209ead0` (602 B, call `0x141fead5d`); insert/overwrite `0x14209ed30` (538 B, call `0x141ffa25f`, inline append <3 else sorted vector via `0x14090ef40`, called by factory path `0x141ffa110`); generic get-value-by-number `0x141fea280` (247 B, calls lookup with arg2 number, validators, returns value ptr/0; callers `0x140340640`, `0x140e1dbf0`); generic has-group `0x141feb8e0` (200 B, returns 0/1; 8 callers); property factory `0x141feb9b0` (34,528 B) starts with lookup (`home_10=arg2`), calls `0x14209f090`/`0x14209e510`/`0x14209e4e0` (not decoded → gaps), then switch by i16 number `if >u 925 default`, 0..925 one case; consumer loop `0x1411713e0` (358 B, key 759 stored once `0x2F7` at `0x14117142e`, lookup in 0..2 loop) — 3-entry block meaning UNKNOWN. `0x141ffa2d0` getter property 0 (`xor esi,esi`), `0x141ffa5b0` getter property 3 (`mov esi,3`).
- **Running count:** 973 callers total; classification of call sites: 837 plain immediate getters + 1 esi immediate + 1 zeroed esi + 87 `.text1` computed-global-XOR getters + 3 generic variable-number helpers + 43 consumer functions that inline lookup (sum 972? plus 1 at `0x158539f57`; classification approximate; list in job286_1800 answer).

### (b) Number → name of ALL setting groups

- **Anno 1800: 926 entries, numbers 0..925 (`0x39D`), no nulls/gaps/duplicate names.** Static pointer table **`0x145f0a110`**, `[base + 8*number]` → C string, 926×8 bytes ends `0x145f0be00` (e.g. 0 AudioTextPool `0x1452ac588`, 2 Position, 3 Standard, 4 Text, 291 ModuleOwner `0x1450b8fd8`, 321 CommandQueue `0x14511dd48`, 338 Mesh `0x1451441bc`, 367 Walking `0x1450dc220`, 387 WorkAreaPath `0x14512b688`, 424 Street, 729 RFX not this game, 740 ItemContainer). Finder `about 0x145f0a110`, `0x141ff4090`. **`0x141ff4090`** (814 B) builds name→index map from table: loops 0..925 (`cmp` with `0x39E` at `0x141ff4398`), reads `q[0x145f0a110+v33*8]`, stores index at node `+0x40`; sizes array `0x14045a210(0x1462c33e0, 926)` at `0x141ff40c7`; called by `0x141ff43c0` (`0x141ff43ef`) and `0x141ff4720` (`0x141ff4752`) which feed factory `0x141feb9b0` (`0x141ff44a2`). Factory dispatch `0x141feba28..49`: `movsx rax,word [rbp+6Fh]`; `cmp eax,39Dh` at `0x141feba2d`; `ja default`; `mov ecx,[rdx+rax*4+1FF3218h]` (VA `0x141ff3218` 926 dwords; 926 unique targets verified: case 0 `0x141feba4b`, 321 `0x141fee3ac`, 338 `0x141fee5dd`, 367 `0x141fee99a` (alloc 168 B `0x1443d5968(168)`, ctor `0x1421264e0` at `0x141fee9ae`), 925 `0x141ff317c`). Complete TSV in job286_list scratch (926 rows: number, name, string VA).
- Examples checked against tag readers: 2 Position (`0x14009f38d` in `0x14009eb20`), 3 Standard (`0x1401928ab`), 4 Text (`0x1401b5361`), 6 ObjectFilter (`0x140a4ea54`), 291 ModuleOwner (`0x141223097` in `0x14120dfb0`), 331 FeedbackController (`0x140d55c45`), 338 Mesh (`0x141222a8e`), 367 Walking (class table `0x1452bff08` slot 1 reader `0x142126d40`; tags WalkSequence `0x142127088`, StartHeight `0x1421272b1`, TurnRadius `0x142127497`), 387 WorkAreaPath (`0x140de3465`), 740 ItemContainer (`0x141223030`).
- Gap: not every one of 926 factory jump targets decoded to ctor/vtable (count from `cmp eax,39Dh` + 926-dword table; 10 tag readers + Walking class table checked).

### (c) The class of a group — Walking table `0x1452bff08` (9 slots; 854 tables of this family)

- Slots: 0 `0x142126510` destructor-style (writes vtable, optional free `0x1443d6500`); 1 `0x142126d40` reader (47 tags, schema names fields +0x10..+0xa4: e.g. ShortenSailsAfter +0x18, LeaningSpeed +0x54, LeaningMaxAngle +0x5c, ForwardSpeed +0x60, WindMinSlowdownFactor +0x64, WindMaxSpeedupFactor +0x6c, WindSlowdownEffectOnTurningSpeed +0x68, WindSpeedupEffectOnTurningSpeed +0x70); 2 stub `0x14004ee00`; 3 `0x142126550` copies from base asset: calls Walking getter `0x142011190` on `q[q[arg1+8]+0x40]` (base asset object) and if absent on base's parent `q[q[q[arg1+8]+0x40]+0x40]`; found → copies all fields with widths; none → zeroes; 4 `0x14006b010`; 5/6/7 `0x1400783c0`; 8 `0x1421279c0` allocates 168 B (`0x1443d5968(168)`), writes vtable `0x1452bff08`, owner arg2 at +8, copies every field from arg1 with exact widths (+0x10 int, +0x14 word … +0xa4 int); returns new block. Shared across family: slots 2,4,5,6,7 shared (Walking vs ModuleOwner `0x1452eaa70` differ in slots 0,1,3,8). Ctor `0x1421264e0` (38 B) writes base vtable `0x1452ac118`, owner `+8`, vtable `0x1452bff08`, zeroes `+0x10`. Size 168 B (0xA8).
- **Layering order base/template/own tags:** base asset values are copied first via slot 3/8 (base and parent base getter lookups) / inheritance `0x141fea8e0`; template and asset own tags overwrite via reader slot 1; lists: when tag present inherited list emptied first even if empty (old doc line 260, confirmed earlier); full layering across template+base lists was NOT fully re-read for Walking this pass → UNCHECKED; 117 linked notes describe `0x1429c5fa0` walks base properties, calls slot +0x40 copy, then own values read over it (cited by refute, not re-proven today for 1800 lists).

### (d) Typed getter vs any other lookup caller

- **Template (253–268 B, one lookup call):** store fixed u16 number in a stack home word (`mov eax, imm32` + `mov word [r11+8],ax` or equivalent); call `0x14209ef50(rcx=asset+8, rdx=&out, r8=&home)`; then duplicate mode/tag validation: mode 0 absent if `out+0==3 && out+8==container`; mode 1 absent if `out+0 == q[holder+8]` (container end); other tag abort; present → return value pointer (mode 0 `q[out+0x18]`, mode 1 `q[out+0+8]`), absent → `0`. No out struct survives (stack only).
- **Walking getter `0x142011190` (253 B):** prologue `4c 8b dc 49 89 5b 10 57 48 81 ec 90 00 00 00`; `lea rbx,[rcx+8]`; `mov eax,0x16F` (367); `mov [r11+8],ax`; call `0x14209ef50` at `0x1420111bb`; returns 168-B Walking block pointer or 0; 71 functions call it (some twice). Same template: ModuleOwner 291 `0x14200c590` (0x123), 860 `0x14202fe90`, AreaPathConfig 387 `0x142012590` (0x183), 0x14B=331 `0x14200ed90`.
- **Every form the number is stored before the call (all 973 sites classified):** (1) plain immediate `mov eax,imm32` → stack word (837 calls, 765 `.text` + 72 `.text1`); (2) immediate in esi → stack word (1, `0x141ffa5b0`: `mov esi,3`); (3) zeroed esi → stack word (1, `0x141ffa2d0` property 0); (4) computed fixed number: global dword XOR imm32 → stack word (87 `.text1` getters, 4 forms: xor eax/edx/ecx/r8d; example `0x14fa689b0` getter 134 loads `[0x1526aa1e0]=0xF9890824`, xors `0xF98908A2` → 0x86); (5) generic variable-number helpers from arg2 `dx` → stack word (3: `0x141fea280`, `0x141feb8e0`, `0x141feb9b0`), not typed getters (any u16); (6) **43 consumer functions inline lookup + validation in a loop** over a list, key stored once before loop (examples `0x142068eb0` property 814, `0x1421267a0` 847, `0x1421ebab0` 821, `0x14fcf13f0` 848, `0x158539ed0`; `0x1411713e0` variant key 759 at `[rsp+0xB8]`). **Rule to tell a typed getter:** only job one fixed number; number stored once in 16-bit home slot immediately before call (plain immediate or global^imm32 form); passes `asset+8`, stack out, `&home`; after call same mode/tag/sentinel validation returns value pointer or 0; lookup never knows caller kind.
- **Consumer without getter example:** `CPropertyWalking::Tick 0x140ddbc40`: at `0x140ddbd54 r2=0x142011190(q[q[arg1+8]+0x18])`; if non-null reads `f[r2+0x64]` WindMinSlowdownFactor, `f[r2+0x6c]` WindMaxSpeedupFactor, `f[r2+0x68]` WindSlowdownEffectOnTurningSpeed, `f[r2+0x70]` WindSpeedupEffectOnTurningSpeed (guards `==1` at `0x140ddbd8e/bda6/bdb6/bdc2`, formula `0x140ddbecb..bf43`).

### (e) A placed object's part asked by number — same number list

- **1800 call `q[arg1+8].vt3(obj,321,1)` at `0x140ddbd0f`** (`CPropertyWalking::Tick 0x140ddbc40`, bytes `48 8B 4B 08; BA 41 01 00 00; 41 B0 01; 48 8B 01; FF 50 18`): CGameObject vtable base `0x14510ddc0` (14 slots, slot 3 `+0x18` = `0x140c0fce0`, 142 B). `0x140c0fce0(obj, u16 id, r8b ignored)`: asset `q[obj+0x18]`; `0x141fea380(asset,id)` binary search in sorted vector `asset+0x38` of 8-B `{i16 key +0, i32 index +4}` returns index or −1; bounds check vs count `(end-start)>>1`; `block = q[obj+0x10][index*8]`; verification: `call [[block]+0xA0]` (vtable slot 20) with `r8=index`, compare return with sign-extended id, mismatch → 0; returns live component/property instance block (321 CommandQueue `0x14511dd48`, 338 Mesh `0x1451441bc`, 367 Walking `0x1450dc220`) or 0. **Third argument ignored** (incoming r8b overwritten at `0x140c0fd10` before any read; 0/1 identical). Other call `vt3(obj,338,1)` same tick at `0x140ddc073` (`edx=0x152`).
- **Same numbers as setting groups? YES.** `CGameObject::Create 0x140c0cfe0` stores asset def `q[obj+0x18]`; `0x140c0dce0` (called from Create `0x140c0d142`) walks `0x141fea420(asset)` vector of u16 ids, calls `AllocateNewProperty 0x140c0e690(obj, w[id], ...)`, maps index via `0x141fea380(asset,w[id])`, stores `q[obj+0x10][index*8]=block`. So ids are the same u16 `Properties` group numbers the lookup searches; property table `0x145f0a110` maps number→name; factory `0x141feb9b0` chooses block class by same number. **Distinction:** `vt3` returns the placed object's runtime component instance (created by factory) while `0x14209ef50` returns the asset-declared setting block in the asset; same numeric id space, different container/lifetime.
- **117 twin (for cross-reference only, own 117 doc holds details):** slot 2 (`+0x10`) of vtable `0x1457254e0` = `0x14337bc60` (149 B); calls at `0x143270dfe` (364 TileConnector, r8b=1) and `0x143270e21` (338 Blocking, r8=0); third arg dead (overwritten `0x14337bc8b`); 117 components 338 Blocking, 364 TileConnector, 346 ModuleOwner, 424 Street, 403 Mesh, 857 FreeAreaProductivity, 859 LogisticNode, 854 Factory7, 410 Pausable.

### Address table (what code does / finder / viewer use)

| Address | What code does | Finder / bytes | Viewer use |
|---|---|---|---|
| `0x14209ef50` | u16 property lookup in `asset+8` container (inline ≤3 or sorted lower-bound) fills out 0x28 B | entry `40 53 48 89 5c 24 18...` / bytes from job286_1800: `40 53 48 83 ec 40 4d 8b d8 4c 8b d2 48 85 c9`; modes `80 79 28 00/01`; 973 calls | not used yet; entry for settings→code map |
| `0x14209ead0` / `0x14209ed30` | reserve/convert inline→sorted vector (arg2>3) / insert-or-overwrite key | call `0x141fead5d` / `0x141ffa25f` | asset building |
| `0x141fea280` / `0x141feb8e0` | getValueByNumber / hasGroup variable u16 | calls `0x141fea2a5` / `0x141feb905` | generic settings |
| `0x141feb9b0` | property factory by number 0..925 (34,528 B) | `cmp eax,39Dh` `0x141feba2d`; jump table `0x141ff3218` 926 dwords | class/factory dispatch |
| `0x141ff4090` | builds name→index map from 926-entry pointer table | loops 0..925 at `0x141ff4398`; call `0x14045a210(...,926)` `0x141ff40c7` | name lookup |
| `0x145f0a110` | static 926 pointer table number→name string | 926×8 B ends `0x145f0be00` | group names |
| `0x142011190` | Walking typed getter 367 (253 B) | `b8 6f 01 00 00 66 41 89 43 08 e8 90 dd 08 00` | not used yet |
| `0x140ddbc40` | CPropertyWalking tick consumer of Walking getter | reads +0x64/+0x6c/+0x68/+0x70 at `0x140ddbe..` | viewer wind on walking speed |
| `0x140ddbd0f` → `0x140c0fce0` | component by number 321 via CGameObject vt3 slot 3; third arg dead | bytes above; vtable `0x14510ddc0` slot 3 `0x140c0fce0` | component instance by id |
| `0x1452bff08` | Walking class table 9 slots (0 destructor, 1 reader `0x142126d40` 47 tags, 2 stub, 3 base copy `0x142126550`, 4, 5–7, 8 alloc168/copy `0x1421279c0`); ctor `0x1421264e0` 38 B; size 168 B; 854 tables | `slots 0x1452bff08`, `class`, `differ` | generated property reader model |

### Gaps / UNKNOWN (Anno 1800)

- Full layering order base/template/own tags and list merge for 1800 not fully re-proven (slot 3 base getter call checked; old doc lines 249/259/260 stand).
- Factory helpers `0x14209f090` / `0x14209e510` / `0x14209e4e0` not decoded; 926 factory cases not all mapped to ctors/vtables (count/table proven; 10 checked).
- Mode-0 miss count>3 branch fields (`w[container+6]`, `count`) impossible for valid writers, unexplained; `0x1411713e0` 3-entry block unnamed.
- Full byte-form census of all 973 callers approximate; 43 consumer functions list in 1800 answer.