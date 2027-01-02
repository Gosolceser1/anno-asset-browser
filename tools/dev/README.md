# Build and test Anno Asset Browser

For the Windows application, use the [release download](https://github.com/Gosolceser1/anno-asset-browser/releases/latest).
The tools below are optional. They support archive inspection, performance measurements and visual tests.

## Build the browser

Use PowerShell from the repository root on Windows with a working Rust toolchain.
Development builds were checked with Rust 1.101.0. Cargo uses the local workspace and cache in offline mode.

```powershell
$env:CARGO_TARGET_DIR = "$env:TEMP\anno-rust"
cargo build --manifest-path rust/Cargo.toml --release --locked --offline -j 4 -p anno_app --bin anno_asset_browser
& "$env:CARGO_TARGET_DIR\release\anno_asset_browser.exe" --version
```

Run the same executable without `--version` to open the browser. See the
[manual](../../docs/shared/manual.md#for-developers) for the crate layout and the
[migration checklist](../../docs/shared/plans/python-to-rust.md) for remaining comparisons.

## Download

Extract [anno-dev-tools.zip](https://github.com/Gosolceser1/anno-asset-browser/releases/latest/download/anno-dev-tools.zip)
into the checkout so that the executables are in `tools/dev`. Check the source commit in
`DOWNLOAD.txt` before using examples from a newer checkout.

To build the research, comparison, screen and film tools locally, start at the repository root.

```powershell
Push-Location rust
$env:CARGO_TARGET_DIR = "$env:TEMP\anno-rust"
cargo build --release --locked --offline -j 4 -p anno_research -p anno_bench -p anno_screen
cargo build --release --locked --offline -j 4 -p anno_export --bin anno_film
Pop-Location
```

In the zip: `anno_research.exe`, `anno_bench.exe`, `anno_film.exe`, `anno_screen.exe`, `quietly.exe`, `keep_working.exe` and this
file. Not in it, and why: the games' own programs and settings files (they are the studio's: the tools read your own
installed game); `bn.exe` and the plug-in for Binary Ninja (the plug-in still holds the folder of the PC it was built on,
job C17; build them from `rust/binja` and `rust/binja-host`); `anno_radius.exe` (it writes into the running game and was
never tried there). `anno_research.exe` looks for the games where Steam installs them by default; `--exe <file>` names
another place.

All six tools in the ZIP accept `--help`, `-h` and `--version`
as standalone queries. The version is the tool's Rust package version. Use the
commit in `DOWNLOAD.txt` to identify the source. The viewer runs without the
legacy `keep_working` hook.

`anno_bench compare` returns 1 when RGB or opacity differs. It reports them separately
and counts each changed pixel once in the total. When opacity differs, `--out` adds
a fourth panel showing the opacity difference in grey. RGBA PNGs and 32-bit TGAs
with eight attribute bits supply opacity directly. With zero attribute bits the
fourth TGA byte is padding.

**The v0.0.20 download ignores PNG transparency keys.** Builds from `3bab6cc5`
onward read the `tRNS` key in 8-bit truecolor RGB PNGs. Exact matches in all three
channels are transparent. Other pixels are opaque. A keyed image compares equal
to an RGBA image with the same colors and matching opacity.

For leak tests a missing sample after the model appears makes the measurement incomplete.

## What each one is for

| Script | Purpose |
|---|---|
| `anno_research.exe` | Search a whole Anno exe (117 or 1800) or all archives of a game, built from `rust/research`. **First of all `both about <name, asset number or address>`** (about a second): first (`is:`) what the studio's own property file of each game says the tag is (type, default, limits, names; in Anno 1800 a sentence: a lead for what the code does), then what the settings files of both games say, with the defaults, who reads it in the exes, and what our notes and code say. `short <address>`: a whole function as short formulas, in half a second and about a tenth as long as `code` (`--bare`: without the lines on what it calls); read it first, and prove what you claim of a function with `code`. `formula <hex bytes>`: the same for instruction bytes that you type. `run <address> <values>`: a function of the game calculates with your numbers, to check a formula and never as a source of values. `twin`: the likely twin of a function in the other game, or in a newer build (`--other <exe>`); `pattern`: code by its bytes; `number`: where a constant stands and who takes it; `class`, `differ`: tables of functions, their family and where they differ; hits of `field`, `writers`, `global` and `refs` show their instruction. Then: strings and their users, references, who reads and writes fields, from a tag to its reader, whole readers with the classes inside, constants, tables of functions; every archive entry, the files the game sees, all tags; `addresses`: whether the decoded addresses in the Rust sources still fit both exes; `crosscheck`: our Rust code beside the shipped files and the exe (paths and names that are not there, tags that we never read, all readers); `where`: one tag in files, exe and our code. `<game> short <address>`: a whole function as short formulas, the map of it (what one cites comes from `code`); `<game> callers <address>`: who calls it, each call as a formula with what it hands over; `<game> field <offset>`: who reads or writes that place of a structure (all since 2026-12-27). Start it without words for help. Use it before a bridge scan. |
| `anno_research.exe 1800 asset <number>`, `117 property <Name>` | What the installed game itself says (since 2026-12-31), one to five seconds each. `asset`: one object whole, every tag with its value and from whom it has it (itself, its base, its template, the default; `*` where it differs from the default), numbers with the names they stand for; `--only <Property>`, `--changed`. `property`: a row for each tag with its type, limits or choices, default, the studio's sentence (Anno 1800), how many assets say it and what most of them say, which function of the exe takes it into which field, and who of us names it; `--field 0x18` asks the other way round. `--brief`: a dozen lines. `about <number>` and `about <Property>` begin with the same head; hits inside of texts only with `--all`. Lists are told as they are written: how a list of an asset goes together with that of its base is not proven for all kinds. |
| `anno_research.exe 1800 consumers <Property>/<Tag>` | From a setting to the code that uses it (Anno 1800, since 2026-12-31): which functions read the field that the tag goes into, each with its line (`--brief`: six). `consumers Walking` lists every field of the group with its functions. What the tool could not follow is counted by kind: "used nowhere this way sees" is not "unused". It names places to read with `code`, never a value. |
| `anno_research.exe 1800 map` | The map of all 926 groups of settings (number, class, reader, getters, fields, users), three seconds, into `tools/Anno1800.exe.map` (`--map <file>`: another). It is made by itself when it is missing or of another build, and never belongs in the repository. With it `short` writes `f[r2 + 0x5c]{Walking.LeaningMaxAngle}`, only where the pointer comes straight from the group's getter in that function; `--plain`: without. `about` and `property` say where a tag goes and who uses it. |
| Many questions in one start | `short`, `code`, `callers`, `sign`, `consumers`, `about`, `asset`, `property` take several values; `@<file>`: the first word of each line of a file; `--out <folder>`: each answer into a file of its own, and one line for each (size, calls, texts, name). One that fails does not stop the others. |
| `anno_research.exe 1800 whole <address of a line>` | **One formula written out whole**: the value that is worked out there (an address of a line in `short`; `<address>:t13` for what has that name there), with everything from other lines and blocks put in, down to what the function is given, what it reads, its numbers and its calls. Two ways that meet stand as `condition ? a : b`. Below it: when the line is reached, and each leaf once with the instruction that reads it, for settings with their tag. What a loop changes is named with what it begins with and what each round makes of it; what cannot be put in says NOT PUT IN. The C library's math has its name (`sqrt`, `atan2(y, x)`, `fmod`, `cos` ...), in `short` too: each such function is called once with fixed numbers and known by what it gives back; that is kept in `tools/<exe>.math` with the numbers (it may be deleted and is made again; `--no-run`: nothing of the exe is called). `clamp`, `lerp` and `length` only where the code is exactly that. |
| `anno_research.exe 1800 run <function> xmm0=0..1/0.1` | A row of values: `run` once for each, one line each, so that a curve is seen whole. |
| `anno_research.exe 1800 up <address>` | Who runs it: its callers, their callers and so on as a tree (`--depth <steps>`, default 4). What only a table of functions holds is told with the table and the slot; the calls through that slot are counted, for which class they mean is not known. |
| `anno_research.exe 1800 texts cheat "not implemented" debug` | Every readable text of the program that holds one of several words, in large or small letters, each with the code that uses it and what our notes (or the function itself) call that function (since 2027-01-01). Six users of each, all with `--all`; 400 texts, more with `--limit`. "Named nowhere this way sees" is no proof that nothing uses it. `text <words>` stays for one exact spelling and the plain list of places. |
| `anno_research.exe 1800 confirm <doc.md>` | For every address of a doc: is it a place of this exe, does an instruction begin there, do the texts and the bytes beside it in its line still stand in that function. It lists the lines to read again. What holds means only "these bytes still stand there": what they do is for `code` to say, so it replaces no `confirmed <date>`. |
| `anno_research.exe 1800 rebase <old exe> <new exe>` | After an update of a game: where each address of our Rust code is in the new exe, and how it was found (by its bytes, through the code that takes it, or only the twin of its function). Each is a place to look at. Keep the old exe for it. |
| `anno_research.exe 1800 settings <game folder> <rust folder> <file>` | One row for every setting of the game: type, choices, limits, default, how many assets say it and what most of them say, templates, which function takes it and where it puts it, in how many functions it is used (Anno 1800), and which files of ours name it. At the top the areas, each with a word on what our program does with it; that word is written by hand and kept when the table is made again. Kept as `docs/anno1800/engine/names/ANNO1800-SETTINGS.tsv` and `docs/anno117/engine/names/ANNO117-SETTINGS.tsv`; the studio's own sentences only with `said` behind it, never into the repository. |
| `anno_research.exe 1800 changed <old exe> <new exe> [text or address ...]` | What an update of a game changed: every function of the old program beside its own in the new one. Counted: the same, changed, built differently with the same meaning, the same with a call to another function, only in one of them, not decided (with why). Of a changed one: the numbers that became others first, our name for it, its texts, its short form line by line before and after. With words: only those that have one of them. `--out <file.tsv>`: all of them as a table, `--limit`: how many are shown. |
| `anno_research.exe 1800 register <file>` | Every place of the program that a table of our docs explains, one row each: what the code does, what we use it for, what finds it again after an update, who confirmed this very place and when, who signed the section around it (that alone confirms no single place), where the long note stands, and what the row lacks. Kept as `docs/anno1800/engine/names/REGISTER.tsv` and `docs/anno117/engine/names/REGISTER.tsv`. It is made from the docs each time: a gap is mended in the doc that the row names, never in the list. |
| `anno_research.exe 1800 fields` | The names of fields and slots that we have proven, by class, and each line that is not taken, with the reason. They stand in `docs/<game>/engine/names/FIELDS.tsv`, written by hand, one line for each: the class's table of functions, the class, `field` or `slot`, the offset (`0x30`) or number, the name (one word), whose name it is (`game: ` with its text or tag and where that stands, or `ours`), the address of the instruction that takes that field or slot, who confirmed it and when, and what finds the table again. `short`, `whole` and `code` then write `{CTrain.Waypoints}` beside the offset, with `~` before a name of ours; `--plain`: without. After an update `rebase` tells the lines for the new program. |
| A name that stands for a number | `about TrainTransporter` says which number it is, in which table of names of the exe and in which of the game's lists, with the whole list and the functions that take it. Where the two lists differ it says so. |
| `tools/dev/anno1800.settings`, `anno117.settings` | The settings files of the installed games, unpacked once so that `about`, `asset` and `property` need not do it each time (about 630 MB both). Made by itself beside the tool, and anew when an archive of the game changed; may be deleted; never in the repository. |
| `NO ANSWER: ...` | What a question that cannot be answered prints, with the reason, on the same way as the answers (exit code 2). |
| `anno_research.exe 1800 short <function> --to <address>` | Of a long function only the lines that the value there is made of; `--from <address>`: what is made of it. It goes by the names in the lines: what goes through the memory of an object, and under which conditions a line runs, is not followed. |
| `anno_research.exe 117 callers <function> --by 2` | All direct calls of a function put together by what they hand over as argument 2 (counted from 1): which constants, how often, from where. What could not be read is listed. `callers` alone shows 24 callers; `--limit 200` shows more. |
| `anno_research.exe 117 group 424 MilitaryWall` | Which number a group of settings has in the code, and which group a number is; a part of a name lists all that have it. Read from the installed game each time, for an update moves the numbers. |
| `anno_research.exe 1800 callers <function> --uses` (`--field 0x10`) | What the callers do with what it gives back: which fields they read and write, with which numbers these are compared, and how often. |
| `anno_research.exe 1800 readers --any 0x28 0x2c ...` | Functions that use all these offsets through one register, in any width, each with its lines in short (`readers` without `--any`: only floats). |
| `anno_research.exe 1800 copy <folder>` | Whether copied settings files are still those of the installed game, and which assets differ when not. |
| `anno_research.exe 117 sign <address>` | The fewest bytes from that address on that stand nowhere else, with `??` for what an update of the game moves: put them beside an address in a note, `pattern <bytes>` finds the place again in a newer exe. |
| `anno_research.exe 117 database` | Reads a saved Binary Ninja database as a file, without Binary Ninja running (since 2026-12-27): `tools/Anno117.exe.bndb`, or the file named behind it. Two seconds for 11 GB. Writes `tools/Anno117.exe.known`: where the functions begin in the newest saved state and the names that Binary Ninja did not make up (library functions, imports). `short` and `code` then show a function's name in their head and the names of what it calls. Run it again after the database was saved anew. Not in it: cross references and decompiled code. Since 14:35 it also writes `tools/Anno117.exe.carried`: 143,224 uses of 60,402 addresses outside a function that no instruction of that function names; `refs <address>` lists them as `carried` lines and `about` counts them (leads: confirm with `code`). `database weight [file]` tells what makes a database heavy. Both files in 7 seconds. Sources: `rust/research/src/database.rs`, `known.rs`, `states.rs`, `carried.rs`; the layout of the file: `tools/dev/binja/README.md`, "A saved database read as a file". |
| `anno_research.exe both sweep meshes`, `materials`, `cloth` `<game folder> <out.tsv>` | Our readers and the cloth with everything that a game ships: every .rdm read; every ShaderID with its effect, and entries that nobody draws; two seconds of wind on every cloth. Half a minute each. They took the place of three `audit_*` scripts of the Python program. |
| `anno_bench.exe` | For whoever works here, built from `rust/bench`; without words it tells all of its commands. `compare <a> <b> [--out <png>]`: how many pixels of two pictures differ and how much, exit code 1 when any do. `sheet <png> <a,b> [<c,d>]`: pictures side by side. `distances <exe> <game> <cfg> <folder> --switch "--still small"`: an object from many distances with and without a switch, each picture in its turn, compared at once. `tags <file>`: all tags of a FileDB file. `copy new, diff, sync, lost <folder>` and `copy into <folder> <name>`: a copy of `rust/` to work in, what others changed joined into it, and all your files into the project at once with a backup; nothing is written when somebody else has changed one of them. Each copy needs a `CARGO_TARGET_DIR` of its own, and so does a check of the project: with a shared one cargo takes parts of the other copy for new and shows errors that are not there. |
| `bn.exe`, `binja/` | Questions to the open Binary Ninja about the exes in `tools/`, built from `rust/binja`; read `binja/README.md` first. |

The settings files of both games lie as copies in `tools/settings/anno1800` and `tools/settings/anno117` (since 2026-12-31; not in the repository; its `README.md` says what is there): quick to search, but leads only, perhaps older than the installed game. **Never load a whole `assets.xml` into memory** (`Get-Content` into a variable, `ReadAllText`, `[xml]`): it takes 8 GB and holds back every build. `anno_research <game> about <number or tag>` names the line; `[IO.File]::ReadLines((Resolve-Path 'tools\settings\anno1800\assets.xml')) | Select-Object -Skip 2341860 -First 66` shows lines from there; `Select-String` on the file is fine.

Historical installation inventory (main, 2026-12-31, 20:36): `anno_research.exe`, `anno_bench.exe`, `anno_film.exe` and `anno_screen.exe` were built that day from `main` and installed; the research tool answered seventeen trial questions as the one before did (thirteen to the byte, four differ only in the lines of our notes). `quietly.exe` is of 2026-12-31, 18:20; it has no help yet: started with `--help` it looks for a program of that name (job C15). `keep_working.exe`, `bn.exe` and `anno_radius.exe` are of 2026-12-26. The research tool's next parts (`asset`, `property`, `--brief`: job F61) come with their own install.

### Checking names and looking up an asset

checks (Codex Astra, Extra High), 2027-01-01. Tested with a development build through
`08339b1d`. Older downloads may lack these commands.

```powershell
tools/dev/anno_research.exe 117 fields
tools/dev/anno_research.exe 1800 fields
tools/dev/anno_research.exe both about 144837
tools/dev/anno_research.exe 117 asset 144837 --brief
```

`fields` checks the game's `FIELDS.tsv` against its executable. Look for `NOT TAKEN`
even when the command succeeds. A failed instruction check shows the rejected name,
source and reason. A duplicate points to the first accepted line and name.
Use singular `field <offset>` to find instructions that access an offset.

The last command identifies Anno 117's “Phase 2 - Eruption” and lists its properties.
If you type `117 assset 144837`, the tool suggests `asset`. For `1800 fieldz` it
suggests `field` or `fields`. Both typos exit with code 2. Run the corrected command
yourself.

### Measuring mod loading

Use a browser and `anno_bench` built from the same revision. In PowerShell 7,
set `$browser` and `$bench` to their executable paths, `$game` to the game
folder and `$mod` to the ZIP or mod folder. Set `$scratch` to an empty scratch
folder and run these commands from the repository root. Save the log as UTF-8.

```powershell
$log = Join-Path $scratch 'first.log'
$frame = Join-Path $scratch 'first.tga'
& .\tools\dev\quietly.exe picture $browser --test --model $game $mod --check $frame --short --steps *> $log
$browserExit = $LASTEXITCODE
& $bench mod-times $log
"Browser exit $browserExit, analyzer exit $LASTEXITCODE"
```

For a second run use new output names, then run
`& $bench mod-times $log (Join-Path $scratch 'second.log')`. Use the same
game, mod, entry point and graphics settings. Keep each process in its own
log. For the menu path, use `quietly.exe unseen` with `--test --steps --tour`
and the tour file. Include time for the asset list and reference scan to
finish. The menu also measures how the browser chooses a game. The command
line supplies a game directly.

- Read the longest individual durations first. Workers can overlap. Adding
  their times overstates the delay. The elapsed time through `handoff` ends
  when the browser sends a model for loading or shows a report for a mod
  without a model. The list can finish later. An independent catalog refresh
  ends at `list` or `references`.
  Check `OPENED` or the saved image separately for the first visible frame.
- Comparisons use peak times for matching steps. A negative change means the
  second run was faster. `--steps N` can repeat rendering while reusing a
  mounted mod. Start a new process to measure another full load.
- Exit code 1 flags incomplete or inconsistent requests or a comparison with
  no common measurements. Exit code 2 indicates an input or usage error,
  including a log without timing records. Also check the browser's exit code
  and its warnings about missing dependencies.
- Only `--steps` enables `MOD_STEPS` records. They omit paths. Other lines
  in the same log can contain local paths, so review logs before sharing.

### Checking navigation after a UI change

Run a window tour with `quietly.exe unseen`, `--test` and `--tour`. Use an
empty settings folder for each run. Check the selected object, page and
available actions after each transition. A tour can execute every step and
still open the wrong asset. For example, this Anno 1800 sequence tests
whether a new selection immediately replaces the old Forward destination.

```text
game Anno 1800
wait 2
open data/graphics/buildings/production/heavy_06/heavy_06.cfg
wait 2
open data/graphics/buildings/public/institution_03/institution_03.cfg
wait 2
key alt+left
wait 1
open data/graphics/buildings/production/heavy_04/heavy_04.cfg
key alt+right
wait 2
press Asset
tells
```

Check the `object:` transitions. After `heavy_04.cfg`, Forward should be
unavailable and Hospital should stay closed. For a cancellation test, start
with a base game asset, open a large mod and choose *Close mod preview* while
it is loading. Wait past the usual loading time. The selected game, asset
and page should still match the ones you started with. Repeat after the
mod finishes loading to test restoration of the previous selection.

### Testing a slow export

A window tour normally waits up to 120 seconds for an action to finish.
For a large model, put `timeout 300` on its own line immediately before
the export. Queue any `answer` or `stop` instructions first. This example
assumes you have opened a model and supplied the output path.

```text
answer Close
timeout 300
do Export GLB… @ all
tells
```

The timeout accepts 1 to 3,600 whole seconds and applies to the next
action only. It lets the tour continue as soon as the export finishes.
A `wait` after the export adds a delay to the following step. It cannot
extend the export deadline. Verify the file and check the export report
for parts or effects the browser skipped.

### Checking command arguments and incomplete runs

checks (Codex desktop, Astra, Extra High), 2027-01-01. Source through `0a01f208`.
In these PowerShell examples, substitute your own executable paths and frame folder.

```powershell
tools/dev/anno_research.exe 117 fields docs/anno117/engine/names/FIELDS.tsv
tools/dev/anno_research.exe 1800 rebase old/Anno1800.exe new/Anno1800.exe rust
tools/dev/quietly.exe --version
tools/dev/anno_screen.exe --help
tools/dev/quietly.exe look tools/dev/anno_film.exe frames scene.mp4 12.5 1080
```

- `fields` accepts one optional TSV path. After the two executables, `rebase` accepts
  one optional Rust folder. Extra paths or an unreadable field table give exit code 2.
- Run `quietly status`, `--help`, `-h` or `--version` alone. Extra words give exit code 2.
- For a timed screen measurement use `anno_screen.exe <decimal-window-handle> 5`.
  The window must be open and the duration finite and positive. A failed table
  write is reported.
- Film bitrate in megabits per second must fit 1 through 4,294,967,295 bits per
  second. Height must be at least two pixels and the frame must fit the encoder
  buffer. Numbered scene folders take priority and skipped root frames are counted.
- For `anno_bench leaks`, try `--rounds 4 --limits 5,5,1,0.3`. A timeout or a
  short opening count fails even when the completed rounds look stable. Read
  `told.txt` for partial results. Limits must be finite. For both `leaks` and
  `shows`, use a nonempty list and positive repetitions and durations.
- If saving a successful `bn.exe` answer fails, retry with the same ID as described
  in [Binary Ninja instructions](binja/README.md#retrying-an-answer).

For the games and for Blender:

| Script | Purpose |
|---|---|
| `../blender-scripts/studio_worlds_from_blender.py` | Writes `app/studio_worlds.py` and `app/studio_pictures/`; run by Blender. |
| `anno_radius.exe` (Rust; before: `anno1800_radius_uncap.py`, kept until the Rust one was tried in the running game) | Changes the free-area radius in the running game Anno 1800 (docs/anno1800/gameplay/free-area.md); no part of the app. |

Generated files go to `reports/` and `logs/` (both ignored by git).

The Rust program tests itself (`tools/bin/anno_asset_browser.exe`), with `--model "<game folder>" <cfg>` first:

- `--check <file.tga> --short [--show "<name>" <second>]`: one picture without a window, the OpenGL error, and the graphics driver's own warnings (`--driver` for those in the window). Add `--live 0` when it is about distance (simpler meshes, small parts left out, `--as-from`): without a step none of that acts.
- `--check --record <folder> --show "<name>"` (or `all`): a whole show without a window at 60 pictures a second; `trace.jsonl` has a line for each picture, `marks.txt` what was SLOW, each JUMP in brightness (with the pictures before and after it) and each ERROR.
- `--check` draws a stand-in unless `--model <folder of the game> <.cfg or .rdm>` names an object: two objects with the same picture mean that word was missing.
- With `--record ... --show ... --sheet <seconds between pictures>`: `--short` draws only what the sheet needs, `--from <second>` begins later, `--dots 3840x2160` gives wide pictures (a square one cuts off the sides): a film in 4K in a fraction of the time.
- `--views <yaw,pitch,zoom[,x,y,z]> ... [hunt]` with `--check --record <folder> --show "<name>" --limit <second> --dots 3840x2400`: the state at that second from each of these places in 4K, `view_<n>.png` (yaw not negative: 350, not -10). `hunt` looks by itself for what hangs free in the air, writes it by name into `hanging.txt` and takes close-ups of it. People and animals are not in that list: look at them in the pictures.
- `--views` with `--check <file.tga> --short --second <n> --dots 3840x2400` (no show): the same for an object as it stands. x,y,z count in sizes of the object from the middle of its ground, not in metres (`0,0.2,0`); `32m` instead of a zoom: so far away, always the same.

For visual test evidence, render with `--dots 3840x2400` and verify that each
original PNG is 3840 pixels wide and 2400 high. A single number such as
`--dots 3840` makes a square image. Keep the original for any crops. A contact
sheet helps locate a frame. Use the full frame to assess it. A `--ways` log
measures camera movement and needs a separate PNG for visual evidence.

- `--check --times`: how fast it is at 4K.
- `--check <file.tga> --ways` (from v0.0.15; `rust/app/src/film_ways.rs`): plays every show of the open object to the end of its film, without drawing, and tells one line for each: the largest step of the film camera from one picture to the next (in sizes of the object) and its largest turn, the steps that are leaps (more than a quarter of the size or 20 degrees: a cut that is meant shows here too), how long the middle of the object is outside the picture, the fewest corners of its box in a picture, how long the camera stands in the box of a part as that rests, and whether it is home again. A place to look at, not a verdict: then `--views` at that second.
- `--check <file.tga> --sounds` (`rust/app/src/film_sounds.rs`): plays every show of the open object without a window and tells for each sound how often, from when and how loud it plays, how loud it is alone (`SILENT` under -50 dB), and `LATE` when it was told after its moment. How loud one sound is from 15 to 300 m: the ignored test `how_far_a_show_is_heard` of `anno_sound` (ANNO_GAMES, ANNO_SOUNDS=147816:987780395).
- `--test`: a window that keeps to its own part of the main screen: alone it has all of it, beside other tests a quarter, a fifth waits. `--test alone` waits until no other test is there and has the screen for itself. A test that crashes gives its place back.

`tools/dev/keep_working.exe` (`rust/research/src/bin/keep_working`) is no command for a person: Claude Code asks it each time a chat wants to end its turn (`.claude/settings.json`, on the user's word, 2026-12-26). How it decides: the head of `docs/shared/plans/work-lists.md`. A chat without a `Chat:` line there is left alone. To switch it off, take the `Stop` part out of `.claude/settings.json`.

Several chats share this computer. `tools/dev/quietly.exe` gives each command its turn, builds in the order in which they came and what draws the shortest first; one that lacks memory or wants to be alone lets the others go first for ten minutes, then it keeps them back, but only while somebody works and will give memory back (since 2026-12-26, 20:15); run it in the background, and it tells its chat when it is done. **`quietly.exe status`** says who works, who waits and in which order, what is held back, and which programs outside the queue take the most memory; `quietly.exe --help` names the kinds of turn; both start nothing (C15, 2026-12-31):

- `quietly.exe build <command>`: builds, tests, checks. Four at once, while no viewer runs and at least 3 GB are free. While somebody makes a picture, or waits for the memory of those that work, a build begins only with 6 GB free; after ten minutes 3 are enough again, and the next picture comes only when the builds that this one kept waiting have begun. When nobody works, a picture that waits for memory holds nobody back. With less than 6 GB free the builds begin 40 seconds apart, so that each sees what the one before takes (both since 2026-12-26, 22:29). They get only the time of the processor that nobody else wants, on every core (measured 2026-12-26 beside Binary Ninja's analysis: half of the cores made them twice as slow). While the user has the program open they work on half of the cores, from the moment he opens it until he closes it (since 2026-12-27). So leave `nice` and `start /low` away, and give cargo `-j 4`: with `-j 1` or `-j 2` a single large crate is compiled by one or two threads.
- A `build` that draws on the graphics card waits for the second place of those who draw, by itself, and is not ended after 15 minutes: the viewer, `cargo run -p anno_app`, and tests of `anno_app`, `anno_render` and `anno_screen` with `--ignored` or `--include-ignored` (only those open a window for the card; a plain `cargo test -p anno_app` stays a build). It reads the words of the command, of `bash -c "..."` and of a `.sh` file; what a shell works out itself (`$EXE`) it cannot see: say `picture` there.
- `quietly.exe picture <command>`: the viewer without a window (`--check`), when only the picture counts and not the time it takes. Beside builds, with 4.5 GB free; ended like a look. **Two may draw at once, `picture` or `unseen`, and the shortest gets the place that comes free** (C16, 2026-12-31): each counts by the middle time of the last five runs of the same command that ended well (`logs/quietly.log`), a command never seen as 145 seconds, the middle of 1,052 such jobs; who has waited 15 minutes goes before all that asked later. So keep the name and the words of a script that you run again. Four running builds no longer keep a picture waiting, and neither does a build that has waited ten minutes: who draws has a place of its own beside them. Only a build that draws (the `--ignored` tests) needs one of each: compile first with `build`, then ask for those tests alone. A build that a picture kept waiting begins before the next picture. Who begins while another one draws needs 10 GB free. Give each its own settings (`APPDATA`).
- `quietly.exe picture --long <command>` and `quietly.exe unseen --long <command>` (since 2026-12-31): for what takes more than about five minutes. It gets only the second place, as do a `build` that draws and a run of an hour, so that the first one always comes free soon for short jobs. Better still: cut a long job into short ones and ask for a turn for each; above all compile in a `build` (`cargo test --no-run` too) and only then ask for the tests with `--ignored`, for a build that draws has the second place while it compiles.
- `quietly.exe unseen <command>`: a window that nobody has to see. It opens on a desktop of its own, which is on no screen. For tours of the window (below). Not for speed: that needs the real screen. It waits like a `picture`, for either place. Leave time in a tour: beside another one everything takes longer, also its 15 minutes come sooner. A run of `anno_bench leaks` beside another one still tells a leak from none (v0.0.16: +3.34 MB with each opening, alone +3.90), but its level comes out 130 to 200 MB lower: for the exact level run it while nobody else draws.
- `quietly.exe unseen --an-hour-that-the-lead-allowed <command>`: one run of an hour, ended after 70 minutes. Only when the lead has said yes to that run: nobody gets a `look` meanwhile, and only one other can draw.
- `quietly.exe look <command>`: a window, a film or a measurement of speed. Alone and at full speed: it waits for the builds that run, and new ones wait for it. Needs 6 GB free. It is ended after 15 minutes of work.
- **What draws gets a store of built shaders apart from the user's** (since 2026-12-29; `picture`, `unseen`, `look`, and a `build` that waits as a picture does). NVIDIA's driver keeps what it built in `AppData/Local/NVIDIA` below USERPROFILE; the user's was full, so each test program pushed shaders of the user's own programs out, which were then built again while the user waited. quietly sets USERPROFILE to `anno-shader-store` in the folder for temporary files, one for all chats, and CARGO_HOME and RUSTUP_HOME to the real ones. The Documents folder stays the real one (Windows does not take it from USERPROFILE). The separate settings rule below applies to unseen runs. Who sets a USERPROFILE of its own, before quietly or in the script it starts, keeps that one: do so for a measurement of opening times, with an empty folder that holds `AppData/Local/NVIDIA` (without that folder the driver keeps nothing, and each object pays anew). Not covered: a program started without quietly, and the stores of other makers' drivers.

- **Unseen runs get their own settings and cache.** Inherited user defaults for
  `APPDATA` and `LOCALAPPDATA` are redirected independently under
  `%TEMP%/anno-shader-store/unseen/<pid>-<counter>`, including long and hour runs.
  The tool prints the new paths to stderr and preserves explicit scratch folders.
  It stops before launch if isolation fails. Scripts can still change their own
  environment. Verify the log location before starting a long test. For other
  commands that may save settings, supply both scratch paths explicitly.
- `quietly.exe <command>`: at low priority and on half of the cores without a turn, for something small.
- **Short of memory a job is held back, not ended** (user rule, 2026-12-27; all four kinds with a turn, builds too). With 2.2 GB free it all but stands still and takes no more; it goes on with 2.8 GB free, or after half a minute for a try, one held job at a time. Its line says `held back` and `goes on`; a look that was held says that its times do not count. One held job is ended only when 0.5 GB stay free for eight seconds, or when all held jobs stand for three minutes with less than 1.2 GB: exit code 75, ask again. So no chat needs a memory guard of its own that ends jobs.

A tour uses the window of the Rust program by itself and writes down what each control does: `tools/dev/quietly.exe unseen <exe> --tour <file>`. For a repeatable settings location set both `APPDATA` and `LOCALAPPDATA` to dedicated scratch folders before starting it. One step a line in the file: `game Pax Romana` or `game 1800`, `open <file>`, `search <text>`, `choose <line>`, `press <text> [#n]`, `do <command> [@ <menu>]`, `each <menu>`, `each all`, `each part`, `each line`, `skip a; b` (never use these), `write <field> <text>`, `key [ctrl+][alt+][shift+]<name>`, `answer <button or path>`, `wait <seconds>`, `tells` (all that is in the window, each part with its hint; the time with the hint the resting mouse would get), `reads <field>` (the text of a field such as `Messages`, `Facts`, `InText`, a line each), `look <file.png>` (the window as it is drawn, and each further window of the program as `<name>_<n>.png`), `picture <name>`, `row <n> [menu]` (a click on that row of the list, or its menu), `sign <n>` (a click on the sign before the thing in that row), `pull <from> <to>` (the mouse held down from one row to another), `wheel list|picture [notches]`, `size <wide> <high>`, `slide <n> <0 to 1>` (the n-th slider), `light <n> [twice | 0 to 1]` (a slider of the light settings), `panel tells` | `panel press <box or button>` | `panel write <n> <text>` (the whole panel of the light settings, one box or button of it, or the field of the n-th slider; from v0.0.15), `stop <seconds>` (Stop is pressed so long after the next job began), `shut` (every window but the main one). After each step the tour says what changed; a step that cannot be done says WRONG. Skip what writes outside your scratch folder. "Save picture (PNG)" and F12 write below Temp on a tour (from v0.0.15; set `TEMP` and `TMP` to your scratch folder), before that into the pictures of the user: skip them there.

Each job leaves one line in `logs/quietly.log`: when it asked, which turn, how long it waited and worked, the most memory that all its programs together had asked Windows for (more than what lies in the computer's memory at once) and the seconds of the processor, how it ended, whether it was held back (and which programs outside the queue were the largest then) or halved, the folder and the command. A job that is ended together with `quietly.exe` from outside leaves none. Over 1 MB the file begins anew (`quietly.log.1` keeps the last one).

The answer is the exit code of the command; 75: no turn, ask again: a picture keeps its place in the line for 90 minutes, a build or a look for 30 (who asks again stands at the end). Who waits for memory says how much is free, how much it needs and who takes it. What each job does now stands in `logs/quietly.now/`, a file each that Windows takes away when the job ends. A command that is ended gives its turn back. A file with the ending `.sh` is started with `bash` in front. The turns count only for what is started this way.
A recorded test tells how much other programs used.

Which tool for which question:

| Question | Tool |
| --- | --- |
| What jumped, froze or failed, and when? | `--check --record` (above) |
| What does the graphics driver say? | `--check --short`, or `--driver` in the window |
| Which drawing pass or thread is the slow one? | View > Inspect in the program (`rust/app/src/limit.rs`, `trace.rs`) |
| Why does this one picture look wrong: each draw call, texture, shader? | RenderDoc (installed; core profile only). For our own viewer's faults, never as a source of game values (AGENTS.md section 2) |
| Did a change alter a picture? | `anno_bench.exe compare` |
| Does the program keep memory, the card's memory, handles or threads, or open slower and slower? | `quietly.exe unseen anno_bench.exe leaks <exe> <new folder> --rounds 4`: the same objects round after round, a table (`told.txt`), exit code 1 over a limit. The program has to lie outside the project, else it writes into its logs. The run ends itself after `--minutes 14`, as a turn ends after 15, and tells what it has: some 80 openings with `--stay 3`, 100 with `--stay 1.1`. `samples.csv` grows while it runs |
| Which show leaves something behind in memory? | `quietly.exe unseen anno_bench.exe shows <exe> <new folder> <list>`: one object plays each show of the list three times (`<show> @ <menu>`, a line each), another object is opened after each time, and what is held there is compared with the time before. Memory goes up and down by some 60 MB from one time to the next, so the row `all` counts: after the last time against before the first. In a window that nobody sees a wait lasts about 2.6 times as long as it says: with `--stay 10` six shows are the most for one run |
| Do the pictures reach the screen evenly? | `anno_screen.exe` (`rust/screen`): `anno_screen.exe <window handle> <seconds>`, for any window. Needs no administrator rights: Windows tells it each change of the screen (desktop duplication); the sums are those of PresentMon |
| Where does compiled Rust spend its time? | the counters of `rust/bridge/src/spent.rs`; Tracy (not installed) for more |

`anno_film.exe <folder> <video.mp4> <megabits> <height>` (`cargo build -p anno_export --bin anno_film`; until it is installed here: in the `target` of who builds it): joins numbered pictures (PNG or TGA; one folder for each scene, its name beginning with a digit) into one H.264 video, 60 a second, 16:9, without sound. Windows writes it, no Blender. The pictures come from `--check --record <folder> --show ... --sheet` of the program.
