//! The spec's data (`apps/shared/dashboard.rs`) and the row count from `--rows`.

#[allow(dead_code)]
#[path = "../../shared/dashboard.rs"]
pub mod spec;

pub use spec::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub static ROWS: AtomicUsize = AtomicUsize::new(100);

/// True for the `list` scenario (`--scenario list`).
pub static LIST: AtomicBool = AtomicBool::new(false);

pub fn list() -> bool {
    LIST.load(Ordering::Relaxed)
}

pub fn rows() -> usize {
    ROWS.load(Ordering::Relaxed)
}

pub fn hex(c: u32) -> String {
    format!("#{c:06x}")
}
