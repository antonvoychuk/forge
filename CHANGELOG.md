# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-10-04

### Added

- Interactive runs ask whether to commit each part on its own or everything at
  once, `--split` and `--single-commit` answer that, and the message of a commit
  names the parts it holds.
- `forge rules` writes your general instructions for coding agents into
  `~/.claude/CLAUDE.md` and `~/.config/opencode/AGENTS.md` (or the directories
  `CLAUDE_CONFIG_DIR` and `XDG_CONFIG_HOME` name) as a block between forge
  markers, and keeps the rest of each file. Interactive runs offer a checklist
  of the rules, starting from the ones already installed (the default ones at
  first), `-y` writes those again, `--print` shows the instructions, `--remove`
  takes them out, and `--with` and `--without` choose the rules. The checklist
  and `--help` mark which rules are default and which are opt-in.
- `--no-commit-body` leaves a commit's message to just its subject, without
  naming what it adds.

## [0.0.4] - 2026-10-01

### Added

- `forge doctor` lists the programs forge needs, with the versions found, and
  fails when one is missing or too old.
- `AGENTS.md` holds instructions for coding agents, written as a third commit
  (`chore: add agent instructions`) with a `CLAUDE.md` that imports it: the
  project's commands and checks, the language's conventions, the commit format
  and how to release, each only when the project has what it needs, and a
  `.gitignore` entry for the local agent settings. Interactive runs offer a
  checklist of the modules, `--without <module>` leaves one out and
  `--no-agents` skips both files.

## [0.0.3] - 2026-09-28

### Added

- `--language rust` adds a Rust project as a second commit
  (`chore: add rust scaffold`): `Cargo.toml` with a lint policy and, when there
  are any, the LICENSE, description and repository, `Cargo.lock`,
  `rust-toolchain.toml`, `clippy.toml`, a Building section in the README, the
  build output in `.gitignore` (`--no-gitignore` does not skip it) and a GitHub
  Actions workflow that runs the same checks. `--no-ci` skips the workflow and
  `--no-language` skips the language. It is made with `cargo init`, run with the
  `stable` toolchain selected so rustup needs no default one, and forge checks
  before anything is written that cargo runs, accepts the name and would not add
  the project to a workspace.

## [0.0.2] - 2026-09-26

### Added

- Once the files are written, forge starts a git repository on `main` and
  commits them as `chore: add base files`. `--no-commit` skips the commit and
  `--no-git` skips git. `--remote` adds the remote `origin` and asks whether to
  push the commits; `--push` and `--no-push` answer, and `-y` leaves them
  unpushed. A `--remote` path relative to where forge was run is made absolute,
  a push with no commit to send is skipped with a warning, and a user name or
  password in the URL is left out of what forge prints.
- A warning when the LICENSE holder is git's name but the new repository commits
  under another, which a different git identity for the directory causes.
- Interactive mode: `forge new` prompts for whatever the arguments leave open,
  then shows a summary to confirm; the directory question starts from `./NAME`
  and can be edited. `-y` accepts every default and never prompts. Ctrl+C
  during a prompt leaves the terminal cursor visible and exits with status 130.
- Before starting a repository, forge checks that git is 2.28 or newer.
- `-v` says what each part wrote and committed and whether the commits were
  pushed, and `-q` prints errors only. A push says "Pushing to origin..." first,
  since it can take a while.
- `--dry-run` makes the project in a scratch directory, says what each part
  wrote and committed, and removes it, so nothing is written or pushed.

## [0.0.1] - 2026-09-20

### Added

- `--help` and `--version`.
- `forge new NAME` creates a project directory with a `README.md`, a
  `LICENSE`, a `CHANGELOG.md` and a `.gitignore`, refusing one that already
  exists. Without a LICENSE, the README has no License section.
- `--dir` chooses the directory, `--description` adds a line about the project
  to the README and `--license` the license; `--holder` names the LICENSE
  holder, or else git's `user.name` when git has one. `--no-readme`,
  `--no-license`, `--no-changelog` and `--no-gitignore` leave a file out.
