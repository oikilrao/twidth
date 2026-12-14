//! Word wrapping that never emits a line wider than the requested width.

use crate::error::{Result, WidthError};

/// Smallest width the wrapper accepts.
pub const MIN_WIDTH: usize = 8;

/// Wrap `text` into lines of at most `width` characters.
///
/// Blank lines in the input are preserved, and words longer than the width
/// are split across lines instead of overflowing.
pub fn wrap(text: &str, width: usize) -> Result<Vec<String>> {
    if width == 0 {
        return Err(WidthError::ZeroWidth);
    }
    if width < MIN_WIDTH {
        return Err(WidthError::TooNarrow { requested: width, minimum: MIN_WIDTH });
    }
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let trimmed = paragraph.trim_end();
        if trimmed.trim().is_empty() {
            lines.push(String::new());
        } else {
            wrap_paragraph(trimmed, width, &mut lines);
        }
    }
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    Ok(lines)
}

fn wrap_paragraph(paragraph: &str, width: usize, out: &mut Vec<String>) {
    let mut current = String::new();
    for word in paragraph.split_whitespace() {
        for piece in split_long_word(word, width) {
            if current.is_empty() {
                current.push_str(&piece);
                continue;
            }
            let projected = char_count(&current) + 1 + char_count(&piece);
            if projected <= width {
                current.push(' ');
                current.push_str(&piece);
            } else {
                out.push(std::mem::take(&mut current));
                current.push_str(&piece);
            }
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
}

fn split_long_word(word: &str, width: usize) -> Vec<String> {
    if char_count(word) <= width {
        return vec![word.to_string()];
    }
    let mut pieces = Vec::new();
    let mut current = String::new();
    for ch in word.chars() {
        if char_count(&current) == width {
            pieces.push(std::mem::take(&mut current));
        }
        current.push(ch);
    }
    if !current.is_empty() {
        pieces.push(current);
    }
    pieces
}

fn char_count(value: &str) -> usize {
    value.chars().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breaks_on_word_boundaries() {
        let lines = wrap("alpha beta gamma delta", 11).expect("width accepted");
        assert_eq!(lines, vec!["alpha beta".to_string(), "gamma delta".to_string()]);
    }

    #[test]
    fn splits_words_that_exceed_the_width() {
        let lines = wrap("abcdefghijkl", 8).expect("width accepted");
        assert_eq!(lines, vec!["abcdefgh".to_string(), "ijkl".to_string()]);
    }

    #[test]
    fn rejects_narrow_widths() {
        assert_eq!(
            wrap("text", 3),
            Err(WidthError::TooNarrow { requested: 3, minimum: MIN_WIDTH })
        );
    }

    #[test]
    fn preserves_blank_lines() {
        let lines = wrap("one\n\ntwo", 20).expect("width accepted");
        assert_eq!(lines, vec!["one".to_string(), String::new(), "two".to_string()]);
    }
}
