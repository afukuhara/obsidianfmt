# ObsidianFmt

A specialized CLI formatter for Obsidian markdown files with Japanese text processing capabilities.

## Features

ObsidianFmt provides intelligent formatting for Obsidian markdown files, including:

- **Zenkaku to Hankaku Conversion**: Automatically converts full-width characters (Ａ-Ｚ, ａ-ｚ, ０-９) to half-width equivalents (A-Z, a-z, 0-9)
- **Smart Parentheses Spacing**: Adds appropriate spacing around parentheses for better readability
- **Reference Link Cleaning**: Cleans and formats Obsidian-style reference links
- **Markdown-Aware Processing**: Preserves code blocks, inline code, and other markdown formatting
- **Automatic Backup**: Creates backups before modifying files (can be disabled)
- **Multiple Output Modes**: In-place formatting, diff preview, or format checking

## Installation

### Prerequisites

- Rust 1.70 or later
- Cargo (comes with Rust)

### Build from Source

```bash
git clone <repository-url>
cd obsidianfmt
cargo build --release
```

The binary will be available at `target/release/obsidianfmt`.

## Usage

### Basic Usage

```bash
# Format a single file in-place
obsidianfmt file.md

# Format multiple files
obsidianfmt file1.md file2.md file3.md

# Format all markdown files in current directory
obsidianfmt *.md
```

### Options

```
Usage: obsidianfmt [OPTIONS] [FILE]...

Arguments:
  [FILE]...  Markdown files to format (supports glob patterns like *.md)

Options:
  -i, --in-place          Format files in-place (default behavior)
      --check             Check if files need formatting without making changes
      --diff              Print a unified diff of changes instead of writing
      --no-backup         Disable backup creation before formatting files
      --backup-dir <DIR>  Custom backup directory (default: ~/.obsidianfmt/backup)
  -h, --help              Print help
  -V, --version           Print version
```

### Examples

```bash
# Check if a file needs formatting (no changes made)
obsidianfmt --check file.md

# Preview changes without modifying the file
obsidianfmt --diff file.md

# Format without creating backup files
obsidianfmt --no-backup file.md

# Use custom backup directory
obsidianfmt --backup-dir ~/my-backups file.md
```

## Formatting Rules

### Zenkaku to Hankaku Conversion

Converts full-width characters commonly used in Japanese text to their half-width equivalents:

```
Input:  これはＴｅｓｔ（１２３）です
Output: これはTest（123）です
```

### Parentheses Spacing

Adds appropriate spacing around parentheses for better readability:

```
Input:  text(example)more text
Output: text (example) more text
```

### Reference Cleaning

Cleans and formats Obsidian-style reference links and citations.

## Configuration

### Backup Settings

By default, ObsidianFmt creates backups in `~/.obsidianfmt/backup/` before modifying files. You can:

- Disable backups with `--no-backup`
- Use a custom backup directory with `--backup-dir <path>`

### Supported File Types

- `.md` files (Markdown)
- Plain text files with markdown content

## Development

### Building

```bash
cargo build
```

### Running Tests

```bash
cargo test
```

### Code Formatting

```bash
cargo fmt
```

### Linting

```bash
cargo clippy
```

## Architecture

ObsidianFmt follows Clean Architecture principles with clear separation of concerns:

- **Domain Layer**: Core formatting logic and rules
- **Application Layer**: CLI interface and use cases
- **Infrastructure Layer**: File I/O, backup management, and markdown parsing

### Formatting Rules System

The formatter uses a modular rule system where each formatting operation is implemented as a separate rule:

- `ZenkakuHankakuRule`: Character width conversion
- `ParenthesesSpacingRule`: Parentheses spacing optimization
- `ReferenceCleanerRule`: Reference link formatting

New rules can be easily added by implementing the `FormattingRule` trait.

## Contributing

1. Follow the existing code style and architecture patterns
2. Add tests for new functionality
3. Run `cargo fmt` and `cargo clippy` before committing
4. Follow Conventional Commits format for commit messages

## License

[Add your license information here]

## Support

For issues and feature requests, please use the project's issue tracker.