//! The modules that state what is particular to a project.

use super::module::{Block, Bullet, Module, Needs};

pub static LANGUAGE: Module = Module {
    id: "language",
    title: "Language conventions",
    about: "the language's own conventions",
    needs: Needs::Language,
    blocks: |facts| {
        let notes = facts
            .language
            .map(|language| language.notes.iter().copied().map(Bullet::from).collect())
            .unwrap_or_default();
        vec![Block::Bullets(notes)]
    },
};

pub static GIT: Module = Module {
    id: "git",
    title: "Git",
    about: "the commit format",
    needs: Needs::Git,
    blocks: |_| {
        vec![Block::Bullets(vec![
            Bullet::from(
                "Use Conventional Commits (`feat`, `fix`, `refactor`, `chore`, `docs`, `test`, `perf`, `style`), with one logical change per commit.",
            ),
            Bullet::from(
                "Write the subject in the imperative mood, at most 72 characters, without a trailing period. Add a body when the reason is not clear from the subject, wrapped at 72 columns, saying why rather than what.",
            ),
        ])]
    },
};

pub static VERSIONING: Module = Module {
    id: "versioning",
    title: "Versioning",
    about: "the changelog and how to release",
    needs: Needs::Nothing,
    blocks: |facts| {
        let bump = facts.language.map_or(
            "Bump the version where the project records it.",
            |language| language.release_step,
        );
        let mut items = Vec::new();
        if facts.changelog {
            items.push(Bullet::from("Record every user-visible change in `CHANGELOG.md` under `## [Unreleased]`, creating it if missing, as Added, Changed, Deprecated, Removed, Fixed or Security. A feature reworked before its release is just Added."));
        }
        let mut steps = Vec::new();
        if facts.changelog {
            steps.push("Rename `[Unreleased]` to `## [x.y.z] - YYYY-MM-DD` and add an empty `[Unreleased]` above it.".to_string());
        }
        steps.push(bump.to_string());
        let ask = "Release only when the user asks. Read the current version instead of assuming it, offer the versions (patch, minor, major, in plain major.minor.patch) and ask which.";
        let text = if facts.git {
            steps.push("Commit, tag `vx.y.z` and push.".to_string());
            format!("{ask} Then, with approval for each commit and push:")
        } else {
            format!("{ask} Then:")
        };
        items.push(Bullet { text, steps });
        items.push(Bullet::from("Before 1.0.0, a minor bump carries breaking changes and a patch bump carries everything else."));
        vec![Block::Bullets(items)]
    },
};
