//! The summary `forge new` shows before it writes anything.

use std::path::Path;

use crate::agent::Choice;
use crate::base::Piece;
use crate::git::{self, Remote, Setup};
use crate::language::Scaffold;

pub(super) fn summary(
    target_dir: &Path,
    pieces: &[Piece],
    holder: &str,
    scaffold: Option<&Scaffold>,
    agents: Option<&Choice>,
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
    let language = match scaffold {
        Some(scaffold) => format!(
            " It will add a {} scaffold {} a CI workflow.",
            scaffold.language.name,
            if scaffold.ci { "with" } else { "without" }
        ),
        None => String::new(),
    };
    let agents_text = match agents {
        None => String::new(),
        Some(choice) if choice.left_out.is_empty() => " It will add AGENTS.md.".to_string(),
        Some(choice) => format!(
            " It will add AGENTS.md without {}.",
            choice.left_out.join(", ")
        ),
    };
    let parts = usize::from(!files.is_empty())
        + usize::from(scaffold.is_some())
        + usize::from(agents.is_some());
    let git = match (setup, parts) {
        (Setup::Nothing, _) => "",
        (Setup::Commit, 1) => " It will start a git repository and commit the files.",
        (Setup::Commit, 2..) => " It will start a git repository and commit each part on its own.",
        (Setup::Single, _) => " It will start a git repository and make a single commit.",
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
    let start = match (files.is_empty(), parts > 0) {
        (false, _) => format!(
            "Will create {} with {}.",
            target_dir.display(),
            files.join(", ")
        ),
        (true, true) => format!("Will create {}.", target_dir.display()),
        (true, false) => format!("Will create an empty directory {}.", target_dir.display()),
    };
    format!("{start}{language}{agents_text}{git}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{base, language};

    fn summary_of(
        pieces: &[Piece],
        rust: Option<bool>,
        agents: Option<&Choice>,
        setup: Setup,
        remote: Option<&Remote>,
    ) -> String {
        let language = language::find("rust").unwrap();
        let scaffold = rust.map(|ci| Scaffold {
            language,
            name: "demo",
            license: Some(&base::MIT),
            description: None,
            repository: None,
            ci,
        });
        summary(
            Path::new("/x/demo"),
            pieces,
            "Holder",
            scaffold.as_ref(),
            agents,
            setup,
            remote,
        )
    }

    fn choice(left_out: &[&'static str]) -> Choice {
        Choice {
            modules: Vec::new(),
            left_out: left_out.to_vec(),
        }
    }

    #[test]
    fn the_summary_names_the_language_and_whether_it_gets_a_workflow() {
        let with = summary_of(&Piece::ALL, Some(true), None, Setup::Nothing, None);
        let without = summary_of(&Piece::ALL, Some(false), None, Setup::Nothing, None);

        assert!(
            with.contains("It will add a Rust scaffold with a CI workflow."),
            "{with}"
        );
        assert!(
            without.contains("a Rust scaffold without a CI workflow."),
            "{without}"
        );
    }

    #[test]
    fn the_summary_says_how_the_commits_are_made() {
        let base_only = summary_of(&Piece::ALL, None, None, Setup::Commit, None);
        let both = summary_of(&Piece::ALL, Some(true), None, Setup::Commit, None);
        let language_only = summary_of(&[], Some(true), None, Setup::Commit, None);
        let agents_only = summary_of(&[], None, Some(&choice(&[])), Setup::Commit, None);
        let nothing = summary_of(&[], None, None, Setup::Commit, None);

        assert!(
            base_only.ends_with("start a git repository and commit the files."),
            "{base_only}"
        );
        assert!(both.ends_with("commit each part on its own."), "{both}");
        let single = summary_of(&Piece::ALL, Some(true), None, Setup::Single, None);
        assert!(single.ends_with("make a single commit."), "{single}");
        assert!(
            language_only.ends_with("commit the files."),
            "{language_only}"
        );
        assert!(agents_only.ends_with("commit the files."), "{agents_only}");
        assert!(
            nothing.ends_with("It will start a git repository."),
            "{nothing}"
        );
    }

    #[test]
    fn the_summary_says_where_the_commits_go() {
        let url = "https://example.com/a.git".to_string();
        let push = Remote {
            url: url.clone(),
            push: true,
        };
        let keep = Remote { url, push: false };

        let pushed = summary_of(&Piece::ALL, None, None, Setup::Commit, Some(&push));
        let kept = summary_of(&Piece::ALL, None, None, Setup::Commit, Some(&keep));

        assert!(
            pushed.ends_with("add the remote origin (https://example.com/a.git) and push to it."),
            "{pushed}"
        );
        assert!(
            kept.ends_with("add the remote origin (https://example.com/a.git)."),
            "{kept}"
        );
    }

    #[test]
    fn the_summary_leaves_a_password_out_of_the_remote() {
        let remote = Remote {
            url: "https://user:secret@example.com/a.git".to_string(),
            push: true,
        };

        let said = summary_of(&Piece::ALL, None, None, Setup::Commit, Some(&remote));

        assert!(!said.contains("secret"), "{said}");
        assert!(said.contains("(https://example.com/a.git)"), "{said}");
    }

    #[test]
    fn the_summary_of_nothing_is_an_empty_directory() {
        assert_eq!(
            summary_of(&[], None, None, Setup::Nothing, None),
            "Will create an empty directory /x/demo."
        );
        assert!(
            summary_of(&[], None, Some(&choice(&[])), Setup::Nothing, None)
                .starts_with("Will create /x/demo. It will add AGENTS.md.")
        );
    }

    #[test]
    fn the_summary_names_the_modules_left_out() {
        let text = summary_of(
            &Piece::ALL,
            None,
            Some(&choice(&["Git", "Versioning"])),
            Setup::Nothing,
            None,
        );

        assert!(
            text.contains("It will add AGENTS.md without Git, Versioning."),
            "{text}"
        );
    }
}
