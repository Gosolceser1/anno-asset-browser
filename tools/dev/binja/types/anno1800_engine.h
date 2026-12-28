/* Anno 1800 engine structures for Binary Ninja (tools/dev/bn.exe game=1800 types <this file> apply).
 *
 * Only fields PROVEN in Anno1800.exe are named; every field carries the instruction that proves its offset and width.
 * Unknown space is __padding (left empty by the type parser, docs guide/types/attributes "Structure Padding"),
 * so nothing is invented. Structures are __packed so each field sits exactly at its proven offset.
 * Readers: 0x1400903e0 int32, 0x140090960 float, 0x140077d90 bool (byte), 0x140077c70 file name, 0x140077b40 string.
 */

/* Runtime graphic object node (walked by sub_141cc1370): vtable slot 1 returns the ConfigType index
 * (table 0x145f047c0; 10 = SEQUENCE, 1 = FILE). */
struct AnnoGraphicNode __packed
{
    void* vtable;                       /* +0x00 */
    __padding char _8[0x8];
    void* config;                       /* +0x10 rdi_1[2] in sub_141cc1370: the node's config (e.g. AnnoSequenceConfig) */
    struct AnnoGraphicNode** children;  /* +0x18 *(arg1 + 0x18) in sub_141cc1370 */
    int32_t childCount;                 /* +0x20 *(r15 + 0x20), int32 compare */
    __padding char _24[0xc];
    struct AnnoGraphicNode* nested;     /* +0x30 rbx_1[6] for a type-1 (FILE) child, recursed into */
};

/* SEQUENCE config, serializer 0x141cc8330 (ConfigType 10). */
struct AnnoSequenceConfig __packed
{
    void* vtable;                       /* +0x00 config class vtable */
    __padding char _8[0x10];
    int32_t SequenceID;                 /* +0x18 0x141cc835b (int); matched in sub_141cc1370 against the started id */
    __padding char _1c[0x4];
    bool Looped;                        /* +0x20 0x141cc8371 (bool) */
    __padding char _21[0x3];
    float Speed;                        /* +0x24 0x141cc8387 (float) */
    bool DisableEffects;                /* +0x28 0x141cc839a (bool) */
    bool RestartEffects;                /* +0x29 0x141cc83b0 (bool) */
};

/* MSVC wide string (0x20 bytes). Proven by 0x14007ae70, called on AnnoPropDescriptor +0x48 (0x141f05409): length read at
 * +0x10, capacity compared with 8 at +0x18, text inline below that and behind a pointer from 8 up. */
struct AnnoWString __packed
{
    union { uint16_t* pointer; uint16_t local[0x8]; } text;  /* +0x00 0x14007ae83 mov rax, [rcx] when capacity >= 8 */
    uint64_t length;                    /* +0x10 0x14007aeae */
    uint64_t capacity;                  /* +0x18 0x14007ae7c cmp [rcx+0x18], 8 */
};

/* ANIMATION config, serializer 0x141c8ba80. */
struct AnnoAnimationConfig __packed
{
    void* vtable;                       /* +0x00 */
    __padding char _8[0x10];
    struct AnnoWString FileName;        /* +0x18 0x141c8baa4 lea r8, [rdi+0x18]; "FileName", read by 0x140077c70 */
    int32_t LoopCount;                  /* +0x38 0x141c8babe (int) */
    float Scale;                        /* +0x3c 0x141c8bad4 (float) */
};

/* Sequence track element type 0 (factory sub_141e5d2a0, vtable 0x1451fa5e8), serializer 0x141dbb470: plays a clip. */
struct AnnoTrackElementAnimation __packed
{
    void* vtable;                       /* +0x00 */
    int32_t StartTime;                  /* +0x08 0x141dbb47d */
    int32_t EndTime;                    /* +0x0c 0x141dbb496 */
    int32_t ModelID;                    /* +0x10 0x141dbb4ac */
    int32_t AnimationID;                /* +0x14 0x141dbb4c2 (tail-jump to the int reader) */
};

