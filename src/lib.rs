//! ObsidianFmt - A formatter for Obsidian markdown files
//!
//! This library provides functionality to format Obsidian markdown files with:
//! - Zenkaku to hankaku (full-width to half-width) character conversion
//! - Smart parentheses spacing

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::format_file::FormatFileUseCase;
pub use domain::formatter::Formatter;

/// Configuration for backup functionality
#[derive(Debug, Clone)]
pub struct BackupConfig {
    /// Whether backup is enabled
    pub enabled: bool,
    /// Directory where backups are stored
    pub backup_dir: std::path::PathBuf,
}

impl BackupConfig {
    /// Create a new backup configuration with the default backup directory
    pub fn new() -> Self {
        Self {
            enabled: true,
            backup_dir: Self::default_backup_dir(),
        }
    }

    /// Create a disabled backup configuration
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            backup_dir: Self::default_backup_dir(),
        }
    }

    /// Get the default backup directory (~/.obsidianfmt/backup)
    pub fn default_backup_dir() -> std::path::PathBuf {
        dirs::home_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("."))
            .join(".obsidianfmt")
            .join("backup")
    }
}

impl Default for BackupConfig {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ObsidianFmtError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Formatting error: {0}")]
    Format(String),
    #[error("Backup error: {0}")]
    Backup(String),
}

pub type Result<T> = std::result::Result<T, ObsidianFmtError>;
