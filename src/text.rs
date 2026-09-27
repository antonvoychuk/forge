//! Small helpers for the text forge writes.

/// "a", "a and b", or "a, b and c".
pub fn join_and(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [only] => only.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// `text` wrapped at `width` columns, its first line starting with `first` and
/// the others with `rest`, ending in a newline. A code span is never split.
pub fn wrap(text: &str, first: &str, rest: &str, width: usize) -> String {
    let mut out = String::new();
    let mut line = first.to_string();
    let mut at_start = true;
    for word in words(text) {
        if !at_start && line.chars().count() + 1 + word.chars().count() > width {
            out.push_str(&line);
            out.push('\n');
            line = rest.to_string();
            at_start = true;
        }
        if !at_start {
            line.push(' ');
        }
        line.push_str(&word);
        at_start = false;
    }
    out.push_str(&line);
    out.push('\n');
    out
}

/// The words of `text`, with a code span kept together as one word.
fn words(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut inside = false;
    for piece in text.split_whitespace() {
        if inside {
            if let Some(last) = words.last_mut() {
                last.push(' ');
                last.push_str(piece);
            }
        } else {
            words.push(piece.to_string());
        }
        if piece.matches('`').count() % 2 == 1 {
            inside = !inside;
        }
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_joined_the_way_it_reads() {
        assert_eq!(join_and(&["a"]), "a");
        assert_eq!(join_and(&["a", "b"]), "a and b");
        assert_eq!(join_and(&["a", "b", "c"]), "a, b and c");
    }

    #[test]
    fn text_wraps_at_the_width_and_indents_what_follows() {
        let text = "word ".repeat(40);

        let wrapped = wrap(&text, "- ", "  ", 80);

        let lines: Vec<&str> = wrapped.lines().collect();
        assert!(lines.len() > 1);
        assert!(lines[0].starts_with("- word"));
        assert!(lines[1..].iter().all(|line| line.starts_with("  word")));
        assert!(lines.iter().all(|line| line.chars().count() <= 80));
    }

    #[test]
    fn a_code_span_is_never_split_across_lines() {
        let text = format!("{}`two words` after", "x ".repeat(36));

        let wrapped = wrap(&text, "- ", "  ", 80);

        assert!(wrapped.contains("`two words`"), "{wrapped}");
    }
}
