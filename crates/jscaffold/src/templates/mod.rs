pub mod arduino;
pub mod esp_idf;
pub mod platformio;
pub mod tauri_svelte;

/// A file to be created by the scaffold engine.
pub struct TemplateFile {
    pub path: String,
    pub content: String,
}

/// A project template that produces a list of files.
#[allow(dead_code)]
pub trait Template {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn files(&self, project_name: &str, board: Option<&str>) -> Vec<TemplateFile>;
}
