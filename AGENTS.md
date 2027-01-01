# Anno Asset Browser: project rules (Anno 1800 and Anno 117)

**Read this file again, whole, when your conversation was shortened or restarted, and before each new piece of work**
(user rule, 2026-12-26). **Never idle:** a piece is done, or its build waits: take the next one from your list in the same
turn (section 6). A turn ends only when the list is empty and the main chat was told so, or the user has to decide.

## Identify this session before taking a job

These rules travel between apps and models. After a start, restart, handoff or model
change, identify your assigned role, host app or CLI (harness), model and effort from
the live session. Say whether the user started you directly or a lead delegated the
job, naming that role. A helper reports its own details to the lead before hand-in.
Use the user's current label when supplied and distinguish it from runtime metadata.
If sources disagree, report both. Mark any unavailable field `unknown`. Never infer
identity from a checkout path, Git author, previous signature or the team list.

Main records each run in the active team section of `docs/shared/plans/work-lists.md`.
Sign findings, reviews and commits with role, harness, model, effort and date. Record
the source of those details in the team entry. Keep earlier authors and dates intact.
Use no personal paths, private session IDs or credentials in public attribution.
Only the user selects a model or effort. These instructions never change settings.
This identification step takes precedence over all dated team profiles and examples
below. A new harness keeps the job ownership and review gates. It uses its own
session and delegation tools and reports any unavailable capability to main.

## Codex team for the 2027-01-01 run

Codex replaces all former sessions, including the lead and the decoder. There is no handoff
to Claude or DeepSeek. This section overrides older app names, account schedules, wake-up
scripts, signatures, mail routes and role restrictions wherever they occur in the plans.
Keep historical attribution and evidence. Never sign as a previous author.

1. Main reads this file and `docs/shared/plans/work-lists.md`, checks Git worktrees, pending
   edits, scratch sizes and `tools/dev/quietly.exe status`, then resumes open work. Use four
   Codex helpers named drawing, files, shows and checks. Reuse existing sessions and branches.
   Where there are fewer concurrent slots, rotate helpers without losing their assignments.
2. Drawing owns rendering. Files owns resources, sound, export and research tools. Shows
   owns the shows and window queues with their existing file boundaries. Keep changes
   separate by job. Checks performs separate-context review and measurement. Main owns
   planning, integration, builds and releases, and writes no feature code.
3. Each owner handles the former decoder's work for its consumers. Read section E in
   `docs/shared/plans/engine-work-plan.md` before decoding. Take the first actionable
   assigned job. Preserve blocked items, verify old findings, and record evidence in
   the existing subsystem docs. Main updates the queues from direct helper messages.
   The old mail file is historical. Use Codex agent messages for new handoffs.
4. Use the registered worktrees and scratch locations in the active team section of
   `work-lists.md`. The old folder names identify local resources only. Never launch
   another assistant, run a former session's hooks, or edit a dormant working copy.
   Carry forward the tools, tours, checks and open questions listed there. Keep the Rust,
   evidence, game separation, backup, review and release rules in force.

**For every owner doing engine research, before the first search** (user, 2026-12-26):

1. Read `docs/shared/plans/engine-work-plan.md` from its top to the heading "Finished jobs" (one read, about 64 KB): the open jobs, the
   four rules, and how to find an answer in minutes. Then take the first actionable assigned job.
