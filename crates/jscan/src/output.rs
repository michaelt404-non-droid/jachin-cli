use comfy_table::{modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL, Table, ContentArrangement};
use jachin_serial_core::types::{PortInfo, PortType};

pub fn print_table(ports: &[PortInfo]) {
    if ports.is_empty() {
        eprintln!("No serial ports found.");
        return;
    }

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec!["Port", "Type", "VID", "PID", "Product", "Manufacturer"]);

    for port in ports {
        table.add_row(vec![
            port.name.clone(),
            port.port_type.to_string(),
            port.vid.map(|v| format!("{:04X}", v)).unwrap_or_default(),
            port.pid.map(|v| format!("{:04X}", v)).unwrap_or_default(),
            port.product.clone().unwrap_or_default(),
            port.manufacturer.clone().unwrap_or_default(),
        ]);
    }

    println!("{table}");
}

pub fn print_json(ports: &[PortInfo]) {
    let json = serde_json::to_string_pretty(ports).expect("Failed to serialize ports");
    println!("{json}");
}

pub fn print_table_verbose(ports: &[PortInfo]) {
    if ports.is_empty() {
        eprintln!("No serial ports found.");
        return;
    }

    for (i, port) in ports.iter().enumerate() {
        if i > 0 {
            println!();
        }
        println!("Port:         {}", port.name);
        println!("Type:         {}", port.port_type);
        if let Some(vid) = port.vid {
            println!("VID:          {:04X}", vid);
        }
        if let Some(pid) = port.pid {
            println!("PID:          {:04X}", pid);
        }
        if let Some(ref product) = port.product {
            println!("Product:      {}", product);
        }
        if let Some(ref manufacturer) = port.manufacturer {
            println!("Manufacturer: {}", manufacturer);
        }
        if let Some(ref serial) = port.serial_number {
            println!("Serial:       {}", serial);
        }
    }

    println!("\n{} port(s) found.", ports.len());
}

pub fn filter_usb_only(ports: Vec<PortInfo>) -> Vec<PortInfo> {
    ports
        .into_iter()
        .filter(|p| p.port_type == PortType::Usb)
        .collect()
}
