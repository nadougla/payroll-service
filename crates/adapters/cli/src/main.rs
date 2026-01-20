use clap::Parser;
use std::{path::PathBuf, process};

use wiring::{MetaSinkChoice, ResultSinkChoice, RunConfig, run_with_sinks};

#[derive(Parser)]
#[command(name = "Pay Data Processor")]
#[command(version = "1.0")]
#[command(about = "Process Source Data to specific output pay  data", long_about = None)]
struct Cli {
    #[arg(short = 'i', long)]
    run_id: String,

    #[arg(short, long)]
    template: PathBuf,

    #[arg(short, long)]
    result_filename: String,

    #[arg(short, long)]
    meta: MetaSinkChoice,

    #[arg(short = 'o', long)]
    result: ResultSinkChoice,
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let cli = Cli::parse();

    let cfg: RunConfig = RunConfig {
        run_id: String::from(&cli.run_id),
        result_filename: String::from(cli.result_filename),
    };

    run_with_sinks(cfg, cli.template, cli.meta, cli.result)?;

    Ok(())
}
