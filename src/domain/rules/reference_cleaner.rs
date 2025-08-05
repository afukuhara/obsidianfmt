use super::FormattingRule;
use crate::domain::markdown_context::MarkdownContext;
use crate::Result;
use regex::Regex;

/// Rule for removing Obsidian reference patterns like ^ref-123
pub struct ReferenceCleanerRule {
    regex: Regex,
}

impl ReferenceCleanerRule {
    pub fn new() -> Self {
        Self {
            // Pattern to match ^ref- followed by one or more digits
            regex: Regex::new(r"\^ref-\d+").expect("Failed to compile reference regex"),
        }
    }

    /// Remove reference patterns from the input text
    fn clean_references(&self, input: &str) -> String {
        // Check if there are any references to remove
        if !self.regex.is_match(input) {
            return input.to_string();
        }

        // Replace all occurrences of ^ref-digits with empty string
        let mut cleaned = self.regex.replace_all(input, "").to_string();

        // Clean up potential multiple spaces that might result from removal
        while cleaned.contains("  ") {
            cleaned = cleaned.replace("  ", " ");
        }

        // Clean up spaces before punctuation that might be left after reference removal
        cleaned = cleaned.replace(" .", ".");
        cleaned = cleaned.replace(" ,", ",");
        cleaned = cleaned.replace(" !", "!");
        cleaned = cleaned.replace(" ?", "?");
        cleaned = cleaned.replace(" ;", ";");
        cleaned = cleaned.replace(" :", ":");

        // Clean up spaces at the end of lines
        cleaned.trim_end().to_string()
    }
}

impl Default for ReferenceCleanerRule {
    fn default() -> Self {
        Self::new()
    }
}

impl FormattingRule for ReferenceCleanerRule {
    fn apply(&self, content: &str, _context: &MarkdownContext) -> Result<String> {
        let cleaned = self.clean_references(content);
        Ok(cleaned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::markdown_context::MarkdownContext;

    #[test]
    fn test_simple_reference_removal() {
        let rule = ReferenceCleanerRule::new();
        let context = MarkdownContext::new("").unwrap();

        let input = "This is a test sentence. ^ref-123";
        let expected = "This is a test sentence.";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_multiple_references() {
        let rule = ReferenceCleanerRule::new();
        let context = MarkdownContext::new("").unwrap();

        let input = "First sentence ^ref-123 and second sentence ^ref-456.";
        let expected = "First sentence and second sentence.";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_large_reference_numbers() {
        let rule = ReferenceCleanerRule::new();
        let context = MarkdownContext::new("").unwrap();

        let input = "Text with large reference number ^ref-36252.";
        let expected = "Text with large reference number.";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_japanese_text_with_references() {
        let rule = ReferenceCleanerRule::new();
        let context = MarkdownContext::new("").unwrap();

        let input = "第一次世界大戦における日本の戦死者はわずか415人でした。 ^ref-36252";
        let expected = "第一次世界大戦における日本の戦死者はわずか415人でした。";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_no_references() {
        let rule = ReferenceCleanerRule::new();
        let context = MarkdownContext::new("").unwrap();

        let input = "This text has no references at all.";
        let expected = "This text has no references at all.";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_reference_in_middle_of_sentence() {
        let rule = ReferenceCleanerRule::new();
        let context = MarkdownContext::new("").unwrap();

        let input = "Text before ^ref-123 and text after.";
        let expected = "Text before and text after.";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_multiple_spaces_cleanup() {
        let rule = ReferenceCleanerRule::new();
        let context = MarkdownContext::new("").unwrap();

        let input = "Text  ^ref-123  more text";
        let expected = "Text more text";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_false_positives() {
        let rule = ReferenceCleanerRule::new();
        let context = MarkdownContext::new("").unwrap();

        // These should NOT be removed as they don't match the exact pattern
        let input = "ref-123 and ^reference-456 and ^ref-abc should remain.";
        let expected = "ref-123 and ^reference-456 and ^ref-abc should remain.";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }
}
