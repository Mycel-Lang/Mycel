use clap::Parser;
use log::error;
use mycelc::cli::{Args, gather_inputs, setup_logger};
use mycelc::mon::resolver::Resolver;
use std::path::Path;
use std::process;

fn main() -> miette::Result<()> {
    let args = Args::parse();

    if let Err(e) = setup_logger(args.log_level.into(), Path::new(&args.log_file)) {
        eprintln!("Failed to initialize logger: {:?}", e);
        process::exit(1);
    }

    let inputs = gather_inputs(&args);

    if inputs.is_empty() {
        error!("No input files provided. Usage examples:");
        error!("  mycelc a.mon");
        error!("  mycelc -i a.mon b.mon");
        process::exit(2);
    }

    for root_file in &inputs {
        log::info!("Resolving: {:?}", root_file);

        let mut resolver = Resolver::new();
        match resolver.resolve(root_file) {
            Ok(doc) => {
                println!("Successfully resolved document {:#?} :\n{:#?}", root_file,  doc);
            }
            Err(e) => {
                let report: miette::Report = e.into();
                eprintln!("{:?}", report);
                process::exit(1);
            }
        }
    }
    Ok(())
}
