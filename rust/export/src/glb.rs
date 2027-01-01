//! A GLB file while it is made: one block of bytes and the lists of glTF 2.0 that point into it.
use std::collections::HashMap;

use anno_files::json::Json;

use crate::shines;

pub const MAGIC: &[u8; 4] = b"glTF";
const VERSION: u32 = 2;
pub const JSON_CHUNK: &[u8; 4] = b"JSON";
pub const BYTES_CHUNK: &[u8; 4] = b"BIN\0";
/// Everything in the file begins at a multiple of this.
const STEP: usize = 4;

// The numbers of glTF.
const BYTE: usize = 5121;
const LONG: usize = 5125;
const FLOAT: usize = 5126;
pub const CORNERS: usize = 34962;
pub const ORDER: usize = 34963;
const LINEAR: usize = 9729;
const LINEAR_IN_SIZES: usize = 9987;

/// An object from its names and values.
pub fn object<const N: usize>(own: [(&str, Json); N]) -> Json {
    Json::Object(own.map(|(name, value)| (name.to_owned(), value)).into())
}

/// Something that stands somewhere.
#[derive(Default)]
pub struct Node {
    pub name: String,
    /// Column by column; None: it stands where its parent does.
    pub matrix: Option<[f64; 16]>,
    /// Turn and place, of what an animation moves.
    pub stands: Option<([f64; 4], [f64; 3])>,
    pub mesh: Option<usize>,
    pub skin: Option<usize>,
    pub children: Vec<usize>,
    /// Its number in `Glb::lamps`.
    pub lamp: Option<usize>,
    /// It has no size: what hangs on it is not seen.
    pub is_hidden: bool,
    /// What it is in the game.
    pub extras: Vec<(String, Json)>,
}

impl Node {
    fn json(self) -> Json {
        let mut own = vec![("name".to_owned(), Json::Text(self.name))];
        let mut add = |name: &str, value: Option<Json>| {
            own.extend(value.map(|value| (name.to_owned(), value)));
        };
        add("matrix", self.matrix.map(Json::from_iter));
        add("rotation", self.stands.map(|own| Json::from_iter(own.0)));
        add("translation", self.stands.map(|own| Json::from_iter(own.1)));
        add("scale", self.is_hidden.then(|| Json::from_iter([0.0; 3])));
        add("mesh", self.mesh.map(Json::from));
        add("skin", self.skin.map(Json::from));
        add("children", (!self.children.is_empty()).then(|| self.children.into_iter().collect()));
        let light = |own: usize| object([(shines::NAME, object([("light", own.into())]))]);
        add("extensions", self.lamp.map(light));
        add("extras", (!self.extras.is_empty()).then_some(Json::Object(self.extras)));
        Json::Object(own)
    }
}

/// One animation.
#[derive(Default)]
struct Motion {
    name: String,
    channels: Vec<Json>,
    samplers: Vec<Json>,
    /// The samplers by their times and values.
    known: HashMap<(usize, usize), usize>,
}

impl Motion {
    fn json(self) -> Json {
        object([
            ("name", Json::Text(self.name)),
            ("channels", Json::List(self.channels)),
            ("samplers", Json::List(self.samplers)),
        ])
    }
}

#[derive(Default)]
pub struct Glb {
    bytes: Vec<u8>,
    views: Vec<Json>,
    accessors: Vec<Json>,
    images: Vec<Json>,
    pub materials: Vec<Json>,
    pub meshes: Vec<Json>,
    pub skins: Vec<Json>,
    pub nodes: Vec<Node>,
    lamps: Vec<Json>,
    /// The first is what the file opens with; the others only have what moves otherwise in them.
    motions: Vec<Motion>,
    /// What `sampler` and `moves` write to.
    motion: usize,
    /// The extensions of glTF that it uses.
    pub further: Vec<&'static str>,
}

impl Glb {
    fn view(&mut self, bytes: &[u8], target: Option<usize>) -> usize {
        self.bytes.resize(self.bytes.len().next_multiple_of(STEP), 0);
        let mut own = vec![
            ("buffer".to_owned(), Json::from(0_usize)),
            ("byteOffset".to_owned(), self.bytes.len().into()),
            ("byteLength".to_owned(), bytes.len().into()),
        ];
        own.extend(target.map(|target| ("target".to_owned(), target.into())));
        self.bytes.extend_from_slice(bytes);
        self.views.push(Json::Object(own));
        self.views.len() - 1
    }

