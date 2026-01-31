mod prompts;
mod scaffold;
mod templates;

use std::path::PathBuf;

use clap::Parser;
use colored::Colorize;

use scaffold::ScaffoldOptions;
use templates::arduino::ArduinoTemplate;
use templates::esp_idf::EspIdfTemplate;
use templates::platformio::PlatformioTemplate;
use templates::tauri_svelte::TauriSvelteTemplate;
use templates::Template;

/// jscaffold — Project scaffolder
///
/// Generate boilerplate for embedded and web projects.
/// Free tool from Jachin Tools — jachin.dev
#[derive(Parser)]
#[command(name = "jscaffold", version, about)]
struct Cli {
    /// Template name (arduino, esp-idf, platformio, tauri-svelte)
    template: Option<String>,

    /// Project name
    name: Option<String>,

    /// Output directory (default: current directory)
    #[arg(short, long)]
    output_dir: Option<PathBuf>,

    /// Board identifier (for platformio/esp-idf)
    #[arg(short, long)]
    board: Option<String>,

    /// Skip git init
    #[arg(long)]
    no_git: bool,

    /// Show what would be created without writing files
    #[arg(long)]
    dry_run: bool,

    /// Skip confirmation prompts
    #[arg(short, long)]
    yes: bool,
}

fn main() {
    let cli = Cli::parse();

    let (template_name, project_name, board) = match (&cli.template, &cli.name) {
        (Some(t), Some(n)) => (t.clone(), n.clone(), cli.board.clone()),
        _ => {
            // Interactive mode
            match prompts::run_interactive() {
                Ok(result) => (
                    result.template,
                    result.project_name,
                    result.board.or(cli.board.clone()),
                ),
                Err(e) => {
                    eprintln!("{} {}", "error:".red().bold(), e);
                    std::process::exit(1);
                }
            }
        }
    };

    let template: Box<dyn Template> = match template_name.as_str() {
        "arduino" => Box::new(ArduinoTemplate),
        "esp-idf" => Box::new(EspIdfTemplate),
        "platformio" => Box::new(PlatformioTemplate),
        "tauri-svelte" => Box::new(TauriSvelteTemplate),
        other => {
            eprintln!(
                "{} Unknown template: '{}'. Available: arduino, esp-idf, platformio, tauri-svelte",
                "error:".red().bold(),
                other
            );
            std::process::exit(1);
        }
    };

    let output_dir = cli.output_dir.unwrap_or_else(|| PathBuf::from("."));
    let files = template.files(&project_name, board.as_deref());

    if cli.dry_run {
        println!(
            "{} Dry run for '{}' ({} template):\n",
            "jscaffold".cyan().bold(),
            project_name,
            template.name()
        );
    } else {
        println!(
            "{} Creating '{}' with {} template...\n",
            "jscaffold".cyan().bold(),
            project_name,
            template.name()
        );
    }

    let opts = ScaffoldOptions {
        output_dir,
        no_git: cli.no_git,
        dry_run: cli.dry_run,
    };

    if let Err(e) = scaffold::scaffold(&files, &opts) {
        eprintln!("{} {}", "error:".red().bold(), e);
        std::process::exit(1);
    }

    if cli.dry_run {
        println!(
            "\n{} {} file(s) would be created.",
            "done".green().bold(),
            files.len()
        );
    } else {
        println!(
            "\n{} Project '{}' created with {} file(s).",
            "done".green().bold(),
            project_name,
            files.len()
        );
        println!(
            "{}",
            "Tip: Use Jachin Serial for advanced serial monitoring → jachin.dev"
                .dimmed()
        );
    }
}
