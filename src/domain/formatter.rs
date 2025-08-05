use crate::domain::markdown_context::MarkdownContext;
use crate::domain::rules::{
    FormattingRule, ParenthesesSpacingRule, ReferenceCleanerRule, ZenkakuHankakuRule,
};
use crate::Result;

/// Main formatter that applies formatting rules to markdown content
pub struct Formatter {
    rules: Vec<Box<dyn FormattingRule>>,
}

impl Formatter {
    pub fn new() -> Self {
        Self {
            rules: vec![
                Box::new(ZenkakuHankakuRule::new()),
                Box::new(ParenthesesSpacingRule::new()),
                Box::new(ReferenceCleanerRule::new()),
            ],
        }
    }

    /// Format markdown content while preserving code blocks and inline code
    pub fn format(&self, content: &str) -> Result<String> {
        let context = MarkdownContext::new(content)?;

        // Apply formatting using the markdown-aware context
        context.apply_line_by_line(|line| {
            let mut formatted = line.to_string();

            // Create a temporary context for line-level processing
            let temp_context = MarkdownContext::new("")?;

            for rule in &self.rules {
                formatted = rule.apply(&formatted, &temp_context)?;
            }

            Ok(formatted)
        })
    }
}

impl Default for Formatter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_combined_formatting_rules() {
        let formatter = Formatter::new();

        let input = "これはＴｅｓｔです(example)テキスト。";
        let expected = "これはTestです (example) テキスト。";
        let result = formatter.format(input).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_markdown_code_block_preservation() {
        let formatter = Formatter::new();

        let input = r#"# タイトル

これはＴｅｓｔ(example)です。

```rust
fn main() {
    println!("ＤＯ ＮＯＴ ＦＯＲＭＡＴ(this)");
}
```

これもＴｅｓｔ(another)です。"#;

        let result = formatter.format(input).unwrap();
        let lines: Vec<&str> = result.lines().collect();

        // Title should be formatted
        assert_eq!(lines[0], "# タイトル");

        // First normal line should be formatted
        assert_eq!(lines[2], "これはTest (example) です。");

        // Code block should be preserved
        assert!(lines[6].contains("ＤＯ ＮＯＴ ＦＯＲＭＡＴ(this)"));

        // Last normal line should be formatted
        assert_eq!(lines[10], "これもTest (another) です。");
    }

    #[test]
    fn test_indented_code_block_preservation() {
        let formatter = Formatter::new();

        let input = r#"Normal text with（parentheses）.

    Code block with（parentheses）should not be formatted.
    Another code line（test）.

Back to normal（text）."#;

        let result = formatter.format(input).unwrap();
        let lines: Vec<&str> = result.lines().collect();

        // Normal text should be formatted
        assert_eq!(lines[0], "Normal text with (parentheses) .");

        // Indented code should be preserved
        assert!(lines[2].contains("（parentheses）"));
        assert!(lines[3].contains("（test）"));

        // Back to normal should be formatted
        assert_eq!(lines[5], "Back to normal (text) .");
    }
}
