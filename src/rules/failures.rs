//! How failures are reported and handled.

use super::{Rule, bullets};

pub static ERRORS: Rule = Rule {
    id: "errors",
    title: "Errors",
    about: "errors that name their subject; typed core, plain edge",
    default: true,
    blocks: || {
        vec![bullets(&[
            "Say what failed, on what, and what to do about it (`{path}: permission denied`, not \"io error\"). Keep the detail that names the subject when you convert an error.",
            "Return typed errors from the core. Let the outer layer add context (what was being attempted) and report to stderr in plain words, without internal jargon or a raw low-level message.",
            "Reserve panics for states that cannot happen. Anything reachable from real input is an error value.",
            "With many independent items, continue past one failure, record it and report the count. Stop when a failure invalidates the rest (a lost connection, a corrupt stream), leaving things recoverable. Make the exit status tell \"the run failed\" apart from \"the run found problems\".",
        ])]
    },
};

pub static VISIBLE_FAILURES: Rule = Rule {
    id: "visible-failures",
    title: "Visible failures",
    about: "no silent defaults; when a fallback is acceptable",
    default: true,
    blocks: || {
        vec![bullets(&[
            "Make an unexpected state observable instead of substituting a default. A fallback is fine only if it is documented where it lives, reported at warn or above, limited to one specific failure and covered by a test.",
            "Look for a default that hides a gap (`size = row.size or 0`), a swallowed error, and a success check with no else branch. When you find one, flag it, make the failure visible and add the test.",
            "Report what the user needs to know at `warn` or `error`, and keep `debug` for per-step detail.",
        ])]
    },
};

pub static RESILIENCE: Rule = Rule {
    id: "resilience",
    title: "Resilience",
    about: "timeouts, bounded retries and queues, fail fast",
    default: false,
    blocks: || {
        vec![bullets(&[
            "Give every call to something outside the process a timeout.",
            "Retry only idempotent operations, a bounded number of times, with backoff.",
            "Bound queues, batches and memory, and decide what happens at the limit.",
            "When a dependency is down, fail fast and visibly.",
        ])]
    },
};
