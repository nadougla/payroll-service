pub use application::RunConfig;

use std::{error::Error, path::PathBuf};

use application::run_demo;
use ports::execution_sink::ExecutionSinkPort;
use ports::result_sink::ResultSinkPort;

use sinks_meta_file::FileSink;
use sinks_meta_stdout::StdoutSink;

use sinks_result_fs::FsResultSink;
use sinks_result_stdout::StdoutResultSink;

use template_fs::FsTemplateSource;

pub enum MetaSinkChoice {
    Stdout,
    File { path: PathBuf },
}

pub enum ResultSinkChoice {
    Stdout,
    Fs { out_dir: PathBuf },
}

pub fn run_with_sinks(
    cfg: RunConfig,
    template_path: PathBuf,
    meta_choice: MetaSinkChoice,
    result_choice: ResultSinkChoice,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let template_source = FsTemplateSource::new(template_path);

    let mut meta: Box<dyn ExecutionSinkPort> = match meta_choice {
        MetaSinkChoice::Stdout => Box::new(StdoutSink::new()),
        MetaSinkChoice::File { path } => Box::new(FileSink::new(path)),
    };

    let mut result: Box<dyn ResultSinkPort> = match result_choice {
        ResultSinkChoice::Stdout => Box::new(StdoutResultSink::new()),
        ResultSinkChoice::Fs { out_dir } => Box::new(FsResultSink::new(out_dir)),
    };

    run_demo(&cfg, &template_source, meta.as_mut(), result.as_mut())
}
