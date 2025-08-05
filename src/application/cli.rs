use crate::domain::formatter::Formatter;
use crate::infrastructure::file_io::FileRepository;
use crate::{BackupConfig, Result};
use clap::Parser;
use similar::TextDiff;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "obsidianfmt")]
#[command(about = "Format Obsidian markdown files with Japanese text processing")]
#[command(
    long_about = "ObsidianFmt is a specialized formatter for Obsidian markdown files that provides:
  • Zenkaku to hankaku (full-width to half-width) character conversion
  • Smart parentheses spacing optimization
  • Reference link cleaning and formatting
  • Automatic backup creation for safety"
)]
#[command(version)]
#[command(after_help = "EXAMPLES:
    obsidianfmt file.md                     Format a single file in-place
    obsidianfmt *.md                        Format all markdown files in current directory
    obsidianfmt --check file.md             Check if file needs formatting
    obsidianfmt --diff file.md              Show what changes would be made
    obsidianfmt --no-backup file.md         Format without creating backup
    obsidianfmt --backup-dir ~/backups file.md  Use custom backup directory")]
pub struct Cli {
    /// Markdown files to format (supports glob patterns like *.md)
    #[arg(value_name = "FILE")]
    pub files: Vec<PathBuf>,

    /// Format files in-place, modifying the original files (default behavior)
    #[arg(short, long, conflicts_with_all = ["check", "diff"], help = "Format files in-place (default behavior)")]
    pub in_place: bool,

    /// Check if files need formatting without making any changes to files
    #[arg(long, conflicts_with_all = ["in_place", "diff"], help = "Check if files need formatting without making changes")]
    pub check: bool,

    /// Show a unified diff of proposed changes without modifying files
    #[arg(long, conflicts_with_all = ["in_place", "check"], help = "Print a unified diff of changes instead of writing")]
    pub diff: bool,

    /// Skip creating backup files before formatting (not recommended)
    #[arg(long, help = "Disable backup creation before formatting files")]
    pub no_backup: bool,

    /// Specify custom directory for backup files (default: ~/.obsidianfmt/backup)
    #[arg(long, value_name = "DIR", help = "Custom backup directory")]
    pub backup_dir: Option<std::path::PathBuf>,
}

impl Cli {
    pub fn run(&self) -> Result<()> {
        if self.files.is_empty() {
            eprintln!("Error: No files specified");
            std::process::exit(1);
        }

        let formatter = Formatter::new();
        let file_repo = FileRepository::new();

        for file_path in &self.files {
            if self.check {
                self.check_file(&formatter, &file_repo, file_path)?;
            } else if self.diff {
                self.diff_file(&formatter, &file_repo, file_path)?;
            } else {
                // Default behavior: format in-place
                self.format_file(&formatter, &file_repo, file_path)?;
            }
        }

        Ok(())
    }

    /// Create backup configuration from CLI arguments
    pub fn backup_config(&self) -> BackupConfig {
        if self.no_backup {
            BackupConfig::disabled()
        } else {
            let backup_dir = self
                .backup_dir
                .clone()
                .unwrap_or_else(BackupConfig::default_backup_dir);

            BackupConfig {
                enabled: true,
                backup_dir,
            }
        }
    }

    fn check_file(
        &self,
        formatter: &Formatter,
        file_repo: &FileRepository,
        file_path: &PathBuf,
    ) -> Result<()> {
        let content = file_repo.read_file(file_path)?;
        let formatted = formatter.format(&content)?;

        if content != formatted {
            println!("Would format: {:?}", file_path);
        }

        Ok(())
    }

    fn format_file(
        &self,
        formatter: &Formatter,
        file_repo: &FileRepository,
        file_path: &PathBuf,
    ) -> Result<()> {
        println!("Formatting: {:?}", file_path);
        let content = file_repo.read_file(file_path)?;
        let formatted = formatter.format(&content)?;

        if content != formatted {
            let backup_config = self.backup_config();
            let backup_path =
                file_repo.write_file_with_backup(file_path, &formatted, &backup_config)?;

            if let Some(backup_path) = backup_path {
                println!("Backup created: {:?}", backup_path);
            }
            println!("Formatted: {:?}", file_path);
        } else {
            println!("No changes needed: {:?}", file_path);
        }

        Ok(())
    }

