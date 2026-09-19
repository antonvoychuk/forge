//! Creating a project: its directory, and the parts written into it.

use std::path::Path;

use crate::error::Error;
use crate::target::create_target;

/// Creates `target_dir`, which must not exist.
pub fn new_project(target_dir: &Path) -> Result<(), Error> {
    create_target(target_dir)
}
