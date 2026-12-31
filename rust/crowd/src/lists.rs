//! Lists that Python and Rust hand each other.
use anno_bridge::read;

#[repr(C)]
pub struct List<T> {
    at: *const T,
    count: usize,
}

impl<T> List<T> {
    /// # Safety
    /// The list is as long as it says and stays unchanged as long as the slice is used.
    pub unsafe fn read<'a>(&self) -> Option<&'a [T]> {
        // SAFETY: the caller promises that *count* values stand at `at` and stay unchanged as long
        // as the slice is used; `read` itself refuses null and what is not aligned.
        unsafe { read(self.at, self.count) }
    }

    /// For Python to read, as long as *values* is not changed.
    pub fn of(values: &[T]) -> List<T> {
        List { at: values.as_ptr(), count: values.len() }
    }
}

/// The way of one number, a piece or a small thing, and one more value of it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Way {
    pub way: [f64; 3],
    pub more: f64,
    pub number: u32,
}
