//! Programs forge needs, checked before anything is written.

use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use crate::error::{Error, Unmet, plain};

/// A program forge needs, and what for.
pub struct Requirement {
    pub program: &'static str,
    /// The oldest version that will do, as (major, minor). `None` accepts any
    /// version that runs.
    pub min: Option<(u32, u32)>,
    /// What forge needs the program for; finishes "it is needed ...".
    pub needed_for: &'static str,
    /// The flag that avoids the need.
    pub skip: &'static str,
    /// Variables the program runs with.
    pub env: &'static [(&'static str, &'static str)],
}

/// Checks each requirement by running `program --version` in `dir`, where the
/// program will later run.
pub fn check(dir: &Path, requirements: &[&Requirement]) -> Result<(), Error> {
    for requirement in requirements {
        if let Err(unmet) = requirement.probe(dir) {
            return Err(Error::Requirement {
                program: requirement.program,
                needed_for: requirement.needed_for,
                skip: requirement.skip,
                unmet,
            });
        }
    }
    Ok(())
}

impl Requirement {
    /// Runs the program in `dir` and returns the version it reports, as written
    /// (empty when it reports none and none is needed), or why it can't be used.
    pub fn probe(&self, dir: &Path) -> Result<String, Unmet> {
        let output = match Command::new(self.program)
            .arg("--version")
            .envs(self.env.iter().copied())
            .current_dir(dir)
            .output()
        {
            Ok(output) => output,
            Err(cause) if cause.kind() == ErrorKind::NotFound => return Err(Unmet::Missing),
            Err(cause) => return Err(Unmet::Broken(plain(&cause))),
        };
        if !output.status.success() {
            let said = String::from_utf8_lossy(&output.stderr);
            let said = said.trim();
            return Err(Unmet::Broken(if said.is_empty() {
                output.status.to_string()
            } else {
                said.to_string()
            }));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let Some(min) = self.min else {
            return Ok(version_in(&text)
                .map(|(found, _)| found)
                .unwrap_or_default());
        };
        match version_in(&text) {
            Some((found, at)) if at >= min => Ok(found),
            Some((found, _)) => Err(Unmet::TooOld { found, min }),
            None => Err(Unmet::Broken(format!("no version in {text:?}"))),
        }
    }
}

/// The first version in a program's `--version` output, as written and as
/// (major, minor).
fn version_in(text: &str) -> Option<(String, (u32, u32))> {
    text.split_whitespace().find_map(|word| {
        let mut parts = word.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        Some((word.to_string(), (major, minor)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_is_found_in_what_programs_print() {
        for (text, expected) in [
            ("git version 2.43.0\n", "2.43.0"),
            ("git version 2.39.3 (Apple Git-145)\n", "2.39.3"),
            ("cargo 1.98.1 (797e8a9bc 2026-08-05)\n", "1.98.1"),
            ("git version 2.28\n", "2.28"),
        ] {
            let (found, _) = version_in(text).unwrap();
            assert_eq!(found, expected, "{text:?}");
        }
        assert_eq!(version_in("git version 2.28.1").unwrap().1, (2, 28));
    }

    #[test]
    fn output_without_a_version_gives_none() {
        for text in ["", "no version here", "version 2", "git version x.y"] {
            assert!(version_in(text).is_none(), "{text:?}");
        }
    }

    fn requirement_for(script: &str, min: (u32, u32)) -> (tempfile::TempDir, Requirement) {
        use std::os::unix::fs::PermissionsExt;

        let bin_dir = tempfile::tempdir().unwrap();
        let path = bin_dir.path().join("tool");
        std::fs::write(&path, format!("#!/bin/sh\necho {script}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        let requirement = Requirement {
            program: Box::leak(path.to_string_lossy().into_owned().into_boxed_str()),
            min: Some(min),
            needed_for: "for a test",
            skip: "--skip",
            env: &[],
        };
        (bin_dir, requirement)
    }

    #[test]
    fn the_oldest_version_that_will_do_is_accepted_and_the_one_before_it_is_not() {
        for (printed, accepted) in [
            ("tool 2.27.9", false),
            ("tool 2.28.0", true),
            ("tool 2.100.0", true),
            ("tool 1.99.0", false),
        ] {
            let (bin_dir, requirement) = requirement_for(printed, (2, 28));

            let probed = requirement.probe(bin_dir.path());

            assert_eq!(probed.is_ok(), accepted, "{printed}");
        }
    }
}
