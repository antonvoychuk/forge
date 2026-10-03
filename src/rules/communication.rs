//! How the agent talks with the user and reports.

use super::{Rule, bullets};

pub static ASK: Rule = Rule {
    id: "ask-dont-assume",
    title: "Ask, don't assume",
    about: "ask at real decisions; find out the rest yourself",
    blocks: || {
        vec![bullets(&[
            "Ask at each real decision point (scope, approach, naming), most of all early, when a wrong guess shapes everything built after it. Ask one question at a time, with the options you see and your recommendation.",
            "Find out what you can before asking: read the code, search the repository, run the command, read the documentation.",
            "Record an unresolved question in the project's documentation, with what it blocks and the options, so a conversation is not the only place it lives.",
        ])]
    },
};
