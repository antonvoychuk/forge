//! `forge doctor`: which of the programs forge needs are there.

use std::path::PathBuf;

use super::Stop;
use crate::error::Error;
use crate::git;
use crate::language;
use crate::requirements::Requirement;

/// Says which of the programs forge needs are there, with their versions, and
/// fails when one is missing or too old.
pub(super) fn run() -> Result<(), Stop> {
    let dir = std::env::current_dir().map_err(|cause| Error::Io {
        path: PathBuf::from("."),
        action: "failed to find the current directory",
        cause,
    })?;
    let mut needs: Vec<&Requirement> = vec![&git::FOR_REPOSITORY];
    for language in language::all() {
        needs.extend(language.requires.iter());
    }
    let mut problems = 0;
    for need in &needs {
        match need.probe(&dir) {
            Ok(found) => {
                let program = format!("{} {found}", need.program);
                println!("ok: {}, needed {}", program.trim_end(), need.needed_for);
            }
            Err(unmet) => {
                problems += 1;
                let error = Error::Requirement {
                    program: need.program,
                    needed_for: need.needed_for,
                    skip: need.skip,
                    unmet,
                };
                println!("problem: {error}");
            }
        }
    }
    match problems {
        0 => Ok(()),
        _ => Err(Stop::Failed(format!(
            "{problems} of {} requirements are not met",
            needs.len()
        ))),
    }
}