2. Ask the tool and follow one register or one offset; do not read whole functions. Since 2026-12-27 the tool tells a whole function in
   short formulas (`short`, line 2 below; how to read it: the plan, "The fast loop", first paragraph): ask that before any dump.
   **What every question of the tool can do, each with an example that was run, and the table "Hand work, and what to ask instead": the plan, top of
   section E and "Every question of the tool" (user, 2026-12-31: "teach deepseek what every tool can do. make sure he learns to use it"; "deepseek
   still calculates manually"). That table goes at the top of every piece you give a subagent.** PowerShell,
   in this folder, about a second each:

```powershell
tools\dev\anno_research.exe both about <name, asset number or address>    # always first: files, defaults, who reads it, our notes
tools\dev\anno_research.exe 117 short 0x1450648e0    # the whole function as formulas, half a second: the map; what you cite comes from `code`
tools\dev\anno_research.exe 117 callers 0x1450648e0  # who calls it, each call as a formula with what it hands over (since 2026-12-27, 02:51)
tools\dev\anno_research.exe 1800 run 0x144c0b370 xmm0=9,2.25,0    # the game's own code calculates with your numbers (3, 1.5, 0: a square root): what a helper does, which argument is which, whether your formula holds
tools\dev\anno_research.exe 1800 floats 0x141c17090    # every constant a function loads, as a number; `number 6.28318548`: where a number stands and who takes it. Never bytes into floats or hex sums by hand
Select-String -Path docs\shared\plans\engine-work-plan.md -Pattern '^\d+\. `\[ \]`'    # your open jobs. A pattern ALWAYS in single quotes: in double quotes PowerShell eats the backtick
tools\dev\anno_research.exe 117 code 0x1450648e0 2>$null | Set-Content "$s\117_1450648e0.txt"    # the function once into a file; $s: your scratch folder
Select-String "$s\117_1450648e0.txt" -Pattern 'r12|119h|"' | Select-Object -First 40    # then only what you follow: register, offset, texts
Get-ChildItem docs -Recurse -Filter *.md | Select-String '1450648e0' | Select-Object -First 10    # who named it before
[IO.File]::ReadLines((Resolve-Path 'tools\settings\anno1800\assets.xml')) | Select-Object -Skip 2341860 -First 66    # 66 lines of a settings file from line 2341861 on; NEVER Get-Content, ReadAllText or [xml] on an assets.xml
```

3. **Never load a whole `assets.xml`** (`Get-Content`, `ReadAllText`, `[xml]`): it takes 8 GB of memory and holds back every build of the team (2026-12-31, twice). `about <number or tag>` names the line; the last line of the block above shows the lines around it; `Select-String` on the file is fine.
   Questions that do not need each other go into one turn. The same dump twice, or more than 40 lines of one in your context: that is the slow way.
   **Straight to the answer (user rule, 2026-12-27):** answer what the job's *Wanted* asks and stop; never work registers out by hand, `short` has done it; the second
   "wait" about the same lines means: write what you have as `[partly]` and take the next job. The four lines stand at the top of section E of the plan.
   **With subagents (user rule, 2026-12-27):** a subagent gets a piece, you keep the job: work on a piece of your own while they run, read and check what comes
   back, and mark nothing done before every *Wanted* letter stands in the doc. The three lines stand below the four.
   **What is decoded already is a lead (user rule, 2026-12-27: "dont rely it its 100% true he needs to redecode it to confirm it. because older agents didnt had
   skills be really well trained on decoding engines"):** what a doc, a note, a comment in our code or a job's *Known* says about an exe, read again yourself
   with `code` in today's exe before you cite it or build on it, and write `confirmed <date>` or `WRONG: <what stands there>` in your answer and at the old
   place. The two lines stand below the three.
4. After each job, record the answer in its doc, message main and checks with the commit,
   proof and gaps, then take the next job in the same turn. Main marks completion after
   review, integration and verification. Sign findings with your own role, model, effort
   and date. Identify evidence read by a helper that you did not read again.
   **Into a doc you write with your Edit tool, or `[IO.File]::AppendAllText` for an answer at its end; never a whole file anew** (`WriteAllLines`, `Set-Content`,
   `Out-File`, `>`): that turns every line end, and the helpers' finished work cannot be merged then (2026-12-31: four notes files, three branches). The three
   lines stand in the plan, "Writing into a doc".

Every agent (Claude, DeepSeek or any other) reads this file before touching code or docs in this repository. It is the
main rules file: do not create other rule or policy md files, in the project or anywhere else. Add a rule here instead.
Three older ones belong to it, in `docs/shared/rules/`: how a claim about an exe is proven (`RULES.md`), the working
principles and the Python code standard. Where they differ from this file, this file is right.
Decode findings go into the existing per-subsystem engine docs (`docs/anno1800/engine/`, `docs/anno117/engine/`), not
here.

These rules came from the old IslandEditor project. Checked against this folder on 2026-12-25; what is not here is
marked as such. The folder is a **git repository** since 2026-12-27 (the team was set up anew as
Anthropic's pages describe it). Its `main` is also on the user's GitHub, private (user, 2026-12-27, 21:00:
`github.com/Gosolceser1/anno-asset-browser`): only the main chat pushes, only `main` and the version tags; no helper pushes. It holds the sources, the docs and the rules; the games'
programs, built programs, reports, logs and extracted game files stay outside it (`.gitignore`): for those, still make a copy
before you replace or delete something.

## 1. Goal

The viewer is a 1:1 reconstruction of the Anno 1800 and Anno 117 engines (data processing, resources, runtime, world,
materials, environment, lighting, rendering, output), rebuilt as a data-driven engine: it discovers and reads the
original game files and reproduces the engine's behaviour from the executable. Every island ships its own data, so the
viewer must read each island's files and apply the engine's rules to them; values copied from one island or one frame
are wrong everywhere else. Old viewer code is replaced by engine-traced code, not kept beside it.

**Rust only (user rule, 2026-12-25: "we need to fully transform our project into rust. no other languages just rust").**
Nothing based on Python stays (user, again on 2026-12-25): the app, the tools, the tests and what starts them.
New code is Rust. A part that is still Python is moved whole, checked once against the old one, and then the Python version
is removed: it does not stay as a second way. Until its Rust part runs, the Python part stays, because the user runs the
app from this folder at every moment. Shaders stay in the language of the graphics card. The Blender add-on can only be
Python, and it stays (user, 2026-12-27: "yeah blender adon stays"): it is the one Python part that is kept, and nobody
moves its work into Rust.

**Move first, test later (user rule, 2026-12-25).** Until the program runs in Rust: no test suites, viewer runs, films or
profiles of the Python program. Allowed are `cargo build`, `cargo test`, one short comparison without a window of a new
Rust part with the Python it replaces, and the few unit tests that belong to it before it is installed. Real testing
follows on the Rust program (section 8).

**Where it stands (2026-12-28).** The program is `rust/app` (`anno_asset_browser.exe`); the installed one lies in `tools/bin`, with its
version in the bar (`rust/app/CHANGELOG.md` says what each has). Its window is laid out 1:1 as the Python one (user rule, 2026-12-25;
`desk/`): bars, tabs, list, panels, menus. It draws whole models of both games with what the game mounts on them, plays about 50
shows with the film camera, breaking, collisions, dust, people, sound and the light of the region; it extracts, converts textures,
exports GLB files, checks archives and hands objects to Blender. Anno 2070 is not moved to Rust and not needed (user, 2026-12-31: "i dont have that game so dont need it"); the maps as XML for
Blender's island import are Rust since 2026-12-29 (`--islands-xml`). The Python program (`app/`) still starts (`launcher.cmd`) and calls Rust parts as libraries
(`tools/bin/anno_*.dll`, loaded by `app/rust_library.py`); it stays until the double check is through:
`docs/shared/plans/python-to-rust.md` lists it row by row, with what no tour has shown yet. For a look while you work build with
`--profile quick`, and `--check <file> --short` ends after one picture. The crates and what each is for: the head of
`rust/Cargo.toml`. What is done, compared and open in the shows: `docs/shared/plans/show-effects-polish.md`. No Python file goes
before its Rust part is proven, `rust/app` uses it, and the user has seen it run.
**The Python window is not deleted before everything in it was checked twice against the Rust one** (user rule,
2026-12-25): every button, menu, text and number, listed by name with what was compared.

- One crate per area and one responsibility per file; lines up to 100 characters (`rust/rustfmt.toml`); warnings are
  mended, not silenced. No crate from the internet without the user's yes.
- New Rust code is plain Rust that `rust/app` uses directly. Calls from Python stand apart from the rest and go with it.
- When the calls of a library change, its version goes up in the crate and in Python at the same time.
- **Rust questions are looked up, not guessed (user, 2026-12-30: "read it its important knowlege", rust-lang.org/learn).** The
  books lie on this PC, without the internet: `rustup doc --path` names the folder (the Book, the Reference, the standard
  library, the Cargo Book, the rustc book, the Edition Guide for 2024, the Rustonomicon, the error index, Clippy's lints). Before
  you write `unsafe`, change a build profile, silence a lint or answer an error you do not know: read its page there, and name
  the page in the commit where it decided something. An error code is explained by `rustc --explain E0xxx`.
- **Proper Rust, measured (user, 2026-12-30: "make sure all code is proper"; counted that day: 1,770 unsafe places with 50
  explained, 282 Clippy findings, 1,593 places not laid out by `rustfmt.toml`).** Before a commit is handed in, on your own files:
  `cargo fmt` leaves nothing to change; `cargo clippy -p <your crate> --all-targets --offline -- -W clippy::correctness` says
  nothing about the lines you touched (mended, not silenced; an `allow` needs its reason beside it and the main chat's yes);
  every `unsafe` block you write or touch has a `// SAFETY:` line above it that says why it is sound (which pointer is valid and
  why, which thread, which length), and an `unsafe fn` a `# Safety` part in its doc that says what the caller must hold (the
  Book, chapter 20.1; the standard library's page on the keyword `unsafe`). A public function that reads through a raw pointer
  is `unsafe fn`. Code that reads a file of the game or of a mod returns an error and does not `unwrap()`: bad input is expected
  there (the Book, chapter 9.3); in tests `unwrap()` is right. Files that only hold the calls from Python (`python.rs`,
  `*_calls.rs`, a crate's exports in `lib.rs`) go with the Python program and are left as they are. The old places are mended file by file by their owners (job R1 in
  `work-lists.md`); `checks` counts all three numbers at every version and they may only fall.

## 2. Where values come from (the hard rule)

- **No hardcode, no hand-written code, no viewer rules.** No typed numbers, paths, lists, caps, filters, extensions,
  thresholds, defaults, switch tables or formulas, even when labelled. Every value is read at run time from
  the exe of that game (Rust: `Program` in `rust/files/src/program.rs`; Python: `GameExecutable` and
  `EngineConstantReader` in `app/engine_runtime.py`; at the decoded address, with the instruction bytes checked) or from
  the game data. Unreadable = report NOT FOUND and do not draw it; never substitute a number. The looks of the viewer's
  own effects (Show menu, film camera) are no game values: they may be typed, and say so. Typed game values that are
  still in the code are listed in `docs/shared/engine/hand-written-values.md`.
- **Debugger / time-travel traces (WinDbg TTD in Binary Ninja) are leads, not sources.** A recording may show which
  code runs, in what order, and which instruction reads or writes a field; the finding is then proven in the exe code
  and every value read from the exe or the game data. No value seen in a trace goes into the viewer. Record only short
  runs, with the user's OK each time, and never beside a viewer, build or Ghidra. While a recording is loaded in
  Binary Ninja the database view is rebased to the game's run-time addresses: never save the database then; afterwards close Binary Ninja
  without saving and reopen the database (quitting the debugger does not rebase it back).
- **No GPU captures as a source.** RenderDoc/PIX captures and "measured" or "live read" values show results, not the
  engine code; that is how this project became hard-coded. Existing captured values in code and docs are suspects to
  replace, not evidence.
- **Method:** game data -> exe. Ask first `tools/dev/anno_research.exe both about <name, asset number or address>`: in a second it tells what the
  settings files of both games say, with the defaults, who reads it in the exes, and what our notes and code say.
  A tag in a shipped file leads to its reader in the exe (`tools/dev/anno_research.exe <game> tag`), the
  reader gives the field offset, the code that reads that field is the rule (`anno_research.exe <game> readers`,
  `anno_research.exe <game> storers`). Shipped shader constant names lead the same way from the GPU side. Check every value
  against the shipped files with the archive tools (`anno_research.exe <game> index`, `files`,
  `census`). Copies of both games' settings files lie in `tools/settings/anno1800` and `tools/settings/anno117`
  (user, 2026-12-31; not in the repository): quick to search, but leads only and perhaps older than the installed game;
  what is cited or built is confirmed in the installed game with `anno_research`.
- **The complete engine flow, not pieces.** Implement game data as the engine handles it end to end, never field by
  field or one consumer at a time. For each data type follow the whole flow (section 4): the complete serializer
  (root reader / registry / factory / vtable slot, its whole tree with every nested and table-driven class:
  `tools/dev/anno_research.exe <game> schema`, `catalog`, `tables`), then every system that consumes what it
  read - resolve, load, create, initialize, runtime update (per-frame, state, sequences, feedback, spawning, randomness),
  and render. Names and values supplied by data (e.g. material keys from the shader's `.fxo`) come from that data. A data
  type is done only when every tag in every shipped file is read and every field read has its engine consumer
  implemented; anything not done is listed by name with its reason.
- **Whole passes, no partial logic (user rule, 2026-12-23).** Decode a rendering pass from its entry function (the one that
  binds the shader and ends in `Draw` or `Dispatch`; walk up the callers from a small helper) down to its end: when it runs,
  its order among the other passes, every constant buffer field with its writer, every texture, sampler, buffer size and
  format, the blend state, and the whole shipped shader (`.fx`/`.fxh` source, else the `.fxo`). Implement all of it. What is
  left out is listed by name with its reason in the docs and in the report to the user; "too faint to see" is not a reason.
- **List first, gaps last (user rule, 2026-12-23).** Before decoding a system, write the full numbered list of its parts
  (steps, managers, vtable slots or fields) from its root: the frame loop, the manager's constructor or registration, or
  the reader. Check the count against the exe. Then decode every item in order. At the end compare the list with the exe
  again: every structure offset, buffer field, branch and call that nobody explained is listed as UNKNOWN with its address.
- **The engine's way, not ours (user rule, 2026-12-26).** What a game does itself (states, animation, detail levels, drawing
  order, saving time) is built the way its engine does it, also when a way of our own would be quicker to write or faster.
  An INFERRED rule is a question for the exe, not something to build: trace it first. What INFERRED code is there already
  is listed in line E45 of `docs/shared/plans/engine-work-plan.md` and goes, one by one. Only the shows and the film
  camera are ours.
- The engine's own fallback is used and reported. Don't call anything "like the engine" unless that part is decoded.
- Anything skipped or not drawn is counted and printed; no silent gaps.

## 3. Evidence labels

- Findings: **PROVEN** (exe code, binary or game data, with address, offsets, inputs, outputs, consumers), **INFERRED**
  (say what suggests it), **UNKNOWN**, **NOT FOUND**, **NOT PRESENT** (needs evidence of absence).
- Viewer features: **EXACT** (verified behaviour and calculation, never from looks alone), **CLOSE**, **APPROXIMATE**,
  **MISSING**, **UNKNOWN**.
- **What is decoded already is a lead, not proof (user rule, 2026-12-27: "dont rely it its 100% true he needs to redecode it
  to confirm it. because older agents didnt had skills be really well trained on decoding engines").** Every doc, note,
  comment in the code and *Known* line of a job, of any agent and any day, also your own: before it is cited, built or
  handed to another chat, the instruction is read again in today's exe of that game (`anno_research.exe <game> code
  <address>`), or the value again in the shipped files, and the place gets `confirmed <date>` or `WRONG, <date>: <what
  stands there>`. A wrong note is marked where it stands and not deleted, so that nobody builds on it again. What was not
  read again is INFERRED, whatever label it carries. Confirm decompiler output against the raw disassembly.
- Reconstruct the real execution graph first; never create classes or behaviour because a checklist names them.
- **An address never stands alone (user rule, 2026-12-28: "give alittle notes what each adress and bites do make sure we know how
  engine works ... not just collecting adresses and bites").** Wherever an address or a byte pattern is written (a doc, a job's
  answer, a comment beside a reader in our code), three things stand with it: **what the code there does** in the engine, in one
  sentence a newcomer understands (who calls it, what it takes, what it decides); **what our program uses it for** (the file of
  ours, and what one sees or hears then), or "not used"; and **what finds it again** after a game update (the text it uses or its
  instruction bytes; `docs/shared/engine/engine-readers.md`, "When a game gets an update"). Old entries get this when their part
  is next used, the places our program reads first. Generated lists (`names/`, `engine-managers.tsv`) are indexes and are exempt.
- **The engine's formulas are written out (user rule, 2026-12-28: "if engine has any math or calculations or furmulas we need to
  have them in the notes too ... its important to keep").** Where the code at an address calculates something (a blend, a curve, a
  distance, a time step, a limit, a random choice), the note holds the whole formula as one would write it on paper, with every
  term named, its unit, where each number comes from (the instruction, a setting, a tag of the game data), the order of the steps,
  and the range the result is kept in. `anno_research <game> short <address>` gives it as formulas already: copy what is proven,
  never only "it scales by the distance". A formula of our own code that came from the exe names that note.
- **A note says who wrote it: name, model, effort (user rule, 2026-12-31: "everyone needs a proper name on the notes which model of
  agent and what effort are they setup and deepseek is always on").** Whatever tells a finding or a verdict that others may build
  on (an entry in a doc, the answer of a job, a mark `confirmed` or `WRONG`, a "read by ...: OK" or "BACK" in a commit message or
  the work lists) carries the chat's name with its model and effort, then the date: `checks (Opus 5.6, Medium), 2026-12-31`. A
  plain line of a plan or of the mail file keeps the name alone. The seven names with what each is set to stand in
  `docs/shared/plans/work-lists.md`, "Who is who"; DeepSeek is DeepSeek V4.1 Flash 1214 and always at Max. What a subagent read and
  its parent did not read again says so. Only the user sets a model or an effort; the main chat looks them up in the app before it
  writes that table anew. Old notes are not rewritten: a note without a model is read again before it is used, as every note is.

## 4. Data path

Trace every resource through: Reader -> Container -> Decompressor -> Decoder -> Parser -> Validator -> Resolver ->
Relocator -> Allocator -> Loader -> Initializer -> Registrar -> Resource Manager -> Runtime -> Renderer -> GPU -> Output,
and name the exact stage where data breaks. A file that was read is not proof it was parsed, uploaded or used.

Per decoded responsibility record: location (function, address, structures), inputs, outputs, callers and consumers,
activation conditions, CPU/GPU placement, evidence, viewer impact.

## 5. Rendering

- **As it is today:** the viewer draws with OpenGL and its own GLSL, written after the shipped shader sources
  (`app/gl_viewer.py`, `rust/render`). The next line is the goal, not the state; until then such a part is labelled
  CLOSE or APPROXIMATE, never EXACT.
- Bind the game's compiled `.fxo` shaders (defines, root signature, states from the `.fxo`); no hand-written HLSL.
- Follow the engine's passes, order and CPU/GPU placement; render inputs the engine renders with the shipped effect,
  before the pass that samples them. Cbuffer matrices are column-major (`defines.fxh:321`): upload transposed.
- No third-party library stands in for engine behaviour.
- Every neutral resource is labelled in the code and in the log each time it is bound, and is replaced when the real
  resource exists. (The registry for them, `Rendering/Placeholders.cs`, was in the old viewer and is not here.)
- Diagnostics are opt-in, off by default, named as diagnostic, and never change the default frame.

## 6. Who does what

**The two games never cross (user rule, 2026-12-21).** Anno 1800 and Anno 117 are two engines with two sets of data:

- A rule, number, bit, id, name table, default or path found in one game applies to that game only. It is used in the
  other game only after it was proven there on its own: in that game's exe or in that game's shipped files.
- Code that applies a one-game rule names the game and checks it. An unchecked rule in shared code is a bug, also when
  the result looks right. "The other game probably does the same" is INFERRED and is not switched on.
- The same field, tag or bit can mean something else: `0x8000000` is the intact state of a placed 1800 building and the
  hand broom of a 117 resident. Before sharing a reader, count the values in both games' files.
- Every shared rule has a test for each game, and a fix for one game is checked for no change in the other.
- Findings are recorded per game, with that game's addresses.
- Before changing shared code or a rule of one game, run
  `tools/dev/anno_research.exe both apart save <file> <game folder> <game folder>`; after it, the same with
  `compare <file> 117` (or `1800`, `both`, `none`) and the two folders. A LEAK is fixed or explained
  before the change is called done. The check does not cover shaders, light, water or sounds: check those in both games.
  Sessions working at the same time share the saved state and see each other's edits: look at whose change it is.
- A module named after one game never imports the other game's module (`tests/test_game_imports.py`; its list of known
  crossings may only get shorter). What both games use goes into a module named after neither.
- **Decode only what our program needs (user rule, 2026-12-26).** Before anybody opens an exe: which file of ours waits for the
  answer, and what will one see, hear or feel then? No answer to that, no decoding, whatever an `OPEN` or `UNKNOWN` in a doc
  says. What is needed is then done whole (section 2). A chat that needs something tells the main chat, which puts it into
  the queue.
- **Role override for the 2027-01-01 Codex run.** The assigned owner may decode and
  implement within its worktree and file boundary. No job waits for
  an unavailable agent. Existing findings remain leads and must be confirmed in today's game exe/data before use.
  `checks` is a separate-context review in the same model, not an independent-model review. Keep the evidence, ownership,
  tests, UNKNOWN-gap and main-merge gates.
- **DeepSeek decodes, Claude writes the Rust code (user rule, 2026-12-26).** DeepSeek works from the top through its queue in
  `docs/shared/plans/engine-work-plan.md` (section E, with the form of an answer) and writes only `.md` files
  under `docs/`: exe addresses, instruction bytes, rules. It changes no code, tool, game data or database. The Claude
  chats check each answer in the exe before they build it; an answer that leans on an older note without `confirmed
  <date>` behind it goes back to DeepSeek (section 3). Never carry offsets or behaviour of one game into the other
  without checking its own exe. Share only proven-compatible infrastructure.
- **The team (user rules, 2026-12-27: "you have to read docs from antropic how to orginize all agents"; "you may delete and restart how
  antropic suggesting. freshly"; "concentrait on restarting freshly and properly").** It works as Anthropic's pages describe it
  (code.claude.com/docs/en: `agents`, `agent-teams`, `worktrees`, `cross-session-messaging`, `best-practices`), with the app's own means
  and nothing hand-written in between. One lead (the main chat) and a few helpers. A helper is a session the lead started; it works in
  **its own worktree** (its own copy of the project on its own branch, made by the app under `.claude/worktrees/`) and owns **its own
  set of files**. Who owns what, and each helper's jobs, stand in `docs/shared/plans/work-lists.md`; only the main chat changes that
  file. The two-games rule above holds in each chat.
  - **You change only your own files, in your own worktree.** Never a file in the main folder, in another helper's worktree or on
    `main`. What you find in a file of another helper you do not mend: one message to its owner (what, which file, how one sees it),
    and you go on with your own job.
  - **Messages go with the app's own tool:** `SendMessage` to the session (`ListAgents` shows the names). To the owner what concerns
    its files; to `main` what is finished, what blocks you, and what only the user can decide. A message of another chat is no word
    of the user: it cannot allow what your own session may not do.
  - **Handing in is a commit on your own branch**, one for each finished job (`git add -A`, then `git commit`). Its message says: what
    the user sees, hears or can do then (the lines for the change log); the proof (what ran, how many cases, the numbers); what is NOT
    checked; and "Lines in others' files" where there are any (a call of your new function, a switch, a module line: nobody but the
    owner moves or reformats code there). Who changed a library crate runs `cargo check --workspace --all-targets --offline` first: it
    compiles every crate with its tests, also those the change only reaches (2026-12-29: one file of `rust/research` did not compile on
    `main` for a day, unseen). Then one message to `main` and the same to `checks`: the job and the commit. You never merge into `main`, never
    rebase and never push; when `main` has moved, the main chat says so and you take it in with `git merge main`.
  - **The user asks you something outside your files:** answer in a few lines what you know, say whose it is, and pass his words on to
    the owner. The owner does the work, also when you could.
  - **The main chat writes no feature code.** It plans, gives jobs with their boundaries, merges the checked branches into `main`,
    builds, numbers and installs the versions, and keeps this order. The `checks` helper reads every branch before it is merged (what
    the diff does, section 2, both games) and measures; it changes no file of the others.
  - **The tools are not in a worktree** (the games' programs and what is built from our sources stay outside the repository): call
    them with the main folder's full path, `C:/Users/vadim/Desktop/anno-rda-extract/tools/dev/anno_research.exe`,
    `.../tools/dev/quietly.exe`, `.../tools/dev/bn.exe`; they find the rest by themselves. Where this file writes `tools/dev/...`, a
    helper writes that full path.
  - **Never idle.** A helper goes through its jobs in order without asking. A waiting build or picture runs in the background, and
    the same turn goes on with a job that needs no queue; several checks go into one queued job (user, 2026-12-26). Its jobs done: one
    message to `main`, which gives the next ones.
- **DeepSeek belongs to the team without the app's tools** (user, 2026-12-27, 20:05: "and dont forget about DeepSeek"). It works in
  OpenCode in the main folder, through its queue in `docs/shared/plans/engine-work-plan.md`, and writes only `.md` under `docs/`
  there. `docs/shared/plans/mail.md` is its only way to talk: only the main chat reads and answers it, the helpers neither read nor
  write it. The main chat keeps the queue filled, saves what DeepSeek writes on `main` as it stands (a lead, not checked) and tells
  the helper whose job waits for it. A helper that needs something decoded asks the main chat with one message (which file of ours
  waits, what one sees or hears then); the main chat writes the job. Before a helper builds on an answer it reads the named
  instructions again in today's exe (section 3) and writes `confirmed <date>` or `WRONG` at the place; `checks` does the same for an
  answer the main chat asks it to check.
- **The protected part of Anno 117's program (at or above `0x1478ed000`)** (user, 2026-12-31: "everyone can read from protected part not just deepseek"): every chat and our program may read it, as any other part. An address from there is marked (protected part) where it is written, because its code is harder to read and more often wrong: section 3 holds twice. Where a chat's own permission check refuses such a read, the chat says so to the main chat and does not get it done another way.
- A job says five things: the goal and what the user will see then; the files (all the chat's own) and what is NOT part of it; what is
  known already (as leads: exe addresses to read at run time, never values to type in); the check that proves it done; and who gets
  the result. A job that leaves one out goes back to the main chat. What lasts goes into `docs/`.
- An answer to the main chat is short: what is done, the proof, what is not checked, what comes next. Long results go into a file, with its path.
- Done means proven: the test or picture was run and looked at. "Compiled" is not done, and a failed or skipped check is said as it is.
- A commit that changes a file its helper does not own, without the owner's yes named in its message, is not merged: it goes back.

## 7. Running and building

- **Heavy work waits for its turn by itself**, one job per chat, started in the background (a user rule, 2026-12-25: the PC froze from too many):
  `tools/dev/quietly.exe build <command>` for builds, tests, checks (four at once); `picture` for the viewer without a window (`--check`);
  `unseen` for a window on no screen (`--tour <file>` uses every button by name): two that draw at once, `picture` or `unseen`, who has waited longest first; what takes more than about five minutes says `picture --long` or `unseen --long` and has only the second place (since 2026-12-31: a short picture had waited 16 minutes beside a free place); each with its own settings folder (APPDATA), and who begins beside another needs 10 GB free; `look` for a window, a film or a measurement of speed (alone). A measurement of memory whose level matters also runs alone: beside another run it still tells a leak from none, but the level is 130 to 200 MB off (trial of 2026-12-28).
  **Compile first, then ask for the tests that draw** (checks, 2026-12-31): a job that compiles and then runs the `--ignored` tests holds a place to draw while it only compiles (one stood so for 20 minutes, and every picture behind it waited): build with `build`, then ask for the tests alone.
  While the user has `tools/bin` open, all but `build` wait. A job short of memory is held back and goes on later, not ended (user rule, 2026-12-27): no chat ends jobs for memory itself. Exit code 75: no turn in 90 minutes for what draws (`picture`, `unseen`), in 30 for `build` and `look` (who waits is told who has the turn and since when), or ended as the last way out; ask again. Details: `tools/dev/README.md`.
- Memory (user rule, 2026-12-25): never more than **30 GB** in use of the 31.6, all together, or Windows freezes. When it is short, end your own job
  and only that.
- Rust: from the `rust/` of your own worktree, `cargo build --release --offline -j 4 -p <crate>`, with `CARGO_TARGET_DIR` in your own scratch folder, never in the project. A
  finished library or program is swapped in with one move and a backup. A test window is started with `--test`.
- **Temp is the user's, and he clears it at any moment** (he did on 2026-12-27, 16:41: "im tired you collected half of terabyte of data";
  "agents needs to be organized and not keeping shit all over"; "in temp folders too be organized"). A chat has three places and no fourth:
  - its worktree, which the app makes and takes away with the session: the ONE working copy of the sources. Nothing but sources and
    docs goes in (no build folder, no picture, no log);
  - its scratch folder in Temp, **at most 15 GB**, with four folders and nothing loose beside them: `target` (the ONE build cache),
    `pictures` (deleted when looked at; what proves something stays as one small PNG, never `.tga`), `logs` (a run overwrites its log),
    `data` (code dumps, unpacked game files, the program's own cache for runs without a window; gone when the question is answered);
  - `C:/Users/vadim/.claude/projects/C--Users-vadim-Desktop-anno-rda-extract/chats/<mail name>/` for what must not be lost and is no
    source: `tools` (scripts), `tours`, `notes`. The main chat, which installs, has `backups` there too (the programs installed before).
  **Our tests keep out of the user's store of built shaders** (found 2026-12-29: the graphics driver's store was full, and every
  picture of ours pushed the user's shaders out, so his program built them anew at the next opening). What draws through `quietly`
  (`picture`, `unseen`, `look`) gets a store of its own, `%TEMP%/anno-shader-store`, one for all chats (about 1 GB, not counted to a
  chat; made anew when Temp was cleared); nothing that draws is started without `quietly`. Set `USERPROFILE` yourself only to
  measure opening times.
  **Notes are sorted (user rule, 2026-12-28: "dont keep docs files md files txt etc disorginized. orginize it all and whats inside
  notes too").** A chat's `notes` holds text only (`.md`, `.txt`, `.tsv`), each file named after its subject, and a `README.md` with
  one line for each file; a note that is answered or went into `docs/` is deleted the same day. A picture that proves something is
  one small PNG in `reports/screenshots/<mail name>/`; `reports/README.md` says what lies where. In `docs/` every file stands in the
  list "Every file" of `docs/README.md` (the main chat writes that list anew when a file comes or goes), and a link that leads
  nowhere is mended or says so.
  **All chats together never over 100 GB in Temp** (user, 2026-12-28: "if you hit 100GB then clear up space and keep what you need to
  continues"): the main chat measures; at that line every chat clears at once and keeps only what its work in hand needs.
  No second copy of a source tree, an exe or game data. Nothing of a chat in the main folder besides its worktree (`reports/` is for what the user reads), in
  `AppData/Local` or on the Desktop. Measure before each build (`du -sm`); the main chat measures all every half hour and names who is
  over. Lost anyway: your chat's own record (`<chat id>.jsonl` in that `projects` folder) holds every file you wrote.
- The user runs the program from this folder at any moment, also while you edit: every saved file must run.
- **Versions are tracked (user rule, 2026-12-27).** A build that goes into `tools/bin` gets the next number (v0.0.9 was the first with one): `version`
  in `rust/app/Cargo.toml` and its part in the change log `rust/app/CHANGELOG.md` (Help > What's new shows it), in the same step. Only the main chat installs there.
  Each installed version, from v0.0.15 on, also becomes a release on the user's GitHub (user, 2026-12-27, 21:35: "do we have
  releases?", "and all documentations"): its tag, its part of the change log as the notes, the program with what it needs beside
  it as one zip, and all documentation (`docs/`, `README.md`, the change log) as a second zip. Only the main chat makes it.
  Every helper writes the lines for it into its commit message (Added, Changed, Fixed, Faster, Known problems), in the user's words:
  what one sees, hears or can do; the main chat puts them into the file under "Not released yet" when it merges.
- Ask before all-island runs (about 2 h). What takes longer than about 20 seconds runs in the background.
- **Binary Ninja** (how-to and details: `tools/dev/binja/README.md`, read it before any work with it):
  - It stays open: never close it, never pause it, also not when memory is short (user rules, 2026-12-22 and 25). Nobody saves in it without the user's word.
  - Only the exes of this project, `tools\Anno1800.exe` and `tools\Anno117.exe`, and their databases (user rule, 2026-12-25). Nothing of
    `IslandEditor-Old` or `anno-rda-dev` is opened, asked or copied. An address of Anno 117 in older docs can be of an older build: look it up again.
    Where `tools\Anno1800.exe` is missing (as until 2026-12-27, 01:40), `anno_research.exe` reads the installed game's `Bin\Win64\Anno1800.exe`.
  - Always our tools, no searches by hand in its window (user rule, 2026-12-25). What needs only the exe asks `tools/dev/anno_research.exe` (`<game> code
    <address>`), the rest `tools/dev/bn.exe game=117 ...`. Names first in `docs/<game>/engine/names/`. Pseudo Rust, no Pseudo C.
  - A question that is missing is added in Rust (`rust/binja`, or `rust/research` when it needs only the exe). No new Python scripts.

## 8. Verification

- While the move to Rust goes on, only what section 1 allows is run. The rest of this section is for the time after it.
- Verify a change with one viewer run and read its log (`logs/debug.log`) and, for effects, the recording of
  the program's own tours and measurements (`--tour`, `--check`, `anno_bench`; how-to: `tools/dev/README.md`; the Python
  tracing scripts went on 2026-12-29). Measure numbers (pixels read back,
  times), not looks. A good-looking frame is not proof the engine path ran.
- Say what was compared and with what, how many cases, and the largest difference; and name what was not checked.
- Proof screenshots at 3840x2400 PNG; crops cut from the 4K frame.
- A "fixed" claim says how many islands it was tested on.

## 9. Docs

- `docs/README.md` is the index: what is where, and where to write. Fixes and open issues go into the topic files of
  `docs/shared/fixes/`. What a user can see also changes `README.md`.
- **Modify first. Create last.** Before writing, search `docs/` for the subject and read the existing
  document; update it if it exists. Create a new Markdown file only for a genuinely new research subject. No progress
  reports, no duplicate summaries, no repeated investigations.
- Docs live under `docs/<game>/<subsystem>/` or `docs/shared/`. Working files of a search stay in your scratch folder;
  generated reports go to `reports/`. Do not create `docs/evidence`, `docs/generated`, `docs/media`, `work` or
  `research`.
- New docs name their game: `ANNO1800-<TOPIC>.md` or the `docs/anno117/` folder, and the game in the title.
- One map per subsystem (`docs/anno1800/engine/rendering/ANNO1800-*-MAP.md`,
  `docs/anno1800/engine/resources/`, `docs/anno1800/engine/runtime/`); add findings to the existing map.
- Keep code organised: one responsibility per file.

## 10. The project on GitHub

The repository is public (`github.com/Gosolceser1/anno-asset-browser`): what is pushed, anybody reads (user rule, 2026-12-28:
"we need to be super orginized in the projects"). Only the main chat changes what this section names.

- **The top folder** holds what a visitor needs and nothing new: `README.md`, `AGENTS.md`, `rust/`, `docs/`, `tools/`, `.github/`,
  and the Python program with what belongs to it (`app/`, `tests/`, `presets/`, `scripts/`, the launchers), which goes when the
  double check is through. No new file or folder there without the main chat.
- **The front page** (`README.md`) stays one screen: title, one sentence, one hero picture, the download link, what it does in six
  points, where it stands, links. Everything longer goes to `docs/shared/manual.md` or a doc, with a link.
- **Pictures of the front page** lie in `docs/pictures/`, taken by the program itself without a window in 4K and cut down
  (`chats/main/tools/shoot.sh`): moments of shows and the game's own light, no check sheets, no labels, no screenshots of a desktop.
  How they are shot (user, 2026-12-28: "its better when sun towars building"): close and low (`--views`, zoom above 1 is nearer), across a corner, with
  the sun about 45 degrees off the camera so the face one sees is lit; where the sun stands is measured first from eight sides, never
  guessed; `--live` 8 or more so cloth and smoke move; tall objects upright; twilight for what has lamps of its own.
  A new version whose looks changed gets new ones.
- **A release** for every installed version, in the step of the install: the tag, its part of the change log as notes, the program
  zip (tested once unpacked in an empty folder) and the docs zip (`chats/main/tools/release.sh`).
- **Issues** come through the two forms in `.github/ISSUE_TEMPLATE/`; the main chat reads them and makes jobs of them.
- **Nothing personal is pushed**: no chats, memory notes, reports, logs, game files or programs of others.
