use std::io::Write;
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender};

use crate::error::{Result, SerialError};
use crate::reader::ReaderThread;
use crate::types::{ConnectConfig, SerialLine};

/// A serial port connection with a background reader thread.
pub struct SerialConnection {
    port: Box<dyn serialport::SerialPort>,
    reader: ReaderThread,
    rx: Receiver<SerialLine>,
}

impl SerialConnection {
    /// Open a serial connection with the given config.
    pub fn open(config: &ConnectConfig) -> Result<Self> {
        let port = serialport::new(&config.port, config.baud_rate)
            .data_bits(config.data_bits.to_serialport())
            .parity(config.parity.to_serialport())
            .stop_bits(config.stop_bits.to_serialport())
            .flow_control(config.flow_control.to_serialport())
            .timeout(Duration::from_millis(50))
            .open()
            .map_err(|e| SerialError::OpenPort {
                port: config.port.clone(),
                source: e,
            })?;

        let reader_port = port.try_clone().map_err(SerialError::ClonePort)?;
        let (tx, rx): (Sender<SerialLine>, Receiver<SerialLine>) = crossbeam_channel::unbounded();
        let reader = ReaderThread::spawn(reader_port, tx);

        Ok(Self { port, reader, rx })
    }

    /// Send raw bytes to the serial port.
    pub fn send(&mut self, data: &[u8]) -> Result<()> {
        self.port.write_all(data)?;
        self.port.flush()?;
        Ok(())
    }

    /// Set DTR (Data Terminal Ready) signal.
    pub fn set_dtr(&mut self, level: bool) -> Result<()> {
        self.port
            .write_data_terminal_ready(level)
            .map_err(SerialError::SetDtr)
    }

    /// Set RTS (Request To Send) signal.
    pub fn set_rts(&mut self, level: bool) -> Result<()> {
        self.port
            .write_request_to_send(level)
            .map_err(SerialError::SetRts)
    }

    /// Get a reference to the receiver channel for incoming serial lines.
    pub fn receiver(&self) -> &Receiver<SerialLine> {
        &self.rx
    }

    /// Gracefully disconnect: stop the reader thread.
    pub fn disconnect(mut self) {
        self.reader.stop();
    }
}
