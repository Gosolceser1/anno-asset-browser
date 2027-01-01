//! `bn`: puts a question in the queue of the plugin in Binary Ninja and shows the answer.
use anno_binja::job::{USAGE, folder, written};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant, SystemTime};

/// A path given from this folder, made whole: Binary Ninja runs in another one.
fn whole(word: String) -> String {
    let path = Path::new(&word);
    if path.is_relative() && path.is_file() {
        std::path::absolute(path).map_or(word.clone(), |path| path.display().to_string())
    } else {
        word
    }
}

fn wait(id: &str, seconds: f64, out: Option<&Path>) -> Result<(), String> {
    let (answer, job) = (
        folder().join("answers").join(format!("{id}.txt")),
        folder().join("waiting").join(format!("{id}.job")),
    );
    let begun = Instant::now();
    while !answer.exists() {
        if begun.elapsed().as_secs_f64() > seconds {
            return Err(if job.exists() {
                // Nobody took it: it must not run at some later time, when nobody waits for it.
                let _ = std::fs::remove_file(&job);
                "nobody took the job: Binary Ninja is closed, its plugin is not loaded, or a long job is before it".to_string()
            } else {
                format!("it still runs. Ask later: bn answer {id}")
            });
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    deliver(id, &answer, out, &mut io::stdout().lock())
}

/// Consume a successful answer only after it reaches the requested destination.
fn deliver(
    id: &str,
    answer: &Path,
    out: Option<&Path>,
    log: &mut impl Write,
) -> Result<(), String> {
    let retry = |why: String| format!("{why}\nRetry with bn answer {id}");
    let words = std::fs::read_to_string(answer)
        .map_err(|error| retry(format!("{}: {error}", answer.display())))?;
    let (state, words) = words.split_once('\n').unwrap_or(("ERROR", ""));
    if state != "OK" {
        let _ = std::fs::remove_file(answer);
        return Err(words.trim_end().to_string());
    }
    match out {
        Some(path) => {
            if let Ok(target) = path.canonicalize()
                && answer.canonicalize().is_ok_and(|source| source == target)
            {
                return Err(retry("the output file is the queued answer itself".into()));
            }
            std::fs::write(path, words)
                .map_err(|error| retry(format!("{}: {error}", path.display())))?;
            writeln!(log, "{} lines in {}", words.lines().count(), path.display())
        }
        None => log.write_all(words.as_bytes()),
    }
    .and_then(|()| log.flush())
    .map_err(|error| retry(format!("stdout: {error}")))?;
    std::fs::remove_file(answer)
        .map_err(|error| format!("answer {id} delivered but could not remove its file: {error}"))
}

/// The folder `tools`, with the games' exes: this program lies in `tools/dev`.
fn tools() -> Result<PathBuf, String> {
    let own = std::env::current_exe().map_err(|error| error.to_string())?;
    let dev = own.parent().filter(|one| one.ends_with("dev"));
    dev.and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| format!("{}: it must lie in the folder tools/dev", own.display()))
}

fn ask() -> Result<(), String> {
    let (mut game, mut seconds, mut out, mut background) = (String::new(), 60.0, None, false);
    let mut words = std::env::args().skip(1).peekable();
    while let Some(word) = words.peek() {
        match word.split_once('=') {
            Some(("game", name)) => game = name.to_string(),
            Some(("wait", count)) => {
                seconds = count.parse().map_err(|_| format!("{count}: not a number"))?
            }
            Some(("out", path)) => out = Some(PathBuf::from(path)),
            _ if word == "background" => background = true,
            _ => break,
        }
        words.next();
    }
    let words: Vec<String> = words.map(whole).collect();
    match words.first().map(String::as_str) {
        None | Some("help" | "-h" | "--help") => {
            println!(
                "{USAGE}\n\n  answer NUMBER                  the answer of a job in the background"
            );
            return Ok(());
        }
        Some("answer") => {
            return wait(words.get(1).ok_or("NUMBER is missing")?, seconds, out.as_deref());
        }
        _ => {}
    }
    // It takes minutes, and all short questions of the others would wait behind it.
    background |= words.iter().any(|word| word == "in=all");
    let tools = tools()?;
    let now =
        SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |time| time.as_nanos());
    let id = format!("{now:020}-{}", std::process::id());
    let queue = folder().join("waiting");
    std::fs::create_dir_all(&queue).map_err(|error| format!("{}: {error}", queue.display()))?;
    let half = queue.join(format!("{id}.half"));
    std::fs::write(&half, written(&id, &game, &tools, background, &words))
        .and_then(|()| std::fs::rename(&half, queue.join(format!("{id}.job"))))
        .map_err(|error| format!("{}: {error}", queue.display()))?;
    if background {
        println!("asked. The answer: bn answer {id}");
        return Ok(());
    }
    wait(&id, seconds, out.as_deref())
}

fn main() -> ExitCode {
    match ask() {
        Ok(()) => ExitCode::SUCCESS,
        Err(words) => {
            eprintln!("{words}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn a_failed_save_keeps_the_answer_for_retry() {
        let id = "12345678901234567890-123";
        let dir = std::env::temp_dir().join(format!("bn-save-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let answer = dir.join(format!("{id}.txt"));
        let output = dir.join("missing/result.txt");
        let mut log = Vec::new();
        fs::write(&answer, "OK\nfixture\n").unwrap();
        for path in [&output, &answer] {
            let error = deliver(id, &answer, Some(path), &mut log).unwrap_err();
            assert!(error.contains(&format!("bn answer {id}")));
            assert_eq!(fs::read_to_string(&answer).unwrap(), "OK\nfixture\n");
            assert!(log.is_empty());
        }
        fs::create_dir(dir.join("missing")).unwrap();
        deliver(id, &answer, Some(&output), &mut log).unwrap();
        assert_eq!(fs::read_to_string(&output).unwrap(), "fixture\n");
        assert!(!answer.exists());
        assert_eq!(log, format!("1 lines in {}\n", output.display()).as_bytes());
        fs::remove_file(output).unwrap();
        fs::remove_dir(dir.join("missing")).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn stdout_errors_allow_retry_and_server_errors_are_consumed() {
        let id = "12345678901234567890-456";
        let answer = std::env::temp_dir().join(format!("bn-log-{}.txt", std::process::id()));
        fs::File::create_new(&answer).unwrap().write_all(b"OK\nfixture").unwrap();
        let mut full = &mut [0u8; 0][..];
        assert!(deliver(id, &answer, None, &mut full).unwrap_err().contains(id));
        let mut log = Vec::new();
        deliver(id, &answer, None, &mut log).unwrap();
        assert_eq!(log, b"fixture");
        assert!(!answer.exists());
        fs::write(&answer, "ERROR\nserver refused\n").unwrap();
        assert_eq!(deliver(id, &answer, None, &mut log), Err("server refused".into()));
        assert!(!answer.exists());
    }
}
