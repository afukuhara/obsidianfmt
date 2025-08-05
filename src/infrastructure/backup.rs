use crate::{BackupConfig, ObsidianFmtError, Result};
use chrono::Local;
use std::fs;
use std::path::{Path, PathBuf};

/// Repository for backup operations
pub struct BackupRepository {
    config: BackupConfig,
}

impl BackupRepository {
    pub fn new(config: BackupConfig) -> Self {
        Self { config }
    }

    /// Create a backup of the specified file
    pub fn create_backup<P: AsRef<Path>>(&self, file_path: P) -> Result<Option<PathBuf>> {
        if !self.config.enabled {
            return Ok(None);
        }

        let file_path = file_path.as_ref();

        // Check if the original file exists
        if !file_path.exists() {
            return Ok(None);
        }

        // Ensure backup directory exists
        self.ensure_backup_dir_exists()?;

        // Generate backup filename with timestamp
        let backup_filename = self.get_backup_filename(file_path)?;
        let backup_path = self.config.backup_dir.join(backup_filename);

        // Copy the original file to backup location
        fs::copy(file_path, &backup_path).map_err(|e| {
            ObsidianFmtError::Backup(format!(
                "Failed to create backup of {:?} to {:?}: {}",
                file_path, backup_path, e
            ))
        })?;

        Ok(Some(backup_path))
    }

    /// Ensure the backup directory exists, creating it if necessary
    pub fn ensure_backup_dir_exists(&self) -> Result<()> {
        if !self.config.backup_dir.exists() {
            fs::create_dir_all(&self.config.backup_dir).map_err(|e| {
                ObsidianFmtError::Backup(format!(
                    "Failed to create backup directory {:?}: {}",
                    self.config.backup_dir, e
                ))
            })?;
        }
        Ok(())
    }

    /// Generate a backup filename with timestamp
    /// Format: {original_filename}.{yyyymmddhhmmss}
    fn get_backup_filename<P: AsRef<Path>>(&self, file_path: P) -> Result<String> {
        let file_path = file_path.as_ref();

        let filename = file_path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| {
                ObsidianFmtError::Backup(format!("Invalid filename: {:?}", file_path))
            })?;

        let timestamp = Local::now().format("%Y%m%d%H%M%S");
        Ok(format!("{}.{}", filename, timestamp))
    }

    /// Get the backup configuration
    pub fn config(&self) -> &BackupConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::{tempdir, NamedTempFile};

    #[test]
    fn test_backup_creation() {
        let temp_dir = tempdir().unwrap();
        let backup_dir = temp_dir.path().join("backup");

        let config = BackupConfig {
            enabled: true,
            backup_dir: backup_dir.clone(),
        };

        let backup_repo = BackupRepository::new(config);

        // Create a test file
        let mut temp_file = NamedTempFile::new().unwrap();
        let test_content = "Test content for backup";
        temp_file.write_all(test_content.as_bytes()).unwrap();

        // Create backup
        let backup_result = backup_repo.create_backup(temp_file.path()).unwrap();
        assert!(backup_result.is_some());

        let backup_path = backup_result.unwrap();
        assert!(backup_path.exists());
        assert!(backup_path.starts_with(&backup_dir));

        // Verify backup content
        let backup_content = fs::read_to_string(&backup_path).unwrap();
        assert_eq!(backup_content, test_content);
    }

    #[test]
    fn test_backup_disabled() {
        let temp_dir = tempdir().unwrap();
        let backup_dir = temp_dir.path().join("backup");

        let config = BackupConfig {
            enabled: false,
            backup_dir: backup_dir,
        };

        let backup_repo = BackupRepository::new(config);

        // Create a test file
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"Test content").unwrap();

        // Create backup (should return None when disabled)
        let backup_result = backup_repo.create_backup(temp_file.path()).unwrap();
        assert!(backup_result.is_none());
    }

    #[test]
    fn test_backup_nonexistent_file() {
        let temp_dir = tempdir().unwrap();
        let backup_dir = temp_dir.path().join("backup");

        let config = BackupConfig {
            enabled: true,
            backup_dir: backup_dir,
        };

        let backup_repo = BackupRepository::new(config);

        // Try to backup a file that doesn't exist
        let nonexistent_path = temp_dir.path().join("nonexistent.md");
        let backup_result = backup_repo.create_backup(nonexistent_path).unwrap();
        assert!(backup_result.is_none());
    }

    #[test]
    fn test_backup_filename_generation() {
        let temp_dir = tempdir().unwrap();
        let backup_dir = temp_dir.path().join("backup");

        let config = BackupConfig {
            enabled: true,
            backup_dir: backup_dir,
        };

        let backup_repo = BackupRepository::new(config);

        let test_path = temp_dir.path().join("test.md");
        let backup_filename = backup_repo.get_backup_filename(&test_path).unwrap();

        // Should have format: test.md.{timestamp}
        assert!(backup_filename.starts_with("test.md."));
        assert_eq!(backup_filename.len(), "test.md.".len() + 14); // 14 digits for yyyymmddhhmmss
    }

    #[test]
    fn test_ensure_backup_dir_exists() {
        let temp_dir = tempdir().unwrap();
        let backup_dir = temp_dir.path().join("nested").join("backup").join("dir");

        let config = BackupConfig {
            enabled: true,
            backup_dir: backup_dir.clone(),
        };

        let backup_repo = BackupRepository::new(config);

        // Directory should not exist initially
        assert!(!backup_dir.exists());

        // Ensure directory exists
        backup_repo.ensure_backup_dir_exists().unwrap();

        // Directory should now exist
        assert!(backup_dir.exists());
        assert!(backup_dir.is_dir());
    }
}