    fn diff_file(
        &self,
        formatter: &Formatter,
        file_repo: &FileRepository,
        file_path: &PathBuf,
    ) -> Result<()> {
        let content = file_repo.read_file(file_path)?;
        let formatted = formatter.format(&content)?;

        if content != formatted {
            print_unified_diff(&file_path.display().to_string(), &content, &formatted);
        }

        Ok(())
    }
}

// ANSI color codes for colored diff output
const COLOR_GREEN_BG: &str = "\x1b[48;2;200;255;200m";
const COLOR_RED_BG: &str = "\x1b[48;2;255;200;200m";
const COLOR_GREEN_BG_INTENSE: &str = "\x1b[48;2;150;255;150m";
const COLOR_RED_BG_INTENSE: &str = "\x1b[48;2;255;150;150m";
const COLOR_RESET: &str = "\x1b[0m";

fn highlight_inline_changes(
    old_line: &str,
    new_line: &str,
    base_color: &str,
    intense_color: &str,
) -> (String, String) {
    let diff = TextDiff::from_chars(old_line, new_line);
    let mut old_result = String::new();
    let mut new_result = String::new();

    for change in diff.iter_all_changes() {
        let content = change.value();
        match change.tag() {
            similar::ChangeTag::Delete => {
                old_result.push_str(&format!("{}{}{}", intense_color, content, base_color));
            }
            similar::ChangeTag::Insert => {
                new_result.push_str(&format!("{}{}{}", intense_color, content, base_color));
            }
            similar::ChangeTag::Equal => {
                old_result.push_str(content);
                new_result.push_str(content);
            }
        }
    }

    (old_result, new_result)
}

