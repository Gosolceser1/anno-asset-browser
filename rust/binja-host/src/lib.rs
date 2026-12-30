//! The part that Binary Ninja loads. It keeps the list of open views and, for every job in the queue, calls the
//! library `tools/dev/binja/anno_binja.dll` of this project. That library is loaded as a copy and again whenever it
//! changed, so new questions need no new start of Binary Ninja. Only that one file is ever loaded.
use std::ffi::{CString, c_char, c_void};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

/// The version of Binary Ninja's interface that the calls below belong to (`binja/src/core.rs`).
const INTERFACE: u32 = 187;
const LIBRARY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/dev/binja/anno_binja.dll");

#[repr(C)]
struct Destroyed {
    context: *mut c_void,
    view: extern "C" fn(*mut c_void, *mut c_void),
    file: extern "C" fn(*mut c_void, *mut c_void),
    function: extern "C" fn(*mut c_void, *mut c_void),
}

#[link(name = "binaryninjacore", kind = "raw-dylib")]
#[allow(non_snake_case)]
unsafe extern "C" {
    fn BNRegisterBinaryViewEvent(
        kind: u8,
        call: extern "C" fn(*mut c_void, *mut c_void),
        context: *mut c_void,
    );
    fn BNRegisterObjectDestructionCallbacks(calls: *mut Destroyed);
    fn BNNewViewReference(view: *mut c_void) -> *mut c_void;
    fn BNFreeBinaryView(view: *mut c_void);
}

#[link(name = "kernel32", kind = "raw-dylib")]
#[allow(non_snake_case)]
unsafe extern "system" {
    fn LoadLibraryA(path: *const c_char) -> *mut c_void;
    fn GetProcAddress(library: *mut c_void, name: *const c_char) -> *mut c_void;
}

/// Addresses of the views that are open. They are not owned here: an owned one could never be closed.
static VIEWS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

fn views() -> std::sync::MutexGuard<'static, Vec<usize>> {
    VIEWS.lock().unwrap_or_else(|broken| broken.into_inner())
}

extern "C" fn opened(_context: *mut c_void, view: *mut c_void) {
    let mut open = views();
    if !open.contains(&(view as usize)) {
        open.push(view as usize);
    }
}

extern "C" fn closed(_context: *mut c_void, view: *mut c_void) {
    views().retain(|&one| one != view as usize);
}

extern "C" fn not_needed(_context: *mut c_void, _object: *mut c_void) {}

type Run = unsafe extern "C" fn(*const *mut c_void, usize, *const u8, usize);

fn load(from: &Path, to: &Path) -> Option<Run> {
    std::fs::copy(from, to).ok()?;
    let path = CString::new(to.to_str()?).ok()?;
    // SAFETY: both texts end with a 0 and outlive the calls. The library is only ever the project's
    // own `anno_binja.dll`, whose `anno_binja_run` has the signature `Run`; it is never unloaded,
    // so the function stays.
    unsafe {
        let library = LoadLibraryA(path.as_ptr());
        if library.is_null() {
            return None;
        }
        let run = GetProcAddress(library, c"anno_binja_run".as_ptr());
        (!run.is_null()).then(|| std::mem::transmute::<*mut c_void, Run>(run))
    }
}

/// The jobs in the order in which they were given: their names begin with the time.
fn waiting(queue: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(queue) else { return Vec::new() };
    let mut jobs: Vec<PathBuf> = entries
        .flatten()
        .map(|one| one.path())
        .filter(|path| path.extension().is_some_and(|end| end == "job"))
        .collect();
    jobs.sort();
    jobs
}

fn give(run: Run, job: &str) {
    let held: Vec<*mut c_void> =
        // SAFETY: `views` holds only open ones: `closed` takes a view out, under the same lock,
        // before Binary Ninja frees it. From here on the job owns a reference. Not shown: what
        // Binary Ninja does when a view is being closed at this very moment.
        views().iter().map(|&view| unsafe { BNNewViewReference(view as *mut c_void) }).collect();
    // SAFETY: the list and the text live until `run` returns, and their lengths are told with them;
    // each reference of above is given back once.
    unsafe {
        run(held.as_ptr(), held.len(), job.as_ptr(), job.len());
        for view in held {
            BNFreeBinaryView(view);
        }
    }
}

fn serve() {
    let own = std::env::temp_dir().join("anno-rda-extract").join("bn");
    let queue = own.join("waiting");
    let copies = own.join(format!("library-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&queue);
    let _ = std::fs::create_dir_all(&copies);
    let mut loaded: Option<(SystemTime, Run)> = None;
    let mut count = 0;
    loop {
        std::thread::sleep(Duration::from_millis(100));
        for job in waiting(&queue) {
            let changed = std::fs::metadata(LIBRARY).and_then(|file| file.modified()).ok();
            if let Some(changed) = changed
                && loaded.is_none_or(|(known, _)| known != changed)
            {
                count += 1;
                if let Some(run) =
                    load(Path::new(LIBRARY), &copies.join(format!("anno_binja-{count}.dll")))
                {
                    loaded = Some((changed, run));
                }
            }
            let text = std::fs::read_to_string(&job);
            // Without the library the job stays where it is, and the asking program says that nobody took it.
            let (Some((_, run)), Ok(text)) = (loaded, text) else { continue };
            if std::fs::remove_file(&job).is_err() {
                continue;
            }
            // Long jobs must not hold up the short ones.
            if text.lines().any(|line| line == "background") {
                std::thread::spawn(move || give(run, &text));
            } else {
                give(run, &text);
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn CorePluginABIVersion() -> u32 {
    INTERFACE
}

/// For a Binary Ninja that was already open when the plugin came: its Python console can load this library, call
/// `CorePluginInit` and hand over `bv.handle`. After a normal start nobody calls this.
#[unsafe(no_mangle)]
pub extern "C" fn anno_binja_open(view: *mut c_void) {
    if !view.is_null() {
        opened(std::ptr::null_mut(), view);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn CorePluginInit() -> bool {
    let calls = Box::new(Destroyed {
        context: std::ptr::null_mut(),
        view: closed,
        file: not_needed,
        function: not_needed,
    });
    // SAFETY: the functions are in this library, which Binary Ninja never unloads; `calls` is never
    // freed.
    unsafe {
        BNRegisterBinaryViewEvent(0, opened, std::ptr::null_mut());
        // Kept for ever: Binary Ninja calls these until it ends.
        BNRegisterObjectDestructionCallbacks(Box::into_raw(calls));
    }
    std::thread::spawn(serve);
    true
}
