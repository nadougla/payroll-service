use ports::{
    execution_sink::ExecutionSinkPort,
    result_sink::{ResultArtifact, ResultSinkPort},
    template_source::TemplateSourcePort,
};

#[derive(Debug, Clone)]
pub struct RunConfig {
    pub run_id: String,
    pub result_filename: String,
}

impl RunConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.run_id.trim().is_empty() {
            return Err("run_id must not be empty".to_string());
        }
        if self.result_filename.trim().is_empty() {
            return Err("result_filename must not be empty".to_string());
        }
        Ok(())
    }
}

pub fn run_demo(
    cfg: &RunConfig,
    template_source: &dyn TemplateSourcePort,
    meta: &mut dyn ExecutionSinkPort,
    result_sink: &mut dyn ResultSinkPort,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    cfg.validate().map_err(|e| format!("invalid RunConfig: {e}"))?;

    meta.emit(&format!("demo: starting run_id={}", cfg.run_id))?;
    meta.emit("demo: loading template")?;

    let mut template = template_source.load_template()?;

    // Sort columns by index (so header order is deterministic)
    template.columns.sort_by_key(|c| c.index);

    // Build CSV header from template column names
    let header = template
        .columns
        .iter()
        .map(|c| c.name.as_str())
        .collect::<Vec<_>>()
        .join(",");

    meta.emit(&format!(
        "demo: template loaded ({} columns)",
        template.columns.len()
    ))?;

    // Minimal demo rows
    let rows = "123,8\n456,10\n";

    let csv = format!("{header}\n{rows}");
    let artifact = ResultArtifact {
        filename: cfg.result_filename.clone(),
        bytes: csv.into_bytes(),
    };

    meta.emit("demo: writing result")?;
    result_sink.write_result(&artifact)?;

    meta.emit("demo: finished")?;
    Ok(())
}
