//! The facts the agent instructions are written from.

use crate::language::Language;

/// What the instructions are written from.
#[derive(Clone, Copy)]
pub struct Facts<'a> {
    pub name: &'a str,
    pub language: Option<&'a Language>,
    /// Whether the project has a CI workflow that runs the same checks.
    pub ci: bool,
}
