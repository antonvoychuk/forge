//! What forge asks of the system: git's identity, the date, and running programs.

use std::ffi::OsStr;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::{Error, Failure};

/// git's `user.name`, or `None` when it is unset, blank, or git isn't
/// installed: the LICENSE holder falls back to it, but doesn't need it.
pub fn git_user_name() -> Result<Option<String>, String> {
    let command = "git config user.name";
    let output = match Command::new("git")
        .args(["config", "--get", "user.name"])
        // A repository that doesn't exist, so the current directory's own
        // repository can't answer.
        .env(
            "GIT_DIR",
            std::env::temp_dir().join(format!("forge-identity-{}", std::process::id())),
        )
        .output()
    {
        Ok(output) => output,
        Err(cause) if cause.kind() == ErrorKind::NotFound => return Ok(None),
        Err(cause) => return Err(failed_to_start(command, cause)),
    };
    match output.status.code() {
        Some(0) => {
            let text = String::from_utf8(output.stdout)
                .map_err(|_| format!("{command}: the name is not valid UTF-8"))?;
            let name = text.trim().to_string();
            // The name goes into the LICENSE, so it must be plain text.
            if name.chars().any(char::is_control) {
                return Err(format!(
                    "{command}: the name contains a control character; set a plain one"
                ));
            }
            Ok((!name.is_empty()).then_some(name))
        }
        // Exit 1: the key isn't set.
        Some(1) => Ok(None),
        _ => Err(failure(command, &output)),
    }
}

/// The current year, in UTC: the standard library knows no time zone, so around
/// midnight on New Year's Eve this can differ from the local year.
pub fn current_year() -> Result<String, String> {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "the system clock is set before 1970".to_string())?
        .as_secs();
    let year = year_of(seconds);
    // The year goes into the LICENSE, so a clock that is plainly wrong is refused.
    if year > 9999 {
        return Err(format!("the system clock reads the year {year}"));
    }
    Ok(year.to_string())
}

/// The calendar year, in UTC, of `seconds` since 1970-01-01: the year part of
/// Howard Hinnant's public-domain `civil_from_days`.
fn year_of(seconds: u64) -> u64 {
    // Counts days from 0000-03-01, so the leap day ends the year.
    let days = seconds / 86_400 + 719_468;
    let era = days / 146_097;
    let day_of_era = days % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // January and February belong to the year that began in March before them.
    let is_january_or_february = (5 * day_of_year + 2) / 153 >= 10;
    era * 400 + year_of_era + u64::from(is_january_or_february)
}

fn failed_to_start(command: &str, cause: io::Error) -> String {
    format!("{command}: {}", Failure::NotStarted(cause))
}

fn failure(command: &str, output: &Output) -> String {
    format!("{command}: {}", exited(output))
}

fn exited(output: &Output) -> Failure {
    Failure::Exited {
        status: output.status,
        said: String::from_utf8_lossy(&output.stderr).trim().to_string(),
    }
}

/// Runs `program` with `args` in `dir` and returns its output. A failure
/// names the command and what it printed.
pub fn capture<S: AsRef<OsStr>>(dir: &Path, program: &str, args: &[S]) -> Result<Vec<u8>, Error> {
    capture_with(dir, program, args, &[], &[])
}

/// Like `capture`, with the variables in `set` added to the environment and
/// those in `unset` removed from it.
pub fn capture_with<S: AsRef<OsStr>>(
    dir: &Path,
    program: &str,
    args: &[S],
    set: &[(&str, &str)],
    unset: &[String],
) -> Result<Vec<u8>, Error> {
    let command = std::iter::once(program.into())
        .chain(args.first().map(|arg| arg.as_ref().to_string_lossy()))
        .collect::<Vec<_>>()
        .join(" ");
    let mut process = Command::new(program);
    process
        .args(args)
        .envs(set.iter().copied())
        .current_dir(dir);
    for name in unset {
        process.env_remove(name);
    }
    let output = process.output().map_err(|cause| Error::Command {
        command: command.clone(),
        failure: Failure::NotStarted(cause),
    })?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(Error::Command {
            command,
            failure: exited(&output),
        })
    }
}

/// Like `capture`, for a command whose output isn't wanted, run with the
/// variables in `set` added to the environment.
pub fn run<S: AsRef<OsStr>>(
    dir: &Path,
    program: &str,
    args: &[S],
    set: &[(&str, &str)],
) -> Result<(), Error> {
    capture_with(dir, program, args, set, &[]).map(|_| ())
}

/// A scratch directory in the system's temporary directory, removed when it is
/// dropped.
pub struct Scratch(PathBuf);

impl Scratch {
    pub fn create() -> Result<Scratch, Error> {
        let parent = std::env::temp_dir();
        let mut path = parent.clone();
        for attempt in 0..100 {
            path = parent.join(format!("forge-scratch-{}-{attempt}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Scratch(path)),
                Err(cause) if cause.kind() == ErrorKind::AlreadyExists => {}
                Err(cause) => {
                    return Err(Error::Io {
                        path,
                        action: "failed to create directory",
                        cause,
                    });
                }
            }
        }
        Err(Error::Io {
            path,
            action: "failed to create a scratch directory",
            cause: io::Error::from(ErrorKind::AlreadyExists),
        })
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // Best effort: a leftover scratch directory is harmless, and there is
        // no one to report it to while unwinding or returning an error.
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::year_of;

    #[test]
    fn the_year_turns_at_midnight_utc() {
        assert_eq!(year_of(0), 1970);
        assert_eq!(year_of(86_399), 1970);
        assert_eq!(year_of(1_735_689_599), 2024);
        assert_eq!(year_of(1_735_689_600), 2025);
    }

    #[test]
    fn each_day_from_1970_to_2500_falls_in_the_year_a_plain_count_gives() {
        let is_leap = |year: u64| {
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
        };
        let mut first_day = 0;
        for year in 1970..2500 {
            let days = if is_leap(year) { 366 } else { 365 };
            for day in first_day..first_day + days {
                assert_eq!(year_of(day * 86_400), year, "start of day {day}");
                assert_eq!(year_of(day * 86_400 + 86_399), year, "end of day {day}");
            }
            first_day += days;
        }
    }
}
