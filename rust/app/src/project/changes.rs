//! What the way through Blender changed (app/project_diff.py): the triangles of each material, and
//! every triangle by its middle, whatever its material is called.
use std::collections::HashMap;

use anno_export::opened::Saved;
use anno_render::matrix::moved;

use crate::desk::thousands;

const STEPS: f64 = 100.0; // in a unit: 1 cm
/// Of the faces of a material that is gone; so many still lie under another name.
const SAME: f64 = 0.9;
const NAMED: usize = 8;

type Middle = [i64; 3];

/// How often each is there, in the order in which they came.
#[derive(Default)]
struct Counts(Vec<(String, usize)>);

impl Counts {
    fn add(&mut self, name: &str) {
        match self.0.iter_mut().find(|own| own.0 == name) {
            Some(own) => own.1 += 1,
            None => self.0.push((name.into(), 1)),
        }
    }

    /// The first of those that are there most often.
    fn most(&self) -> Option<&(String, usize)> {
        self.0.iter().rev().max_by_key(|own| own.1)
    }
}

/// The triangles of a model.
#[derive(Default)]
pub struct Side {
    /// The middle of each, and the number of its name.
    all: Vec<(Middle, usize)>,
    names: Vec<String>,
}

impl Side {
    fn of(saved: &Saved) -> Self {
        let names = saved.looks.iter().map(|own| own.name.clone()).collect();
        let mut own = Self { all: Vec::new(), names };
        for (place, mesh) in &saved.pieces {
            let corner = |corner: u32| moved(place, mesh.positions[corner as usize].map(f64::from));
            for group in &mesh.groups {
                let three = mesh.indices.chunks_exact(3).take(group.count as usize / 3);
                own.all.extend(three.map(|three| {
                    let [a, b, c] = [three[0], three[1], three[2]].map(corner);
                    let middle = std::array::from_fn(|axis| {
                        ((a[axis] + b[axis] + c[axis]) / 3.0 * STEPS).round() as i64
                    });
                    (middle, group.material as usize)
                }));
            }
        }
        own
    }
}

/// Without the number that Blender gives a second material of the same name.
fn key(name: &str) -> String {
    let digits = name.len().checked_sub(4).and_then(|at| name.get(at..));
    let is_second = digits
        .and_then(|own| own.strip_prefix('.'))
        .is_some_and(|own| own.bytes().all(|own| own.is_ascii_digit()));
    let own = if is_second { &name[..name.len() - 4] } else { name };
    own.trim().to_lowercase()
}

struct Row {
    key: String,
    name: String,
    original: usize,
    edited: usize,
    is_renamed: bool,
}

impl Row {
    fn delta(&self) -> i64 {
        self.edited as i64 - self.original as i64
    }

    fn status(&self) -> &'static str {
        match (self.is_renamed, self.delta()) {
            (true, 0) => "renamed",
            _ if self.original == 0 => "new",
            _ if self.edited == 0 => "removed",
            (_, 0) => "same",
            _ => "changed",
        }
    }
}

pub struct Diff {
    original: usize,
    edited: usize,
    rows: Vec<Row>,
    matched: usize,
    lost: usize,
    added: usize,
    /// Two faces in one place, of which Blender kept one.
    merged: usize,
    lost_by: Vec<(String, usize)>,
}

fn counted(side: &Side) -> HashMap<Middle, usize> {
    let mut found = HashMap::new();
    side.all.iter().for_each(|own| *found.entry(own.0).or_insert(0) += 1);
    found
}

/// The names of the faces at each place.
fn owners<'a>(side: &Side, names: &'a [String]) -> HashMap<Middle, Counts> {
    let mut found: HashMap<Middle, Counts> = HashMap::new();
    let name = |at: usize| -> &'a str { &names[at] };
    side.all.iter().for_each(|own| found.entry(own.0).or_default().add(name(own.1)));
    found
}

