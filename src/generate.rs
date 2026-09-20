//! Creating a project: its directory, and the parts written into it.

use std::path::Path;

use crate::error::Error;
use crate::target::create_target;

/// One part of a new project, written into the directory in its turn.
pub trait Step {
    /// Writes the step's files into `dir`, which already exists.
    fn write(&self, dir: &Path) -> Result<(), Error>;
}

/// Creates `target_dir`, which must not exist, and runs `steps` in it.
pub fn new_project(target_dir: &Path, steps: &[&dyn Step]) -> Result<(), Error> {
    create_target(target_dir)?;
    for step in steps {
        step.write(target_dir).map_err(|cause| Error::Incomplete {
            path: target_dir.to_path_buf(),
            cause: Box::new(cause),
        })?;
    }
    Ok(())
}
