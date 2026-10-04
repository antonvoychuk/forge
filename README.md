# forge

Forge a working repository in one command: base files, a language scaffold and agent instructions

## Install

Needs a Unix system, [Rust](https://rustup.rs/) and git 2.28 or newer.

```sh
cargo install --git https://github.com/antonvoychuk/forge --locked
```

## Usage

```sh
forge new                            # prompts for everything
forge new my-project                 # prompts for the rest
forge new my-project -y              # no prompts, every default
forge new my-project --language rust
forge new my-project --dir ../elsewhere --no-changelog
forge doctor                         # which of the programs forge needs are there
forge rules                          # your instructions for coding agents
forge rules -y                       # no prompts, the installed rules
```

Without a name or a flag that settles a choice, forge prompts for it and shows a
summary to confirm. For the directory, it starts from `./NAME` and can be
edited. `-y` accepts every default and never prompts.

It creates a `README.md`, a `LICENSE`, a `CHANGELOG.md` and a `.gitignore` in a
target that must not already exist, then starts a git repository on `main` and
commits the files as `chore: add base files`. `--no-commit` skips the commit and
`--no-git` skips git. `--remote URL` adds that URL as the remote `origin` (an
interactive run asks for one when it is not given) and asks whether to push the
commits; `--push` and `--no-push` answer, and `-y` leaves them unpushed. git may
not ask for a password during the push, so an HTTPS remote needs a credential
helper. A push with no commit to send is skipped with a warning. When there is
more than one part to commit, forge asks whether to commit each part on its own
or everything at once; `--split` and `--single-commit` answer, and `-y` commits
each part. A commit's message also gets a body naming what it adds, unless
`--no-commit-body` says otherwise.

`--dir` chooses the directory to create instead of `./NAME`, `--description`
adds a line about the project to the README, `--license` names the license,
`--holder` names the LICENSE holder (or else git's `user.name` when git has
one), and `--no-readme`, `--no-license`, `--no-changelog` and `--no-gitignore`
leave a file out. The LICENSE has the current year, in UTC.

`-v` says what each part wrote and committed, `-q` prints errors only and
`--dry-run` says what would be created, with the commits, without writing
anything. A push says "Pushing to origin..." first, since it can take a while.

Git can use a different identity for a directory. When the commits would carry
another name than the LICENSE holder, forge warns.

`--language rust` adds a Rust project on top, as a second commit
(`chore: add rust scaffold`): a manifest with a lint policy, the LICENSE,
description and repository named in it, a lockfile, toolchain and clippy
settings, a Building section in the README and a CI workflow. `--no-ci` skips
the workflow. cargo runs with the `stable` toolchain selected, so rustup needs
no default one. `--no-language` scaffolds none, without asking.

The instructions for coding agents go into `AGENTS.md`, as a third commit
(`chore: add agent instructions`), with a `CLAUDE.md` that imports it. They
state what is particular to the project: its commands and checks, the language's
conventions, the commit format and how to release. `--without <module>` leaves a
module out (`language`, `git` or `versioning`), and `--no-agents` skips both
files.

Your own general instructions for coding agents go into the user-level files
with `forge rules`: `~/.claude/CLAUDE.md`, which Claude Code reads in every
project (and opencode when it has none of its own), and
`~/.config/opencode/AGENTS.md`. forge manages one marked block in each and keeps
the rest of the file. `forge rules` offers a checklist of the rules, starting
from the ones already installed (the default ones at first), `-y` writes those
again, `--print` shows the instructions, `--remove` takes them out, `--without
<rule>` leaves a rule out and `--with <rule>` adds one. Each rule is a default
one, written unless left out, or an opt-in one, written only when added; the
checklist marks which, and `forge rules --help` lists them in two groups.

## Building

```sh
git clone https://github.com/antonvoychuk/forge
cd forge
cargo run # build and run
cargo test --workspace # run the test suite
cargo clippy --workspace --all-targets -- -D warnings # lint
cargo fmt --all -- --check # check formatting
```

## License

MIT. See [LICENSE](LICENSE).
