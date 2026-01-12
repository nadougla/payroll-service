use std::error::Error;

pub trait ExecutionSinkPort {
    fn emit(&mut self, msg: &str) -> Result<(), Box<dyn Error + Send + Sync>>;
}
