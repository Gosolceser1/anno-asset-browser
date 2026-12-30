//! Questions to Binary Ninja about the two games' exe files. Binary Ninja Personal answers only inside its own
//! window: the plugin `binja-host` calls `anno_binja_run` there for every job that the program `bn` puts in the queue.
pub mod changes;
pub mod classes;
pub mod code;
pub mod core;
pub mod job;
pub mod medium;
pub mod names;
pub mod state;
pub mod types;
pub mod values;
pub mod view;

/// Called by the plugin with the open views and the text of a job.
///
/// # Safety
/// *views* holds *count* views of Binary Ninja's, of which the caller owns a reference until this returns; *job* holds
/// *length* bytes; neither is changed meanwhile.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn anno_binja_run(
    views: *const *mut core::View,
    count: usize,
    job: *const u8,
    length: usize,
) {
    // SAFETY: not null, its length was told with it, and it is not freed before the last use.
    let views = if count == 0 { &[] } else { unsafe { std::slice::from_raw_parts(views, count) } };
    let words =
        // SAFETY: not null, its length was told with it, and it is not freed before the last use.
        String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(job, length) }).into_owned();
    // SAFETY: the views are the caller's, who keeps them until this returns.
    unsafe { job::run(views, &words) };
}
