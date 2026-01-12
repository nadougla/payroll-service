use std::{env, path::PathBuf, process};

use wiring::{run_with_sinks, MetaSinkChoice, ResultSinkChoice, RunConfig};

fn usage() {
    eprintln!("Usage:");
    eprintln!("  cli \\");
    eprintln!("    --run-id <id> \\");
    eprintln!("    --template <path> \\");
    eprintln!("    --result-file <name> \\");
    eprintln!("    --meta <stdout|file:PATH> \\");
    eprintln!("    --result <stdout|fs:DIR>");
    eprintln!();
    eprintln!("Examples:");
    eprintln!("  cli --run-id demo1 --template ./template.json --result-file demo.csv --meta stdout --result stdout");
    eprintln!("  cli --run-id demo1 --template ./template.json --result-file demo.csv --meta file:./run.log --result fs:./out");
}

fn parse_meta(s: &str) -> Result<MetaSinkChoice, String> {
    if s == "stdout" {
        return Ok(MetaSinkChoice::Stdout);
    }
    if let Some(rest) = s.strip_prefix("file:") {
        if rest.trim().is_empty() {
            return Err("meta sink file:PATH requires a path".to_string());
        }
        return Ok(MetaSinkChoice::File {
            path: PathBuf::from(rest),
        });
    }
    Err(format!("invalid meta sink: {s} (expected stdout or file:PATH)"))
}

fn parse_result(s: &str) -> Result<ResultSinkChoice, String> {
    if s == "stdout" {
        return Ok(ResultSinkChoice::Stdout);
    }
    if let Some(rest) = s.strip_prefix("fs:") {
        if rest.trim().is_empty() {
            return Err("result sink fs:DIR requires a directory".to_string());
        }
        return Ok(ResultSinkChoice::Fs {
            out_dir: PathBuf::from(rest),
        });
    }
    Err(format!("invalid result sink: {s} (expected stdout or fs:DIR)"))
}

fn main() {
    let mut args = env::args().skip(1);

    let mut run_id: Option<String> = None;
    let mut template_path: Option<PathBuf> = None;
    let mut result_file: Option<String> = None;
    let mut meta: Option<MetaSinkChoice> = None;
    let mut result: Option<ResultSinkChoice> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                usage();
                process::exit(0);
            }
            "--run-id" => {
                run_id = args.next();
                if run_id.is_none() {
                    eprintln!("Error: --run-id requires a value");
                    usage();
                    process::exit(2);
                }
            }
            "--template" => {
                let v = args.next().unwrap_or_else(|| {
                    eprintln!("Error: --template requires a value");
                    usage();
                    process::exit(2);
                });
                template_path = Some(PathBuf::from(v));
            }
            "--result-file" => {
                result_file = args.next();
                if result_file.is_none() {
                    eprintln!("Error: --result-file requires a value");
                    usage();
                    process::exit(2);
                }
            }
            "--meta" => {
                let v = args.next().unwrap_or_else(|| {
                    eprintln!("Error: --meta requires a value");
                    usage();
                    process::exit(2);
                });
                meta = Some(parse_meta(&v).unwrap_or_else(|e| {
                    eprintln!("Error: {e}");
                    usage();
                    process::exit(2);
                }));
            }
            "--result" => {
                let v = args.next().unwrap_or_else(|| {
                    eprintln!("Error: --result requires a value");
                    usage();
                    process::exit(2);
                });
                result = Some(parse_result(&v).unwrap_or_else(|e| {
                    eprintln!("Error: {e}");
                    usage();
                    process::exit(2);
                }));
            }
            other => {
                eprintln!("Error: unknown argument '{other}'");
                usage();
                process::exit(2);
            }
        }
    }

    let cfg = RunConfig {
        run_id: run_id.unwrap_or_else(|| {
            eprintln!("Error: missing --run-id");
            usage();
            process::exit(2);
        }),
        result_filename: result_file.unwrap_or_else(|| {
            eprintln!("Error: missing --result-file");
            usage();
            process::exit(2);
        }),
    };

    let template_path = template_path.unwrap_or_else(|| {
        eprintln!("Error: missing --template");
        usage();
        process::exit(2);
    });

    let meta = meta.unwrap_or_else(|| {
        eprintln!("Error: missing --meta");
        usage();
        process::exit(2);
    });

    let result = result.unwrap_or_else(|| {
        eprintln!("Error: missing --result");
        usage();
        process::exit(2);
    });

    if let Err(e) = run_with_sinks(cfg, template_path, meta, result) {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}
