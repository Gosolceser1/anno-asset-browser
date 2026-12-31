//! Blender and the programs that its add-on calls: where they are, whether the add-on in Blender is
//! that of this project, and Blender started with an object (app/external_tools.py, find_blender
//! and _blender_env in app/anno_asset_browser.py, app/blender_setup.py). What runs inside Blender
//! is Python, as Blender takes nothing else.
use std::env;
use std::ffi::OsString;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use anno_files::png_read;

const NO_WINDOW: u32 = 0x0800_0000; // CREATE_NO_WINDOW
const ADDON: &str = "io_annocfg";
/// What the add-on itself says it needs (`bl_info`).
const OLDEST: (u32, u32) = (4, 2);
const LONGEST: Duration = Duration::from_secs(120); // for a Blender without a window
const LONGEST_CHECK: Duration = Duration::from_secs(900); // with a large object in it
const STAGED: &str = "anno-blender-";
const KEPT: Duration = Duration::from_secs(2 * 24 * 60 * 60); // what an ended program left there
/// Enables the add-on, tells it where the programs are, and saves that in Blender's settings.
const SETS_UP: &str = include_str!("blender_sets_up.py");
const SEEDS: &str = "import bpy; bpy.context.preferences.view.show_splash=False; \
                     bpy.ops.wm.save_userpref()";

/// The programs in the order of the page Tools: how each is called there, the variable that names
/// its place, and its files.
pub const TOOLS: [(&str, &str, &[&str]); 4] = [
    ("Blender", "BLENDER", &["blender.exe"]),
    ("rdm4", "RDM4", &["rdm4-bin.exe", "rdm4.exe"]),
    ("texconv", "TEXCONV", &["texconv.exe"]),
    ("FileDBReader", "FILEDB_READER", &["FileDBReader.exe"]),
];

/// What Blender needs of ours, in the folder `tools`.
const ADDONS: &str = "blender-addons";
const SCRIPTS: &str = "blender-scripts";

/// The folder of the project, with those of its folders for Blender.
fn project(needs: &[&str]) -> Result<PathBuf, String> {
    let program = env::current_exe().map_err(|own| own.to_string())?;
    beside(program.parent().unwrap_or(&program), needs)
}

/// The same for a program in *folder*: that folder or one above it. The error says what is missing,
/// where it can be put, and where it was looked for.
fn beside(folder: &Path, needs: &[&str]) -> Result<PathBuf, String> {
    let has = |own: &Path, need: &str| match need {
        ADDONS => source(own).is_dir(),
        _ => own.join("tools").join(need).is_dir(),
    };
    if let Some(own) = folder.ancestors().find(|own| needs.iter().all(|need| has(own, need))) {
        return Ok(own.to_path_buf());
    }
    // Beside the one that is there, else beside the program.
    let begun = folder.ancestors().find(|own| needs.iter().any(|need| has(own, need)));
    let to = begun.unwrap_or(folder);
    let missing = needs.iter().filter(|need| !has(to, need));
    let missing: Vec<_> = missing.map(|own| format!("tools\\{own}")).collect();
    Err(format!(
        "the program's files for Blender are missing. Copy {} from where the program came from \
         into {}. They were looked for in {} and in every folder above it",
        missing.join(" and "),
        to.join("tools").display(),
        folder.display()
    ))
}

fn scripts_of(project: &Path) -> PathBuf {
    project.join("tools").join(SCRIPTS)
}

fn source(project: &Path) -> PathBuf {
    project.join("tools").join(ADDONS).join(ADDON)
}

fn folder(name: &str) -> Option<PathBuf> {
    env::var_os(name).map(PathBuf::from)
}

/// The folders in *own*, the last name first: so the newest version.
fn inside(own: &Path) -> Vec<PathBuf> {
    let found = fs::read_dir(own).into_iter().flatten().flatten().map(|own| own.path());
    let mut found: Vec<PathBuf> = found.filter(|own| own.is_dir()).collect();
    found.sort_by_key(|own| std::cmp::Reverse((version(own), own.clone())));
    found
}

