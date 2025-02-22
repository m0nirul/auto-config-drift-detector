use crate::config::AlertConfig;
use std::fmt;

pub struct Alert {
    pub message: String,
    pub level: AlertLevel,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AlertLevel {
    Info,
    Warning,
    Error,
}

impl Alert {
    pub fn new(message: &str, level: AlertLevel) -> Self {
        Alert {
            message: message.to_string(),
            level,
        }
    }
}

impl fmt::Display for Alert {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.level, self.message)
    }
}

pub fn send_alert(alert: Alert, config: &AlertConfig) {
    // Placeholder for actual alerting logic
    println!("Sending alert: {}", alert);
}