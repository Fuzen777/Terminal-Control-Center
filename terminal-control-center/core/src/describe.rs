//! Turning a script's header comment into its description.

/// The first run of consecutive comment lines, after skipping blank lines and the lines `skipped` accepts (an
/// `@echo off`, a `#Requires`). A line is a comment when it starts with one of `prefixes`, whatever their case (a
/// prefix that ends in a space also matches the same word alone on its line, as an empty `rem`). Prefixes are
/// stripped and the lines joined as `join_comment_lines` does.
pub fn leading_comment(text: &str, prefixes: &[&str], skipped: impl Fn(&str) -> bool) -> String {
    let mut lines = text.lines().map(str::trim).peekable();
    while lines
        .next_if(|line| line.is_empty() || skipped(line))
        .is_some()
    {}
    let comment = lines.map_while(|line| strip_prefix(line, prefixes));
    join_comment_lines(comment)
}

/// `line` without the first of `prefixes` it starts with, whatever its case; none when it starts with none.
fn strip_prefix<'a>(line: &'a str, prefixes: &[&str]) -> Option<&'a str> {
    prefixes.iter().find_map(|prefix| {
        let starts = line
            .get(..prefix.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(prefix));
        if starts {
            return Some(&line[prefix.len()..]);
        }
        let word = prefix.trim_end();
        (word.len() < prefix.len() && line.eq_ignore_ascii_case(word)).then_some("")
    })
}

/// Joins a comment's lines into a description: lines with spaces, as the viewer wraps the text itself; an empty line
/// starts a new paragraph. A line ending in a colon keeps its line break, since what follows is usually a list.
pub fn join_comment_lines<'a>(lines: impl IntoIterator<Item = &'a str>) -> String {
    let mut description = String::new();
    let mut paragraph_ended = false;
    for line in lines.into_iter().map(str::trim) {
        if line.is_empty() {
            paragraph_ended = !description.is_empty();
            continue;
        }
        if paragraph_ended {
            description.push_str("\n\n");
            paragraph_ended = false;
        } else if !description.is_empty() && !description.ends_with('\n') {
            description.push(' ');
        }
        description.push_str(line);
        if line.ends_with(':') {
            description.push('\n');
        }
    }
    description.trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_first_run_of_comment_lines() {
        let text = "\n@echo off\nrem Builds the app\nREM and tests it.\n\nrem Not this one.\n";
        let description = leading_comment(text, &["rem "], |line| line == "@echo off");
        assert_eq!(description, "Builds the app and tests it.");
    }

    #[test]
    fn an_empty_comment_line_starts_a_paragraph() {
        let description = leading_comment("# One.\n#\n# Two.", &["#"], |_| false);
        assert_eq!(description, "One.\n\nTwo.");
        let description = leading_comment("rem One.\nrem\nrem Two.", &["rem "], |_| false);
        assert_eq!(description, "One.\n\nTwo.");
    }

    #[test]
    fn a_line_ending_in_a_colon_keeps_its_break() {
        let description = join_comment_lines(["Does the following:", "- builds", "- tests"]);
        assert_eq!(description, "Does the following:\n- builds - tests");
    }

    #[test]
    fn no_comment_is_an_empty_description() {
        assert_eq!(
            leading_comment("cd /d %~dp0\nrem Late.", &["rem "], |_| false),
            ""
        );
        assert_eq!(leading_comment("", &["rem "], |_| false), "");
    }

    #[test]
    fn a_word_prefix_needs_its_space() {
        assert_eq!(leading_comment("remove-item x", &["rem "], |_| false), "");
    }
}
