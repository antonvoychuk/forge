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
    /// A program forge needs can't be used.
    Requirement {
        program: &'static str,
        needed_for: &'static str,
        skip: &'static str,
        unmet: Unmet,
    },
    /// An external command failed.
    Command {
        command: String,
        failure: Failure,
    },
    /// A template uses a variable nothing sets.
    UnsetVariable {
        path: PathBuf,
        name: String,
    },
    /// The target is inside a directory that would adopt the project.
    Enclosed {
        target: PathBuf,
        container: PathBuf,
        what: &'static str,
    },
    /// A file has one of forge's markers without the other.
    Unbalanced(PathBuf),
    Io {
        path: PathBuf,
        action: &'static str,
        cause: io::Error,
    },
    /// The project is complete, but its commits could not be pushed.
    Unpushed {
        path: PathBuf,
        cause: Box<Error>,
    },
    /// Generation failed after the target directory was created; the directory
    /// is left as it was.
    Incomplete {
        path: PathBuf,
        cause: Box<Error>,
    },
}

/// `cause` followed by `after`, on the same line when the cause is one line,
/// and on a line of its own when the cause is several, so that it is not read
/// as the end of what the cause printed.
fn then(cause: &Error, after: &str) -> String {
    let cause = cause.to_string();
    let separator = if cause.contains('\n') { "\n" } else { "; " };
    format!("{cause}{separator}{after}")
}

/// Why a required program can't be used.
#[derive(Debug)]
pub enum Unmet {
    Missing,
    /// It is installed but fails to run; holds what it said.
    Broken(String),
    /// It is older than the oldest version that will do, as (major, minor).
    TooOld {
        found: String,
        min: (u32, u32),
    },
}

/// How an external command failed.
#[derive(Debug)]
pub enum Failure {
    /// The program could not be started.
    NotStarted(io::Error),
    /// It ran and failed; `said` is what it wrote to stderr.
    Exited { status: ExitStatus, said: String },
    /// It ran, but produced something forge can't use; holds what is wrong.
    Unreadable(String),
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
            Error::Requirement {
                program,
                needed_for,
                skip,
                unmet,
            } => {
                let (problem, need) = match unmet {
                    Unmet::Missing => (format!("{program} not found"), "it".to_string()),
                    Unmet::Broken(said) => (
                        format!("{program} failed to run ({said})"),
                        "it".to_string(),
                    ),
                    Unmet::TooOld {
                        found,
                        min: (major, minor),
                    } => (
                        format!("{program} {found} is too old"),
                        format!("{major}.{minor} or newer"),
                    ),
                };
                write!(
                    f,
                    "{problem}; {need} is needed {needed_for} (pass {skip} to skip)"
                )
            }
            Error::Enclosed {
                target,
                container,
                what,
            } => write!(
                f,
                "{}: inside {what} ({}), which the project would join \
                 (choose another --dir, or pass --no-language)",
                target.display(),
                container.display()
            ),
            Error::Command { command, failure } => write!(f, "{command}: {failure}"),
            Error::UnsetVariable { path, name } => write!(
                f,
                "{}: the template uses {{{{{name}}}}}, which nothing sets",
                path.display()
            ),
            Error::Unbalanced(path) => write!(
                f,
                "{}: has a forge marker without its pair; fix or remove the marker, then run again",
                path.display()
            ),
            Error::Io {
                path,
                action,
                cause,
            } => write!(f, "{}: {action} ({})", path.display(), plain(cause)),
            Error::Unpushed { path, cause } => write!(
                f,
                "{}",
                then(
                    cause,
                    &format!(
                        "the project was created at {}, but its commits were not pushed (run \
                         `git push --set-upstream origin main` in it once the remote accepts them)",
                        path.display()
                    )
                )
            ),
            Error::Incomplete { path, cause } => write!(
                f,
                "{}",
                then(
                    cause,
                    &format!("the incomplete project was left at {}", path.display())
                )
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
            Failure::Unreadable(detail) => {
                write!(f, "produced something forge can't use ({detail})")
            }
        }
    }
}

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