/// The add-on calls a material after its textures: a name that is a part of one that is gone, with
/// as many triangles, is that one.
fn pairs_names(rows: &mut Vec<Row>) {
    let gone: Vec<String> =
        rows.iter().filter(|own| own.edited == 0).map(|own| own.key.clone()).collect();
    for old in gone {
        let Some(at) = rows.iter().position(|own| own.key == old) else { continue };
        let many = rows[at].original;
        let fits = |own: &&Row| own.original == 0 && own.edited == many && old.contains(&own.key);
        let longest = rows.iter().filter(fits).map(|own| own.key.len()).max();
        let is_it = |own: &&Row| fits(own) && Some(own.key.len()) == longest;
        let Some(new) = rows.iter().find(is_it).map(|own| own.key.clone()) else { continue };
        (rows[at].edited, rows[at].is_renamed) = (many, true);
        rows.retain(|own| own.key != new);
    }
}

/// Faces that all lie where they were, under another name.
fn pairs_places(rows: &mut Vec<Row>, original: &Side, edited: &Side) {
    let is_gone = |own: &&Row| own.edited == 0 && own.original > 0;
    let gone: Vec<String> = rows.iter().filter(is_gone).map(|own| own.key.clone()).collect();
    if gone.is_empty() {
        return;
    }
    let [before, after] =
        [original, edited].map(|own| own.names.iter().map(|own| key(own)).collect::<Vec<_>>());
    let there = owners(edited, &after);
    for old in gone {
        let (mut many, mut found) = (0, Counts::default());
        for (middle, _) in original.all.iter().filter(|own| before[own.1] == old) {
            many += 1;
            if let Some((name, _)) = there.get(middle).and_then(Counts::most) {
                found.add(name);
            }
        }
        let Some((name, hits)) = found.most() else { continue };
        let Some(new) = rows.iter().position(|own| own.key == *name) else { continue };
        if (*hits as f64) < SAME * many as f64 {
            continue;
        }
        let Some(at) = rows.iter().position(|own| own.key == old) else { continue };
        let own = rows[at].original;
        (rows[at].edited, rows[at].is_renamed) = (own, true);
        rows[new].edited = rows[new].edited.saturating_sub(own);
        if rows[new].edited == 0 && rows[new].original == 0 {
            rows.remove(new);
        }
    }
}

impl Diff {
    pub fn of(original: &Saved, edited: &Saved) -> Self {
        Self::between(&Side::of(original), &Side::of(edited))
    }

    fn between(original: &Side, edited: &Side) -> Self {
        let mut rows: Vec<Row> = Vec::new();
        for (side, is_edited) in [(original, false), (edited, true)] {
            let mut many = vec![0; side.names.len()];
            side.all.iter().for_each(|own| many[own.1] += 1);
            for (name, many) in side.names.iter().zip(many).filter(|own| own.1 > 0) {
                let key = key(name);
                let at = rows.iter().position(|own| own.key == key).unwrap_or_else(|| {
                    let name = name.clone();
                    rows.push(Row { key, name, original: 0, edited: 0, is_renamed: false });
                    rows.len() - 1
                });
                *(if is_edited { &mut rows[at].edited } else { &mut rows[at].original }) += many;
            }
        }
        pairs_names(&mut rows);
        pairs_places(&mut rows, original, edited);
        rows.sort_by_key(|own| {
            (own.status() == "same", -own.delta().abs(), own.name.to_lowercase())
        });
        let (before, after) = (counted(original), counted(edited));
        let names = owners(original, &original.names);
        let (mut matched, mut lost, mut merged) = (0, 0, 0);
        let mut by: HashMap<&str, usize> = HashMap::new();
        for (middle, &many) in &before {
            let still = after.get(middle).copied().unwrap_or(0);
            let gone = many.saturating_sub(still);
            matched += many.min(still);
            lost += gone;
            merged += if still > 0 { gone } else { 0 };
            if let Some((name, _)) = names[middle].most().filter(|_| gone > 0) {
                *by.entry(name).or_insert(0) += gone;
            }
        }
        let mut lost_by: Vec<(String, usize)> =
            by.into_iter().map(|(name, many)| (name.into(), many)).collect();
        lost_by.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let (all, whole) = (original.all.len(), edited.all.len());
        Self {
            original: all,
            edited: whole,
            rows,
            matched,
            lost,
            added: whole - matched,
            merged,
            lost_by,
        }
    }

