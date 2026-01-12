use ports::execution_sink::ExecutionSinkPort;
use std::{error::Error, fs::OpenOptions, io::Write, path::PathBuf};

pub struct FileSink {
    path: PathBuf,
}

impl FileSink {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl ExecutionSinkPort for FileSink {
    fn emit(&mut self, msg: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;

        writeln!(f, "{msg}")?;
        Ok(())
    }
}
