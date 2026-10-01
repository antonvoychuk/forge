//! Languages forge can scaffold on top of the base files.

mod rust;

use std::path::Path;

use crate::base::{License, Piece};
use crate::error::{Error, Failure};
use crate::files;
use crate::generate::Step;
use crate::render::{self, Vars};
use crate::requirements::Requirement;
use crate::system;
use crate::target;

/// A command users run in a project, and what it does.
pub struct Task {
    pub command: &'static str,
    pub description: &'static str,
    /// Whether the CI workflow runs it.
    pub ci: bool,
}

/// A program to run in the project. Its arguments can hold `{{NAME}}` variables.
pub struct Program {
    pub program: &'static str,
    pub args: &'static [&'static str],
    /// Variables the program runs with.
    pub env: &'static [(&'static str, &'static str)],
}

/// A change to a file that `Language::init` created. The text it adds can hold
/// `{{NAME}}` variables.
pub struct Edit {
    pub file: &'static str,
    pub change: Change,
}

/// How an `Edit` changes a file.
pub enum Change {
    Prepend(&'static str),
    /// Replaces the first `find`, which has to be there.
    Replace {
        find: &'static str,
        with: &'static str,
    },
}

/// A file that makes a directory adopt the projects created inside it.
pub struct Enclosing {
    pub file: &'static str,
    /// A line that marks the file as one that adopts projects.
    pub marker: &'static str,
    /// What the directory is, for the message.
    pub what: &'static str,
}

/// A language forge can scaffold, described by data.
pub struct Language {
    /// The `--language` value; also names the scaffold's commit.
    pub id: &'static str,
    /// How the interactive list shows it.
    pub name: &'static str,
    /// What the scaffold creates, for its commit message: "Cargo project".
    pub what: &'static str,
    /// What the scaffold needs installed, checked before anything is written.
    pub requires: &'static [Requirement],
    /// Where the scaffold refuses to go, since the project would be adopted.
    pub enclosing: Option<Enclosing>,
    /// The tool that creates the project's initial files; it runs first.
    pub init: Program,
    pub edits: &'static [Edit],
    /// Runs after the edits, to write files derived from them.
    pub finish: Option<Program>,
    /// More files, written last: their path, and a template that can hold
    /// `{{NAME}}` variables.
    pub files: &'static [(&'static str, &'static str)],
    /// Text added to the end of files that exist by then, including those the
    /// init tool made: their path, and a template that can hold `{{NAME}}`
    /// variables.
    pub additions: &'static [(&'static str, &'static str)],
    /// Commands for the README's Building section; those marked `ci` also run
    /// in the CI workflow.
    pub tasks: &'static [Task],
    /// Commands the CI workflow runs first, to set up the toolchain and the
    /// dependencies.
    pub ci_setup: &'static [&'static str],
    /// The language's own conventions, one bullet each, for the agent
    /// instructions.
    pub notes: &'static [&'static str],
    /// The step of a release that changes the version, in the agent
    /// instructions.
    pub release_step: &'static str,
}

static ALL: &[&Language] = &[&rust::RUST];

/// Every language forge can scaffold.
pub fn all() -> &'static [&'static Language] {
    ALL
}

/// The language with this `--language` id.
pub fn find(id: &str) -> Option<&'static Language> {
    ALL.iter().copied().find(|language| language.id == id)
}

const CI_WORKFLOW: &str = ".github/workflows/ci.yml";

/// A language's scaffold, written on top of the base files.
pub struct Scaffold<'a> {
    pub language: &'a Language,
    pub name: &'a str,
    /// The license of the LICENSE, for the manifest to name; `None` when the
    /// project has no LICENSE.
    pub license: Option<&'static License>,
    /// One line about the project, for the manifest.
    pub description: Option<&'a str>,
    /// Where the project's repository is, for the manifest.
    pub repository: Option<&'a str>,
    /// Whether to write the CI workflow.
    pub ci: bool,
}

impl Step for Scaffold<'_> {
    fn name(&self) -> String {
        format!("{} scaffold", self.language.id)
    }

    fn summary(&self) -> String {
        format!("A {} ready to build, lint and test.", self.language.what)
    }

    fn write(&self, dir: &Path) -> Result<(), Error> {
        self.run(dir, &self.language.init)?;
        for edit in self.language.edits {
            self.edit(dir, edit)?;
        }
        if let Some(finish) = &self.language.finish {
            self.run(dir, finish)?;
        }
        let vars = self.vars();
        for (path, template) in self.language.files {
            render::write_template(dir, Path::new(path), template, &vars)?;
        }
        for (path, template) in self.language.additions {
            render::append_template(dir, Path::new(path), template, &vars)?;
        }
        if self.ci {
            self.write_workflow(dir)?;
        }
        add_building_section(dir, self.language)
    }
}

