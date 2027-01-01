//! The page of everything that the patches did: one file, and what is in a patch is built by the browser when it is
//! opened. The names are kept by their folders, which makes the page a third as large.
use anno_files::json::Json;

use super::named::{Named, Patch, other};
use super::words::{filled, plain};

/// The names by their folders: [folder, [name, …]], in the order of the names.
fn folders<'a>(names: impl Iterator<Item = &'a str>) -> Json {
    let mut all: Vec<&str> = names.collect();
    all.sort_unstable_by_key(|own| {
        own.rsplit_once('/').map_or((true, "", *own), |(folder, name)| (false, folder, name))
    });
    let mut found: Vec<(&str, Vec<Json>)> = Vec::new();
    for name in all {
        let at = name.rfind('/').map_or(0, |at| at + 1);
        let (folder, name) = name.split_at(at);
        match found.last_mut() {
            Some(own) if own.0 == folder => own.1.push(name.into()),
            _ => found.push((folder, vec![name.into()])),
        }
    }
    found.into_iter().map(|own| Json::List(vec![own.0.into(), Json::List(own.1)])).collect()
}

fn patch(own: &Patch) -> Json {
    let groups = own.groups.iter().map(|own| {
        let lines = own.lines.iter().map(String::as_str).collect();
        Json::List(vec![folders(own.files.iter().map(String::as_str)), lines, own.left.into()])
    });
    let too_large: Vec<String> =
        own.untold().filter(|own| !own.why.is_empty()).map(other).collect();
    let quiet = own.quiet();
    let not_text = own.others.iter().filter(|own| own.why.is_empty());
    let lists = [
        (
            "Changed, not told line by line",
            too_large.iter().map(String::as_str).collect::<Vec<_>>(),
        ),
        ("Changed, no text", not_text.map(|own| &*own.name).collect()),
        ("Added", own.added.iter().map(String::as_str).collect()),
        ("Taken away", own.gone.iter().map(String::as_str).collect()),
        (
            "Stored anew with the same bytes, nothing changed",
            own.same.iter().map(String::as_str).collect(),
        ),
    ];
    let quiet = quiet.iter().map(|own| (own.0, own.1.iter().map(String::as_str).collect()));
    let lists = lists.into_iter().chain(quiet).filter(|own| !own.1.is_empty());
    let lists = lists.map(|(what, names)| {
        // With sizes before the name there is no folder to keep them by.
        let names = if what.contains("line by line") {
            let own = names.into_iter().collect();
            Json::List(vec![Json::List(vec!["".into(), own])])
        } else {
            folders(names.into_iter())
        };
        Json::List(vec![what.into(), names])
    });
    Json::Object(vec![
        ("head".into(), own.head().as_str().into()),
        ("groups".into(), Json::List(groups.collect())),
        ("lists".into(), Json::List(lists.collect())),
    ])
}

impl Named {
    /// The data of the page alone, for the tools of others.
    pub fn data(&self) -> String {
        Json::List(self.patches.iter().map(patch).collect()).to_string()
    }

    /// *title*: what stands over it; *generated*: the time, as it stands on the page.
    pub fn whole_page(&self, title: &str, generated: &str) -> String {
        // Nothing in it may end the script that holds it.
        let data = self.data().replace("</", "<\\/").replace("<!--", "<\\u0021--");
        let problems = self.problems.iter();
        let problems: String =
            problems.map(|own| format!("<p>Could not be read: {}</p>", plain(own))).collect();
        let values = [
            ("title", plain(title)),
            ("head", plain(&self.head())),
            ("generated", plain(generated)),
            ("settings", plain(&self.settings)),
            ("problems", problems),
            ("data", data),
        ];
        let values: Vec<(&str, &str)> = values.iter().map(|own| (own.0, &*own.1)).collect();
        filled(include_str!("all.html"), &values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::patched::named::Group;

    #[test]
    fn names_are_kept_by_their_folders() {
        let own = folders(["a/b/two", "c", "a/b/one", "a/three"].into_iter());
        let wanted = r#"[["a/",["three"]],["a/b/",["one","two"]],["",["c"]]]"#;
        assert_eq!(own.to_string(), wanted);
    }

    #[test]
    fn nothing_in_a_file_ends_the_script() {
        let files = vec!["a/x.cfg".to_string()];
        let group = Group { files, lines: vec!["+ </script><!-- \"".into()], left: 3 };
        let patch = Patch { archive: "p.rda".into(), groups: vec![group], ..Patch::default() };
        let page = Named { patches: vec![patch], ..Named::default() }.whole_page("A", "today");
        assert_eq!(page.matches("</script>").count(), 2, "{page}");
        assert!(page.contains(r#"+ <\/script><\u0021-- \""#) && !page.contains("<?"));
    }
}
