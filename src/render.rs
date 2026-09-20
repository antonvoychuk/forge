//! Rendering templates into a project: `{{NAME}}` variables in text, and
//! writing the result to files.

use std::collections::BTreeMap;
use std::path::Path;

use crate::error::Error;
use crate::files;

/// The variables a template can use.
#[derive(Default)]
pub struct Vars(BTreeMap<&'static str, String>);

impl Vars {
    pub fn new() -> Vars {
        Vars::default()
    }

    pub fn set(mut self, name: &'static str, value: impl Into<String>) -> Vars {
        self.0.insert(name, value.into());
        self
    }
}

/// `template` with every `{{NAME}}` replaced, in one pass, so a value that
/// looks like a token is written as typed. Anything else in double braces, such
/// as `${{ github.ref }}`, is left alone. A token no variable sets is an error
/// naming `path`, the file the template is for.
pub fn substitute(path: &Path, template: &str, vars: &Vars) -> Result<String, Error> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let name = after
            .find("}}")
            .map(|end| &after[..end])
            .filter(|name| is_name(name));
        match name {
            Some(name) => {
                let value = vars.0.get(name).ok_or_else(|| Error::UnsetVariable {
                    path: path.to_path_buf(),
                    name: name.to_string(),
                })?;
                out.push_str(value);
                rest = &after[name.len() + 2..];
            }
            None => {
                out.push_str("{{");
                rest = after;
            }
        }
    }
    out.push_str(rest);
    Ok(out)
}

/// Whether `text` is written like a variable: upper case letters, digits and
/// underscores, starting with a letter.
fn is_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_uppercase())
        && text
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// Writes `text` to `path` inside `dir`, creating its directories and replacing
/// a file that is already there.
pub fn write(dir: &Path, path: &Path, text: &str) -> Result<(), Error> {
    files::write_in(dir, path, text)
}

/// Adds `text` to the end of the file at `path` inside `dir`, after a blank line,
/// and creates the file if it is missing.
pub fn append(dir: &Path, path: &Path, text: &str) -> Result<(), Error> {
    let existing = files::read_if_exists(&dir.join(path))?.unwrap_or_default();
    let joined = match existing.trim_end_matches('\n') {
        "" => text.to_string(),
        kept => format!("{kept}\n\n{text}"),
    };
    files::write_in(dir, path, &joined)
}

/// [`substitute`] and then [`write`].
pub fn write_template(dir: &Path, path: &Path, template: &str, vars: &Vars) -> Result<(), Error> {
    write(dir, path, &substitute(path, template, vars)?)
}

/// [`substitute`] and then [`append`].
pub fn append_template(dir: &Path, path: &Path, template: &str, vars: &Vars) -> Result<(), Error> {
    append(dir, path, &substitute(path, template, vars)?)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_variable_is_replaced_once_and_a_value_that_looks_like_one_stays() {
        let vars = Vars::new().set("NAME", "{{YEAR}}").set("YEAR", "2026");

        let text = substitute(Path::new("f"), "{{NAME}} {{YEAR}}", &vars).unwrap();

        assert_eq!(text, "{{YEAR}} 2026");
    }

    #[test]
    fn a_variable_nothing_sets_is_an_error_naming_the_file() {
        let error = substitute(Path::new("README.md"), "# {{TITLE}}", &Vars::new()).unwrap_err();

        assert_eq!(
            error.to_string(),
            "README.md: the template uses {{TITLE}}, which nothing sets"
        );
    }

    #[test]
    fn double_braces_that_are_not_variables_are_left_alone() {
        let text = "run: echo ${{ github.ref }} {{lower}} {{ }} {{}} {{A";

        assert_eq!(
            substitute(Path::new("f"), text, &Vars::new()).unwrap(),
            text
        );
    }

    #[test]
    fn a_file_replaces_the_one_there_and_an_append_adds_to_it() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), Path::new("a/b.txt"), "one\n").unwrap();
        write(dir.path(), Path::new("a/b.txt"), "two\n").unwrap();
        append(dir.path(), Path::new("a/b.txt"), "three\n").unwrap();
        append(dir.path(), Path::new("c.txt"), "new\n").unwrap();

        assert_eq!(
            fs::read_to_string(dir.path().join("a/b.txt")).unwrap(),
            "two\n\nthree\n"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("c.txt")).unwrap(),
            "new\n"
        );
    }
}