    fn accessor(&mut self, view: usize, kind: usize, shape: &str, count: usize) -> usize {
        self.accessors.push(object([
            ("bufferView", view.into()),
            ("componentType", kind.into()),
            ("count", count.into()),
            ("type", shape.into()),
        ]));
        self.accessors.len() - 1
    }

    /// A list of rows of numbers. *is_bounded*: the file says between what they lie.
    pub fn floats<const N: usize>(
        &mut self,
        rows: &[[f32; N]],
        target: Option<usize>,
        is_bounded: bool,
    ) -> usize {
        let bytes: Vec<u8> = rows.as_flattened().iter().flat_map(|own| own.to_le_bytes()).collect();
        let shape = match N {
            1 => "SCALAR",
            2 => "VEC2",
            3 => "VEC3",
            16 => "MAT4",
            _ => "VEC4",
        };
        let view = self.view(&bytes, target);
        let own = self.accessor(view, FLOAT, shape, rows.len());
        if is_bounded && let Json::Object(names) = &mut self.accessors[own] {
            let bound = |pick: fn(f32, f32) -> f32| {
                let of_axis = |axis: usize| rows.iter().map(|row| row[axis]).reduce(pick);
                (0..N).filter_map(of_axis).map(f64::from).collect::<Json>()
            };
            names.push(("min".into(), bound(f32::min)));
            names.push(("max".into(), bound(f32::max)));
        }
        own
    }

    pub fn bytes(&mut self, rows: &[[u8; 4]]) -> usize {
        let view = self.view(rows.as_flattened(), Some(CORNERS));
        self.accessor(view, BYTE, "VEC4", rows.len())
    }

    pub fn longs(&mut self, own: &[u32]) -> usize {
        let bytes: Vec<u8> = own.iter().flat_map(|own| own.to_le_bytes()).collect();
        let view = self.view(&bytes, Some(ORDER));
        self.accessor(view, LONG, "SCALAR", own.len())
    }

    /// The number of the texture that shows the *png*.
    pub fn picture(&mut self, name: &str, png: &[u8]) -> usize {
        let view = self.view(png, None);
        self.images.push(object([
            ("name", name.into()),
            ("mimeType", "image/png".into()),
            ("bufferView", view.into()),
        ]));
        self.images.len() - 1
    }

    fn motion(&mut self) -> &mut Motion {
        if self.motions.len() <= self.motion {
            self.motions.resize_with(self.motion + 1, Motion::default);
        }
        &mut self.motions[self.motion]
    }

    /// From here on what moves belongs to the animation of that *name*; it is a new one if there is none.
    pub fn begins(&mut self, name: &str) {
        self.motion(); // the first keeps its place, also when nothing moves in it
        let known = self.motions.iter().skip(1).position(|own| own.name == name);
        self.motion = known.map_or(self.motions.len(), |own| own + 1);
        self.motion().name = name.to_owned();
    }

    /// From here on what moves belongs to the first one again.
    pub fn ends(&mut self) {
        self.motion = 0;
    }

    /// How many animations something moves in beside the first.
    pub fn others(&self) -> usize {
        self.motions.iter().skip(1).filter(|own| !own.channels.is_empty()).count()
    }

    /// A sampler: how the values go from one of the *times* to the next.
    fn sampler(&mut self, times: usize, values: usize) -> usize {
        let own = self.motion();
        *own.known.entry((times, values)).or_insert_with(|| {
            own.samplers.push(object([("input", times.into()), ("output", values.into())]));
            own.samplers.len() - 1
        })
    }

    /// The *values* at the *times* move the *node*. *path*: "rotation" or "translation".
    pub fn moves(&mut self, (times, values): (usize, usize), node: usize, path: &str) {
        let sampler = self.sampler(times, values);
        let target = object([("node", node.into()), ("path", path.into())]);
        self.motion().channels.push(object([("sampler", sampler.into()), ("target", target)]));
    }

    /// When the *node* and what hangs on it is there.
    pub fn comes(&mut self, node: usize, when: Json) {
        let said = object([("node", node.into()), ("comes", when)]);
        self.nodes[node].extras.push(("annoRda".into(), said));
    }

    /// Its number; those that are alike are one.
    pub fn lamp(&mut self, own: Json) -> usize {
        if !self.further.contains(&shines::NAME) {
            self.further.push(shines::NAME);
        }
        self.lamps.iter().position(|other| *other == own).unwrap_or_else(|| {
            self.lamps.push(own);
            self.lamps.len() - 1
        })
    }

