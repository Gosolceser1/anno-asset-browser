//! The sound lists of the objects, as the assets have them (both games).
//!
//! An asset's `SoundEmitter` holds named lists of sound assets. One that it has not comes from the asset that it is based
//! on, then from its template, then from properties.xml. One that it has, even an empty one, takes the place of that, and
//! an entry can keep one of those sounds by its number (0x1420dcee8 of Anno 1800, 0x14283d2a0 of Anno 117).
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use anno_files::assets::{self, Entry, Reading, Wanted};
use anno_files::cfg::Node;

use crate::crowd::Gathers;
use crate::murmur::{self, Murmurs};
use crate::surroundings::{self, Surroundings};

/// A sound asset.
#[derive(Clone, Debug, PartialEq)]
pub struct Audio {
    pub name: String,
    /// The number of its event in the banks.
    pub event: u32,
    /// It sounds until something stops it.
    pub is_looped: bool,
}

/// How an asset moves (Anno 1800).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Walking {
    /// The name of its sequence in lower case.
    pub sequence: Option<String>,
    /// Metres in a second.
    pub speed: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum One {
    Sound(i64),
    /// That one of the list that this takes the place of.
    Inherited(usize),
    Nothing,
}

/// By name; one in a group is called "group/list".
#[derive(Clone, Debug, Default)]
pub struct Lists(Vec<(String, Vec<One>)>);

/// What an asset, a template or properties.xml says.
#[derive(Clone, Debug, Default)]
pub struct Said {
    pub lists: Lists,
    /// None: it has no such part.
    pub walking: Option<Walking>,
    /// Whether a ruin of it stays when nothing is left of its health. None: it does not say.
    pub has_ruin: Option<bool>,
    /// What people murmur at it, in small letters. None: it does not say.
    pub murmur: Option<String>,
    /// What it is for the noise of its place, in small letters. None: it does not say.
    pub surrounds: Option<String>,
}

#[derive(Default)]
pub struct Index {
    /// The part of an asset that says `HasRuinState`: each game has it in another one.
    pub body: &'static str,
    pub audio: HashMap<i64, Audio>,
    /// When several of a sound are heard as one. Empty: not known for that game.
    pub gathers: HashMap<i64, Gathers>,
    /// How people murmur at a place. None: not found, or not known for that game.
    pub murmurs: Option<Arc<Murmurs>>,
    /// The noise of a place. None: not found, or not known for that game.
    pub surroundings: Option<Arc<Surroundings>>,
    pub said: HashMap<i64, Said>,
    pub base: HashMap<i64, i64>,
    pub template_of: HashMap<i64, String>,
    pub templates: HashMap<String, Said>,
    pub usual: Said,
    /// The assets that show a .cfg, in the order of the file.
    pub shown: HashMap<String, Vec<i64>>,
    /// The names of the lists as the files write them.
    pub names: HashMap<String, String>,
}

/// So many assets are read together.
const PART: usize = 256;

/// Follow the names of *path* from child to child.
pub fn down<'a>(node: &'a Node, path: &[&str]) -> Option<&'a Node> {
    path.iter().try_fold(node, |node, name| node.child(name))
}

/// All elements of that name, however deep, but none of an asset inside.
pub fn gather<'a>(node: &'a Node, name: &str, found: &mut Vec<&'a Node>) {
    for one in node.children.iter().filter(|one| one.name != "asset") {
        if one.name == name {
            found.push(one);
        }
        gather(one, name, found);
    }
}

impl One {
    fn of(item: &Node) -> Self {
        if let Ok(sound) = item.value("sound").parse() {
            return Self::Sound(sound);
        }
        let number = down(item, &["vectorelement", "inheritedindex"]).map(|own| own.text.parse());
        number.and_then(Result::ok).map_or(Self::Nothing, Self::Inherited)
    }
}

impl Lists {
    /// *values*: what holds the `SoundEmitter`.
    pub fn of(values: &Node) -> Self {
        let mut found = Self::default();
        for group in values.child("soundemitter").into_iter().flat_map(|own| &own.children) {
            found.add(group.name.clone(), group);
            for own in group.children.iter().filter(|own| own.name != "item") {
                found.add(format!("{}/{}", group.name, own.name), own);
            }
        }
        found
    }

