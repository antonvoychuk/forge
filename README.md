# forge

Forge a working repository in one command: base files, a language scaffold and agent instructions

## Install

Needs [Rust](https://rustup.rs/).

```sh
cargo install --git https://github.com/antonvoychuk/forge --locked
```

## Usage

```sh
forge new my-project
forge new my-project --dir ../elsewhere --no-changelog
```

It creates a `README.md`, a `LICENSE`, a `CHANGELOG.md` and a `.gitignore` in a
target that must not already exist.

`--dir` chooses the directory to create instead of `./NAME`, `--description`
adds a line about the project to the README, `--license` names the license,
`--holder` names the LICENSE holder (or else git's `user.name` when git has
one), and `--no-readme`, `--no-license`, `--no-changelog` and `--no-gitignore`
leave a file out. The LICENSE has the current year, in UTC.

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
