//! A copy of `rust/` to work in, and the way back.
//!
//! In the folder: rust/ is changed, base/ is what the project was when the two last met. Whoever takes a file into the
//! project compares it with base/ first: where they differ, somebody else has changed it meanwhile.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::Asked;

/// Folders and endings of what is built or half written.
const BUILT: &str = "target";
const HALF: [&str; 2] = ["new_", "new"];
/// What the source takes in from beside it.
const BESIDE: &str = "app/studio_pictures";

struct Places {
    /// rust/ of the project.
    project: PathBuf,
    folder: PathBuf,
}

/// Slashes everywhere, from the root of a tree.
type Files = BTreeSet<String>;

fn told(path: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |why| format!("{}: {why}", path.display())
}

fn files(root: &Path) -> Result<Files, String> {
    fn walks(root: &Path, within: &str, found: &mut Files) -> Result<(), String> {
        let folder = root.join(within);
        for own in fs::read_dir(&folder).map_err(told(&folder))? {
            let own = own.map_err(told(&folder))?;
            let name = own.file_name().to_string_lossy().into_owned();
            let path = if within.is_empty() { name.clone() } else { format!("{within}/{name}") };
            if own.file_type().map_err(told(&folder))?.is_dir() {
                if name != BUILT {
                    walks(root, &path, found)?;
                }
            } else if !HALF.iter().any(|end| name.rsplit_once('.').is_some_and(|own| own.1 == *end))
            {
                found.insert(path);
            }
        }
        Ok(())
    }
    let mut found = Files::new();
    walks(root, "", &mut found)?;
    Ok(found)
}

/// None: it is not there.
fn read(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::read(path) {
        Ok(own) => Ok(Some(own)),
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(why) => Err(told(path)(why)),
    }
}

/// Written anew, so that cargo sees that it is younger.
fn write(path: &Path, own: &[u8]) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(told(folder))?;
    }
    fs::write(path, own).map_err(told(path))
}

fn copy_all(from: &Path, to: &Path) -> Result<usize, String> {
    let all = files(from)?;
    for own in &all {
        write(&to.join(own), &read(&from.join(own))?.unwrap_or_default())?;
    }
    Ok(all.len())
}

/// The project is where this program lies in tools/dev, or where it is started.
fn project() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().ok();
    let beside =
        exe.as_deref().and_then(|own| own.parent()?.parent()?.parent()).map(Path::to_owned);
    let all = beside.into_iter().chain(std::env::current_dir());
    let mut found =
        all.filter(|own| own.join("AGENTS.md").exists() && own.join("rust/Cargo.toml").exists());
    found.next().ok_or("start it from the folder of the project".into())
}

/// What the copy has done to the files.
#[derive(Debug, Default, PartialEq)]
struct Mine {
    /// Changed and new.
    own: Vec<String>,
    gone: Vec<String>,
}

impl Places {
    fn base(&self) -> PathBuf {
        self.folder.join("base")
    }

    fn work(&self) -> PathBuf {
        self.folder.join("rust")
    }

    fn mine(&self) -> Result<Mine, String> {
        let (base, work) = (self.base(), self.work());
        let (before, now) = (files(&base)?, files(&work)?);
        let mut own = Mine { gone: before.difference(&now).cloned().collect(), ..Mine::default() };
        for file in now {
            if read(&base.join(&file))? != read(&work.join(&file))? {
                own.own.push(file);
            }
        }
        Ok(own)
    }

    fn new_copy(&self) -> Result<(), String> {
        let is_used = fs::read_dir(&self.folder).is_ok_and(|mut own| own.next().is_some());
        if is_used {
            return Err(format!("{} is not empty: take another folder", self.folder.display()));
        }
        let count = copy_all(&self.project, &self.base())?;
        copy_all(&self.base(), &self.work())?;
        let beside = self.project.with_file_name("").join(BESIDE);
        if beside.exists() {
            copy_all(&beside, &self.folder.join(BESIDE))?;
        }
        println!("{count} files; change them in {}", self.work().display());
        Ok(())
    }

    /// Take over what others changed. Whether nothing stands against it.
    fn sync(&self) -> Result<bool, String> {
        let (base, work) = (self.base(), self.work());
        let (before, now) = (files(&base)?, files(&self.project)?);
        let mut is_good = true;
        for file in &now {
            let [theirs, old, own] =
                [&self.project, &base, &work].map(|root| read(&root.join(file)));
            let (Some(theirs), old, own) = (theirs?, old?, own?) else { continue };
            if old.as_ref() == Some(&theirs) {
                continue;
            }
            let has_taken = match own {
                Some(own) if own == theirs => true,
                own if own == old => {
                    write(&work.join(file), &theirs)?;
                    println!("took {file}");
                    true
                }
                Some(own) if old.is_some() => self.merges(file, &own, &theirs)?,
                Some(_) => {
                    println!("CONFLICT {file}: new here and in the project");
                    false
                }
                None => {
                    println!("CONFLICT {file}: deleted here, changed in the project");
                    false
                }
            };
            if has_taken {
                write(&base.join(file), &theirs)?;
            }
            is_good &= has_taken;
        }
        for file in before.difference(&now) {
            let own = read(&work.join(file))?;
            if own.is_none() || own == read(&base.join(file))? {
                for root in [&base, &work].into_iter().filter(|root| root.join(file).exists()) {
                    fs::remove_file(root.join(file)).map_err(told(&root.join(file)))?;
                }
                println!("gone {file}");
            } else {
                println!("CONFLICT {file}: changed here, deleted in the project");
                is_good = false;
            }
        }
        Ok(is_good)
    }

