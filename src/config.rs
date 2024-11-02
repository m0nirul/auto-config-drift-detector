use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Deserialize, Debug)]
struct AlertingConfig {
    channels: Channels,
    thresholds: Thresholds,
}

#[derive(Deserialize, Debug)]
struct Channels {
    email: ChannelConfig,
    slack: ChannelConfig,
    sms: ChannelConfig,
}

#[derive(Deserialize, Debug)]
struct ChannelConfig {
    enabled: bool,
}

#[derive(Deserialize, Debug)]
struct Thresholds {
    high: Threshold,
    medium: Threshold,
    low: Threshold,
}

#[derive(Deserialize, Debug)]
struct Threshold {
    value: u8,
}

pub fn load_alerting_config(path: &str) -> Result<AlertingConfig, Box<dyn std::error::Error>> {
    let config_path = Path::new(path).join("alerting.toml");
    let config_content = fs::read_to_string(config_path)?;
    let config: AlertingConfig = toml::from_str(&config_content)?;
    Ok(config)
}