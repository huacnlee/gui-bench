//! The spec's data (`apps/shared/dashboard.rs`) and the row count from `--rows`.

#[allow(dead_code)]
#[path = "../../shared/dashboard.rs"]
pub mod spec;

pub use spec::*;
use std::sync::atomic::{AtomicUsize, Ordering};

pub static ROWS: AtomicUsize = AtomicUsize::new(100);

pub fn rows() -> usize {
    ROWS.load(Ordering::Relaxed)
}

pub fn hex(c: u32) -> String {
    format!("#{c:06x}")
}
