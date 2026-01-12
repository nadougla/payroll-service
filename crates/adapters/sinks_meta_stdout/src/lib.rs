use ports::execution_sink::ExecutionSinkPort;
use std::error::Error;

pub struct StdoutSink;

impl StdoutSink {
    pub fn new() -> Self {
        Self
    }
}

impl ExecutionSinkPort for StdoutSink {
    fn emit(&mut self, msg: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
        println!("{msg}");
        Ok(())
    }
}
