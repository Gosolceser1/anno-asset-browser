# Anno 1800 gameplay map

Runtime gameplay systems of Anno1800.exe (participants, sessions, profiles). Entries migrated from old docs are leads
until confirmed in the exe and the shipped files (AGENTS.md section 3).

## Participants

### Participant id table

- Participant-name table `char*[169]` at `0x14506e1e0` (Anno1800.exe+0x506e1e0, build v18.4.1412158.165273, sha c323fd6b…); last 20 = Mod1..Mod20 (index 149..168); unknown name → 0xffff — [LEAD (old doc, unconfirmed); old doc "live-verified at memory level"] — src: Old docs/anno1800/engine/PARTICIPANT-ID-EXTENSION.md:8-14
- Guards `cmp id,0xa9`: profile reader `FUN_14233ca90` (`0x14233cdc7`), string mapper `FUN_142092440` (`0x14209258a`), CreateParticipant `0x1402655c0`, CreateParticipant_IfNecessary `0x1409b9840`; 309 RIP-relative lea + 72 image-base `[base+index*8+0x506e1e0]` sites + 89 cmp 0xa9 imm32 guards; imm8 `0x14233c63d CMP EBX,0xa9` unproven role — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/PARTICIPANT-ID-EXTENSION.md:10-28, :84-85
- Profile key ParticipantID and roster `<Participant>` name strings; per-session rival count decided elsewhere (picker, difficulty budget) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/PARTICIPANT-ID-EXTENSION.md:68-79
- Live readback of patched process (table[0] Human0, table[149] Mod1, reader bytes `41 81 fd ff ff 00 00`) — [SUSPECT (capture)] — src: Old docs/anno1800/engine/PARTICIPANT-ID-EXTENSION.md:37-56

## Startup and module loading

- Game loads only signed system version.dll (unsigned proxy → exit at startup) — [LEAD (old doc, unconfirmed)] — src: Old docs/anno1800/engine/PARTICIPANT-ID-EXTENSION.md:31-35
