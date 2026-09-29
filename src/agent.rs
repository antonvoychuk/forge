//! The agent instructions: an AGENTS.md put together by code, and a CLAUDE.md
//! that imports it.

mod module;

use std::path::Path;

use crate::error::Error;
use crate::generate::Step;
use crate::render;
use crate::text;

pub use module::Facts;

const AGENTS: &str = "AGENTS.md";
const CLAUDE: &str = "CLAUDE.md";
const IMPORT: &str = "@AGENTS.md\n";
const WIDTH: usize = 80;
const HEADER: &str = "Instructions for coding agents working in this repository. Read all of them before starting, and follow them over your own defaults.";
const NO_LANGUAGE: &str = "No language is set up yet, so there are no commands to run. List the project's build, test and lint commands here once there are some.";
const GITIGNORE: &str = include_str!("../templates/agent/gitignore");

/// The instructions for coding agents that a project gets: an AGENTS.md, and
/// a CLAUDE.md that imports it for Claude Code.
pub struct Agents<'a> {
    pub facts: Facts<'a>,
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
        format!(
            "# {}\n\n{}\n## Project\n\n{}",
            self.facts.name,
            wrap(HEADER, "", ""),
            self.project()
        )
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

/// `text` wrapped at 80 columns, its first line starting with `first` and the
/// others with `rest`, ending in a newline.
fn wrap(text: &str, first: &str, rest: &str) -> String {
    text::wrap(text, first, rest, WIDTH)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language;

    fn every_variant() -> Vec<Agents<'static>> {
        let mut languages: Vec<Option<&'static language::Language>> = vec![None];
        languages.extend(language::all().iter().copied().map(Some));
        let mut variants = Vec::new();
        for language in languages {
            for ci in [false, true] {
                variants.push(Agents {
                    facts: Facts {
                        name: "demo",
                        language,
                        ci,
                    },
                });
            }
        }
        variants
    }

    #[test]
    fn a_document_is_tidy_in_every_variant() {
        for agents in every_variant() {
            let text = agents.document();

            assert!(text.starts_with("# demo\n\n"), "{text}");
            assert!(text.ends_with('\n') && !text.ends_with("\n\n"), "{text}");
            assert!(!text.contains("\n\n\n"), "{text}");
            for line in text.lines().filter(|line| !line.starts_with("cargo ")) {
                assert!(line.chars().count() <= WIDTH, "{line}");
            }
        }
    }
}
