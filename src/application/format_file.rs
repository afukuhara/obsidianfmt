use crate::domain::formatter::Formatter;
use crate::infrastructure::file_io::FileRepository;
use crate::{BackupConfig, Result};
use std::path::Path;

/// Use case for formatting a single file
pub struct FormatFileUseCase {
    formatter: Formatter,
    file_repo: FileRepository,
}

impl FormatFileUseCase {
    pub fn new() -> Self {
        Self {
            formatter: Formatter::new(),
            file_repo: FileRepository::new(),
        }
    }

    pub fn execute<P: AsRef<Path>>(&self, file_path: P) -> Result<()> {
        let content = self.file_repo.read_file(&file_path)?;
        let formatted = self.formatter.format(&content)?;
        self.file_repo.write_file(&file_path, &formatted)?;
        Ok(())
    }

    /// Execute formatting with backup functionality
    pub fn execute_with_backup<P: AsRef<Path>>(
        &self,
        file_path: P,
        backup_config: &BackupConfig,
    ) -> Result<Option<std::path::PathBuf>> {
        let content = self.file_repo.read_file(&file_path)?;
        let formatted = self.formatter.format(&content)?;

        // Only write if content changed
        if content != formatted {
            let backup_path =
                self.file_repo
                    .write_file_with_backup(&file_path, &formatted, backup_config)?;
            Ok(backup_path)
        } else {
            Ok(None)
        }
    }
}

impl Default for FormatFileUseCase {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_format_file_execution() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let input_content = r#"# タイトル

これはＴｅｓｔ(example)です。

```rust
fn main() {
    println!("ＤＯ ＮＯＴ ＦＯＲＭＡＴ(this)");
}
```

これもＴｅｓｔ(another)です。"#;

        temp_file.write_all(input_content.as_bytes()).unwrap();

        let use_case = FormatFileUseCase::new();
        use_case.execute(temp_file.path()).unwrap();

        // Read the formatted content
        let formatted_content = std::fs::read_to_string(temp_file.path()).unwrap();
        let lines: Vec<&str> = formatted_content.lines().collect();

        // Verify formatting applied correctly
        assert_eq!(lines[0], "# タイトル");
        assert_eq!(lines[2], "これはTest (example) です。");

        // Verify code block preserved
        assert!(lines[6].contains("ＤＯ ＮＯＴ ＦＯＲＭＡＴ(this)"));

        // Verify last line formatted
        assert_eq!(lines[10], "これもTest (another) です。");
    }

    #[test]
    fn test_format_nonexistent_file() {
        let use_case = FormatFileUseCase::new();
        let result = use_case.execute("/this/file/does/not/exist.md");
        assert!(result.is_err());
    }

    #[test]
    fn test_format_simple_markdown() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let input_content = "これはＴｅｓｔ(example)ファイルです。";

        temp_file.write_all(input_content.as_bytes()).unwrap();

        let use_case = FormatFileUseCase::new();
        use_case.execute(temp_file.path()).unwrap();

        let formatted_content = std::fs::read_to_string(temp_file.path()).unwrap();
        assert_eq!(formatted_content, "これはTest (example) ファイルです。");
    }

    #[test]
    fn test_execute_with_backup() {
        use tempfile::tempdir;

        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join("test.md");
        let backup_dir = temp_dir.path().join("backup");

        let input_content = "これはＴｅｓｔ(example)ファイルです。";
        std::fs::write(&file_path, input_content).unwrap();

        let backup_config = crate::BackupConfig {
            enabled: true,
            backup_dir: backup_dir.clone(),
        };

        let use_case = FormatFileUseCase::new();
        let backup_path = use_case
            .execute_with_backup(&file_path, &backup_config)
            .unwrap();

        // Verify backup was created since content changed
        assert!(backup_path.is_some());
        let backup_path = backup_path.unwrap();
        assert!(backup_path.exists());
        assert!(backup_path.starts_with(&backup_dir));

        // Verify backup contains original content
        let backup_content = std::fs::read_to_string(&backup_path).unwrap();
        assert_eq!(backup_content, input_content);

        // Verify original file was formatted
        let formatted_content = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(formatted_content, "これはTest (example) ファイルです。");
    }

    #[test]
    fn test_execute_with_backup_no_changes() {
        use tempfile::tempdir;

        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join("test.md");

        // Content that doesn't need formatting
        let input_content = "This content is already formatted.";
        std::fs::write(&file_path, input_content).unwrap();

        let backup_config = crate::BackupConfig {
            enabled: true,
            backup_dir: temp_dir.path().join("backup"),
        };

        let use_case = FormatFileUseCase::new();
        let backup_path = use_case
            .execute_with_backup(&file_path, &backup_config)
            .unwrap();

        // Verify no backup was created since content didn't change
        assert!(backup_path.is_none());

        // Verify original file content is unchanged
        let final_content = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(final_content, input_content);
    }
}