    pub fn is_moved(&self) -> bool {
        self.motions.iter().any(|own| !own.channels.is_empty())
    }

    /// The whole file. *roots*: the nodes that stand on no other. *nights*: what is there beside them in a second scene, that
    /// of the night; programs open the first one. *motion*: the name of its first
    /// animation. Err: it is larger than such a file can be.
    pub fn file(
        mut self,
        roots: &[usize],
        nights: &[usize],
        motion: &str,
        about: Json,
    ) -> Result<Vec<u8>, String> {
        let mut bytes = self.bytes;
        bytes.resize(bytes.len().next_multiple_of(STEP), 0);
        let mut scenes = vec![object([("nodes", list(roots))])];
        if !nights.is_empty() {
            let all = [roots, nights].concat();
            scenes.push(object([("name", "By night".into()), ("nodes", list(&all))]));
        }
        let mut own = vec![
            ("asset".to_owned(), about),
            ("scene".to_owned(), 0_usize.into()),
            ("scenes".to_owned(), Json::List(scenes)),
        ];
        if !self.lamps.is_empty() {
            let lamps = object([("lights", Json::List(self.lamps))]);
            own.push(("extensions".to_owned(), object([(shines::NAME, lamps)])));
        }
        let mut add = |name: &str, list: Vec<Json>| {
            if !list.is_empty() {
                own.push((name.to_owned(), Json::List(list)));
            }
        };
        let seen = |at: usize| object([("sampler", 0_usize.into()), ("source", at.into())]);
        add("extensionsUsed", self.further.iter().map(|&own| own.into()).collect());
        add("nodes", self.nodes.into_iter().map(Node::json).collect());
        add("meshes", self.meshes);
        add("materials", self.materials);
        add("textures", (0..self.images.len()).map(seen).collect());
        if !self.images.is_empty() {
            let smooth = [("magFilter", LINEAR.into()), ("minFilter", LINEAR_IN_SIZES.into())];
            add("samplers", vec![object(smooth)]);
        }
        add("images", self.images);
        add("skins", self.skins);
        if let Some(first) = self.motions.first_mut() {
            first.name = motion.to_owned();
        }
        // One that moves nothing is none for glTF.
        let motions = self.motions.into_iter().filter(|own| !own.channels.is_empty());
        add("animations", motions.map(Motion::json).collect());
        add("accessors", self.accessors);
        add("bufferViews", self.views);
        add("buffers", vec![object([("byteLength", bytes.len().into())])]);

        let mut text = Json::Object(own).to_string().into_bytes();
        text.resize(text.len().next_multiple_of(STEP), b' ');
        let long = |own: usize| u32::try_from(own).map_err(|_| "it is larger than 4 GB".to_owned());
        let whole = 12 + 8 + text.len() + 8 + bytes.len();
        let mut file = Vec::with_capacity(whole);
        file.extend(MAGIC);
        file.extend(VERSION.to_le_bytes());
        file.extend(long(whole)?.to_le_bytes());
        for (kind, chunk) in [(JSON_CHUNK, text), (BYTES_CHUNK, bytes)] {
            file.extend(long(chunk.len())?.to_le_bytes());
            file.extend(kind);
            file.extend(chunk);
        }
        Ok(file)
    }
}

pub fn list(own: &[usize]) -> Json {
    own.iter().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_reads_back() {
        let mut own = Glb::default();
        own.floats(&[[1.0, 2.0, 3.0], [-1.0, 5.0, 0.0]], Some(CORNERS), true);
        own.nodes.push(Node { name: "a \"b\"".into(), ..Node::default() });
        let file = own.file(&[0], &[], "", object([("version", "2.0".into())])).unwrap();
        assert_eq!(file.len() % STEP, 0);
        assert_eq!(file[8..12], (file.len() as u32).to_le_bytes());
        let long = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
        let json = Json::read(std::str::from_utf8(&file[20..20 + long]).unwrap()).unwrap();
        let Some(Json::List(accessors)) = json.get("accessors") else { panic!() };
        assert_eq!(accessors[0].get("max"), Some(&Json::from_iter([1.0, 5.0, 3.0])));
        let Some(Json::List(nodes)) = json.get("nodes") else { panic!() };
        assert_eq!(nodes[0].get("name").and_then(Json::text), Some("a \"b\""));
        assert_eq!(file.len(), 20 + long + 8 + 24);
    }
}
