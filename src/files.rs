//! Reading and writing files, with the path named in every error.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::error::Error;

/// Writes `text` to `path`, replacing what is there.
pub fn write(path: &Path, text: &str) -> Result<(), Error> {
    fs::write(path, text).map_err(|cause| Error::Io {
        path: path.to_path_buf(),
        action: "failed to write",
        cause,
    })
}

/// Creates `dir` and its missing parents, if it is not there yet.
pub fn create_dir(dir: &Path) -> Result<(), Error> {
    fs::create_dir_all(dir).map_err(|cause| Error::Io {
        path: dir.to_path_buf(),
        action: "failed to create directory",
        cause,
    })
}

/// Writes `text` to `relative` inside `dir`, creating the directories on the
/// way.
pub fn write_in(dir: &Path, relative: &Path, text: &str) -> Result<(), Error> {
    let path = dir.join(relative);
    if let Some(parent) = path.parent() {
        create_dir(parent)?;
    }
    write(&path, text)
}

/// The text of the file at `path`, or `None` if there is none.
pub fn read_if_exists(path: &Path) -> Result<Option<String>, Error> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(cause) if cause.kind() == ErrorKind::NotFound => Ok(None),
        Err(cause) => Err(Error::Io {
            path: path.to_path_buf(),
            action: "failed to read",
            cause,
        }),
    }
}
