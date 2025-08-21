use crate::config::AlertConfig;

pub struct EmailAlert {
    config: AlertConfig,
}

impl EmailAlert {
    pub fn new(config: AlertConfig) -> Self {
        Self { config }
    }

    pub fn send(&self) {
        // Implementation for sending email alerts
        println!("Sending email alert with config: {:?}", self.config);
    }
}