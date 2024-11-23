use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct AlertingConfig {
    pub channels: Vec<String>,
    pub email: EmailConfig,
    pub slack: SlackConfig,
}

#[derive(Deserialize, Debug)]
pub struct EmailConfig {
    pub enabled: bool,
    pub from: String,
}

#[derive(Deserialize, Debug)]
pub struct SlackConfig {
    pub enabled: bool,
    pub webhook_url: String,
    pub channel: String,
}

impl AlertingConfig {
    pub fn new() -> Self {
        toml::from_str(include_str!("../config/alerting.toml")).expect("Failed to load alerting config")
    }
}