    /// With less than half of them alike the two stand in different places or sizes.
    fn is_comparable(&self) -> bool {
        self.original > 0 && 2 * self.matched >= self.original.min(self.edited)
    }
}

fn signed(own: i64) -> String {
    let sign = if own < 0 { '-' } else { '+' };
    format!("{sign}{}", thousands(own.unsigned_abs() as usize))
}

/// The changes in lines, at most so many materials.
pub fn summary(own: &Diff, most: usize) -> Vec<String> {
    let delta = own.edited as i64 - own.original as i64;
    let mut lines = vec![format!(
        "Triangles: original {} → edited {} ({})",
        thousands(own.original),
        thousands(own.edited),
        signed(delta)
    )];
    if own.is_comparable() {
        lines.push(format!(
            "Geometry: {} unchanged · {} removed or moved · {} added or moved",
            thousands(own.matched),
            thousands(own.lost),
            thousands(own.added)
        ));
        if own.merged > 0 {
            lines.push(format!(
                "  of the removed, {} were stacked duplicate faces (an identical face is still \
                 there): merged, no visible change",
                thousands(own.merged)
            ));
        }
        if !own.lost_by.is_empty() {
            lines.push("Removed/moved faces came from:".into());
            let named = own.lost_by.iter().take(NAMED);
            lines.extend(named.map(|(name, many)| format!("  {name}: {}", thousands(*many))));
        }
    } else {
        lines.push(
            "Geometry: models are in different frames; comparing by material only.".to_owned(),
        );
    }
    let is_changed = |own: &&Row| !matches!(own.status(), "same" | "renamed");
    let renamed = own.rows.iter().filter(|own| own.status() == "renamed").count();
    let mut line = format!(
        "Materials: {} differ of {}",
        own.rows.iter().filter(is_changed).count(),
        own.rows.len()
    );
    if renamed > 0 {
        line += &format!(" ({renamed} only renamed by the Blender add-on)");
    }
    lines.push(line);
    lines.extend(own.rows.iter().filter(is_changed).take(most).map(|own| {
        format!(
            "  [{}] {}: {} → {} ({})",
            own.status(),
            own.name,
            thousands(own.original),
            thousands(own.edited),
            signed(own.delta())
        )
    }));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn side(own: &[(&str, &[i64])]) -> Side {
        let mut found = Side::default();
        for (number, (name, places)) in own.iter().enumerate() {
            found.names.push((*name).into());
            found.all.extend(places.iter().map(|&own| ([own, 0, 0], number)));
        }
        found
    }

    #[test]
    fn nothing_changed() {
        let own = side(&[("wall", &[1, 2, 3])]);
        let found = Diff::between(&own, &side(&[("Wall.001", &[1, 2, 3])]));
        let lines = summary(&found, 30);
        assert_eq!(lines[0], "Triangles: original 3 → edited 3 (+0)");
        assert_eq!(lines[1], "Geometry: 3 unchanged · 0 removed or moved · 0 added or moved");
        assert_eq!(lines[2], "Materials: 0 differ of 1");
    }

    #[test]
    fn a_new_name_is_no_loss() {
        let own = side(&[("pbr_props_ba96_0", &[1, 2]), ("decal", &[5, 6]), ("roof", &[8, 9])]);
        let new = side(&[("props", &[1, 2]), ("Unnamed", &[5, 6]), ("roof", &[8])]);
        let found = Diff::between(&own, &new);
        let lines = summary(&found, 30).join("\n");
        assert!(lines.contains("1 differ of 3 (2 only renamed"), "{lines}");
        assert!(lines.contains("[changed] roof: 2 → 1 (-1)"), "{lines}");
        assert!(lines.contains("  roof: 1"), "{lines}");
    }

    #[test]
    fn faces_in_one_place_are_merged() {
        let found = Diff::between(&side(&[("a", &[1, 1, 2])]), &side(&[("a", &[1, 2])]));
        assert_eq!((found.lost, found.merged, found.matched), (1, 1, 2));
        let found = Diff::between(&side(&[("a", &[1, 2])]), &side(&[("a", &[7, 8])]));
        assert!(!found.is_comparable());
    }
}
