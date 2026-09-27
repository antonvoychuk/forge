//! Reading and writing files, with the path named in every error.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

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

/// The text of the file at `path`, which has to exist.
pub fn read(path: &Path) -> Result<String, Error> {
    read_if_exists(path)?.ok_or_else(|| Error::Io {
        path: path.to_path_buf(),
        action: "failed to read",
        cause: io::Error::from(ErrorKind::NotFound),
    })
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

/// The contents of every file under `dir`, by path relative to it, without the
/// `.git` directory.
// shortcut: it reads every file, which is fine for a project that has just
// been generated and has nothing large in it.
pub fn snapshot(dir: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>, Error> {
    let mut files = BTreeMap::new();
    collect(dir, Path::new(""), &mut files)?;
    Ok(files)
}

fn collect(
    root: &Path,
    relative: &Path,
    files: &mut BTreeMap<PathBuf, Vec<u8>>,
) -> Result<(), Error> {
    let dir = root.join(relative);
    let io = |path: &Path, action, cause| Error::Io {
        path: path.to_path_buf(),
        action,
        cause,
    };
    for entry in fs::read_dir(&dir).map_err(|cause| io(&dir, "failed to list", cause))? {
        let entry = entry.map_err(|cause| io(&dir, "failed to list", cause))?;
        let path = relative.join(entry.file_name());
        let full = root.join(&path);
        let kind = entry
            .file_type()
            .map_err(|cause| io(&full, "failed to inspect", cause))?;
        if kind.is_dir() {
            if entry.file_name() != ".git" {
                collect(root, &path, files)?;
            }
        } else {
            let contents = fs::read(&full).map_err(|cause| io(&full, "failed to read", cause))?;
            files.insert(path, contents);
        }
    }
    Ok(())
}
