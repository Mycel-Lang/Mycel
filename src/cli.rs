use chrono::Local;
use clap::{Parser, ValueEnum};
use fern::Dispatch;
use log::LevelFilter;
use std::fmt::Display;
use std::fs;
use std::path::{Path, PathBuf};

/// Defines the verbosity level of the application's logging output.
#[derive(Copy, Clone, Debug, ValueEnum)]
pub enum LogLevel {
    /// Only log errors.
    Error,
    /// Log warnings and errors.
    Warn,
    /// Log informational messages, warnings, and errors.
    Info,
    /// Log debug messages, info, warnings, and errors.
    Debug,
    /// Log all messages, including trace-level details.
    Trace,
}

impl From<LogLevel> for LevelFilter {
    fn from(level: LogLevel) -> Self {
        match level {
            LogLevel::Error => LevelFilter::Error,
            LogLevel::Warn => LevelFilter::Warn,
            LogLevel::Info => LevelFilter::Info,
            LogLevel::Debug => LevelFilter::Debug,
            LogLevel::Trace => LevelFilter::Trace,
        }
    }
}

impl Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            LogLevel::Error => "Error",
            LogLevel::Warn => "Warn",
            LogLevel::Info => "Info",
            LogLevel::Debug => "Debug",
            LogLevel::Trace => "Trace",
        };
        write!(f, "{}", s)
    }
}

impl Default for LogLevel {
    fn default() -> Self {
        LogLevel::Error
    }
}

/// Command-line arguments for the Mycel Compiler.
#[derive(Parser, Debug, Clone)]
#[command(
    name = "Mycel Compiler",
    version = "0.0.1",
    about = "Compiler for .mycel and .mon files"
)]
pub struct Args {
    /// Set the log level (error, warn, info, debug, trace).
    #[arg(short = 'v', long, value_enum, default_value_t = LogLevel::Error)]
    pub log_level: LogLevel,

    /// Log file name (overwritten each run by default).
    #[arg(short, long, default_value = "output.log")]
    pub log_file: String,

    /// Additional inputs (like: `a.c b.c`) — positional.
    #[arg(value_name = "FILES", num_args = 0..)]
    files: Vec<PathBuf>,

    /// Explicit inputs via -i/--input (accepts one or more).
    #[arg(short = 'i', long = "input", value_name = "FILE", num_args = 1..)]
    input: Vec<PathBuf>,

    /// Output path (file or directory). Default: ./out
    #[arg(short = 'o', long = "out", default_value = "out")]
    pub out: PathBuf,
}

/// Sets up the global logger for the application.
///
/// This function configures a logger that writes to both standard output and a specified log file.
/// The log level determines the verbosity of the output.
///
/// # Arguments
///
/// * `level`: The minimum log level to record.
/// * `file`: The path to the log file. The file will be cleared on each new run.
///
/// # Errors
///
/// Returns `fern::InitError` if the logger fails to initialize, for example, due to file
/// system permission issues.
pub fn setup_logger(level: LevelFilter, file: &Path) -> Result<(), fern::InitError> {
    // If the file exists, remove it (clean run)
    if file.exists() {
        fs::remove_file(file).map_err(|e| fern::InitError::Io(e))?;
    }

    Dispatch::new()
        .format(|out, message, record| {
            out.finish(format_args!(
                "[{} {:<5} {}] {}",
                Local::now().format("%Y-%m-%d %H:%M:%S%.3f"),
                record.level(),
                record.target(),
                message
            ))
        })
        .level(level)
        .chain(std::io::stdout())
        .chain(fern::log_file(file)?)
        .apply()?;

    Ok(())
}

/// Gathers all specified input file paths from the command-line arguments.
///
/// This function collects paths from both positional arguments and the `-i`/`--input` flag.
///
/// # Arguments
///
/// * `args`: The parsed command-line arguments.
///
/// # Returns
///
/// A vector of `PathBuf` containing all unique input file paths.
pub fn gather_inputs(args: &Args) -> Vec<PathBuf> {
    let mut v = Vec::new();
    v.extend(args.input.iter().cloned());
    v.extend(args.files.iter().cloned());
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn parse<I, T>(args: I) -> Args
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        Args::parse_from(args)
    }

    #[test]
    fn test_single_input() {
        let args = parse(["mycel", "a.c"]);
        assert_eq!(args.files, vec![PathBuf::from("a.c")]);
        assert!(args.input.is_empty());
        assert_eq!(args.out, PathBuf::from("out"));
    }

    #[test]
    fn test_multiple_inputs() {
        let args = parse(["mycel", "a.c", "b.c", "-o", "build"]);
        assert_eq!(args.files, vec![PathBuf::from("a.c"), PathBuf::from("b.c")]);
        assert_eq!(args.out, PathBuf::from("build"));
    }

    #[test]
    fn test_with_i_flag() {
        let args = parse(["mycel", "-i", "a.c", "b.c", "-o", "bin/"]);
        // -i collects a.c and b.c, because num_args = 1..
        assert_eq!(args.input, vec![PathBuf::from("a.c"), PathBuf::from("b.c")]);
        assert_eq!(args.out, PathBuf::from("bin/"));
    }

    #[test]
    fn test_combined_inputs() {
        let args = parse(["mycel", "-i", "x.c", "y.c", "z.c", "-o", "obj/"]);
        assert_eq!(
            args.input,
            vec![
                PathBuf::from("x.c"),
                PathBuf::from("y.c"),
                PathBuf::from("z.c")
            ]
        );
        assert_eq!(args.out, PathBuf::from("obj/"));
    }
}
