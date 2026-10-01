//! The data of the Rust scaffold.

use super::{Change, Edit, Enclosing, Language, Program, Task};
use crate::requirements::Requirement;

/// Makes cargo use the stable toolchain, which the project's own
/// `rust-toolchain.toml` selects once it exists, even where rustup has no
/// default.
const TOOLCHAIN: &[(&str, &str)] = &[("RUSTUP_TOOLCHAIN", "stable")];

/// Rust, scaffolded with `cargo init`.
pub static RUST: Language = Language {
    id: "rust",
    name: "Rust",
    what: "Cargo project",
    requires: &[Requirement {
        program: "cargo",
        min: None,
        needed_for: "to create the Rust project",
        skip: "--no-language",
        env: TOOLCHAIN,
    }],
    enclosing: Some(Enclosing {
        file: "Cargo.toml",
        marker: "[workspace]",
        what: "a cargo workspace",
    }),
    init: Program {
        program: "cargo",
        args: &["init", "--bin", "--vcs", "none", "--name", "{{NAME}}"],
        env: TOOLCHAIN,
    },
    edits: &[
        Edit {
            file: "Cargo.toml",
            change: Change::Replace {
                find: "version = \"0.1.0\"",
                with: "version = \"0.0.0\"",
            },
        },
        Edit {
            file: "Cargo.toml",
            change: Change::Replace {
                find: "\n\n[dependencies]",
                with: "\n{{DESCRIPTION}}{{LICENSE}}{{REPOSITORY}}\n[dependencies]",
            },
        },
        Edit {
            file: "src/main.rs",
            change: Change::Prepend("//! The {{NAME}} binary.\n\n"),
        },
    ],
    finish: Some(Program {
        program: "cargo",
        args: &["generate-lockfile"],
        env: TOOLCHAIN,
    }),
    files: &[
        (
            "clippy.toml",
            include_str!("../../templates/rust/clippy.toml"),
        ),
        (
            "rust-toolchain.toml",
            include_str!("../../templates/rust/rust-toolchain.toml"),
        ),
    ],
    additions: &[
        (
            "Cargo.toml",
            include_str!("../../templates/rust/lints.toml"),
        ),
        (".gitignore", include_str!("../../templates/rust/gitignore")),
    ],
    tasks: &[
        Task {
            command: "cargo run",
            description: "build and run",
            ci: false,
        },
        Task {
            command: "cargo test --workspace",
            description: "run the test suite",
            ci: true,
        },
        Task {
            command: "cargo clippy --workspace --all-targets -- -D warnings",
            description: "lint",
            ci: true,
        },
        Task {
            command: "cargo fmt --all -- --check",
            description: "check formatting",
            ci: true,
        },
    ],
    ci_setup: &["rustup toolchain install", "cargo fetch --locked"],
    notes: &[
        "Use `PathBuf` and `&Path` for paths, never `String`.",
        "Put a module `foo` in `foo.rs` with a `foo/` directory beside it, not in `foo/mod.rs`.",
        "Use no `unwrap()` or `expect()` in shipped code; the `Cargo.toml` lints warn about both. Tests are exempt (`clippy.toml`).",
        "Put unit tests in a `#[cfg(test)] mod tests` at the bottom of the file they test, and integration tests in `tests/`.",
        "`cargo tree -d` finds duplicate versions, and `cargo audit` checks advisories.",
    ],
    release_step: "Bump the version in `Cargo.toml` and build once so `Cargo.lock` follows.",
};
