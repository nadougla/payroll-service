use ports::result_sink::{ResultArtifact, ResultSinkPort};
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

pub struct FsResultSink {
    out_dir: PathBuf,
}

impl FsResultSink {
    pub fn new(out_dir: PathBuf) -> Self {
        Self { out_dir }
    }

    fn ensure_dir(dir: &Path) -> Result<(), Box<dyn Error + Send + Sync>> {
        fs::create_dir_all(dir)?;
        Ok(())
    }
}

impl ResultSinkPort for FsResultSink {
    fn write_result(&mut self, artifact: &ResultArtifact) -> Result<(), Box<dyn Error + Send + Sync>> {
        Self::ensure_dir(&self.out_dir)?;
        let path = self.out_dir.join(&artifact.filename);
        fs::write(path, &artifact.bytes)?;
        Ok(())
    }
}