/// Where that one of the `TOOLS` is: *said* by the user, else at the usual places.
pub fn found(tool: usize, said: &str) -> Option<PathBuf> {
    let (_, variable, names) = TOOLS[tool];
    let mut places = vec![PathBuf::from(said)];
    places.extend(folder(variable));
    let mut folders = Vec::new();
    if tool == 0 {
        let homes = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA", "USERPROFILE"];
        for home in homes.into_iter().filter_map(folder) {
            for own in [home.clone(), home.join("Programs")] {
                folders.extend(inside(&own.join("Blender Foundation")));
            }
        }
    } else {
        let tools = project(&[ADDONS]).map(|own| own.join("tools"));
        folders.extend(tools.into_iter().flat_map(|own| [own.join("bin"), own]));
        for editor in [".vscode", ".cursor"] {
            let home = folder("USERPROFILE").unwrap_or_default().join(editor).join("extensions");
            let shipped = inside(&home).into_iter().map(|own| own.join("external"));
            folders.extend(shipped.flat_map(|own| [own.join("FileDBReader"), own]));
        }
    }
    folders.extend(env::split_paths(&env::var_os("PATH").unwrap_or_default()));
    places.extend(folders.iter().flat_map(|own| names.iter().map(|name| own.join(name))));
    places.into_iter().find(|own| own.is_file()).map(itself)
}

/// Blender's launcher starts Blender and ends at once: nobody would hear how Blender ends, and its files would go while
/// it still reads them. The program itself lies beside it.
fn itself(own: PathBuf) -> PathBuf {
    let is_launcher =
        own.file_name().is_some_and(|name| name.eq_ignore_ascii_case("blender-launcher.exe"));
    let beside = own.with_file_name("blender.exe");
    if is_launcher && beside.is_file() { beside } else { own }
}

/// The first two numbers behind "Blender" in *text*.
fn numbers(text: &str) -> Option<(u32, u32)> {
    let low = text.to_lowercase();
    low.match_indices("blender").find_map(|(at, own)| {
        let rest = low[at + own.len()..].trim_start();
        let (first, rest) = rest.split_once('.')?;
        let end = rest.find(|own: char| !own.is_ascii_digit()).unwrap_or(rest.len());
        Some((first.parse().ok()?, rest[..end].parse().ok()?))
    })
}

fn version(own: &Path) -> Option<(u32, u32)> {
    numbers(&own.to_string_lossy())
}

/// Of a Blender whose folder does not say it, that program itself is asked.
fn asked_version(blender: &Path, stop: Option<&AtomicBool>) -> Option<(u32, u32)> {
    version(blender).or_else(|| {
        let own = ends(Command::new(blender).arg("--version"), LONGEST, stop).ok()?;
        numbers(&String::from_utf8_lossy(&own.stdout))
    })
}

/// Run it without a window until it ends, or end it after *longest* or as soon as the job is to *stop*.
fn ends(
    command: &mut Command,
    longest: Duration,
    stop: Option<&AtomicBool>,
) -> Result<Output, String> {
    let command = command.creation_flags(NO_WINDOW).stdin(Stdio::null());
    let mut own = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|why| why.to_string())?;
    // It would wait for ever once a pipe is full: both are read while it runs.
    let reads = |from: Option<Box<dyn std::io::Read + Send>>| {
        thread::spawn(move || {
            let mut all = Vec::new();
            from.into_iter().for_each(|mut own| _ = own.read_to_end(&mut all));
            all
        })
    };
    let out = reads(own.stdout.take().map(|own| Box::new(own) as _));
    let errors = reads(own.stderr.take().map(|own| Box::new(own) as _));
    let since = Instant::now();
    let status = loop {
        match own.try_wait().map_err(|why| why.to_string())? {
            Some(status) => break status,
            None if stop.is_some_and(|own| own.load(Ordering::Relaxed)) => {
                let _ = own.kill().and_then(|()| own.wait());
                return Err("stopped".into());
            }
            None if since.elapsed() > longest => {
                let _ = own.kill().and_then(|()| own.wait());
                return Err(format!("it did not end within {} s", longest.as_secs()));
            }
            None => thread::sleep(Duration::from_millis(50)),
        }
    };
    let taken = |own: thread::JoinHandle<Vec<u8>>| own.join().unwrap_or_default();
    Ok(Output { status, stdout: taken(out), stderr: taken(errors) })
}

/// How the add-on in Blender stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Addon {
    Current,
    Outdated,
    NotThere,
    /// This project has none to put there.
    NoSource,
    /// It is there, but cannot be read.
    Damaged,
    /// Which version of Blender it is, and so its folder, is not known.
    Unknown,
}