    fn add(&mut self, name: String, node: &Node) {
        let items: Vec<One> =
            node.children.iter().filter(|own| own.name == "item").map(One::of).collect();
        if !items.is_empty() || node.children.is_empty() {
            self.put(name, items);
        }
    }

    fn put(&mut self, name: String, own: Vec<One>) {
        match self.0.iter_mut().find(|one| one.0 == name) {
            Some(one) => one.1 = own,
            None => self.0.push((name, own)),
        }
    }

    fn get(&self, name: &str) -> Option<&[One]> {
        self.0.iter().find(|own| own.0 == name).map(|own| &own.1[..])
    }
}

impl Walking {
    /// What of it *own* says as well counts.
    fn under(&mut self, own: &Self) {
        self.sequence = own.sequence.clone().or(self.sequence.take());
        self.speed = own.speed.or(self.speed);
    }
}

impl Said {
    /// *body*: as in `Index`.
    pub fn of(values: &Node, body: &str) -> Self {
        let walking = values.child("walking").map(|own| Walking {
            sequence: Some(own.value("walksequence").to_lowercase()).filter(|own| !own.is_empty()),
            speed: own.number("forwardspeed"),
        });
        let ruin = down(values, &[body, "hasruinstate"]).map(|own| own.text.trim() == "1");
        Self {
            lists: Lists::of(values),
            walking,
            has_ruin: ruin,
            murmur: murmur::kind(values),
            surrounds: surroundings::kind(values),
        }
    }

    /// What of it *own* says as well counts.
    fn under(&mut self, own: Self) {
        own.lists.0.into_iter().for_each(|(name, own)| self.lists.put(name, own));
        if let Some(walking) = own.walking {
            self.walking.get_or_insert_default().under(&walking);
        }
        self.has_ruin = own.has_ruin.or(self.has_ruin);
        self.murmur = own.murmur.or(self.murmur.take());
        self.surrounds = own.surrounds.or(self.surrounds.take());
    }
}

/// Do *each* with every asset of the *text* that has one of the *tags*, each like `<Walking>`, on all cores, and give it
/// in the order of the text; None for the other assets.
pub fn assets<T: Send>(
    text: &[u8],
    tags: &[&str],
    each: impl Fn(&Node) -> T + Sync,
) -> Option<Vec<(Entry, Option<T>)>> {
    let tags = tags.join("\n");
    let all = assets::entries(text, &Wanted::new(b"", tags.as_bytes())?, Reading::Bytes)?;
    let cores = thread::available_parallelism().map_or(1, |own| own.get());
    let read = |own: &Entry| {
        let cut = || String::from_utf8_lossy(&text[own.start as usize..own.end as usize]);
        (own.tags != 0).then(|| each(&Node::read(&cut())))
    };
    let (read, parts, next) =
        (&read, &all.chunks(PART).collect::<Vec<_>>()[..], &AtomicUsize::new(0));
    // Some have much to read: small parts share them out better.
    let work = || {
        let mut own = Vec::new();
        loop {
            let number = next.fetch_add(1, Ordering::Relaxed);
            let Some(part) = parts.get(number) else { return own };
            own.push((number, part.iter().map(|one| (*one, read(one))).collect::<Vec<_>>()));
        }
    };
    let mut done: Vec<_> = thread::scope(|scope| {
        let running: Vec<_> = (0..cores).map(|_| scope.spawn(work)).collect();
        running.into_iter().flat_map(|own| own.join().unwrap_or_default()).collect()
    });
    done.sort_by_key(|own| own.0);
    Some(done.into_iter().flat_map(|own| own.1).collect())
}

/// The name of the template of an asset whose text that is.
pub fn template(text: &[u8], own: &Entry) -> String {
    // `Entry` has only names without a space; "Production Field" of Anno 117 has one.
    let whole = String::from_utf8_lossy(&text[own.start as usize..own.end as usize]);
    let head = whole.split("<Values>").next().unwrap_or_default();
    let name = head.split_once("<Template>").and_then(|own| own.1.split_once("</Template>"));
    name.map_or(String::new(), |own| own.0.trim().to_owned())
}