    /// Both have changed it. The copy stays as it is when they changed the same place.
    fn merges(&self, file: &str, own: &[u8], theirs: &[u8]) -> Result<bool, String> {
        let [mine, other] = ["merge_mine", "merge_theirs"].map(|name| self.folder.join(name));
        write(&mine, own)?;
        write(&other, theirs)?;
        let mut git = Command::new("git");
        git.arg("merge-file")
            .arg("-p")
            .arg("-q")
            .arg(&mine)
            .arg(self.base().join(file))
            .arg(&other);
        let done = git.output().map_err(|why| format!("git: {why}"))?;
        for path in [&mine, &other] {
            fs::remove_file(path).map_err(told(path))?;
        }
        if !done.status.success() {
            println!("CONFLICT {file}: both changed the same place");
            return Ok(false);
        }
        write(&self.work().join(file), &done.stdout)?;
        println!("merged {file}");
        Ok(true)
    }

    /// Put them into the project. Whether that was done.
    fn gives_to_project(&self, name: &str) -> Result<bool, String> {
        let before = self.folder.join("before").join(name);
        if before.exists() {
            return Err(format!("{} is there already: take another name", before.display()));
        }
        let (base, work, mine) = (self.base(), self.work(), self.mine()?);
        let mut parts: [Vec<(&String, Vec<u8>)>; 2] = Default::default();
        let mut is_good = true;
        for file in &mine.own {
            let there = read(&self.project.join(file))?;
            if there != read(&base.join(file))? {
                println!("CHANGED BY OTHERS {file}: sync first");
                is_good = false;
            }
            parts[usize::from(there.is_some())]
                .push((file, read(&work.join(file))?.unwrap_or_default()));
        }
        if !is_good {
            return Ok(false);
        }
        let half = |file: &str| self.project.join(format!("{file}.{}", HALF[0]));
        // All is written before the first one is taken, and new files come first: the project can be built all the time.
        for (file, own) in parts.iter().flatten() {
            if let Some(old) = read(&self.project.join(file))? {
                write(&before.join(file), &old)?;
            }
            write(&half(file), own)?;
        }
        for (file, own) in parts.iter().flatten() {
            let to = self.project.join(file);
            fs::rename(half(file), &to).map_err(told(&to))?;
            write(&base.join(file), own)?;
            println!("{file}");
        }
        println!(
            "{} files are in the project; what was there: {}",
            mine.own.len(),
            before.display()
        );
        for file in &mine.gone {
            println!("DELETED in the copy, still in the project: {file}");
        }
        Ok(true)
    }

    /// Names that the project has and the copy has not. Whether there are none.
    fn lost(&self) -> Result<bool, String> {
        let mut is_good = true;
        for file in files(&self.project)?
            .iter()
            .filter(|own| own.ends_with(".rs") || own.contains("/shaders/"))
        {
            let [theirs, own] = [&self.project, &self.work()].map(|root| read(&root.join(file)));
            let names =
                |own: Option<Vec<u8>>| names(&String::from_utf8_lossy(&own.unwrap_or_default()));
            let lost: Vec<String> = names(theirs?).difference(&names(own?)).cloned().collect();
            if !lost.is_empty() {
                println!("{file}: {}", lost.join(", "));
                is_good = false;
            }
        }
        Ok(is_good)
    }
}

/// What a source defines: functions, types, constants, and the settings of a shader.
fn names(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        for pair in words.windows(2).take(6) {
            let is_kind = matches!(
                pair[0],
                "fn" | "struct"
                    | "enum"
                    | "const"
                    | "static"
                    | "type"
                    | "trait"
                    | "mod"
                    | "uniform"
            );
            let place = if pair[0] == "uniform" { words.get(2) } else { Some(&pair[1]) };
            if let Some(name) = place.filter(|_| is_kind) {
                let end = name
                    .find(|own: char| !own.is_alphanumeric() && own != '_')
                    .unwrap_or(name.len());
                found.insert(name[..end].to_owned());
            }
        }
    }
    found.remove("");
    found
}

