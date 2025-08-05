use crate::Result;

/// Context information about markdown structure to avoid formatting code blocks
#[derive(Debug)]
pub struct MarkdownContext {
    original_content: String,
    /// Ranges of code blocks that should not be formatted (line-based)
    code_block_lines: Vec<(usize, usize)>,
    /// Ranges of inline code that should not be formatted (line-based)
    #[allow(dead_code)]
    inline_code_lines: Vec<(usize, usize)>,
}

impl MarkdownContext {
    pub fn new(content: &str) -> Result<Self> {
        let mut context = Self {
            original_content: content.to_string(),
            code_block_lines: Vec::new(),
            inline_code_lines: Vec::new(),
        };

        // For now, use a simple line-based approach to identify code blocks
        context.analyze_markdown_structure();

        Ok(context)
    }

    fn analyze_markdown_structure(&mut self) {
        let lines: Vec<&str> = self.original_content.lines().collect();
        let mut in_code_block = false;
        let mut code_block_start = 0;

        for (line_num, line) in lines.iter().enumerate() {
            // Detect fenced code blocks (``` or ~~~)
            if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
                if in_code_block {
                    // End of code block
                    self.code_block_lines.push((code_block_start, line_num));
                    in_code_block = false;
                } else {
                    // Start of code block
                    code_block_start = line_num;
                    in_code_block = true;
                }
            } else if line.starts_with("    ") && !line.trim().is_empty() && !in_code_block {
                // Indented code block (simplified detection)
                self.code_block_lines.push((line_num, line_num));
            }
        }

        // If we ended while still in a code block
        if in_code_block {
            self.code_block_lines.push((code_block_start, lines.len()));
        }
    }

    /// Check if a line number is within a code block
    pub fn is_line_in_code_block(&self, line_num: usize) -> bool {
        self.code_block_lines
            .iter()
            .any(|(start, end)| line_num >= *start && line_num <= *end)
    }

    /// Apply formatting rule line by line, skipping code blocks
    pub fn apply_line_by_line<F>(&self, format_fn: F) -> Result<String>
    where
        F: Fn(&str) -> Result<String>,
    {
        let lines: Vec<&str> = self.original_content.lines().collect();
        let mut result_lines = Vec::new();

        for (line_num, line) in lines.iter().enumerate() {
            if self.is_line_in_code_block(line_num) {
                // Preserve code block lines unchanged
                result_lines.push(line.to_string());
            } else {
                // Apply formatting to non-code lines
                let formatted = format_fn(line)?;
                result_lines.push(formatted);
            }
        }

        Ok(result_lines.join("\n"))
    }

    /// Check if formatting should be skipped for this line
    pub fn should_skip_line(&self, line_num: usize) -> bool {
        self.is_line_in_code_block(line_num)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fenced_code_block_detection() {
        let content = r#"# Header

This is normal text.

```rust
fn main() {
    println!("Hello（テスト）");
}
```

More normal text."#;

        let context = MarkdownContext::new(content).unwrap();

        // Lines 0-3 should not be in code block
        assert!(!context.is_line_in_code_block(0)); // # Header
        assert!(!context.is_line_in_code_block(1)); // empty line
        assert!(!context.is_line_in_code_block(2)); // This is normal text.
        assert!(!context.is_line_in_code_block(3)); // empty line

        // Lines 4-8 should be in code block
        assert!(context.is_line_in_code_block(4)); // ```rust
        assert!(context.is_line_in_code_block(5)); // fn main() {
        assert!(context.is_line_in_code_block(6)); //     println!...
        assert!(context.is_line_in_code_block(7)); // }
        assert!(context.is_line_in_code_block(8)); // ```

        // Line 10 should not be in code block
        assert!(!context.is_line_in_code_block(10)); // More normal text.
    }

    #[test]
    fn test_apply_line_by_line() {
        let content = r#"This has（full-width）parentheses.

```rust
fn main() {
    println!("Don't format（this）");
}
```

This also has（full-width）parentheses."#;

        let context = MarkdownContext::new(content).unwrap();

        let result = context
            .apply_line_by_line(|line| Ok(line.replace("（", " (").replace("）", ") ")))
            .unwrap();

        let expected_lines: Vec<&str> = result.lines().collect();

        // First line should be formatted
        assert_eq!(expected_lines[0], "This has (full-width) parentheses.");

        // Code block lines should be unchanged
        assert!(expected_lines[4].contains("Don't format（this）"));

        // Last line should be formatted
        assert_eq!(expected_lines[8], "This also has (full-width) parentheses.");
    }
}
