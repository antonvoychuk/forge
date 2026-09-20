//! The choices of `forge new`: each is settled by a flag, or asked of the user.

use super::NewArgs;
use crate::base::{self, Piece};
use crate::system;

/// The LICENSE holder: `--holder`, or else git's `user.name`.
pub(super) fn choose_holder(args: &NewArgs) -> Result<String, Box<dyn std::error::Error>> {
    if let Some(holder) = &args.holder {
        let holder = holder.trim();
        base::check_holder(holder).map_err(|e| format!("--holder: {e}"))?;
        return Ok(holder.to_string());
    }
    let holder = system::git_user_name()?.ok_or(
        "no name configured in git: set one with `git config user.name`, or pass --holder",
    )?;
    Ok(holder)
}

pub(super) fn choose_pieces(args: &NewArgs) -> Vec<Piece> {
    Piece::ALL
        .into_iter()
        .filter(|piece| !match piece {
            Piece::Readme => args.no_readme,
            Piece::License => args.no_license,
            Piece::Changelog => args.no_changelog,
            Piece::Gitignore => args.no_gitignore,
        })
        .collect()
}