impl Index {
    /// Take what templates.xml and properties.xml say. *blocks*: the elements of the latter that hold values.
    pub fn inherits(&mut self, templates: &Node, properties: &Node, blocks: &[&str]) {
        let mut found = Vec::new();
        gather(templates, "template", &mut found);
        for own in found {
            if let (Some(name), Some(values)) = (own.child("name"), own.child("properties")) {
                self.templates.insert(name.text.clone(), Said::of(values, self.body));
            }
        }
        for block in blocks {
            let mut found = Vec::new();
            gather(properties, block, &mut found);
            found.into_iter().for_each(|own| self.usual.under(Said::of(own, self.body)));
        }
    }

    /// Keep how the *text* of a file writes the names of the lists.
    pub fn spells(&mut self, text: &str) {
        for own in text.split("<SoundEmitter>").skip(1) {
            let own = own.split("</SoundEmitter>").next().unwrap_or_default();
            for tag in own.split('<').skip(1) {
                let name: String =
                    tag.chars().take_while(|own| own.is_alphanumeric() || *own == '_').collect();
                self.names.entry(name.to_lowercase()).or_insert(name);
            }
        }
    }

    pub fn spelled(&self, list: &str) -> String {
        let one = |own: &str| self.names.get(own).cloned().unwrap_or_else(|| own.to_owned());
        list.split('/').map(one).collect::<Vec<_>>().join("/")
    }

    /// The asset and those that it is based on, the nearest first.
    fn lineage(&self, guid: i64) -> Vec<i64> {
        let (mut found, mut next) = (Vec::new(), Some(guid));
        while let Some(own) = next.filter(|own| !found.contains(own)) {
            found.push(own);
            next = self.base.get(&own).copied();
        }
        found
    }

    /// One that names no template has that of what it is based on.
    fn template(&self, lineage: &[i64]) -> Option<&Said> {
        let named = |own| self.template_of.get(own).filter(|own| !own.is_empty());
        self.templates.get(lineage.iter().find_map(named)?)
    }

    /// What says something of the asset, what counts most first.
    fn levels(&self, guid: i64) -> Vec<&Said> {
        let lineage = self.lineage(guid);
        let own = lineage.iter().filter_map(|own| self.said.get(own));
        own.chain(self.template(&lineage)).chain([&self.usual]).collect()
    }

    /// The sound assets in that list of an asset.
    pub fn sounds(&self, guid: i64, list: &str) -> Vec<i64> {
        let mut found: Vec<Option<i64>> = Vec::new();
        for own in self.levels(guid).iter().rev().filter_map(|own| own.lists.get(list)) {
            let one = |own: &One| match own {
                One::Sound(own) => Some(*own),
                One::Inherited(number) => found.get(*number).copied().flatten(),
                One::Nothing => None,
            };
            found = own.iter().map(one).collect();
        }
        found.into_iter().flatten().filter(|&own| own != 0).collect()
    }

    /// The sounds of a list on the object *cfg*, each once.
    pub fn sounds_of(&self, cfg: &str, list: &str) -> Vec<i64> {
        let mut known = HashSet::new();
        let all = self.assets_of(cfg).iter().flat_map(|&guid| self.sounds(guid, list));
        all.filter(|&own| known.insert(own)).collect()
    }

    /// What people murmur at the object *cfg*: what the first of its assets says for which the game has a sound.
    pub fn murmur_of(&self, cfg: &str) -> Option<&str> {
        let rule = self.murmurs.as_ref()?;
        let of = |guid: &i64| {
            let said = self.levels(*guid).iter().find_map(|own| own.murmur.as_deref())?;
            rule.event(said).map(|_| said)
        };
        self.assets_of(cfg).iter().find_map(of)
    }

    /// What the object *cfg* is for the noise of its place: what the first of its assets says that says anything.
    pub fn surrounds(&self, cfg: &str) -> Option<&str> {
        let of = |guid: &i64| self.levels(*guid).iter().find_map(|own| own.surrounds.as_deref());
        self.assets_of(cfg).iter().find_map(of)
    }

    pub fn assets_of(&self, cfg: &str) -> &[i64] {
        self.shown.get(cfg).map_or(&[], Vec::as_slice)
    }

    /// The lists of the object *cfg* that have a sound.
    pub fn lists_of(&self, cfg: &str) -> Vec<String> {
        let mut found: Vec<String> = Vec::new();
        for &guid in self.assets_of(cfg) {
            for (name, _) in self.levels(guid).iter().flat_map(|own| &own.lists.0) {
                if !found.contains(name) && !self.sounds(guid, name).is_empty() {
                    found.push(name.clone());
                }
            }
        }
        found
    }

