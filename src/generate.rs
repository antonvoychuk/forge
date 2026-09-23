//! Creating a project: its directory, and the parts written into it.

use std::path::Path;

use crate::error::Error;
use crate::git::{self, Setup};
use crate::target::create_target;

/// One part of a new project, written into the directory in its turn.
pub trait Step {
    /// Writes the step's files into `dir`, which already exists.
    fn write(&self, dir: &Path) -> Result<(), Error>;
}

/// Creates `target_dir`, which must not exist, and runs `steps` in it. `setup`
/// says how much git to use: none, or a repository. A failure after the
/// directory exists says where it was left.
pub fn new_project(target_dir: &Path, steps: &[&dyn Step], setup: Setup) -> Result<(), Error> {
    create_target(target_dir)?;
    populate(target_dir, steps, setup).map_err(|cause| Error::Incomplete {
        path: target_dir.to_path_buf(),
        cause: Box::new(cause),
    })
}

fn populate(target_dir: &Path, steps: &[&dyn Step], setup: Setup) -> Result<(), Error> {
    if setup != Setup::Nothing {
        git::init(target_dir)?;
    }
    for step in steps {
        step.write(target_dir)?;
    }
    Ok(())
}
