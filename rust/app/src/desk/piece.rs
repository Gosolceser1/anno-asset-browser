//! What the card says of a piece of the model, in order: app/piece_card.py, and what of
//! app/clicked_facts.py, app/cfg_blocks.py and app/cfg_entry.py stands in the files. A thread
//! reads them.
use std::sync::Arc;
use std::sync::mpsc::Receiver;

use anno_files::cfg::Node;
use anno_files::game::Game;

use super::strip::{self, Strip};
use super::{News, Reporter};
use crate::naming::clicked::{Fact, Piece, Surface, base, section};
use crate::plays::levels;
use crate::shelf::Shelf;
use crate::titles::unescaped;

const MOST_TEXTURES: usize = 4; // lines of the card; a click copies them all
const ORIENTATION: &str = "ORIENTATION_TRANSFORM";

pub type Asked = (Arc<Shelf>, Box<Piece>);

/// A line of the card: a fact, or what a click there copies.
#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Fact(Fact),
    Action {
        text: String,
        copies: String,
    },
    /// The textures: small pictures, or in words where there is no room for them.
    Pictures(Fact, Strip),
}

/// What the card shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    pub title: String,
    pub within: String,
    /// The lines on top, and those of each section.
    pub top: Vec<Line>,
    pub sections: Vec<(&'static str, Vec<Line>)>,
}

/// Answers one after the other; of all that were asked for meanwhile only the last one counts.
pub fn reads(asked: &Receiver<Asked>, reporter: &Reporter) {
    let mut next = asked.recv().ok();
    while let Some(first) = next.take() {
        let (shelf, own) = asked.try_iter().last().unwrap_or(first);
        let found = shown(&own, &shelf.game);
        let files = found.top.iter().filter_map(|own| match own {
            Line::Pictures(_, own) => Some(own.shipped.iter().take(strip::MOST).flatten()),
            _ => None,
        });
        let files: Vec<String> = files.flatten().cloned().collect();
        reporter.tell(News::Piece(Box::new(found)));
        for file in files {
            next = asked.try_recv().ok();
            if next.is_some() {
                break;
            }
            let own = strip::small(&shelf.game, &file);
            reporter.tell(News::Small(file, own));
        }
        next = next.or_else(|| asked.recv().ok());
    }
}

/// The blocks <Config>…</Config> in *text* that are in no other.
fn configs(text: &str) -> Vec<&str> {
    let low = text.to_ascii_lowercase();
    let (mut found, mut deep, mut from, mut at) = (Vec::new(), 0, 0, 0);
    while let Some(next) = low[at..].find("config") {
        let here = at + next;
        at = here + "config".len();
        let is_whole = low[at..].starts_with(['>', ' ', '\t', '\r', '\n']);
        if !is_whole {
            continue;
        }
        if low[..here].ends_with("</") {
            deep -= i32::from(deep > 0);
            let end = low[at..].find('>').map_or(low.len(), |own| at + own + 1);
            if deep == 0 && end > from {
                found.push(&text[from..end]);
            }
        } else if low[..here].ends_with('<') {
            if deep == 0 {
                from = here - 1;
            }
            deep += 1;
        }
    }
    found
}

/// What stands between the first <name> and its </name>.
fn between<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let low = text.to_ascii_lowercase();
    let head = format!("<{name}>");
    let from = low.find(&head)? + head.len();
    let end = low[from..].find(&format!("</{name}>"))?;
    Some(&text[from..from + end])
}

/// *text* without its first <name>…</name>.
fn without(text: &str, name: &str) -> String {
    match between(text, name) {
        Some(own) => text.replacen(own, "", 1),
        None => text.into(),
    }
}

/// The file name of the first detail level, which is the one that a .cfg names.
fn leaf(path: &str) -> String {
    let own = base(&path.replace('\\', "/")).to_lowercase();
    let own = own.rsplit_once('.').map_or(own.as_str(), |own| own.0);
    let bare = own.trim_end_matches(|own: char| own.is_ascii_digit());
    let is_level = bare.len() < own.len();
    bare.strip_suffix("_lod").filter(|_| is_level).unwrap_or(own).into()
}