/* Sequence track element type 3 (vtable 0x1451fa5b0), serializer 0x141dbd170: attached object. */
struct AnnoTrackElementAttached __packed
{
    void* vtable;                       /* +0x00 */
    int32_t StartTime;                  /* +0x08 0x141dbd17d */
    int32_t EndTime;                    /* +0x0c 0x141dbd196 */
    int32_t GUID;                       /* +0x10 0x141dbd1ac */
    bool Looped;                        /* +0x14 0x141dbd1c2 (bool) */
    __padding char _15[0x3];
    int32_t ModelID;                    /* +0x18 0x141dbd1d8 */
    int32_t SkeletonID;                 /* +0x1c 0x141dbd1ee */
    int32_t BoneID;                     /* +0x20 0x141dbd204 (tail-jump to the int reader) */
};

/* Feedback actor fields read when its sequence is started (sub_140ed75d0). */
struct AnnoFeedbackActor __packed
{
    __padding char _0[0x44];
    uint8_t flags;                      /* +0x44 test byte [rcx+0x44], 2; bit 0x2 = start sequence pending, cleared by and 0xfd */
    __padding char _45[0x13];
    uint32_t objectIndex;               /* +0x58 mov r8d, dword [rdi+0x58] -> sub_141c59440 arg 3 */
    __padding char _5c[0x8];
    int32_t sequenceId;                 /* +0x64 mov r9d, dword [rdi+0x64] -> sub_141c59440 arg 4 (SequenceID) */
    int64_t startTime;                  /* +0x68 add rsi, qword [rdi+0x68] -> arg 5 after clock adjust */
    float f70;                          /* +0x70 movss xmm0, dword [rdi+0x70] -> arg 6 (meaning not decoded) */
};

/* .prp prop descriptor, serializer 0x141f05280 (EnginePropSchema). */
struct AnnoPropDescriptor __packed
{
    void* vtable;                       /* +0x00 0x141e91431 mov rax, [rdi]; call [rax+8] */
    __padding char _8[0x10];
    int32_t typeIndex;                  /* +0x18 index into 0x1451f17f0 (9 = no match); effect 0x1451fd340[typeIndex] */
    __padding char _1c[0x4];
    uint8_t state;                      /* +0x20 |= 1 after a read (0x141f05280 end) */
    uint8_t flags;                      /* +0x21 AlwaysVisible 1, Indestructible 2, ForceHighResShadow 4, ForceZPrePass 8, EnableReflection 0x10 */
    __padding char _22[0x26];
    struct AnnoWString MeshFileName;    /* +0x48 0x141f05428 lea r8, [r15+0x48]; "MeshFileName", read by 0x140077c70 */
    void** materialsBegin;              /* +0x68 one material per entry (sub_141f06ef0) */
    void** materialsEnd;                /* +0x70 */
    void** materialsCapacity;           /* +0x78 */
    __padding char _80[0x1b8];
    char VertexFormat[0x20];            /* +0x238 0x141f05412 lea r8, [r15+0x238]; "VertexFormat", read by 0x140077b40;
                                         * layout not decoded, 0x20 = the space up to colors */
    float* colors;                      /* +0x258 16-byte records (r, g, b, 1.0) from Color%d.r/g/b */
    int32_t colorCount;                 /* +0x260 Count */
};

/* Material built from an effect template (sub_141e7ba20 copy), read by sub_141ec99b0. */
struct AnnoMaterialTemplate __packed
{
    __padding char _0[0x10];
    char* entriesBegin;                 /* +0x10 64-byte entries, each read by name (sub_141ecd7f0) */
    char* entriesEnd;                   /* +0x18 */
    __padding char _20[0x50];
    uint8_t flags;                      /* +0x70 bit 0x20 = DisableReviveDistance (sub_141ec99b0) */
};

/* rd3d::CCommandList12 (object: first argument of rd3d::CCommandList12::Create 0x141d43980, kept in r13 from 0x141d439a7). */
struct AnnoCommandList12 __packed
{
    __padding char _0[0x10];
    struct ID3D12GraphicsCommandList2* commandList2;   /* +0x10 0x141d43b5b lea r8, [r13+0x10]; QueryInterface 0x141d43b66 with IID 0x1451f3b28 */
    struct ID3D12DebugCommandList1* debugCommandList1; /* +0x18 0x141d43cd7 lea r8, [r13+0x18]; QueryInterface 0x141d43ce2 with IID 0x1451f3b38 */
};

