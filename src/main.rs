
use clap::Parser;
use log::error;
use mycelc::cli::{gather_inputs, setup_logger, Args};
use std::path::Path;
use std::process;

fn main() {
    let args = Args::parse();

    // initialize logger
    if let Err(e) = setup_logger(args.log_level.into(), Path::new(&args.log_file)) {
        eprintln!("Failed to initialize logger: {:?}", e);
        process::exit(1);
    }

    // Merge inputs from `-i` and bare positional files
    let inputs = gather_inputs(&args);

    if inputs.is_empty() {
        error!("No input files provided. Usage examples:");
        error!("  mycel a.c");
        error!("  mycel a.c b.c");
        error!("  mycel -i a.c b.c");
        error!("  mycel a.c -o build/output");
        process::exit(2);
    }

    // For demonstration: print what we'd compile
    error!("Log level: {}", args.log_level);
    log::info!("Output path: {:?}", args.out);
    log::info!("Inputs ({}):", inputs.len());
    for p in &inputs {
        log::info!("  - {:?}", p);
    }

    // TODO: call compiler pipeline here (parse -> lower -> codegen -> write to args.out)
    // For now just a placeholder
    println!("Would compile {} files into {:?}", inputs.len(), args.out);
}
