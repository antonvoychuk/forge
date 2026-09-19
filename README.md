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
forge new my-project --dir ../elsewhere
```

It creates the directory `./my-project`, or the one `--dir` names, and refuses
one that already exists.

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
