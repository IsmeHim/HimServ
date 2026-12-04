use serde::Serialize;
use std::net::TcpListener;

#[derive(Debug, Clone, Serialize)]
pub struct PortCheckResult {
    pub port: u16,
    pub service: String,
    pub available: bool,
    pub message: String,
}

/// Checks whether a TCP port is currently free on localhost (and wildcard for port 80).
pub fn is_port_available(port: u16) -> bool {
    let local_ok = TcpListener::bind(("127.0.0.1", port)).is_ok();
    if !local_ok {
        return false;
    }
    if port == 80 {
        return TcpListener::bind(("0.0.0.0", port)).is_ok();
    }
    true
}

/// Validates all required ports for a specific service before starting it.
pub fn check_service_ports(service_id: &str) -> Result<(), String> {
    let checks: &[(&str, u16)] = match service_id {
        "apache" => &[("Apache HTTP", 80)],
        "mysql" => &[("MySQL", 3306)],
        "mailpit" => &[("Mailpit SMTP", 1025), ("Mailpit Web UI", 8025)],
        _ => return Err(format!("ไม่รู้จัก Service: {}", service_id)),
    };

    for (label, port) in checks {
        if !is_port_available(*port) {
            return Err(format!(
                "พอร์ต {} ({}) ไม่ว่าง — มีโปรแกรมอื่นใช้งานอยู่ กรุณาปิดโปรแกรมที่ใช้พอร์ต {} ก่อนเริ่มทำงาน",
                port, label, port
            ));
        }
    }

    Ok(())
}

/// Returns availability status for all HimServ default ports.
pub fn check_all_ports() -> Vec<PortCheckResult> {
    let ports = [
        (80, "Apache"),
        (3306, "MySQL"),
        (1025, "Mailpit SMTP"),
        (8025, "Mailpit Web UI"),
    ];

    ports
        .into_iter()
        .map(|(port, service)| {
            let available = is_port_available(port);
            let message = if available {
                format!("พอร์ต {} พร้อมใช้งาน", port)
            } else {
                format!("พอร์ต {} ถูกใช้งานอยู่", port)
            };
            PortCheckResult {
                port,
                service: service.to_string(),
                available,
                message,
            }
        })
        .collect()
}
