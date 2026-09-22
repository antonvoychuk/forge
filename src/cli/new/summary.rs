//! The summary `forge new` shows before it writes anything.

use std::path::Path;

use crate::base::Piece;

pub(super) fn summary(target_dir: &Path, pieces: &[Piece], holder: &str) -> String {
    let files: Vec<String> = pieces
        .iter()
        .map(|piece| match piece {
            Piece::License => format!("{} (holder: {holder})", piece.file().display()),
            _ => piece.file().display().to_string(),
        })
        .collect();
    if files.is_empty() {
        return format!("Will create an empty directory {}.", target_dir.display());
    }
    format!(
        "Will create {} with {}.",
        target_dir.display(),
        files.join(", ")
    )
}
