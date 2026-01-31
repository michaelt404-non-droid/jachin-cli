use thiserror::Error;

#[derive(Error, Debug)]
pub enum SerialError {
    #[error("Failed to open port '{port}': {source}")]
    OpenPort {
        port: String,
        source: serialport::Error,
    },

    #[error("Failed to clone port: {0}")]
    ClonePort(serialport::Error),

    #[error("Failed to list ports: {0}")]
    ListPorts(serialport::Error),

    #[error("Write failed: {0}")]
    Write(#[from] std::io::Error),

    #[error("Not connected")]
    NotConnected,

    #[error("Failed to set DTR: {0}")]
    SetDtr(serialport::Error),

    #[error("Failed to set RTS: {0}")]
    SetRts(serialport::Error),
}

pub type Result<T> = std::result::Result<T, SerialError>;
