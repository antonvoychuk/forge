//! How the agent uses git.

use super::{Rule, bullets};

pub static GIT: Rule = Rule {
    id: "git",
    title: "Git",
    about: "approval for commits; no attribution; clean history",
    default: true,
    blocks: || {
        vec![bullets(&[
            "IMPORTANT: Run `git commit` or `git push` only after the user approves that exact command. Approval covers one command, not the next.",
            "IMPORTANT: Leave attribution out of commits and pull requests: no `Co-Authored-By` trailer and no \"Generated with\" footer. Commits carry the user's identity only.",
            "When `git merge`, `git rebase`, `git cherry-pick`, `git reset --hard` or a rewrite of pushed history seems needed, say so and stop. Run one only when told to.",
            "Follow the commit format the project states. Make each commit build and pass the checks on its own, and do not add code in one commit that a later one deletes. Put a fix in the commit that introduced the problem when that commit is unpushed and the user agrees to rewrite it.",
        ])]
    },
};
