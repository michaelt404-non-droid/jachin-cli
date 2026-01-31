use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use crossbeam_channel::Sender;

use crate::types::SerialLine;

/// Background thread that reads from a serial port and sends lines over a channel.
pub struct ReaderThread {
    stop_flag: Arc<AtomicBool>,
    thread_handle: Option<std::thread::JoinHandle<()>>,
}

impl ReaderThread {
    /// Spawn a reader thread that reads from `port` and sends `SerialLine`s to `tx`.
    pub fn spawn(mut port: Box<dyn serialport::SerialPort>, tx: Sender<SerialLine>) -> Self {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_clone = stop_flag.clone();

        let _ = port.set_timeout(Duration::from_millis(50));

        let thread_handle = std::thread::spawn(move || {
            let mut read_buf = [0u8; 4096];
            let mut line_buf: Vec<u8> = Vec::with_capacity(1024);

            while !stop_clone.load(Ordering::Relaxed) {
                match port.read(&mut read_buf) {
                    Ok(n) if n > 0 => {
                        let now = Utc::now();
                        let timestamp = now.timestamp();
                        let timestamp_ms = now.timestamp_subsec_millis();

                        for &byte in &read_buf[..n] {
                            if byte == b'\n' {
                                let line = SerialLine {
                                    data: std::mem::take(&mut line_buf),
                                    timestamp,
                                    timestamp_ms,
                                };
                                if tx.send(line).is_err() {
                                    return; // receiver dropped
                                }
                            } else if byte != b'\r' {
                                line_buf.push(byte);
                            }
                        }
                    }
                    Ok(_) => {}
                    Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => {
                        // Flush partial line on timeout
                        if !line_buf.is_empty() {
                            let now = Utc::now();
                            let line = SerialLine {
                                data: std::mem::take(&mut line_buf),
                                timestamp: now.timestamp(),
                                timestamp_ms: now.timestamp_subsec_millis(),
                            };
                            if tx.send(line).is_err() {
                                return;
                            }
                        }
                    }
                    Err(_) => {
                        break;
                    }
                }
            }

            // Flush remaining data
            if !line_buf.is_empty() {
                let now = Utc::now();
                let line = SerialLine {
                    data: line_buf,
                    timestamp: now.timestamp(),
                    timestamp_ms: now.timestamp_subsec_millis(),
                };
                let _ = tx.send(line);
            }
        });

        Self {
            stop_flag,
            thread_handle: Some(thread_handle),
        }
    }

    /// Signal the reader thread to stop and wait for it to finish.
    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(handle) = self.thread_handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for ReaderThread {
    fn drop(&mut self) {
        self.stop();
    }
}