/// The block without the depth that it stands at in the file.
fn from_the_margin(block: &str) -> String {
    let last = block.lines().last().unwrap_or_default();
    let deep = last.len() - last.trim_start().len();
    let cut = |own: &str| match own.get(..deep) {
        Some(head) if head.trim().is_empty() => own[deep..].to_owned(),
        _ => own.to_owned(),
    };
    block.lines().map(cut).collect::<Vec<_>>().join("\n")
}

/// The <Config> of the material *name* and the animation files of the mesh *path* in the .cfg
/// *text*. No block when it has several of that name that differ.
fn blocks(text: &str, path: &str, name: &str) -> (String, Vec<String>) {
    let (wanted, mut found, mut clips) = (leaf(path), Vec::new(), Vec::new());
    for (list, kind) in [("models", "model"), ("clothes", "cloth")] {
        for entry in configs(between(text, list).unwrap_or_default()) {
            let bare = without(entry, "animations");
            let bare = without(&bare, "materials");
            let is_kind = between(&bare, "configtype")
                .is_some_and(|own| own.trim().eq_ignore_ascii_case(kind));
            let file = between(&without(entry, "animations"), "filename").unwrap_or("").to_owned();
            if !is_kind || wanted.is_empty() || leaf(file.trim()) != wanted {
                continue;
            }
            for own in configs(between(entry, "materials").unwrap_or_default()) {
                let is_own = unescaped(between(own, "name").unwrap_or_default().trim()) == name;
                if is_own && !found.contains(&own) {
                    found.push(own);
                }
            }
            for own in configs(between(entry, "animations").unwrap_or_default()) {
                let clip = between(own, "filename").unwrap_or("").trim().replace('\\', "/");
                if !clip.is_empty() && !clips.contains(&clip) {
                    clips.push(clip);
                }
            }
        }
    }
    (if let [own] = found[..] { from_the_margin(own) } else { String::new() }, clips)
}

/// Whether the material names any texture file.
fn names_a_picture(block: &str) -> bool {
    const PICTURES: [&str; 9] =
        [".dds", ".png", ".tga", ".bmp", ".jpg", ".jpeg", ".psd", ".tif", ".tiff"];
    let mut values = block.split('>').filter_map(|own| own.split('<').next());
    values.any(|own| PICTURES.iter().any(|end| own.trim().to_lowercase().ends_with(end)))
}

/// Where the entry stands in its file, as that writes it; None: several steps say it.
fn position(entry: &Node) -> Option<Fact> {
    let texts = place_of(entry)?;
    let short = |own: &str| own.parse::<f64>().map_or(own.into(), |own| format!("{own:.3}"));
    let copies = ["x", "y", "z"].iter().zip(texts);
    let copies = copies.map(|(axis, own)| format!("<Position.{axis}>{own}</Position.{axis}>"));
    Some(Fact {
        label: "Position",
        text: texts.map(short).join(", "),
        copies: copies.collect::<Vec<_>>().join("\n"),
    })
}

/// "MODEL 2", the part that the entry goes with. A link of Anno 1800 names no such target.
fn attached_to(entry: &Node) -> String {
    let mut links = entry.child("transformer").into_iter().flat_map(|own| &own.children);
    let link = links.find(|own| {
        own.value("configtype").eq_ignore_ascii_case("OBJECTLINK_TRANSFORM")
            && own.bits("conditions") == 0
    });
    let named = link.map(|own| [own.value("targettype").trim(), own.value("targetid").trim()]);
    named.filter(|own| !own.contains(&"")).map_or_else(String::new, |own| own.join(" "))
}

