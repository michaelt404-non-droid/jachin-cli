use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};

use crate::templates::TemplateFile;

pub struct ScaffoldOptions {
    pub output_dir: PathBuf,
    pub no_git: bool,
    pub dry_run: bool,
}

pub fn scaffold(
    files: &[TemplateFile],
    opts: &ScaffoldOptions,
) -> Result<(), Box<dyn std::error::Error>> {
    let style = ProgressStyle::default_bar()
        .template("{spinner:.green} [{bar:30.cyan/blue}] {pos}/{len} {msg}")
        .unwrap()
        .progress_chars("=> ");

    let pb = ProgressBar::new(files.len() as u64);
    pb.set_style(style);

    for file in files {
        let full_path = opts.output_dir.join(&file.path);
        pb.set_message(file.path.clone());

        if opts.dry_run {
            println!("  {} {}", "create".green(), full_path.display());
        } else {
            if let Some(parent) = full_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&full_path, &file.content)?;
        }

        pb.inc(1);
    }

    pb.finish_and_clear();

    if !opts.dry_run && !opts.no_git {
        // Determine project root directory (first path component of the first file)
        if let Some(first) = files.first() {
            let project_dir = opts.output_dir.join(
                Path::new(&first.path)
                    .components()
                    .next()
                    .map(|c| c.as_os_str())
                    .unwrap_or_default(),
            );
            if project_dir.is_dir() {
                let status = Command::new("git")
                    .arg("init")
                    .current_dir(&project_dir)
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status();

                match status {
                    Ok(s) if s.success() => {
                        println!("  {} git repository", "init".green());
                    }
                    _ => {
                        eprintln!(
                            "  {} Failed to initialize git repository",
                            "warn".yellow()
                        );
                    }
                }
            }
        }
    }

    Ok(())
}
