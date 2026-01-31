use dialoguer::{Input, Select};

pub struct InteractiveResult {
    pub template: String,
    pub project_name: String,
    pub board: Option<String>,
}

const TEMPLATES: &[(&str, &str)] = &[
    ("arduino", "Arduino sketch project"),
    ("esp-idf", "ESP-IDF project (ESP32)"),
    ("platformio", "PlatformIO project"),
    ("tauri-svelte", "Tauri + Svelte desktop app"),
];

pub fn run_interactive() -> Result<InteractiveResult, Box<dyn std::error::Error>> {
    let items: Vec<String> = TEMPLATES
        .iter()
        .map(|(name, desc)| format!("{name}  —  {desc}"))
        .collect();

    let selection = Select::new()
        .with_prompt("Select a template")
        .items(&items)
        .default(0)
        .interact()?;

    let template = TEMPLATES[selection].0.to_string();

    let project_name: String = Input::new()
        .with_prompt("Project name")
        .interact_text()?;

    let board = if template == "platformio" || template == "esp-idf" {
        let board: String = Input::new()
            .with_prompt("Board (e.g. esp32, uno, teensy40)")
            .default("esp32".to_string())
            .interact_text()?;
        Some(board)
    } else {
        None
    };

    Ok(InteractiveResult {
        template,
        project_name,
        board,
    })
}
