use crate::config::AlertConfig;

pub struct ServiceAlert {
    config: AlertConfig,
}

impl ServiceAlert {
    pub fn new(config: AlertConfig) -> Self {
        Self { config }
    }

    pub fn send(&self) {
        // Implementation for sending service alerts
        println!("Sending service alert with config: {:?}", self.config);
    }
}