fn print_unified_diff(name: &str, before: &str, after: &str) {
    let diff = TextDiff::from_lines(before, after);

    println!("--- a/{name}");
    println!("+++ b/{name}");

    let mut old_line_no = 1;
    let mut new_line_no = 1;

    for op in diff.ops() {
        let changes: Vec<_> = diff.iter_changes(op).collect();

        // Separate deletions and insertions
        let deletions: Vec<_> = changes
            .iter()
            .filter(|c| matches!(c.tag(), similar::ChangeTag::Delete))
            .collect();
        let insertions: Vec<_> = changes
            .iter()
            .filter(|c| matches!(c.tag(), similar::ChangeTag::Insert))
            .collect();

        // Process paired deletions and insertions with inline diff
        let pairs = std::cmp::min(deletions.len(), insertions.len());

        for i in 0..pairs {
            let old_line = deletions[i].to_string().trim_end_matches('\n').to_string();
            let new_line = insertions[i].to_string().trim_end_matches('\n').to_string();

            let (highlighted_old, _) =
                highlight_inline_changes(&old_line, &new_line, COLOR_RED_BG, COLOR_RED_BG_INTENSE);
            let (_, highlighted_new) = highlight_inline_changes(
                &old_line,
                &new_line,
                COLOR_GREEN_BG,
                COLOR_GREEN_BG_INTENSE,
            );

            println!(
                "{}-{:>4} {}{}",
                COLOR_RED_BG, old_line_no, highlighted_old, COLOR_RESET
            );
            println!(
                "{}+{:>4} {}{}",
                COLOR_GREEN_BG, new_line_no, highlighted_new, COLOR_RESET
            );

            old_line_no += 1;
            new_line_no += 1;
        }

        // Process remaining unpaired deletions
        for deletion in deletions.iter().skip(pairs) {
            let line_content = deletion.to_string().trim_end_matches('\n').to_string();
            println!(
                "{}-{:>4} {}{}",
                COLOR_RED_BG, old_line_no, line_content, COLOR_RESET
            );
            old_line_no += 1;
        }

        // Process remaining unpaired insertions
        for insertion in insertions.iter().skip(pairs) {
            let line_content = insertion.to_string().trim_end_matches('\n').to_string();
            println!(
                "{}+{:>4} {}{}",
                COLOR_GREEN_BG, new_line_no, line_content, COLOR_RESET
            );
            new_line_no += 1;
        }

        // Handle equal lines (unchanged)
        for change in changes.iter() {
            if matches!(change.tag(), similar::ChangeTag::Equal) {
                old_line_no += 1;
                new_line_no += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_parsing() {
        let cli = Cli::parse_from(&["obsidianfmt", "test.md"]);
        assert_eq!(cli.files.len(), 1);
        assert_eq!(cli.files[0], PathBuf::from("test.md"));
        assert!(!cli.in_place); // in_place is false when not explicitly set
        assert!(!cli.check);
    }

    #[test]
    fn test_cli_parsing_with_check() {
        let cli = Cli::parse_from(&["obsidianfmt", "--check", "test.md"]);
        assert_eq!(cli.files.len(), 1);
        assert!(cli.check);
    }

    #[test]
    fn test_cli_parsing_multiple_files() {
        let cli = Cli::parse_from(&["obsidianfmt", "file1.md", "file2.md", "file3.md"]);
        assert_eq!(cli.files.len(), 3);
        assert_eq!(cli.files[0], PathBuf::from("file1.md"));
        assert_eq!(cli.files[1], PathBuf::from("file2.md"));
        assert_eq!(cli.files[2], PathBuf::from("file3.md"));
    }

    #[test]
    fn test_cli_parsing_with_diff() {
        let cli = Cli::parse_from(&["obsidianfmt", "--diff", "test.md"]);
        assert_eq!(cli.files.len(), 1);
        assert!(!cli.in_place);
        assert!(!cli.check);
        assert!(cli.diff);
    }

    #[test]
    fn test_cli_diff_conflicts_with_in_place() {
        let result = Cli::try_parse_from(&["obsidianfmt", "--diff", "--in-place", "test.md"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_cli_diff_conflicts_with_check() {
        let result = Cli::try_parse_from(&["obsidianfmt", "--diff", "--check", "test.md"]);
        assert!(result.is_err());
    }

    #[test]
    fn test_diff_file_with_changes() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        let mut temp_file = NamedTempFile::new().unwrap();
        let input_content = "これはＴｅｓｔ(example)です。";
        temp_file.write_all(input_content.as_bytes()).unwrap();

        let cli = Cli {
            files: vec![temp_file.path().to_path_buf()],
            in_place: false,
            check: false,
            diff: true,
            no_backup: false,
            backup_dir: None,
        };

        let formatter = Formatter::new();
        let file_repo = FileRepository::new();

        // This should not panic and should work correctly
        let result = cli.diff_file(&formatter, &file_repo, &temp_file.path().to_path_buf());
        assert!(result.is_ok());
    }

    #[test]
    fn test_diff_file_no_changes() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        let mut temp_file = NamedTempFile::new().unwrap();
        let input_content = "This is already formatted text.";
        temp_file.write_all(input_content.as_bytes()).unwrap();

        let cli = Cli {
            files: vec![temp_file.path().to_path_buf()],
            in_place: false,
            check: false,
            diff: true,
            no_backup: false,
            backup_dir: None,
        };

        let formatter = Formatter::new();
        let file_repo = FileRepository::new();

        // This should not panic and should work correctly
        let result = cli.diff_file(&formatter, &file_repo, &temp_file.path().to_path_buf());
        assert!(result.is_ok());
    }

    #[test]
    fn test_highlight_inline_changes() {
        let old_line = "これはＴｅｓｔです";
        let new_line = "これはTestです";

        let (old_result, new_result) =
            highlight_inline_changes(old_line, new_line, COLOR_RED_BG, COLOR_RED_BG_INTENSE);

        // Results should contain the original content with color codes
        assert!(old_result.contains("これは"));
        assert!(new_result.contains("これは"));
    }

    #[test]
    fn test_backup_config_creation() {
        // Test default backup enabled
        let cli = Cli {
            files: vec![],
            in_place: false,
            check: false,
            diff: false,
            no_backup: false,
            backup_dir: None,
        };

        let config = cli.backup_config();
        assert!(config.enabled);
        assert_eq!(config.backup_dir, BackupConfig::default_backup_dir());

        // Test backup disabled
        let cli_no_backup = Cli {
            files: vec![],
            in_place: false,
            check: false,
            diff: false,
            no_backup: true,
            backup_dir: None,
        };

        let config_disabled = cli_no_backup.backup_config();
        assert!(!config_disabled.enabled);

        // Test custom backup directory
        let custom_dir = std::path::PathBuf::from("/custom/backup");
        let cli_custom = Cli {
            files: vec![],
            in_place: false,
            check: false,
            diff: false,
            no_backup: false,
            backup_dir: Some(custom_dir.clone()),
        };

        let config_custom = cli_custom.backup_config();
        assert!(config_custom.enabled);
        assert_eq!(config_custom.backup_dir, custom_dir);
    }
}
