use crate::domain::markdown_context::MarkdownContext;
use crate::Result;

pub mod parentheses_spacing;
pub mod reference_cleaner;
pub mod zenkaku_hankaku;

pub use parentheses_spacing::ParenthesesSpacingRule;
pub use reference_cleaner::ReferenceCleanerRule;
pub use zenkaku_hankaku::ZenkakuHankakuRule;

/// Trait for formatting rules that can be applied to markdown content
pub trait FormattingRule {
    /// Apply the formatting rule to the given content
    fn apply(&self, content: &str, context: &MarkdownContext) -> Result<String>;
}
