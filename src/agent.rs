//! The agent instructions: an AGENTS.md put together by code from a header, the
//! modules chosen and the facts about the project.

mod module;
mod project;

use std::path::Path;

use crate::error::Error;
use crate::generate::Step;
use crate::render;
use crate::text;
use module::Bullet;

pub use module::{Block, Facts, Module, bullets};

const AGENTS: &str = "AGENTS.md";
const CLAUDE: &str = "CLAUDE.md";
const IMPORT: &str = "@AGENTS.md\n";
const WIDTH: usize = 80;
const HEADER: &str = "Instructions for coding agents working in this repository. Read all of them before starting, and follow them over your own defaults.";
const NO_LANGUAGE: &str = "No language is set up yet, so there are no commands to run. List the project's build, test and lint commands here once there are some.";
const GITIGNORE: &str = include_str!("../templates/agent/gitignore");

/// Every module, in the order they are written.
pub static ALL: [&Module; 3] = [&project::LANGUAGE, &project::GIT, &project::VERSIONING];

/// The modules the project has what they need for.
pub fn available(facts: &Facts) -> Vec<&'static Module> {
    ALL.iter()
        .copied()
        .filter(|module| facts.allows(module.needs))
        .collect()
}

/// The `available` modules except those named in `without`.
pub fn select(available: &[&'static Module], without: &[String]) -> Vec<&'static Module> {
    available
        .iter()
        .copied()
        .filter(|module| !without.iter().any(|name| name == module.id))
        .collect()
}

/// The modules to write, and which of the available ones are left out.
pub struct Choice {
    pub modules: Vec<&'static Module>,
    /// Titles of the available modules that are left out.
    pub left_out: Vec<&'static str>,
}

/// What `modules` are, against the `available` ones.
pub fn choice(available: &[&'static Module], modules: Vec<&'static Module>) -> Choice {
    let left_out = available
        .iter()
        .filter(|module| !modules.iter().any(|other| other.id == module.id))
        .map(|module| module.title)
        .collect();
    Choice { modules, left_out }
}

/// The instructions for coding agents that a project gets: an AGENTS.md, and
/// a CLAUDE.md that imports it for Claude Code.
pub struct Agents<'a> {
    pub facts: Facts<'a>,
    /// The modules to write, in order.
    pub modules: &'a [&'static Module],
}

impl Step for Agents<'_> {
    fn name(&self) -> String {
        "agent instructions".to_string()
    }

    fn summary(&self) -> String {
        "Project-specific conventions, so a coding agent isn't left guessing them.".to_string()
    }

    fn write(&self, dir: &Path) -> Result<(), Error> {
        render::write(dir, Path::new(AGENTS), &self.document())?;
        render::write(dir, Path::new(CLAUDE), IMPORT)?;
        render::append(dir, Path::new(".gitignore"), GITIGNORE)
    }
}

impl Agents<'_> {
    fn document(&self) -> String {
        let mut text = format!(
            "# {}\n\n{}\n## Project\n\n{}",
            self.facts.name,
            wrap(HEADER, "", ""),
            self.project()
        );
        for module in self.modules {
            let blocks: Vec<Block> = (module.blocks)(&self.facts)
                .into_iter()
                .filter(|block| !block.is_empty())
                .collect();
            if blocks.is_empty() {
                continue;
            }
            text.push_str(&format!("\n## {}\n\n", module.title));
            text.push_str(&render_blocks(&blocks));
        }
        text
    }

    /// What the project is written in, and the commands to run it and check it.
    fn project(&self) -> String {
        let Some(language) = self.facts.language else {
            return wrap(NO_LANGUAGE, "", "");
        };
        let mut text = format!("Language: {} ({}).", language.name, language.init.program);
        if let Some(run) = language.tasks.iter().find(|task| !task.ci) {
            text.push_str(&format!(" Run the project with `{}`.", run.command));
        }
        text.push('\n');
        let checks: String = language
            .tasks
            .iter()
            .filter(|task| task.ci)
            .map(|task| format!("{} # {}\n", task.command, task.description))
            .collect();
        if !checks.is_empty() {
            let intro = if self.facts.ci {
                "These checks must pass before a change is done. CI runs the same ones:"
            } else {
                "These checks must pass before a change is done:"
            };
            text.push_str(&format!("\n{intro}\n\n```sh\n{checks}```\n"));
        }
        text
    }
}

/// The blocks as text, wrapped, each ending in a newline and separated by a
/// blank line.
pub fn render_blocks(blocks: &[Block]) -> String {
    let rendered: Vec<String> = blocks.iter().map(render).collect();
    rendered.join("\n")
}