/// How it writes its x, y and z.
fn place_of(entry: &Node) -> Option<[&str; 3]> {
    let need = entry.need();
    let raised = need & need.wrapping_neg();
    let steps = entry.child("transformer").map(|own| {
        let is_step = |own: &&Node| {
            let conditions = own.bits("conditions");
            own.value("configtype").eq_ignore_ascii_case(ORIENTATION)
                && (conditions == 0 || conditions & raised != 0)
        };
        own.children.iter().filter(is_step).collect::<Vec<_>>()
    });
    let own = match steps.as_deref() {
        None => entry,
        Some([own]) => own,
        Some(_) => return None,
    };
    let texts = ["x", "y", "z"].map(|axis| own.value(&format!("position.{axis}")));
    if texts.contains(&"") {
        return None;
    }
    Some(texts)
}

fn is_home(entry: &Node) -> bool {
    place_of(entry).is_some_and(|own| own.iter().all(|own| own.parse() == Ok(0.0)))
}

/// The names of the *files* below each other, of many only the first.
fn pictures(files: &[String], game: &Game, block: &str, is_same_kind: bool) -> Line {
    if files.is_empty() {
        let has_none = !block.is_empty() && !names_a_picture(block);
        let text = if has_none { "none in the game's file, only a colour" } else { "" };
        return Line::Fact(Fact::new("Textures", text.into()));
    }
    let strip = Strip::new(files.to_vec(), game, is_same_kind);
    let name = |(own, shipped): (&String, &Option<String>)| {
        let more = if shipped.is_some() { "" } else { " (not in the game's files)" };
        format!("{}{more}", base(own))
    };
    let mut names: Vec<String> = files.iter().zip(&strip.shipped).map(name).collect();
    if names.len() > MOST_TEXTURES + 1 {
        let more = names.len() - MOST_TEXTURES;
        names.truncate(MOST_TEXTURES);
        names.push(format!("and {more} more"));
    }
    let own = Fact { label: "Textures", text: names.join("\n"), copies: files.join("\n") };
    Line::Pictures(own, strip)
}

/// The path without its ending and, of a shipped picture, which size it is: wall_diff_0.dds.
fn plain(path: &str) -> String {
    let own = path.trim().replace('\\', "/").to_lowercase();
    let own = own.rsplit_once('.').unwrap_or((&own, ""));
    let bare = own.0.trim_end_matches(|own: char| own.is_ascii_digit());
    let is_sized = own.1 == "dds" && bare.len() < own.0.len();
    bare.strip_suffix('_').filter(|_| is_sized).unwrap_or(own.0).into()
}

/// These shipped *files* as the .cfg *text* names them.
fn as_named(files: &[String], text: &str) -> Vec<String> {
    let named: Vec<&str> = text.split('>').filter_map(|own| own.split('<').next()).collect();
    let find = |own: &String| {
        let wanted = plain(own);
        let found = named.iter().find(|one| one.contains('.') && plain(one) == wanted);
        found.map_or_else(|| own.clone(), |own| own.trim().replace('\\', "/"))
    };
    files.iter().map(find).collect()
}

/// What the part does where the ground is not level; None: its entry is not known.
fn on_a_slope(clicked: &Surface, entry: Option<&Node>) -> Option<&'static str> {
    if clicked.is_on_ground {
        return Some("lies on the ground");
    }
    let adapts = !matches!(entry?.value("adaptterrainheight"), "" | "0");
    Some(match clicked.follow {
        Some(own) if own.is_weighted => "partly follows the ground",
        Some(_) => "bends to the ground",
        None if adapts => "moves with the ground below it",
        None => "keeps the object's height",
    })
}

fn lods(path: &str, game: &Game) -> Fact {
    let all = levels(path, |own| game.has(own));
    let numbers: Vec<String> = all.iter().map(|own| own.0.to_string()).collect();
    let numbers = numbers.join(", ");
    let text = match all.len() {
        0 => String::new(),
        1 => format!("only lod{numbers}"),
        many => format!("{many} files: {numbers}"),
    };
    let copies = all.into_iter().map(|own| own.1).collect::<Vec<_>>().join("\n");
    Fact { label: "LODs", text, copies }
}

