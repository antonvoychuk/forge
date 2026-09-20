//! The errors forge reports, each naming what it is about.

use std::fmt;
use std::io;
use std::path::PathBuf;
use std::process::ExitStatus;

/// What went wrong while building a project. Every variant names its subject.
#[derive(Debug)]
pub enum Error {
    InvalidProjectName {
        name: String,
        reason: &'static str,
    },
    AlreadyExists(PathBuf),
    /// A template uses a variable nothing sets.
    UnsetVariable {
        path: PathBuf,
        name: String,
    },
    Io {
        path: PathBuf,
        action: &'static str,
        cause: io::Error,
    },
    /// Generation failed after the target directory was created; the directory
    /// is left as it was.
    Incomplete {
        path: PathBuf,
        cause: Box<Error>,
    },
}

/// How an external command failed.
#[derive(Debug)]
pub enum Failure {
    /// The program could not be started.
    NotStarted(io::Error),
    /// It ran and failed; `said` is what it wrote to stderr.
    Exited { status: ExitStatus, said: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidProjectName { name, reason } => {
                write!(f, "invalid project name {name:?}: {reason}")
            }
            Error::AlreadyExists(path) => {
                write!(
                    f,
                    "{}: already exists, refusing to overwrite",
                    path.display()
                )
            }
            Error::UnsetVariable { path, name } => write!(
                f,
                "{}: the template uses {{{{{name}}}}}, which nothing sets",
                path.display()
            ),
            Error::Io {
                path,
                action,
                cause,
            } => write!(f, "{}: {action} ({})", path.display(), plain(cause)),
            Error::Incomplete { path, cause } => write!(
                f,
                "{cause}; the incomplete project was left at {}",
                path.display()
            ),
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::NotStarted(cause) => {
                write!(f, "failed to start ({}); is it installed?", plain(cause))
            }
            Failure::Exited { status, said } if said.is_empty() => write!(f, "failed ({status})"),
            Failure::Exited { status, said } => write!(f, "failed ({status}): {said}"),
        }
    }
}

impl std::error::Error for Error {}

/// An I/O error's message without the operating system's `(os error N)` code.
pub fn plain(error: &io::Error) -> String {
    let text = error.to_string();
    match text.rsplit_once(" (os error ") {
        Some((message, _)) => message.to_string(),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_os_error_code_is_left_out_of_a_message() {
        let denied = io::Error::from_raw_os_error(13);
        let custom = io::Error::other("something went wrong");

        assert_eq!(plain(&denied), "Permission denied");
        assert_eq!(plain(&custom), "something went wrong");
    }
}
