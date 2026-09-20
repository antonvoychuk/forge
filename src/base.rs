//! The base pieces: the files every project starts with.

use std::path::Path;

use crate::error::Error;
use crate::generate::Step;
use crate::render::{self, Vars};

/// A file every project can start with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    Readme,
    Changelog,
    Gitignore,
}

impl Piece {
    /// Every piece, in the order they are written.
    pub const ALL: [Piece; 3] = [Piece::Readme, Piece::Changelog, Piece::Gitignore];

    /// The name of the file the piece is written to.
    pub fn file(self) -> &'static Path {
        Path::new(match self {
            Piece::Readme => "README.md",
            Piece::Changelog => "CHANGELOG.md",
            Piece::Gitignore => ".gitignore",
        })
    }

    /// The template the piece is written from.
    fn template(self) -> &'static str {
        match self {
            Piece::Readme => include_str!("../templates/base/README.md"),
            Piece::Changelog => include_str!("../templates/base/CHANGELOG.md"),
            Piece::Gitignore => include_str!("../templates/base/.gitignore"),
        }
    }
}

/// The description `text` stands for: none when it is blank, otherwise the text
/// without the space around it, which has to be one line of plain text.
pub fn clean_description(text: &str) -> Result<Option<String>, &'static str> {
    let text = text.trim();
    if text.chars().any(char::is_control) {
        Err("the description must be one line of plain text")
    } else if text.is_empty() {
        Ok(None)
    } else {
        Ok(Some(text.to_string()))
    }
}

/// What the templates are filled in with.
pub struct Values {
    pub name: String,
    /// One line about the project, for the README.
    pub description: Option<String>,
}

impl Values {
    fn vars(&self) -> Vars {
        let summary = match &self.description {
            Some(text) => format!("\n{text}\n"),
            None => String::new(),
        };
        Vars::new().set("SUMMARY", summary).set("NAME", &self.name)
    }
}

/// The base pieces, written into a directory that doesn't hold them yet.
pub struct Base<'a> {
    pub pieces: &'a [Piece],
    pub values: &'a Values,
}

impl Step for Base<'_> {
    fn write(&self, dir: &Path) -> Result<(), Error> {
        let vars = self.values.vars();
        for piece in self.pieces {
            render::write_template(dir, piece.file(), piece.template(), &vars)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::generate::new_project;

    #[test]
    fn a_description_is_trimmed_a_blank_one_is_none_and_two_lines_are_refused() {
        let cleaned = clean_description(" Counts widgets. ").unwrap();
        assert_eq!(cleaned.as_deref(), Some("Counts widgets."));
        assert_eq!(clean_description("  ").unwrap(), None);
        assert!(clean_description("One\nTwo").is_err());
    }

    #[test]
    fn a_value_that_looks_like_a_placeholder_is_written_as_typed() {
        let temp_dir = tempfile::tempdir().unwrap();
        let dir = temp_dir.path().join("project");
        let values = Values {
            name: "{{SUMMARY}}".to_string(),
            description: Some("{{NAME}}".to_string()),
        };
        let base = Base {
            pieces: &[Piece::Readme],
            values: &values,
        };

        new_project(&dir, &[&base]).unwrap();

        assert_eq!(
            fs::read_to_string(dir.join("README.md")).unwrap(),
            "# {{SUMMARY}}\n\n{{NAME}}\n"
        );
    }
}
