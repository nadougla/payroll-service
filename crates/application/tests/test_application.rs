use std::error::Error;

use application::{RunConfig, run_demo};
use ports::{
    execution_sink::ExecutionSinkPort,
    result_sink::{ResultArtifact, ResultSinkPort},
    template_source::{TemplateColumn, TemplateDefinition, TemplateSourcePort},
};

/// Captures meta/events emitted by the application.
#[derive(Default)]
struct VecMetaSink {
    msgs: Vec<String>,
}

impl ExecutionSinkPort for VecMetaSink {
    fn emit(&mut self, msg: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
        self.msgs.push(msg.to_string());
        Ok(())
    }
}

/// Captures result artifacts written by the application.
#[derive(Default)]
struct CapturingResultSink {
    artifacts: Vec<ResultArtifact>,
}

impl ResultSinkPort for CapturingResultSink {
    fn write_result(
        &mut self,
        artifact: &ResultArtifact,
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        // Clone to preserve ownership since the trait uses a shared ref.
        self.artifacts.push(ResultArtifact {
            filename: artifact.filename.clone(),
            bytes: artifact.bytes.clone(),
        });
        Ok(())
    }
}

/// Simple deterministic template source.
struct StaticTemplateSource {
    template: TemplateDefinition,
}

impl StaticTemplateSource {
    fn new(columns: Vec<(u32, &str)>) -> Self {
        Self {
            template: TemplateDefinition {
                columns: columns
                    .into_iter()
                    .map(|(index, name)| TemplateColumn {
                        index,
                        name: name.to_string(),
                    })
                    .collect(),
            },
        }
    }
}

impl TemplateSourcePort for StaticTemplateSource {
    fn load_template(&self) -> Result<TemplateDefinition, Box<dyn Error + Send + Sync>> {
        Ok(self.template.clone())
    }
}

#[test]
fn run_demo_writes_csv_with_header_ordered_by_column_index() {
    // Arrange
    let cfg = RunConfig {
        run_id: "demo-run-1".to_string(),
        result_filename: "demo.csv".to_string(),
    };

    // Intentionally out of order to prove sorting by index.
    let template_source = StaticTemplateSource::new(vec![(1, "hours"), (0, "employee_id")]);

    let mut meta = VecMetaSink::default();
    let mut result_sink = CapturingResultSink::default();

    // Act
    run_demo(&cfg, &template_source, &mut meta, &mut result_sink).expect("run_demo should succeed");

    // Assert (result written)
    assert_eq!(
        result_sink.artifacts.len(),
        1,
        "expected exactly one result artifact"
    );

    let artifact = &result_sink.artifacts[0];
    assert_eq!(artifact.filename, "demo.csv");

    let csv = String::from_utf8(artifact.bytes.clone()).expect("result bytes should be UTF-8");
    let mut lines = csv.lines();

    let header = lines.next().expect("CSV should have a header line");
    assert_eq!(
        header, "employee_id,hours",
        "header should be derived from template in index order"
    );

    // Assert (meta emitted something sensible and deterministic enough)
    assert!(
        meta.msgs.iter().any(|m| m.contains("starting")),
        "expected a 'starting' meta message"
    );
    assert!(
        meta.msgs.iter().any(|m| m.contains("loading template")),
        "expected a 'loading template' meta message"
    );
    assert!(
        meta.msgs.iter().any(|m| m.contains("writing result")),
        "expected a 'writing result' meta message"
    );
    assert!(
        meta.msgs.iter().any(|m| m.contains("finished")),
        "expected a 'finished' meta message"
    );
}

#[test]
fn run_demo_rejects_empty_run_id() {
    // Arrange
    let cfg = RunConfig {
        run_id: "".to_string(),
        result_filename: "demo.csv".to_string(),
    };

    let template_source = StaticTemplateSource::new(vec![(0, "employee_id")]);
    let mut meta = VecMetaSink::default();
    let mut result_sink = CapturingResultSink::default();

    // Act
    let err = run_demo(&cfg, &template_source, &mut meta, &mut result_sink)
        .expect_err("run_demo should fail when run_id is empty");

    // Assert
    let msg = err.to_string();
    assert!(
        msg.contains("RunConfig") || msg.contains("run_id") || msg.contains("invalid"),
        "expected config validation error, got: {msg}"
    );
    assert_eq!(
        result_sink.artifacts.len(),
        0,
        "no result should be written on validation failure"
    );
}

#[test]
fn run_demo_rejects_empty_result_filename() {
    // Arrange
    let cfg = RunConfig {
        run_id: "demo-run-2".to_string(),
        result_filename: "".to_string(),
    };

    let template_source = StaticTemplateSource::new(vec![(0, "employee_id")]);
    let mut meta = VecMetaSink::default();
    let mut result_sink = CapturingResultSink::default();

    // Act
    let err = run_demo(&cfg, &template_source, &mut meta, &mut result_sink)
        .expect_err("run_demo should fail when result_filename is empty");

    // Assert
    let msg = err.to_string();
    assert!(
        msg.contains("result_filename") || msg.contains("invalid"),
        "expected config validation error, got: {msg}"
    );
    assert_eq!(
        result_sink.artifacts.len(),
        0,
        "no result should be written on validation failure"
    );
}
