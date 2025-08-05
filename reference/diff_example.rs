//! textfmt: English text formatter with ASCII/typographic profiles (Markdown-aware).
//! Skeleton implementation — fill in TODOs as needed.

use clap::{ArgAction, Parser};
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;

mod config;
mod pipeline;
mod rules;

use crate::config::{Capitalize, Config, Newline, Profile, SafeZones};

#[derive(Parser, Debug)]
#[command(
    name = "textfmt",
    version,
    about = "English text formatter (Markdown-aware)"
)]
struct Cli {
    /// Files or directories to process. If empty, reads from stdin.
    #[arg(value_name = "PATH")]
    paths: Vec<PathBuf>,

    /// Overwrite files in place
    #[arg(short = 'i', long = "write")]
    write: bool,

    /// Make a backup with this extension when using --write (e.g. .bak)
    #[arg(long = "backup")]
    backup: Option<String>,

    /// Print a unified diff of changes instead of writing
    #[arg(long = "diff")]
    diff: bool,

    /// Exit with code 1 if formatting is needed (no changes are written)
    #[arg(long = "check")]
    check: bool,

    /// Force reading from stdin
    #[arg(long = "stdin")]
    read_stdin: bool,

    /// Profile: ASCII (straight quotes, -- dash, ...) or Typographic (curly quotes, —, …)
    #[arg(long="profile", value_enum, default_value_t=Profile::Ascii)]
    profile: Profile,

    /// Wrap width (0 to disable wrapping)
    #[arg(long = "width", default_value_t = 100)]
    width: usize,

    /// Newline style
    #[arg(long="newline", value_enum, default_value_t=Newline::Lf)]
    newline: Newline,

    /// Tab expansion width (code blocks are preserved)
    #[arg(long = "tab-width", default_value_t = 4)]
    tab_width: u8,

    /// Normalize CJK punctuation/symbols as well (off by default; risky in mixed-language docs)
    #[arg(long="normalize-cjk", action=ArgAction::SetTrue)]
    normalize_cjk: bool,

    /// Disable Oxford comma normalization
    #[arg(long="no-oxford-comma", action=ArgAction::SetTrue)]
    no_oxford_comma: bool,

    /// Sentence-start capitalization policy
    #[arg(long="capitalize-sentences", value_enum, default_value_t=Capitalize::Auto)]
    capitalize_sentences: Capitalize,

    /// Include and Exclude globs (skeleton; not yet applied)
    #[arg(long = "include", value_name = "GLOB")]
    include: Vec<String>,
    #[arg(long = "exclude", value_name = "GLOB")]
    exclude: Vec<String>,

    /// Respect .textfmtignore (skeleton; not yet applied)
    #[arg(long = "respect-ignores")]
    respect_ignores: bool,

    /// Safe zones (areas to preserve like code/URLs)
    #[arg(long="safe-zones", value_enum, default_value_t=SafeZones::Default)]
    safe_zones: SafeZones,

    /// External config file (TOML/YAML/JSON) — not yet implemented in skeleton
    #[arg(short = 'c', long = "config")]
    config_path: Option<PathBuf>,

    /// Number of threads (skeleton; not yet applied)
    #[arg(long = "threads")]
    threads: Option<usize>,

    /// Quiet / Verbose (counters)
    #[arg(short='q', long="quiet", action=ArgAction::Count)]
    quiet: u8,
    #[arg(short='v', long="verbose", action=ArgAction::Count)]
    verbose: u8,
}

// ANSI color codes for colored diff output (light backgrounds)
const COLOR_GREEN_BG: &str = "\x1b[48;2;200;255;200m"; // Light green background for additions
const COLOR_RED_BG: &str = "\x1b[48;2;255;200;200m"; // Light red background for deletions
const COLOR_GREEN_BG_INTENSE: &str = "\x1b[48;2;150;255;150m"; // Darker green for character changes
const COLOR_RED_BG_INTENSE: &str = "\x1b[48;2;255;150;150m"; // Darker red for character changes
const COLOR_RESET: &str = "\x1b[0m"; // Reset colors

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    // Build effective config from CLI (config file parsing is TODO).
    let cfg = Config {
        profile: cli.profile,
        wrap_width: cli.width,
        newline: cli.newline,
        ensure_final_newline: true,
        strip_trailing_whitespace: true,
        indent_with_spaces: true,
        tab_width: cli.tab_width,
        single_space_after_sentence: true,
        oxford_comma: !cli.no_oxford_comma,
        quote_style_straight: matches!(cli.profile, Profile::Ascii),
        ellipsis_is_three_dots: matches!(cli.profile, Profile::Ascii),
        dash_is_two_hyphens: matches!(cli.profile, Profile::Ascii),
        capitalize: cli.capitalize_sentences,
        normalize_fullwidth_ascii: true,
        normalize_symbols_ascii: true,
        normalize_cjk: cli.normalize_cjk,
        tilde_to_ascii: true,
        multiply_sign_to_x: true,
        keep_cjk_punct: true,
        safe_zones: cli.safe_zones,
    };

    // Decide input mode
    let mut had_changes = false;
    if cli.read_stdin || cli.paths.is_empty() {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf)?;
        let out = pipeline::format_text(&buf, &cfg);
        if cli.check {
            if buf != out {
                std::process::exit(1);
            }
            return Ok(());
        }
        if cli.diff && buf != out {
            print_unified_diff("<stdin>", &buf, &out);
            return Ok(());
        }
        io::stdout().write_all(out.as_bytes())?;
        return Ok(());
    }

    for path in &cli.paths {
        if path.is_dir() {
            // Skeleton: only direct files; TODO: walk dir + glob filters
            eprintln!(
                "Skipping directory (skeleton only handles files): {}",
                path.display()
            );
            continue;
        }
        let original = fs::read_to_string(path)?;
        let formatted = pipeline::format_text(&original, &cfg);
        if cli.check {
            if original != formatted {
                had_changes = TrueOrExit::mark();
            }
            continue;
        }
        if cli.diff && original != formatted {
            print_unified_diff(&path.display().to_string(), &original, &formatted);
            continue;
        }
        if cli.write {
            if let Some(ext) = &cli.backup {
                let bak = format!("{}{}", path.display(), ext);
                fs::write(&bak, &original)?;
            }
            // Write atomically
            let tmp_path = path.with_extension(".__textfmt_tmp__");
            fs::write(&tmp_path, &formatted)?;
            fs::rename(&tmp_path, path)?;
        } else {
            // Print to stdout with a file header (common pattern)
            println!("===== {} =====", path.display());
            print!("{}", formatted);
        }
    }

    if cli.check && had_changes {
        std::process::exit(1);
    }

    Ok(())
}

struct TrueOrExit(bool);
impl TrueOrExit {
    fn mark() -> bool {
        true
    }
}

fn highlight_inline_changes(
    old_line: &str,
    new_line: &str,
    base_color: &str,
    intense_color: &str,
) -> (String, String) {
    use similar::TextDiff;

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
    use similar::TextDiff;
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
        for i in pairs..deletions.len() {
            let line_content = deletions[i].to_string().trim_end_matches('\n').to_string();
            println!(
                "{}-{:>4} {}{}",
                COLOR_RED_BG, old_line_no, line_content, COLOR_RESET
            );
            old_line_no += 1;
        }

        // Process remaining unpaired insertions
        for i in pairs..insertions.len() {
            let line_content = insertions[i].to_string().trim_end_matches('\n').to_string();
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
