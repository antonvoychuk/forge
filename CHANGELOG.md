# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
