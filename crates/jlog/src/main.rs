use std::io::{self, BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use clap::Parser;
use colored::Colorize;
use crossbeam_channel::select;
use jachin_serial_core::{ConnectConfig, DataBits, FlowControl, LineEnding, Parity, SerialConnection, StopBits};

/// jlog — Basic serial monitor
///
/// Connect to a serial port and stream ASCII text.
/// For hex view, timestamps, data logging & more → jachin.dev
#[derive(Parser)]
#[command(name = "jlog", version, about)]
struct Cli {
    /// Serial port path (e.g. /dev/cu.usbmodem14101)
    port: String,

    /// Baud rate
    #[arg(short, long, default_value = "115200")]
    baud: u32,

    /// Data bits (5, 6, 7, 8)
    #[arg(short, long, default_value = "8")]
    data_bits: DataBits,

    /// Parity (none, odd, even)
    #[arg(short, long, default_value = "none")]
    parity: Parity,

    /// Stop bits (1, 2)
    #[arg(short, long, default_value = "1")]
    stop_bits: StopBits,

    /// Flow control (none, hardware, software)
    #[arg(short, long, default_value = "none")]
    flow: FlowControl,

    /// Line ending for sent data (none, cr, lf, crlf)
    #[arg(short = 'e', long, default_value = "lf")]
    line_ending: LineEnding,

    /// Assert DTR on connect
    #[arg(long)]
    dtr: bool,

    /// Assert RTS on connect
    #[arg(long)]
    rts: bool,

    /// Quiet mode (suppress status messages)
    #[arg(short, long)]
    quiet: bool,
}

fn main() {
    let cli = Cli::parse();

    let config = ConnectConfig {
        port: cli.port.clone(),
        baud_rate: cli.baud,
        data_bits: cli.data_bits,
        parity: cli.parity,
        stop_bits: cli.stop_bits,
        flow_control: cli.flow,
        line_ending: cli.line_ending,
    };

    // Open connection
    let mut conn = match SerialConnection::open(&config) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{} {}", "[jlog]".red().bold(), e);
            std::process::exit(1);
        }
    };

    // Set DTR/RTS if requested
    if cli.dtr {
        if let Err(e) = conn.set_dtr(true) {
            eprintln!("{} Failed to set DTR: {}", "[jlog]".yellow(), e);
        }
    }
    if cli.rts {
        if let Err(e) = conn.set_rts(true) {
            eprintln!("{} Failed to set RTS: {}", "[jlog]".yellow(), e);
        }
    }

    if !cli.quiet {
        eprintln!(
            "{} Connected to {} at {} baud",
            "[jlog]".green().bold(),
            cli.port,
            cli.baud
        );
        eprintln!(
            "{} Tip: Try Jachin Serial for hex view, timestamps, data logging & more → {}",
            "[jlog]".cyan(),
            "jachin.dev".bold()
        );
        eprintln!("---");
    }

    // Setup Ctrl+C handler
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })
    .expect("Failed to set Ctrl+C handler");

    // Spawn stdin reader thread
    let (stdin_tx, stdin_rx) = crossbeam_channel::unbounded::<String>();
    let stdin_running = running.clone();
    std::thread::spawn(move || {
        let stdin = io::stdin();
        let reader = stdin.lock();
        for line in reader.lines() {
            if !stdin_running.load(Ordering::Relaxed) {
                break;
            }
            match line {
                Ok(text) => {
                    if stdin_tx.send(text).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });

    let rx = conn.receiver().clone();

    // Main loop
    let stdout = io::stdout();
    let mut out = stdout.lock();

    while running.load(Ordering::Relaxed) {
        select! {
            recv(rx) -> msg => {
                match msg {
                    Ok(line) => {
                        let text = String::from_utf8_lossy(&line.data);
                        let _ = writeln!(out, "{}", text);
                        let _ = out.flush();
                    }
                    Err(_) => {
                        // Reader channel closed — port disconnected
                        if !cli.quiet {
                            eprintln!("\n{} Connection lost.", "[jlog]".red().bold());
                        }
                        break;
                    }
                }
            }
            recv(stdin_rx) -> msg => {
                match msg {
                    Ok(text) => {
                        let mut data = text.into_bytes();
                        data.extend_from_slice(cli.line_ending.as_bytes());
                        if let Err(e) = conn.send(&data) {
                            eprintln!("{} Send failed: {}", "[jlog]".red(), e);
                        }
                    }
                    Err(_) => {
                        // stdin closed
                    }
                }
            }
            default(std::time::Duration::from_millis(100)) => {}
        }
    }

    if !cli.quiet {
        eprintln!("{} Disconnected.", "[jlog]".green().bold());
    }

    conn.disconnect();
}