/// The place of the add-on for a Blender of that version.
fn target((first, second): (u32, u32)) -> Option<PathBuf> {
    let own = folder("APPDATA")?.join("Blender Foundation").join("Blender");
    Some(own.join(format!("{first}.{second}")).join("scripts").join("addons").join(ADDON))
}

/// The files in *folder* below *at*, without what Python makes of them.
fn files(folder: &Path, at: &Path, found: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for own in fs::read_dir(folder.join(at))? {
        let own = own?;
        let name = at.join(own.file_name());
        if own.file_type()?.is_dir() {
            if own.file_name() != "__pycache__" {
                files(folder, &name, found)?;
            }
        } else if name.extension().is_none_or(|own| own != "pyc") {
            found.push(name);
        }
    }
    Ok(())
}

fn all_files(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    files(folder, Path::new(""), &mut found)?;
    found.sort();
    Ok(found)
}

/// Whether both folders have the same files with the same bytes.
fn is_same(one: &Path, other: &Path) -> std::io::Result<bool> {
    let names = all_files(one)?;
    if names != all_files(other)? {
        return Ok(false);
    }
    for name in names {
        if fs::read(one.join(&name))? != fs::read(other.join(&name))? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn copies(from: &Path, to: &Path) -> std::io::Result<()> {
    for name in all_files(from)? {
        let own = to.join(&name);
        own.parent().map_or(Ok(()), fs::create_dir_all)?;
        fs::copy(from.join(&name), own)?;
    }
    Ok(())
}

/// Without starting Blender, so it can be asked at any moment.
pub fn addon(blender: &Path) -> Addon {
    let Ok(source) = project(&[ADDONS]).map(|own| source(&own)) else { return Addon::NoSource };
    let Some(target) = version(blender).and_then(target) else { return Addon::Unknown };
    if !target.join("__init__.py").is_file() {
        return Addon::NotThere;
    }
    match is_same(&source, &target) {
        Ok(true) => Addon::Current,
        Ok(false) => Addon::Outdated,
        Err(_) => Addon::Damaged,
    }
}

/// The variables that tell the add-on and its programs where all is.
fn tells(command: &mut Command, project: &Path, tools: &[Option<PathBuf>; 4]) {
    command.env("ANNO_RDA_EXTRACT_DIR", project);
    let mut paths = vec![project.join("tools").join("bin"), project.join("tools")];
    paths.extend(env::split_paths(&env::var_os("PATH").unwrap_or_default()));
    if let Ok(own) = env::join_paths(paths) {
        command.env("PATH", own);
    }
    for (tool, own) in TOOLS.iter().zip(tools).skip(1) {
        own.iter().for_each(|own| _ = command.env(tool.1, own));
    }
}

/// Put the add-on into the folder of *blender* and enable it there, unless it is there already and
/// not *forced*. *to*: the folder of extracted files, for an add-on that has none yet. What was
/// done, in lines. *stop*: the job is to end; Blender is ended then, and the error is "stopped".
pub fn sets_up(
    blender: &Path,
    tools: &[Option<PathBuf>; 4],
    to: &Path,
    forced: bool,
    stop: Option<&AtomicBool>,
) -> Result<Vec<String>, String> {
    let project = project(&[ADDONS])?;
    let is_stopped = || stop.is_some_and(|own| own.load(Ordering::Relaxed));
    let version = asked_version(blender, stop).ok_or(if is_stopped() {
        "stopped"
    } else {
        "which version this Blender is, is not known"
    })?;
    if version < OLDEST {
        return Err(format!(
            "Blender {}.{} is older than {}.{}, which the add-on needs; it was left unchanged",
            version.0, version.1, OLDEST.0, OLDEST.1
        ));
    }
    let target = target(version).ok_or("Windows names no folder for the settings of programs")?;
    let source = source(&project);
    let is_there = target.join("__init__.py").is_file();
    if !forced && is_there && is_same(&source, &target).unwrap_or(false) {
        return Ok(vec!["The add-on is up to date".into()]);
    }
    let failed = |why: std::io::Error| format!("{}: {why}", target.display());
    if target.is_dir() {
        fs::remove_dir_all(&target).map_err(failed)?;
    }
    copies(&source, &target).map_err(failed)?;
    let mut command = Command::new(blender);
    tells(&mut command, &project, tools);
    command.args(["--background", "--python-expr", SETS_UP]).env("ANNO_RDA_DEFAULT_FOLDER", to);
    let ended = ends(&mut command, LONGEST, stop);
    if ended.is_err() && is_stopped() && !is_there {
        // Copied for the first time, and Blender never enabled it: the next start would take it
        // for ready. One that was there before stays: Blender has it enabled already.
        let _ = fs::remove_dir_all(&target);
    }
    let text = told(&ended?);
    let is_good = text.contains("ANNO_ADDON_ENABLED (True, True)")
        && text.contains("ANNO_ADDON_PREFS_SAVE_RESULT {'FINISHED'}");
    if !is_good {
        let lines: Vec<&str> = text.lines().filter(|own| !own.trim().is_empty()).collect();
        let last = lines[lines.len().saturating_sub(6)..].join("\n");
        return Err(format!("the add-on was copied, but Blender did not enable it:\n{last}"));
    }
    let mut lines = vec![format!("The add-on is in {}", target.display())];
    let told = text.lines().filter_map(|own| own.strip_prefix("ANNO_ADDON_TOOL_PATH "));
    lines.extend(told.map(|own| format!("  {own}")));
    Ok(lines)
}

/// Blender as the user has it, with nothing open.
pub fn launches(blender: &Path) -> Result<(), String> {
    Command::new(blender).creation_flags(NO_WINDOW).spawn().map(drop).map_err(|own| own.to_string())
}

/// A new folder for what Blender opens; folders that were left there long ago go.
pub fn staging() -> Result<PathBuf, String> {
    let home = env::temp_dir();
    let is_old = |own: &fs::DirEntry| {
        let time = own.metadata().and_then(|own| own.modified()).ok();
        let age = time.and_then(|own| SystemTime::now().duration_since(own).ok());
        own.file_name().to_string_lossy().starts_with(STAGED) && age.is_some_and(|own| own > KEPT)
    };
    let all = fs::read_dir(&home).into_iter().flatten().flatten();
    all.filter(is_old).for_each(|own| _ = fs::remove_dir_all(own.path()));
    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    let own = home.join(format!("{STAGED}{}-{}", std::process::id(), since.as_millis()));
    fs::create_dir_all(&own).map_err(|why| format!("{}: {why}", own.display()))?;
    Ok(own)
}

/// An object for Blender.
pub struct Opening<'a> {
    pub blender: &'a Path,
    pub tools: &'a [Option<PathBuf>; 4],
    /// Made by `staging`; it goes when Blender ends.
    pub staged: &'a Path,
    pub glb: &'a Path,
    /// The .cfg in the staged files of the game, and their root.
    pub cfg: Option<(PathBuf, PathBuf)>,
    /// Up as soon as the job is to end.
    pub stop: Option<&'a AtomicBool>,
    /// Further variables for the scripts.
    pub says: Vec<(&'static str, OsString)>,
}

/// Settings that Blender has once been started with: without any it takes each start for the first
/// one and shows a page over the object. They are made once for each Blender.
fn seeds(blender: &Path, config: &Path) {
    let name = blender.to_string_lossy().to_lowercase();
    let key = name.bytes().fold(0xCBF2_9CE4_8422_2325_u64, |own, byte| {
        (own ^ u64::from(byte)).wrapping_mul(0x100_0000_01B3)
    });
    let Some(home) = folder("LOCALAPPDATA") else { return };
    let home = home.join("anno-rda-extract").join("browser-cache");
    let home = home.join(format!("blender-userpref-{key:016x}"));
    let own = home.join("userpref.blend");
    if !own.is_file() && fs::create_dir_all(&home).is_ok() {
        let mut command = Command::new(blender);
        command.args(["--background", "--factory-startup", "--python-expr", SEEDS]);
        let _ = ends(command.env("BLENDER_USER_CONFIG", &home), LONGEST, None);
    }
    let _ = fs::copy(own, config.join("userpref.blend"));
}

/// Blender with settings and an add-on of its own in the staged folder: those of the user stay as
/// they are. And where the scripts are.
fn ready(own: &Opening) -> Result<(Command, PathBuf), String> {
    let project = project(&[ADDONS, SCRIPTS])?;
    let [config, scripts] = ["blender-config", "blender-scripts"].map(|name| own.staged.join(name));
    let failed = |why: std::io::Error| format!("{}: {why}", own.staged.display());
    fs::create_dir_all(&config).map_err(failed)?;
    copies(&source(&project), &scripts.join("addons").join(ADDON)).map_err(failed)?;
    seeds(own.blender, &config);
    let mut command = Command::new(own.blender);
    tells(&mut command, &project, own.tools);
    command.env("BLENDER_USER_CONFIG", config).env("BLENDER_USER_SCRIPTS", scripts);
    own.says.iter().for_each(|(name, value)| _ = command.env(name, value));
    if let Some(logs) = crate::journal::beside("logs") {
        command.env("ANNO_RDA_LOG_DIR", logs);
    }
    Ok((command, scripts_of(&project)))
}

/// What the scripts open, behind their own names.
fn names(command: &mut Command, own: &Opening) {
    command.arg("--").arg(own.glb);
    if let Some((cfg, root)) = &own.cfg {
        command.arg("--cfg").arg(cfg).arg("--rda-dir").arg(root);
    }
}

/// Open it, and clear away its folder when Blender has ended; *failed* is called when it ended
/// with an error, and gets its number.
pub fn opens(own: &Opening, failed: impl FnOnce(i32) + Send + 'static) -> Result<(), String> {
    let (mut command, scripts) = ready(own)?;
    command.args(["--factory-startup", "--window-maximized", "--python"]);
    command.arg(scripts.join("open_model.py"));
    names(&mut command, own);
    shows(command, own.staged, failed)
}

/// A scene that was saved in Blender, to go on with it.
pub fn opens_again(
    own: &Opening,
    blend: &Path,
    failed: impl FnOnce(i32) + Send + 'static,
) -> Result<(), String> {
    let (mut command, scripts) = ready(own)?;
    command.arg(blend).arg("--python").arg(scripts.join("open_project.py"));
    shows(command, own.staged, failed)
}

fn told(own: &Output) -> String {
    [&own.stdout, &own.stderr].map(|own| String::from_utf8_lossy(own).into_owned()).concat()
}

/// Open it without a window, save it, open that again and write a .cfg of it (blender_check.py).
/// What Blender said; the report itself is where `ANNO_RDA_CHECK_REPORT` says.
pub fn checks(own: &Opening) -> Result<String, String> {
    let (mut command, scripts) = ready(own)?;
    command.args(["--background", "--factory-startup"]);
    for name in ["open_model.py", "blender_check.py"] {
        command.arg("--python").arg(scripts.join(name));
    }
    names(&mut command, own);
    ends(&mut command, LONGEST_CHECK, own.stop).map(|own| told(&own))
}

/// Its picture, made by Blender, as a PNG of that size.
pub fn draws(own: &Opening, to: &Path, size: [u32; 2]) -> Result<(), String> {
    let (mut command, scripts) = ready(own)?;
    command.args(["--background", "--factory-startup", "--python"]);
    command.arg(scripts.join("render_model.py")).arg("--").arg(own.glb).arg(to);
    let said = told(&ends(command.args(size.map(|own| own.to_string())), LONGEST_CHECK, own.stop)?);
    if to.is_file() {
        let file = fs::read(to).map_err(|own| format!("{}: {own}", to.display()))?;
        return fault(&file, size).map_or(Ok(()), |own| Err(format!("Blender's picture {own}")));
    }
    let lines: Vec<&str> = said.lines().filter(|own| !own.trim().is_empty()).collect();
    Err(format!("Blender made no picture:\n{}", lines[lines.len().saturating_sub(6)..].join("\n")))
}

/// What is wrong with a PNG that Blender wrote: broken, of another size than was asked for, or
/// nothing on it (`_validate_rendered_png` of app/anno_asset_browser.py). None: it is good.
fn fault(file: &[u8], size: [u32; 2]) -> Option<String> {
    const LEAST_SPREAD: f64 = 1.0; // of a colour from 0 to 255; less is one flat colour
    let Some(own) = png_read::read(file) else { return Some("is damaged".into()) };
    if own.size != size.map(|own| own as usize) {
        let [wide, high] = own.size;
        return Some(format!("has {wide} x {high} pixels, not {} x {}", size[0], size[1]));
    }
    let all = own.pixels.chunks_exact(own.channels);
    if own.channels == 4 && all.clone().all(|own| own[3] == 0) {
        return Some("has nothing on it that can be seen".into());
    }
    let many = all.len().max(1) as f64;
    let spread = |at: usize| {
        let (sum, squares) = all.clone().fold((0.0, 0.0), |(sum, squares), own| {
            let own = f64::from(own[at]);
            (sum + own, squares + own * own)
        });
        (squares / many - (sum / many).powi(2)).max(0.0).sqrt()
    };
    let is_flat = (0..3).all(|at| spread(at) < LEAST_SPREAD);
    is_flat.then(|| "is empty: it has one colour".into())
}

/// Bring the window of that *program* to the front as soon as it has one, but only from behind a
/// window of ours: who works in another program meanwhile is left alone (`_raise_viewer`).
fn comes_forward(program: u32) {
    use std::ffi::c_void;
    type Calls = unsafe extern "system" fn(*mut c_void, isize) -> i32;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumWindows(calls: Calls, own: isize) -> i32;
        fn GetForegroundWindow() -> *mut c_void;
        fn GetWindowThreadProcessId(window: *mut c_void, program: *mut u32) -> u32;
        fn IsWindowVisible(window: *mut c_void) -> i32;
        fn SetForegroundWindow(window: *mut c_void) -> i32;
    }
    const TRIED: Duration = Duration::from_secs(20); // until then, as in Python
    struct Sought {
        program: u32,
        window: *mut c_void,
    }
    fn owner(window: *mut c_void) -> u32 {
        let mut own = 0;
        // SAFETY: a window that is gone leaves the 0.
        unsafe { GetWindowThreadProcessId(window, &mut own) };
        own
    }
    unsafe extern "system" fn looks(window: *mut c_void, own: isize) -> i32 {
        // SAFETY: *own* is the `Sought` below, which outlives the search.
        let own = unsafe { &mut *(own as *mut Sought) };
        // SAFETY: Windows calls this with a window that it has just found.
        if owner(window) != own.program || unsafe { IsWindowVisible(window) } == 0 {
            return 1;
        }
        own.window = window;
        0
    }
    let since = Instant::now();
    while since.elapsed() < TRIED {
        let mut own = Sought { program, window: std::ptr::null_mut() };
        // SAFETY: `looks` is called only until this returns.
        unsafe { EnumWindows(looks, &raw mut own as isize) };
        if !own.window.is_null() {
            // SAFETY: it takes nothing.
            if owner(unsafe { GetForegroundWindow() }) == std::process::id() {
                // SAFETY: a window that is gone meanwhile is refused.
                unsafe { SetForegroundWindow(own.window) };
            }
            return;
        }
        thread::sleep(Duration::from_millis(250));
    }
}

fn shows(
    mut command: Command,
    staged: &Path,
    failed: impl FnOnce(i32) + Send + 'static,
) -> Result<(), String> {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn AllowSetForegroundWindow(program: u32) -> i32;
    }
    let mut blender =
        command.creation_flags(NO_WINDOW).spawn().map_err(|own| format!("Blender: {own}"))?;
    let program = blender.id();
    // SAFETY: it takes a plain number.
    unsafe { AllowSetForegroundWindow(program) }; // its window may come in front of this one
    thread::spawn(move || comes_forward(program));
    let staged = staged.to_path_buf();
    thread::spawn(move || {
        let ended = blender.wait();
        let _ = fs::remove_dir_all(staged);
        if let Ok(own) = ended
            && !own.success()
        {
            failed(own.code().unwrap_or(-1));
        }
    });
    Ok(())
}

