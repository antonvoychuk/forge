# forge

Instructions for coding agents working in this repository. Read all of them
before starting, and follow them over your own defaults.

## Project

Language: Rust (cargo). Run the project with `cargo run`.

These checks must pass before a change is done. CI runs the same ones:

```sh
cargo test --workspace # run the test suite
cargo clippy --workspace --all-targets -- -D warnings # lint
cargo fmt --all -- --check # check formatting
```

## Language conventions

- Use `PathBuf` and `&Path` for paths, never `String`.
- Put a module `foo` in `foo.rs` with a `foo/` directory beside it, not in
  `foo/mod.rs`.
- Use no `unwrap()` or `expect()` in shipped code; the `Cargo.toml` lints warn
  about both. Tests are exempt (`clippy.toml`).
- Put unit tests in a `#[cfg(test)] mod tests` at the bottom of the file they
  test, and integration tests in `tests/`.
- `cargo tree -d` finds duplicate versions, and `cargo audit` checks advisories.

## Git

- Use Conventional Commits (`feat`, `fix`, `refactor`, `chore`, `docs`, `test`,
  `perf`, `style`), with one logical change per commit.
- Write the subject in the imperative mood, at most 72 characters, without a
  trailing period. Add a body when the reason is not clear from the subject,
  wrapped at 72 columns, saying why rather than what.

## Versioning

- Record every user-visible change in `CHANGELOG.md` under `## [Unreleased]`,
  creating it if missing, as Added, Changed, Deprecated, Removed, Fixed or
  Security. A feature reworked before its release is just Added.
- Release only when the user asks. Read the current version instead of assuming
  it, offer the versions (patch, minor, major, in plain major.minor.patch) and
  ask which. Then, with approval for each commit and push:
  1. Rename `[Unreleased]` to `## [x.y.z] - YYYY-MM-DD` and add an empty
     `[Unreleased]` above it.
  2. Bump the version in `Cargo.toml` and build once so `Cargo.lock` follows.
  3. Commit, tag `vx.y.z` and push.
- Before 1.0.0, a minor bump carries breaking changes and a patch bump carries
  everything else.
