use std::error::Error;

pub struct ResultArtifact {
    pub filename: String,
    pub bytes: Vec<u8>,
}

pub trait ResultSinkPort {
    fn write_result(&mut self, artifact: &ResultArtifact)
        -> Result<(), Box<dyn Error + Send + Sync>>;
}
