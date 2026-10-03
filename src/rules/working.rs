//! How the agent approaches a piece of work.

use super::{Rule, bullets};

pub static SCOPE: Rule = Rule {
    id: "scope",
    title: "Scope",
    about: "the smallest change that does what was asked",
    blocks: || {
        vec![bullets(&[
            "Make the smallest change that does what was asked. Leave out extra features, options, refactors, boilerplate and abstractions with a single implementation, and mention anything else you notice instead of fixing it.",
            "Before writing code, take the first step that holds: it need not exist; the codebase already has it; the standard library or platform provides it; an already-declared dependency provides it; only then write the minimum new code.",
            "Prefer deleting to adding, boring to clever, fewer files to more. When two options are the same size, choose the one that is correct on edge cases (empty, huge, unicode, concurrent).",
            "Question a complex request: does the user need X, or does Y already cover it?",
        ])]
    },
};
