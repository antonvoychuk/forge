//! The summary `forge new` shows before it writes anything.

use std::path::Path;

use crate::base::Piece;
use crate::git::{self, Remote, Setup};

pub(super) fn summary(
    target_dir: &Path,
    pieces: &[Piece],
    holder: &str,
    setup: Setup,
    remote: Option<&Remote>,
) -> String {
    let files: Vec<String> = pieces
        .iter()
        .map(|piece| match piece {
            Piece::License => format!("{} (holder: {holder})", piece.file().display()),
            _ => piece.file().display().to_string(),
        })
        .collect();
    let git = match setup {
        Setup::Nothing => "",
        Setup::Commit if !files.is_empty() => {
            " It will start a git repository and commit the files."
        }
        _ => " It will start a git repository.",
    };
    let git = match remote {
        Some(remote) if remote.push => {
            format!(
                "{git} It will add the remote origin ({}) and push to it.",
                git::redact_url(&remote.url)
            )
        }
        Some(remote) => format!(
            "{git} It will add the remote origin ({}).",
            git::redact_url(&remote.url)
        ),
        None => git.to_string(),
    };
    if files.is_empty() {
        return format!(
            "Will create an empty directory {}.{git}",
            target_dir.display()
        );
    }
    format!(
        "Will create {} with {}.{git}",
        target_dir.display(),
        files.join(", ")
    )
}
