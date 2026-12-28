//! Many meshes behind each other in the lists that the card gets. Their room is taken once and then filled by several
//! cores: the simpler meshes of an arena are some hundred megabytes.
use std::ops::Range;
use std::sync::Mutex;

use anno_render::scene::{Simpler, Stream};

/// So many bytes are worth one more core.
const WORTH: usize = 1 << 20;

/// The room of one mesh, all of it 0, for whoever fills it.
pub struct Room<'a> {
    /// The numbers of its corners, and what each further stream says of them.
    pub numbers: &'a mut [f32],
    pub more: Vec<&'a mut [f32]>,
    /// The corners of its triangles, counted from the first one of all meshes: its own first one is *before*.
    pub first_like: &'a mut [u32],
    pub before: u32,
}

type Fills<'a> = Box<dyn FnOnce(Room) + Send + 'a>;

struct Wanted<'a> {
    corners: usize,
    list: usize,
    fills: Fills<'a>,
}

/// The meshes that want a place behind what is there.
#[derive(Default)]
pub struct Joined<'a> {
    /// Where the list of the next one begins.
    next: usize,
    all: Vec<Wanted<'a>>,
}

impl<'a> Joined<'a> {
    pub fn behind(own: &Simpler) -> Self {
        Self { next: own.first_like.len(), all: Vec::new() }
    }

    /// One of so many *corners* with a *list* as long as that, which *fills* its room later. Where its list will be.
    pub fn add(
        &mut self,
        corners: usize,
        list: usize,
        fills: impl FnOnce(Room) + Send + 'a,
    ) -> Range<u32> {
        let begins = self.next;
        self.next += list;
        self.all.push(Wanted { corners, list, fills: Box::new(fills) });
        begins as u32..self.next as u32
    }

    /// All of them into the lists, which nobody else may have changed since `behind`. *each*: how many numbers a corner
    /// has, *more*: how many it has in each further stream.
    pub fn puts(self, into: &mut Simpler, each: usize, more: &[usize]) {
        let [corners, list] = [|own: &Wanted| own.corners, |own: &Wanted| own.list]
            .map(|of| self.all.iter().map(of).sum::<usize>());
        let mut before = into.numbers.len() / each;
        into.more.resize_with(more.len(), Vec::new);
        let mut numbers = room(&mut into.numbers, corners * each);
        let further = into.more.iter_mut().zip(more);
        let mut further: Vec<_> = further.map(|(own, each)| room(own, corners * each)).collect();
        let mut lists = room(&mut into.first_like, list);
        let mut rooms = Vec::with_capacity(self.all.len());
        for own in self.all {
            let streams = further.iter_mut().zip(more);
            let own_room = Room {
                numbers: first(&mut numbers, own.corners * each),
                more: streams.map(|(rest, each)| first(rest, own.corners * each)).collect(),
                first_like: first(&mut lists, own.list),
                before: before as u32,
            };
            before += own.corners;
            rooms.push((own.fills, own_room));
        }
        let bytes = size_of::<f32>() * (corners * (each + more.iter().sum::<usize>()) + list);
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let rooms = Mutex::new(rooms.into_iter());
        let works = || {
            loop {
                let Some((fills, own)) = rooms.lock().ok().and_then(|mut own| own.next()) else {
                    break;
                };
                fills(own);
            }
        };
        std::thread::scope(|scope| {
            for _helper in 1..cores.min(bytes / WORTH) {
                scope.spawn(works);
            }
            works();
        });
    }
}

/// So *many* more behind what *own* has, all 0. What nobody has touched yet costs nothing, so each core has the work of
/// its part.
fn room<T: Clone + Default>(own: &mut Vec<T>, many: usize) -> &mut [T] {
    let before = own.len();
    let mut all = vec![T::default(); before + many];
    all[..before].clone_from_slice(own);
    *own = all;
    &mut own[before..]
}

/// The first so *many* of the *rest*, which goes on behind them.
fn first<'a, T>(rest: &mut &'a mut [T], many: usize) -> &'a mut [T] {
    let (own, others) = std::mem::take(rest).split_at_mut(many);
    *rest = others;
    own
}

/// What a stream says of a *corner*; nothing: it does not have that one.
pub fn row<'a>(of: &'a Stream, corner: u32) -> &'a [f32] {
    let from = corner as usize * of.each();
    of.numbers.get(from..from + of.each()).unwrap_or_default()
}

/// The same *row* for every corner in *into*.
pub fn repeats(into: &mut [f32], row: &[f32]) {
    into.chunks_exact_mut(row.len().max(1)).for_each(|into| into.copy_from_slice(row));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mesh with so many corners, whose numbers say which one it is.
    fn numbers(of: usize, corners: usize, each: usize) -> Vec<f32> {
        (0..corners * each).map(|at| (of * 10_000 + at) as f32).collect()
    }

    #[test]
    fn many_cores_put_them_where_one_after_the_other_does() {
        const MORE: [usize; 2] = [3, 1];
        let sizes: Vec<usize> = (0..300).map(|at| [0, 1, 700, 33, 2_500][at % 5]).collect();
        let list = |corners: usize| (0..corners as u32).rev().chain(0..corners as u32 / 2);
        let begins = || Simpler {
            numbers: vec![1.5; 16],
            more: vec![vec![2.5; 6], vec![3.5; 2]],
            first_like: vec![1, 0, 1],
            levels: Vec::new(),
        };
        // One after the other.
        let mut wanted = begins();
        let mut places = Vec::new();
        for (at, &corners) in sizes.iter().enumerate() {
            let before = wanted.numbers.len() as u32 / 8;
            wanted.numbers.extend(numbers(at, corners, 8));
            wanted.more[0].extend(numbers(at, corners, 3));
            wanted.more[1].extend((0..corners).map(|_| at as f32));
            let from = wanted.first_like.len() as u32;
            wanted.first_like.extend(list(corners).map(|own| before + own));
            places.push(from..wanted.first_like.len() as u32);
        }
        let mut found = begins();
        let mut joined = Joined::behind(&found);
        let told = (0..).zip(&sizes).map(|(at, &corners)| {
            joined.add(corners, list(corners).count(), move |room| {
                room.numbers.copy_from_slice(&numbers(at, corners, 8));
                let [three, one]: [&mut [f32]; 2] = room.more.try_into().unwrap();
                three.copy_from_slice(&numbers(at, corners, 3));
                repeats(one, &[at as f32]);
                let list = list(corners).map(|own| room.before + own);
                room.first_like.iter_mut().zip(list).for_each(|(into, own)| *into = own);
            })
        });
        let told: Vec<Range<u32>> = told.collect();
        joined.puts(&mut found, 8, &MORE);
        assert_eq!(told, places);
        assert_eq!(found.numbers, wanted.numbers);
        assert_eq!(found.more, wanted.more);
        assert_eq!(found.first_like, wanted.first_like);
    }

    #[test]
    fn nothing_wanted_changes_nothing() {
        let mut own = Simpler { numbers: vec![1.0; 8], ..Simpler::default() };
        Joined::behind(&own).puts(&mut own, 8, &[2]);
        assert_eq!((own.numbers.len(), own.more, own.first_like.len()), (8, vec![vec![]], 0));
    }

    #[test]
    fn a_stream_without_a_corner_says_nothing() {
        let own = Stream { numbers: &[1.0, 2.0, 3.0, 4.0], attributes: &[(5, 2)] };
        assert_eq!([row(&own, 1), row(&own, 2)], [&[3.0, 4.0][..], &[]]);
    }
}
