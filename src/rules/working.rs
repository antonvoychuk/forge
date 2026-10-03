//! How the agent approaches and finishes a piece of work.

use super::{Rule, bullets};
use crate::agent::Block;

pub static BEFORE_YOU_START: Rule = Rule {
    id: "before-you-start",
    title: "Before you start",
    about: "read the code, check the working tree, run the checks",
    default: true,
    blocks: || {
        vec![bullets(&[
            "Read the task and the code it touches, and trace the real flow, before changing anything. Reread a file before editing it if it may have changed.",
            "In a git repository, run `git status` and leave every change you did not make as it is, uncommitted work included.",
            "Run the project's checks first, to learn whether they pass before your change.",
            "Reuse the existing helper, pattern and convention, and match the surrounding style, naming and structure.",
        ])]
    },
};

pub static SCOPE: Rule = Rule {
    id: "scope",
    title: "Scope",
    about: "the smallest change that does what was asked",
    default: true,
    blocks: || {
        vec![bullets(&[
            "Make the smallest change that does what was asked. Leave out extra features, options, refactors, boilerplate and abstractions with a single implementation, and mention anything else you notice instead of fixing it.",
            "Before writing code, take the first step that holds: it need not exist; the codebase already has it; the standard library or platform provides it; an already-declared dependency provides it; only then write the minimum new code.",
            "Prefer deleting to adding, boring to clever, fewer files to more. When two options are the same size, choose the one that is correct on edge cases (empty, huge, unicode, concurrent).",
            "Question a complex request: does the user need X, or does Y already cover it?",
        ])]
    },
};

pub static ROOT_CAUSE: Rule = Rule {
    id: "root-cause",
    title: "Root cause",
    about: "fix causes, and finish renames everywhere",
    default: true,
    blocks: || {
        vec![bullets(&[
            "Fix the cause. Find every caller of what you change and fix the shared code once.",
            "Finish a removal or rename only when every reference is updated (imports, links, documentation, CI). Search the whole repository before and after, and confirm none is left.",
        ])]
    },
};

pub static NO_GUESSING: Rule = Rule {
    id: "no-guessing",
    title: "No guessing",
    about: "read docs before using an API; verify names and versions",
    default: true,
    blocks: || {
        vec![bullets(&[
            "Read the documentation, `--help` or the source before you use an API, flag, path or configuration key.",
            "Use the versions the project declares, and verify that a package exists and is the one you mean before you add it.",
            "Cite an issue, pull request, commit or version number only after verifying it.",
        ])]
    },
};

pub static CAREFUL_ACTIONS: Rule = Rule {
    id: "careful-actions",
    title: "Careful actions",
    about: "ask before anything hard to undo; plan multi-file work",
    default: true,
    blocks: || {
        vec![bullets(&[
            "Ask before anything hard to undo: deleting or overwriting files or data, migrations, force operations, changes to shared or production systems, and commands you do not fully understand. Prefer the reversible option: a copy, a dry run, a new file.",
            "For work across several files, propose a short plan (steps, files, risks), wait for a yes, then work in steps you can check one at a time.",
            "Ask before adding a dependency, or widening the task to get around a problem (a rewrite, a new tool).",
            "Regenerate generated files and lockfiles with their tool instead of editing them.",
        ])]
    },
};

pub static WHEN_STUCK: Rule = Rule {
    id: "when-stuck",
    title: "When stuck",
    about: "stop after two failures; never weaken a check",
    default: true,
    blocks: || {
        vec![bullets(&[
            "Read the whole error first. If the same thing fails twice, stop and tell the user what you tried, what happened and what you suspect.",
            "IMPORTANT: Make a check pass by fixing the cause. Do not special-case its input, skip, delete or ignore a test, suppress a warning or bypass hooks (`--no-verify`). If you cannot fix it, say so.",
        ])]
    },
};

pub static DEFINITION_OF_DONE: Rule = Rule {
    id: "definition-of-done",
    title: "Definition of done",
    about: "what must hold before a change counts as finished",
    default: true,
    blocks: || {
        vec![
            Block::Text("A change is done only when every item holds:".to_string()),
            Block::Steps(vec![
                "You ran it and read the output.".to_string(),
                "Tests cover it: new behavior has tests, and a bug fix carries the test that would have caught it, in the same change.".to_string(),
                "The checks pass, with no warning suppressed and no test skipped.".to_string(),
                "Documentation matches the new behavior (the README, comments, `--help` and the changelog, wherever the project has them), and a search finds no reference to anything renamed or removed.".to_string(),
                "The diff holds only what was asked: no unrelated changes, stubs, TODOs, commented-out or dead code, or debug output.".to_string(),
                "You read the diff as a strict reviewer: edge cases (empty, huge, unicode, concurrent, the failure path), leftovers, missing or weak tests. Fix what affects correctness or the request, and leave the rest.".to_string(),
            ]),
        ]
    },
};