fn render(block: &Block) -> String {
    match block {
        Block::Text(text) => wrap(text, "", ""),
        Block::Bullets(items) => items.iter().map(bullet).collect(),
        Block::Steps(steps) => steps
            .iter()
            .enumerate()
            .map(|(number, step)| wrap(step, &format!("{}. ", number + 1), "   "))
            .collect(),
    }
}

fn bullet(item: &Bullet) -> String {
    let mut text = wrap(&item.text, "- ", "  ");
    for (number, step) in item.steps.iter().enumerate() {
        text.push_str(&wrap(step, &format!("  {}. ", number + 1), "     "));
    }
    text
}

/// `text` wrapped at 80 columns, its first line starting with `first` and the
/// others with `rest`, ending in a newline.
pub fn wrap(text: &str, first: &str, rest: &str) -> String {
    text::wrap(text, first, rest, WIDTH)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language;

    fn facts(language: Option<&'static language::Language>) -> Facts<'static> {
        Facts {
            name: "demo",
            language,
            ci: true,
            git: true,
            changelog: true,
        }
    }

    fn document(facts: Facts, modules: &[&'static Module]) -> String {
        Agents { facts, modules }.document()
    }

    fn every_variant() -> Vec<Facts<'static>> {
        let mut variants = Vec::new();
        let mut languages: Vec<Option<&'static language::Language>> = vec![None];
        languages.extend(language::all().iter().copied().map(Some));
        for language in languages {
            for bits in 0u8..8 {
                variants.push(Facts {
                    name: "demo",
                    language,
                    ci: bits & 1 != 0,
                    git: bits & 2 != 0,
                    changelog: bits & 4 != 0,
                });
            }
        }
        variants
    }

    #[test]
    fn module_ids_are_unique_kebab_case_names_with_a_title_and_a_description() {
        for (at, module) in ALL.iter().enumerate() {
            assert!(
                module
                    .id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '-'),
                "{}",
                module.id
            );
            assert!(
                !module.title.is_empty() && !module.about.is_empty(),
                "{}",
                module.id
            );
            assert!(
                !ALL[..at].iter().any(|other| other.id == module.id),
                "{}",
                module.id
            );
        }
    }

    #[test]
    fn a_document_is_tidy_in_every_variant() {
        for facts in every_variant() {
            let text = document(facts, &available(&facts));

            assert!(text.starts_with("# demo\n\n"), "{text}");
            assert!(text.ends_with('\n') && !text.ends_with("\n\n"), "{text}");
            assert!(!text.contains("\n\n\n"), "{text}");
            for line in text.lines().filter(|line| !line.starts_with("cargo ")) {
                assert!(line.chars().count() <= WIDTH, "{line}");
            }
        }
    }

    #[test]
    fn modules_the_project_cannot_use_are_left_out() {
        let mut bare = facts(None);
        bare.git = false;

        let ids: Vec<&str> = available(&bare).iter().map(|module| module.id).collect();

        assert_eq!(ids, ["versioning"]);
        assert_eq!(available(&facts(language::find("rust"))).len(), ALL.len());
    }

    #[test]
    fn a_release_without_a_changelog_or_git_has_only_the_steps_that_apply() {
        let mut bare = facts(None);
        bare.git = false;
        bare.changelog = false;

        let text = document(bare, &available(&bare));

        let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(flat.contains("and ask which. Then: 1. Bump"), "{text}");
        assert!(
            text.contains("  1. Bump the version where the project records it.\n"),
            "{text}"
        );
        assert!(
            !text.contains("CHANGELOG") && !text.contains("Commit, tag"),
            "{text}"
        );
    }

    #[test]
    fn a_release_with_a_changelog_and_git_renames_the_heading_and_tags() {
        let full = facts(language::find("rust"));

        let text = document(full, &available(&full));

        assert!(text.contains("\n  1. Rename `[Unreleased]`"), "{text}");
        assert!(
            text.contains("\n  2. Bump the version in `Cargo.toml`"),
            "{text}"
        );
        assert!(text.contains("\n  3. Commit, tag"), "{text}");
    }

    #[test]
    fn a_choice_names_what_is_left_out() {
        let all = available(&facts(language::find("rust")));
        let modules = select(&all, &["git".to_string()]);

        let choice = choice(&all, modules);

        assert_eq!(choice.left_out, ["Git"]);
        assert_eq!(choice.modules.len(), all.len() - 1);
    }
}
