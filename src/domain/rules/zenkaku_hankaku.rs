use super::FormattingRule;
use crate::domain::markdown_context::MarkdownContext;
use crate::Result;

/// Rule for converting zenkaku (full-width) characters to hankaku (half-width)
pub struct ZenkakuHankakuRule;

impl ZenkakuHankakuRule {
    pub fn new() -> Self {
        Self
    }

    /// Convert zenkaku (full-width) characters to hankaku (half-width)
    fn convert_zenkaku_to_hankaku(&self, input: &str) -> String {
        input
            .chars()
            .map(|c| {
                match c {
                    // Full-width ASCII digits (０-９) to half-width (0-9)
                    '０'..='９' => {
                        char::from_u32(c as u32 - '０' as u32 + '0' as u32).unwrap_or(c)
                    }
                    // Full-width ASCII uppercase letters (Ａ-Ｚ) to half-width (A-Z)
                    'Ａ'..='Ｚ' => {
                        char::from_u32(c as u32 - 'Ａ' as u32 + 'A' as u32).unwrap_or(c)
                    }
                    // Full-width ASCII lowercase letters (ａ-ｚ) to half-width (a-z)
                    'ａ'..='ｚ' => {
                        char::from_u32(c as u32 - 'ａ' as u32 + 'a' as u32).unwrap_or(c)
                    }
                    // Common full-width symbols to half-width
                    '（' => '(',
                    '）' => ')',
                    '［' => '[',
                    '］' => ']',
                    '｛' => '{',
                    '｝' => '}',
                    '＋' => '+',
                    '－' => '-',
                    '＝' => '=',
                    '＜' => '<',
                    '＞' => '>',
                    '！' => '!',
                    '？' => '?',
                    '＆' => '&',
                    '％' => '%',
                    '＃' => '#',
                    '＠' => '@',
                    '＾' => '^',
                    '＊' => '*',
                    '＿' => '_',
                    '｜' => '|',
                    '￥' => '\\',
                    '～' => '~',
                    '｀' => '`',
                    '：' => ':',
                    '；' => ';',
                    '，' => ',',
                    '．' => '.',
                    '／' => '/',
                    '　' => ' ', // Full-width space to half-width space
                    _ => c,
                }
            })
            .collect()
    }
}

impl Default for ZenkakuHankakuRule {
    fn default() -> Self {
        Self::new()
    }
}

impl FormattingRule for ZenkakuHankakuRule {
    fn apply(&self, content: &str, _context: &MarkdownContext) -> Result<String> {
        // Convert zenkaku (full-width) alphanumeric characters to hankaku (half-width)
        let converted = self.convert_zenkaku_to_hankaku(content);
        Ok(converted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::markdown_context::MarkdownContext;

    #[test]
    fn test_zenkaku_to_hankaku_conversion() {
        let rule = ZenkakuHankakuRule::new();
        let context = MarkdownContext::new("").unwrap();

        // Test full-width ASCII characters
        let input = "ＡＢＣｄｅｆ１２３";
        let expected = "ABCdef123";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_mixed_content() {
        let rule = ZenkakuHankakuRule::new();
        let context = MarkdownContext::new("").unwrap();

        // Test mixed content with Japanese text (should preserve hiragana/katakana)
        let input = "これはＴｅｓｔ１２３です";
        let expected = "これはTest123です";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn test_symbols() {
        let rule = ZenkakuHankakuRule::new();
        let context = MarkdownContext::new("").unwrap();

        // Test full-width symbols
        let input = "（）＋－＝";
        let expected = "()+-=";
        let result = rule.apply(input, &context).unwrap();
        assert_eq!(result, expected);
    }
}
