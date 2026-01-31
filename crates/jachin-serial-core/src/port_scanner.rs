use crate::error::{Result, SerialError};
use crate::types::{PortInfo, PortType};

/// Scan for available serial ports and return info about each.
pub fn scan_ports() -> Result<Vec<PortInfo>> {
    let ports = serialport::available_ports().map_err(SerialError::ListPorts)?;

    Ok(ports
        .into_iter()
        .map(|p| {
            let (port_type, vid, pid, manufacturer, product, serial_number) = match &p.port_type {
                serialport::SerialPortType::UsbPort(usb) => (
                    PortType::Usb,
                    Some(usb.vid),
                    Some(usb.pid),
                    usb.manufacturer.clone(),
                    usb.product.clone(),
                    usb.serial_number.clone(),
                ),
                serialport::SerialPortType::BluetoothPort => {
                    (PortType::Bluetooth, None, None, None, None, None)
                }
                serialport::SerialPortType::PciPort => {
                    (PortType::Pci, None, None, None, None, None)
                }
                serialport::SerialPortType::Unknown => {
                    (PortType::Unknown, None, None, None, None, None)
                }
            };

            PortInfo {
                name: p.port_name,
                port_type,
                vid,
                pid,
                manufacturer,
                product,
                serial_number,
            }
        })
        .collect())
}