pub fn run(asked: &Asked) -> Result<bool, String> {
    let words: Vec<&str> = asked.words.iter().map(String::as_str).collect();
    let (command, folder, name) = match words[..] {
        [command @ ("new" | "diff" | "sync" | "lost"), folder] => (command, folder, ""),
        ["into", folder, name] => ("into", folder, name),
        _ => {
            return Err(
                "copy new | diff | sync | lost <folder>, or copy into <folder> <name>".into()
            );
        }
    };
    let project = project()?;
    let folder = std::path::absolute(folder).map_err(told(Path::new(folder)))?;
    if folder.starts_with(&project) {
        return Err("take a folder outside of the project".into());
    }
    let own = Places { project: project.join("rust"), folder };
    match command {
        "new" => own.new_copy().map(|()| true),
        "sync" => own.sync(),
        "lost" => own.lost(),
        "into" => own.gives_to_project(name),
        _ => {
            let mine = own.mine()?;
            mine.own.iter().for_each(|own| println!("{own}"));
            mine.gone.iter().for_each(|own| println!("DELETED {own}"));
            Ok(true)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A project and a copy of it in a folder that goes with this.
    struct Tried(Places);

    impl Tried {
        fn new(name: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("anno_bench_{name}_{}", std::process::id()));
            let own =
                Self(Places { project: root.join("project/rust"), folder: root.join("copy") });
            own.project("a.rs", "1\n2\n3\n4\n5\n");
            own.project("b.rs", "b\n");
            own.0.new_copy().unwrap();
            own
        }

        fn project(&self, file: &str, text: &str) {
            write(&self.0.project.join(file), text.as_bytes()).unwrap();
        }

        fn work(&self, file: &str, text: &str) {
            write(&self.0.work().join(file), text.as_bytes()).unwrap();
        }

        fn has(&self, file: &str, [project, work]: [&str; 2]) {
            let text = |own: PathBuf| {
                String::from_utf8(read(&own.join(file)).unwrap().unwrap_or_default()).unwrap()
            };
            assert_eq!(
                [text(self.0.project.clone()), text(self.0.work())],
                [project, work],
                "{file}"
            );
        }
    }

    impl Drop for Tried {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(self.0.folder.parent().unwrap());
        }
    }

    #[test]
    fn two_changes_of_a_file_come_together() {
        let own = Tried::new("merge");
        own.work("a.rs", "one\n2\n3\n4\n5\n");
        own.work("new/c.rs", "c\n");
        own.project("a.rs", "1\n2\n3\n4\nfive\n");
        own.project("b.rs", "others\n");
        own.project("d.rs", "d\n");
        assert!(!own.0.gives_to_project("first").unwrap(), "somebody has changed it");
        own.has("new/c.rs", ["", "c\n"]);
        assert!(own.0.sync().unwrap());
        own.has("a.rs", ["1\n2\n3\n4\nfive\n", "one\n2\n3\n4\nfive\n"]);
        own.has("b.rs", ["others\n"; 2]);
        assert_eq!(own.0.mine().unwrap().own, ["a.rs", "new/c.rs"]);
        assert!(own.0.gives_to_project("first").unwrap());
        for (file, text) in [("a.rs", "one\n2\n3\n4\nfive\n"), ("new/c.rs", "c\n"), ("d.rs", "d\n")]
        {
            own.has(file, [text; 2]);
        }
        let before = read(&own.0.folder.join("before/first/a.rs")).unwrap().unwrap();
        assert_eq!(before, b"1\n2\n3\n4\nfive\n");
        assert_eq!(own.0.mine().unwrap(), Mine::default());
        assert!(own.0.gives_to_project("first").is_err() && own.0.new_copy().is_err());
    }

    #[test]
    fn a_conflict_leaves_the_copy_alone_and_stops_the_way_back() {
        let own = Tried::new("conflict");
        own.work("a.rs", "mine\n2\n3\n4\n5\n");
        own.project("a.rs", "theirs\n2\n3\n4\n5\n");
        fs::remove_file(own.0.project.join("b.rs")).unwrap();
        assert!(!own.0.sync().unwrap());
        own.has("a.rs", ["theirs\n2\n3\n4\n5\n", "mine\n2\n3\n4\n5\n"]);
        assert!(!own.0.work().join("b.rs").exists(), "deleted there, unchanged here");
        assert!(!own.0.gives_to_project("x").unwrap());
    }

    #[test]
    fn a_deleted_file_is_named_and_stays_in_the_project() {
        let own = Tried::new("deleted");
        fs::remove_file(own.0.work().join("b.rs")).unwrap();
        assert_eq!(own.0.mine().unwrap().gone, ["b.rs"]);
        assert!(own.0.gives_to_project("x").unwrap());
        own.has("b.rs", ["b\n", ""]);
    }

    #[test]
    fn the_names_of_a_source() {
        let own = names(
            "pub(crate) const fn one(a: u8) {}\npub struct Two<T>(T);\nuniform vec4 u_three;\nlet four = 4;",
        );
        assert_eq!(own.into_iter().collect::<Vec<_>>(), ["Two", "fn", "one", "u_three"]);
    }
}
