//! The base pieces: the files every project starts with.

use std::path::Path;

use crate::error::Error;
use crate::generate::Step;
use crate::render::{self, Vars};

/// A license forge can write.
pub struct License {
    /// The SPDX identifier, which `--license` takes.
    pub id: &'static str,
    /// The text of the LICENSE, with `{{YEAR}}` and `{{HOLDER}}`.
    text: &'static str,
}

/// The license forge writes unless another is asked for.
pub static MIT: License = License {
    id: "MIT",
    text: include_str!("../templates/licenses/MIT"),
};

static ALL: &[&License] = &[&MIT];

/// Every license forge can write.
pub fn licenses() -> &'static [&'static License] {
    ALL
}

/// The license with this SPDX identifier.
pub fn find_license(id: &str) -> Option<&'static License> {
    licenses().iter().copied().find(|license| license.id == id)
}

/// A file every project can start with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    Readme,
    License,
    Changelog,
    Gitignore,
}

impl Piece {
    /// Every piece, in the order they are written.
    pub const ALL: [Piece; 4] = [
        Piece::Readme,
        Piece::License,
        Piece::Changelog,
        Piece::Gitignore,
    ];

    /// The name of the file the piece is written to.
    pub fn file(self) -> &'static Path {
        Path::new(match self {
            Piece::Readme => "README.md",
            Piece::License => "LICENSE",
            Piece::Changelog => "CHANGELOG.md",
            Piece::Gitignore => ".gitignore",
        })
    }

    /// The template the piece is written from.
    fn template(self, values: &Values) -> &'static str {
        match self {
            Piece::Readme => include_str!("../templates/base/README.md"),
            Piece::License => values.license.text,
            Piece::Changelog => include_str!("../templates/base/CHANGELOG.md"),
            Piece::Gitignore => include_str!("../templates/base/.gitignore"),
        }
    }
}

/// Whether `holder` can go into the LICENSE: it has text and no control
/// characters.
pub fn check_holder(holder: &str) -> Result<(), &'static str> {
    if holder.trim().is_empty() {
        Err("the holder can't be blank")
    } else if holder.chars().any(char::is_control) {
        Err("the holder can't contain a control character")
    } else {
        Ok(())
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

/// `holder` and `year` are only read for the LICENSE.
pub struct Values {
    pub name: String,
    pub holder: String,
    pub year: String,
    pub license: &'static License,
    /// One line about the project, for the README.
    pub description: Option<String>,
}

impl Values {
    fn vars(&self) -> Vars {
        let summary = match &self.description {
            Some(text) => format!("\n{text}\n"),
            None => String::new(),
        };
        Vars::new()
            .set("SUMMARY", summary)
            .set("NAME", &self.name)
            .set("HOLDER", &self.holder)
            .set("YEAR", &self.year)
            .set("LICENSE_ID", self.license.id)
    }
}

/// The base pieces, written into a directory that doesn't hold them yet.
pub struct Base<'a> {
    pub pieces: &'a [Piece],
    pub values: &'a Values,
}

impl Step for Base<'_> {
    fn name(&self) -> String {
        "base files".to_string()
    }

    fn summary(&self) -> String {
        "The starting point every new repository needs.".to_string()
    }

    fn write(&self, dir: &Path) -> Result<(), Error> {
        let vars = self.values.vars();
        for piece in self.pieces {
            render::write_template(dir, piece.file(), piece.template(self.values), &vars)?;
        }
        // The README has a License section only when the LICENSE is written too.
        if self.pieces.contains(&Piece::Readme) && self.pieces.contains(&Piece::License) {
            let section = include_str!("../templates/base/license-section.md");
            render::append_template(dir, Piece::Readme.file(), section, &vars)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::generate::new_project;
    use crate::git::Setup;

    #[test]
    fn a_description_is_trimmed_a_blank_one_is_none_and_two_lines_are_refused() {
        let cleaned = clean_description(" Counts widgets. ").unwrap();
        assert_eq!(cleaned.as_deref(), Some("Counts widgets."));
        assert_eq!(clean_description("  ").unwrap(), None);
        assert!(clean_description("One\nTwo").is_err());
    }

    #[test]
    fn a_license_is_found_by_its_spdx_identifier() {
        assert_eq!(find_license("MIT").map(|license| license.id), Some("MIT"));
        assert!(find_license("mit").is_none());
    }

    #[test]
    fn a_holder_is_refused_when_blank_or_not_plain_text() {
        assert!(check_holder("Ada Lovelace").is_ok());
        assert!(check_holder("  ").is_err());
        assert!(check_holder("Ada\nLovelace").is_err());
    }

    #[test]
    fn a_value_that_looks_like_a_placeholder_is_written_as_typed() {
        let temp_dir = tempfile::tempdir().unwrap();
        let dir = temp_dir.path().join("project");
        let values = Values {
            name: "{{YEAR}}".to_string(),
            holder: "{{YEAR}} {{NAME}}".to_string(),
            year: "2026".to_string(),
            license: &MIT,
            description: None,
        };
        let base = Base {
            pieces: &[Piece::Readme, Piece::License],
            values: &values,
        };

        new_project(&dir, &[&base], Setup::Nothing, None, None, true).unwrap();

        assert!(
            fs::read_to_string(dir.join("README.md"))
                .unwrap()
                .starts_with("# {{YEAR}}\n")
        );
        let license = fs::read_to_string(dir.join("LICENSE")).unwrap();
        assert!(
            license.contains("Copyright (c) 2026 {{YEAR}} {{NAME}}"),
            "{license}"
        );
    }
}
