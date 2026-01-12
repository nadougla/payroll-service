use ports::template_source::{TemplateColumn, TemplateDefinition, TemplateSourcePort};
use serde::Deserialize;
use std::{error::Error, fs, path::PathBuf};

#[derive(Debug, Deserialize)]
struct TemplateJson {
    columns: Vec<TemplateColumnJson>,
}

#[derive(Debug, Deserialize)]
struct TemplateColumnJson {
    index: u32,
    name: String,
}

pub struct FsTemplateSource {
    path: PathBuf,
}

impl FsTemplateSource {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl TemplateSourcePort for FsTemplateSource {
    fn load_template(&self) -> Result<TemplateDefinition, Box<dyn Error + Send + Sync>> {
        let s = fs::read_to_string(&self.path)?;
        let parsed: TemplateJson = serde_json::from_str(&s)?;

        Ok(TemplateDefinition {
            columns: parsed
                .columns
                .into_iter()
                .map(|c| TemplateColumn {
                    index: c.index,
                    name: c.name,
                })
                .collect(),
        })
    }
}
