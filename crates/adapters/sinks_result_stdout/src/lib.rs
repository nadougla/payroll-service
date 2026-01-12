use ports::result_sink::{ResultArtifact, ResultSinkPort};
use std::error::Error;

pub struct StdoutResultSink;

impl StdoutResultSink {
    pub fn new() -> Self {
        Self
    }
}

impl ResultSinkPort for StdoutResultSink {
    fn write_result(&mut self, artifact: &ResultArtifact) -> Result<(), Box<dyn Error + Send + Sync>> {
        println!("--- result: {} ({} bytes) ---", artifact.filename, artifact.bytes.len());
        // For now: assume UTF-8 output (fine for CSV/JSON prototypes).
        // If it's not UTF-8, we’ll print lossy.
        let s = String::from_utf8_lossy(&artifact.bytes);
        print!("{s}");
        if !s.ends_with('\n') {
            println!();
        }
        Ok(())
    }
}
