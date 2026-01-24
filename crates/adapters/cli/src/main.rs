use clap::{Args, Parser, Subcommand};
use std::path::{Path, PathBuf};

use wiring::{MetaSinkChoice, ResultSinkChoice, RunConfig, run_with_sinks};

#[derive(Parser)]
#[command(name = "Pay Data Processor")]
#[command(version = "1.0")]
#[command(
    about = "Process Source Data to specific output pay data",
    long_about = "This is a long about message all about running the pay data processor."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    #[command(
        about = "Execute a payroll export run",
        long_about = "Execute a full payroll export run using the provided template, sinks, and run identifier."
    )]
    Run(RunArgs),

    #[command(
        about = "Validate parameters",
        long_about = "Validate the parameters provided for a payroll export run."
    )]
    Validate(CommonArgs),
}

#[derive(Args)]
struct RunArgs {
    #[arg(short = 'i', long)]
    run_id: String,

    #[arg(short, long = "result-name")]
    result_filename: String,

    #[command(flatten)]
    common: CommonArgs,
}

#[derive(Args)]
struct CommonArgs {
    #[arg(short, long)]
    template: PathBuf,

    #[arg(short, long)]
    meta: MetaSinkChoice,

    #[arg(short = 'o', long)]
    result: ResultSinkChoice,
}

fn validate_template(template: &Path) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if !template.exists() {
        return Err("Template file does not exist".into());
    }

    //Check if the template file is a valid file
    if !template.is_file() {
        return Err("Template file is not a valid file".into());
    }

    Ok(())
}

fn validate_meta_sink(
    meta_sink: &MetaSinkChoice,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    match meta_sink {
        MetaSinkChoice::Stdout => Ok(()),
        MetaSinkChoice::File { path } => match validate_file_path(path) {
            Ok(_) => Ok(()),
            Err(e) => Err(e),
        },
    }
}

fn validate_result_sink(
    result_sink: &ResultSinkChoice,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    match result_sink {
        ResultSinkChoice::Stdout => Ok(()),
        ResultSinkChoice::Fs { out_dir } => match validate_output_dir(out_dir) {
            Ok(_) => Ok(()),
            Err(e) => Err(e),
        },
    }
}

fn validate_file_path(path: &Path) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let parent = path.parent().unwrap_or(Path::new("."));

    if parent.exists() && !parent.is_dir() {
        return Err("Parent path exists but is not a directory".into());
    }

    if !parent.exists() {
        std::fs::create_dir_all(parent)?;
    }

    if path.exists() && !path.is_file() {
        return Err("Path exists but is not a file".into());
    }

    Ok(())
}

fn validate_output_dir(dir: &Path) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if dir.exists() {
        if !dir.is_dir() {
            return Err("Result path exists but is not a directory".into());
        }
    } else {
        std::fs::create_dir_all(dir)?;
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Run(run_args) => {
            let cfg: RunConfig = RunConfig {
                run_id: String::from(&run_args.run_id),
                result_filename: String::from(&run_args.result_filename),
            };

            run_with_sinks(
                cfg,
                run_args.common.template.clone(),
                run_args.common.meta.clone(),
                run_args.common.result.clone(),
            )?;
        }
        Commands::Validate(run_args) => {
            let mut failed = false;
            println!("Validating template...");
            if let Err(e) = validate_template(&run_args.template) {
                eprintln!("✖ Template invalid: {e}");
                failed = true;
                //return Err(e);
            } else {
                println!("✔ Template valid");
            }

            println!("Validating meta sink...");
            if let Err(e) = validate_meta_sink(&run_args.meta) {
                eprintln!("✖ Meta sink invalid: {e}");
                failed = true;
                //return Err(e);
            } else {
                println!("✔ Meta sink valid");
            }

            println!("Validating result sink...");
            if let Err(e) = validate_result_sink(&run_args.result) {
                eprintln!("✖ Result sink invalid: {e}");
                failed = true;
                //return Err(e);
            } else {
                println!("✔ Result sink valid");
            }

            if failed {
                println!("Validation failed.");
                return Err("Validation failed".into());
            } else {
                println!("Validation succeeded.");
            }
        }
    }

    Ok(())
}
