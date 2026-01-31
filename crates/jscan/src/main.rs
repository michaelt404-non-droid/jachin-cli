mod output;

use std::collections::HashSet;

use clap::Parser;
use colored::Colorize;
use jachin_serial_core::scan_ports;

/// jscan — Serial port scanner
///
/// List available serial ports with USB device info.
/// Free tool from Jachin Tools — jachin.dev
#[derive(Parser)]
#[command(name = "jscan", version, about)]
struct Cli {
    /// Output as JSON
    #[arg(long)]
    json: bool,

    /// Show only USB ports
    #[arg(long)]
    usb_only: bool,

    /// Watch for port changes (rescan periodically)
    #[arg(long)]
    watch: bool,

    /// Watch interval in seconds (default: 2)
    #[arg(long, default_value = "2")]
    watch_interval: f64,

    /// Verbose output (detailed info per port)
    #[arg(short, long)]
    verbose: bool,
}

fn main() {
    let cli = Cli::parse();

    if cli.watch {
        run_watch(&cli);
    } else {
        run_once(&cli);
    }
}

fn run_once(cli: &Cli) {
    match scan_ports() {
        Ok(mut ports) => {
            if cli.usb_only {
                ports = output::filter_usb_only(ports);
            }
            if cli.json {
                output::print_json(&ports);
            } else if cli.verbose {
                output::print_table_verbose(&ports);
            } else {
                output::print_table(&ports);
            }
        }
        Err(e) => {
            eprintln!("{} {}", "error:".red().bold(), e);
            std::process::exit(1);
        }
    }
}

fn run_watch(cli: &Cli) {
    let interval = std::time::Duration::from_secs_f64(cli.watch_interval);
    let mut known_ports: HashSet<String> = HashSet::new();
    let mut first = true;

    loop {
        // Clear screen
        print!("\x1B[2J\x1B[1;1H");

        match scan_ports() {
            Ok(mut ports) => {
                if cli.usb_only {
                    ports = output::filter_usb_only(ports);
                }

                let current_ports: HashSet<String> =
                    ports.iter().map(|p| p.name.clone()).collect();

                if !first {
                    // Detect added/removed
                    for name in current_ports.difference(&known_ports) {
                        eprintln!("{} {}", "+".green().bold(), name);
                    }
                    for name in known_ports.difference(&current_ports) {
                        eprintln!("{} {}", "-".red().bold(), name);
                    }
                }

                known_ports = current_ports;
                first = false;

                if cli.json {
                    output::print_json(&ports);
                } else if cli.verbose {
                    output::print_table_verbose(&ports);
                } else {
                    output::print_table(&ports);
                }

                eprintln!(
                    "\n{}",
                    format!(
                        "Watching every {}s — press Ctrl+C to stop",
                        cli.watch_interval
                    )
                    .dimmed()
                );
            }
            Err(e) => {
                eprintln!("{} {}", "error:".red().bold(), e);
            }
        }

        std::thread::sleep(interval);
    }
}
