//! Sovra compiler library and command-line support.

pub mod cli;
pub mod compiler;
mod doctor;
mod formatter;
mod native_build;
mod project_new;

/// Retrieve the embedded notices for pinned vendored dependency sources.
pub fn third_party_notices() -> &'static str {
    include_str!("../THIRD_PARTY_NOTICES.txt")
}