    /// Whether a ruin of it stays. Both games begin with none: 0x142068c82 (Anno 1800), 0x14295e96d
    /// (Anno 117), read 2026-12-27.
    pub fn has_ruin(&self, guid: i64) -> bool {
        self.levels(guid).iter().find_map(|own| own.has_ruin).unwrap_or(false)
    }

    /// The sequence in which an asset walks, and how fast; None: its template does not walk.
    pub fn walking(&self, guid: i64) -> Option<(String, f64)> {
        self.template(&self.lineage(guid))?.walking.as_ref()?;
        let mut found = Walking::default();
        let all = self.levels(guid);
        all.iter().rev().filter_map(|own| own.walking.as_ref()).for_each(|own| found.under(own));
        found.sequence.zip(found.speed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> Index {
        let said = |text: &str| Said::of(&Node::read(text), "health");
        let mut own = Index { body: "health", ..Index::default() };
        own.usual =
            said("<SoundEmitter><On><Item><Sound>1</Sound></Item></On><Gone/></SoundEmitter>");
        own.templates.insert(
            "T".into(),
            said(
                "<Walking><ForwardSpeed>2</ForwardSpeed></Walking><SoundEmitter><On><Item><Sound>2
                </Sound></Item><Item><Sound>3</Sound></Item></On><Group><Go><Item><Sound>4</Sound></Item></Go>
                </Group></SoundEmitter>",
            ),
        );
        own.template_of.insert(10, "T".into());
        own.base.insert(11, 10);
        own.said.insert(
            11,
            said(
                "<Walking><WalkSequence>Walk01</WalkSequence></Walking><SoundEmitter><On><Item>
                <VectorElement><InheritedIndex>1</InheritedIndex></VectorElement></Item><Item><Sound>5</Sound>
                </Item></On></SoundEmitter>",
            ),
        );
        own.shown.insert("a.cfg".into(), vec![11, 10]);
        own
    }

    #[test]
    fn a_list_takes_the_place_of_the_one_above_it() {
        let own = index();
        assert_eq!((own.sounds(10, "on"), own.sounds(11, "on")), (vec![2, 3], vec![3, 5]));
        assert_eq!((own.sounds(12, "on"), own.sounds(12, "group/go")), (vec![1], vec![]));
        assert_eq!(own.sounds_of("a.cfg", "on"), [3, 5, 2]);
        assert_eq!(own.lists_of("a.cfg"), ["on", "group/go"]);
    }

    #[test]
    fn who_walks_is_told_by_the_template() {
        let mut own = index();
        assert_eq!(own.walking(11), Some(("walk01".into(), 2.0)));
        assert_eq!((own.walking(10), own.walking(12)), (None, None));
        own.template_of.insert(11, String::new());
        assert_eq!(own.walking(11), Some(("walk01".into(), 2.0)));
    }

    #[test]
    fn a_ruin_is_told_by_the_nearest_that_says_it() {
        let said = |text: &str| Said::of(&Node::read(text), "health");
        let mut own = index();
        assert!(!own.has_ruin(11)); // nobody says it
        own.templates.insert("T".into(), said("<Health><HasRuinState>1</HasRuinState></Health>"));
        assert!(own.has_ruin(10) && own.has_ruin(11) && !own.has_ruin(12));
        own.said.insert(11, said("<Health><HasRuinState>0</HasRuinState></Health>"));
        assert!(own.has_ruin(10) && !own.has_ruin(11));
        // What the other game says elsewhere is not read.
        own.said.insert(12, said("<Attackable><HasRuinState>1</HasRuinState></Attackable>"));
        assert!(!own.has_ruin(12));
    }

    #[test]
    fn names_are_shown_as_they_are_written() {
        let mut own = index();
        own.spells(
            "<SoundEmitter><VehicleSounds><MovementStart/></VehicleSounds></SoundEmitter><Not>",
        );
        assert_eq!(own.spelled("vehiclesounds/movementstart"), "VehicleSounds/MovementStart");
        assert_eq!(own.spelled("not"), "not");
    }
}
