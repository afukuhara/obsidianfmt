use super::FormattingRule;
use crate::domain::markdown_context::MarkdownContext;
use crate::Result;
use regex::Regex;

/// Rule for adding spaces around parentheses
pub struct ParenthesesSpacingRule {
    closing_paren_regex: Regex,
    opening_paren_regex: Regex,
}

impl ParenthesesSpacingRule {
    pub fn new() -> Self {
        Self {
            // Add space after closing parenthesis when followed by non-whitespace/punctuation
            closing_paren_regex: Regex::new(r"\)([^\s。、「」])").unwrap(),
            // Add space before opening parenthesis when preceded by non-whitespace/punctuation
            opening_paren_regex: Regex::new(r"([^\s。、「」])\(").unwrap(),
        }
    }
}

impl Default for ParenthesesSpacingRule {
    fn default() -> Self {
        Self::new()
    }
}

impl FormattingRule for ParenthesesSpacingRule {
    fn apply(&self, content: &str, _context: &MarkdownContext) -> Result<String> {
        let mut result = content.to_string();

        // Apply opening parenthesis spacing first: ([^\s。、「」])\( -> $1 (
        result = self
            .opening_paren_regex
            .replace_all(&result, "$1 (")
            .to_string();

        // Apply closing parenthesis spacing: \)([^\s。、「」]) -> ) $1
        result = self
            .closing_paren_regex
            .replace_all(&result, ") $1")
            .to_string();

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::markdown_context::MarkdownContext;

    #[test]
    fn test_closing_parenthesis_spacing() {
        let rule = ParenthesesSpacingRule::new();
        let context = MarkdownContext::new("").unwrap();

        // Test adding space after closing parenthesis (both rules will apply)
        let input = "これは(テスト)です";
        let expected = "これは (テスト) です";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_opening_parenthesis_spacing() {
        let rule = ParenthesesSpacingRule::new();
        let context = MarkdownContext::new("").unwrap();

        // Test adding space before opening parenthesis
        let input = "これは日本語(Japanese)の例です";
        let expected = "これは日本語 (Japanese) の例です";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_no_space_added_when_already_present() {
        let rule = ParenthesesSpacingRule::new();
        let context = MarkdownContext::new("").unwrap();

        // Test that no extra space is added when space already exists
        let input = "これは (テスト) です";
        let expected = "これは (テスト) です";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_no_space_added_before_punctuation() {
        let rule = ParenthesesSpacingRule::new();
        let context = MarkdownContext::new("").unwrap();

        // Test that opening parenthesis spacing is applied, but no space after closing when followed by punctuation
        let input = "これは(テスト)。これも(テスト)、そして(テスト)「です」";
        let expected = "これは (テスト)。これも (テスト)、そして (テスト)「です」";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_mixed_content() {
        let rule = ParenthesesSpacingRule::new();
        let context = MarkdownContext::new("").unwrap();

        // Test mixed Japanese and English content
        let input = "This is(test)content with日本語(example)text.";
        let expected = "This is (test) content with日本語 (example) text.";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }
}
