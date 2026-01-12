use std::error::Error;

#[derive(Debug, Clone)]
pub struct TemplateColumn {
    pub index: u32,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct TemplateDefinition {
    pub columns: Vec<TemplateColumn>,
}

pub trait TemplateSourcePort {
    fn load_template(&self) -> Result<TemplateDefinition, Box<dyn Error + Send + Sync>>;
}
