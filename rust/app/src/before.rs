//! What the user had set in the Python program (gui.json): taken over once, when this program
//! has kept nothing of its own yet. It goes when nobody comes from there any more.
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anno_files::json::Json;

/// Objects with their names: `file>name|file>name`, as desk/marked.rs keeps them.
fn marked(rows: &Json) -> Option<String> {
    let Json::List(rows) = rows else { return None };
    let row = |own: &Json| {
        let Json::List(own) = own else { return None };
        let [file, name] = own.as_slice() else { return None };
        let name = name.text()?.replace(['|', '>', '\n'], " ");
        Some(format!("{}>{name}", file.text()?.to_lowercase()))
    };
    Some(rows.iter().filter_map(row).collect::<Vec<_>>().join("|"))
}

fn of(text: &str) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let Some(own) = Json::read(text) else { return found };
    if let Some(theme) = own.get("theme").and_then(Json::text) {
        found.insert("theme".into(), theme.into());
    }
    if let Some(is_larger) = own.get("large_text").and_then(Json::is) {
        found.insert("larger text".into(), if is_larger { "on" } else { "off" }.into());
    }
    for tool in ["blender", "rdm4", "texconv", "filedb"] {
        if let Some(place) = own.get(tool).and_then(Json::text).filter(|own| !own.is_empty()) {
            found.insert(tool.into(), place.into());
        }
    }
    for (short, game) in [("1800", "Anno 1800"), ("117", "Anno 117: Pax Romana")] {
        for what in ["recent", "favorites"] {
            if let Some(rows) = own.at(&[what, short]).and_then(marked) {
                found.insert(format!("{what} {game}"), rows);
            }
        }
    }
    if let Some(lists) = own.get("stream_files").and_then(Json::is) {
        found.insert("list every file".into(), if lists { "on" } else { "off" }.into());
    }
    if let Some(is_open) = own.get("show_expert_tools").and_then(Json::is) {
        found.insert("more tools".into(), if is_open { "on" } else { "off" }.into());
    }
    if let Some(is_open) = own.get("extract_more_options").and_then(Json::is) {
        found.insert("more options".into(), if is_open { "on" } else { "off" }.into());
    }
    for (name, switch) in [("details bar", "show_details"), ("info", "show_about")] {
        if let Some(is_shown) = own.get(switch).and_then(Json::is) {
            found.insert(name.into(), if is_shown { "on" } else { "off" }.into());
        }
    }
    // Where the window stood, as 1500x900+40+30. Tk means the size without the frame there, so this
    // window comes out smaller by its frame, once.
    if let Some(place) = own.get("geometry").and_then(Json::text).filter(|own| !own.is_empty()) {
        found.insert("window".into(), place.into());
    }
    if let Some(fills) = own.get("zoomed").and_then(Json::is) {
        found.insert("smaller window".into(), if fills { "off" } else { "on" }.into());
    }
    if let Some(Json::List(open)) = own.get("card_sections") {
        let open: Vec<_> = open.iter().filter_map(Json::text).collect();
        found.insert("card sections".into(), open.join("|"));
    }
    // The game folder that was chosen there, for the game that lies in it.
    let folder = own.get("install").and_then(Json::text).filter(|own| !own.is_empty());
    if let Some((folder, which)) =
        folder.and_then(|own| Some((own, anno_files::which::which(Path::new(own))?)))
    {
        found.insert(format!("folder of {}", crate::desk::is(which)), folder.into());
        // It was the game that was open there.
        found.insert("game".into(), crate::desk::is(which).into());
    }
    if let Some(own) = own.get("extract") {
        found.extend(extract(own));
    }
    found
}