/// `<to>/blender/<game>/<name>.<ending>`, and never one that is there.
pub fn saves_as(to: &Path, game: &str, name: &str, ending: &str) -> PathBuf {
    let clean =
        |own: char| if own.is_ascii_alphanumeric() || "_.-".contains(own) { own } else { '_' };
    let name: String = name.chars().map(clean).collect();
    let name = match name.trim_matches(['.', '_']) {
        "" => "anno_asset",
        own => own,
    };
    let folder = to.join("blender").join(game);
    let first = folder.join(format!("{name}.{ending}"));
    let more = (2..).map(|own: u32| folder.join(format!("{name}-{own}.{ending}")));
    std::iter::once(first).chain(more).find(|own| !own.exists()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_broken_pictures_are_told() {
        let png = |own: &[u8]| anno_files::png::packed(own, 2, 4).unwrap();
        assert_eq!(fault(&png(&[0, 0, 0, 255, 200, 9, 9, 255]), [2, 1]), None);
        assert!(fault(&png(&[7, 7, 7, 255, 7, 7, 7, 255]), [2, 1]).unwrap().contains("colour"));
        assert!(fault(&png(&[0, 0, 0, 0, 200, 9, 9, 0]), [2, 1]).unwrap().contains("nothing"));
        assert!(fault(&png(&[0; 8]), [1, 1]).unwrap().contains("2 x 1"));
        assert_eq!(fault(b"no", [1, 1]).unwrap(), "is damaged");
    }

    #[test]
    fn what_is_missing_for_blender_is_told_with_its_places() {
        let home = env::temp_dir().join(format!("anno-beside-{}", std::process::id()));
        let own = home.join("tools").join("bin");
        fs::create_dir_all(&own).unwrap();
        fs::create_dir_all(source(&home)).unwrap();
        let both = [ADDONS, SCRIPTS];
        assert_eq!(beside(&own, &both[..1]).unwrap(), home);
        // One is there: only the other is asked for, and beside it.
        let why = beside(&own, &both).unwrap_err();
        assert!(why.contains(&format!("into {}.", home.join("tools").display())), "{why}");
        assert!(why.contains(&format!("in {} and", own.display())), "{why}");
        assert!(why.contains(SCRIPTS) && !why.contains(ADDONS), "{why}");
        fs::remove_dir_all(source(&home)).unwrap();
        let why = beside(&own, &both).unwrap_err();
        assert!(why.contains(&format!("into {}.", own.join("tools").display())), "{why}");
        assert!(why.contains(SCRIPTS) && why.contains(ADDONS), "{why}");
        fs::create_dir_all(source(&home)).unwrap();
        fs::create_dir_all(scripts_of(&home)).unwrap();
        assert_eq!(beside(&own, &both).unwrap(), home);
        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn a_version_is_read_from_a_folder_or_an_answer() {
        assert_eq!(numbers(r"C:\Blender Foundation\Blender 5.3\blender.exe"), Some((5, 3)));
        assert_eq!(numbers("Blender 4.10.1 LTS\n"), Some((4, 10)));
        assert_eq!(numbers(r"D:\tools\blender\blender.exe"), None);
    }

    #[test]
    fn folders_are_the_same_whatever_python_left_there() {
        let home = env::temp_dir().join(format!("anno-addon-{}", std::process::id()));
        let [one, other] = ["one", "other"].map(|own| home.join(own));
        for own in [&one, &other] {
            fs::create_dir_all(own.join("deep").join("__pycache__")).unwrap();
            fs::write(own.join("deep").join("a.py"), "1").unwrap();
        }
        fs::write(other.join("deep").join("__pycache__").join("a.pyc"), "x").unwrap();
        assert!(is_same(&one, &other).unwrap());
        fs::write(other.join("deep").join("a.py"), "2").unwrap();
        assert!(!is_same(&one, &other).unwrap());
        copies(&one, &home.join("third")).unwrap();
        assert!(is_same(&one, &home.join("third")).unwrap());

        let launcher = home.join("blender-launcher.exe");
        assert_eq!(itself(launcher.clone()), launcher);
        fs::write(home.join("blender.exe"), "").unwrap();
        assert_eq!(itself(launcher), home.join("blender.exe"));

        let blend = |name| saves_as(&home, "1800", name, "blend");
        let folder = home.join("blender").join("1800");
        assert_eq!(blend("a b!"), folder.join("a_b.blend"));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("a_b.blend"), "").unwrap();
        assert_eq!(blend("a b!"), folder.join("a_b-2.blend"));
        let picture = || saves_as(&home, "1800", "a.b", "png");
        assert_eq!(picture(), folder.join("a.b.png"));
        fs::write(folder.join("a.b.png"), "").unwrap();
        assert_eq!(picture(), folder.join("a.b-2.png"));
        fs::remove_dir_all(home).unwrap();
    }
}
