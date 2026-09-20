//! The choices of `forge new`: each is settled by a flag, or asked of the user.

use super::NewArgs;
use crate::base::Piece;

pub(super) fn choose_pieces(args: &NewArgs) -> Vec<Piece> {
    Piece::ALL
        .into_iter()
        .filter(|piece| !match piece {
            Piece::Readme => args.no_readme,
            Piece::Changelog => args.no_changelog,
            Piece::Gitignore => args.no_gitignore,
        })
        .collect()
}
