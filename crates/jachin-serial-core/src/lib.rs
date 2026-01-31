pub mod connection;
pub mod error;
pub mod port_scanner;
pub mod reader;
pub mod types;

pub use connection::SerialConnection;
pub use error::SerialError;
pub use port_scanner::scan_ports;
pub use types::*;
