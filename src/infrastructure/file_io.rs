use crate::infrastructure::backup::BackupRepository;
use crate::{BackupConfig, Result};
use std::fs;
use std::path::Path;

/// Repository for file operations
pub struct FileRepository;

impl FileRepository {
    pub fn new() -> Self {
        Self
    }

    pub fn read_file<P: AsRef<Path>>(&self, path: P) -> Result<String> {
        fs::read_to_string(path).map_err(Into::into)
    }

    pub fn write_file<P: AsRef<Path>>(&self, path: P, content: &str) -> Result<()> {
        fs::write(path, content).map_err(Into::into)
    }

    /// Write file with backup functionality
    pub fn write_file_with_backup<P: AsRef<Path>>(
        &self,
        path: P,
        content: &str,
        backup_config: &BackupConfig,
    ) -> Result<Option<std::path::PathBuf>> {
        let path = path.as_ref();
        let backup_repo = BackupRepository::new(backup_config.clone());

        // Create backup before writing
        let backup_path = backup_repo.create_backup(path)?;

        // Write the new content
        fs::write(path, content).map_err(crate::ObsidianFmtError::Io)?;

        Ok(backup_path)
    }
}

impl Default for FileRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::{tempdir, NamedTempFile};

    #[test]
    fn test_read_file() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let test_content = "これはＴｅｓｔ(example)ファイルです。";
        temp_file.write_all(test_content.as_bytes()).unwrap();

        let repo = FileRepository::new();
        let result = repo.read_file(temp_file.path()).unwrap();
        assert_eq!(result, test_content);
    }

    #[test]
    fn test_write_file() {
        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join("test.md");
        let test_content = "これはTest (example) ファイルです。";

        let repo = FileRepository::new();
        repo.write_file(&file_path, test_content).unwrap();

        // Verify the file was written correctly
        let written_content = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(written_content, test_content);
    }

    #[test]
    fn test_read_nonexistent_file() {
        let repo = FileRepository::new();
        let result = repo.read_file("/this/file/does/not/exist.md");
        assert!(result.is_err());
    }

    #[test]
    fn test_write_file_with_backup() {
        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join("test.md");
        let backup_dir = temp_dir.path().join("backup");

        // Create initial file
        let initial_content = "Initial content";
        std::fs::write(&file_path, initial_content).unwrap();

        let backup_config = crate::BackupConfig {
            enabled: true,
            backup_dir: backup_dir.clone(),
        };

        let repo = FileRepository::new();
        let new_content = "New content after backup";

        // Write with backup
        let backup_path = repo
            .write_file_with_backup(&file_path, new_content, &backup_config)
            .unwrap();

        // Verify backup was created
        assert!(backup_path.is_some());
        let backup_path = backup_path.unwrap();
        assert!(backup_path.exists());
        assert!(backup_path.starts_with(&backup_dir));

        // Verify backup contains original content
        let backup_content = std::fs::read_to_string(&backup_path).unwrap();
        assert_eq!(backup_content, initial_content);

        // Verify original file has new content
        let updated_content = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(updated_content, new_content);
    }

    #[test]
    fn test_write_file_with_backup_disabled() {
        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join("test.md");

        // Create initial file
        let initial_content = "Initial content";
        std::fs::write(&file_path, initial_content).unwrap();

        let backup_config = crate::BackupConfig::disabled();

        let repo = FileRepository::new();
        let new_content = "New content without backup";

        // Write without backup
        let backup_path = repo
            .write_file_with_backup(&file_path, new_content, &backup_config)
            .unwrap();

        // Verify no backup was created
        assert!(backup_path.is_none());

        // Verify original file has new content
        let updated_content = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(updated_content, new_content);
    }
}
