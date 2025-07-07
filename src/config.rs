use crate::config::parser::parse_config;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub alerting: AlertingConfig,
}

#[derive(Debug, Deserialize)]
pub struct AlertingConfig {
    pub email: EmailConfig,
}

#[derive(Debug, Deserialize)]
pub struct EmailConfig {
    pub sender: String,
    pub recipient: String,
    pub smtp_server: String,
    pub smtp_port: u16,
}

impl Config {
    pub fn new(file_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        parse_config(file_path)
    }
}

pub mod alerting;