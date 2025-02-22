use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct AlertConfig {
    pub enabled: bool,
    pub recipients: Vec<String>,
}

impl AlertConfig {
    pub fn new(enabled: bool, recipients: Vec<String>) -> Self {
        AlertConfig {
            enabled,
            recipients,
        }
    }
}