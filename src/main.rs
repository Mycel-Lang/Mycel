use clap::{Parser, ValueEnum};
use log::LevelFilter;
use std::fmt::Display;
use std::time::{SystemTime, UNIX_EPOCH};
use chrono::Local;

/// Enum of possible log levels (for clap)
#[derive(Copy, Clone, Debug, ValueEnum)]
enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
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
        let str: &str = match self {
            LogLevel::Error => "Error".into(),
            LogLevel::Warn => "Warn".into(),
            LogLevel::Info => "Info".into(),
            LogLevel::Debug => "Debug".into(),
            LogLevel::Trace => "Trace".into(),
        };
        write!(f, "{}", str)
    }
}
#[derive(Parser, Debug)]
#[command(name = "Mycel Compiler", version = "0.0.1")]
#[command(about = "Compiler for .mycel and .mon files")]
#[command(long_about = "WIP")]
struct Args {
    /// Set the log level (error, warn, info, debug, trace)
    #[arg(short, long, default_value_t = LogLevel::Info)]
    log_level: LogLevel,

    /// Example extra args
    #[arg(short, long, default_value_t = 1)]
    count: u32,

    #[arg(short, long, default_value = "World")]
    name: String,
}

fn setup_logger(level: LevelFilter) -> Result<(), fern::InitError> {
    fern::Dispatch::new()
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
        .chain(fern::log_file("output.log")?)
        .apply()?;
    Ok(())
}

fn main() {
    let args = Args::parse();

    // Initialize logger with selected level
    setup_logger(args.log_level.into()).expect("Failed to initialize logger");

    for _ in 0..args.count {
        log::info!("Hello, {}!", args.name);
    }

    log::debug!("Debugging info...");
    log::warn!("This is a warning.");
    log::error!("This is an error.");
}
