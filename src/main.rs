//! The forge binary.

mod agent;
mod base;
mod cli;
mod error;
mod files;
mod generate;
mod git;
mod interactive;
mod language;
mod render;
mod requirements;
mod rules;
mod system;
mod target;
mod text;

use std::process::ExitCode;

use cli::Stop;

fn main() -> ExitCode {
    match cli::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(Stop::Cancelled) => {
            eprintln!("Cancelled.");
            ExitCode::from(130)
        }
        Err(Stop::Failed(message)) => {
            eprintln!("forge: {message}");
            ExitCode::FAILURE
        }
    }
}