fn shown(own: &Piece, game: &Game) -> Shown {
    let mut found =
        Shown { title: own.title.clone(), within: own.within.clone(), ..Shown::default() };
    let (top, sections) = match &own.clicked {
        Some(clicked) => of_clicked(own, clicked, game),
        None => of_all(own, game),
    };
    let lines = |own: Vec<Line>| {
        let says = |own: &Line| !matches!(own, Line::Fact(own) if own.text.is_empty());
        own.into_iter().filter(says).collect::<Vec<_>>()
    };
    found.top = lines(top);
    found.sections = sections.into_iter().map(|own| (own.0, lines(own.1))).collect();
    found.sections.retain(|own| !own.1.is_empty());
    found
}

type Lines = (Vec<Line>, Vec<(&'static str, Vec<Line>)>);

/// About a part with all of its materials.
fn of_all(own: &Piece, game: &Game) -> Lines {
    let mut facts = own.facts.clone();
    let mut take = |label: &str| {
        facts.iter().position(|own| own.label == label).map(|at| Line::Fact(facts.remove(at)))
    };
    let named = take("Textures");
    let textures =
        if own.textures.is_empty() { named } else { Some(pictures(&own.textures, game, "", true)) };
    let top = [textures, take("Size"), take("Triangles")].into_iter().flatten().collect();
    let model = Some(Line::Fact(Fact::new("Model", own.file.clone())));
    let mut model: Vec<Line> = [model, take("Starts at")].into_iter().flatten().collect();
    model.extend(own.measures.iter().cloned().map(Line::Fact));
    let material = match take("Materials") {
        Some(Line::Fact(own)) => Some(Line::Fact(Fact { label: "Material", ..own })),
        other => other,
    };
    let material = material.into_iter().chain(facts.into_iter().map(Line::Fact)).collect();
    (top, vec![("Model", model), ("Material", material)])
}

/// About the very surface that was clicked.
fn of_clicked(own: &Piece, clicked: &Surface, game: &Game) -> Lines {
    let cfg = clicked.placed.as_ref().map_or("", |own| own.cfg.as_str());
    let text = game.bytes(cfg).ok().filter(|_| !cfg.is_empty());
    let text = text.map(|own| String::from_utf8_lossy(&own).into_owned()).unwrap_or_default();
    let (block, clips) = blocks(&text, &clicked.path, &clicked.material);
    let mut top = vec![pictures(&as_named(&own.textures, &text), game, &block, false)];
    let pixels = clicked.pixels.map(|[wide, high]| format!("{wide} × {high}"));
    let sharp = |own: f64| format!("{} pixels per tile", super::thousands(own.round() as usize));
    let sharp = clicked.sharp.map(sharp);
    let texture: Vec<String> = [pixels, sharp].into_iter().flatten().collect();
    top.push(Line::Fact(Fact::new("Texture", texture.join(", "))));
    let (size, measures): (Vec<_>, Vec<_>) =
        own.measures.iter().cloned().partition(|own| own.label == "Size");
    top.extend(size.into_iter().map(Line::Fact));
    top.push(Line::Fact(Fact::new("Triangles", clicked.triangles.clone())));
    if !block.is_empty() {
        let text = format!("Copy this material for a CFG ({} lines)", block.lines().count());
        top.push(Line::Action { text, copies: block.clone() });
    }
    let clip = match clips.as_slice() {
        [] => String::new(),
        [own] => base(own).into(),
        [own, ..] => format!("{} files, as {}", clips.len(), base(own)),
    };
    let root = Node::read(&text);
    let entry = clicked.placed.as_ref().and_then(|own| {
        let (list, kind) = section(own.kind, own.container.is_some());
        let container = match own.container {
            Some(at) => Some(root.entries("propcontainers", "PROPCONTAINER").nth(at)?),
            None => None,
        };
        Some((container.unwrap_or(&root).entries(list, kind).nth(own.entry)?, container))
    });
    let (entry, container) = entry.map_or((None, None), |own| (Some(own.0), own.1));
    // OPEN: the format of a prop's vertices.
    let vertices = between(&block, "vertexformat").unwrap_or_default().trim();
    let mut model = vec![
        lods(&clicked.path, game),
        Fact::new("Vertices", vertices.into()),
        Fact { label: "Animations", text: clip, copies: clips.join("\n") },
    ];
    model.extend(measures);
    let blows = clicked.placed.as_ref().is_some_and(|own| own.blows_itself);
    let wind = if blows { "its own (RENDERFLAG_TRANSFORM)" } else { "" };
    model.push(Fact::new("Wind", wind.into()));
    let slope = on_a_slope(clicked, entry).unwrap_or_default();
    model.push(Fact::new("On a slope", slope.into()));
    let named = Some(&clicked.material).filter(|own| !own.starts_with("anno_"));
    let look = vec![
        Fact::new("Material", named.cloned().unwrap_or_default()),
        Fact { label: "Shader", text: clicked.shader.clone(), copies: clicked.effect.clone() },
    ];
    let mut placing = vec![Fact::file("Placed by", cfg)];
    if let Some(entry) = entry {
        placing.push(Fact::new("Entry", unescaped(entry.value("name"))));
        placing.push(Fact::new("Attached to", attached_to(entry)));
        // Where only the container is moved, the zeros of the entry say nothing.
        let holder = container.and_then(position).filter(|_| !container.is_some_and(is_home));
        placing.extend(position(entry).filter(|_| holder.is_none() || !is_home(entry)));
        let name = container.map_or("", |own| own.value("name"));
        placing.push(Fact::new("Container", unescaped(name)));
        placing.extend(holder.map(|own| Fact { label: "Container at", ..own }));
    }
    let times = if clicked.times > 1 { format!("{} times", clicked.times) } else { String::new() };
    placing.push(Fact::new("Used here", times));
    let facts = |own: Vec<Fact>| own.into_iter().map(Line::Fact).collect::<Vec<_>>();
    let (model, look, placing) = (facts(model), facts(look), facts(placing));
    let placing = ("Placement", placing);
    if clicked.path.is_empty() {
        // The .cfg itself makes the plate of a ground decal.
        return (top, vec![("Material", look.into_iter().chain(model).collect()), placing]);
    }
    let file = Line::Fact(Fact::file("Model", &clicked.path));
    let model = std::iter::once(file).chain(model).collect();
    (top, vec![("Model", model), ("Material", look), placing])
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "<Models>
  <Config>
    <ConfigType>MODEL</ConfigType>
    <FileName>data/a/wall_lod0.rdm</FileName>
    <Materials>
      <Config>
        <Name>one &amp; two</Name>
        <Tex>x.psd</Tex>
      </Config>
    </Materials>
    <Animations><Config><ConfigType>ANIMATION</ConfigType><FileName>data/a/go.rdm</FileName>\
</Config></Animations>
  </Config>
</Models>";

    #[test]
    fn a_link_names_the_part_it_goes_with() {
        let read = |inside: &str| {
            let text = "<Transformer><Config><ConfigType>OBJECTLINK_TRANSFORM</ConfigType>";
            attached_to(&Node::read(&format!("{text}{inside}</Config></Transformer>")))
        };
        assert_eq!(read("<TargetType>MODEL</TargetType><TargetID>2</TargetID>"), "MODEL 2");
        assert_eq!(read("<ModelID>2</ModelID>"), "");
    }

    #[test]
    fn the_block_of_a_material_is_found_and_stands_at_the_margin() {
        let (block, clips) = blocks(TEXT, "data/a/wall_lod2.rdm", "one & two");
        let wanted = "<Config>\n  <Name>one &amp; two</Name>\n  <Tex>x.psd</Tex>\n</Config>";
        assert_eq!((block.as_str(), clips), (wanted, vec!["data/a/go.rdm".to_owned()]));
        assert!(names_a_picture(&block));
        assert_eq!(blocks(TEXT, "data/a/roof_lod2.rdm", "one & two").0, "");
        assert_eq!(leaf("data\\a\\Wall_LOD0.rdm"), "wall");
    }
}
