//! The target directory: name rules, path resolution and creation.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf};

use crate::error::Error;

/// Creates the target and its missing parents. The target itself uses
/// `create_dir`, which is atomic: a separate free-check can lose a race.
pub fn create_target(target_dir: &Path) -> Result<(), Error> {
    let io_error = |path: &Path, cause| Error::Io {
        path: path.to_path_buf(),
        action: "failed to create directory",
        cause,
    };
    if let Some(parent) = target_dir.parent() {
        fs::create_dir_all(parent).map_err(|cause| io_error(parent, cause))?;
    }
    fs::create_dir(target_dir).map_err(|cause| match cause.kind() {
        ErrorKind::AlreadyExists => Error::AlreadyExists(target_dir.to_path_buf()),
        _ => io_error(target_dir, cause),
    })
}

/// The name may become the directory, so it must be one plain directory name.
pub fn validate_project_name(name: &str) -> Result<(), Error> {
    let reason = if name.is_empty() {
        "it is empty"
    } else if name != name.trim() {
        "it has leading or trailing spaces"
    } else if name.chars().any(char::is_control) {
        "it contains a control character"
    } else if name == "." || name == ".." {
        "it names the current or the parent directory"
    } else if name.contains('/') {
        "it contains \"/\" (use --dir to choose where the project goes)"
    } else if name.starts_with('-') {
        "it starts with \"-\", which reads as an option"
    } else {
        return Ok(());
    };
    Err(Error::InvalidProjectName {
        name: name.to_string(),
        reason,
    })
}

/// Whether something exists at `path`. Only "not found" means no; any other
/// error is reported.
fn present(path: &Path) -> Result<bool, Error> {
    match path.symlink_metadata() {
        Ok(_) => Ok(true),
        Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(false),
        Err(cause) => Err(Error::Io {
            path: path.to_path_buf(),
            action: "failed to inspect",
            cause,
        }),
    }
}

/// An absolute path. A `..` after a directory that doesn't exist yet is resolved
/// here: creating the path would create that directory first, then step out of it.
pub fn resolve_dir(dir: &Path) -> Result<PathBuf, Error> {
    let absolute = std::path::absolute(dir).map_err(|cause| Error::Io {
        path: dir.to_path_buf(),
        action: "failed to resolve",
        cause,
    })?;
    let mut resolved = PathBuf::new();
    let mut exists = true;
    for component in absolute.components() {
        match component {
            Component::ParentDir if !exists => {
                resolved.pop();
            }
            other => resolved.push(other.as_os_str()),
        }
        exists = present(&resolved)?;
    }
    Ok(resolved)
}

/// The closest directory at or above `path` that exists.
pub fn existing_ancestor(path: &Path) -> Result<&Path, Error> {
    for dir in path.ancestors() {
        if present(dir)? && dir.is_dir() {
            return Ok(dir);
        }
    }
    Err(Error::Io {
        path: path.to_path_buf(),
        action: "failed to find an existing directory above",
        cause: io::Error::from(ErrorKind::NotFound),
    })
}

/// Refuses a target that exists, a dangling symlink included.
pub fn ensure_target_free(dir: &Path) -> Result<(), Error> {
    let target_dir = resolve_dir(dir)?;
    if present(&target_dir)? {
        return Err(Error::AlreadyExists(target_dir));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_is_not_one_plain_directory_name_is_refused() {
        for name in [
            "", "  ", " lead", "trail ", "a\nb", "tab\t", ".", "..", "a/b", "trail/", "-flag",
        ] {
            assert!(
                matches!(
                    validate_project_name(name),
                    Err(Error::InvalidProjectName { .. })
                ),
                "{name:?}"
            );
        }
    }

    #[test]
    fn the_closest_existing_directory_is_found_and_a_path_through_a_file_is_an_error() {
        let temp_dir = tempfile::tempdir().unwrap();
        let file = temp_dir.path().join("file");
        fs::write(&file, "").unwrap();

        let below_missing = temp_dir.path().join("missing/deeper");
        let below_file = file.join("below");

        assert_eq!(existing_ancestor(&below_missing).unwrap(), temp_dir.path());
        let err = existing_ancestor(&below_file).unwrap_err();
        assert!(matches!(err, Error::Io { .. }), "{err:?}");
    }
}