/* rd3d::CDevice3D12 (object: first argument of rd3d::CDevice3D12::CreateDevice 0x141d45e50, kept in rdi from 0x141d45e6c). */
struct AnnoDevice3D12 __packed
{
    __padding char _0[0xb8];
    struct IDXGIAdapter3* adapter3;     /* +0xb8 0x141d45f00 lea r8, [rdi+0xb8]; QueryInterface 0x141d45f0e with IID 0x1451f38a8 */
};

/* rd3d::CDevice3D11 (object: first argument of rd3d::CDevice3D11::Create 0x141d1fea0, kept in rbx from 0x141d1feb9). */
struct AnnoDevice3D11 __packed
{
    __padding char _0[0x2e8];
    struct ID3DUserDefinedAnnotation* userAnnotation;  /* +0x2e8 0x141d20d3c lea r8, [rbx+0x2e8]; QueryInterface 0x141d20d4a with IID 0x1451f5340 */
};

/* D3D12 command context (RTTI .?AVZFN, base .?AVZDW; table 0x1451f3d10 for object offset 0). The constructor 0x141d388d0
 * stores the table at +0x00 (0x141d388ea). Size: allocation 0x9508 in the context factory 0x141d56230. */
struct AnnoCommandContext12 __packed
{
    void* vtable;                          /* +0x00 0x141d388ea mov [rbx], rax */
    __padding char _8[0x198];
    struct AnnoCommandList12 commandList;  /* +0x1a0 0x141d38f0e lea rcx, [rbx+0x1a0]; call CCommandList12::Create */
    __padding char _1c0[0x8];
    void* commandAllocator;                /* +0x1c8 0x141d38efe mov [rbx+0x1c8], rax: result of 0x141d38570 */
    __padding char _1d0[0x9338];
};

/* Functions: at_<address> gives the function there its type; it keeps its name. */

/* call at 0x140ed76aa: rcx=[0x1462d6d58], edx=player, r8d=actor+0x58, r9d=actor+0x64, stack qword time, float, -1, 0xa6; body writes command 0x59 with 4,4,8,4,4,4 bytes or calls sub_141c555f0 */
int64_t at_141c59440(void* manager, int32_t player, uint32_t objectIndex, int32_t sequenceId, int64_t startTime, float f70, int32_t a7, int32_t a8);

/* objectIndex indexes manager+0x178 (flags manager+0x190); sequenceId passed to sub_141cc1370 */
int64_t at_141c555f0(void* manager, uint32_t objectIndex, int32_t sequenceId, int64_t startTime, bool a5, float f70, int32_t a7, int32_t a8);

/* walks node+0x18/+0x20; child type 0xa (SEQUENCE) whose config+0x18 == sequenceId starts it */
int64_t at_141cc1370(struct AnnoGraphicNode* node, int32_t sequenceId, uint64_t time, float f70, bool a5, int32_t a6, int32_t a7);

/* reads actor+0x44/+0x58/+0x64/+0x68/+0x70 for sub_141c59440 */
void at_140ed75d0(struct AnnoFeedbackActor* actor);

/* SEQUENCE serializer */
int64_t at_141cc8330(struct AnnoSequenceConfig* config, void* serializer);

/* ANIMATION serializer */
int64_t at_141c8ba80(struct AnnoAnimationConfig* config, void* serializer);

/* track element type 0 serializer */
int64_t at_141dbb470(struct AnnoTrackElementAnimation* element, void* serializer);

/* track element type 3 serializer */
int64_t at_141dbd170(struct AnnoTrackElementAttached* element, void* serializer);

/* .prp serializer */
int64_t* at_141f05280(struct AnnoPropDescriptor* prop, void* serializer);

/* material entries reader */
uint8_t at_141ec99b0(struct AnnoMaterialTemplate* material, void* serializer);