/// What its Extract page was set to. The folder for the files is not taken: it was one for both
/// games.
fn extract(own: &Json) -> BTreeMap<String, String> {
    let text = |name: &str| own.get(name).and_then(Json::text);
    let mut found = BTreeMap::new();
    let modes = [
        ("all", "extract everything"),
        ("changes", "extract what patches changed"),
        ("blender", "extract everything for Blender"),
        ("custom", "extract my own selection"),
    ];
    let mode = modes.iter().find(|own| Some(own.0) == text("mode")).map(|own| own.1);
    let texts = [
        ("extract", mode),
        ("existing files", text("overwrite")),
        ("profile", text("profile")),
        ("file types", text("ext")),
        ("file types left out", text("skip_ext")),
        // "keep .dds" is no format here: nothing is kept then, which means the same.
        ("convert textures", text("convert").filter(|own| !own.starts_with("keep"))),
        ("alpha of textures", text("alpha")),
    ];
    for (name, value) in texts {
        value.into_iter().for_each(|own| drop(found.insert(name.into(), own.into())));
    }
    for (name, switch) in [
        ("open the folder when done", "open_after"),
        ("trial run", "dry_run"),
        ("verify extracted files", "verify"),
        ("only patch changes", "changed_only"),
        ("delete .dds after converting", "delete_dds"),
        ("unpack islands", "unpack_a7m"),
    ] {
        if let Some(is_on) = own.get(switch).and_then(Json::is) {
            found.insert(name.into(), if is_on { "on" } else { "off" }.into());
        }
    }
    for (short, game) in [("1800", "Anno 1800"), ("117", "Anno 117: Pax Romana")] {
        for (name, list) in
            [("folders", "include"), ("left out", "exclude"), ("archives", "archives")]
        {
            if let Some(lines) = own.at(&["by_game", short, list]).and_then(Json::text) {
                let lines = lines.lines().map(str::trim).filter(|own| !own.is_empty());
                found.insert(format!("{name} {game}"), lines.collect::<Vec<_>>().join("|"));
            }
        }
    }
    found
}

/// What is taken only when this program has no settings of its own yet: someone who has used it
/// for days does not get the place and the panels of the Python window back.
pub const ONCE: [&str; 6] =
    ["window", "smaller window", "details bar", "info", "card sections", "game"];

/// The settings in that *folder*, by the names that this program has for them.
pub fn read(folder: &Path) -> BTreeMap<String, String> {
    fs::read_to_string(folder.join("gui.json")).map_or_else(|_| BTreeMap::new(), |own| of(&own))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_extract_page_is_as_it_was_there() {
        let text = r#"{"extract": {"mode": "custom", "dry_run": true, "ext": "dds",
            "by_game": {"1800": {"include": "data/a/\n\n data/b/", "archives": ""}}}}"#;
        let found = of(text);
        assert_eq!(found["extract"], "extract my own selection");
        assert_eq!((found["trial run"].as_str(), found["file types"].as_str()), ("on", "dds"));
        assert_eq!(found["folders Anno 1800"], "data/a/|data/b/");
    }

    #[test]
    fn the_texture_choices_and_more_options_are_taken_over_too() {
        let text = r#"{"extract_more_options": true, "show_expert_tools": true, "extract": {"convert": "png",
            "alpha": "separate", "delete_dds": true, "unpack_a7m": false}}"#;
        let found = of(text);
        assert_eq!(found["convert textures"], "png");
        assert_eq!(found["alpha of textures"], "separate");
        assert_eq!(found["delete .dds after converting"], "on");
        assert_eq!(found["unpack islands"], "off");
        assert_eq!(found["more options"], "on");
        assert_eq!(found["more tools"], "on");
        let kept = of(r#"{"extract": {"convert": "keep .dds"}}"#);
        assert!(!kept.contains_key("convert textures"));
    }

    #[test]
    fn the_window_and_its_panels_are_as_they_were_there() {
        let text = r#"{"geometry": "1500x900+40+30", "zoomed": false, "show_details": true,
            "show_about": false, "card_sections": ["Parts", 3, "Materials"], "install": ""}"#;
        let found = of(text);
        assert_eq!(found["window"], "1500x900+40+30");
        assert_eq!(found["smaller window"], "on");
        assert_eq!((found["details bar"].as_str(), found["info"].as_str()), ("on", "off"));
        assert_eq!(found["card sections"], "Parts|Materials");
        assert!(!found.keys().any(|own| own.starts_with("folder of")));
        assert!(!found.contains_key("game")); // no folder, no game
        assert!(ONCE.iter().filter(|own| **own != "game").all(|own| found.contains_key(*own)));
    }

    #[test]
    fn what_the_python_program_kept_is_taken_over() {
        let text = r#"{"theme": "light", "large_text": true, "geometry": null, "a": [1, -2.5],
            "recent": {"117": [["Data/A.cfg", "Tab\u00fala"], ["b.cfg", "B|b"]], "2070": []}}"#;
        let found = of(text);
        assert_eq!(found["theme"], "light");
        assert_eq!(found["larger text"], "on");
        assert_eq!(found["recent Anno 117: Pax Romana"], "data/a.cfg>Tabúla|b.cfg>B b");
        assert_eq!(found.len(), 3);
    }

    #[test]
    fn a_damaged_file_gives_nothing() {
        assert!(of(r#"{"theme": "light", "#).is_empty() && of("").is_empty());
    }
}
