//! What a module of the agent instructions is, and the facts it is written from.

use crate::language::Language;

/// What a module needs from the project to make sense.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Needs {
    Nothing,
    /// A language with conventions to state.
    Language,
    /// A git repository.
    Git,
}

/// What the instructions are written from.
#[derive(Clone, Copy)]
pub struct Facts<'a> {
    pub name: &'a str,
    pub language: Option<&'a Language>,
    /// Whether the project has a CI workflow that runs the same checks.
    pub ci: bool,
    /// Whether the project has a git repository.
    pub git: bool,
    pub changelog: bool,
}

impl Facts<'_> {
    /// Whether the project has what `needs` asks for.
    pub fn allows(&self, needs: Needs) -> bool {
        match needs {
            Needs::Nothing => true,
            Needs::Language => self.language.is_some(),
            Needs::Git => self.git,
        }
    }
}

/// One list item, with numbered steps under it when it has any.
pub struct Bullet {
    pub text: String,
    pub steps: Vec<String>,
}

impl From<&str> for Bullet {
    fn from(text: &str) -> Self {
        Bullet {
            text: text.to_string(),
            steps: Vec::new(),
        }
    }
}

/// A part of a module. Blocks are separated by a blank line.
pub enum Block {
    Text(String),
    Bullets(Vec<Bullet>),
    Steps(Vec<String>),
}

impl Block {
    pub fn is_empty(&self) -> bool {
        match self {
            Block::Text(text) => text.is_empty(),
            Block::Bullets(items) => items.is_empty(),
            Block::Steps(steps) => steps.is_empty(),
        }
    }
}

/// A bulleted list from plain items.
pub fn bullets(items: &[&str]) -> Block {
    Block::Bullets(items.iter().copied().map(Bullet::from).collect())
}

/// A module of the agent instructions: one topic under its own heading.
pub struct Module {
    /// What `--without` takes.
    pub id: &'static str,
    /// The heading.
    pub title: &'static str,
    /// What the module covers, in a few words, for the checklist and `--help`.
    pub about: &'static str,
    pub needs: Needs,
    pub blocks: fn(&Facts) -> Vec<Block>,
}