impl Scaffold<'_> {
    /// Refuses, before anything is written, a target the language's tool would
    /// get wrong: inside a directory that would adopt the project, or with a
    /// name the tool rejects.
    pub fn check(&self, target_dir: &Path) -> Result<(), Error> {
        self.refuse_enclosed(target_dir)?;
        self.try_init()
    }

    fn refuse_enclosed(&self, target_dir: &Path) -> Result<(), Error> {
        let Some(enclosing) = &self.language.enclosing else {
            return Ok(());
        };
        for dir in target::existing_ancestor(target_dir)?.ancestors() {
            let file = dir.join(enclosing.file);
            let Some(text) = files::read_if_exists(&file)? else {
                continue;
            };
            // shortcut: a line scan, not a parse, so it misses a marker
            // written another way.
            if text.lines().any(|line| line.trim() == enclosing.marker) {
                return Err(Error::Enclosed {
                    target: target_dir.to_path_buf(),
                    container: file,
                    what: enclosing.what,
                });
            }
        }
        Ok(())
    }

    /// Runs the init tool in a scratch directory to see whether it accepts the
    /// name; the tool is the one that knows its own rules.
    fn try_init(&self) -> Result<(), Error> {
        let scratch = system::Scratch::create()?;
        self.run(scratch.path(), &self.language.init)
            .map_err(|error| match error {
                Error::Command {
                    command,
                    failure: Failure::Exited { status, said },
                } => Error::Command {
                    command,
                    failure: Failure::Exited {
                        status,
                        said: errors_only(&said),
                    },
                },
                other => other,
            })
    }

    /// The variables the scaffold's text can use: `{{NAME}}`, and the manifest
    /// lines `{{LICENSE}}`, `{{DESCRIPTION}}` and `{{REPOSITORY}}`, each a
    /// `key = "value"` line or nothing.
    fn vars(&self) -> Vars {
        let line = |key: &str, value: Option<&str>| match value {
            Some(value) => format!("{key} = {}\n", toml_string(value)),
            None => String::new(),
        };
        Vars::new()
            .set("NAME", self.name)
            .set(
                "LICENSE",
                line("license", self.license.map(|license| license.id)),
            )
            .set("DESCRIPTION", line("description", self.description))
            .set("REPOSITORY", line("repository", self.repository))
    }

    /// The workflow runs the setup commands and then the tasks marked `ci`.
    fn write_workflow(&self, dir: &Path) -> Result<(), Error> {
        let commands = self.language.ci_setup.iter().copied().chain(
            self.language
                .tasks
                .iter()
                .filter(|task| task.ci)
                .map(|task| task.command),
        );
        let steps: String = commands
            .map(|command| format!("      - run: {command}\n"))
            .collect();
        let vars = Vars::new().set("STEPS", steps);
        let template = include_str!("../templates/ci.yml");
        render::write_template(dir, Path::new(CI_WORKFLOW), template, &vars)
    }

    fn run(&self, dir: &Path, program: &Program) -> Result<(), Error> {
        let vars = self.vars();
        let args = program
            .args
            .iter()
            .map(|arg| render::substitute(Path::new(program.program), arg, &vars))
            .collect::<Result<Vec<String>, Error>>()?;
        system::run(dir, program.program, &args, program.env)
    }

    fn edit(&self, dir: &Path, edit: &Edit) -> Result<(), Error> {
        let path = dir.join(edit.file);
        let text = files::read(&path)?;
        let vars = self.vars();
        let fill = |added: &str| render::substitute(Path::new(edit.file), added, &vars);
        let edited = match &edit.change {
            Change::Prepend(added) => format!("{}{text}", fill(added)?),
            Change::Replace { find, with } => {
                if !text.contains(find) {
                    return Err(Error::Command {
                        command: format!("{} init", self.language.init.program),
                        failure: Failure::Unreadable(format!("{} has no {find:?}", edit.file)),
                    });
                }
                text.replacen(find, &fill(with)?, 1)
            }
        };
        files::write(&path, &edited)
    }
}

/// Puts a Building section before the License section of the README, or at its
/// end without one, if the project has a README.
fn add_building_section(dir: &Path, language: &Language) -> Result<(), Error> {
    let path = dir.join(Piece::Readme.file());
    let Some(readme) = files::read_if_exists(&path)? else {
        return Ok(());
    };
    let mut section = String::from("## Building\n\n```sh\n");
    for task in language.tasks {
        section.push_str(&format!("{} # {}\n", task.command, task.description));
    }
    section.push_str("```\n");
    let updated = match readme.find("## License") {
        Some(at) => format!("{}{section}\n{}", &readme[..at], &readme[at..]),
        None => format!("{readme}\n{section}"),
    };
    files::write(&path, &updated)
}

/// The lines of a tool's stderr that are errors, without its progress output.
fn errors_only(said: &str) -> String {
    let errors: Vec<&str> = said
        .lines()
        .filter(|line| line.starts_with("error"))
        .collect();
    if errors.is_empty() {
        said.to_string()
    } else {
        errors.join("\n")
    }
}

/// `text` as a TOML string.
fn toml_string(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    static UNEXPECTED: Language = Language {
        id: "unexpected",
        name: "Unexpected",
        what: "",
        requires: &[],
        enclosing: None,
        init: Program {
            program: "true",
            args: &[],
            env: &[],
        },
        edits: &[Edit {
            file: "manifest",
            change: Change::Replace {
                find: "version = 1",
                with: "version = 0",
            },
        }],
        finish: None,
        files: &[],
        additions: &[],
        tasks: &[],
        ci_setup: &[],
        notes: &[],
        release_step: "",
    };

    #[test]
    fn a_manifest_string_escapes_quotes_and_backslashes() {
        assert_eq!(toml_string(r#"a "b" \c"#), r#""a \"b\" \\c""#);
    }

    #[test]
    fn an_edit_that_finds_nothing_to_change_is_an_error_naming_the_file() {
        let temp_dir = tempfile::tempdir().unwrap();
        fs::write(temp_dir.path().join("manifest"), "version = 2\n").unwrap();
        let scaffold = Scaffold {
            language: &UNEXPECTED,
            name: "demo",
            license: None,
            description: None,
            repository: None,
            ci: false,
        };

        let error = scaffold.write(temp_dir.path()).unwrap_err();

        let said = error.to_string();
        assert!(
            said.contains("manifest") && said.contains("\"version = 1\""),
            "{said}"
        );
    }
}
