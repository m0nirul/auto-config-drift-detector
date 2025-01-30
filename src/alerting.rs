use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Alert {
    pub message: String,
    pub severity: Severity,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

pub fn send_alert(alert: Alert) {
    // Logic to send alert
    println!("Sending alert: {}", alert.message);
}